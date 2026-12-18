# Pruebas de la 2.2.2 (tableta: ensanchar el panel de navegación con el dedo)

No cambia la parte nativa ni el `.yml`. Incluye todo lo de la 2.2.0 y 2.2.1.

**Panel de navegación (tableta, y también celular):**
- [ ] El borde derecho del panel de navegación tiene ahora una **franja de agarre más ancha**, con una línea fina que la delata. Pon el dedo sobre ella y arrastra a la derecha: el panel se ensancha hasta donde lo lleves (máximo 700 px en pantallas grandes) y a la izquierda se estrecha (mínimo 160 px).
- [ ] El ancho que dejes se recuerda al volver a abrir Kataline.
- [ ] Arrastrar la franja no abre ni cierra paneles ni desplaza el texto.
- [ ] En el celular (pantalla angosta) la franja sigue funcionando como antes.
- [ ] **Escritorio:** el borde se arrastra con el ratón igual que siempre. Acerca de dice «Versión: 2.2.2 beta».

---

# Pruebas de la 2.2.1 (Android: nombre al crear documentos y gestos en tableta)

Incluye todo lo de la 2.2.0 (sincronización «modo simple»; sus pruebas están más abajo). No cambia el `.yml`.

**Documento nuevo (celular y tableta):**
- [ ] «Documento nuevo» (pantalla de inicio, Archivo → Nuevo documento y «Plantilla… → en blanco») ahora **pide el nombre primero**, con «doc» ya seleccionado. Escribes el nombre y pulsas «Guardar» (o Intro del teclado): el documento se crea con ese nombre.
- [ ] Si lo dejas como «doc» y ya existe uno, se llama «doc (2)».
- [ ] «Cancelar» no crea nada.
- [ ] Al crear desde una plantilla, el nombre sugerido es el de la plantilla.

**Gestos en tableta (Lenovo Yoga Tab 13 Pro y otras pantallas grandes):**
- [ ] Deslizar rápido el dedo hacia la derecha abre el panel de navegación (o cierra el de estilos si estaba abierto); hacia la izquierda lo cierra (o abre el de estilos). Igual que en el celular.
- [ ] El gesto no estorba al desplazarte hacia arriba y abajo ni al seleccionar texto; si ves que se activa sin querer, dímelo.
- [ ] Los botones «Panel de navegación» y «Panel de estilos» siguen funcionando.
- [ ] **Hipótesis:** esto corrige el gesto si el sistema de tu tableta lo reporta como pantalla táctil; si sigue sin responder, cuéntame qué hace exactamente.
- [ ] Acerca de dice «Versión: 2.2.1 beta».

---

# Pruebas de la 2.2.0 (sincronización «modo simple»)

Cambia el motor de sincronización (parte nativa): hay que instalarla en **todos** tus equipos (PC, Mac, Linux, celular, tableta). Para Android, el `.yml` no cambia: solo reemplaza `app`, `src-tauri` y los archivos sueltos y compila como siempre. Si la compilación falla, no borres nada y mándame el texto del paso en rojo.

**Qué cambió, en simple**
- Si dos equipos cambian el mismo documento, **gana la modificación más reciente** y la otra se sustituye, sin crear «(copia de EQUIPO)». Dropbox guarda el historial de versiones (en la web: clic derecho en el archivo → «Historial de versiones»), así que lo reemplazado se puede recuperar.
- Solo se sigue creando una copia cuando las fechas no se pueden comparar con seguridad: se desconoce una o difieren menos de 2 minutos.
- El freno de seguridad solo actúa con **8 documentos o más** (antes, desde 3). Cuando actúa, sale un aviso que no se quita solo, y el botón de sincronización dice «Sincronización detenida».

**Antes de probar:** no borres nada a mano en Dropbox ni en «Mis Katalines» (ese fue el origen de gran parte del lío). Las copias «(copia de …)» que ya existen se quedan; bórralas desde Kataline cuando quieras.

**Pruebas (con dos equipos, por ejemplo celular y escritorio):**
- [ ] Edita un documento en el celular, espera a que sincronice y luego edítalo en el escritorio (con el celular ya cerrado en ese documento). Al sincronizar, el escritorio y el celular quedan con la versión más reciente, **sin ninguna copia nueva**.
- [ ] Crea un documento en un equipo: aparece en el otro (Abrir…) sin pasos extra ni avisos.
- [ ] Renombra un documento: el nombre viejo desaparece de Dropbox y aparece el nuevo, sin copias.
- [ ] Edita el mismo documento en dos equipos casi al mismo tiempo (menos de 2 minutos entre uno y otro, sin tener marcador «en uso»): en este caso sí se guarda una copia, como antes.
- [ ] Si el freno llega a detener la sincronización, aparece el aviso grande («La sincronización con Dropbox se detuvo por seguridad…») y el botón de sincronización lo dice. Confirmar con «Sí, continuar» en Configuración → Sincronizar con Dropbox sigue funcionando.
- [ ] Acerca de dice «Versión: 2.2.0 beta».

---

# Pruebas de la 2.1.2 (renombrar documentos desde el panel en Android)

No cambia la parte nativa ni el `.yml`: solo reemplaza `app`, `src-tauri` y los archivos sueltos.

**Renombrar (celular y tableta):** en el panel de navegación, mantén pulsado el nombre del documento → «Renombrar…».
- [ ] El campo de nombre trae ahora un botón **Guardar** al lado. Escribe el nombre nuevo y pulsa «Guardar»: el nombre cambia en el panel.
- [ ] La tecla de confirmar del teclado de Android (Intro / Listo) también lo guarda.
- [ ] En Dropbox, tras unos segundos, el nombre viejo desaparece y aparece el nuevo.
- [ ] Si algo no responde, cierra el documento y mira si en «Abrir» aparece con el nombre nuevo; cuéntame qué viste.

**Escritorio (que nada se rompa):**
- [ ] Renombrar con Intro sigue funcionando; ahora también se ve el botón «Guardar». Acerca de dice «Versión: 2.1.2 beta».

---

# Pruebas de la 2.1.1 (Android: «Guardar como…» con nombre editable)

No cambia la parte nativa ni el `.yml`: solo reemplaza `app`, `src-tauri` y los archivos sueltos. Se instala encima de la 2.1.0.

**Guardar como… (celular y tableta):** Archivo → Guardar como…
- [ ] Aparece un cuadro con el nombre actual ya seleccionado y el teclado listo. Escribes el nombre nuevo.
- [ ] «Guardar» crea la copia con ese nombre y sigues trabajando en ella; el original queda como estaba.
- [ ] Si ya existe otro documento con ese nombre, Kataline agrega un número («Nombre (2)») en vez de reemplazarlo.
- [ ] «Cancelar» (o el botón atrás del teclado y volver) no crea nada.
- [ ] El botón «Guardar» se desactiva si el nombre queda vacío.

**Escritorio (que nada se rompa):**
- [ ] «Guardar como…» sigue abriendo el cuadro del sistema para elegir carpeta y nombre. Acerca de dice «Versión: 2.1.1 beta».

---

# Pruebas de la 2.1.0 (Android: exportar/compartir e icono de Kataline)

**Primero:** copia `compilar-android.yml` a `.github/workflows/` (reemplaza el anterior; cambió: pone el icono y agrega código nativo para exportar). Sube todo con GitHub Desktop y ejecuta «Compilar Kataline para Android». Se instala **encima** de la anterior (misma llave). Antes de borrar las ejecuciones viejas, guarda el APK 2.0.1 por si necesitas volver.
**Si la compilación falla**, no borres nada y mándame el texto del paso en rojo (los pasos nuevos son «Ajustar barras y teclado de Android» y «Poner el icono de Kataline»).

