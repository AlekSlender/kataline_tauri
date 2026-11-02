# Kataline — prototipo mínimo de Tauri (0.3.0)

Esto NO es la nueva versión de Kataline. Es una prueba: la misma página de la
Vista Previa metida en una ventana de Tauri 2, para comprobar si el editor se
porta bien en Windows y, sobre todo, en Mac (WebKit).

- Funciona sin internet (React, JSZip y tipografías van dentro).
- Guarda en el almacenamiento interno de la ventana (IndexedDB). No hay
  archivos .kln, ni «Mis Katalines», ni menús nativos.
- Exportar e imprimir pueden fallar o no hacer nada: es esperado en esta fase.
- No toca tu programa de Electron ni sus documentos.

Estructura: `app/` (la página, `vendor/` y `fonts/`), `src-tauri/` (carcasa
mínima en Rust), `.github/workflows/compilar-tauri.yml` (receta; copia en
`compilar-tauri.yml.txt`), `PRUEBAS.md` (lista para ti).

Detalle técnico: `dragDropEnabled` está en `false` en `tauri.conf.json`; si no,
en Windows Tauri intercepta el arrastrar y soltar y no funcionaría el arrastre
de nodos. `Cargo.lock` fija versiones compatibles con Rust 1.85 (probado en
Linux); no lo borres.
