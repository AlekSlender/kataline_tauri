// Kataline — conexión directa con Dropbox por su API (Bloque I).
//
// No usa el programa de Dropbox: Kataline se conecta a la cuenta con la autorización de la
// persona (OAuth con PKCE, sin contraseñas ni claves secretas) y trabaja solo dentro de la
// carpeta propia «Apps/Kataline». Las peticiones son síncronas (ureq con rustls) y se hacen
// desde el hilo de sincronización, nunca desde la ventana.

use crate::sincro::{Cambio, ErrSync, Listado, Proveedor, RemotoArchivo};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

/// «App key» de la app registrada en el panel de desarrolladores de Dropbox (es pública: con
/// PKCE no hay clave secreta). Se rellena cuando se registra la app.
pub const APP_KEY: &str = "cd0btckjeqgjqfg";

const MAX_SUBIDA: usize = 140 * 1024 * 1024;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Cuenta {
    pub refresh: String,
    #[serde(default)]
    pub correo: Option<String>,
}

pub fn leer_cuenta(p: &Path) -> Option<Cuenta> {
    fs::read_to_string(p).ok().and_then(|t| serde_json::from_str(&t).ok())
}

pub fn guardar_cuenta(p: &Path, c: &Cuenta) -> Result<(), String> {
    let t = serde_json::to_string(c).map_err(|e| e.to_string())?;
    crate::almacen::escribir_atomico(p, &t)
}

pub fn app_key_puesta() -> bool {
    !APP_KEY.starts_with("PON_AQUI")
}

// ---------------------------------------------------------------------------
// Autorización (OAuth con PKCE)
// ---------------------------------------------------------------------------

/// (verificador, desafío). El verificador se guarda hasta que la persona pega el código.
pub fn pkce_nuevo() -> Result<(String, String), String> {
    let mut b = [0u8; 48];
    getrandom::getrandom(&mut b).map_err(|e| e.to_string())?;
    let verificador = URL_SAFE_NO_PAD.encode(b);
    let desafio = URL_SAFE_NO_PAD.encode(Sha256::digest(verificador.as_bytes()));
    Ok((verificador, desafio))
}

pub fn url_autorizar(desafio: &str) -> String {
    format!(
        "https://www.dropbox.com/oauth2/authorize?client_id={}&response_type=code&code_challenge={}&code_challenge_method=S256&token_access_type=offline",
        APP_KEY, desafio
    )
}

fn agente(conexion_s: u64, lectura_s: u64) -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(conexion_s))
        .timeout_read(Duration::from_secs(lectura_s))
        .timeout_write(Duration::from_secs(lectura_s))
        .user_agent("Kataline")
        .build()
}

fn error_de(e: ureq::Error) -> ErrSync {
    match e {
        ureq::Error::Status(401, _) => ErrSync::Autorizacion,
        ureq::Error::Status(429, _) => ErrSync::Red("Dropbox pide esperar un momento.".into()),
        ureq::Error::Status(c, r) if c >= 500 => {
            let _ = r;
            ErrSync::Red(format!("Dropbox no responde bien (código {}).", c))
        }
        ureq::Error::Status(c, r) => {
            let cuerpo = r.into_string().unwrap_or_default();
            if cuerpo.contains("invalid_grant") {
                return ErrSync::Autorizacion;
            }
            if cuerpo.contains("not_found") {
                return ErrSync::NoExiste;
            }
            if cuerpo.contains("conflict") {
                return ErrSync::Conflicto;
            }
            ErrSync::Otro(format!("Dropbox respondió con un error ({}): {}", c, recortar(&cuerpo)))
        }
        ureq::Error::Transport(t) => ErrSync::Red(t.to_string()),
    }
}

fn recortar(s: &str) -> String {
    s.chars().take(200).collect()
}

/// Cambia el código que pegó la persona por las credenciales. Devuelve el token de renovación.
pub fn canjear_codigo(codigo: &str, verificador: &str) -> Result<String, String> {
    let r = agente(15, 30)
        .post("https://api.dropboxapi.com/oauth2/token")
        .send_form(&[
            ("code", codigo.trim()),
            ("grant_type", "authorization_code"),
            ("code_verifier", verificador),
            ("client_id", APP_KEY),
        ])
        .map_err(|e| match e {
            ureq::Error::Status(400, r) => {
                let t = r.into_string().unwrap_or_default();
                if t.contains("invalid_grant") {
                    "El código no es válido o ya caducó. Vuelve a pedirlo.".to_string()
                } else {
                    format!("Dropbox rechazó el código: {}", recortar(&t))
                }
            }
            otro => error_de(otro).texto(),
        })?;
    let v: Value = r.into_json().map_err(|e| e.to_string())?;
    v.get("refresh_token")
        .and_then(|x| x.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| "Dropbox no entregó la autorización completa.".to_string())
}

