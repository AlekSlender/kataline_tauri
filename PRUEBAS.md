# Lista de pruebas — archivos .kln en Tauri 0.4.0

Marca cada una: ✅ bien · ⚠️ raro (anota qué) · ❌ mal. Primero Windows; después Mac si puedes.
Consejo: pon `kataline.exe` en su propia carpeta vacía (por ejemplo `C:\Kataline-prueba\`),
así «Mis Katalines» se crea ahí al lado y es fácil de mirar.

## 1. Arranque y carpeta
- [ ] Abre y se ve igual que Electron (colores y tipografías)
- [ ] Aparece la carpeta «Mis Katalines» (junto al .exe; en Mac, en Documentos)
- [ ] Menú «Mis Katalines…»: muestra esa carpeta; «Abrir carpeta» la abre en el Explorador/Finder

## 2. Crear y guardar
- [ ] Documento nuevo → escribe unos nodos → espera 1 segundo → en la carpeta aparece su `.kln`
- [ ] Ábrelo con el Bloc de notas: es texto legible y empieza con `"formato": "Kataline"`
- [ ] Sigue escribiendo: el archivo se actualiza solo (revisa la hora de modificación)
- [ ] No quedan archivos `.tmp` sueltos en la carpeta

## 3. Guardar como
- [ ] Archivo → Guardar como…: el diálogo es el nativo del sistema y empieza en «Mis Katalines»
- [ ] Elige el Escritorio y un nombre sin escribir «.kln»: se crea `Nombre.kln` allí
- [ ] Sigue escribiendo: se actualiza ese archivo, no uno nuevo en «Mis Katalines»
- [ ] Guardar como sobre un nombre que ya existe: el sistema pregunta si reemplazar
- [ ] Cancelar el diálogo no hace nada ni da error

## 4. Abrir
- [ ] Archivo → Abrir…: elige un `.kln` de otra carpeta (uno de Electron 0.2.0 si tienes): se abre con todo
- [ ] Elige dos a la vez: se abren los dos
- [ ] Abrir uno que ya está abierto: no se duplica
- [ ] Rompe uno a propósito (borra una llave `}` con el Bloc de notas) y ábrelo: mensaje de error claro, el programa sigue bien

## 5. Renombrar
- [ ] Renombra un documento: el archivo cambia de nombre en la carpeta
- [ ] Con un nombre que ya existe: avisa y no pisa nada
- [ ] Un nombre con `: ? /`: se limpia sin errores
- [ ] Sigue escribiendo después de renombrar: se guarda en el archivo renombrado

## 6. Cerrar y reabrir
- [ ] Cierra el programa y ábrelo: siguen abiertos los mismos documentos, con su texto
- [ ] Con un documento abierto que está en el Escritorio (Guardar como): también vuelve

## 7. Archivos movidos y copiados (con el programa cerrado)
- [ ] Mueve un `.kln` a una subcarpeta de «Mis Katalines» y abre el programa: sigue ahí, sin duplicarse
- [ ] Copia un `.kln` en el Explorador (Copiar/Pegar): al abrir hay dos documentos y editar uno no cambia el otro
- [ ] Mueve un `.kln` fuera de «Mis Katalines» (al Escritorio): no aparece solo; con Abrir… sí se abre y conserva su identidad

## 8. Borrar de la lista
- [ ] Quita un documento de la lista: el archivo `.kln` sigue en la carpeta (nunca se borra)

## 9. Cambiar la carpeta
- [ ] «Mis Katalines…» → cambiar carpeta → elige otra: los documentos nuevos van allí
- [ ] Los documentos de antes siguen funcionando donde estaban
- [ ] Cierra y abre: recuerda la carpeta nueva

## 10. Plantillas y ajustes
- [ ] Guarda una plantilla: aparece en `Mis Katalines\Plantillas` y sigue ahí al reabrir
- [ ] Un ajuste (por ejemplo tema oscuro o el zoom) se recuerda al reabrir

## 11. Otros
- [ ] «Mostrar en la carpeta» de un documento abre el Explorador/Finder con ese archivo
- [ ] Un enlace `https://` (en una Nota o nodo): al hacer clic (o Ctrl+clic) se abre en el navegador y la ventana de Kataline no cambia
- [ ] Abre una segunda copia del programa: no se abre otra; la primera pasa al frente
- [ ] Sin internet: todo igual
- [ ] Si tienes una carpeta vieja «Kataline-datos» junto al programa: se convierte sola la primera vez

## Solo Mac
- [ ] «Mis Katalines» queda en `Documentos`; el primer acceso puede pedir permiso a Documentos: concédelo
- [ ] Los diálogos son los de macOS y Cmd+C / V / Z siguen funcionando

Anota la versión de macOS y de Windows que usas.