**Icono (celular y tableta):**
- [ ] El icono de Kataline (K negra con pluma blanca sobre fondo dorado) aparece en el cajón de apps y en la pantalla de inicio, en lugar del genérico.
- [ ] Se ve bien recortado en el círculo o forma que use tu lanzador. Si el logo te parece chico o grande dentro del círculo, dímelo.
- [ ] Si sigue saliendo el icono viejo, reinicia el aparato (algunos lanzadores guardan el icono en caché) y avísame.

**Exportar (celular y tableta):** Archivo → Exportar…
- [ ] La ventana muestra tres botones: Cancelar, **Compartir…** y **Guardar en Descargas**.
- [ ] «Guardar en Descargas» (prueba OPML, Markdown, HTML, texto, RTF y ePUB): avisa «Guardado en Descargas: nombre.ext». El archivo aparece en la carpeta Descargas (app Archivos) con su extensión correcta, sin «.txt» de más.
- [ ] El archivo se abre bien: el RTF en Word o un lector, el ePUB en un lector de libros, el OPML al importarlo de vuelta en Kataline.
- [ ] «Compartir…» abre el menú de Android; envíalo a ti misma por correo o a tu nube. Avisa que también quedó una copia en Descargas.
- [ ] Si exportas dos veces el mismo documento, Android le agrega «(1)» al nombre en vez de reemplazarlo.
- [ ] «Archivo → Respaldo completo» también se guarda en Descargas.
- [ ] **Hipótesis:** si aparece un aviso de error al guardar o compartir, anota el texto exacto.

**Escritorio (que nada se rompa):**
- [ ] Exportar sigue mostrando «Guardar como…» y el cuadro del sistema, igual que antes. Acerca de dice «Versión: 2.1.0 beta».

---

# Pruebas de la 2.0.1 (iconos del menú de Tabla y «Seleccionar celdas»)

Esta versión no cambia el flujo de Android ni la parte nativa: se instala encima de la 2.0.0 sin desinstalar nada.

**Iconos del menú Tabla (PC, Mac y celular):**
- [ ] Insertar fila arriba/abajo e insertar columna izquierda/derecha: una miniatura de la tabla con el «+» del lado por donde entra lo nuevo.
- [ ] Borrar fila y Borrar columna: la fila o columna sombreada con una «×» a un lado.
- [ ] Combinar celdas (banda superior unida) y Separar celdas (banda superior dividida) se distinguen entre sí.
- [ ] «Seleccionar celdas» tiene su icono (cuadrícula con un bloque sombreado).
- [ ] Se ven bien a ese tamaño y en tema claro y oscuro. Si te parecen pequeños, dime y los subo.

**Seleccionar celdas (celular):**
- [ ] Toca una celda de una tabla en una Nota → menú Tabla → «Seleccionar celdas»: la celda queda marcada.
- [ ] Toca otra celda: se marca el bloque entre las dos. Arrastra el dedo sobre varias celdas: el bloque crece.
- [ ] Con el bloque marcado, «Combinar celdas», «Color de la celda» y «Borrar fila/columna» actúan sobre todo el bloque.
- [ ] Tocar fuera de la tabla termina el modo. Si usas «Combinar celdas» sin seleccionar, el aviso te manda a «Tabla → Seleccionar celdas».
- [ ] **Hipótesis:** si el teclado se abre o la selección de texto de Android se cruza, dímelo y lo ajusto.

**Escritorio (que nada se rompa):**
- [ ] Arrastrar con el ratón y Mayús+clic siguen seleccionando celdas igual. «Seleccionar celdas» del menú solo marca la celda actual.
- [ ] Acerca de dice «Versión: 2.0.1 beta».

---

# Pruebas de la 2.0.0 (Android: guardar, abrir y crear documentos + llave de firma)

**Primero (una sola vez):** copia `compilar-android.yml` a `.github/workflows/` (reemplaza el anterior), sube todo con GitHub Desktop y ejecuta «Compilar Kataline para Android». Por defecto genera la versión **release** (más ligera) firmada con tu llave. Si falla, vuelve a ejecutarlo eligiendo «tipo: depuracion» y mándame el texto del paso en rojo.
**Desinstala la versión anterior del celular antes de instalar esta** (la primera vez con la llave fija; después ya no hará falta). Nada se pierde: está en Dropbox.

**Documento nuevo (celular):**
- [ ] En la pantalla de inicio, «Documento nuevo» abre un documento en blanco al instante, sin cuadros. Al escribir algo se guarda como «doc».
- [ ] Repetirlo con «doc» ya existente: el siguiente se llama «doc (2)», luego «doc (3)».
- [ ] Archivo → Nuevo documento → «Plantilla…» y crear un documento en blanco: también funciona sin cuadros.

**Abrir y «Mis Katalines» (celular):**
- [ ] «Abrir…» (pantalla de inicio o menú Archivo) muestra «Documentos guardados»: lista de filas grandes con buscador. Tocar un documento lo abre.
- [ ] Si la lista se abrió desde la pantalla de inicio, la ✕ regresa a esa pantalla.
- [ ] «Archivo → Mis Katalines…» y «Configurar Mis Katalines» muestran esa misma lista (ya no el cuadro de carpeta).
- [ ] Los documentos que llegan de otro equipo por Dropbox aparecen en la lista.

**Guardar como (celular):**
- [ ] «Guardar como…» crea al instante una copia con el nombre «Nombre (2)» y sigues trabajando en ella; el original queda como estaba. Se puede renombrar después.

**Guardar al salir (celular):**
- [ ] Escribe algo, cambia enseguida a otra app (o apaga la pantalla) sin esperar, y vuelve: el texto está. Mejor aún, cierra la app deslizándola desde las recientes y ábrela de nuevo.

**Llave de firma:**
- [ ] El APK nuevo pesa mucho menos que los ~152 MB anteriores.
- [ ] La siguiente versión que instales **encima** de esta no pide desinstalar nada.

**Escritorio (que nada se rompa):**
- [ ] Acerca de dice «Versión: 2.0.0 beta». «Abrir…», «Documento nuevo», «Guardar como…» y «Mis Katalines…» funcionan igual que en la 1.1.x (con sus cuadros del sistema).

---

# Pruebas de la 1.1.1 (Android: tablas y resaltados)

**Esta versión no cambia `compilar-android.yml`: no hay que copiarlo.** Desinstala la versión anterior antes de instalar el APK nuevo (nada se pierde: está en Dropbox).

**Tablas (celular):**
- [ ] Pasar el dedo por encima de los bordes de las casillas de una tabla ya **no** cambia el alto ni el ancho.
- [ ] Mantener el dedo sobre un borde unos 0.4 segundos (vibra un poquito) y arrastrar **sí** cambia el alto de la fila o el ancho de la columna.
- [ ] Un toque rápido sobre una casilla sigue poniendo el cursor.

**Resaltados:**
- [ ] Mantén pulsado el botón del marcador (con el modo apagado o encendido): salen los colores y «Eliminar todos los resaltados».
- [ ] Al elegirlo pregunta «¿Quitar todos los resaltados de este documento?». Con «Sí, quitar» desaparecen los resaltados de todos los nodos y Notas, y avisa cuántos.
- [ ] «Deshacer» (Ctrl+Z, o el botón de deshacer) los devuelve.
- [ ] El color de fondo de los nodos y de los Estilos no cambia.

**Escritorio:**
- [ ] Todo igual que antes. Clic derecho en el marcador ahora también muestra «Eliminar todos los resaltados». Acerca de dice «Versión: 1.1.1 beta».

