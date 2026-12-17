// Kataline — lógica de archivos (la «cocina»).
// Equivale a lo que hacía main.js en Electron 0.2.0. No depende de Tauri: así se prueba aquí
// con `cargo test` sin abrir ninguna ventana.
//
// Modelo: cada documento es un archivo «Nombre.kln» (texto JSON legible con el Bloc de notas).
// «Mis Katalines» es solo el lugar donde se crean los documentos nuevos y donde empiezan los
// diálogos. Un registro local (config.json) dice qué archivo corresponde a cada documento.

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::fs;
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const FORMATO: &str = "Kataline";
pub const VERSION: f64 = 1.0;
pub const EXT: &str = ".kln";
pub const NOMBRE_CARPETA: &str = "Mis Katalines";

type R<T> = Result<T, String>;

fn e2s<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

// ---------------------------------------------------------------------------
// Rutas
// ---------------------------------------------------------------------------

/// Hace la ruta absoluta y resuelve «.» y «..» sin tocar el disco (como path.resolve).
pub fn normalizar(p: &Path) -> PathBuf {
    let base = if p.is_absolute() {
        PathBuf::new()
    } else {
        std::env::current_dir().unwrap_or_default()
    };
    let mut out = PathBuf::new();
    for c in base.components().chain(p.components()) {
        match c {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            otro => out.push(otro.as_os_str()),
        }
    }
    out
}

pub fn plataforma() -> &'static str {
    if cfg!(target_os = "windows") {
        "win32"
    } else if cfg!(target_os = "macos") {
        "darwin"
    } else {
        "linux"
    }
}

fn comps(p: &Path) -> Vec<String> {
    normalizar(p)
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect()
}

pub fn nombre_base_de(p: &Path) -> String {
    p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
}

// ---------------------------------------------------------------------------
// Nombres de archivo
// ---------------------------------------------------------------------------

pub fn limpiar_nombre(n: &str) -> String {
    let reemplazado: String = n
        .chars()
        .map(|c| match c {
            '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => ' ',
            c if (c as u32) < 0x20 => ' ',
            c => c,
        })
        .collect();
    let mut s = reemplazado.split_whitespace().collect::<Vec<_>>().join(" ");
    s = s.trim_end_matches(|c| c == '.' || c == ' ').to_string();
    if s.chars().count() > 120 {
        s = s.chars().take(120).collect::<String>().trim().to_string();
    }
    if s.is_empty() {
        return NOMBRE_VACIO.to_string();
    }
    let min = s.to_lowercase();
    let reservado = matches!(min.as_str(), "con" | "prn" | "aux" | "nul")
        || ((min.starts_with("com") || min.starts_with("lpt"))
            && min.len() == 4
            && min.chars().nth(3).map_or(false, |c| ('1'..='9').contains(&c)));
    if reservado {
        return format!("_{}", s);
    }
    s
}

pub fn titulo_de_arbol(doc: &Value) -> String {
    let html = doc.get("html").and_then(|h| h.as_str()).unwrap_or("");
    let mut sin = String::new();
    let mut dentro = false;
    for c in html.chars() {
        match c {
            '<' => dentro = true,
            '>' if dentro => dentro = false,
            c if !dentro => sin.push(c),
            _ => {}
        }
    }
    let t = sin
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">");
    let t = t.trim();
    if t.is_empty() {
        NOMBRE_VACIO.to_string()
    } else {
        t.to_string()
    }
}

/// Nombre de archivo cuando no hay nada mejor. Es corto y no depende del idioma.
pub const NOMBRE_VACIO: &str = "doc";

/// «doc», «doc (2)», «doc (3)»… el primero que no exista ya en la carpeta.
pub fn nombre_libre(dir: &Path, base: &str) -> String {
    let mut nombre = base.to_string();
    let mut i = 2;
    while dir.join(format!("{}{}", nombre, EXT)).exists() {
        nombre = format!("{} ({})", base, i);
        i += 1;
    }
    nombre
}

/// Añade «.kln» si el nombre elegido no lo trae.
pub fn con_extension(mut p: String) -> String {
    if !p.to_lowercase().ends_with(EXT) {
        p.push_str(EXT);
    }
    p
}

fn es_verdadero(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().map_or(true, |x| x != 0.0),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

// ---------------------------------------------------------------------------
// Fecha (ISO 8601, sin librerías)
// ---------------------------------------------------------------------------

pub fn iso_de_ms(ms: i64) -> String {
    let dias = ms.div_euclid(86_400_000);
    let resto = ms.rem_euclid(86_400_000);
    // días desde 1970-01-01 → fecha civil (algoritmo de H. Hinnant)
    let z = dias + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}Z",
        y,
        m,
        d,
        resto / 3_600_000,
        (resto / 60_000) % 60,
        (resto / 1000) % 60,
        resto % 1000
    )
}

fn ahora_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn base36(mut n: u64) -> String {
    if n == 0 {
        return "0".into();
    }
    let dig = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut v = Vec::new();
    while n > 0 {
        v.push(dig[(n % 36) as usize]);
        n /= 36;
    }
    v.reverse();
    String::from_utf8(v).unwrap()
}

/// Texto que devuelve `set` cuando el archivo del disco cambió desde que Kataline lo leyó.
pub const CAMBIO_EXTERNO: &str = "CAMBIO_EXTERNO";

/// Un marcador «en edición» sigue vigente si su último latido tiene menos de 10 minutos.
const VIGENCIA_MARCA_MS: u64 = 10 * 60 * 1000;

