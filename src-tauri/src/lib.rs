// Kataline — programa de escritorio (Tauri 2).
// La lógica de archivos vive en almacen.rs (probada con `cargo test`). Aquí solo están:
//  - los comandos que la página llama por el puente (app/tauri-puente.js),
//  - los diálogos nativos de Abrir / Guardar / Carpeta,
//  - la ventana y los enlaces externos.

mod almacen;
mod dropbox;
mod sincro;

use almacen::{con_extension, limpiar_nombre, nombre_libre, Almacen, Entorno, EXT, NOMBRE_CARPETA};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use tauri::ipc::{InvokeBody, Request};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

struct Estado(Mutex<Almacen>);

/// Archivos .kln que llegaron por doble clic. Mientras la página no termina de cargar (`listo` = false)
/// se guardan aquí; cuando ya está lista se le avisan directo con el evento «kl-abrir».
struct Pendientes(Mutex<(bool, Vec<String>)>);

/// De una lista de argumentos (o de rutas) deja solo los archivos .kln que existen.
fn rutas_kln<I: IntoIterator<Item = String>>(it: I) -> Vec<String> {
    it.into_iter()
        .filter(|a| a.to_lowercase().ends_with(".kln") && std::path::Path::new(a).is_file())
        .collect()
}

fn entregar_rutas(app: &AppHandle, rutas: Vec<String>) {
    if rutas.is_empty() {
        return;
    }
    let p = app.state::<Pendientes>();
    let mut g = p.0.lock().unwrap_or_else(|x| x.into_inner());
    if g.0 {
        let _ = app.emit("kl-abrir", rutas);
    } else {
        g.1.extend(rutas);
    }
}

/// La página llama a esto cuando termina de cargar: devuelve los archivos que llegaron antes.
#[tauri::command]
async fn kl_take_pending(p: State<'_, Pendientes>) -> Result<Value, String> {
    let mut g = p.0.lock().unwrap_or_else(|x| x.into_inner());
    g.0 = true;
    let v = std::mem::take(&mut g.1);
    Ok(json!(v))
}

fn bloquear<'a>(e: &'a State<'_, Estado>) -> MutexGuard<'a, Almacen> {
    e.0.lock().unwrap_or_else(|x| x.into_inner())
}

fn texto_de(v: Option<Value>) -> String {
    match v {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s,
        Some(otro) => otro.to_string(),
    }
}

// --- Operaciones de documentos (mismos nombres que en Electron, con prefijo kl_) ---------

#[tauri::command]
async fn kl_info(estado: State<'_, Estado>) -> Result<Value, String> {
    let mut v = bloquear(&estado).info();
    v["version"] = json!(env!("CARGO_PKG_VERSION"));
    Ok(v)
}

#[tauri::command]
async fn kl_get(estado: State<'_, Estado>, clave: String) -> Result<Value, String> {
    bloquear(&estado).get(&clave)
}

#[tauri::command]
async fn kl_set(estado: State<'_, Estado>, sinc: State<'_, Sincro>, clave: String, datos: Value) -> Result<Value, String> {
    let r = bloquear(&estado).set(&clave, &datos);
    sinc.0.despertar_ya();
    r
}

#[tauri::command]
async fn kl_del(estado: State<'_, Estado>, sinc: State<'_, Sincro>, clave: String) -> Result<Value, String> {
    let r = bloquear(&estado).del(&clave);
    sinc.0.despertar_ya();
    r
}

#[tauri::command]
async fn kl_list(estado: State<'_, Estado>, coleccion: String) -> Result<Value, String> {
    bloquear(&estado).list(&coleccion)
}

#[tauri::command]
async fn kl_list_meta(estado: State<'_, Estado>) -> Result<Value, String> {
    bloquear(&estado).list_meta()
}

#[tauri::command]
async fn kl_path_of(estado: State<'_, Estado>, fid: String) -> Result<Value, String> {
    Ok(bloquear(&estado).path_of(&fid))
}

#[tauri::command]
async fn kl_register(estado: State<'_, Estado>, fid: String, ruta: String) -> Result<Value, String> {
    bloquear(&estado).register(&fid, &ruta)
}

#[tauri::command]
async fn kl_open_path(estado: State<'_, Estado>, ruta: String) -> Result<Value, String> {
    bloquear(&estado).open_path(&ruta)
}

