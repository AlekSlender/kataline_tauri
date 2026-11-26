# Kataline — escritorio con Tauri (1.0.8)

Primera versión de Tauri que guarda documentos **.kln** de verdad, igual que
Electron 0.2.0: Archivo → Abrir…, Nuevo, Guardar como, Renombrar, «Mis Katalines…»,
plantillas y ajustes locales. Electron sigue siendo el respaldo; su repositorio
«kataline» no se toca.

## Novedades de la 1.0.8 (Android, paso 1: APK de prueba)

- El código se prepara para compilar también en Android: `arboard` (portapapeles) y el selector de carpetas solo existen en escritorio; en Android la ventana la crea Tauri con `src-tauri/tauri.android.conf.json`; «Mis Katalines» vive en la carpeta propia de la app; «guardar como» y «abrir…» devuelven vacío (los documentos se abren desde «Documentos guardados»).
- Nuevo flujo de GitHub: `.github/workflows/compilar-android.yml` («Compilar Kataline para Android») deja un APK de prueba (64 bits, firmado con la llave de depuración) en los artefactos.
- En escritorio no cambia nada (si algo falla al compilar, mandar el mensaje de error).

## Novedades de la 1.0.7

- **Ayuda (ES/EN) al día**: Empezar (pantalla de inicio, «doc», hoja en blanco), Archivos (menú, Mis Katalines, sincronización con Dropbox completa: conectar, estado, conflictos, aviso «en edición», modo manual, cambiar de carpeta, desconectar), Numeración y viñetas (viñetas con las señales ocultas), Panel de Navegación (la ✕), Personalizar y Alcances y limitaciones (qué hacer si el indicador dice «Sin conexión», «Hay que reconectar» o «Sincronización detenida»). Se quitó el texto de la 0.9 sobre poner «Mis Katalines» dentro de la carpeta de Dropbox.
- 23 textos de la interfaz que no tenían traducción al inglés ahora la tienen (pantalla de inicio, cuadro de Mis Katalines, avisos de «No se pudo…», etc.).

## Novedades de la 1.0.6

- Panel de navegación: cada documento tiene al extremo derecho de su cabecera un botón ✕ para cerrarlo (igual que «Cerrar» del menú o del clic derecho). Si era el último documento abierto, vuelve la pantalla de inicio.
- Arreglo de fondo: al cerrar un documento (con la ✕, el menú o el clic derecho), lo último que se escribió se guarda antes de cerrarlo. Antes, si se cerraba en el medio segundo siguiente a escribir, ese último texto podía perderse.

## Novedades de la 1.0.5

- Los avisos importantes (otro equipo abrió el documento, no se pudo guardar, no se pudo abrir) ya no desaparecen solos: se quedan hasta pulsar «Enterado». Los avisos breves de siempre («Selecciona primero un texto», etc.) siguen quitándose solos. Código: `klSay(mensaje, true)`.
- Las flechas del botón de guardar/sincronizar giran en el mismo sentido que apuntan (antes giraban al revés).

## Novedades de la 1.0.4

- Las viñetas ocultas (por «Ocultar señales» o a mano) ahora aparecen al pasar el mouse sobre **todo el nodo**, no solo sobre la viñeta.

## Novedades de la 1.0.3

- Pantalla de inicio: «Mis Katalines» pasa a ser el enlace «Configurar Mis Katalines». «Documento nuevo» abre el cuadro de guardar con el nombre «doc» (si ya existe, «doc (2)», «doc (3)»…). Cerrar la pantalla (✕ o Esc) cuando no hay nada abierto hace lo mismo que «Documento nuevo»; si se abrió desde el menú Archivo con documentos abiertos, solo se cierra.
- El nombre de archivo cuando no hay nada mejor (título vacío) ahora es «doc» en vez de «Sin título» (no depende del idioma).
- Cuadro de Mis Katalines: aviso de que esa carpeta es la que se sincroniza con Dropbox. Cuadro de Dropbox: botón «Mis Katalines…».
- Al abrir con «Abrir…» un archivo que no está en Mis Katalines, con Dropbox conectado: aviso (Ok / Mis Katalines… / «No volver a recordármelo»).
- El botón de guardar muestra flechas circulares que giran, con el color de acento, mientras se sincroniza; al pulsarlo guarda y sincroniza.
- Sincronización manual (por equipo): botón «Cambiar a sincronización manual/automática» en el cuadro de Dropbox. En manual no se sube ni baja nada hasta «Sincronizar ahora» o el botón de guardar; tampoco al cerrar.