/// Huella de un contenido (FNV-1a de 64 bits): sirve para saber si el archivo cambió, no para seguridad.
pub fn huella(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// Archivo marcador «en edición» de un documento: el mismo nombre más «.enuso».
fn ruta_marca(p: &Path) -> PathBuf {
    let mut n = p.as_os_str().to_os_string();
    n.push(".enuso");
    PathBuf::from(n)
}

static CONTADOR_ID: AtomicU64 = AtomicU64::new(0);

pub fn nuevo_id() -> String {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    let mut h = RandomState::new().build_hasher();
    h.write_u64(ahora_ms() as u64);
    h.write_u64(CONTADOR_ID.fetch_add(1, Ordering::SeqCst));
    let aleatorio = base36(h.finish());
    let aleatorio: String = aleatorio.chars().take(8).collect();
    format!("f{}{}", base36(ahora_ms() as u64), aleatorio)
}

// ---------------------------------------------------------------------------
// Formato .kln
// ---------------------------------------------------------------------------

/// Arma el contenido del archivo. El orden de las claves importa: la cabecera
/// («formato», «version», «id», «guardado», «color») debe quedar en los primeros 4096 bytes.
pub fn a_kln(fid: &str, datos: &Value) -> Value {
    let mut m = Map::new();
    m.insert("formato".into(), json!(FORMATO));
    m.insert("version".into(), json!(1));
    m.insert("id".into(), json!(fid));
    m.insert("guardado".into(), json!(iso_de_ms(ahora_ms())));
    if let Some(c) = datos.get("color") {
        m.insert("color".into(), c.clone());
    }
    let cats = datos.get("categories");
    m.insert(
        "categorias".into(),
        if es_verdadero(cats) { cats.unwrap().clone() } else { json!([]) },
    );
    let est = datos.get("styles");
    m.insert(
        "estilos".into(),
        if es_verdadero(est) { est.unwrap().clone() } else { Value::Null },
    );
    m.insert("documento".into(), datos.get("doc").cloned().unwrap_or(Value::Null));
    Value::Object(m)
}

pub fn leer_kln_texto(texto: &str, nombre_base: &str) -> R<(Option<String>, Value)> {
    let texto = texto.trim_start_matches('\u{feff}');
    let obj: Value = serde_json::from_str(texto)
        .map_err(|_| "El archivo está dañado o no es un documento de Kataline.".to_string())?;
    if obj.get("formato").and_then(|f| f.as_str()) != Some(FORMATO) {
        return Err("Este archivo no es un documento de Kataline.".into());
    }
    match obj.get("version").and_then(|v| v.as_f64()) {
        Some(v) if v <= VERSION => {}
        _ => return Err("Este archivo fue creado con una versión más nueva de Kataline.".into()),
    }
    let doc = match obj.get("documento") {
        Some(d) if d.is_object() || d.is_array() => d.clone(),
        _ => return Err("El archivo no contiene ningún documento.".into()),
    };
    let id = obj.get("id").and_then(|i| i.as_str()).map(|s| s.to_string());
    let mut data = Map::new();
    data.insert("doc".into(), doc);
    if let Some(c) = obj.get("color") {
        data.insert("color".into(), c.clone());
    }
    data.insert("name".into(), json!(nombre_base));
    if let Some(c) = obj.get("categorias") {
        data.insert("categories".into(), c.clone());
    }
    if let Some(s) = obj.get("estilos") {
        data.insert("styles".into(), s.clone());
    }
    Ok((id, Value::Object(data)))
}

/// Copia el contenido de un .kln cambiándole el «id» (para copias de conflicto: dos archivos no
/// pueden compartir el mismo documento). Devuelve None si no es un .kln legible.
pub fn con_id_nuevo(bytes: &[u8]) -> Option<Vec<u8>> {
    let t = std::str::from_utf8(bytes).ok()?;
    let mut v: Value = serde_json::from_str(t.trim_start_matches('\u{feff}')).ok()?;
    let o = v.as_object_mut()?;
    if o.contains_key("id") {
        o.insert("id".into(), json!(nuevo_id()));
    }
    serde_json::to_string_pretty(&v).ok().map(|s| s.into_bytes())
}

pub fn leer_kln_archivo(p: &Path) -> R<(Option<String>, Value)> {
    let bytes = fs::read(p).map_err(e2s)?;
    leer_kln_texto(&String::from_utf8_lossy(&bytes), &nombre_base_de(p))
}

/// Busca `"clave": "valor"` en el texto (como la expresión regular de Electron).
fn valor_cadena(t: &str, clave: &str) -> Option<String> {
    let patron = format!("\"{}\"", clave);
    let mut desde = 0;
    while let Some(i) = t[desde..].find(&patron) {
        let mut resto = &t[desde + i + patron.len()..];
        resto = resto.trim_start();
        if let Some(r) = resto.strip_prefix(':') {
            let r = r.trim_start();
            if let Some(r) = r.strip_prefix('"') {
                if let Some(fin) = r.find('"') {
                    if fin > 0 {
                        return Some(r[..fin].to_string());
                    }
                }
            }
        }
        desde += i + patron.len();
    }
    None
}

pub struct Cabecera {
    pub id: Option<String>,
    pub color: Option<String>,
}

/// Lectura rápida (solo el principio del archivo): código y color.
pub fn leer_cabecera(p: &Path) -> R<Option<Cabecera>> {
    let mut f = fs::File::open(p).map_err(e2s)?;
    let mut buf = vec![0u8; 4096];
    let mut n = 0;
    while n < buf.len() {
        let k = f.read(&mut buf[n..]).map_err(e2s)?;
        if k == 0 {
            break;
        }
        n += k;
    }
    let t = String::from_utf8_lossy(&buf[..n]).into_owned();
    let t = t.trim_start_matches('\u{feff}');
    if valor_cadena(t, "formato").as_deref() != Some(FORMATO) {
        return Ok(None);
    }
    Ok(Some(Cabecera {
        id: valor_cadena(t, "id"),
        color: valor_cadena(t, "color"),
    }))
}

// ---------------------------------------------------------------------------
// Escritura segura
// ---------------------------------------------------------------------------

static CONTADOR_TMP: AtomicU64 = AtomicU64::new(0);

/// Escribe en un archivo temporal y lo renombra encima del destino: si algo falla
/// a medias, el archivo anterior queda intacto.
pub fn escribir_atomico(destino: &Path, texto: &str) -> R<()> {
    if let Some(par) = destino.parent() {
        fs::create_dir_all(par).map_err(e2s)?;
    }
    let n = CONTADOR_TMP.fetch_add(1, Ordering::SeqCst);
    let mut nombre = destino.as_os_str().to_os_string();
    nombre.push(format!(".{}.{}.tmp", std::process::id(), n));
    let tmp = PathBuf::from(nombre);
    {
        let mut f = fs::File::create(&tmp).map_err(e2s)?;
        let r = f.write_all(texto.as_bytes()).and_then(|_| f.sync_all());
        if let Err(e) = r {
            drop(f);
            let _ = fs::remove_file(&tmp);
            return Err(e2s(e));
        }
    }
    let mut ultimo = String::new();
    for i in 0..6u64 {
        match fs::rename(&tmp, destino) {
            Ok(()) => return Ok(()),
            Err(e) => {
                ultimo = e2s(e);
                std::thread::sleep(Duration::from_millis(80 * (i + 1)));
            }
        }
    }
    let _ = fs::remove_file(&tmp);
    Err(ultimo)
}

pub fn se_puede_escribir(dir: &Path) -> bool {
    if fs::create_dir_all(dir).is_err() {
        return false;
    }
    let prueba = dir.join(format!(".prueba-{}", std::process::id()));
    if fs::write(&prueba, "ok").is_err() {
        return false;
    }
    fs::remove_file(&prueba).is_ok()
}

fn leer_json(archivo: &Path) -> R<Option<Value>> {
    match fs::read(archivo) {
        Ok(b) => {
            let t = String::from_utf8_lossy(&b).into_owned();
            // si está dañado, error: nunca se toma como «vacío»
            serde_json::from_str(t.trim_start_matches('\u{feff}'))
                .map(Some)
                .map_err(|e| format!("Archivo dañado ({}): {}", archivo.display(), e))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e2s(e)),
    }
}

// ---------------------------------------------------------------------------
// Claves «colección/código»
// ---------------------------------------------------------------------------

fn seg_valido(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 80
        && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

fn partes_clave(clave: &str) -> R<(String, String)> {
    let p: Vec<&str> = clave.split('/').collect();
    if p.len() != 2 || !p.iter().all(|s| seg_valido(s)) {
        return Err(format!("Clave no válida: {}", clave));
    }
    Ok((p[0].to_string(), p[1].to_string()))
}

// ---------------------------------------------------------------------------
// Configuración local
// ---------------------------------------------------------------------------

#[derive(Default, Serialize, Deserialize, Clone)]
struct Config {
    #[serde(default)]
    folder: Option<String>,
    #[serde(default)]
    archivos: BTreeMap<String, String>,
    #[serde(default)]
    migrado: bool,
}

/// Lugares que el programa necesita saber (los calcula lib.rs según el sistema).
#[derive(Clone)]
pub struct Entorno {
    /// Carpeta de datos del programa (config.json y estado/): local por equipo.
    pub datos: PathBuf,
    /// Dónde van «Mis Katalines» por defecto.
    pub carpeta_pred: PathBuf,
    /// Si la anterior no se puede escribir: Documentos/Mis Katalines.
    pub carpeta_alt: PathBuf,
    /// Carpeta de las primeras pruebas (biblioteca interna «Kataline-datos»).
    pub carpeta_vieja: PathBuf,
}

pub struct Almacen {
    datos: PathBuf,
    pub carpeta: PathBuf,
    uso_alternativa: bool,
    aviso_migracion: usize,
    cfg: Config,
    pendientes: HashSet<String>,
    insensible: bool,
    rutas_prueba: Option<VecDeque<Value>>,
    vieja: PathBuf,
    /// «Huella» del contenido que esta sesión leyó o escribió por última vez de cada documento:
    /// si al guardar el archivo del disco ya es otro (Dropbox trajo cambios de otro equipo), no se pisa.
    huellas: HashMap<String, u64>,
    /// Identificador de esta sesión del programa (para reconocer sus propios marcadores «en edición»).
    sesion: String,
    /// Marcadores «en edición» que esta sesión tiene puestos (código del documento → archivo marcador).
    marcas: HashMap<String, PathBuf>,
}

impl Almacen {
    pub fn nuevo(env: Entorno) -> Almacen {
        let rutas_prueba = std::env::var("KATALINE_TEST_PATHS")
            .ok()
            .and_then(|t| serde_json::from_str::<Vec<Value>>(&t).ok())
            .map(VecDeque::from);
        let mut a = Almacen {
            datos: env.datos.clone(),
            carpeta: PathBuf::new(),
            uso_alternativa: false,
            aviso_migracion: 0,
            cfg: Config::default(),
            pendientes: HashSet::new(),
            insensible: cfg!(any(target_os = "windows", target_os = "macos")),
            rutas_prueba,
            vieja: env.carpeta_vieja.clone(),
            huellas: HashMap::new(),
            sesion: format!("{}-{}", std::process::id(), nuevo_id()),
            marcas: HashMap::new(),
        };
        a.elegir_carpeta_inicial(&env);
        a.convertir_biblioteca_vieja();
        a
    }

    fn ruta_config(&self) -> PathBuf {
        self.datos.join("config.json")
    }
    fn dir_estado(&self) -> PathBuf {
        self.datos.join("estado")
    }

    fn leer_config(&self) -> Config {
        fs::read(self.ruta_config())
            .ok()
            .and_then(|b| serde_json::from_slice::<Config>(&b).ok())
            .unwrap_or_default()
    }

    fn guardar_config(&self) {
        let texto = serde_json::to_string_pretty(&self.cfg).unwrap_or_else(|_| "{}".into());
        if let Err(e) = escribir_atomico(&self.ruta_config(), &texto) {
            eprintln!("No se pudo guardar la configuración: {}", e);
        }
    }

    fn elegir_carpeta_inicial(&mut self, env: &Entorno) {
        self.cfg = self.leer_config();
        if let Some(f) = self.cfg.folder.clone() {
            if !f.is_empty() && se_puede_escribir(Path::new(&f)) {
                self.carpeta = PathBuf::from(f);
                return;
            }
        }
        if se_puede_escribir(&env.carpeta_pred) {
            self.carpeta = env.carpeta_pred.clone();
            return;
        }
        self.carpeta = env.carpeta_alt.clone();
        self.uso_alternativa = true;
        se_puede_escribir(&self.carpeta);
    }

    // --- registro -----------------------------------------------------------

    fn igual(&self, a: &str, b: &str) -> bool {
        if self.insensible {
            a.to_lowercase() == b.to_lowercase()
        } else {
            a == b
        }
    }

    pub fn mismo_archivo(&self, a: &Path, b: &Path) -> bool {
        let (a, b) = (normalizar(a), normalizar(b));
        self.igual(&a.to_string_lossy(), &b.to_string_lossy())
    }

    fn relativa(&self, base: &Path, p: &Path) -> Option<Vec<String>> {
        let (b, q) = (comps(base), comps(p));
        if q.len() <= b.len() {
            return None;
        }
        for i in 0..b.len() {
            if !self.igual(&b[i], &q[i]) {
                return None;
            }
        }
        Some(q[b.len()..].to_vec())
    }

    /// Dentro de «Mis Katalines» se guarda relativa («@/…», así viaja con la carpeta); fuera, absoluta.
    fn a_referencia(&self, p: &Path) -> String {
        match self.relativa(&self.carpeta, p) {
            Some(r) => format!("@/{}", r.join("/")),
            None => p.to_string_lossy().into_owned(),
        }
    }

    fn de_referencia(&self, r: &str) -> PathBuf {
        match r.strip_prefix("@/") {
            Some(resto) => {
                let mut x = self.carpeta.clone();
                for s in resto.split('/') {
                    if !s.is_empty() && s != ".." {
                        x.push(s);
                    }
                }
                x
            }
            None => PathBuf::from(r),
        }
    }

    pub fn ruta_de(&self, fid: &str) -> Option<PathBuf> {
        self.cfg.archivos.get(fid).map(|r| self.de_referencia(r))
    }

    fn fid_de_ruta(&self, p: &Path) -> Option<String> {
        for (fid, r) in &self.cfg.archivos {
            if self.mismo_archivo(&self.de_referencia(r), p) {
                return Some(fid.clone());
            }
        }
        None
    }

    fn registrar(&mut self, fid: &str, p: &Path) {
        // Si otro documento apuntaba a este mismo archivo, deja de hacerlo (el nuevo lo reemplaza)
        let otros: Vec<String> = self
            .cfg
            .archivos
            .iter()
            .filter(|(o, r)| o.as_str() != fid && self.mismo_archivo(&self.de_referencia(r), p))
            .map(|(o, _)| o.clone())
            .collect();
        for o in otros {
            self.cfg.archivos.remove(&o);
        }
        let r = self.a_referencia(p);
        self.cfg.archivos.insert(fid.to_string(), r);
        self.guardar_config();
    }

    /// Código para un archivo: el del registro; si no está registrado, el que trae dentro
    /// (si ya lo usa otro archivo —una copia hecha en el Explorador— se le da uno nuevo).
    fn asignar_id(&mut self, p: &Path, id_interno: Option<String>) -> String {
        if let Some(reg) = self.fid_de_ruta(p) {
            return reg;
        }
        let mut fid = id_interno.filter(|s| !s.is_empty());
        if let Some(f) = &fid {
            if let Some(r) = self.ruta_de(f) {
                if r.exists() && !self.mismo_archivo(&r, p) {
                    fid = None;
                }
            }
        }
        let fid = fid.unwrap_or_else(nuevo_id);
        self.registrar(&fid, p);
        fid
    }

    // --- búsqueda -----------------------------------------------------------

    fn buscar_kln(&self, dir: &Path, profundidad: u32, salida: &mut Vec<PathBuf>) {
        if profundidad > 4 {
            return;
        }
        let mut entradas: Vec<fs::DirEntry> = match fs::read_dir(dir) {
            Ok(rd) => rd.filter_map(|e| e.ok()).collect(),
            Err(_) => return,
        };
        entradas.sort_by_key(|e| e.file_name());
        for en in entradas {
            let nombre = en.file_name().to_string_lossy().into_owned();
            if nombre.starts_with('.') {
                continue;
            }
            let p = en.path();
            let tipo = match en.file_type() {
                Ok(t) => t,
                Err(_) => continue,
            };
            if tipo.is_dir() {
                if nombre == "Plantillas" {
                    continue;
                }
                self.buscar_kln(&p, profundidad + 1, salida);
            } else if nombre.to_lowercase().ends_with(EXT) {
                salida.push(p);
            }
        }
    }

    fn buscar_por_id(&self, fid: &str) -> Option<PathBuf> {
        let mut todos = Vec::new();
        self.buscar_kln(&self.carpeta, 0, &mut todos);
        for p in todos {
            if let Ok(Some(h)) = leer_cabecera(&p) {
                if h.id.as_deref() == Some(fid) {
                    return Some(p);
                }
            }
        }
        None
    }

    /// Archivos que Kataline conoce: los registrados que aún existen + los .kln de «Mis Katalines».
    fn archivos_conocidos(&self) -> Vec<PathBuf> {
        let mut rutas: Vec<PathBuf> = Vec::new();
        for r in self.cfg.archivos.values() {
            let p = self.de_referencia(r);
            if p.exists() && !rutas.iter().any(|x| self.mismo_archivo(x, &p)) {
                rutas.push(p);
            }
        }
        let mut en_carpeta = Vec::new();
        self.buscar_kln(&self.carpeta, 0, &mut en_carpeta);
        for p in en_carpeta {
            if !rutas.iter().any(|x| self.mismo_archivo(x, &p)) {
                rutas.push(p);
            }
        }
        rutas
    }

    fn ruta_auxiliar(&self, col: &str, id: &str) -> R<PathBuf> {
        match col {
            "kataline" => Ok(self.dir_estado().join(format!("{}.json", id))),
            "kataline_templates" => Ok(self.carpeta.join("Plantillas").join(format!("{}.json", id))),
            _ => Err(format!("Colección no válida: {}", col)),
        }
    }

    // --- operaciones que usa la página -------------------------------------

    pub fn get(&mut self, clave: &str) -> R<Value> {
        let (col, id) = partes_clave(clave)?;
        if col != "kataline_files" {
            return Ok(leer_json(&self.ruta_auxiliar(&col, &id)?)?.unwrap_or(Value::Null));
        }
        let mut p = self.ruta_de(&id);
        if p.as_ref().map_or(true, |x| !x.exists()) {
            // ¿Lo movieron o renombraron dentro de «Mis Katalines»?
            match self.buscar_por_id(&id) {
                None => return Ok(Value::Null),
                Some(h) => {
                    self.registrar(&id, &h);
                    p = Some(h);
                }
            }
        }
        let p = p.unwrap();
        // Solo se anota la primera lectura de la sesión: leer otra vez un documento que ya está abierto
        // no debe esconder un cambio hecho fuera. Al cerrarlo (marca_soltar) se olvida.
        if let Ok(b) = fs::read(&p) {
            self.huellas.entry(id.clone()).or_insert_with(|| huella(&b));
        }
        Ok(leer_kln_archivo(&p)?.1)
    }

    pub fn set(&mut self, clave: &str, datos: &Value) -> R<Value> {
        let (col, id) = partes_clave(clave)?;
        if col != "kataline_files" {
            let destino = self.ruta_auxiliar(&col, &id)?;
            let texto = serde_json::to_string(datos).map_err(e2s)?;
            escribir_atomico(&destino, &texto)?;
            return Ok(json!(true));
        }
        if !es_verdadero(datos.get("doc")) {
            return Err("Documento vacío".into());
        }
        let mut p = self.ruta_de(&id);
        match &p {
            None => {
                let nombre = match datos.get("name") {
                    Some(Value::String(s)) if !s.is_empty() => s.clone(),
                    _ => titulo_de_arbol(&datos["doc"]),
                };
                let nuevo = self.ruta_unica(&self.carpeta.clone(), &limpiar_nombre(&nombre));
                self.registrar(&id, &nuevo);
                p = Some(nuevo);
            }
            Some(actual) => {
                if !actual.exists() && !self.pendientes.contains(&id) {
                    if let Some(h) = self.buscar_por_id(&id) {
                        self.registrar(&id, &h);
                        p = Some(h);
                    }
                }
            }
        }
        let texto = serde_json::to_string_pretty(&a_kln(&id, datos)).map_err(e2s)?;
        let destino = p.unwrap();
        // Si el archivo del disco ya no es el que Kataline leyó o escribió (por ejemplo, Dropbox trajo
        // cambios de otro equipo), no se pisa en silencio: la página le pregunta a la persona.
        if destino.exists() && !self.pendientes.contains(&id) {
            if let (Some(esperada), Ok(b)) = (self.huellas.get(&id), fs::read(&destino)) {
                if huella(&b) != *esperada {
                    return Err(CAMBIO_EXTERNO.into());
                }
            }
        }
        escribir_atomico(&destino, &texto)?;
        self.huellas.insert(id.clone(), huella(texto.as_bytes()));
        self.pendientes.remove(&id);
        Ok(json!(true))
    }

    pub fn del(&mut self, clave: &str) -> R<Value> {
        let (col, id) = partes_clave(clave)?;
        if col == "kataline_files" {
            // Nunca se borra el archivo del usuario: solo se olvida
            self.cfg.archivos.remove(&id);
            self.guardar_config();
            return Ok(json!(true));
        }
        let destino = self.ruta_auxiliar(&col, &id)?;
        match fs::remove_file(&destino) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e2s(e)),
        }
        Ok(json!(true))
    }

    pub fn list(&mut self, coleccion: &str) -> R<Value> {
        let mut salida = Vec::new();
        if coleccion == "kataline_files" {
            for p in self.archivos_conocidos() {
                match leer_kln_archivo(&p) {
                    Ok((id, data)) => {
                        let fid = self.asignar_id(&p, id);
                        salida.push(json!({ "id": fid, "data": data }));
                    }
                    Err(e) => eprintln!("Archivo ilegible, se omite: {} ({})", p.display(), e),
                }
            }
            return Ok(Value::Array(salida));
        }
        if !seg_valido(coleccion) {
            return Err("Colección no válida".into());
        }
        let dir = self
            .ruta_auxiliar(coleccion, "x")?
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_default();
        let mut nombres: Vec<String> = match fs::read_dir(&dir) {
            Ok(rd) => rd.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned()).collect(),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(json!([])),
            Err(e) => return Err(e2s(e)),
        };
        nombres.sort();
        for n in nombres {
            let id = match n.strip_suffix(".json") {
                Some(i) if seg_valido(i) => i.to_string(),
                _ => continue,
            };
            match leer_json(&dir.join(&n)) {
                Ok(Some(d)) => salida.push(json!({ "id": id, "data": d })),
                Ok(None) => {}
                Err(e) => eprintln!("Archivo ilegible, se omite: {} ({})", n, e),
            }
        }
        Ok(Value::Array(salida))
    }

    /// Lista ligera para el menú «Documentos guardados»: nombre y color, sin cargar el contenido.
    pub fn list_meta(&mut self) -> R<Value> {
        let mut filas: Vec<(String, Value)> = Vec::new();
        for p in self.archivos_conocidos() {
            if let Ok(Some(h)) = leer_cabecera(&p) {
                let fid = self.asignar_id(&p, h.id);
                let nombre = nombre_base_de(&p);
                filas.push((
                    nombre.clone(),
                    json!({
                        "id": fid,
                        "name": nombre,
                        "color": h.color,
                        "path": p.to_string_lossy(),
                    }),
                ));
            }
        }
        filas.sort_by(|a, b| clave_orden(&a.0).cmp(&clave_orden(&b.0)).then(a.0.cmp(&b.0)));
        Ok(Value::Array(filas.into_iter().map(|f| f.1).collect()))
    }

    pub fn info(&mut self) -> Value {
        let aviso = self.aviso_migracion;
        self.aviso_migracion = 0;
        json!({
            "folder": self.carpeta.to_string_lossy(),
            "fallback": self.uso_alternativa,
            "platform": plataforma(),
            "migrados": aviso,
        })
    }

    pub fn path_of(&self, fid: &str) -> Value {
        match self.ruta_de(fid) {
            Some(p) => json!(p.to_string_lossy()),
            None => Value::Null,
        }
    }

    /// Asocia un documento con un archivo (se usa en «Nuevo» y «Guardar como», antes del primer guardado).
    pub fn register(&mut self, fid: &str, ruta: &str) -> R<Value> {
        let p = Path::new(ruta);
        if !p.is_absolute() {
            return Err("Ruta no válida".into());
        }
        self.registrar(fid, p);
        self.pendientes.insert(fid.to_string());
        Ok(json!(true))
    }

    /// Abre un archivo del equipo: devuelve su código y su contenido.
    pub fn open_path(&mut self, ruta: &str) -> R<Value> {
        let p = Path::new(ruta);
        if !p.is_absolute() {
            return Err("Ruta no válida".into());
        }
        let (id, data) = leer_kln_archivo(p)?;
        let fid = self.asignar_id(p, id);
        if let Ok(b) = fs::read(p) {
            self.huellas.entry(fid.clone()).or_insert_with(|| huella(&b));
        }
        Ok(json!({ "fid": fid, "data": data }))
    }

    // --- cambios hechos fuera de Kataline y aviso «en edición» (Dropbox y similares) -------------------

    /// La persona eligió quedarse con su versión: se acepta como «ya vi» el contenido actual del disco.
    pub fn aceptar_cambio(&mut self, fid: &str) -> R<Value> {
        if let Some(p) = self.ruta_de(fid) {
            if let Ok(b) = fs::read(&p) {
                self.huellas.insert(fid.to_string(), huella(&b));
            }
        }
        Ok(json!(true))
    }

    /// Guarda la versión de la persona como un archivo nuevo junto al original; el original no se toca.
    pub fn guardar_copia(&mut self, fid: &str, datos: &Value, equipo: &str) -> R<Value> {
        let actual = match self.ruta_de(fid) {
            Some(a) => a,
            None => return Err("No se encuentra el archivo en el disco.".into()),
        };
        let dir = actual.parent().map(|d| d.to_path_buf()).unwrap_or_default();
        let stem = actual.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        let quien = if equipo.trim().is_empty() { "este equipo".to_string() } else { equipo.trim().to_string() };
        let base = limpiar_nombre(&format!("{} (copia de {})", stem, quien));
        let nuevo = self.ruta_unica(&dir, &base);
        let texto = serde_json::to_string_pretty(&a_kln(&nuevo_id(), datos)).map_err(e2s)?;
        escribir_atomico(&nuevo, &texto)?;
        Ok(json!(nuevo.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()))
    }

    /// Pone (o renueva) el marcador «en edición» de un documento. Si otro equipo lo tiene puesto y vigente,
    /// avisa quién y desde cuándo, salvo que se pida `forzar`.
    pub fn marca_tomar(&mut self, fid: &str, equipo: &str, forzar: bool) -> R<Value> {
        let p = match self.ruta_de(fid) {
            Some(p) if p.exists() => p,
            _ => return Ok(json!({ "ocupado": false, "sinarchivo": true })),
        };
        let mp = ruta_marca(&p);
        let ahora = ahora_ms().max(0) as u64;
        let mut desde = ahora;
        if let Some(v) = fs::read_to_string(&mp).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) {
            if v["sesion"].as_str() == Some(self.sesion.as_str()) {
                desde = v["desde"].as_u64().unwrap_or(ahora);
            } else {
                let latido = v["latido"].as_u64().unwrap_or(0);
                if ahora.abs_diff(latido) <= VIGENCIA_MARCA_MS && !forzar {
                    return Ok(json!({ "ocupado": true, "equipo": v["equipo"], "desde": v["desde"], "latido": latido }));
                }
            }
        }
        let nueva = json!({ "sesion": self.sesion, "equipo": equipo, "desde": desde, "latido": ahora });
        escribir_atomico(&mp, &serde_json::to_string(&nueva).map_err(e2s)?)?;
        self.marcas.insert(fid.to_string(), mp);
        Ok(json!({ "ocupado": false }))
    }

    fn borrar_si_es_mia(&self, mp: &Path) {
        let mia = fs::read_to_string(mp)
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .map_or(false, |v| v["sesion"].as_str() == Some(self.sesion.as_str()));
        if mia {
            let _ = fs::remove_file(mp);
        }
    }

    fn marca_quitar(&mut self, fid: &str) {
        if let Some(mp) = self.marcas.remove(fid) {
            self.borrar_si_es_mia(&mp);
        }
    }

    /// Se cierra el documento: se quita su marcador y se olvida lo que se sabía de su archivo.
    pub fn marca_soltar(&mut self, fid: &str) {
        self.marca_quitar(fid);
        self.huellas.remove(fid);
    }

    pub fn marca_soltar_todas(&mut self) {
        let todas: Vec<PathBuf> = self.marcas.drain().map(|(_, m)| m).collect();
        for mp in todas {
            self.borrar_si_es_mia(&mp);
        }
    }

    /// Nombres de los documentos que parecen «copias en conflicto» (así las llama Dropbox).
    pub fn copias_conflicto(&self) -> Vec<String> {
        let mut v = Vec::new();
        self.buscar_kln(&self.carpeta, 0, &mut v);
        let mut nombres: Vec<String> = v
            .iter()
            .filter_map(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
            .filter(|n| n.to_lowercase().contains("conflict"))
            .collect();
        nombres.sort();
        nombres
    }

    pub fn rename(&mut self, fid: &str, nuevo_nombre: &str) -> R<Value> {
        let actual = match self.ruta_de(fid) {
            Some(a) if a.exists() => a,
            _ => return Err("No se encuentra el archivo en el disco.".into()),
        };
        let base = limpiar_nombre(nuevo_nombre);
        let destino = actual.parent().unwrap_or_else(|| Path::new("")).join(format!("{}{}", base, EXT));
        if self.mismo_archivo(&destino, &actual) && destino.file_name() == actual.file_name() {
            return Ok(json!(base));
        }
        if destino.exists() && !self.mismo_archivo(&destino, &actual) {
            return Err("Ya existe un archivo con ese nombre en la carpeta.".into());
        }
        fs::rename(&actual, &destino).map_err(e2s)?;
        self.registrar(fid, &destino);
        self.marca_quitar(fid); // el marcador viejo ya no corresponde; la página lo vuelve a poner
        Ok(json!(base))
    }

    /// Ruta que hay que mostrar en el explorador de archivos (si existe).
    pub fn ruta_para_mostrar(&self, fid: &str) -> Option<PathBuf> {
        self.ruta_de(fid).filter(|p| p.exists())
    }

    /// Comprueba la carpeta elegida en el diálogo.
    pub fn comprobar_carpeta(&self, elegida: &str) -> R<Value> {
        if !se_puede_escribir(Path::new(elegida)) {
            return Err("No se puede escribir en esa carpeta".into());
        }
        Ok(json!({ "path": elegida }))
    }

    pub fn set_folder(&mut self, nueva: &str) -> R<Value> {
        let n = Path::new(nueva);
        if !n.is_absolute() {
            return Err("Ruta no válida".into());
        }
        if !se_puede_escribir(n) {
            return Err("No se puede escribir en esa carpeta".into());
        }
        // Los documentos que estaban «relativos» a la carpeta anterior se quedan donde están
        let claves: Vec<String> = self.cfg.archivos.keys().cloned().collect();
        for fid in &claves {
            let r = self.cfg.archivos[fid].clone();
            if r.starts_with("@/") {
                let abs = self.de_referencia(&r).to_string_lossy().into_owned();
                self.cfg.archivos.insert(fid.clone(), abs);
            }
        }
        self.cfg.folder = Some(nueva.to_string());
        self.carpeta = n.to_path_buf();
        self.uso_alternativa = false;
        for fid in &claves {
            let r = self.cfg.archivos[fid].clone();
            if !r.starts_with("@/") {
                let nueva_ref = self.a_referencia(Path::new(&r));
                self.cfg.archivos.insert(fid.clone(), nueva_ref);
            }
        }
        self.guardar_config();
        Ok(json!(true))
    }

    pub fn ruta_carpeta(&self) -> PathBuf {
        self.carpeta.clone()
    }

    // --- pruebas con diálogos «elegidos» por una lista -----------------------

    /// KATALINE_TEST_PATHS = lista JSON de rutas que «eligen» los diálogos (solo pruebas).
    /// None = no hay lista: se abre el diálogo de verdad.
    pub fn siguiente_ruta_prueba(&mut self) -> Option<Value> {
        match &mut self.rutas_prueba {
            Some(q) if !q.is_empty() => q.pop_front(),
            _ => None,
        }
    }

    #[cfg(test)]
    pub fn poner_rutas_prueba(&mut self, v: Vec<Value>) {
        self.rutas_prueba = Some(VecDeque::from(v));
    }

    // --- nombres ---------------------------------------------------------------

    fn ruta_unica(&self, dir: &Path, base: &str) -> PathBuf {
        let mut nombre = base.to_string();
        let mut i = 2;
        while dir.join(format!("{}{}", nombre, EXT)).exists() {
            nombre = format!("{} ({})", base, i);
            i += 1;
        }
        dir.join(format!("{}{}", nombre, EXT))
    }

    // --- conversión de la biblioteca de las primeras pruebas ---------------------

    fn convertir_biblioteca_vieja(&mut self) {
        if self.cfg.migrado {
            return;
        }
        let mut candidatas: Vec<PathBuf> = Vec::new();
        if let Some(f) = &self.cfg.folder {
            candidatas.push(PathBuf::from(f));
        }
        candidatas.push(self.vieja.clone());
        let origen = candidatas.into_iter().find(|d| d.join("kataline_files").is_dir());
        self.cfg.migrado = true;
        let origen = match origen {
            Some(o) => o,
            None => return self.guardar_config(),
        };
        let mut n = 0;
        if let Ok(rd) = fs::read_dir(origen.join("kataline_files")) {
            let mut nombres: Vec<String> = rd.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned()).collect();
            nombres.sort();
            for nombre in nombres {
                let fid = match nombre.strip_suffix(".json") {
                    Some(f) if seg_valido(f) => f.to_string(),
                    _ => continue,
                };
                if self.cfg.archivos.contains_key(&fid) {
                    continue;
                }
                let datos: Value = match fs::read(origen.join("kataline_files").join(&nombre))
                    .ok()
                    .and_then(|b| serde_json::from_slice(&b).ok())
                {
                    Some(d) => d,
                    None => {
                        eprintln!("No se pudo convertir {}", nombre);
                        continue;
                    }
                };
                if !es_verdadero(datos.get("doc")) {
                    continue;
                }
                let titulo = match datos.get("name") {
                    Some(Value::String(s)) if !s.is_empty() => s.clone(),
                    _ => titulo_de_arbol(&datos["doc"]),
                };
                let destino = self.ruta_unica(&self.carpeta.clone(), &limpiar_nombre(&titulo));
                let texto = match serde_json::to_string_pretty(&a_kln(&fid, &datos)) {
                    Ok(t) => t,
                    Err(_) => continue,
                };
                if let Some(par) = destino.parent() {
                    let _ = fs::create_dir_all(par);
                }
                if fs::write(&destino, texto).is_err() {
                    eprintln!("No se pudo convertir {}", nombre);
                    continue;
                }
                let r = self.a_referencia(&destino);
                self.cfg.archivos.insert(fid, r);
                n += 1;
            }
        }
        // Documentos abiertos y ajustes
        for nombre in ["manifest.json", "state.json"] {
            let de = origen.join("kataline").join(nombre);
            let a = self.dir_estado().join(nombre);
            if de.exists() && !a.exists() {
                let _ = fs::create_dir_all(self.dir_estado());
                let _ = fs::copy(&de, &a);
            }
        }
        // Plantillas
        let dt = origen.join("kataline_templates");
        if let Ok(rd) = fs::read_dir(&dt) {
            for e in rd.filter_map(|e| e.ok()) {
                let nombre = e.file_name().to_string_lossy().into_owned();
                let a = self.carpeta.join("Plantillas").join(&nombre);
                if nombre.ends_with(".json") && !a.exists() {
                    let _ = fs::create_dir_all(self.carpeta.join("Plantillas"));
                    let _ = fs::copy(dt.join(&nombre), &a);
                }
            }
        }
        self.aviso_migracion = n;
        self.guardar_config();
    }
}