---

# Pruebas de la 1.1.0 (Android: arreglos de uso en el celular)

**Primero:** copia `compilar-android.yml` a `.github/workflows/` (reemplaza el anterior), sube todo con GitHub Desktop y ejecuta «Compilar Kataline para Android». Al instalar, desinstala antes la versión anterior (nada se pierde: está en Dropbox).

**Escritorio (que nada se rompa):**
- [ ] Compila en Windows y Acerca de dice «Versión: 1.1.0 beta». Negritas/itálicas en la barra, resaltado y menús funcionan igual que antes.

**Barras del sistema (celular):**
- [ ] La barra de arriba (hora, batería) y la de abajo (gestos) se ven oscuras, con los iconos claros, en tema claro y en tema oscuro.
- [ ] Al abrir el teclado, las barras de menús y herramientas de Kataline se quedan a la vista aunque el nodo esté muy abajo.

**Barra de formato:**
- [ ] Negritas, itálicas, subrayado y tachado obedecen al **primer** toque.
- [ ] Con el resaltado encendido, al seleccionar texto con el dedo se resalta solo (tarda menos de un segundo después de soltar).
- [ ] Selecciona varios nodos por el margen izquierdo: negritas/itálicas/subrayado/tachado se aplican a todos; con otro toque se quitan.

**Menús:**
- [ ] Selecciona texto y mantén pulsado: el menú sale debajo (o encima) del texto y no tapa los sujetadores de Android.
- [ ] Los menús emergentes se arrastran sujetándolos de la barrita de arriba (con el dedo y con la pluma).

**Paneles:**
- [ ] Arrastrar una tabla ancha dentro de una Nota la desplaza, sin abrir el panel de Estilos.
- [ ] El panel de Estilos (deslizar a la izquierda) y el de Navegación (a la derecha) abren con un deslizamiento rápido; uno lento no los abre.

---

# Pruebas de la 1.0.8 (Android, paso 1: ¿abre en el celular?)

**Escritorio (para confirmar que no se rompió nada):**
- [ ] Compila en Actions (Windows) sin errores y Acerca de dice «Versión: 1.0.8 beta». Si falla, mándame el mensaje de error.
- [ ] Todo lo que ya funcionaba (sincronización con Dropbox, pantalla de inicio, «Documento nuevo» con cuadro de guardar, «Abrir…», «Mis Katalines…», pegar texto) sigue igual.

**Android:**
- [ ] En GitHub → Actions → «Compilar Kataline para Android» → Run workflow. Espera a que termine (puede tardar 15–25 min la primera vez).
- [ ] Si termina en verde: baja el artefacto «Kataline-Android-APK» (es un .zip con el .apk dentro) y pásalo al celular.
- [ ] Instálalo (el celular pedirá permiso para «instalar apps de origen desconocido»). Si falla en rojo: copia las últimas líneas del paso que falló y mándamelas.
- [ ] La app abre y se ve la pantalla de inicio. Prueba escribir en una hoja en blanco (X o «Documento nuevo»): escribe algo y comprueba que se guarda.
- [ ] «Documentos guardados»: aparece lo que escribiste.
- [ ] Preferencias → «Sincronización con Dropbox…» → Conectar: se abre Dropbox en el navegador del celular; autoriza, copia el código, vuelve a Kataline y pégalo. Debe decir «Conectado».
- [ ] Los documentos de la PC/Mac aparecen en «Documentos guardados» del celular.
- [ ] Anota todo lo que se vea mal o no funcione (aunque sea pequeño): esa es justo la lista de lo que arreglaremos en los siguientes pasos.

# Pruebas nuevas de la 1.0.7 (Ayuda al día y textos en inglés)

- [ ] Acerca de dice «Versión: 1.0.7 beta».
- [ ] Preferencias → Ayuda → «Empezar»: sale «Al abrir Kataline» (pantalla de inicio, «doc», hoja en blanco).
- [ ] Ayuda → «Archivos»: «Mis Katalines: tu carpeta de documentos» y «Varios equipos: sincronizar con Dropbox» (conectar, qué se sincroniza, estado, conflictos, aviso «en edición», manual, cambiar de carpeta, desconectar). Ya no dice que «Mis Katalines» deba estar dentro de la carpeta de Dropbox.
- [ ] Ayuda → «Numeración y viñetas», «Panel de Navegación», «Personalizar» y «Alcances y limitaciones»: salen los párrafos nuevos.
- [ ] El botón «EN» de la Ayuda muestra lo mismo en inglés (When you open Kataline, Several computers: syncing with Dropbox, etc.). Lee los textos y anota lo que no suene bien o no corresponda a lo que ves en pantalla.
- [ ] Con el programa en inglés (Preferencias → Language), la pantalla de inicio, el cuadro de Mis Katalines y el de Sincronización con Dropbox salen en inglés, sin frases en español.
- [ ] Prueba la búsqueda de la Ayuda con «Dropbox», «manual», «viñetas» y «doc»: encuentra las secciones nuevas.

# Pruebas nuevas de la 1.0.6 (botón para cerrar documentos)

- [ ] Acerca de dice «Versión: 1.0.6 beta».
- [ ] En el panel de navegación, cada documento muestra una ✕ al extremo derecho de su cabecera (discreta; se marca al pasar el mouse). Con un título largo, el título se recorta con «…» y la ✕ sigue visible.
- [ ] Con varios documentos abiertos, la ✕ de uno lo cierra sin afectar a los demás (también si no es el activo).
- [ ] Un clic en la ✕ no expande/colapsa el documento ni inicia un arrastre.
- [ ] Cierra el último documento con la ✕: vuelve la pantalla de inicio.
- [ ] Escribe una frase y cierra el documento de inmediato (con la ✕ o con Archivo → Cerrar): al volver a abrirlo desde «Documentos guardados», la frase está.

# Pruebas nuevas de la 1.0.5 (avisos con «Enterado» y sentido de las flechas)

- [ ] Acerca de dice «Versión: 1.0.5 beta».
- [ ] Abre un documento que el otro equipo tiene abierto: el aviso rojo «lo abrió ahora… Cuida que no lo editen a la vez» se queda en pantalla hasta pulsar «Enterado».
- [ ] Un aviso breve (por ejemplo, pulsar un botón de formato sin texto seleccionado) sigue desapareciendo solo.
- [ ] Las flechas circulares al sincronizar giran en el sentido que apuntan sus puntas (contrario a las manecillas del reloj).

# Pruebas nuevas de la 1.0.4 (viñetas ocultas visibles al pasar el mouse sobre el nodo)

- [ ] Acerca de dice «Versión: 1.0.4 beta».
- [ ] Con «Ocultar señales» (los lentes): pasa el mouse por cualquier parte de la línea de un nodo (el texto, el espacio a su derecha): su viñeta aparece. Al salir del nodo, se vuelve a ocultar. Solo aparece la del nodo donde estás, no las de los demás.
- [ ] Lo mismo con una viñeta oculta a mano («Ocultar viñeta» con clic derecho).
- [ ] Probar en la Mac con Catalina que aparece sin parpadeos raros.

# Pruebas nuevas de la 1.0.3 (pantalla de inicio afinada, flechas de sincronización y modo manual)

