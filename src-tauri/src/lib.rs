// Kataline — programa de escritorio (Tauri 2).
// La lógica de archivos vive en almacen.rs (probada con `cargo test`). Aquí solo están:
//  - los comandos que la página llama por el puente (app/tauri-puente.js),
//  - los diálogos nativos de Abrir / Guardar / Carpeta,
//  - la ventana y los enlaces externos.

mod almacen;

use almacen::{con_extension, limpiar_nombre, Almacen, Entorno, EXT, NOMBRE_CARPETA};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

struct Estado(Mutex<Almacen>);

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
    Ok(bloquear(&estado).info())
}

#[tauri::command]
async fn kl_get(estado: State<'_, Estado>, clave: String) -> Result<Value, String> {
    bloquear(&estado).get(&clave)
}

#[tauri::command]
async fn kl_set(estado: State<'_, Estado>, clave: String, datos: Value) -> Result<Value, String> {
    bloquear(&estado).set(&clave, &datos)
}

#[tauri::command]
async fn kl_del(estado: State<'_, Estado>, clave: String) -> Result<Value, String> {
    bloquear(&estado).del(&clave)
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
    let (prueba, carpeta) = {
        let mut a = bloquear(&estado);
        (a.siguiente_ruta_prueba(), a.ruta_carpeta())
    };
    let elegido: Option<String> = match prueba {
        Some(v) => v.as_str().filter(|s| !s.is_empty()).map(|s| s.to_string()),
        None => {
            let nombre = limpiar_nombre(&texto_de(sugerido));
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
        None => {
            let mut d = app.dialog().file().set_title(NOMBRE_CARPETA);
            if let Some(padre) = carpeta.parent() {
                d = d.set_directory(padre);
            }
            d.blocking_pick_folder()
                .and_then(|f| f.into_path().ok())
                .map(|p| p.to_string_lossy().into_owned())
        }
    };
    match elegida {
        None => Ok(Value::Null),
        Some(e) => bloquear(&estado).comprobar_carpeta(&e),
    }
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
    } else if cfg!(target_os = "macos") || instalado {
        (alt.clone(), docs.join("Kataline"))
    } else if cfg!(debug_assertions) {
        (datos.join("datos"), datos.join("datos"))
    } else {
        (junto.join(NOMBRE_CARPETA), junto.join("Kataline-datos"))
    };
    Entorno { datos, carpeta_pred: pred, carpeta_alt: alt, carpeta_vieja: vieja }
}

// --- Arranque -----------------------------------------------------------------------------------

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut b = tauri::Builder::default();

    // Una sola copia del programa a la vez
    #[cfg(desktop)]
    {
        b = b.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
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
            kl_choose_save_path,
            kl_choose_open_paths,
            kl_choose_folder,
            kl_show_in_folder,
            kl_open_folder,
            kl_open_url,
        ])
        .setup(|app| {
            let almacen = Almacen::nuevo(entorno(app));
            app.manage(Estado(Mutex::new(almacen)));

            // La ventana se crea aquí (no desde la configuración) para poder vigilar la navegación:
            // si la página intenta salir a un sitio web, se abre en el navegador del sistema.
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
        })
        .run(tauri::generate_context!())
        .expect("error al iniciar Kataline");
}