// ---------------------------------------------------------------------------
// Proveedor
// ---------------------------------------------------------------------------

pub struct Dropbox {
    refresh: String,
    acceso: Option<(String, Instant)>,
    http: ureq::Agent,
}

/// Dropbox exige que los caracteres no ASCII del encabezado «Dropbox-API-Arg» vayan como \uXXXX.
pub fn escapar_arg(json: &str) -> String {
    let mut s = String::with_capacity(json.len());
    for c in json.chars() {
        if (c as u32) < 128 {
            s.push(c);
        } else {
            let mut b = [0u16; 2];
            for u in c.encode_utf16(&mut b) {
                s.push_str(&format!("\\u{:04x}", u));
            }
        }
    }
    s
}

fn ruta_dbx(rel: &str) -> String {
    format!("/{}", rel.trim_start_matches('/'))
}

impl Dropbox {
    /// `corto` = tiempos de espera cortos (para el ciclo final al cerrar el programa).
    pub fn nuevo(refresh: String, corto: bool) -> Dropbox {
        let http = if corto { agente(4, 15) } else { agente(15, 90) };
        Dropbox { refresh, acceso: None, http }
    }

    fn token(&mut self) -> Result<String, ErrSync> {
        if let Some((t, hasta)) = &self.acceso {
            if Instant::now() < *hasta {
                return Ok(t.clone());
            }
        }
        let r = self
            .http
            .post("https://api.dropboxapi.com/oauth2/token")
            .send_form(&[
                ("grant_type", "refresh_token"),
                ("refresh_token", &self.refresh),
                ("client_id", APP_KEY),
            ])
            .map_err(error_de)?;
        let v: Value = r.into_json().map_err(|e| ErrSync::Red(e.to_string()))?;
        let t = v
            .get("access_token")
            .and_then(|x| x.as_str())
            .ok_or_else(|| ErrSync::Otro("Dropbox no entregó el acceso.".into()))?
            .to_string();
        let seg = v.get("expires_in").and_then(|x| x.as_u64()).unwrap_or(3600);
        let hasta = Instant::now() + Duration::from_secs(seg.saturating_sub(120));
        self.acceso = Some((t.clone(), hasta));
        Ok(t)
    }

    /// Llamada normal (cuerpo y respuesta JSON). Reintenta una vez si el acceso caducó.
    fn rpc(&mut self, punto: &str, cuerpo: &Value) -> Result<Value, ErrSync> {
        for intento in 0..2 {
            let t = self.token()?;
            let r = self
                .http
                .post(&format!("https://api.dropboxapi.com/2/{}", punto))
                .set("Authorization", &format!("Bearer {}", t))
                .set("Content-Type", "application/json")
                .send_string(&cuerpo.to_string());
            match r {
                Ok(resp) => return resp.into_json().map_err(|e| ErrSync::Red(e.to_string())),
                Err(ureq::Error::Status(401, _)) if intento == 0 => {
                    self.acceso = None;
                }
                Err(e) => return Err(error_de(e)),
            }
        }
        Err(ErrSync::Autorizacion)
    }

    fn entradas(v: &Value, cambios: &mut Vec<Cambio>) {
        if let Some(lista) = v.get("entries").and_then(|e| e.as_array()) {
            for e in lista {
                let tag = e.get(".tag").and_then(|t| t.as_str()).unwrap_or("");
                let ruta = e
                    .get("path_display")
                    .or_else(|| e.get("path_lower"))
                    .and_then(|p| p.as_str())
                    .unwrap_or("")
                    .trim_start_matches('/')
                    .to_string();
                if ruta.is_empty() {
                    continue;
                }
                match tag {
                    "file" => {
                        let rev = e.get("rev").and_then(|r| r.as_str()).unwrap_or("").to_string();
                        let modificado = e.get("server_modified").and_then(|m| m.as_str()).map(iso_a_ms).unwrap_or(0);
                        cambios.push(Cambio::Archivo(RemotoArchivo { ruta, rev, modificado }));
                    }
                    "deleted" => cambios.push(Cambio::Borrado(ruta)),
                    _ => {}
                }
            }
        }
    }

    /// Correo de la cuenta (para mostrarlo); si falla no importa.
    pub fn correo(&mut self) -> Option<String> {
        let t = self.token().ok()?;
        let r = self
            .http
            .post("https://api.dropboxapi.com/2/users/get_current_account")
            .set("Authorization", &format!("Bearer {}", t))
            .call()
            .ok()?;
        let v: Value = r.into_json().ok()?;
        v.get("email").and_then(|e| e.as_str()).map(|s| s.to_string())
    }
}