## Novedades de la 1.0.2

- **Pantalla de inicio** (Archivo → «Pantalla de inicio»; sale sola al abrir Kataline si no hay documentos que restaurar, y al cerrar el último documento): Documento nuevo, Abrir…, Plantilla… y Mis Katalines…, con la lista de documentos guardados. Esc la cierra.
- **La hoja en blanco no se guarda como archivo hasta que se escribe algo** (se acabaron los «Sin título (2)», «(3)»…, que además se subían a Dropbox). Una hoja en blanco sin tocar tampoco se queda de pestaña cuando se abre otro documento. «Guardar» en el menú sí la guarda aunque esté vacía.
- **Viñetas**: con «Ocultar señales» (los lentes) también se ocultan las viñetas normales (no los checkbox ni los números). Una viñeta oculta, por los lentes o con «Ocultar viñeta» a mano, reaparece al pasar el mouse por encima. Nueva opción en Preferencias: «Incluir viñetas al ocultar señales» (activada por defecto).

## Novedades de la 1.0.1

- Arreglo en la sincronización: los nombres con tilde («Sin título.kln») se comparan en una sola forma de escritura. Antes, en un Mac con el sistema de archivos antiguo, «título» se guardaba con el acento aparte y Kataline lo veía como otro archivo distinto del de Dropbox (por eso la Mac no recibía los documentos del PC). Al actualizar, cada equipo vuelve a comparar todo desde cero (es seguro: nada se borra; si un nombre coincide con contenido distinto, queda una copia).
- El cuadro de Sincronización muestra la carpeta que se sincroniza y cuántos documentos hay al día.

## Novedades de la 1.0.0 (Bloque I: sincronización directa con Dropbox)

- Kataline se conecta a Dropbox por su cuenta (API, OAuth con PKCE), sin el programa de Dropbox: no cuenta como dispositivo del límite de 3 de las cuentas gratuitas. Solo ve su carpeta `Apps/…`.
- `src-tauri/src/sincro.rs`: el motor (compara «Mis Katalines» con Dropbox por revisión y huella; conflictos con copia; borrado contra edición gana la edición; freno ante borrados masivos). No depende de Tauri ni de la red: se prueba con `cargo test` (servidor de mentira). `dropbox.rs`: la conexión real. `lib.rs`: comandos `kl_sync_*`.
- Pantalla: Preferencias → «Sincronización con Dropbox…» y un indicador abajo a la derecha.
- La «App key» de la app registrada en Dropbox está en `dropbox.rs` (constante `APP_KEY`; es pública, con PKCE no hay clave secreta).
- Pendiente: Ayuda; WebDAV; Android.

## Novedades de la 0.6.0
- **Doble clic en un `.kln`** abre el documento en Kataline (si ya está abierta, lo añade a la ventana).
- **Ícono nuevo** (el logo de Kataline) en Windows, Mac y Linux.
- **«Acerca de»** (dentro de Ayuda) ahora muestra la versión.
- El instalador de Windows y el de Mac registran la extensión `.kln`. Con el `.exe` suelto: clic derecho en un `.kln` → Abrir con → Elegir otra aplicación → Kataline (marcar «Usar siempre»).

## Novedades de la 0.5.2
- **RTF:** más espacio entre el final de la Nota de un nodo y el texto del nodo siguiente.

