// Kataline — puente entre la página y el programa de escritorio (Tauri).
// Crea window.katalineDesktop con las mismas operaciones que daba Electron (preload.js);
// cada una se pide a un comando de Rust (src-tauri/src/lib.rs). La página no se entera del cambio.
(function () {
  var T = window.__TAURI__;
  if (!T || !T.core || !T.core.invoke) return; // en un navegador suelto no hace nada
  function llamar(cmd, args) {
    return T.core.invoke(cmd, args || {}).catch(function (e) {
      // Rust devuelve el error como texto; la página espera un Error con .message
      if (e instanceof Error) throw e;
      throw new Error(typeof e === "string" ? e : (e && e.message) || String(e));
    });
  }
  window.katalineDesktop = {
    documentos: true,
    info: function () { return llamar("kl_info"); },
    get: function (clave) { return llamar("kl_get", { clave: clave }); },
    set: function (clave, datos) { return llamar("kl_set", { clave: clave, datos: datos }); },
    del: function (clave) { return llamar("kl_del", { clave: clave }); },
    list: function (coleccion) { return llamar("kl_list", { coleccion: coleccion }); },
    listMeta: function () { return llamar("kl_list_meta"); },
    pathOf: function (fid) { return llamar("kl_path_of", { fid: String(fid) }); },
    chooseSavePath: function (sugerido) { return llamar("kl_choose_save_path", { sugerido: sugerido == null ? null : sugerido }); },
    chooseOpenPaths: function () { return llamar("kl_choose_open_paths"); },
    register: function (fid, ruta) { return llamar("kl_register", { fid: String(fid), ruta: ruta }); },
    openPath: function (ruta) { return llamar("kl_open_path", { ruta: ruta }); },
    rename: function (fid, nombre) { return llamar("kl_rename", { fid: String(fid), nombre: nombre == null ? null : nombre }); },
    showInFolder: function (fid) { return llamar("kl_show_in_folder", { fid: String(fid) }); },
    chooseFolder: function () { return llamar("kl_choose_folder"); },
    setFolder: function (ruta) { return llamar("kl_set_folder", { ruta: ruta }); },
    openFolder: function () { return llamar("kl_open_folder"); },
    // Bloque H1: cambios hechos fuera de Kataline (Dropbox) y aviso «en edición»
    lockTake: function (fid, equipo, forzar) { return llamar("kl_lock_tomar", { fid: String(fid), equipo: String(equipo || ""), forzar: !!forzar }); },
    lockRelease: function (fid) { return llamar("kl_lock_soltar", { fid: String(fid) }); },
    acceptChange: function (fid) { return llamar("kl_cambio_aceptar", { fid: String(fid) }); },
    saveCopy: function (fid, datos, equipo) { return llamar("kl_guardar_copia", { fid: String(fid), datos: datos, equipo: String(equipo || "") }); },
    conflictCopies: function () { return llamar("kl_copias_conflicto"); },
    equipmentName: function () { return llamar("kl_nombre_equipo"); },
    // Bloque I: sincronización directa con Dropbox
    syncEstado: function () { return llamar("kl_sync_estado"); },
    syncUrl: function () { return llamar("kl_sync_url"); },
    syncConectar: function (codigo) { return llamar("kl_sync_conectar", { codigo: String(codigo || "") }); },
    syncDesconectar: function () { return llamar("kl_sync_desconectar"); },
    syncAhora: function () { return llamar("kl_sync_ahora"); },
    syncContinuar: function () { return llamar("kl_sync_continuar"); },
    syncModo: function (manual) { return llamar("kl_sync_modo", { manual: !!manual }); },
    // Bloque B: exportar con «Guardar como» nativo, portapapeles del sistema, imprimir desde el navegador
    guardarArchivo: async function (nombre, datos) {
      var bytes;
      if (typeof datos === "string") bytes = new TextEncoder().encode(datos);
      else if (datos instanceof Uint8Array) bytes = datos;
      else if (datos instanceof ArrayBuffer) bytes = new Uint8Array(datos);
      else if (datos && typeof datos.arrayBuffer === "function") bytes = new Uint8Array(await datos.arrayBuffer()); // Blob
      else throw new Error("Datos de exportación no válidos.");
      return T.core.invoke("kl_save_file", bytes, { headers: { "x-kl-nombre": encodeURIComponent(String(nombre)) } }).catch(function (e) {
        if (e instanceof Error) throw e;
        throw new Error(typeof e === "string" ? e : (e && e.message) || String(e));
      });
    },
    // Bloque C: archivos .kln que llegaron por doble clic antes de que la página terminara de cargar
    archivosPendientes: function () { return llamar("kl_take_pending"); },
    leerPortapapeles: function () { return llamar("kl_clip_read"); },
    imprimirExterno: function (nombre, html) { return llamar("kl_print_external", { nombre: String(nombre), html: String(html) }); },
  };

  // Doble clic en un .kln con el programa ya abierto: Rust avisa con este evento
  if (T.event && T.event.listen) {
    T.event.listen("kl-abrir", function (ev) {
      if (window.klAbrirRutas && ev && ev.payload && ev.payload.length) window.klAbrirRutas(ev.payload);
    });
  }

  // Estado de la sincronización: Rust avisa con este evento cada vez que cambia
  if (T.event && T.event.listen) {
    T.event.listen("kl-sync", function (ev) {
      if (ev && ev.payload) window.dispatchEvent(new CustomEvent("kataline-sync", { detail: ev.payload }));
    });
  }

  // Archivos soltados sobre la ventana: nunca deben reemplazar la página. Las zonas que sí aceptan
  // imágenes (las Notas) ya manejan su propio «drop»; esto solo cubre el resto de la ventana.
  function traeArchivos(ev) {
    var t = ev.dataTransfer && ev.dataTransfer.types;
    return !!t && Array.prototype.indexOf.call(t, "Files") >= 0;
  }
  document.addEventListener("dragover", function (ev) {
    if (!traeArchivos(ev)) return;
    if (!ev.defaultPrevented) { try { ev.dataTransfer.dropEffect = "none"; } catch (e) {} ev.preventDefault(); }
  });
  document.addEventListener("drop", function (ev) {
    if (traeArchivos(ev)) ev.preventDefault();
  });

  // Enlaces externos: solo web y correo salen al navegador del sistema
  var EXTERNO = /^(https?:|mailto:)/i;
  function abrirFuera(url) { llamar("kl_open_url", { url: String(url) }).catch(function () {}); }
  window.open = function (url) {
    if (url && EXTERNO.test(String(url))) abrirFuera(url);
    return null;
  };
  document.addEventListener("click", function (ev) {
    if (ev.defaultPrevented) return;
    var a = ev.target && ev.target.closest ? ev.target.closest("a[href]") : null;
    if (!a || a.isContentEditable) return;
    var href = a.getAttribute("href") || "";
    if (EXTERNO.test(href)) { ev.preventDefault(); abrirFuera(href); }
  });
})();