impl Proveedor for Dropbox {
    fn listar(&mut self, cursor: Option<&str>) -> Result<Listado, ErrSync> {
        let mut cambios = Vec::new();
        let mut completo = cursor.is_none();
        let mut v = match cursor {
            None => self.rpc("files/list_folder", &json!({"path": "", "recursive": true, "limit": 2000}))?,
            Some(c) => match self.rpc("files/list_folder/continue", &json!({ "cursor": c })) {
                Ok(v) => v,
                Err(ErrSync::Otro(m)) if m.contains("reset") => {
                    // El cursor caducó: se vuelve a listar todo.
                    completo = true;
                    self.rpc("files/list_folder", &json!({"path": "", "recursive": true, "limit": 2000}))?
                }
                Err(e) => return Err(e),
            },
        };
        loop {
            Self::entradas(&v, &mut cambios);
            let cur = v.get("cursor").and_then(|c| c.as_str()).unwrap_or("").to_string();
            if v.get("has_more").and_then(|h| h.as_bool()).unwrap_or(false) {
                v = self.rpc("files/list_folder/continue", &json!({ "cursor": cur }))?;
            } else {
                return Ok(Listado { cambios, cursor: cur, completo });
            }
        }
    }

    fn bajar(&mut self, ruta: &str) -> Result<(Vec<u8>, String), ErrSync> {
        let arg = escapar_arg(&json!({ "path": ruta_dbx(ruta) }).to_string());
        for intento in 0..2 {
            let t = self.token()?;
            let r = self
                .http
                .post("https://content.dropboxapi.com/2/files/download")
                .set("Authorization", &format!("Bearer {}", t))
                .set("Dropbox-API-Arg", &arg)
                .call();
            match r {
                Ok(resp) => {
                    let meta = resp.header("Dropbox-API-Result").unwrap_or("{}").to_string();
                    let rev = serde_json::from_str::<Value>(&meta)
                        .ok()
                        .and_then(|m| m.get("rev").and_then(|x| x.as_str()).map(|s| s.to_string()))
                        .unwrap_or_default();
                    let mut datos = Vec::new();
                    std::io::Read::read_to_end(&mut resp.into_reader(), &mut datos)
                        .map_err(|e| ErrSync::Red(e.to_string()))?;
                    return Ok((datos, rev));
                }
                Err(ureq::Error::Status(401, _)) if intento == 0 => self.acceso = None,
                Err(e) => return Err(error_de(e)),
            }
        }
        Err(ErrSync::Autorizacion)
    }

    fn subir(&mut self, ruta: &str, datos: &[u8], rev_base: Option<&str>) -> Result<String, ErrSync> {
        if datos.len() > MAX_SUBIDA {
            return Err(ErrSync::Otro(format!("«{}» es demasiado grande para sincronizarlo.", ruta)));
        }
        let modo = match rev_base {
            Some(r) => json!({".tag": "update", "update": r}),
            None => json!({".tag": "add"}),
        };
        let arg = escapar_arg(
            &json!({"path": ruta_dbx(ruta), "mode": modo, "autorename": false, "mute": true}).to_string(),
        );
        for intento in 0..2 {
            let t = self.token()?;
            let r = self
                .http
                .post("https://content.dropboxapi.com/2/files/upload")
                .set("Authorization", &format!("Bearer {}", t))
                .set("Dropbox-API-Arg", &arg)
                .set("Content-Type", "application/octet-stream")
                .send_bytes(datos);
            match r {
                Ok(resp) => {
                    let v: Value = resp.into_json().map_err(|e| ErrSync::Red(e.to_string()))?;
                    return v
                        .get("rev")
                        .and_then(|x| x.as_str())
                        .map(|s| s.to_string())
                        .ok_or_else(|| ErrSync::Otro("Dropbox no confirmó la subida.".into()));
                }
                Err(ureq::Error::Status(401, _)) if intento == 0 => self.acceso = None,
                Err(ureq::Error::Status(409, resp)) => {
                    let c = resp.into_string().unwrap_or_default();
                    // «conflict» = el archivo ya existe o cambió; «not_found» con modo update = lo borraron.
                    if c.contains("conflict") {
                        return Err(ErrSync::Conflicto);
                    }
                    if c.contains("not_found") {
                        return Err(ErrSync::NoExiste);
                    }
                    return Err(ErrSync::Otro(format!("Dropbox no aceptó la subida: {}", recortar(&c))));
                }
                Err(e) => return Err(error_de(e)),
            }
        }
        Err(ErrSync::Autorizacion)
    }