#[tauri::command]
async fn kl_rename(estado: State<'_, Estado>, fid: String, nombre: Option<Value>) -> Result<Value, String> {
    bloquear(&estado).rename(&fid, &texto_de(nombre))
}

// --- Cambios hechos fuera de Kataline y aviso «en edición» --------------------------------

#[tauri::command]
async fn kl_lock_tomar(estado: State<'_, Estado>, sinc: State<'_, Sincro>, fid: String, equipo: String, forzar: bool) -> Result<Value, String> {
    let r = bloquear(&estado).marca_tomar(&fid, &equipo, forzar);
    sinc.0.despertar_ya();
    r
}

#[tauri::command]
async fn kl_lock_soltar(estado: State<'_, Estado>, sinc: State<'_, Sincro>, fid: String) -> Result<Value, String> {
    bloquear(&estado).marca_soltar(&fid);
    sinc.0.despertar_ya();
    Ok(json!(true))
}

#[tauri::command]
async fn kl_cambio_aceptar(estado: State<'_, Estado>, fid: String) -> Result<Value, String> {
    bloquear(&estado).aceptar_cambio(&fid)
}

#[tauri::command]
async fn kl_guardar_copia(estado: State<'_, Estado>, fid: String, datos: Value, equipo: String) -> Result<Value, String> {
    bloquear(&estado).guardar_copia(&fid, &datos, &equipo)
}

#[tauri::command]
async fn kl_copias_conflicto(estado: State<'_, Estado>) -> Result<Value, String> {
    Ok(json!(bloquear(&estado).copias_conflicto()))
}

/// Nombre con el que se identifica este equipo en el aviso «en edición» (la persona puede cambiarlo).
fn nombre_equipo_so() -> String {
    for k in ["COMPUTERNAME", "HOSTNAME"] {
        if let Ok(v) = std::env::var(k) {
            if !v.trim().is_empty() {
                return v.trim().to_string();
            }
        }
    }
    if let Ok(o) = std::process::Command::new("hostname").output() {
        let t = String::from_utf8_lossy(&o.stdout).trim().to_string();
        if !t.is_empty() {
            return t;
        }
    }
    "este equipo".to_string()
}

#[tauri::command]
async fn kl_nombre_equipo() -> Result<Value, String> {
    Ok(json!(nombre_equipo_so()))
}

// --- Sincronización directa con Dropbox (Bloque I) ------------------------------------------

struct Sincro(Arc<sincro::Servicio>);

/// Lo que el motor de sincronización necesita del programa.
struct Anfitrion(AppHandle);

impl sincro::Anfitrion for Anfitrion {
    fn bloquear(&self, f: &mut dyn FnMut()) {
        let e = self.0.state::<Estado>();
        let _g = e.0.lock().unwrap_or_else(|x| x.into_inner());
        f();
    }
    fn carpeta(&self) -> PathBuf {
        let e = self.0.state::<Estado>();
        let g = e.0.lock().unwrap_or_else(|x| x.into_inner());
        g.ruta_carpeta()
    }
    fn equipo(&self) -> String {
        nombre_equipo_so()
    }
    fn avisar(&self, info: &sincro::InfoSync) {
        let _ = self.0.emit("kl-sync", info.clone());
    }
}

fn arrancar_sincro(app: &AppHandle) {
    let s = app.state::<Sincro>();
    sincro::arrancar(s.0.clone(), Arc::new(Anfitrion(app.clone())));
}

/// Estado para mostrar en pantalla (conectado, última vez, avisos).
#[tauri::command]
async fn kl_sync_estado(sinc: State<'_, Sincro>) -> Result<Value, String> {
    let mut v = serde_json::to_value(sinc.0.info_actual()).map_err(|e| e.to_string())?;
    v["appKeyLista"] = json!(dropbox::app_key_puesta());
    Ok(v)
}

/// Paso 1 de conectar: devuelve la dirección de Dropbox donde la persona autoriza a Kataline.
#[tauri::command]
async fn kl_sync_url(sinc: State<'_, Sincro>) -> Result<Value, String> {
    if !dropbox::app_key_puesta() {
        return Err("Esta versión todavía no tiene registrada la app de Dropbox.".into());
    }
    let (verificador, desafio) = dropbox::pkce_nuevo()?;
    *sinc.0.verificador.lock().unwrap_or_else(|x| x.into_inner()) = Some(verificador);
    Ok(json!(dropbox::url_autorizar(&desafio)))
}

