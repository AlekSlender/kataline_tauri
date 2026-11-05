# Lista de pruebas — Bloque C en Tauri 0.6.0 (versión del .exe: 0.6.0)

## Windows, .exe suelto
- [ ] Ayuda → Acerca de: aparece «Versión: 0.6.0 beta».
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
