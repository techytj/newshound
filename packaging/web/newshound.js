// The browser's side of the game: saved games, the time zone, and starting up.
"use strict";
{
  // The save is kept twice. A browser can hold localStorage back from the disk for a
  // minute, so an app that is swiped away would lose the last words found; IndexedDB
  // is written at once. The newer of the two is the one opened.
  const KEY = "newshound-save";
  let save = null, db = null;
  const stored = (r) => new Promise((ok, no) => { r.onsuccess = () => ok(r.result); r.onerror = () => no(r.error); });
  const openSave = async () => {
    let at = 0;
    try { save = localStorage.getItem(KEY); at = +localStorage.getItem(KEY + "-at") || 0; } catch (e) {}
    try {
      const o = indexedDB.open("newshound", 1);
      o.onupgradeneeded = () => o.result.createObjectStore("saves");
      db = await stored(o);
      const kept = await stored(db.transaction("saves").objectStore("saves").get(KEY));
      if (kept && (save === null || kept.at > at)) save = kept.text;
    } catch (e) { console.warn("No IndexedDB", e); }
  };
  const writeSave = (text) => {
    if (text === save) return;
    save = text;
    const at = Date.now();
    try { localStorage.setItem(KEY, text); localStorage.setItem(KEY + "-at", at); } catch (e) { console.warn("Couldn't save", e); }
    try { if (db) db.transaction("saves", "readwrite", { durability: "strict" }).objectStore("saves").put({ text, at }, KEY); } catch (e) { console.warn("Couldn't save", e); }
  };
  let pending = null; // the save, between asking how long it is and reading it
  miniquad_add_plugin({
    name: "newshound",
    version: 1,
    register_plugin(imports) {
      const bytes = (p, n) => new Uint8Array(wasm_memory.buffer, p, n);
      imports.env.newshound_tz_offset = (secs) => -new Date(secs * 1000).getTimezoneOffset();
      imports.env.newshound_store_len = () => {
        pending = save === null ? null : new TextEncoder().encode(save);
        return pending ? pending.length : -1;
      };
      imports.env.newshound_store_read = (dst) => { if (pending) bytes(dst, pending.length).set(pending); pending = null; };
      imports.env.newshound_store_write = (p, n) => writeSave(new TextDecoder().decode(bytes(p, n).slice()));
      // iPhones have no full screen: without this, asking for it would stop the game
      const c = HTMLCanvasElement.prototype;
      if (!c.requestFullscreen) c.requestFullscreen = () => {};
      if (!document.exitFullscreen) document.exitFullscreen = () => {};
    },
  });

  // Turning an iPad: Safari can settle the page's size after its last resize event, so
  // look before every frame, and match every touch to the picture that is showing.
  const frame = animation;
  animation = function () {
    if (window.scrollX || window.scrollY) window.scrollTo(0, 0);
    const w = Math.floor(canvas.clientWidth * dpi_scale()), h = Math.floor(canvas.clientHeight * dpi_scale());
    if (w > 0 && h > 0 && (canvas.width !== w || canvas.height !== h)) resize(canvas, wasm_exports.resize);
    frame();
  };
  mouse_relative_position = function (x, y) {
    const r = canvas.getBoundingClientRect();
    return { x: (x - r.left) * canvas.width / (r.width || 1), y: (y - r.top) * canvas.height / (r.height || 1) };
  };
  for (const t of ["gesturestart", "gesturechange", "dblclick", "contextmenu"]) document.addEventListener(t, (e) => e.preventDefault());
  document.addEventListener("touchmove", (e) => e.preventDefault(), { passive: false });

  // Start up. The splash shows how much has really arrived.
  const splash = document.getElementById("splash"), msg = document.getElementById("msg"), bar = document.querySelector("#bar i");
  const fail = (m) => { msg.textContent = m; bar.parentNode.hidden = true; };
  const TOTAL = @WASM_BYTES@;
  window.addEventListener("unhandledrejection", () => { if (!splash.classList.contains("gone")) fail("The presses have jammed. Please reload the page."); });
  if (!window.WebAssembly) fail("This browser is too old to run the game. Please update it.");
  else (async () => {
    const r = await fetch("newshound.wasm");
    if (!r.ok) return fail("The game couldn't be downloaded. Please check your connection and reload.");
    const parts = [];
    let got = 0;
    for (const reader = r.body.getReader(); ;) {
      const { done, value } = await reader.read();
      if (done) break;
      parts.push(value);
      got += value.length;
      bar.style.width = Math.min(100, got / TOTAL * 100) + "%";
    }
    // (a browser whose storage never answers must not keep the game from starting)
    await Promise.race([openSave(), new Promise((ok) => setTimeout(ok, 2500))]);
    load(URL.createObjectURL(new Blob(parts, { type: "application/wasm" })));
    const wait = setInterval(() => {
      if (!wasm_exports) return;
      clearInterval(wait);
      setTimeout(() => { splash.classList.add("gone"); canvas.focus(); setTimeout(() => splash.remove(), 600); }, 500);
    }, 60);
  })().catch(() => fail("The game couldn't be downloaded. Please check your connection and reload."));

  if (navigator.storage && navigator.storage.persist) navigator.storage.persist().catch(() => {});
  if ("serviceWorker" in navigator && location.protocol !== "file:") navigator.serviceWorker.register("sw.js").catch(() => {});
}
