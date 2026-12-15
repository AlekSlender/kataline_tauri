// Evita que en Windows se abra una consola negra junto a la ventana.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    kataline_lib::run()
}
