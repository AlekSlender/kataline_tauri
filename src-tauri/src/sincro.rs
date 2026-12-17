// Kataline — sincronización directa (Bloque I).
//
// «Mis Katalines» sigue siendo la carpeta de trabajo. Este módulo la compara con la carpeta remota
// (hoy Dropbox, mañana WebDAV) y sube / baja lo que cambió. No depende de Tauri ni de la red:
// habla con el servidor a través del rasgo `Proveedor`, y con el programa a través de `Anfitrion`.
// Así se prueba aquí con `cargo test` usando un servidor de mentira.
//
// Reglas de oro (nunca perder datos):
//  - Si dos equipos cambian el mismo documento, gana la modificación más reciente (la otra se
//    sustituye: Dropbox conserva su historial de versiones). Solo si las fechas no se pueden
//    comparar con seguridad (faltan o difieren menos de 2 minutos) se guarda la versión local como
//    «Nombre (copia de EQUIPO).kln». Los marcadores «en edición» protegen contra el caso común.
//  - Si uno borra y otro edita, se queda lo editado.
//  - Antes de escribir o borrar un archivo local se vuelve a comprobar que no cambió mientras tanto.
//  - Si de golpe «faltan» muchos documentos (carpeta desconectada, etc.), el motor se detiene
//    (solo con 8 documentos o más) y la pantalla avisa con claridad.

use crate::almacen::{con_id_nuevo, escribir_atomico, huella, limpiar_nombre};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use unicode_normalization::UnicodeNormalization;

// ---------------------------------------------------------------------------
// Tipos comunes
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub enum ErrSync {
    /// Sin internet o servidor con problemas: se reintenta solo.
    Red(String),
    /// El servidor rechazó la escritura porque el archivo ya no es el que creíamos.
    Conflicto,
    NoExiste,
    /// La cuenta ya no está autorizada (hay que volver a conectar).
    Autorizacion,
    /// Se detuvo por seguridad (faltan o sobran demasiados documentos).
    Freno,
    Otro(String),
}

impl ErrSync {
    pub fn texto(&self) -> String {
        match self {
            ErrSync::Red(m) => format!("Sin conexión: {}", m),
            ErrSync::Conflicto => "El archivo cambió en el servidor.".into(),
            ErrSync::NoExiste => "El archivo no existe en el servidor.".into(),
            ErrSync::Autorizacion => "Hay que volver a conectar la cuenta.".into(),
            ErrSync::Freno => "Se detuvo por seguridad: parece que faltan muchos documentos.".into(),
            ErrSync::Otro(m) => m.clone(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct RemotoArchivo {
    /// Ruta relativa con «/», con las mayúsculas originales.
    pub ruta: String,
    pub rev: String,
    /// Fecha de modificación en el servidor (milisegundos desde 1970); 0 = se desconoce.
    pub modificado: u64,
}

#[derive(Debug, Clone)]
pub enum Cambio {
    Archivo(RemotoArchivo),
    /// Un archivo o una carpeta entera borrada.
    Borrado(String),
}

pub struct Listado {
    pub cambios: Vec<Cambio>,
    pub cursor: String,
    /// true = es la lista completa de lo que hay (lo que no aparezca ya no existe).
    pub completo: bool,
}

pub trait Proveedor {
    fn listar(&mut self, cursor: Option<&str>) -> Result<Listado, ErrSync>;
    fn bajar(&mut self, ruta: &str) -> Result<(Vec<u8>, String), ErrSync>;
    /// `rev_base` = Some(rev): solo escribe si el archivo sigue en esa revisión. None: solo si no existe.
    fn subir(&mut self, ruta: &str, datos: &[u8], rev_base: Option<&str>) -> Result<String, ErrSync>;
    fn borrar(&mut self, ruta: &str, rev_base: &str) -> Result<(), ErrSync>;
}

/// Lo que el motor recuerda de cada archivo en la última sincronización.
#[derive(Serialize, Deserialize, Default, Clone, Debug)]
pub struct Base {
    pub ruta: String,
    pub rev: String,
    pub huella: u64,
}

#[derive(Serialize, Deserialize, Default, Debug)]
pub struct EstadoSync {
    /// Versión del formato de este estado (si cambia, se parte de cero; es seguro).
    #[serde(default)]
    pub formato: u32,
    /// Qué cuenta de Dropbox produjo este estado (si cambia la cuenta, se parte de cero).
    #[serde(default)]
    pub cuenta: String,
    #[serde(default)]
    pub carpeta: String,
    #[serde(default)]
    pub cursor: Option<String>,
    /// Clave = ruta relativa en minúsculas.
    #[serde(default)]
    pub archivos: BTreeMap<String, Base>,
}

#[derive(Default, Debug, Clone)]
pub struct Resumen {
    /// Documentos (sin contar avisos «en edición») que ya están al día con Dropbox.
    pub total: usize,
    pub subidos: usize,
    pub bajados: usize,
    pub borrados: usize,
    pub copias: Vec<String>,
    pub errores: Vec<String>,
}

impl Resumen {
    pub fn hubo_cambios(&self) -> bool {
        self.subidos + self.bajados + self.borrados > 0 || !self.copias.is_empty()
    }
}

/// (fecha de modificación en ns, tamaño, huella): evita releer archivos que no cambiaron.
const FORMATO_ESTADO: u32 = 2;

pub type Cache = HashMap<PathBuf, (u128, u64, u64)>;

// ---------------------------------------------------------------------------
// Archivos locales
// ---------------------------------------------------------------------------

pub fn es_sincronizable(nombre: &str) -> bool {
    let n = nombre.to_lowercase();
    n.ends_with(".kln") || n.ends_with(".kln.enuso")
}

/// Las tildes pueden guardarse de dos formas (una letra «í» o «i» + acento). Windows usa la primera;
/// el sistema de archivos de algunos Mac, la segunda. Para que «Sin título.kln» sea el mismo archivo
/// en todos lados, los nombres se comparan y se mandan a Dropbox siempre en la primera forma.
pub fn nfc(s: &str) -> String {
    s.nfc().collect()
}

fn es_marca(rel: &str) -> bool {
    rel.to_lowercase().ends_with(".enuso")
}

fn ruta_abs(carpeta: &Path, rel: &str) -> PathBuf {
    rel.split('/').fold(carpeta.to_path_buf(), |a, s| a.join(s))
}

fn ahora_ns() -> u128 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0)
}

fn ahora_ms() -> u64 {
    (ahora_ns() / 1_000_000) as u64
}

type Local = BTreeMap<String, (String, u64)>;
/// clave -> ruta relativa tal como está escrita en el disco (puede diferir en la forma de las tildes)
type Crudas = BTreeMap<String, String>;

fn recorrer(dir: &Path, rel: &str, crudo: &str, prof: u32, cache: &mut Cache, salida: &mut Local, crudas: &mut Crudas) {
    if prof > 4 {
        return;
    }
    let rd = match fs::read_dir(dir) {
        Ok(r) => r,
        Err(_) => return,
    };
    for en in rd.filter_map(|e| e.ok()) {
        let nombre = en.file_name().to_string_lossy().into_owned();
        if nombre.starts_with('.') {
            continue;
        }
        let tipo = match en.file_type() {
            Ok(t) => t,
            Err(_) => continue,
        };
        let nombre_n = nfc(&nombre);
        let rel_n = if rel.is_empty() { nombre_n.clone() } else { format!("{}/{}", rel, nombre_n) };
        let crudo_n = if crudo.is_empty() { nombre.clone() } else { format!("{}/{}", crudo, nombre) };
        if tipo.is_dir() {
            if nombre == "Plantillas" {
                continue;
            }
            recorrer(&en.path(), &rel_n, &crudo_n, prof + 1, cache, salida, crudas);
        } else if es_sincronizable(&nombre) {
            let p = en.path();
            let md = match en.metadata() {
                Ok(m) => m,
                Err(_) => continue,
            };
            let mt = md
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            let len = md.len();
            // Un archivo tocado hace menos de 3 s se vuelve a leer siempre (la fecha puede engañar).
            let reciente = ahora_ns().saturating_sub(mt) < 3_000_000_000;
            let h = match cache.get(&p) {
                Some(&(m, l, h)) if m == mt && l == len && !reciente => h,
                _ => {
                    let b = match fs::read(&p) {
                        Ok(b) => b,
                        Err(_) => continue,
                    };
                    let h = huella(&b);
                    cache.insert(p.clone(), (mt, len, h));
                    h
                }
            };
            crudas.insert(rel_n.to_lowercase(), crudo_n);
            salida.insert(rel_n.to_lowercase(), (rel_n, h));
        }
    }
}

fn escanear(carpeta: &Path, cache: &mut Cache) -> (Local, Crudas) {
    let mut s = Local::new();
    let mut c = Crudas::new();
    recorrer(carpeta, "", "", 0, cache, &mut s, &mut c);
    (s, c)
}

// ---------------------------------------------------------------------------
// Un ciclo de sincronización
// ---------------------------------------------------------------------------

struct Ctx<'a> {
    carpeta: &'a Path,
    prov: &'a mut dyn Proveedor,
    st: &'a mut EstadoSync,
    equipo: &'a str,
    bloq: &'a dyn Fn(&mut dyn FnMut()),
    res: Resumen,
    forzar_completo: bool,
    crudas: Crudas,
}

impl<'a> Ctx<'a> {
    /// Ruta en el disco de un archivo: con el nombre tal como está escrito allí si ya existe.
    fn abs_de(&self, clave: &str, rel: &str) -> PathBuf {
        match self.crudas.get(clave) {
            Some(c) => ruta_abs(self.carpeta, c),
            None => ruta_abs(self.carpeta, rel),
        }
    }
}

impl<'a> Ctx<'a> {
    /// Baja un archivo: (texto, huella, rev).
    fn traer(&mut self, rel: &str) -> Result<(String, u64, String), ErrSync> {
        let (bytes, rev) = self.prov.bajar(rel)?;
        let texto = String::from_utf8(bytes)
            .map_err(|_| ErrSync::Otro(format!("«{}» no se pudo leer (no es texto válido).", rel)))?;
        let h = huella(texto.as_bytes());
        Ok((texto, h, rev))
    }