/// Paso 2: la persona pega el código que le dio Dropbox.
#[tauri::command]
async fn kl_sync_conectar(app: AppHandle, sinc: State<'_, Sincro>, codigo: String) -> Result<Value, String> {
    let verificador = sinc
        .0
        .verificador
        .lock()
        .unwrap_or_else(|x| x.into_inner())
        .clone()
        .ok_or("Primero pide el código de Dropbox.")?;
    let refresh = dropbox::canjear_codigo(&codigo, &verificador)?;
    let correo = dropbox::Dropbox::nuevo(refresh.clone(), false).correo();
    dropbox::guardar_cuenta(&sinc.0.archivo_cuenta(), &dropbox::Cuenta { refresh, correo })?;
    let _ = std::fs::remove_file(sinc.0.archivo_estado()); // sincronización nueva desde cero
    *sinc.0.verificador.lock().unwrap_or_else(|x| x.into_inner()) = None;
    arrancar_sincro(&app);
    Ok(json!(true))
}

/// Deja de sincronizar y olvida la cuenta. No borra ningún documento, ni aquí ni en Dropbox.
#[tauri::command]
async fn kl_sync_desconectar(app: AppHandle, sinc: State<'_, Sincro>) -> Result<Value, String> {
    sinc.0.parar.store(true, std::sync::atomic::Ordering::SeqCst);
    let _ = std::fs::remove_file(sinc.0.archivo_cuenta());
    let _ = std::fs::remove_file(sinc.0.archivo_estado());
    let nueva = sincro::InfoSync { estado: "desconectado".into(), ..Default::default() };
    *sinc.0.info.lock().unwrap_or_else(|x| x.into_inner()) = nueva.clone();
    let _ = app.emit("kl-sync", nueva);
    Ok(json!(true))
}

#[tauri::command]
async fn kl_sync_ahora(sinc: State<'_, Sincro>) -> Result<Value, String> {
    sinc.0.pedir();
    Ok(json!(true))
}

/// Cambia entre sincronización automática y manual (solo en este equipo).
#[tauri::command]
async fn kl_sync_modo(app: AppHandle, sinc: State<'_, Sincro>, manual: bool) -> Result<Value, String> {
    sinc.0.poner_manual(manual);
    let _ = app.emit("kl-sync", sinc.0.info_actual());
    Ok(json!(manual))
}

/// La persona confirma que sí faltan esos documentos y quiere seguir (levanta el freno de seguridad).
#[tauri::command]
async fn kl_sync_continuar(sinc: State<'_, Sincro>) -> Result<Value, String> {
    sinc.0.sin_freno.store(true, std::sync::atomic::Ordering::SeqCst);
    sinc.0.pedir();
    Ok(json!(true))
}

#[tauri::command]
async fn kl_set_folder(estado: State<'_, Estado>, ruta: String) -> Result<Value, String> {
    bloquear(&estado).set_folder(&ruta)
}

// --- Diálogos nativos (el bloqueo del almacén se suelta antes de abrirlos) -----------------

#[tauri::command]
async fn kl_choose_save_path(
    app: AppHandle,
    estado: State<'_, Estado>,
    sugerido: Option<Value>,
) -> Result<Value, String> {
    // Android: no hay cuadro de «guardar como»; el archivo se crea directo en la carpeta de la app,
    // con el nombre sugerido («doc», «doc (2)»…) o el primero libre si ya existe
    #[cfg(target_os = "android")]
    {
        let carpeta = bloquear(&estado).ruta_carpeta();
        let nombre = nombre_libre(&carpeta, &limpiar_nombre(&texto_de(sugerido)));
        let ruta = carpeta.join(format!("{}{}", nombre, EXT));
        return Ok(json!(ruta.to_string_lossy().into_owned()));
    }
    let (prueba, carpeta) = {
        let mut a = bloquear(&estado);
        (a.siguiente_ruta_prueba(), a.ruta_carpeta())
    };
    let elegido: Option<String> = match prueba {
        Some(v) => v.as_str().filter(|s| !s.is_empty()).map(|s| s.to_string()),
        None => {
            let nombre = nombre_libre(Path::new(&carpeta), &limpiar_nombre(&texto_de(sugerido)));
            app.dialog()
                .file()
                .set_title("Guardar documento de Kataline")
                .set_directory(&carpeta)
                .set_file_name(format!("{}{}", nombre, EXT))
                .add_filter("Documento de Kataline", &["kln"])
                .blocking_save_file()
                .and_then(|f| f.into_path().ok())
                .map(|p| p.to_string_lossy().into_owned())
        }
    };
    Ok(match elegido {
        Some(p) => json!(con_extension(p)),
        None => Value::Null,
    })
}