/// Clave para ordenar nombres «a la española» de forma aproximada: sin mayúsculas ni acentos.
fn clave_orden(s: &str) -> String {
    s.chars()
        .flat_map(|c| c.to_lowercase())
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            c => c,
        })
        .collect()
}

// ===========================================================================
// Pruebas automáticas (cargo test)
// ===========================================================================
#[cfg(test)]
mod pruebas {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    static N: AtomicUsize = AtomicUsize::new(0);

    struct Sitio {
        raiz: PathBuf,
    }
    impl Sitio {
        fn nuevo() -> Sitio {
            let raiz = std::env::temp_dir().join(format!(
                "kln-prueba-{}-{}",
                std::process::id(),
                N.fetch_add(1, Ordering::SeqCst)
            ));
            let _ = fs::remove_dir_all(&raiz);
            fs::create_dir_all(&raiz).unwrap();
            Sitio { raiz }
        }
        fn entorno(&self) -> Entorno {
            Entorno {
                datos: self.raiz.join("datos"),
                carpeta_pred: self.raiz.join("Mis Katalines"),
                carpeta_alt: self.raiz.join("Docs").join("Mis Katalines"),
                carpeta_vieja: self.raiz.join("Kataline-datos"),
            }
        }
        fn almacen(&self) -> Almacen {
            Almacen::nuevo(self.entorno())
        }
    }
    impl Drop for Sitio {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.raiz);
        }
    }

    fn doc(texto: &str) -> Value {
        json!({
            "id": "n1", "html": texto, "styleId": null, "typo": null, "note": "", "noteOpen": false,
            "categoria": null, "children": [], "collapsed": false, "bookmarked": false, "tags": [],
            "createdAt": 1, "numberFormat": null
        })
    }
    fn datos(nombre: &str, texto: &str) -> Value {
        json!({ "doc": doc(texto), "color": "#aabbcc", "name": nombre, "categories": [{"id":"c1"}], "styles": {"a": 1} })
    }

    #[test]
    fn nombres_de_archivo() {
        assert_eq!(limpiar_nombre("Hola: mundo?"), "Hola mundo");
        assert_eq!(limpiar_nombre("  a/b\\c  "), "a b c");
        assert_eq!(limpiar_nombre("Fin..."), "Fin");
        assert_eq!(limpiar_nombre(""), "doc");
        assert_eq!(limpiar_nombre("???"), "doc");
        assert_eq!(limpiar_nombre("CON"), "_CON");
        assert_eq!(limpiar_nombre("com3"), "_com3");
        assert_eq!(limpiar_nombre("com10"), "com10");
        assert_eq!(limpiar_nombre(&"x".repeat(200)).chars().count(), 120);
        assert_eq!(titulo_de_arbol(&json!({"html":"<b>Tú &amp; yo</b>&nbsp;"})), "Tú & yo");
        assert_eq!(titulo_de_arbol(&json!({"html":"<br>"})), "doc");
        assert_eq!(con_extension("a".into()), "a.kln");
        assert_eq!(con_extension("a.KLN".into()), "a.KLN");
    }

    #[test]
    fn fecha_iso() {
        assert_eq!(iso_de_ms(0), "1970-01-01T00:00:00.000Z");
        assert_eq!(iso_de_ms(1_709_210_096_789), "2024-02-29T12:34:56.789Z");
        assert_eq!(iso_de_ms(1_798_761_599_000), "2026-12-31T23:59:59.000Z");
    }

    #[test]
    fn no_pisa_cambios_hechos_fuera() {
        let s = Sitio::nuevo();
        let mut a = s.almacen();
        a.set("kataline_files/f1", &datos("Mi libro", "Hola")).unwrap();
        a.get("kataline_files/f1").unwrap();
        // otro equipo (Dropbox) cambia el archivo
        let archivo = s.raiz.join("Mis Katalines").join("Mi libro.kln");
        let mut otro = s.almacen();
        otro.get("kataline_files/f1").unwrap();
        otro.set("kataline_files/f1", &datos("Mi libro", "Desde otro equipo")).unwrap();
        // esta sesión intenta guardar: se rechaza y el archivo queda como lo dejó el otro
        let r = a.set("kataline_files/f1", &datos("Mi libro", "Mi versión"));
        assert_eq!(r.unwrap_err(), CAMBIO_EXTERNO);
        assert!(fs::read_to_string(&archivo).unwrap().contains("Desde otro equipo"));
        // se acepta sobrescribir: ahora sí guarda
        a.aceptar_cambio("f1").unwrap();
        assert!(a.set("kataline_files/f1", &datos("Mi libro", "Mi versión")).is_ok());
        assert!(fs::read_to_string(&archivo).unwrap().contains("Mi versión"));
        // y los guardados siguientes no se rechazan
        assert!(a.set("kataline_files/f1", &datos("Mi libro", "Otra vez")).is_ok());
    }

    #[test]
    fn leer_de_nuevo_un_documento_abierto_no_esconde_el_conflicto() {
        let s = Sitio::nuevo();
        let mut a = s.almacen();
        a.set("kataline_files/f1", &datos("Libro", "mio")).unwrap();
        a.get("kataline_files/f1").unwrap();
        let mut otro = s.almacen();
        otro.get("kataline_files/f1").unwrap();
        otro.set("kataline_files/f1", &datos("Libro", "ajeno")).unwrap();
        // la página vuelve a leerlo mientras sigue abierto: el conflicto sigue ahí
        a.get("kataline_files/f1").unwrap();
        assert_eq!(a.set("kataline_files/f1", &datos("Libro", "mio 2")).unwrap_err(), CAMBIO_EXTERNO);
        // al cerrarlo y abrirlo de nuevo, ya parte de lo que hay en el disco
        a.marca_soltar("f1");
        a.get("kataline_files/f1").unwrap();
        assert!(a.set("kataline_files/f1", &datos("Libro", "mio 3")).is_ok());
    }

    #[test]
    fn guardar_en_el_mismo_equipo_no_da_conflicto() {
        let s = Sitio::nuevo();
        let mut a = s.almacen();
        a.set("kataline_files/f1", &datos("Libro", "1")).unwrap();
        for i in 2..6 {
            assert!(a.set("kataline_files/f1", &datos("Libro", &i.to_string())).is_ok());
        }
        // un archivo que Dropbox reescribe igual (mismo contenido) tampoco molesta
        let archivo = s.raiz.join("Mis Katalines").join("Libro.kln");
        let t = fs::read_to_string(&archivo).unwrap();
        fs::write(&archivo, t).unwrap();
        assert!(a.set("kataline_files/f1", &datos("Libro", "6")).is_ok());
    }

    #[test]
    fn guardar_copia_aparte() {
        let s = Sitio::nuevo();
        let mut a = s.almacen();
        a.set("kataline_files/f1", &datos("Mi libro", "Original")).unwrap();
        let nombre = a.guardar_copia("f1", &datos("Mi libro", "Mi versión"), "Mac de casa").unwrap().as_str().unwrap().to_string();
        assert_eq!(nombre, "Mi libro (copia de Mac de casa).kln");
        let dir = s.raiz.join("Mis Katalines");
        assert!(fs::read_to_string(dir.join("Mi libro.kln")).unwrap().contains("Original"));
        assert!(fs::read_to_string(dir.join(&nombre)).unwrap().contains("Mi versión"));
        // una segunda copia no pisa la primera
        let otro = a.guardar_copia("f1", &datos("Mi libro", "Otra"), "Mac de casa").unwrap().as_str().unwrap().to_string();
        assert_ne!(otro, nombre);
    }

    #[test]
    fn aviso_en_edicion() {
        let s = Sitio::nuevo();
        let mut a = s.almacen();
        a.set("kataline_files/f1", &datos("Libro", "x")).unwrap();
        let r = a.marca_tomar("f1", "PC de casa", false).unwrap();
        assert_eq!(r["ocupado"], false);
        let marca = s.raiz.join("Mis Katalines").join("Libro.kln.enuso");
        assert!(marca.exists());
        // la lista de documentos no confunde el marcador con un documento
        assert_eq!(a.list("kataline_files").unwrap().as_array().unwrap().len(), 1);
        // renovar el propio marcador no avisa
        assert_eq!(a.marca_tomar("f1", "PC de casa", false).unwrap()["ocupado"], false);
        // otro equipo (otra sesión) ve el aviso
        let mut b = s.almacen();
        let r = b.marca_tomar("f1", "Mac", false).unwrap();
        assert_eq!(r["ocupado"], true);
        assert_eq!(r["equipo"], "PC de casa");
        // forzando, lo toma
        assert_eq!(b.marca_tomar("f1", "Mac", true).unwrap()["ocupado"], false);
        // el primero, al renovar, se entera de que se lo quitaron
        assert_eq!(a.marca_tomar("f1", "PC de casa", false).unwrap()["ocupado"], true);
        // soltar: solo borra si es suyo
        a.marca_soltar("f1");
        assert!(marca.exists());
        b.marca_soltar("f1");
        assert!(!marca.exists());
    }

    #[test]
    fn marcador_viejo_ya_no_cuenta() {
        let s = Sitio::nuevo();
        let mut a = s.almacen();
        a.set("kataline_files/f1", &datos("Libro", "x")).unwrap();
        let marca = s.raiz.join("Mis Katalines").join("Libro.kln.enuso");
        let viejo = (ahora_ms() as u64) - 30 * 60 * 1000;
        fs::write(&marca, format!("{{\"sesion\":\"otra\",\"equipo\":\"Mac\",\"desde\":{},\"latido\":{}}}", viejo, viejo)).unwrap();
        assert_eq!(a.marca_tomar("f1", "PC", false).unwrap()["ocupado"], false);
        // al salir se sueltan todos
        a.marca_soltar_todas();
        assert!(!marca.exists());
    }

    #[test]
    fn copias_en_conflicto_de_dropbox() {
        let s = Sitio::nuevo();
        let mut a = s.almacen();
        a.set("kataline_files/f1", &datos("Libro", "x")).unwrap();
        let dir = s.raiz.join("Mis Katalines");
        fs::copy(dir.join("Libro.kln"), dir.join("Libro (Ana's conflicted copy 2026-11-17).kln")).unwrap();
        fs::copy(dir.join("Libro.kln"), dir.join("Libro (copia en conflicto de Ana 2026-11-17).kln")).unwrap();
        let v = a.copias_conflicto();
        assert_eq!(v.len(), 2);
        assert!(v.iter().all(|n| n.contains("Libro")));
    }

    #[test]
    fn crear_guardar_y_leer() {
        let s = Sitio::nuevo();
        let mut a = s.almacen();
        assert!(a.set("kataline_files/f1", &datos("Mi libro", "Hola")).is_ok());
        let archivo = s.raiz.join("Mis Katalines").join("Mi libro.kln");
        assert!(archivo.exists());
        let texto = fs::read_to_string(&archivo).unwrap();
        // la cabecera está al principio, en orden
        let i_formato = texto.find("\"formato\"").unwrap();
        let i_id = texto.find("\"id\": \"f1\"").unwrap();
        let i_doc = texto.find("\"documento\"").unwrap();
        assert!(i_formato < i_id && i_id < i_doc);
        let leido = a.get("kataline_files/f1").unwrap();
        assert_eq!(leido["doc"]["html"], "Hola");
        assert_eq!(leido["name"], "Mi libro");
        assert_eq!(leido["color"], "#aabbcc");
        assert_eq!(leido["categories"][0]["id"], "c1");
        assert_eq!(leido["styles"]["a"], 1);
        // sin archivos temporales sueltos
        let sueltos: Vec<_> = fs::read_dir(s.raiz.join("Mis Katalines"))
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().ends_with(".tmp"))
            .collect();
        assert!(sueltos.is_empty());
    }

    #[test]
    fn sin_nombre_usa_el_titulo_y_no_repite() {
        let s = Sitio::nuevo();
        let mut a = s.almacen();
        let mut d1 = datos("", "Capítulo uno");
        d1.as_object_mut().unwrap().remove("name");
        a.set("kataline_files/a1", &d1).unwrap();
        a.set("kataline_files/a2", &d1).unwrap();
        let mut nombres: Vec<String> = fs::read_dir(s.raiz.join("Mis Katalines"))
            .unwrap()
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.ends_with(".kln"))
            .collect();
        nombres.sort();
        assert_eq!(nombres, vec!["Capítulo uno (2).kln", "Capítulo uno.kln"]);
    }

    #[test]
    fn documento_vacio_se_rechaza() {
        let s = Sitio::nuevo();
        let mut a = s.almacen();
        assert!(a.set("kataline_files/x", &json!({"name":"x"})).is_err());
        assert!(a.set("kataline_files/x", &json!({"doc":null})).is_err());
        assert!(a.set("kataline_files/x", &json!(null)).is_err());
    }

    #[test]
    fn claves_no_validas() {
        let s = Sitio::nuevo();
        let mut a = s.almacen();
        assert!(a.get("../../etc/passwd").is_err());
        assert!(a.get("kataline_files/../x").is_err());
        assert!(a.get("kataline_files").is_err());
        assert!(a.get("otra/cosa").is_err());
        assert!(a.set("kataline/a b", &json!({})).is_err());
        assert!(a.list("otra").is_err());
        assert!(a.list("../x").is_err());
    }

    #[test]
    fn renombrar() {
        let s = Sitio::nuevo();
        let mut a = s.almacen();
        a.set("kataline_files/f1", &datos("Uno", "x")).unwrap();
        a.set("kataline_files/f2", &datos("Dos", "y")).unwrap();
        assert_eq!(a.rename("f1", "Tres: final?").unwrap(), json!("Tres final"));
        let dir = s.raiz.join("Mis Katalines");
        assert!(dir.join("Tres final.kln").exists());
        assert!(!dir.join("Uno.kln").exists());
        assert_eq!(a.get("kataline_files/f1").unwrap()["name"], "Tres final");
        // mismo nombre: no hace nada
        assert_eq!(a.rename("f1", "Tres final").unwrap(), json!("Tres final"));
        // nombre ocupado
        let e = a.rename("f1", "Dos").unwrap_err();
        assert!(e.contains("Ya existe"));
        assert!(dir.join("Tres final.kln").exists() && dir.join("Dos.kln").exists());
        // documento desconocido
        assert!(a.rename("nada", "x").is_err());
        // al guardar de nuevo sigue en el archivo renombrado
        a.set("kataline_files/f1", &datos("Tres final", "cambiado")).unwrap();
        assert_eq!(a.get("kataline_files/f1").unwrap()["doc"]["html"], "cambiado");
        assert!(!dir.join("Uno.kln").exists());
    }

    #[test]
    fn cerrar_y_reabrir_con_registro_nuevo() {
        let s = Sitio::nuevo();
        {
            let mut a = s.almacen();
            a.set("kataline_files/f1", &datos("Persistente", "texto")).unwrap();
        }
        // «el programa se cierra y se vuelve a abrir»: se lee el registro de config.json
        let mut b = s.almacen();
        assert_eq!(b.get("kataline_files/f1").unwrap()["doc"]["html"], "texto");
        let cfg = fs::read_to_string(s.raiz.join("datos").join("config.json")).unwrap();
        assert!(cfg.contains("\"@/Persistente.kln\""));
    }

    #[test]
    fn archivo_movido_dentro_de_la_carpeta() {
        let s = Sitio::nuevo();
        let mut a = s.almacen();
        a.set("kataline_files/f1", &datos("Viajero", "contenido")).unwrap();
        let dir = s.raiz.join("Mis Katalines");
        fs::create_dir_all(dir.join("Libros")).unwrap();
        fs::rename(dir.join("Viajero.kln"), dir.join("Libros").join("Otro nombre.kln")).unwrap();
        let leido = a.get("kataline_files/f1").unwrap();
        assert_eq!(leido["doc"]["html"], "contenido");
        assert_eq!(leido["name"], "Otro nombre");
        // y el registro se corrigió: guardar escribe en el sitio nuevo
        a.set("kataline_files/f1", &datos("Otro nombre", "v2")).unwrap();
        assert!(!dir.join("Viajero.kln").exists());
        let t = fs::read_to_string(dir.join("Libros").join("Otro nombre.kln")).unwrap();
        assert!(t.contains("v2"));
    }

    #[test]
    fn archivo_movido_fuera_de_la_carpeta_no_se_encuentra() {
        let s = Sitio::nuevo();
        let mut a = s.almacen();
        a.set("kataline_files/f1", &datos("Se fue", "x")).unwrap();
        let fuera = s.raiz.join("Escritorio");
        fs::create_dir_all(&fuera).unwrap();
        fs::rename(s.raiz.join("Mis Katalines").join("Se fue.kln"), fuera.join("Se fue.kln")).unwrap();
        assert_eq!(a.get("kataline_files/f1").unwrap(), Value::Null);
        // no inventa un archivo nuevo al leer; y se puede abrir a mano desde su nueva ubicación
        let r = a.open_path(fuera.join("Se fue.kln").to_str().unwrap()).unwrap();
        assert_eq!(r["fid"], "f1");
        assert_eq!(a.get("kataline_files/f1").unwrap()["doc"]["html"], "x");
    }

    #[test]
    fn copia_hecha_a_mano_recibe_codigo_nuevo() {
        let s = Sitio::nuevo();
        let mut a = s.almacen();
        a.set("kataline_files/f1", &datos("Original", "x")).unwrap();
        let dir = s.raiz.join("Mis Katalines");
        fs::copy(dir.join("Original.kln"), dir.join("Copia de Original.kln")).unwrap();
        let lista = a.list("kataline_files").unwrap();
        let ids: Vec<String> = lista
            .as_array()
            .unwrap()
            .iter()
            .map(|f| f["id"].as_str().unwrap().to_string())
            .collect();
        assert_eq!(ids.len(), 2);
        assert!(ids.contains(&"f1".to_string()));
        assert_ne!(ids[0], ids[1]);
        // cada uno apunta a su archivo
        let r1 = a.path_of("f1");
        assert!(r1.as_str().unwrap().ends_with("Original.kln"));
    }

    #[test]
    fn abrir_archivo_externo_y_guardar_ahi() {
        let s = Sitio::nuevo();
        let mut a = s.almacen();
        let fuera = s.raiz.join("Dropbox");
        fs::create_dir_all(&fuera).unwrap();
        let destino = fuera.join("Externo.kln");
        // «Guardar como»: se registra antes de escribir y luego se guarda
        a.register("g1", destino.to_str().unwrap()).unwrap();
        a.set("kataline_files/g1", &datos("Externo", "dentro")).unwrap();
        assert!(destino.exists());
        // otra sesión lo abre por su ruta
        let mut b = Almacen::nuevo(s.entorno());
        let r = b.open_path(destino.to_str().unwrap()).unwrap();
        assert_eq!(r["fid"], "g1");
        assert_eq!(r["data"]["doc"]["html"], "dentro");
        // el registro lo guarda con ruta absoluta, no relativa
        let cfg = fs::read_to_string(s.raiz.join("datos").join("config.json")).unwrap();
        assert!(cfg.contains("Externo.kln") && !cfg.contains("@/Externo"));
        assert!(a.register("g2", "relativa/x.kln").is_err());
        assert!(a.open_path("relativa/x.kln").is_err());
    }

    #[test]
    fn nuevo_documento_pendiente_no_busca_otro_archivo() {
        let s = Sitio::nuevo();
        let mut a = s.almacen();
        // un archivo con el mismo código ya existe en otro sitio de «Mis Katalines»
        a.set("kataline_files/zz", &datos("Viejo", "viejo")).unwrap();
        let nuevo = s.raiz.join("Mis Katalines").join("Nuevo.kln");
        // un documento distinto se registra para un archivo que aún no existe
        a.register("zz2", nuevo.to_str().unwrap()).unwrap();
        a.set("kataline_files/zz2", &datos("Nuevo", "nuevo")).unwrap();
        assert!(nuevo.exists());
        assert_eq!(a.get("kataline_files/zz").unwrap()["doc"]["html"], "viejo");
    }

    #[test]
    fn borrar_nunca_borra_el_archivo() {
        let s = Sitio::nuevo();
        let mut a = s.almacen();
        a.set("kataline_files/f1", &datos("Intocable", "x")).unwrap();
        assert_eq!(a.del("kataline_files/f1").unwrap(), json!(true));
        assert!(s.raiz.join("Mis Katalines").join("Intocable.kln").exists());
        assert_eq!(a.path_of("f1"), Value::Null);
        // el archivo reaparece en la lista (con otro registro) porque sigue en «Mis Katalines»
        assert_eq!(a.list("kataline_files").unwrap().as_array().unwrap().len(), 1);
    }

    #[test]
    fn archivos_danados_y_formatos_ajenos() {
        let s = Sitio::nuevo();
        let mut a = s.almacen();
        let dir = s.raiz.join("Mis Katalines");
        fs::write(dir.join("Roto.kln"), "{ esto no es json").unwrap();
        fs::write(dir.join("Ajeno.kln"), r#"{"formato":"Otro","version":1,"documento":{}}"#).unwrap();
        fs::write(dir.join("Futuro.kln"), r#"{"formato":"Kataline","version":2,"documento":{}}"#).unwrap();
        fs::write(dir.join("Sinver.kln"), r#"{"formato":"Kataline","documento":{}}"#).unwrap();
        fs::write(dir.join("Vacio.kln"), r#"{"formato":"Kataline","version":1,"documento":null}"#).unwrap();
        for n in ["Roto", "Ajeno", "Futuro", "Sinver", "Vacio"] {
            let p = dir.join(format!("{}.kln", n));
            assert!(leer_kln_archivo(&p).is_err(), "{} debería fallar", n);
            assert!(a.open_path(p.to_str().unwrap()).is_err());
        }
        assert!(leer_kln_archivo(&dir.join("Futuro.kln")).unwrap_err().contains("más nueva"));
        // la lista los omite sin romperse
        a.set("kataline_files/ok", &datos("Bueno", "x")).unwrap();
        assert_eq!(a.list("kataline_files").unwrap().as_array().unwrap().len(), 1);
        // un archivo dañado registrado da error al leerlo (nunca se toma por vacío)
        a.register("rota", dir.join("Roto.kln").to_str().unwrap()).unwrap();
        assert!(a.get("kataline_files/rota").is_err());
    }

    #[test]
    fn archivo_con_marca_bom_y_archivo_de_electron() {
        let s = Sitio::nuevo();
        let mut a = s.almacen();
        let dir = s.raiz.join("Mis Katalines");
        // lo que escribe Electron 0.2.0 (JSON.stringify con 2 espacios, mismo orden de claves)
        let electron = "{\n  \"formato\": \"Kataline\",\n  \"version\": 1,\n  \"id\": \"fabc123\",\n  \"guardado\": \"2026-11-02T10:00:00.000Z\",\n  \"color\": \"#336699\",\n  \"categorias\": [],\n  \"estilos\": null,\n  \"documento\": {\n    \"id\": \"n1\",\n    \"html\": \"Hola\",\n    \"children\": []\n  }\n}";
        fs::write(dir.join("De Electron.kln"), electron).unwrap();
        fs::write(dir.join("Con BOM.kln"), format!("\u{feff}{}", electron.replace("fabc123", "fbom1"))).unwrap();
        let meta = a.list_meta().unwrap();
        let m = meta.as_array().unwrap();
        assert_eq!(m.len(), 2);
        assert_eq!(m[0]["name"], "Con BOM");
        assert_eq!(m[0]["id"], "fbom1");
        assert_eq!(m[1]["name"], "De Electron");
        assert_eq!(m[1]["id"], "fabc123");
        assert_eq!(m[1]["color"], "#336699");
        let d = a.get("kataline_files/fabc123").unwrap();
        assert_eq!(d["doc"]["html"], "Hola");
        assert_eq!(d["styles"], Value::Null);
        assert_eq!(d["categories"], json!([]));
    }

    #[test]
    fn cabecera_se_lee_aunque_el_documento_sea_enorme() {
        let s = Sitio::nuevo();
        let mut a = s.almacen();
        let grande = "x".repeat(300_000);
        a.set("kataline_files/big", &datos("Enorme", &grande)).unwrap();
        let p = s.raiz.join("Mis Katalines").join("Enorme.kln");
        let h = leer_cabecera(&p).unwrap().unwrap();
        assert_eq!(h.id.as_deref(), Some("big"));
        assert_eq!(h.color.as_deref(), Some("#aabbcc"));
        // con un documento enorme sigue encontrándose por código tras mover el archivo
        let dir = s.raiz.join("Mis Katalines");
        fs::rename(&p, dir.join("Mas grande.kln")).unwrap();
        assert!(a.get("kataline_files/big").unwrap()["doc"]["html"].as_str().unwrap().len() == 300_000);
    }

    #[test]
    fn documentos_auxiliares() {
        let s = Sitio::nuevo();
        let mut a = s.almacen();
        assert_eq!(a.get("kataline/manifest").unwrap(), Value::Null);
        a.set("kataline/manifest", &json!({"abiertos": ["f1"], "n": 3})).unwrap();
        assert_eq!(a.get("kataline/manifest").unwrap()["abiertos"][0], "f1");
        // es local: va a la carpeta de datos, no a «Mis Katalines»
        assert!(s.raiz.join("datos").join("estado").join("manifest.json").exists());
        a.set("kataline_templates/p1", &json!({"nombre": "Plantilla"})).unwrap();
        assert!(s.raiz.join("Mis Katalines").join("Plantillas").join("p1.json").exists());
        a.set("kataline_templates/p2", &json!({"nombre": "Otra"})).unwrap();
        let l = a.list("kataline_templates").unwrap();
        assert_eq!(l.as_array().unwrap().len(), 2);
        assert_eq!(l[0]["id"], "p1");
        // las plantillas no cuentan como documentos
        assert_eq!(a.list("kataline_files").unwrap().as_array().unwrap().len(), 0);
        a.del("kataline_templates/p1").unwrap();
        a.del("kataline_templates/p1").unwrap(); // borrar dos veces no falla
        assert_eq!(a.list("kataline_templates").unwrap().as_array().unwrap().len(), 1);
        assert_eq!(a.list("kataline").unwrap().as_array().unwrap().len(), 1);
        // un auxiliar dañado da error al leerlo, no «vacío»
        fs::write(s.raiz.join("datos").join("estado").join("state.json"), "{{").unwrap();
        assert!(a.get("kataline/state").is_err());
        // pero la lista lo omite
        assert_eq!(a.list("kataline").unwrap().as_array().unwrap().len(), 1);
    }

    #[test]
    fn conversion_de_la_biblioteca_vieja() {
        let s = Sitio::nuevo();
        let vieja = s.raiz.join("Kataline-datos");
        fs::create_dir_all(vieja.join("kataline_files")).unwrap();
        fs::create_dir_all(vieja.join("kataline")).unwrap();
        fs::create_dir_all(vieja.join("kataline_templates")).unwrap();
        fs::write(
            vieja.join("kataline_files").join("fa1.json"),
            serde_json::to_string(&datos("Antiguo uno", "uno")).unwrap(),
        )
        .unwrap();
        fs::write(
            vieja.join("kataline_files").join("fa2.json"),
            serde_json::to_string(&json!({"doc": doc("Sin nombre aquí")})).unwrap(),
        )
        .unwrap();
        fs::write(vieja.join("kataline_files").join("vacio.json"), "{}").unwrap();
        fs::write(vieja.join("kataline_files").join("roto.json"), "{{").unwrap();
        fs::write(vieja.join("kataline").join("manifest.json"), r#"{"abiertos":["fa1"]}"#).unwrap();
        fs::write(vieja.join("kataline_templates").join("t1.json"), r#"{"n":1}"#).unwrap();
        let mut a = s.almacen();
        let dir = s.raiz.join("Mis Katalines");
        assert!(dir.join("Antiguo uno.kln").exists());
        assert!(dir.join("Sin nombre aquí.kln").exists());
        assert_eq!(a.get("kataline_files/fa1").unwrap()["doc"]["html"], "uno");
        assert_eq!(a.get("kataline/manifest").unwrap()["abiertos"][0], "fa1");
        assert!(dir.join("Plantillas").join("t1.json").exists());
        assert_eq!(a.info()["migrados"], 2);
        assert_eq!(a.info()["migrados"], 0); // el aviso se da una sola vez
        // la segunda vez no se repite
        let mut b = s.almacen();
        assert_eq!(b.info()["migrados"], 0);
        assert_eq!(fs::read_dir(&dir).unwrap().filter(|e| e.as_ref().unwrap().file_name().to_string_lossy().ends_with(".kln")).count(), 2);
    }

    #[test]
    fn carpeta_sin_permiso_usa_la_alternativa() {
        let s = Sitio::nuevo();
        // «Mis Katalines» predeterminada imposible: un archivo ocupa su lugar
        fs::write(s.raiz.join("Mis Katalines"), "soy un archivo").unwrap();
        let mut a = s.almacen();
        let i = a.info();
        assert_eq!(i["fallback"], true);
        assert!(i["folder"].as_str().unwrap().ends_with("Mis Katalines"));
        assert!(i["folder"].as_str().unwrap().contains("Docs"));
        a.set("kataline_files/f1", &datos("Funciona", "x")).unwrap();
        assert!(s.raiz.join("Docs").join("Mis Katalines").join("Funciona.kln").exists());
    }

    #[test]
    fn cambiar_la_carpeta_mis_katalines() {
        let s = Sitio::nuevo();
        let mut a = s.almacen();
        a.set("kataline_files/f1", &datos("Antes", "x")).unwrap();
        let nueva = s.raiz.join("Otra carpeta");
        a.set_folder(nueva.to_str().unwrap()).unwrap();
        // el documento viejo se queda donde estaba
        let p = a.path_of("f1");
        assert!(p.as_str().unwrap().contains("Mis Katalines"));
        assert_eq!(a.get("kataline_files/f1").unwrap()["doc"]["html"], "x");
        // los nuevos van a la carpeta nueva
        a.set("kataline_files/f2", &datos("Despues", "y")).unwrap();
        assert!(nueva.join("Despues.kln").exists());
        assert_eq!(a.info()["folder"], nueva.to_string_lossy().as_ref());
        // se recuerda al reiniciar
        let mut b = s.almacen();
        assert_eq!(b.info()["folder"], nueva.to_string_lossy().as_ref());
        assert_eq!(b.get("kataline_files/f1").unwrap()["doc"]["html"], "x");
        assert_eq!(b.get("kataline_files/f2").unwrap()["doc"]["html"], "y");
        let cfg = fs::read_to_string(s.raiz.join("datos").join("config.json")).unwrap();
        assert!(cfg.contains("@/Despues.kln"));
        assert!(a.set_folder("relativa").is_err());
        // elegir una carpeta imposible da error
        let archivo = s.raiz.join("soy-archivo");
        fs::write(&archivo, "x").unwrap();
        assert!(a.comprobar_carpeta(archivo.join("dentro").to_str().unwrap()).is_err());
        assert!(a.set_folder(archivo.join("dentro").to_str().unwrap()).is_err());
    }

    #[test]
    fn nombres_iguales_sin_distinguir_mayusculas_en_windows_y_mac() {
        let s = Sitio::nuevo();
        let mut a = s.almacen();
        a.insensible = true;
        let p1 = s.raiz.join("Mis Katalines").join("Hola.kln");
        let p2 = s.raiz.join("Mis Katalines").join("HOLA.kln");
        assert!(a.mismo_archivo(&p1, &p2));
        assert_eq!(a.a_referencia(&s.raiz.join("MIS KATALINES").join("x.kln")), "@/x.kln");
        a.insensible = false;
        assert!(!a.mismo_archivo(&p1, &p2));
    }

    #[test]
    fn rutas_relativas_y_normalizacion() {
        let s = Sitio::nuevo();
        let a = s.almacen();
        let dentro = a.carpeta.join("Sub").join("a.kln");
        assert_eq!(a.a_referencia(&dentro), "@/Sub/a.kln");
        assert_eq!(a.de_referencia("@/Sub/a.kln"), dentro);
        assert_eq!(a.a_referencia(&a.carpeta), a.carpeta.to_string_lossy());
        let fuera = s.raiz.join("otro").join("b.kln");
        assert_eq!(a.a_referencia(&fuera), fuera.to_string_lossy());
        // «..» no escapa de la carpeta
        assert_eq!(a.de_referencia("@/../../x.kln"), a.carpeta.join("x.kln"));
        assert_eq!(normalizar(Path::new("/a/b/../c/./d")), PathBuf::from("/a/c/d"));
        assert!(a.mismo_archivo(Path::new("/a/b/../c"), Path::new("/a/c")));
    }

    #[test]
    fn dialogos_de_prueba() {
        let s = Sitio::nuevo();
        let mut a = s.almacen();
        assert!(a.siguiente_ruta_prueba().is_none());
        a.poner_rutas_prueba(vec![json!("/x/y.kln"), Value::Null, json!(["/a", "/b"])]);
        assert_eq!(a.siguiente_ruta_prueba(), Some(json!("/x/y.kln")));
        assert_eq!(a.siguiente_ruta_prueba(), Some(Value::Null));
        assert_eq!(a.siguiente_ruta_prueba(), Some(json!(["/a", "/b"])));
        assert!(a.siguiente_ruta_prueba().is_none());
    }

    #[test]
    fn ruta_para_mostrar_y_path_of() {
        let s = Sitio::nuevo();
        let mut a = s.almacen();
        assert!(a.ruta_para_mostrar("nada").is_none());
        a.set("kataline_files/f1", &datos("Visible", "x")).unwrap();
        assert!(a.ruta_para_mostrar("f1").is_some());
        a.register("f9", s.raiz.join("Mis Katalines").join("Futuro.kln").to_str().unwrap()).unwrap();
        assert!(a.ruta_para_mostrar("f9").is_none()); // aún no existe
        assert!(a.path_of("f9").is_string());
    }

    #[test]
    fn muchas_escrituras_seguidas_dejan_el_archivo_integro() {
        let s = Sitio::nuevo();
        let mut a = s.almacen();
        for i in 0..200 {
            a.set("kataline_files/f1", &datos("Rapido", &format!("version {}", i))).unwrap();
        }
        let d = a.get("kataline_files/f1").unwrap();
        assert_eq!(d["doc"]["html"], "version 199");
        let n = fs::read_dir(s.raiz.join("Mis Katalines")).unwrap().count();
        assert_eq!(n, 1);
    }

    #[test]
    fn ids_distintos() {
        let mut v = HashSet::new();
        for _ in 0..1000 {
            assert!(v.insert(nuevo_id()));
        }
    }
}