    /// Escribe un archivo local solo si lo que hay en el disco es todavía lo esperado
    /// (`esperado` = huella actual; None = el archivo no debe existir). Devuelve si escribió.
    fn escribir_local(&self, abs: &Path, texto: &str, esperado: Option<u64>) -> Result<bool, ErrSync> {
        let mut escrito = false;
        let mut error: Option<String> = None;
        (self.bloq)(&mut || {
            let actual = fs::read(abs).ok().map(|b| huella(&b));
            if actual != esperado {
                return;
            }
            match escribir_atomico(abs, texto) {
                Ok(()) => escrito = true,
                Err(e) => error = Some(e),
            }
        });
        match error {
            Some(e) => Err(ErrSync::Otro(e)),
            None => Ok(escrito),
        }
    }

    fn borrar_local(&self, abs: &Path, esperado: u64) -> Result<bool, ErrSync> {
        let mut borrado = false;
        let mut error: Option<String> = None;
        (self.bloq)(&mut || {
            let actual = fs::read(abs).ok().map(|b| huella(&b));
            if actual != Some(esperado) {
                return;
            }
            match fs::remove_file(abs) {
                Ok(()) => borrado = true,
                Err(e) => error = Some(e.to_string()),
            }
        });
        match error {
            Some(e) => Err(ErrSync::Otro(e)),
            None => Ok(borrado),
        }
    }

    fn poner_base(&mut self, clave: &str, ruta: &str, rev: String, h: u64) {
        self.st.archivos.insert(clave.to_string(), Base { ruta: ruta.to_string(), rev, huella: h });
    }

    fn subir_nuevo(&mut self, clave: &str, rel: &str) -> Result<(), ErrSync> {
        let abs = self.abs_de(clave, rel);
        let bytes = match fs::read(&abs) {
            Ok(b) => b,
            Err(_) => return Ok(()),
        };
        let h = huella(&bytes);
        match self.prov.subir(rel, &bytes, None) {
            Ok(rev) => {
                self.poner_base(clave, rel, rev, h);
                self.res.subidos += 1;
                Ok(())
            }
            Err(ErrSync::Conflicto) => {
                // Ya existe en el servidor sin que lo supiéramos: se vuelve a listar todo.
                self.forzar_completo = true;
                Ok(())
            }
            Err(e) => Err(e),
        }
    }

    fn subir_cambio(&mut self, clave: &str, b: &Base) -> Result<(), ErrSync> {
        let abs = self.abs_de(clave, &b.ruta);
        let bytes = match fs::read(&abs) {
            Ok(b) => b,
            Err(_) => return Ok(()),
        };
        let h = huella(&bytes);
        match self.prov.subir(&b.ruta, &bytes, Some(&b.rev)) {
            Ok(rev) => {
                self.poner_base(clave, &b.ruta, rev, h);
                self.res.subidos += 1;
                Ok(())
            }
            // Alguien lo cambió (o borró) justo ahora: el próximo ciclo lo resuelve.
            Err(ErrSync::Conflicto) | Err(ErrSync::NoExiste) => Ok(()),
            Err(e) => Err(e),
        }
    }

    fn bajar_sobre(&mut self, clave: &str, r: &RemotoArchivo, esperado: Option<u64>) -> Result<(), ErrSync> {
        let (texto, h, rev) = self.traer(&r.ruta)?;
        let abs = self.abs_de(clave, &r.ruta);
        if self.escribir_local(&abs, &texto, esperado)? {
            self.poner_base(clave, &r.ruta, rev, h);
            self.res.bajados += 1;
        }
        Ok(())
    }

    /// Modo simple: la versión local es la más reciente, así que se sube encima de la del servidor
    /// (`rev_servidor` = la revisión que acabamos de comparar). La anterior queda en el historial de Dropbox.
    fn imponer_local(&mut self, clave: &str, l: &(String, u64), r: &RemotoArchivo, rev_servidor: &str) -> Result<(), ErrSync> {
        let abs = self.abs_de(clave, &l.0);
        let bytes = match fs::read(&abs) {
            Ok(b) => b,
            Err(_) => return Ok(()),
        };
        let h = huella(&bytes);
        if h != l.1 {
            return Ok(()); // cambió otra vez mientras tanto: se verá en el próximo ciclo
        }
        match self.prov.subir(&r.ruta, &bytes, Some(rev_servidor)) {
            Ok(rev) => {
                self.poner_base(clave, &r.ruta, rev, h);
                self.res.subidos += 1;
                Ok(())
            }
            // Alguien lo cambió (o borró) justo ahora: el próximo ciclo lo resuelve.
            Err(ErrSync::Conflicto) | Err(ErrSync::NoExiste) => Ok(()),
            Err(e) => Err(e),
        }
    }