- [ ] Acerca de dice «Versión: 1.0.3 beta».
- [ ] Pantalla de inicio: ya no hay botón «Mis Katalines…»; abajo hay el enlace «Configurar Mis Katalines», que abre el cuadro de Mis Katalines (con la frase de Dropbox en negritas).
- [ ] «Documento nuevo» abre el cuadro de guardar con el nombre «doc.kln». Si ya hay un «doc.kln» en la carpeta, sugiere «doc (2).kln».
- [ ] Con nada abierto (arranque sin documentos o tras cerrar el último), pulsar la ✕ o Esc de la pantalla de inicio abre ese mismo cuadro de guardar. Si cancelas, te quedas con una hoja en blanco que no se guarda hasta que escribas.
- [ ] Con un documento abierto, Archivo → «Pantalla de inicio» y ✕: solo cierra, sin pedir guardar.
- [ ] Un documento que guardas con título vacío se llama «doc.kln» (no «Sin título»).
- [ ] Con Dropbox conectado: Preferencias → Sincronización con Dropbox… tiene el botón «Mis Katalines…», que cierra ese cuadro y abre el de Mis Katalines. Al cambiar de carpeta, el cuadro avisa qué pasará con Dropbox.
- [ ] Con Dropbox conectado, «Abrir…» y elegir un archivo de otra carpeta (por ejemplo, Escritorio): sale el aviso con «Ok» y «Mis Katalines…». Si marcas «No volver a recordármelo», no vuelve a salir. Si el archivo está dentro de Mis Katalines (o una subcarpeta), no sale. Sin Dropbox conectado, no sale.
- [ ] Mientras sincroniza (por ejemplo, al guardar un documento grande o con «Sincronizar ahora»), el disquete de la barra se cambia por flechas circulares que giran, del color de acento del tema, y vuelve al disquete al terminar. Una sincronización muy breve no las muestra (parpadeo).
- [ ] Clic en el botón de guardar: guarda y sincroniza enseguida.
- [ ] «Cambiar a sincronización manual»: el indicador de abajo a la derecha dice «Manual…». Guarda un cambio: NO llega a Dropbox hasta que pulses «Sincronizar ahora» (o el botón de guardar). Cierra y abre Kataline: no sincroniza solo. «Cambiar a sincronización automática» vuelve a lo de antes y sincroniza enseguida.
- [ ] El modo manual se recuerda al cerrar y abrir Kataline, y es solo de ese equipo (el otro puede estar en automático).

# Pruebas nuevas de la 1.0.2 (pantalla de inicio, hoja en blanco sin archivo y viñetas)

- [ ] Acerca de dice «Versión: 1.0.2 beta».
- [ ] Abre Kataline con la lista de documentos abiertos vacía (por ejemplo, después de cerrar todo): sale la pantalla de inicio. Con documentos abiertos de la vez anterior, NO sale: se abren como siempre.
- [ ] «Documento nuevo» cierra la pantalla. Mira tu carpeta «Mis Katalines» (y Dropbox): no aparece ningún archivo hasta que escribes la primera letra.
- [ ] Al escribir, el archivo se crea con el nombre de lo que escribiste en el primer nodo. Ya no aparecen «Sin título (2)», «(3)»… al abrir y cerrar Kataline varias veces.
- [ ] Cierra el último documento abierto: vuelve la pantalla de inicio y no se crea ningún archivo nuevo.
- [ ] En la lista «Documentos guardados» aparecen los de «Mis Katalines» (también los que llegaron de otro equipo por Dropbox). Un clic abre uno; la hoja en blanco sin usar desaparece de las pestañas.
- [ ] «Abrir…», «Plantilla…» y «Mis Katalines…» hacen lo mismo que en el menú Archivo. Esc o la ✕ cierran la pantalla.
- [ ] Archivo → «Pantalla de inicio» la abre en cualquier momento. «Documento nuevo» desde ahí crea una hoja en blanco más, sin archivo todavía.
- [ ] Archivo → «Guardar» con una hoja en blanco sin escribir: sí crea el archivo (es una orden tuya).
- [ ] Si abres Kataline haciendo doble clic en un archivo `.kln`, NO sale la pantalla de inicio: se abre ese documento.
- [ ] Viñetas: pulsa los lentes («Ocultar señales»): las viñetas normales desaparecen; los checkbox y los números se quedan. Pasa el mouse sobre el lugar de una viñeta: aparece mientras estás encima. Clic y clic derecho siguen funcionando ahí.
- [ ] «Ocultar viñeta» a mano (clic derecho en la viñeta): al pasar el mouse por encima, la viñeta aparece; al salir, se oculta.
- [ ] Preferencias → «Incluir viñetas al ocultar señales»: desmárcala y los lentes ya no esconden las viñetas (solo etiquetas, categoría, contador y nota).
- [ ] Probar en la Mac con Catalina: la pantalla de inicio, el aviso al pasar el mouse sobre las viñetas y que nada se vea raro.

# Pruebas nuevas de la 1.0.1 (arreglo de nombres con tilde en la sincronización)

Al actualizar, cada equipo vuelve a comparar todo con Dropbox. Es normal que en esa primera pasada aparezcan algunas «copias» si los dos equipos tenían un documento con el mismo nombre y contenido distinto (por ejemplo, un «Sin título» vacío en cada uno). No se pierde nada: borra las que no sirvan.

- [ ] Acerca de dice «Versión: 1.0.1 beta».
- [ ] Preferencias → Sincronización con Dropbox…: sale «N documento(s) al día con Dropbox» y la carpeta que se sincroniza. Compara ese número con los archivos `.kln` de esa carpeta en el Explorador/Finder.
- [ ] En la Mac: después de unos segundos aparecen los documentos que están en el PC (también «Sin título» del PC, o una copia si el de la Mac era distinto).
- [ ] En Dropbox (web) → Aplicaciones → Kataline: aparecen todos los `.kln` de «Mis Katalines» del PC.
- [ ] Si algún documento del PC no aparece en Dropbox: anota su nombre exacto y dime si lo abriste con Archivo → Abrir… desde otra carpeta o si está dentro de «Mis Katalines».

# Pruebas nuevas de la 1.0.0 (sincronización directa con Dropbox)

Antes de empezar: la app de Dropbox ya está registrada y su «App key» ya está en el programa. Para estas pruebas, «Mis Katalines» NO debe estar dentro de la carpeta del programa de Dropbox. Si ya la tenías ahí, copia tus `.kln` a otra carpeta (por ejemplo, Documentos) antes de conectar. Se prueba con dos equipos (PC y Mac); si solo tienes uno, haz hasta el punto 7.

- [ ] Ayuda → Acerca de: «Versión: 1.0.0 beta».
- [ ] Preferencias (la rueda de la barra) → «Sincronización con Dropbox…» abre el cuadro. Sin conectar, dice «Conectar con Dropbox».
- [ ] «Conectar con Dropbox» abre Dropbox en el navegador. Autoriza, copia el código y pégalo en Kataline. Al conectar, el cuadro se cierra y abajo a la derecha aparece «Sincronizado».
- [ ] En el cuadro ya conectado sale tu correo y «última vez hace…». En tu Dropbox (web) aparece la carpeta `Apps/…` con tus `.kln`.
- [ ] Un código mal pegado muestra un mensaje de error y deja intentarlo otra vez.
- [ ] Crea un documento nuevo y guárdalo: en unos segundos aparece en Dropbox (web).
- [ ] Cierra y abre el programa: sigue conectado y sincronizando sin pedir nada.
- [ ] En el segundo equipo, conecta la misma cuenta: los documentos bajan a «Mis Katalines».
- [ ] Edita un documento en el PC y guárdalo: en unos segundos llega a la Mac (cierra y vuelve a abrir el documento en la Mac para verlo).
- [ ] Abre el mismo documento en los dos equipos: el segundo ve «Este documento está en uso» (el aviso viaja por Dropbox, tarda unos segundos).
- [ ] Edita el mismo documento en los dos equipos sin esperar: al sincronizar queda el documento original con la versión que llegó primero y una copia «Nombre (copia de EQUIPO).kln» con la otra. El indicador de abajo dice «1 copia nueva» y el cuadro la lista. No se pierde nada.
- [ ] Borra un documento en un equipo: desaparece del otro (y puedes recuperarlo desde la web de Dropbox → Archivos eliminados).
- [ ] Corta el internet y edita un documento: el indicador dice «Sin conexión»; al volver el internet, se sincroniza solo.
- [ ] «Sincronizar ahora» y «Desconectar…» funcionan; al desconectar no se borra ningún documento y el indicador desaparece.
- [ ] Si puedes: borra varios documentos de golpe de la carpeta (por ejemplo, desconecta el disco): debe salir «Sincronización detenida» y no borrar nada en Dropbox hasta que pulses «Sí, continuar».
- [ ] Si algo falla, anota el texto que sale en el cuadro de Sincronización.