#[tauri::command]
async fn kl_choose_open_paths(app: AppHandle, estado: State<'_, Estado>) -> Result<Value, String> {
    // Android: abrir archivos de otras carpetas no se ofrece (se abre desde «Documentos guardados»)
    #[cfg(target_os = "android")]
    {
        return Ok(json!([]));
    }
    let (prueba, carpeta) = {
        let mut a = bloquear(&estado);
        (a.siguiente_ruta_prueba(), a.ruta_carpeta())
    };
    if let Some(v) = prueba {
        return Ok(match v {
            Value::String(s) if !s.is_empty() => json!([s]),
            Value::Array(l) => Value::Array(l),
            _ => json!([]),
        });
    }
    let r = app
        .dialog()
        .file()
        .set_title("Abrir documento de Kataline")
        .set_directory(&carpeta)
        .add_filter("Documento de Kataline", &["kln"])
        .blocking_pick_files();
    let rutas: Vec<String> = r
        .unwrap_or_default()
        .into_iter()
        .filter_map(|f| f.into_path().ok())
        .map(|p| p.to_string_lossy().into_owned())
        .collect();
    Ok(json!(rutas))
}

#[tauri::command]
async fn kl_choose_folder(app: AppHandle, estado: State<'_, Estado>) -> Result<Value, String> {
    let (prueba, carpeta) = {
        let mut a = bloquear(&estado);
        (a.siguiente_ruta_prueba(), a.ruta_carpeta())
    };
    let elegida: Option<String> = match prueba {
        Some(v) => v.as_str().filter(|s| !s.is_empty()).map(|s| s.to_string()),
        None => elegir_carpeta_sistema(&app, &carpeta),
    };
    match elegida {
        None => Ok(Value::Null),
        Some(e) => bloquear(&estado).comprobar_carpeta(&e),
    }
}

#[cfg(desktop)]
fn elegir_carpeta_sistema(app: &AppHandle, carpeta: &Path) -> Option<String> {
    let mut d = app.dialog().file().set_title(NOMBRE_CARPETA);
    if let Some(padre) = carpeta.parent() {
        d = d.set_directory(padre);
    }
    d.blocking_pick_folder()
        .and_then(|f| f.into_path().ok())
        .map(|p| p.to_string_lossy().into_owned())
}

// En Android no se elige carpeta: los documentos viven en la carpeta propia de la app
#[cfg(not(desktop))]
fn elegir_carpeta_sistema(_app: &AppHandle, _carpeta: &Path) -> Option<String> {
    None
}

// --- Explorador y navegador del sistema -----------------------------------------------------

#[tauri::command]
async fn kl_show_in_folder(app: AppHandle, estado: State<'_, Estado>, fid: String) -> Result<Value, String> {
    let (existe, ruta) = {
        let a = bloquear(&estado);
        (a.ruta_de(&fid).is_some(), a.ruta_para_mostrar(&fid))
    };
    if let Some(p) = ruta {
        let _ = app.opener().reveal_item_in_dir(p);
    }
    Ok(json!(existe))
}

#[tauri::command]
async fn kl_open_folder(app: AppHandle, estado: State<'_, Estado>) -> Result<Value, String> {
    let carpeta = bloquear(&estado).ruta_carpeta();
    app.opener()
        .open_path(carpeta.to_string_lossy(), None::<&str>)
        .map_err(|e| e.to_string())?;
    Ok(json!(true))
}

/// Solo enlaces web o de correo salen al sistema; nada más.
fn es_enlace_externo(url: &str) -> bool {
    let u = url.trim().to_lowercase();
    u.starts_with("http://") || u.starts_with("https://") || u.starts_with("mailto:")
}