    /// Los dos lados tienen el archivo y no coinciden con lo último sincronizado.
    fn ambos(&mut self, clave: &str, l: &(String, u64), r: &RemotoArchivo) -> Result<(), ErrSync> {
        let (texto, h, rev) = self.traer(&r.ruta)?;
        if h == l.1 {
            // Mismo contenido: solo se anota.
            self.poner_base(clave, &r.ruta, rev, h);
            return Ok(());
        }
        let abs = self.abs_de(clave, &l.0);
        if es_marca(&l.0) {
            // Los marcadores «en edición» no se conservan: manda el del servidor.
            if self.escribir_local(&abs, &texto, Some(l.1))? {
                self.poner_base(clave, &r.ruta, rev, h);
            }
            return Ok(());
        }
        // Modo simple: gana la modificación más reciente y la otra se sustituye sin dejar copia
        // (el servidor conserva el historial de versiones). Si no hay fechas fiables o están muy
        // cerca una de otra (< 2 minutos, por relojes desajustados), se hace la copia de siempre.
        const MARGEN_MS: u64 = 120_000;
        let mod_local = fs::metadata(&abs)
            .ok()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        if r.modificado > 0 && mod_local > 0 {
            if mod_local > r.modificado.saturating_add(MARGEN_MS) {
                return self.imponer_local(clave, l, r, &rev);
            }
            if r.modificado > mod_local.saturating_add(MARGEN_MS) {
                if self.escribir_local(&abs, &texto, Some(l.1))? {
                    self.poner_base(clave, &r.ruta, rev, h);
                    self.res.bajados += 1;
                }
                return Ok(());
            }
        }
        // Conflicto sin ganador claro: la versión del servidor queda en su lugar; la local se guarda como copia.
        let bytes_local = match fs::read(&abs) {
            Ok(b) => b,
            Err(_) => return Ok(()),
        };
        if huella(&bytes_local) != l.1 {
            return Ok(()); // cambió otra vez mientras tanto: se verá en el próximo ciclo
        }
        let copia_bytes = con_id_nuevo(&bytes_local)
            .ok_or_else(|| ErrSync::Otro(format!("«{}» no se pudo copiar.", l.0)))?;
        let copia_texto = String::from_utf8(copia_bytes).map_err(|_| ErrSync::Otro("Copia inválida.".into()))?;
        let dir = abs.parent().map(|p| p.to_path_buf()).unwrap_or_else(|| self.carpeta.to_path_buf());
        let nombre = abs.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let base_n = nombre.trim_end_matches(|c| c != '.').trim_end_matches('.').to_string();
        let base_n = if base_n.is_empty() { nombre.clone() } else { base_n };
        let mut n = 1;
        let copia_abs = loop {
            let sufijo = if n == 1 { String::new() } else { format!(" {}", n) };
            let nom = limpiar_nombre(&format!("{} (copia de {}){}", base_n, self.equipo, sufijo));
            let cand = dir.join(format!("{}.kln", nom));
            if !cand.exists() {
                break cand;
            }
            n += 1;
        };
        escribir_atomico(&copia_abs, &copia_texto).map_err(ErrSync::Otro)?;
        if self.escribir_local(&abs, &texto, Some(l.1))? {
            self.poner_base(clave, &r.ruta, rev, h);
            self.res.bajados += 1;
            self.res.copias.push(copia_abs.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
        } else {
            let _ = fs::remove_file(&copia_abs); // el original cambió: no dejamos basura
        }
        Ok(())
    }

    fn procesar(&mut self, clave: &str, loc: Option<&(String, u64)>, rem: Option<&RemotoArchivo>) -> Result<(), ErrSync> {
        let base = self.st.archivos.get(clave).cloned();
        match base {
            None => match (loc, rem) {
                (None, None) => Ok(()),
                (None, Some(r)) => self.bajar_sobre(clave, r, None),
                (Some(l), None) => self.subir_nuevo(clave, &l.0),
                (Some(l), Some(r)) => self.ambos(clave, l, r),
            },
            Some(b) => {
                let loc_borrado = loc.is_none();
                let loc_cambiado = loc.map_or(false, |l| l.1 != b.huella);
                let rem_borrado = rem.is_none();
                let rem_cambiado = rem.map_or(false, |r| r.rev != b.rev);
                match (loc_borrado, loc_cambiado, rem_borrado, rem_cambiado) {
                    (false, false, false, false) => Ok(()),
                    (false, true, false, false) => self.subir_cambio(clave, &b),
                    (false, false, false, true) => self.bajar_sobre(clave, rem.unwrap(), Some(b.huella)),
                    (false, false, true, _) => {
                        let abs = self.abs_de(clave, &b.ruta);
                        if self.borrar_local(&abs, b.huella)? {
                            self.res.borrados += 1;
                        }
                        self.st.archivos.remove(clave);
                        Ok(())
                    }
                    (true, _, false, false) => {
                        match self.prov.borrar(&b.ruta, &b.rev) {
                            Ok(()) | Err(ErrSync::NoExiste) => {
                                self.st.archivos.remove(clave);
                                self.res.borrados += 1;
                            }
                            Err(ErrSync::Conflicto) => {} // cambió en el servidor: se resuelve después
                            Err(e) => return Err(e),
                        }
                        Ok(())
                    }
                    (true, _, true, _) => {
                        self.st.archivos.remove(clave);
                        Ok(())
                    }
                    // Borrado aquí pero editado allá: se queda lo editado.
                    (true, _, false, true) => self.bajar_sobre(clave, rem.unwrap(), None),
                    // Editado aquí pero borrado allá: se vuelve a subir.
                    (false, true, true, _) => {
                        self.st.archivos.remove(clave);
                        self.subir_nuevo(clave, &b.ruta)
                    }
                    (false, true, false, true) => self.ambos(clave, loc.unwrap(), rem.unwrap()),
                }
            }
        }
    }
}

/// Un ciclo completo: listar el servidor, mirar la carpeta local y poner al día lo que difiera.
pub fn ciclo(
    carpeta: &Path,
    prov: &mut dyn Proveedor,
    st: &mut EstadoSync,
    equipo: &str,
    bloq: &dyn Fn(&mut dyn FnMut()),
    cache: &mut Cache,
    sin_freno: bool,
) -> Result<Resumen, ErrSync> {
    if !carpeta.is_dir() {
        return Err(ErrSync::Otro("La carpeta de documentos no existe.".into()));
    }
    let clave_carpeta = carpeta.to_string_lossy().into_owned();
    if st.formato != FORMATO_ESTADO {
        st.formato = FORMATO_ESTADO;
        st.cursor = None;
        st.archivos.clear();
    }
    if st.carpeta != clave_carpeta {
        // Carpeta distinta (o primera vez): se parte de cero. Nada se borra; los que coincidan
        // en nombre pero no en contenido se resuelven como conflicto (con copia).
        st.carpeta = clave_carpeta;
        st.cursor = None;
        st.archivos.clear();
    }

    let listado = prov.listar(st.cursor.as_deref())?;

    // Lo que cambió en el servidor, en orden.
    let mut remotos: BTreeMap<String, Option<RemotoArchivo>> = BTreeMap::new();
    for c in &listado.cambios {
        match c {
            Cambio::Archivo(r) => {
                if es_sincronizable(&r.ruta) {
                    let ruta = nfc(&r.ruta);
                    remotos.insert(ruta.to_lowercase(), Some(RemotoArchivo { ruta, rev: r.rev.clone(), modificado: r.modificado }));
                }
            }
            Cambio::Borrado(p) => {
                let pl = nfc(p.trim_matches('/')).to_lowercase();
                let prefijo = format!("{}/", pl);
                let claves: Vec<String> = st
                    .archivos
                    .keys()
                    .filter(|k| **k == pl || k.starts_with(&prefijo))
                    .cloned()
                    .collect();
                for k in claves {
                    remotos.insert(k, None);
                }
            }
        }
    }
    if listado.completo {
        let faltan: Vec<String> = st.archivos.keys().filter(|k| !remotos.contains_key(*k)).cloned().collect();
        for k in faltan {
            remotos.insert(k, None);
        }
    }

    let (local, crudas) = escanear(carpeta, cache);

    let mut claves: BTreeSet<String> = BTreeSet::new();
    claves.extend(local.keys().cloned());
    claves.extend(remotos.keys().cloned());
    claves.extend(st.archivos.keys().cloned());

    // Freno de seguridad contra borrados masivos (de cualquiera de los dos lados).
    if !sin_freno {
        let docs: Vec<&String> = st.archivos.keys().filter(|k| !k.ends_with(".enuso")).collect();
        // Con pocos documentos un borrado «masivo» no es peligroso (y Dropbox guarda lo borrado un tiempo)
        if docs.len() >= 8 {
            let falta_local = docs.iter().filter(|k| !local.contains_key(**k)).count();
            let falta_remoto = docs.iter().filter(|k| matches!(remotos.get(**k), Some(None))).count();
            if falta_local * 2 > docs.len() || falta_remoto * 2 > docs.len() {
                return Err(ErrSync::Freno);
            }
        }
    }

    let mut ctx = Ctx { carpeta, prov, st, equipo, bloq, res: Resumen::default(), forzar_completo: false, crudas };

    for clave in claves {
        let loc = local.get(&clave);
        let rem_owned: Option<RemotoArchivo> = match remotos.get(&clave) {
            Some(x) => x.clone(),
            None => ctx.st.archivos.get(&clave).map(|b| RemotoArchivo { ruta: b.ruta.clone(), rev: b.rev.clone(), modificado: 0 }),
        };
        match ctx.procesar(&clave, loc, rem_owned.as_ref()) {
            Ok(()) => {}
            Err(ErrSync::Red(m)) => return Err(ErrSync::Red(m)),
            Err(ErrSync::Autorizacion) => return Err(ErrSync::Autorizacion),
            Err(e) => ctx.res.errores.push(format!("{}: {}", clave, e.texto())),
        }
    }

    if ctx.forzar_completo {
        ctx.st.cursor = None;
    } else if ctx.res.errores.is_empty() {
        ctx.st.cursor = Some(listado.cursor);
    }
    ctx.res.total = ctx.st.archivos.keys().filter(|k| !k.ends_with(".enuso")).count();
    Ok(ctx.res)
}

// ---------------------------------------------------------------------------
// Servicio en segundo plano
// ---------------------------------------------------------------------------

#[derive(Serialize, Clone, Default, Debug)]
pub struct InfoSync {
    pub conectado: bool,
    /// desconectado | sincronizando | al_dia | sin_conexion | error | reconectar | freno
    pub estado: String,
    pub correo: Option<String>,
    pub ultimo_ms: Option<u64>,
    pub mensaje: String,
    /// Copias de conflicto creadas desde que se abrió el programa.
    pub copias: Vec<String>,
    /// Carpeta local que se sincroniza y cuántos documentos hay al día.
    pub carpeta: String,
    pub docs: Option<usize>,
    /// true = solo se sincroniza cuando la persona lo pide.
    pub manual: bool,
}

/// Lo que el servicio necesita del programa que lo aloja.
pub trait Anfitrion: Send + Sync + 'static {
    /// Ejecuta `f` con el candado de los documentos tomado (para no chocar con un guardado).
    fn bloquear(&self, f: &mut dyn FnMut());
    fn carpeta(&self) -> PathBuf;
    fn equipo(&self) -> String;
    fn avisar(&self, info: &InfoSync);
}

pub struct Servicio {
    pub datos: PathBuf,
    pub info: Mutex<InfoSync>,
    pub despertar: AtomicBool,
    pub activo: AtomicBool,
    pub parar: AtomicBool,
    pub sin_freno: AtomicBool,
    pub verificador: Mutex<Option<String>>,
    /// Modo manual: no se sincroniza solo; solo cuando alguien lo pide (`pedir`).
    pub manual: AtomicBool,
    pub pedido: AtomicBool,
}

impl Servicio {
    pub fn nuevo(datos: PathBuf) -> Servicio {
        let manual = datos.join("sync-manual").exists();
        Servicio {
            manual: AtomicBool::new(manual),
            pedido: AtomicBool::new(false),
            info: Mutex::new(InfoSync { estado: "desconectado".into(), manual, ..Default::default() }),
            datos,
            despertar: AtomicBool::new(false),
            activo: AtomicBool::new(false),
            parar: AtomicBool::new(false),
            sin_freno: AtomicBool::new(false),
            verificador: Mutex::new(None),
        }
    }
    pub fn archivo_estado(&self) -> PathBuf {
        self.datos.join("sync-estado.json")
    }
    pub fn archivo_cuenta(&self) -> PathBuf {
        self.datos.join("sync-cuenta.json")
    }
    pub fn info_actual(&self) -> InfoSync {
        self.info.lock().unwrap_or_else(|x| x.into_inner()).clone()
    }
    fn poner_info<F: FnOnce(&mut InfoSync)>(&self, host: &dyn Anfitrion, f: F) {
        let copia = {
            let mut g = self.info.lock().unwrap_or_else(|x| x.into_inner());
            f(&mut g);
            g.clone()
        };
        host.avisar(&copia);
    }
    /// Después de guardar, borrar, etc.: pide un ciclo pronto, pero solo en modo automático.
    pub fn despertar_ya(&self) {
        if !self.manual.load(Ordering::SeqCst) {
            self.despertar.store(true, Ordering::SeqCst);
        }
    }
    /// La persona pidió sincronizar (botón): vale también en modo manual.
    pub fn pedir(&self) {
        self.pedido.store(true, Ordering::SeqCst);
        self.despertar.store(true, Ordering::SeqCst);
    }
    /// ¿Toca sincronizar ahora? Siempre en modo automático; en manual, solo si se pidió.
    pub fn debe_sincronizar(&self) -> bool {
        let pedido = self.pedido.swap(false, Ordering::SeqCst);
        !self.manual.load(Ordering::SeqCst) || pedido
    }
    /// Cambia entre automático y manual (se recuerda en este equipo).
    pub fn poner_manual(&self, manual: bool) {
        self.manual.store(manual, Ordering::SeqCst);
        let marca = self.datos.join("sync-manual");
        if manual {
            let _ = fs::write(&marca, b"1");
        } else {
            let _ = fs::remove_file(&marca);
            self.pedir(); // al volver a automático, se pone al día enseguida
        }
        let mut g = self.info.lock().unwrap_or_else(|x| x.into_inner());
        g.manual = manual;
        if manual && g.estado == "al_dia" {
            // se queda «al día» hasta el siguiente cambio; no hace falta tocarlo
        }
    }
}

fn cargar_estado(p: &Path) -> EstadoSync {
    fs::read_to_string(p).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

fn guardar_estado(p: &Path, st: &EstadoSync) {
    if let Ok(t) = serde_json::to_string(st) {
        let _ = escribir_atomico(p, &t);
    }
}

/// Identificador corto de la cuenta (últimos caracteres de su token de renovación).
pub fn id_de_cuenta(refresh: &str) -> String {
    let v: Vec<char> = refresh.chars().collect();
    v[v.len().saturating_sub(12)..].iter().collect()
}

/// Un ciclo con el estado guardado en disco. Separado de `arrancar` para poder probarlo.
pub fn una_vez_con(
    serv: &Servicio,
    host: &dyn Anfitrion,
    prov: &mut dyn Proveedor,
    cache: &mut Cache,
    cuenta_id: &str,
) -> Result<Resumen, ErrSync> {
    let mut st = cargar_estado(&serv.archivo_estado());
    if st.cuenta != cuenta_id {
        st = EstadoSync::default();
        st.cuenta = cuenta_id.to_string();
    }
    let carpeta = host.carpeta();
    let equipo = host.equipo();
    let sin_freno = serv.sin_freno.load(Ordering::SeqCst);
    let r = ciclo(&carpeta, prov, &mut st, &equipo, &|f: &mut dyn FnMut()| host.bloquear(f), cache, sin_freno);
    guardar_estado(&serv.archivo_estado(), &st);
    if r.is_ok() && sin_freno {
        serv.sin_freno.store(false, Ordering::SeqCst);
    }
    r
}

/// Aplica el resultado de un ciclo a lo que ve la persona.
pub fn registrar_resultado(serv: &Servicio, host: &dyn Anfitrion, r: &Result<Resumen, ErrSync>) {
    let carpeta_txt = host.carpeta().to_string_lossy().into_owned();
    serv.poner_info(host, |i| {
        i.carpeta = carpeta_txt.clone();
        match r {
        Ok(res) => {
            i.estado = if res.errores.is_empty() { "al_dia".into() } else { "error".into() };
            i.ultimo_ms = Some(ahora_ms());
            i.docs = Some(res.total);
            i.mensaje = res.errores.first().cloned().unwrap_or_default();
            for c in &res.copias {
                if !i.copias.contains(c) {
                    i.copias.push(c.clone());
                }
            }
            if i.copias.len() > 20 {
                let sobran = i.copias.len() - 20;
                i.copias.drain(0..sobran);
            }
        }
        Err(ErrSync::Red(m)) => {
            i.estado = "sin_conexion".into();
            i.mensaje = m.clone();
        }
        Err(ErrSync::Autorizacion) => {
            i.estado = "reconectar".into();
            i.mensaje = ErrSync::Autorizacion.texto();
        }
        Err(ErrSync::Freno) => {
            i.estado = "freno".into();
            i.mensaje = ErrSync::Freno.texto();
        }
        Err(e) => {
            i.estado = "error".into();
            i.mensaje = e.texto();
        }
        }
    });
}

fn esperar(serv: &Servicio, ms: u64) {
    let mut t = 0;
    while t < ms {
        if serv.parar.load(Ordering::SeqCst) || serv.despertar.swap(false, Ordering::SeqCst) {
            return;
        }
        std::thread::sleep(Duration::from_millis(250));
        t += 250;
    }
}

/// Arranca el hilo que sincroniza cada pocos segundos (y enseguida después de guardar).
pub fn arrancar(serv: Arc<Servicio>, host: Arc<dyn Anfitrion>) {
    if serv.activo.swap(true, Ordering::SeqCst) {
        // Ya hay un hilo (por ejemplo, acababa de desconectarse): que siga, con la cuenta nueva.
        serv.parar.store(false, Ordering::SeqCst);
        serv.pedir();
        return;
    }
    serv.parar.store(false, Ordering::SeqCst);
    std::thread::spawn(move || {
        let mut cache = Cache::new();
        loop {
            if serv.parar.load(Ordering::SeqCst) {
                break;
            }
            let cuenta = match crate::dropbox::leer_cuenta(&serv.archivo_cuenta()) {
                Some(c) => c,
                None => {
                    serv.poner_info(&*host, |i| {
                        i.conectado = false;
                        i.estado = "desconectado".into();
                    });
                    break;
                }
            };
            if !serv.debe_sincronizar() {
                // Modo manual: no se hace nada hasta que lo pidan
                serv.poner_info(&*host, |i| {
                    i.conectado = true;
                    i.correo = cuenta.correo.clone();
                    i.manual = true;
                    if i.estado == "desconectado" || i.estado == "sincronizando" {
                        i.estado = "manual".into();
                    }
                });
                esperar(&serv, 1_000);
                continue;
            }
            let manual_ahora = serv.manual.load(Ordering::SeqCst);
            serv.poner_info(&*host, |i| {
                i.conectado = true;
                i.correo = cuenta.correo.clone();
                i.manual = manual_ahora;
                i.estado = "sincronizando".into();
            });
            let mut prov = crate::dropbox::Dropbox::nuevo(cuenta.refresh.clone(), false);
            let r = una_vez_con(&serv, &*host, &mut prov, &mut cache, &id_de_cuenta(&cuenta.refresh));
            if serv.parar.load(Ordering::SeqCst) {
                break; // se desconectó mientras sincronizaba: no se muestra nada más
            }
            registrar_resultado(&serv, &*host, &r);
            let espera = match &r {
                _ if serv.manual.load(Ordering::SeqCst) => 1_000,
                Err(ErrSync::Autorizacion) => break,
                Err(ErrSync::Red(_)) => 30_000,
                Ok(res) if res.hubo_cambios() => 2_000,
                _ => 15_000,
            };
            esperar(&serv, espera);
        }
        serv.activo.store(false, Ordering::SeqCst);
    });
}

/// Un último ciclo corto al cerrar el programa (sube lo último y el aviso de «ya no lo uso»).
pub fn ciclo_final(serv: &Servicio, host: &dyn Anfitrion) {
    if serv.manual.load(Ordering::SeqCst) {
        return; // en modo manual no se sincroniza al cerrar
    }
    if let Some(cuenta) = crate::dropbox::leer_cuenta(&serv.archivo_cuenta()) {
        let mut prov = crate::dropbox::Dropbox::nuevo(cuenta.refresh.clone(), true);
        let mut cache = Cache::new();
        let _ = una_vez_con(serv, host, &mut prov, &mut cache, &id_de_cuenta(&cuenta.refresh));
    }
}

// ---------------------------------------------------------------------------
// Pruebas (con un servidor de mentira en memoria)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::sync::atomic::AtomicU64;

    static N: AtomicU64 = AtomicU64::new(0);

    #[derive(Default)]
    struct Servidor {
        archivos: BTreeMap<String, (String, Vec<u8>, u64)>, // lower -> (ruta, datos, rev)
        eventos: Vec<(u64, Cambio)>,
        contador: u64,
        subidas: usize,
        /// «Fecha» que el servidor falso pone a lo que se sube (ms); 0 = desconocida.
        tiempo: u64,
        mods: BTreeMap<String, u64>,
    }

    #[derive(Clone)]
    struct Falso(Arc<Mutex<Servidor>>);

    impl Falso {
        fn nuevo() -> Falso {
            Falso(Arc::new(Mutex::new(Servidor::default())))
        }
    }

    impl Proveedor for Falso {
        fn listar(&mut self, cursor: Option<&str>) -> Result<Listado, ErrSync> {
            let s = self.0.lock().unwrap();
            match cursor {
                None => Ok(Listado {
                    cambios: s
                        .archivos
                        .iter()
                        .map(|(k, (r, _, v))| {
                            Cambio::Archivo(RemotoArchivo { ruta: r.clone(), rev: v.to_string(), modificado: s.mods.get(k).copied().unwrap_or(0) })
                        })
                        .collect(),
                    cursor: s.contador.to_string(),
                    completo: true,
                }),
                Some(c) => {
                    let desde: u64 = c.parse().unwrap();
                    Ok(Listado {
                        cambios: s.eventos.iter().filter(|(n, _)| *n > desde).map(|(_, c)| c.clone()).collect(),
                        cursor: s.contador.to_string(),
                        completo: false,
                    })
                }
            }
        }
        fn bajar(&mut self, ruta: &str) -> Result<(Vec<u8>, String), ErrSync> {
            let s = self.0.lock().unwrap();
            s.archivos
                .get(&ruta.to_lowercase())
                .map(|(_, d, v)| (d.clone(), v.to_string()))
                .ok_or(ErrSync::NoExiste)
        }
        fn subir(&mut self, ruta: &str, datos: &[u8], rev_base: Option<&str>) -> Result<String, ErrSync> {
            let mut s = self.0.lock().unwrap();
            let k = ruta.to_lowercase();
            match (s.archivos.get(&k), rev_base) {
                (Some(_), None) => return Err(ErrSync::Conflicto),
                (None, Some(_)) => return Err(ErrSync::Conflicto),
                (Some((_, _, v)), Some(b)) if v.to_string() != b => return Err(ErrSync::Conflicto),
                _ => {}
            }
            s.contador += 1;
            let rev = s.contador;
            let t = s.tiempo;
            s.mods.insert(k.clone(), t);
            s.archivos.insert(k, (ruta.to_string(), datos.to_vec(), rev));
            let c = s.contador;
            s.eventos.push((c, Cambio::Archivo(RemotoArchivo { ruta: ruta.to_string(), rev: rev.to_string(), modificado: t })));
            s.subidas += 1;
            Ok(rev.to_string())
        }
        fn borrar(&mut self, ruta: &str, rev_base: &str) -> Result<(), ErrSync> {
            let mut s = self.0.lock().unwrap();
            let k = ruta.to_lowercase();
            match s.archivos.get(&k) {
                None => return Err(ErrSync::NoExiste),
                Some((_, _, v)) if v.to_string() != rev_base => return Err(ErrSync::Conflicto),
                _ => {}
            }
            s.archivos.remove(&k);
            s.contador += 1;
            let c = s.contador;
            s.eventos.push((c, Cambio::Borrado(ruta.to_string())));
            Ok(())
        }
    }

    struct Equipo {
        dir: PathBuf,
        st: EstadoSync,
        cache: Cache,
        nombre: String,
    }

    impl Equipo {
        fn nuevo(nombre: &str) -> Equipo {
            let dir = std::env::temp_dir().join(format!(
                "kl-sinc-{}-{}-{}",
                std::process::id(),
                N.fetch_add(1, Ordering::SeqCst),
                nombre
            ));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            Equipo { dir, st: EstadoSync::default(), cache: Cache::new(), nombre: nombre.into() }
        }
        fn sinc(&mut self, srv: &Falso) -> Resumen {
            self.sinc_con(srv, false).unwrap()
        }
        fn sinc_con(&mut self, srv: &Falso, sin_freno: bool) -> Result<Resumen, ErrSync> {
            let mut p = srv.clone();
            ciclo(&self.dir, &mut p, &mut self.st, &self.nombre, &|f: &mut dyn FnMut()| f(), &mut self.cache, sin_freno)
        }
        fn escribe(&self, rel: &str, texto: &str) {
            let p = ruta_abs(&self.dir, rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, texto).unwrap();
            // Para que la prueba no dependa de la precisión del reloj del disco
            std::thread::sleep(Duration::from_millis(5));
        }
        fn lee(&self, rel: &str) -> Option<String> {
            fs::read_to_string(ruta_abs(&self.dir, rel)).ok()
        }
        fn borra(&self, rel: &str) {
            fs::remove_file(ruta_abs(&self.dir, rel)).unwrap();
        }
        fn archivos(&self) -> Vec<String> {
            let mut c = Cache::new();
            escanear(&self.dir, &mut c).0.values().map(|(r, _)| r.clone()).collect()
        }
    }

    fn doc(id: &str, texto: &str) -> String {
        format!("{{\n  \"formato\": \"Kataline\",\n  \"version\": 1,\n  \"id\": \"{}\",\n  \"documento\": {{\"t\": \"{}\"}}\n}}", id, texto)
    }

    #[test]
    fn documento_nuevo_viaja_de_un_equipo_a_otro() {
        let srv = Falso::nuevo();
        let mut a = Equipo::nuevo("A");
        let mut b = Equipo::nuevo("B");
        a.escribe("Novela.kln", &doc("f1", "uno"));
        let r = a.sinc(&srv);
        assert_eq!(r.subidos, 1);
        let r = b.sinc(&srv);
        assert_eq!(r.bajados, 1);
        assert_eq!(b.lee("Novela.kln"), a.lee("Novela.kln"));
    }

    #[test]
    fn segundo_ciclo_sin_cambios_no_hace_nada() {
        let srv = Falso::nuevo();
        let mut a = Equipo::nuevo("A");
        a.escribe("X.kln", &doc("f1", "uno"));
        a.sinc(&srv);
        let antes = srv.0.lock().unwrap().subidas;
        let r = a.sinc(&srv);
        assert!(!r.hubo_cambios());
        assert_eq!(srv.0.lock().unwrap().subidas, antes);
        let r = a.sinc(&srv);
        assert!(!r.hubo_cambios());
    }

    #[test]
    fn editar_en_b_llega_a_a_y_el_cursor_incremental_funciona() {
        let srv = Falso::nuevo();
        let mut a = Equipo::nuevo("A");
        let mut b = Equipo::nuevo("B");
        a.escribe("X.kln", &doc("f1", "uno"));
        a.sinc(&srv);
        b.sinc(&srv);
        b.escribe("X.kln", &doc("f1", "dos"));
        b.sinc(&srv);
        let r = a.sinc(&srv);
        assert_eq!(r.bajados, 1);
        assert_eq!(a.lee("X.kln").unwrap(), doc("f1", "dos"));
    }

    #[test]
    fn cambio_en_los_dos_deja_copia_y_no_pierde_nada() {
        let srv = Falso::nuevo();
        let mut a = Equipo::nuevo("PC");
        let mut b = Equipo::nuevo("Mac");
        a.escribe("X.kln", &doc("f1", "base"));
        a.sinc(&srv);
        b.sinc(&srv);
        a.escribe("X.kln", &doc("f1", "de A"));
        b.escribe("X.kln", &doc("f1", "de B"));
        a.sinc(&srv); // A llega primero
        let r = b.sinc(&srv);
        assert_eq!(r.copias.len(), 1, "{:?}", r);
        // En B: el principal es el de A y la copia tiene lo de B con otro id
        assert!(b.lee("X.kln").unwrap().contains("de A"));
        let copia = b.lee(&r.copias[0]).unwrap();
        assert!(copia.contains("de B"));
        assert!(!copia.contains("\"id\": \"f1\""));
        assert!(r.copias[0].contains("copia de Mac"));
        // La copia viaja a A en el siguiente ciclo
        b.sinc(&srv);
        a.sinc(&srv);
        assert!(a.archivos().iter().any(|n| n.contains("copia de Mac")));
    }

    #[test]
    fn borrar_en_a_borra_en_b() {
        let srv = Falso::nuevo();
        let mut a = Equipo::nuevo("A");
        let mut b = Equipo::nuevo("B");
        a.escribe("X.kln", &doc("f1", "uno"));
        a.sinc(&srv);
        b.sinc(&srv);
        a.borra("X.kln");
        a.sinc(&srv);
        let r = b.sinc(&srv);
        assert_eq!(r.borrados, 1);
        assert!(b.lee("X.kln").is_none());
    }

    #[test]
    fn borrado_contra_edicion_gana_la_edicion() {
        let srv = Falso::nuevo();
        let mut a = Equipo::nuevo("A");
        let mut b = Equipo::nuevo("B");
        a.escribe("X.kln", &doc("f1", "uno"));
        a.sinc(&srv);
        b.sinc(&srv);
        a.borra("X.kln");
        b.escribe("X.kln", &doc("f1", "editado"));
        b.sinc(&srv); // B sube su edición
        a.sinc(&srv); // A (que borró) recibe la versión editada
        assert_eq!(a.lee("X.kln").unwrap(), doc("f1", "editado"));
        // y al revés: edición local contra borrado remoto
        let srv2 = Falso::nuevo();
        let mut c = Equipo::nuevo("C");
        let mut d = Equipo::nuevo("D");
        c.escribe("Y.kln", &doc("f2", "uno"));
        c.sinc(&srv2);
        d.sinc(&srv2);
        c.borra("Y.kln");
        c.sinc(&srv2);
        d.escribe("Y.kln", &doc("f2", "editado"));
        d.sinc(&srv2);
        assert_eq!(d.lee("Y.kln").unwrap(), doc("f2", "editado"));
        c.sinc(&srv2);
        assert_eq!(c.lee("Y.kln").unwrap(), doc("f2", "editado"));
    }

    #[test]
    fn primera_vez_con_mismo_nombre_y_distinto_contenido_deja_copia() {
        let srv = Falso::nuevo();
        let mut a = Equipo::nuevo("A");
        let mut b = Equipo::nuevo("Viejo");
        a.escribe("X.kln", &doc("f1", "de A"));
        b.escribe("X.kln", &doc("f9", "de B"));
        a.sinc(&srv);
        let r = b.sinc(&srv);
        assert_eq!(r.copias.len(), 1);
        assert!(b.lee("X.kln").unwrap().contains("de A"));
        assert!(b.lee(&r.copias[0]).unwrap().contains("de B"));
    }

    #[test]
    fn primera_vez_con_mismo_contenido_no_hace_copias() {
        let srv = Falso::nuevo();
        let mut a = Equipo::nuevo("A");
        let mut b = Equipo::nuevo("B");
        a.escribe("X.kln", &doc("f1", "igual"));
        b.escribe("X.kln", &doc("f1", "igual"));
        a.sinc(&srv);
        let r = b.sinc(&srv);
        assert!(r.copias.is_empty());
        assert_eq!(b.archivos().len(), 1);
    }

    #[test]
    fn marcadores_en_uso_viajan_y_gana_el_del_servidor() {
        let srv = Falso::nuevo();
        let mut a = Equipo::nuevo("A");
        let mut b = Equipo::nuevo("B");
        a.escribe("X.kln.enuso", "{\"equipo\":\"A\"}");
        a.sinc(&srv);
        b.sinc(&srv);
        assert_eq!(b.lee("X.kln.enuso").unwrap(), "{\"equipo\":\"A\"}");
        // los dos cambian el marcador: no se hace copia, manda el servidor
        a.escribe("X.kln.enuso", "{\"equipo\":\"A2\"}");
        b.escribe("X.kln.enuso", "{\"equipo\":\"B2\"}");
        a.sinc(&srv);
        let r = b.sinc(&srv);
        assert!(r.copias.is_empty());
        assert_eq!(b.lee("X.kln.enuso").unwrap(), "{\"equipo\":\"A2\"}");
        assert_eq!(b.archivos().len(), 1);
    }

    #[test]
    fn subcarpetas_y_tildes() {
        let srv = Falso::nuevo();
        let mut a = Equipo::nuevo("A");
        let mut b = Equipo::nuevo("B");
        a.escribe("Cuentos/Árbol niño.kln", &doc("f1", "ñandú"));
        a.sinc(&srv);
        b.sinc(&srv);
        assert_eq!(b.lee("Cuentos/Árbol niño.kln").unwrap(), doc("f1", "ñandú"));
    }

    #[test]
    fn carpeta_borrada_en_el_servidor() {
        let srv = Falso::nuevo();
        let mut a = Equipo::nuevo("A");
        let mut b = Equipo::nuevo("B");
        a.escribe("Sub/Uno.kln", &doc("f1", "1"));
        a.escribe("Sub/Dos.kln", &doc("f2", "2"));
        a.escribe("Otro.kln", &doc("f3", "3"));
        a.escribe("Otro2.kln", &doc("f4", "4"));
        a.sinc(&srv);
        b.sinc(&srv);
        {
            let mut s = srv.0.lock().unwrap();
            s.archivos.retain(|k, _| !k.starts_with("sub/"));
            s.contador += 1;
            let c = s.contador;
            s.eventos.push((c, Cambio::Borrado("Sub".into())));
        }
        let r = b.sinc(&srv);
        assert_eq!(r.borrados, 2, "{:?}", r);
        assert_eq!(b.archivos().len(), 2);
    }

    #[test]
    fn freno_si_faltan_muchos_documentos() {
        let srv = Falso::nuevo();
        let mut a = Equipo::nuevo("A");
        for i in 0..10 {
            a.escribe(&format!("D{}.kln", i), &doc(&format!("f{}", i), "x"));
        }
        a.sinc(&srv);
        for i in 0..6 {
            a.borra(&format!("D{}.kln", i));
        }
        assert_eq!(a.sinc_con(&srv, false).unwrap_err(), ErrSync::Freno);
        assert_eq!(srv.0.lock().unwrap().archivos.len(), 10, "no debe borrar nada del servidor");
        // con permiso explícito, sí
        let r = a.sinc_con(&srv, true).unwrap();
        assert_eq!(r.borrados, 6);
    }

    #[test]
    fn con_pocos_documentos_no_hay_freno() {
        let srv = Falso::nuevo();
        let mut a = Equipo::nuevo("A");
        for i in 0..4 {
            a.escribe(&format!("D{}.kln", i), &doc(&format!("f{}", i), "x"));
        }
        a.sinc(&srv);
        for i in 0..3 {
            a.borra(&format!("D{}.kln", i));
        }
        let r = a.sinc_con(&srv, false).unwrap();
        assert_eq!(r.borrados, 3);
    }

    #[test]
    fn gana_la_edicion_local_si_es_mas_reciente_y_no_hay_copias() {
        let srv = Falso::nuevo();
        let mut a = Equipo::nuevo("PC");
        let mut b = Equipo::nuevo("Mac");
        a.escribe("X.kln", &doc("f1", "base"));
        a.sinc(&srv);
        b.sinc(&srv);
        // A sube su cambio, pero el servidor lo fecha hace una hora
        srv.0.lock().unwrap().tiempo = ahora_ms() - 3_600_000;
        a.escribe("X.kln", &doc("f1", "de A"));
        a.sinc(&srv);
        // B edita ahora (más reciente)
        b.escribe("X.kln", &doc("f1", "de B"));
        let r = b.sinc(&srv);
        assert!(r.copias.is_empty(), "{:?}", r);
        assert!(b.lee("X.kln").unwrap().contains("de B"));
        a.sinc(&srv);
        assert!(a.lee("X.kln").unwrap().contains("de B"));
        assert_eq!(a.archivos().len(), 1);
        assert_eq!(b.archivos().len(), 1);
    }

    #[test]
    fn gana_la_version_del_servidor_si_es_mas_reciente_y_no_hay_copias() {
        let srv = Falso::nuevo();
        let mut a = Equipo::nuevo("PC");
        let mut b = Equipo::nuevo("Mac");
        a.escribe("X.kln", &doc("f1", "base"));
        a.sinc(&srv);
        b.sinc(&srv);
        // A sube su cambio y el servidor lo fecha dentro de una hora (más reciente que lo local de B)
        srv.0.lock().unwrap().tiempo = ahora_ms() + 3_600_000;
        a.escribe("X.kln", &doc("f1", "de A"));
        a.sinc(&srv);
        b.escribe("X.kln", &doc("f1", "de B"));
        let r = b.sinc(&srv);
        assert!(r.copias.is_empty(), "{:?}", r);
        assert!(b.lee("X.kln").unwrap().contains("de A"));
        assert_eq!(b.archivos().len(), 1);
    }

    #[test]
    fn si_las_fechas_estan_muy_cerca_se_guarda_copia() {
        let srv = Falso::nuevo();
        let mut a = Equipo::nuevo("PC");
        let mut b = Equipo::nuevo("Mac");
        a.escribe("X.kln", &doc("f1", "base"));
        a.sinc(&srv);
        b.sinc(&srv);
        srv.0.lock().unwrap().tiempo = ahora_ms();
        a.escribe("X.kln", &doc("f1", "de A"));
        a.sinc(&srv);
        b.escribe("X.kln", &doc("f1", "de B"));
        let r = b.sinc(&srv);
        assert_eq!(r.copias.len(), 1, "{:?}", r);
        assert!(b.lee("X.kln").unwrap().contains("de A"));
    }

    #[test]
    fn carpeta_inexistente_no_borra_nada() {
        let srv = Falso::nuevo();
        let mut a = Equipo::nuevo("A");
        a.escribe("X.kln", &doc("f1", "uno"));
        a.sinc(&srv);
        fs::remove_dir_all(&a.dir).unwrap();
        assert!(a.sinc_con(&srv, false).is_err());
        assert_eq!(srv.0.lock().unwrap().archivos.len(), 1);
    }

    #[test]
    fn archivos_ajenos_se_ignoran() {
        let srv = Falso::nuevo();
        let mut a = Equipo::nuevo("A");
        a.escribe("notas.txt", "hola");
        a.escribe("X.kln.123.4.tmp", "tmp");
        a.escribe("Plantillas/P.kln", &doc("f1", "plantilla"));
        a.sinc(&srv);
        assert_eq!(srv.0.lock().unwrap().archivos.len(), 0);
    }

    #[test]
    fn error_de_red_no_cambia_nada() {
        struct SinRed;
        impl Proveedor for SinRed {
            fn listar(&mut self, _: Option<&str>) -> Result<Listado, ErrSync> { Err(ErrSync::Red("sin internet".into())) }
            fn bajar(&mut self, _: &str) -> Result<(Vec<u8>, String), ErrSync> { unreachable!() }
            fn subir(&mut self, _: &str, _: &[u8], _: Option<&str>) -> Result<String, ErrSync> { unreachable!() }
            fn borrar(&mut self, _: &str, _: &str) -> Result<(), ErrSync> { unreachable!() }
        }
        let mut a = Equipo::nuevo("A");
        a.escribe("X.kln", &doc("f1", "uno"));
        let mut p = SinRed;
        let r = ciclo(&a.dir, &mut p, &mut a.st, "A", &|f: &mut dyn FnMut()| f(), &mut a.cache, false);
        assert_eq!(r.unwrap_err(), ErrSync::Red("sin internet".into()));
        assert_eq!(a.lee("X.kln").unwrap(), doc("f1", "uno"));
    }

    #[test]
    fn conflicto_al_subir_se_resuelve_en_el_siguiente_ciclo() {
        // B edita justo cuando A ya subió otra versión que B todavía no vio
        let srv = Falso::nuevo();
        let mut a = Equipo::nuevo("A");
        let mut b = Equipo::nuevo("B");
        a.escribe("X.kln", &doc("f1", "base"));
        a.sinc(&srv);
        b.sinc(&srv);
        a.escribe("X.kln", &doc("f1", "de A"));
        a.sinc(&srv);
        b.escribe("X.kln", &doc("f1", "de B"));
        // B sincroniza: ve el cambio de A y B a la vez → copia, nada se pierde
        let r = b.sinc(&srv);
        assert_eq!(r.copias.len(), 1);
    }


    struct Host {
        carpeta: PathBuf,
        avisos: Mutex<Vec<String>>,
    }
    impl Anfitrion for Host {
        fn bloquear(&self, f: &mut dyn FnMut()) {
            f();
        }
        fn carpeta(&self) -> PathBuf {
            self.carpeta.clone()
        }
        fn equipo(&self) -> String {
            "Prueba".into()
        }
        fn avisar(&self, info: &InfoSync) {
            self.avisos.lock().unwrap().push(info.estado.clone());
        }
    }

    #[test]
    fn servicio_guarda_estado_por_cuenta_y_avisa() {
        let srv = Falso::nuevo();
        let a = Equipo::nuevo("A");
        a.escribe("X.kln", &doc("f1", "uno"));
        let datos = std::env::temp_dir().join(format!("kl-serv-{}", std::process::id()));
        let _ = fs::remove_dir_all(&datos);
        fs::create_dir_all(&datos).unwrap();
        let serv = Servicio::nuevo(datos.clone());
        let host = Host { carpeta: a.dir.clone(), avisos: Mutex::new(vec![]) };
        let mut p = srv.clone();
        let mut cache = Cache::new();
        let r = una_vez_con(&serv, &host, &mut p, &mut cache, "cuenta1");
        assert_eq!(r.as_ref().unwrap().subidos, 1);
        registrar_resultado(&serv, &host, &r);
        assert_eq!(serv.info_actual().estado, "al_dia");
        assert!(serv.info_actual().ultimo_ms.is_some());
        // segundo ciclo con la misma cuenta: nada que subir
        let r = una_vez_con(&serv, &host, &mut p, &mut cache, "cuenta1");
        assert!(!r.unwrap().hubo_cambios());
        // otra cuenta (servidor vacío): parte de cero y vuelve a subir
        let srv2 = Falso::nuevo();
        let mut p2 = srv2.clone();
        let r = una_vez_con(&serv, &host, &mut p2, &mut cache, "cuenta2");
        assert_eq!(r.unwrap().subidos, 1);
        // errores se reflejan
        registrar_resultado(&serv, &host, &Err(ErrSync::Red("x".into())));
        assert_eq!(serv.info_actual().estado, "sin_conexion");
        registrar_resultado(&serv, &host, &Err(ErrSync::Freno));
        assert_eq!(serv.info_actual().estado, "freno");
        assert_eq!(host.avisos.lock().unwrap().len(), 3);
    }

    #[test]
    fn nombre_por_defecto_doc_y_numeros() {
        let a = Equipo::nuevo("N");
        assert_eq!(crate::almacen::nombre_libre(&a.dir, "doc"), "doc");
        a.escribe("doc.kln", &doc("f1", "x"));
        assert_eq!(crate::almacen::nombre_libre(&a.dir, "doc"), "doc (2)");
        a.escribe("doc (2).kln", &doc("f2", "x"));
        assert_eq!(crate::almacen::nombre_libre(&a.dir, "doc"), "doc (3)");
        assert_eq!(crate::almacen::limpiar_nombre(""), "doc");
    }

    #[test]
    fn modo_manual_solo_sincroniza_si_se_pide() {
        let datos = std::env::temp_dir().join(format!("kl-manual-{}", std::process::id()));
        let _ = fs::remove_dir_all(&datos);
        fs::create_dir_all(&datos).unwrap();
        let serv = Servicio::nuevo(datos.clone());
        assert!(!serv.manual.load(Ordering::SeqCst));
        assert!(serv.debe_sincronizar(), "automático: siempre");
        serv.poner_manual(true);
        assert!(datos.join("sync-manual").exists());
        assert!(!serv.debe_sincronizar(), "manual: sin pedido, no");
        serv.despertar_ya(); // guardar no despierta en manual
        assert!(!serv.despertar.load(Ordering::SeqCst));
        assert!(!serv.debe_sincronizar());
        serv.pedir();
        assert!(serv.debe_sincronizar(), "manual: con pedido, sí (una vez)");
        assert!(!serv.debe_sincronizar(), "y el pedido se gasta");
        // se recuerda al volver a abrir el programa
        let otra = Servicio::nuevo(datos.clone());
        assert!(otra.manual.load(Ordering::SeqCst));
        assert!(otra.info_actual().manual);
        // volver a automático pide un ciclo
        otra.poner_manual(false);
        assert!(!datos.join("sync-manual").exists());
        assert!(otra.debe_sincronizar());
        assert!(!otra.info_actual().manual);
    }

    #[test]
    fn id_de_cuenta_es_corto_y_estable() {
        assert_eq!(id_de_cuenta("abcdefghijklmnopqrstuvwxyz"), "opqrstuvwxyz".chars().rev().take(12).collect::<Vec<_>>().into_iter().rev().collect::<String>());
        assert_eq!(id_de_cuenta("corto"), "corto");
    }


    #[test]
    fn tildes_en_dos_formas_son_el_mismo_archivo() {
        // «título» con í sola (NFC) y con i + acento (NFD), como en algunos Mac
        let nfc_n = "Sin t\u{ed}tulo.kln";
        let nfd_n = "Sin ti\u{301}tulo.kln";
        assert_ne!(nfc_n, nfd_n);
        let srv = Falso::nuevo();
        let mut a = Equipo::nuevo("PC");
        let mut b = Equipo::nuevo("Mac");
        a.escribe(nfc_n, &doc("f1", "del PC"));
        a.sinc(&srv);
        // en la Mac ya existe el suyo, guardado con la otra forma de tilde y distinto contenido
        fs::write(b.dir.join(nfd_n), doc("f9", "de la Mac")).unwrap();
        let r = b.sinc(&srv);
        assert_eq!(r.errores.len(), 0, "{:?}", r);
        b.sinc(&srv); // sube la copia de conflicto
        let otra = b.sinc(&srv);
        assert!(!otra.hubo_cambios(), "no debe quedar dando vueltas: {:?}", otra);
        // el servidor no debe tener dos archivos «distintos» por la tilde
        let n_srv = srv.0.lock().unwrap().archivos.len();
        assert!(n_srv <= 2, "{}", n_srv); // el del PC y, si hubo conflicto, la copia
        // y el contenido de la Mac no se perdió
        let mut hay_mac = false;
        let mut cuantos = 0;
        for e in fs::read_dir(&b.dir).unwrap().filter_map(|e| e.ok()) {
            cuantos += 1;
            if fs::read_to_string(e.path()).map(|t| t.contains("de la Mac")).unwrap_or(false) {
                hay_mac = true;
            }
        }
        assert!(hay_mac, "se perdió lo de la Mac");
        assert_eq!(cuantos, 2, "debe haber el documento y una copia");
    }

    #[test]
    fn tildes_mismo_contenido_no_hacen_copias() {
        let nfc_n = "Sin t\u{ed}tulo.kln";
        let nfd_n = "Sin ti\u{301}tulo.kln";
        let srv = Falso::nuevo();
        let mut a = Equipo::nuevo("PC");
        let mut b = Equipo::nuevo("Mac");
        a.escribe(nfc_n, &doc("f1", "igual"));
        a.sinc(&srv);
        fs::write(b.dir.join(nfd_n), doc("f1", "igual")).unwrap();
        let r = b.sinc(&srv);
        assert!(r.copias.is_empty());
        assert_eq!(b.archivos().len(), 1);
    }

    #[test]
    fn estado_se_guarda_y_se_recupera() {
        let d = std::env::temp_dir().join(format!("kl-est-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let mut st = EstadoSync::default();
        st.carpeta = "C".into();
        st.cursor = Some("abc".into());
        st.archivos.insert("x.kln".into(), Base { ruta: "X.kln".into(), rev: "r1".into(), huella: u64::MAX });
        let p = d.join("sync-estado.json");
        guardar_estado(&p, &st);
        let l = cargar_estado(&p);
        assert_eq!(l.archivos["x.kln"].huella, u64::MAX);
        assert_eq!(l.cursor.as_deref(), Some("abc"));
    }
}