# Pruebas nuevas de la 0.9.3 (Dropbox: aviso «en edición» y protección al guardar)

Necesitas dos equipos con Dropbox (por ejemplo, el PC y la Mac) y «Mis Katalines…» dentro de la carpeta de Dropbox en los dos.

- [ ] Ayuda → Acerca de: «Versión: 0.9.3 beta».
- [ ] Preferencias → «Nombre de este equipo…»: aparece un nombre por defecto vacío (usa el del equipo); escribe uno (por ejemplo «PC de casa») y se conserva al reabrir el programa.
- [ ] Abre un documento en el PC: junto al archivo aparece un archivito `Nombre.kln.enuso`. Al cerrar el documento (o el programa) desaparece.
- [ ] Con el documento abierto en el PC, espera a que Dropbox lo sincronice y ábrelo en la Mac: sale «Este documento está en uso» con el nombre del PC y desde hace cuánto.
- [ ] «Cerrar este documento» lo cierra y no toca el marcador del PC. «Abrir de todos modos» lo abre y, pasados unos minutos, el PC avisa de que lo abrieron en otro equipo.
- [ ] Cierra el programa del PC de golpe (con el Administrador de tareas): el marcador caduca solo a los 10 minutos.
- [ ] Cambia el documento en la Mac y espera a que Dropbox lo sincronice; cuando el PC (que lo tenía abierto) intente guardar, sale «El documento cambió fuera de Kataline». Prueba las tres opciones: «Guardar mi versión como copia» (aparece `Nombre (copia de PC de casa).kln` y el documento se cierra), «Sobrescribir con mi versión» y «Decidir después».
- [ ] Guardar con normalidad, sin cambios de otro equipo, no muestra ningún aviso.
- [ ] Si Dropbox deja una «copia en conflicto» en Mis Katalines, al abrir el programa sale «Dropbox dejó copias en conflicto» con su nombre (una sola vez).
- [ ] Ayuda → Archivos → «Varios equipos y Dropbox», en español y en inglés.

# Pruebas nuevas de la 0.9.2 (Ayuda al día, en español e inglés)

- [ ] Ayuda → Acerca de: «Versión: 0.9.2 beta».
- [ ] Ayuda → Insertar → Tablas: alto de las filas, «Ubicar texto…» y qué pasa al combinar, copiar y Suprimir. Revisar que los nombres coincidan con los del menú.
- [ ] Ayuda → Archivos: lo que lleva cada formato (RTF, HTML, ePUB) y la importación de RTF de Word.
- [ ] Ayuda → Estilos: el apartado «El Estilo «Notas»» al final.
- [ ] Ayuda → Alcances y limitaciones: textos corregidos (RTF con imágenes y Estilos, tabla de contenido solo en el ePUB, no se importa .docx).
- [ ] Todo lo anterior también en inglés (botón EN de la ventana de Ayuda).
- [ ] Lo que dice la Ayuda es cierto en tu uso real; anota lo que no lo sea o falte.

# Pruebas nuevas de la 0.9.1 (ePUB con portada de imagen)

- [ ] Ayuda → Acerca de: «Versión: 0.9.1 beta».
- [ ] Poner una imagen en la Nota del Título del documento (o en el texto del Título) y exportar a ePUB: en el cuadro Exportar aparece «Portada: se usará la imagen del Título…» con su tamaño.
- [ ] En tu lector, la portada del libro (en la estantería) es esa imagen, y al abrirlo la primera página también.
- [ ] La imagen de la portada no se repite en la «Introducción». Si la Nota del Título solo tenía la imagen, no aparece «Introducción».
- [ ] Con una imagen pequeña (menos de 1000 px) el cuadro avisa de que puede verse borrosa.
- [ ] Sin imagen en el Título: el cuadro lo explica y la portada sale como antes (el título en texto).
- [ ] Una imagen en otro nodo (no en el Título) no se usa de portada.
- [ ] Probar en inglés: los avisos nuevos están traducidos.

# Pruebas nuevas de la 0.9.0 (ePUB: niveles de título y tabla de contenido)

- [ ] Ayuda → Acerca de: «Versión: 0.9.0 beta».
- [ ] Exportar → ePUB: aparecen «Niveles de título (navegador del lector)» (1 a 6) y «Tabla de contenido en el libro» (No / Hasta el nivel…). Al bajar los niveles, la tabla de contenido no puede pasar de ese nivel.
- [ ] Abrir el ePUB en tu lector: el navegador (índice del lector) muestra los títulos y subtítulos anidados hasta el nivel elegido, y al tocar uno salta a ese lugar.
- [ ] Los nodos más profundos que el nivel elegido salen como texto normal.
- [ ] Con «Tabla de contenido en el libro» activada: aparece una página «Contenido» después de la portada, con enlaces hasta el nivel elegido.
- [ ] Con la casilla de capítulos desmarcada (todo en un archivo), el navegador y la tabla de contenido también funcionan.
- [ ] Un documento solo con un nodo y sin hijos exporta sin errores.
- [ ] Probar también en inglés (Preferencias → Idioma): los textos nuevos están traducidos.

# Pruebas nuevas de la 0.8.5 (Estilo «Notas» en pantalla)

- [ ] Ayuda → Acerca de: «Versión: 0.8.5 beta».
- [ ] Panel de Estilos → Notas: cambiar la fuente, el color y el tamaño; las Notas del documento cambian al momento (también las que ya existían).
- [ ] En un tema oscuro, el color de las Notas sigue su propio color para ese tema.
- [ ] Notas con texto de otro color o fuente puestos a mano: conservan lo suyo; «Aplicar» los iguala al Estilo.
- [ ] Sin tocar el Estilo «Notas», las Notas se ven como antes (misma fuente, tamaño y color).

# Pruebas nuevas de la 0.8.4 (ePUB con Estilo «Notas» y espaciado; tablas dentro de listas)

- [ ] Ayuda → Acerca de: «Versión: 0.8.4 beta».
- [ ] Exportar a ePUB un documento con el Estilo «Notas» cambiado (fuente, tamaño, color, cursiva): las Notas salen así en tu lector.
- [ ] Espaciado entre nodos y entre párrafos de las Notas en el ePUB (probar Amplio y Compacto en Ajustes).
- [ ] Una Nota con una tabla dentro de una viñeta o de una lista numerada: sale bien en HTML, ePUB, Imprimir, RTF y en el ePUB abierto en tu lector.
- [ ] Esa misma Nota exportada a Texto y a Markdown: la tabla sale debajo de su elemento de la lista, con sangría (ya no pegada al texto).
- [ ] Un ePUB sin cambios de Estilo sigue igual que antes.

# Pruebas nuevas de la 0.8.3 (importar RTF de Word)