fn abrir_enlace(app: &AppHandle, url: &str) {
    if es_enlace_externo(url) {
        let _ = app.opener().open_url(url.trim(), None::<&str>);
    }
}

#[tauri::command]
async fn kl_open_url(app: AppHandle, url: String) -> Result<Value, String> {
    abrir_enlace(&app, &url);
    Ok(json!(true))
}

// --- Bloque B: exportar, portapapeles e imprimir ------------------------------------------------

/// Decodifica %XX (la página manda el nombre con encodeURIComponent porque las cabeceras HTTP
/// no admiten acentos).
fn decodificar_porcentaje(s: &str) -> String {
    let b = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            let hex = std::str::from_utf8(&b[i + 1..i + 3]).unwrap_or("");
            if let Ok(v) = u8::from_str_radix(hex, 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Nombre de archivo seguro (sin las letras que Windows no admite).
fn nombre_exportacion(s: &str) -> String {
    let n: String = s
        .chars()
        .map(|c| if "\\/:*?\"<>|".contains(c) || c.is_control() { '-' } else { c })
        .collect();
    let n = n.trim().trim_matches('.').to_string();
    if n.is_empty() {
        "documento".to_string()
    } else {
        n
    }
}

fn filtro_de(ext: &str) -> (&'static str, Vec<&'static str>) {
    match ext {
        "epub" => ("Libro ePUB", vec!["epub"]),
        "rtf" => ("Documento RTF (Word)", vec!["rtf"]),
        "html" | "htm" => ("Página web", vec!["html", "htm"]),
        "txt" => ("Texto plano", vec!["txt"]),
        "md" => ("Markdown", vec!["md"]),
        "opml" => ("OPML", vec!["opml"]),
        "json" => ("Respaldo de Kataline", vec!["json"]),
        _ => ("Todos los archivos", vec!["*"]),
    }
}

/// Escribe los bytes en un archivo temporal y luego lo renombra (si se corta la luz a mitad,
/// no queda un archivo a medias).
fn escribir_seguro(ruta: &std::path::Path, datos: &[u8]) -> Result<(), String> {
    let mut tmp = ruta.as_os_str().to_owned();
    tmp.push(".kl-tmp");
    let tmp = PathBuf::from(tmp);
    if std::fs::write(&tmp, datos).is_ok() && std::fs::rename(&tmp, ruta).is_ok() {
        return Ok(());
    }
    let _ = std::fs::remove_file(&tmp);
    std::fs::write(ruta, datos).map_err(|e| format!("No se pudo escribir el archivo: {}", e))
}

/// Exportar: «Guardar como» nativo. Los datos llegan como bytes crudos (sin codificar), el nombre
/// sugerido va en la cabecera x-kl-nombre. Devuelve {ruta} o null si se cancela.
#[tauri::command]
async fn kl_save_file(
    app: AppHandle,
    estado: State<'_, Estado>,
    request: Request<'_>,
) -> Result<Value, String> {
    let nombre = request
        .headers()
        .get("x-kl-nombre")
        .and_then(|v| v.to_str().ok())
        .map(decodificar_porcentaje)
        .unwrap_or_default();
    let datos: Vec<u8> = match request.body() {
        InvokeBody::Raw(b) => b.clone(),
        _ => return Err("No llegaron datos para guardar.".to_string()),
    };
    let nombre = nombre_exportacion(&nombre);
    let ext = std::path::Path::new(&nombre)
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();

    let (prueba, carpeta) = {
        let mut a = bloquear(&estado);
        (a.siguiente_ruta_prueba(), a.ruta_carpeta())
    };
    let elegido: Option<String> = match prueba {
        Some(v) => v.as_str().filter(|s| !s.is_empty()).map(|s| s.to_string()),
        None => {
            let (etq, exts) = filtro_de(&ext);
            let mut d = app
                .dialog()
                .file()
                .set_title("Guardar")
                .set_directory(&carpeta)
                .set_file_name(&nombre);
            if exts != vec!["*"] {
                d = d.add_filter(etq, &exts);
            }
            d.blocking_save_file()
                .and_then(|f| f.into_path().ok())
                .map(|p| p.to_string_lossy().into_owned())
        }
    };
    let Some(mut ruta) = elegido else {
        return Ok(Value::Null);
    };
    // Si quien eligió el nombre quitó la extensión, se la devolvemos.
    if !ext.is_empty() && PathBuf::from(&ruta).extension().is_none() {
        ruta = format!("{}.{}", ruta, ext);
    }
    escribir_seguro(&PathBuf::from(&ruta), &datos)?;
    Ok(json!({ "ruta": ruta }))
}

/// Lee el portapapeles directamente del sistema (con formato HTML si lo hay). Así la página no
/// pide el permiso del navegador (Windows) ni muestra el globito de «Pegar» (Mac).
#[tauri::command]
async fn kl_clip_read() -> Result<Value, String> {
    leer_portapapeles()
}

#[cfg(desktop)]
fn leer_portapapeles() -> Result<Value, String> {
    let mut cb = arboard::Clipboard::new().map_err(|e| e.to_string())?;
    let html = cb.get().html().unwrap_or_default();
    let texto = cb.get().text().unwrap_or_default();
    Ok(json!({ "html": html, "text": texto }))
}

// En el celular la página usa el portapapeles del propio navegador (WebView)
#[cfg(not(desktop))]
fn leer_portapapeles() -> Result<Value, String> {
    Err("No disponible en el celular".into())
}

/// Plan B para imprimir: guarda la página lista en una carpeta temporal y la abre en el navegador
/// del sistema, donde Ctrl+P (o Cmd+P) funciona siempre.
#[tauri::command]
async fn kl_print_external(app: AppHandle, nombre: String, html: String) -> Result<Value, String> {
    let dir = std::env::temp_dir().join("kataline-imprimir");
    std::fs::create_dir_all(&dir).map_err(|e| format!("No se pudo preparar la carpeta temporal: {}", e))?;
    // Limpia páginas viejas (de hace más de un día)
    if let Ok(it) = std::fs::read_dir(&dir) {
        for f in it.flatten() {
            let vieja = f
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.elapsed().ok())
                .map(|d| d.as_secs() > 86_400)
                .unwrap_or(false);
            if vieja {
                let _ = std::fs::remove_file(f.path());
            }
        }
    }
    let ruta = dir.join(format!("{}.html", nombre_exportacion(&nombre)));
    escribir_seguro(&ruta, html.as_bytes())?;
    app.opener()
        .open_path(ruta.to_string_lossy().to_string(), None::<&str>)
        .map_err(|e| format!("No se pudo abrir el navegador: {}", e))?;
    Ok(json!(true))
}

// --- Lugares del sistema -----------------------------------------------------------------------

fn junto_al_programa() -> PathBuf {
    if let Some(a) = std::env::var_os("APPIMAGE") {
        if let Some(p) = PathBuf::from(a).parent() {
            return p.to_path_buf();
        }
    }
    std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
}

fn entorno(app: &tauri::App) -> Entorno {
    let datos = std::env::var_os("KATALINE_DATA_DIR")
        .map(PathBuf::from)
        .or_else(|| app.path().app_data_dir().ok())
        .unwrap_or_else(|| std::env::temp_dir().join("kataline"));
    let docs = app.path().document_dir().ok().unwrap_or_else(|| datos.clone());
    let alt = docs.join(NOMBRE_CARPETA);
    let junto = junto_al_programa();
    // Si el programa está instalado (el instalador deja «uninstall.exe» al lado), «Mis Katalines»
    // no debe vivir dentro de la carpeta de instalación: se usa Documentos.
    let instalado = junto.join("uninstall.exe").exists();

    let (pred, vieja) = if let Some(f) = std::env::var_os("KATALINE_FOLDER") {
        // Solo pruebas: fuerza la carpeta predeterminada
        (PathBuf::from(f), datos.join("Kataline-datos"))
    } else if cfg!(target_os = "macos") || cfg!(target_os = "android") || instalado {
        (alt.clone(), docs.join("Kataline"))
    } else if cfg!(debug_assertions) {
        (datos.join("datos"), datos.join("datos"))
    } else {
        (junto.join(NOMBRE_CARPETA), junto.join("Kataline-datos"))
    };
    Entorno { datos, carpeta_pred: pred, carpeta_alt: alt, carpeta_vieja: vieja }
}

// --- Arranque -----------------------------------------------------------------------------------

/// La ventana se crea aquí (no desde la configuración) para poder vigilar la navegación:
/// si la página intenta salir a un sitio web, se abre en el navegador del sistema.
#[cfg(desktop)]
fn crear_ventana(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let cfg = app
        .config()
        .app
        .windows
        .first()
        .cloned()
        .ok_or("No hay ventana definida en tauri.conf.json")?;
    let manejador = app.handle().clone();
    tauri::WebviewWindowBuilder::from_config(app.handle(), &cfg)?
        .on_navigation(move |url| {
            let esq = url.scheme();
            let host = url.host_str().unwrap_or("");
            let interna = matches!(esq, "tauri" | "asset" | "about" | "blob" | "data")
                || host == "tauri.localhost";
            if !interna {
                abrir_enlace(&manejador, url.as_str());
            }
            interna
        })
        .build()?;
    Ok(())
}

// En Android la ventana la crea Tauri desde tauri.android.conf.json
#[cfg(not(desktop))]
fn crear_ventana(_app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    Ok(())
}


#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut b = tauri::Builder::default();

    // Una sola copia del programa a la vez
    #[cfg(desktop)]
    {
        b = b.plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
            // Doble clic en un .kln con el programa ya abierto: la segunda copia manda su ruta y se cierra
            entregar_rutas(app, rutas_kln(args.into_iter().skip(1)));
        }));
    }

    b.plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            kl_info,
            kl_get,
            kl_set,
            kl_del,
            kl_list,
            kl_list_meta,
            kl_path_of,
            kl_register,
            kl_open_path,
            kl_rename,
            kl_set_folder,
            kl_lock_tomar,
            kl_lock_soltar,
            kl_cambio_aceptar,
            kl_guardar_copia,
            kl_copias_conflicto,
            kl_nombre_equipo,
            kl_choose_save_path,
            kl_choose_open_paths,
            kl_choose_folder,
            kl_show_in_folder,
            kl_open_folder,
            kl_open_url,
            kl_save_file,
            kl_clip_read,
            kl_print_external,
            kl_take_pending,
            kl_sync_estado,
            kl_sync_url,
            kl_sync_conectar,
            kl_sync_desconectar,
            kl_sync_ahora,
            kl_sync_continuar,
            kl_sync_modo,
        ])
        .setup(|app| {
            let entorno_app = entorno(app);
            let datos_sync = entorno_app.datos.clone();
            let almacen = Almacen::nuevo(entorno_app);
            app.manage(Estado(Mutex::new(almacen)));
            app.manage(Sincro(Arc::new(sincro::Servicio::nuevo(datos_sync))));
            // Si ya había una cuenta de Dropbox conectada, la sincronización arranca sola
            if dropbox::leer_cuenta(&app.state::<Sincro>().0.archivo_cuenta()).is_some() {
                arrancar_sincro(app.handle());
            }
            // Archivos .kln con los que se lanzó el programa (Windows y Linux; en Mac llegan por RunEvent::Opened)
            app.manage(Pendientes(Mutex::new((false, rutas_kln(std::env::args().skip(1))))));

            crear_ventana(app)?;
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error al iniciar Kataline")
        .run(|app, evento| {
            // Al salir, se quitan los marcadores «en edición» que esta sesión había puesto
            if let tauri::RunEvent::Exit = evento {
                if let Some(e) = app.try_state::<Estado>() {
                    e.0.lock().unwrap_or_else(|x| x.into_inner()).marca_soltar_todas();
                }
                // Último ciclo corto: sube lo último y avisa que ya no se usan los documentos
                if let Some(s) = app.try_state::<Sincro>() {
                    s.0.parar.store(true, std::sync::atomic::Ordering::SeqCst);
                    sincro::ciclo_final(&s.0, &Anfitrion(app.clone()));
                }
                return;
            }
            // macOS: doble clic en un .kln (o «Abrir con…») llega como evento, no como argumento
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Opened { urls } = evento {
                let rutas = urls
                    .iter()
                    .filter_map(|u| u.to_file_path().ok())
                    .map(|p| p.to_string_lossy().to_string());
                entregar_rutas(app, rutas_kln(rutas));
            }
        });
}
