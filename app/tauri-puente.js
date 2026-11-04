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
  };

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