- [ ] Ayuda → Acerca de: «Versión: 0.8.3 beta».
- [ ] Importar tu `Muestra_01_RTF.rtf`: los títulos entran en sus niveles (1 a 4), sin la negrita o cursiva repetida del estilo de Word.
- [ ] La tabla entra con la celda combinada en horizontal (3 columnas), la combinada en vertical, el alto de las filas y el texto arriba, en medio y abajo.
- [ ] Importar otro RTF de Word que tenga títulos con esquema y tablas (el que más uses).
- [ ] Exportar a RTF desde Kataline y abrir en Word → Vista Esquema: los títulos aparecen con su nivel.
- [ ] Exportar a RTF e importar ese mismo RTF: la tabla queda igual.
- [ ] Un RTF sin tablas ni esquema importa igual que antes.

# Pruebas nuevas de la 0.8.2 (HTML con columna, Estilos y espaciado)

- [ ] Ayuda → Acerca de: «Versión: 0.8.2 beta».
- [ ] Exportar a HTML un documento con imágenes y abrirlo en una ventana muy ancha: las imágenes tienen el tamaño relativo de pantalla y la página queda en una columna centrada.
- [ ] El texto de cada nodo lleva el tamaño, la fuente, el color y la negrita de su Estilo; las Notas, los del Estilo «Notas».
- [ ] Espaciado entre nodos y entre párrafos de las Notas parecido al de pantalla (probar también Amplio y Compacto en Ajustes).
- [ ] Cambiar el ancho de lectura (Estrecho, Medio, Amplio, Completo) y exportar: el HTML sigue ese ancho.
- [ ] Abrir el HTML en el teléfono o con la ventana angosta: la columna se adapta.
- [ ] Imprimir (Archivo → Imprimir) sigue igual que antes.

# Pruebas nuevas de la 0.8.1 (imágenes en el RTF)

- [ ] Ayuda → Acerca de: «Versión: 0.8.1 beta».
- [ ] Exportar a RTF un documento con imágenes en Notas, en nodos y dentro de celdas de una tabla: en Word salen con el mismo tamaño relativo que en pantalla (50 % de la Nota, 25 % del nodo, etc.).
- [ ] Una Nota que solo tiene una imagen sí sale en el RTF.
- [ ] Imágenes dentro de listas y de Notas con sangría: no se salen del margen.
- [ ] El RTF con imágenes abre bien en Word y en TextEdit (Mac). Anota el peso del archivo.
- [ ] Las exportaciones sin imágenes y las tablas siguen igual que en la 0.8.0.

# Pruebas nuevas de la 0.8.0 (RTF con Estilos y espaciado)

- [ ] Ayuda → Acerca de: «Versión: 0.8.0 beta».
- [ ] Exportar a RTF un documento con varios Estilos (Título grande, Capítulo, Título 1, 2, 3, Normal 1 y 2, Pequeño) y abrirlo en Word: cada nodo sale con la fuente, el tamaño, el color, la negrita y la cursiva de su Estilo (las fuentes propias de Kataline salen como Georgia, Calibri o Courier New).
- [ ] Cambiar el Estilo «Notas» (fuente, tamaño, color) y exportar: las Notas y el texto de las tablas salen así.
- [ ] Espaciado entre nodos: se parece al de pantalla. Probar también con el espaciado Amplio y Compacto (Ajustes).
- [ ] Espaciado entre párrafos de una Nota (0, poco, medio, mucho) y el espacio después de una Nota.
- [ ] Texto con tamaño o fuente puestos a mano en una palabra: se conserva en Word.
- [ ] Una tabla con celdas combinadas, alto de fila y ubicación del texto sigue saliendo bien.
- [ ] En un tema oscuro, el texto del RTF no sale claro sobre papel blanco.
- [ ] Los esquemas de Word (Vista Esquema) siguen mostrando los niveles.

# Pruebas nuevas de la 0.7.3 (ubicar el texto en la celda)

- [ ] Ayuda → Acerca de: «Versión: 0.7.3 beta».
- [ ] Clic derecho en una celda (o menú Tabla): renglón «Ubicar texto…». Al pulsarlo se despliegan «Arriba», «En medio» y «Abajo»; al elegir una, el menú se cierra y se aplica.
- [ ] Con la fila más alta que su texto (usa «Alto de esta fila…»): el texto sube, se centra o baja según lo elegido.
- [ ] Con celdas seleccionadas (arrastrando), se aplica a todas; sin selección, solo a la celda del cursor. «Arriba» devuelve la ubicación normal.
- [ ] Con una celda combinada alta: combinar conserva la ubicación de la primera celda; separar deja las celdas nuevas con la misma ubicación.
- [ ] Exportar a RTF (en Word), HTML y ePUB: se conserva la ubicación. Ctrl+C de celdas y pegar en Word o Excel.
- [ ] Guardar, cerrar y reabrir el `.kln`: la ubicación sigue igual. Deshacer (Ctrl+Z) funciona.
- [ ] Solo en la Mac: ¿el renglón «Ubicar texto…» se despliega y se ve bien?

# Pruebas nuevas de la 0.7.2 (arreglo del clic atrapado en la Mac)

- [ ] Ayuda → Acerca de: «Versión: 0.7.2 beta».
- [ ] **En la Mac:** haz clic normal (botón izquierdo) en el centro de cualquier celda: debe poner el cursor de texto y dejarte escribir, sin necesidad del clic derecho.
- [ ] Mueve el ratón sobre una tabla: el cursor solo debe cambiar a flechas (vertical u horizontal) justo en los bordes de las celdas, y volver a la normalidad al salir del borde.
- [ ] Arrastrar el borde inferior de una fila sigue cambiando su alto; arrastrar el borde de una columna sigue cambiando su ancho.
- [ ] Un clic justo sobre un borde, sin arrastrar, solo pone el cursor de texto (no cambia nada en la tabla).
- [ ] Si el cursor de la Mac sigue pegado en modo borde en alguna zona de las celdas, dime en qué parte exacta (arriba, abajo, izquierda, derecha o en todas) y si pasa con el zoom en 100 %.

# Pruebas nuevas de la 0.7.1 (alto de filas y cambio de tamaño de varias columnas o filas)

- [ ] Ayuda → Acerca de: «Versión: 0.7.1 beta». Lo de la 0.7.0 (celdas combinadas) sigue igual.
- [ ] **Alto de fila:** acerca el ratón al borde inferior de una fila de una tabla: el cursor cambia a flechas verticales. Arrastra hacia abajo: la fila crece.
- [ ] Arrastra hacia arriba: la fila baja hasta lo que ocupa su texto y no menos (el alto es un mínimo). Al llegar a ese punto vuelve a ser automática.
- [ ] Clic derecho → «Alto de esta fila…»: escribe un número (por ejemplo 90) y Aplicar. Con la flecha «− 10» y «+ 10» también.
- [ ] Clic derecho → «Alto automático de la fila»: la fila vuelve a ajustarse sola a su texto.
- [ ] **Varias filas:** selecciona celdas de varias filas y arrastra el borde de una de ellas: todas las filas seleccionadas quedan con el mismo alto. Si arrastras el borde de una fila que no está en la selección, solo cambia esa.
- [ ] «Alto de esta fila…» con celdas de varias filas seleccionadas: el título dice «Alto de las filas N a M» y se aplica a todas. «Alto automático de la fila» también las deja a todas en automático.
- [ ] **Varias columnas:** selecciona celdas de varias columnas y arrastra el borde de una de ellas: todas las columnas seleccionadas quedan con el mismo ancho (como en Excel). «Ancho de esta columna…» con varias seleccionadas también se aplica a todas.
- [ ] Al soltar, la selección azul se mantiene (así puedes seguir ajustando).
- [ ] Probar con celdas combinadas (una vertical y una horizontal) en la tabla.
- [ ] Exportar a RTF (en Word las filas altas se ven con ese alto mínimo), HTML y ePUB. Imprimir.
- [ ] Guardar, cerrar y reabrir el `.kln`: los altos siguen igual.
- [ ] Solo en la Mac: ¿el cursor de flechas verticales aparece justo en el borde? ¿Se nota que al hacer clic en la parte baja de una celda se agarra el borde en vez de poner el cursor de texto? (la franja es de 4 píxeles; si molesta, la hago más delgada)

