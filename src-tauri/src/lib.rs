// Carcasa mínima: solo abre la ventana y carga la página de la carpeta "app".
// No hay comandos propios ni acceso a archivos (eso viene en la migración real).
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("error al iniciar Kataline");
}
