# Lista de pruebas — Bloque B en Tauri 0.5.2 (versión del .exe: 0.5.2)

## 00. Nuevo en 0.5.2
- [ ] Exportar RTF de un documento con Notas largas: entre el final de la Nota y el nodo siguiente hay un espacio claro (como el de un párrafo)
- [ ] Los nodos que NO vienen después de una Nota quedan igual que antes
- [ ] Una Nota que termina en tabla: el espacio sigue viéndose bien

## 0. Nuevo en 0.5.1

## 0. Nuevo en 0.5.1
- [ ] «Imprimir»: aparece **una sola** ventana de impresión, con la vista previa correcta (sin la ventana en blanco)
- [ ] Exportar ePUB con la casilla «Cada nodo de primer nivel empieza en página nueva» **marcada**: cada nodo de primer nivel empieza en página nueva
- [ ] Con la casilla **desmarcada**: el texto corre continuo, sin saltos de página; el índice del lector sigue llevando a cada nodo de primer nivel
- [ ] La casilla solo aparece al elegir ePUB

# (Lista completa del Bloque B)

Marca cada una: ✅ bien · ⚠️ raro (anota qué) · ❌ mal. Primero Windows; después Mac si puedes.
Antes de empezar: Archivo debe decir «Abrir…» y «Mis Katalines…», y `kataline.exe` debe ser versión **0.5.0**
(clic derecho → Propiedades → Detalles). Para tener algo que exportar: un documento con 3-4 nodos,
alguno con negrita/color, una Nota con una tabla y una imagen.

## 1. Exportar (Archivo → Exportar…; el botón ahora dice «Guardar como…»)
Para cada formato: elige uno, pulsa «Guardar como…», acepta el nombre sugerido en «Mis Katalines» y abre el resultado.
- [ ] **ePUB**: se guarda y se abre en un lector (Calibre, Edge, Apple Books); salen capítulos, imagen y tabla
- [ ] **RTF**: el archivo termina en `.rtf` (NO `.rtf.txt`) y se abre en Word / WordPad / Pages
- [ ] **HTML**: se abre en el navegador
- [ ] **Texto plano** y **Markdown**: se abren en el Bloc de notas
- [ ] **OPML**: termina en `.opml` (no `.opml.txt`); Archivo → Importar lo vuelve a leer
- [ ] Los acentos y la ñ del nombre del documento se ven bien en el nombre del archivo
- [ ] Después de guardar, aparece un aviso corto «Guardado: (ruta)» y el cuadro se cierra
- [ ] **Cancelar** el «Guardar como» del sistema: no pasa nada, ningún error, el cuadro de Exportar sigue abierto
- [ ] Guardar encima de un archivo que ya existe: el sistema pregunta si reemplazar
- [ ] Borra la extensión al escribir el nombre (por ejemplo `libro` sin `.epub`): el archivo se crea con la extensión
- [ ] Un documento grande (muchas imágenes): exporta ePUB sin congelar la ventana
- [ ] Archivo → Respaldo completo… → «Guardar respaldo»: se guarda el `.json` con el diálogo nativo
- [ ] Archivo → Respaldo completo… → «Restaurar desde un respaldo…»: lee ese mismo archivo
- [ ] Archivo → Importar…: elige uno de los archivos que exportaste (RTF, ePUB, OPML): se importa bien

## 2. Imprimir (Archivo → Imprimir…)
- [ ] «Imprimir»: aparece la ventana de impresión del sistema con la hoja (fondo blanco, texto negro)
- [ ] Desde esa ventana, «Guardar como PDF» / «Microsoft Print to PDF» genera un PDF correcto
- [ ] Imprime solo lo elegido (documento completo / nodo / selección), no toda la ventana de Kataline
- [ ] «Guardar página para imprimir»: guarda un `.html` con el diálogo nativo
- [ ] «Imprimir desde el navegador»: se abre tu navegador con la página; Ctrl+P (Cmd+P en Mac) funciona
- [ ] **Mac:** ¿«Imprimir» hace algo? Si no sale nada, anótalo; entonces «Imprimir desde el navegador» queda como método principal en Mac

## 3. Portapapeles
- [ ] Copia texto con negrita desde una página web o Word, y en Kataline usa el botón/menú **Pegar**:
      se pega con formato y **NO sale el aviso** «tauri.localhost quiere ver…» (Windows)
- [ ] Copia texto simple del Bloc de notas y usa el botón Pegar: se pega
- [ ] Copia una tabla de Excel y pégala con el botón: se arma la tabla
- [ ] Con el portapapeles vacío o con solo una imagen, el botón Pegar no da error feo
- [ ] Ctrl+V dentro de un nodo y de una Nota sigue funcionando igual que antes (con formato y como texto limpio)
- [ ] Copiar y pegar nodos dentro de Kataline (Ctrl+C / Ctrl+V sobre nodos) sigue igual
- [ ] **Mac:** no sale el globito de «Pegar» al usar el botón

## 4. Arrastrar y soltar
- [ ] Arrastrar nodos en el Panel de Navegación y en el documento funciona como antes (Windows)
- [ ] Soltar un `.kln`, una imagen o un PDF desde el Explorador sobre una zona vacía de la ventana: no pasa nada y la página NO se reemplaza
- [ ] Soltar una imagen sobre una Nota: se inserta (igual que antes)
- [ ] Después de soltar archivos por error, todo sigue funcionando y no se perdió nada de lo escrito

## 5. Que no se haya roto nada del Bloque A
- [ ] Crear documento, escribir, esperar 1 s: el `.kln` se guarda
- [ ] Guardar como…, Abrir…, Renombrar, cerrar y reabrir: todo igual
- [ ] «Mis Katalines» sigue donde estaba (junto al `.exe`) y tus documentos siguen ahí

## Para Mac (cuando la tengas)
Además de lo de arriba, la lista pendiente del Bloque A: los diálogos de macOS, `Documentos/Mis Katalines`
y el permiso a Documentos. Compila con la opción `todas`.