    fn borrar(&mut self, ruta: &str, rev_base: &str) -> Result<(), ErrSync> {
        match self.rpc("files/delete_v2", &json!({"path": ruta_dbx(ruta), "parent_rev": rev_base})) {
            Ok(_) => Ok(()),
            Err(ErrSync::NoExiste) => Err(ErrSync::NoExiste),
            // Con una revisión que ya no coincide Dropbox responde con un error de «ruta»
            Err(ErrSync::Otro(m)) if m.contains("path_lookup") || m.contains("path_write") || m.contains("parent_rev") => {
                Err(ErrSync::Conflicto)
            }
            Err(e) => Err(e),
        }
    }
}

/// «2026-12-16T21:05:09Z» (fecha de Dropbox, en UTC) -> milisegundos desde 1970. Devuelve 0 si no se entiende.
pub fn iso_a_ms(s: &str) -> u64 {
    if s.len() < 19 {
        return 0;
    }
    let num = |a: usize, z: usize| -> Option<i64> { s.get(a..z)?.parse::<i64>().ok() };
    let (y, m, d, h, mi, se) = match (num(0, 4), num(5, 7), num(8, 10), num(11, 13), num(14, 16), num(17, 19)) {
        (Some(y), Some(m), Some(d), Some(h), Some(mi), Some(se)) => (y, m, d, h, mi, se),
        _ => return 0,
    };
    // días desde 1970-01-01 (algoritmo de fechas civiles de Howard Hinnant)
    let y2 = if m <= 2 { y - 1 } else { y };
    let era = (if y2 >= 0 { y2 } else { y2 - 399 }) / 400;
    let yoe = y2 - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let dias = era * 146097 + doe - 719468;
    let segs = dias * 86400 + h * 3600 + mi * 60 + se;
    if segs < 0 {
        0
    } else {
        (segs as u64) * 1000
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn escapa_tildes_y_emojis_en_el_encabezado() {
        assert_eq!(escapar_arg("{\"path\":\"/Árbol niño.kln\"}"), "{\"path\":\"/\\u00c1rbol ni\\u00f1o.kln\"}");
        assert_eq!(escapar_arg("😀"), "\\ud83d\\ude00");
        assert_eq!(escapar_arg("abc"), "abc");
    }

    #[test]
    fn pkce_tiene_forma_correcta() {
        let (v, d) = pkce_nuevo().unwrap();
        assert!(v.len() >= 43 && v.len() <= 128);
        assert_eq!(d, URL_SAFE_NO_PAD.encode(Sha256::digest(v.as_bytes())));
        assert!(!d.contains('=') && !d.contains('+') && !d.contains('/'));
    }

    #[test]
    fn interpreta_entradas_de_dropbox() {
        let v = json!({"entries": [
            {".tag":"file","path_display":"/Sub/Año.kln","rev":"015a","name":"Año.kln"},
            {".tag":"folder","path_display":"/Sub"},
            {".tag":"deleted","path_display":"/Viejo.kln"}
        ]});
        let mut c = Vec::new();
        Dropbox::entradas(&v, &mut c);
        assert_eq!(c.len(), 2);
        match &c[0] { Cambio::Archivo(r) => { assert_eq!(r.ruta, "Sub/Año.kln"); assert_eq!(r.rev, "015a"); } _ => panic!() }
        match &c[1] { Cambio::Borrado(p) => assert_eq!(p, "Viejo.kln"), _ => panic!() }
    }

    #[test]
    fn entiende_las_fechas_de_dropbox() {
        assert_eq!(iso_a_ms("1970-01-01T00:00:00Z"), 0);
        assert_eq!(iso_a_ms("2015-05-12T15:50:38Z"), 1431445838000);
        assert_eq!(iso_a_ms("2026-12-16T21:05:09Z"), 1797455109000);
        assert_eq!(iso_a_ms("2024-02-29T23:59:59Z"), 1709251199000);
        assert_eq!(iso_a_ms("basura"), 0);
        let v = json!({"entries": [{".tag":"file","path_display":"/A.kln","rev":"1","server_modified":"2026-12-16T21:05:09Z"}]});
        let mut c = Vec::new();
        Dropbox::entradas(&v, &mut c);
        match &c[0] { Cambio::Archivo(r) => assert_eq!(r.modificado, 1797455109000), _ => panic!() }
    }

    #[test]
    fn la_ruta_lleva_barra_inicial() {
        assert_eq!(ruta_dbx("A/B.kln"), "/A/B.kln");
    }
}