# Pruebas nuevas de la 0.7.0 (Bloque D: celdas combinadas)

- [ ] ¿Todo lo de la 0.6.10 sigue igual? Ayuda → Acerca de: «Versión: 0.7.0 beta».
- [ ] **Seleccionar:** en una tabla de una Nota, arrastra el ratón de una celda a otra: se marcan en azul tenue las celdas del rectángulo. Si no sales de la celda, sigue siendo selección de texto.
- [ ] **Shift+clic:** clic en una celda y Shift+clic en otra marca el rectángulo entre ambas.
- [ ] Si tu selección corta una celda ya combinada, la selección crece sola para incluirla completa.
- [ ] Un clic en cualquier otro lado (o Esc, o escribir) quita la selección. Escribir una letra con celdas seleccionadas escribe en la primera celda.
- [ ] **Combinar celdas** (clic derecho sobre la selección, o menú Tabla): 2×1, 1×3 y 2×2. El texto de las celdas se junta en la grande, uno bajo otro, sin perder nada.
- [ ] Intentar combinar con una sola celda: avisa «Selecciona al menos dos celdas…».
- [ ] **Separar celdas:** la celda grande vuelve a ser varias; el texto queda en la primera y las demás quedan vacías. Sobre una celda que no está combinada, avisa.
- [ ] **Insertar fila/columna** al lado de una celda combinada y atravesándola (la celda combinada crece). Con celdas seleccionadas, la fila o columna se inserta junto a toda la selección.
- [ ] **Borrar fila/columna** que pase por una combinada (se encoge) y que borre todas las filas o columnas que ocupa (desaparece). Con celdas seleccionadas, borra todas las filas (o columnas) de la selección.
- [ ] **Anchos:** arrastrar el borde de una columna junto a una combinada; «Ancho de esta columna…» y «Igualar anchos de columna» con combinadas.
- [ ] **Color:** «Color de la celda» aplica a toda la selección; «Color de la fila» y «de la columna» también. Probar con celdas combinadas (en Windows y en la Mac).
- [ ] **Ordenar:** con una combinada **vertical**, avisa y no ordena. Con combinadas solo horizontales sí ordena.
- [ ] **Suprimir** con celdas seleccionadas las vacía (sin quitar las celdas).
- [ ] **Ctrl+C:** pega en el Bloc de notas con tabulaciones y saltos de línea; en Word y en Excel sale como tabla, con sus combinadas; dentro de otra Nota de Kataline sale como tabla. **Ctrl+X** copia y vacía. El botón Copiar de la barra también.
- [ ] **Pegar desde Excel** (y desde Word) una tabla con celdas combinadas: se respetan.
- [ ] **Exportar** una tabla con combinadas a RTF (abrir en Word), HTML, ePUB y texto plano; e **Imprimir**. En texto plano la celda grande aparece una vez y el resto queda vacío.
- [ ] Guardar, cerrar y reabrir el `.kln`: las combinadas siguen igual. Un `.kln` viejo abre igual que antes.
- [ ] Deshacer (Ctrl+Z) tras combinar y tras separar.
- [ ] Solo en la Mac: ¿la selección azul se ve bien? ¿Se nota algún parpadeo al arrastrar?

# Pruebas nuevas de la 0.6.10

- [ ] Ayuda → Acerca de: «Versión: 0.6.10 beta».
- [ ] Preferencias (engrane) → «Espacio entre nodos»: Amplio, Normal (por defecto), Compacto y la casilla «Reducir con la profundidad» (activa por defecto). Probar las tres.
- [ ] Con «Reducir con la profundidad» activa, la separación entre 1.1 y 1.2 es un poco menor que entre 1 y 2, y la de 1.1.1 y 1.1.2 un poco menor aún; del nivel 4 en adelante ya no baja más. Sin la casilla, todos los niveles separan igual.
- [ ] «Amplio» equivale al espaciado de la 0.6.8; «Normal» y «Compacto» son más cerrados. Decir si alguna opción queda muy apretada o muy suelta.
- [ ] Preferencias → «Viñetas y números con el color de su nodo de primer nivel» (apagada por defecto). Encendida: las viñetas y los números de toda la descendencia de un nodo de primer nivel toman el color del Estilo de ese nodo; los nodos de primer nivel conservan el suyo; un nodo con color de fondo mantiene sus viñetas y números en blanco.
- [ ] Apagarla devuelve los colores de antes. Probar con numeración legal (1.1.1) y con viñetas.
- [ ] Las preferencias se recuerdan al cerrar y volver a abrir Kataline.

# Pruebas nuevas de la 0.6.9

- [ ] Ayuda → Acerca de: «Versión: 0.6.9 beta».
- [ ] Menú del nodo: la acción «Resetear estilos» ahora se llama «Reiniciar descendencia» y funciona igual.
- [ ] Panel de Estilos: al final aparece «Notas», con triángulo y un solo botón «Aplicar». Desplegado dice «Toda nota por defecto» y solo tiene Fuente (con buscador), color, Tamaño y Espaciado entre párrafos.
- [ ] «Notas» NO aparece en el selector «Estilo» de la barra, en el menú flotante «Aplicar estilo…» ni en «Estilo hijo».
- [ ] Cambiar la fuente, el tamaño o el color de «Notas»: todas las Notas del documento cambian enseguida (sin pulsar Aplicar), salvo el texto con fuente, tamaño o color puesto a mano.
- [ ] «Aplicar»: ese texto puesto a mano también pasa al Estilo de Notas, y se CONSERVAN las negritas, itálicas, subrayado, tachado y resaltado.
- [ ] Espaciado entre párrafos: cambiarlo en «Notas» modifica los párrafos que no tienen espaciado propio; los que el usuario marcó a mano se respetan.
- [ ] Notas dentro de Destacados y tablas se ven bien. Un documento viejo se abre sin cambios en sus Notas.
- [ ] Guardar, cerrar y abrir: «Notas» conserva sus valores.
- [ ] RTF/HTML exportados: las Notas salen como antes (el Estilo «Notas» se llevará a las exportaciones en el Bloque E).

# Pruebas nuevas de la 0.6.8

- [ ] Ayuda → Acerca de: «Versión: 0.6.8 beta».
- [ ] Mac: en los menús (barra y clic derecho) los íconos tienen espacio respecto al nombre de la acción, como en Windows.
- [ ] Windows: los menús se ven igual que antes (sin espacio de más).
- [ ] Espacio entre nodos: es la mitad del de la 0.6.7. Revisar títulos (Título 1 a 4), Normal 1, Capítulo y Título grande. Si queda muy apretado o muy suelto, decir cuánto (el factor se cambia en una sola línea).

# Pruebas nuevas de la 0.6.7 — Estilos con nodos seleccionados por el margen