## Novedades de la 0.5.1
- **Imprimir:** ya no sale primero una ventana de vista previa en blanco; solo la correcta.
- **ePUB:** nueva casilla «Cada nodo de primer nivel empieza en página nueva (capítulos)». Marcada = como antes
  (un archivo por capítulo). Desmarcada = el libro corre continuo, sin saltos de página, y la tabla de contenido
  sigue apuntando a cada nodo de primer nivel.

## Novedades de la 0.5.0 (Bloque B)
- **Exportar:** ePUB, RTF, HTML, texto, OPML, Markdown, «para imprimir» y el respaldo completo
  abren el «Guardar como» nativo (empieza en «Mis Katalines»). Los archivos binarios viajan
  como bytes crudos, sin codificar. El RTF y el OPML ya salen con su extensión real
  (`.rtf`, `.opml`), sin el «.txt» extra que hacía falta solo en claude.ai.
- **Portapapeles:** el botón/menú «Pegar» lee el portapapeles directamente del sistema
  (con formato), sin el aviso de permiso de Windows ni el globito de «Pegar» de Mac.
  Ctrl+V sigue igual. Usa la biblioteca `arboard`.
- **Imprimir:** igual que antes (hoja interna); además, en escritorio hay un botón
  «Imprimir desde el navegador» que abre la página lista en tu navegador (Ctrl/Cmd+P).
- **Arrastrar y soltar:** un archivo soltado sobre la ventana ya no puede reemplazar
  la página. (No se puede soltar un `.kln` para abrirlo; eso llega con el doble clic, Bloque C.)

## Qué cambió en la 0.4.0 (respecto al prototipo 0.3.0)
- `src-tauri/src/almacen.rs`: toda la lógica de archivos (en Rust, con 27 pruebas
  automáticas: `cargo test`). Es el equivalente de `main.js` de Electron.
- `src-tauri/src/lib.rs`: los comandos que llama la página, los diálogos nativos de
  Abrir / Guardar / Carpeta, la ventana y los enlaces externos.
- `app/tauri-puente.js`: crea `window.katalineDesktop` (lo que antes daba
  `preload.js`). La página `app/index.html` es la de Electron 0.2.0 con **una sola
  línea nueva** (el `<script>` del puente).
- `app/` completo viene de Electron 0.2.0, así que ya trae las tipografías
  igualadas (Fraunces variable, Inter estático 400/500/600/700, IBM Plex Mono).
- Se recuerda una sola copia del programa a la vez (si abres otra, trae al frente la primera).
- Los enlaces http/https/mailto se abren en el navegador del sistema; la ventana no sale de Kataline.

## Dónde queda «Mis Katalines» por defecto
- `kataline.exe` suelto (Windows) / Linux: una carpeta «Mis Katalines» junto al programa.
- Instalado con el instalador de Windows, y en Mac: `Documentos/Mis Katalines`
  (para no guardar tus documentos dentro de la carpeta de instalación).
- Si no se puede escribir ahí: `Documentos/Mis Katalines`.

## Los ajustes empiezan de cero
Tauri guarda su lista de documentos abiertos y sus ajustes en su propia carpeta
(no la de Electron). Los `.kln` que estén dentro de «Mis Katalines» aparecen solos;
los demás se abren con Archivo → Abrir….

## Cómo compilar
La receta de GitHub (`.github/workflows/compilar-tauri.yml`) **no cambió**.
Actions → Compilar Kataline (Tauri) → Run workflow → `solo-windows`.
`Cargo.lock` fija versiones compatibles con Rust 1.85 (probado en Linux); no lo borres.

## Variables solo para pruebas
`KATALINE_TEST_PATHS` (lista JSON: los diálogos «eligen» esas rutas en orden),
`KATALINE_DATA_DIR` (carpeta de datos del programa) y `KATALINE_FOLDER`
(carpeta «Mis Katalines» por defecto).
