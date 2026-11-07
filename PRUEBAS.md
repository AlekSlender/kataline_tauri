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