- [ ] Ayuda → Acerca de: «Versión: 0.6.7 beta».
- [ ] Repetir TODAS las escenas de la hoja «Pruebas de Estilos» (hay una copia con columnas nuevas «0.6.7»), sobre todo las que fallaban: 2, 6, 7, 9, 12 y 13.
- [ ] Con el cursor en un nodo, seleccionar OTRO nodo por el margen y aplicar un Estilo (panel «Sólo»/«Todo», menú flotante, selector de la barra): se aplica al nodo seleccionado, no al del cursor, ya a la primera.
- [ ] Con dos nodos hermanos seleccionados por el margen: cambian los dos a la primera.
- [ ] Texto seleccionado y selección por viñeta: siguen funcionando igual.
- [ ] «Todo el Nivel» con nodos de distintos niveles seleccionados: cambia cada uno de esos niveles; Ctrl+Z lo deshace de una vez.

# Pruebas nuevas de la 0.6.6

- [ ] Ayuda → Acerca de: «Versión: 0.6.6 beta».
- [ ] Ruta del Spot (arriba): letra más grande y termina con «›».
- [ ] Panel de Estilos: filas más bajas.
- [ ] El último Estilo se llama «Título grande» (en documentos nuevos y en los viejos que conservaban el nombre original).
- [ ] Bug «el primer intento no hace nada»: si vuelve a ocurrir, anotar: equipo (Windows o Mac), si el nodo tenía el cursor antes de seleccionarlo por el margen, y si el selector «Estilo» de la barra cambió o no.

# Pruebas nuevas de la 0.6.5 — Panel de Estilos plegable

- [ ] Ayuda → Acerca de: «Versión: 0.6.5 beta».
- [ ] Abrir el panel de Estilos: los 9 aparecen plegados, en este orden: Normal 1, Normal 2, Título 1, 2, 3, 4, Pequeño, Capítulo, Título General.
- [ ] Cada fila tiene el mismo alto, con el nombre en la fuente, color, negrita y cursiva del Estilo; un nombre largo se corta y se lee completo al pasar el cursor.
- [ ] El triángulo despliega la ventana; las que abras siguen abiertas mientras el panel esté abierto; al cerrar y volver a abrir el panel, todo vuelve a plegado.
- [ ] En la ventana: Nombre; Fuente con el color al lado; Tamaño (3 dígitos), Negrita y Cursiva en una sola fila; Viñeta, Fondo y Estilo hijo como antes.
- [ ] Fuente: escribir parte del nombre muestra sugerencias; elegir una la aplica; escribir una fuente que no existe + Enter muestra «Esta fuente no parece estar instalada».
- [ ] Botón del punto = «Aplicar a la selección» (texto seleccionado o nodos seleccionados); botón de tres puntos = «Aplicar al nivel». Ambos con globito. En una Nota, el de nivel está apagado.
- [ ] Mac: el panel se ve igual (alturas, íconos, sugerencias de fuente).

# Pruebas nuevas de la 0.6.4

## Estilos (Windows)
- [ ] Nodo con texto mezclado (negritas, tachado, otro tamaño y color, una itálica, un subrayado, un resaltado) → Aplicar Estilo (panel o menú flotante, «Solo esta nota»): todo toma el Estilo; las itálicas, el subrayado y el resaltado se conservan.
- [ ] Lo mismo con «Aplicar al Nivel»: sobrescribe también los nodos con formato puesto a mano. Ctrl+Z lo deshace de una vez.
- [ ] Después de aplicar, poner negrita o cambiar el color a una palabra: el cambio se queda y el nodo sigue con su Estilo.
- [ ] Seleccionar parte del texto → «Aplicar a selección»: esa parte toma el Estilo, conservando itálicas, subrayado y resaltado.

## Mac (Catalina)
- [ ] Un menú emergente se cierra al hacer clic en otra parte.
- [ ] Las tablas muestran sus líneas y los colores de celda.
- [ ] Etiquetas, panel de navegación, Destacado y barra de menús se ven con sus marcos.
- [ ] Sombra al mover un diálogo: si sigue, anotar si es el diálogo de macOS (Abrir/Guardar) o uno de Kataline.

# Pruebas nuevas de la 0.6.3

- [ ] Clic derecho en el margen de un nodo: orden Select all, Aplicar estilo, Resetear estilos, Color de fondo, Tipo de nodo, Numeración, Ordenar, Ocultar viñeta/número, Copiar, Cortar, Pegar, Borrar; línea; Nota, Etiqueta, Categoría, Marcador. Ya no están «Compartir» ni «Spot».
- [ ] Cada acción del menú sigue funcionando; con varios nodos seleccionados, Nota, Marcador y Ordenar salen desactivados.
- [ ] Abrir una Nota y desplegar una rama: efecto de cortina hacia abajo (0,34 s). Cerrar: inmediato.
- [ ] Etiquetas sin fondo, con marco fino, en un tema claro y en uno oscuro.
- [ ] Pasar el mouse sobre el ícono de Categoría: aparece su nombre al instante.

# Pruebas nuevas de la 0.6.2

- [ ] Seleccionar texto → clic derecho → «Color de texto» abre la paleta y aplica el color.
- [ ] Arrastrar una imagen dentro de una Nota o un nodo: se mueve, no se duplica (probar también en el .exe).
- [ ] Texto con color claro en tema oscuro; pasar a un tema claro: se oscurece y se lee; volver: recupera el color.
- [ ] Abrir una Nota y desplegar una rama: entrada suave. Cargar el documento: sin animación. Cerrar: inmediato.
- [ ] Luminoso: fondo blanco con acento azul, distinto de Crema.
- [ ] RTF exportado con una tabla dentro de una viñeta: sale como tabla (abrir en Word).

# Pruebas nuevas de la 0.6.1 (mejoras)

- [ ] Clic derecho en el margen de un nodo → «Seleccionar todos» marca todo, incluso ramas plegadas.
- [ ] Poner un Estilo a un nodo suelto; luego «Aplicar al Nivel» desde otro nodo: el suelto se respeta y los demás del nivel cambian. Ctrl+Z lo revierte.
- [ ] Clic derecho en un texto sin seleccionar → «Pegar» (nodo y Nota; texto simple y copiado de Word). **Aquí se prueba la lectura nativa del portapapeles.**
- [ ] Temas: Crema se distingue de Sepia; resaltado más tenue en claros; Luminoso primero.
- [ ] Nota nueva vacía + Retroceso la cierra.
- [ ] Nota con solo imagen o solo tabla: sale la «N», se oculta y aparece al imprimir.

# Lista de pruebas — Bloque C en Tauri 0.6.3 (versión del .exe: 0.6.3)

## Windows, .exe suelto
- [ ] Ayuda → Acerca de: aparece «Versión: 0.6.3 beta».
- [ ] El ícono nuevo se ve en la ventana, la barra de tareas y el archivo `kataline.exe`.
- [ ] Clic derecho en un `.kln` → Abrir con → Kataline: se abre el documento.
- [ ] Con Kataline abierta, repetir lo anterior con otro `.kln`: se añade a la misma ventana (no abre una segunda).
- [ ] Con Kataline cerrada, lo mismo: arranca y abre el documento.

## Windows, instalador (`bundle/nsis`)
- [ ] Instalar; el `.kln` muestra el ícono de Kataline y el doble clic lo abre.
- [ ] «Mis Katalines» queda en `Documentos\Mis Katalines`.
- [ ] Desinstalar funciona.

## Mac (si consigues la Mac; compilar con `todas`)
- [ ] Abrir la app (clic derecho → Abrir la primera vez), Acerca de con versión e ícono.
- [ ] Doble clic en un `.kln` abre el documento.
- [ ] Pendientes de los Bloques A y B: diálogos, `Documentos/Mis Katalines`, Imprimir, Pegar.
