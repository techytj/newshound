// Does the web app keep its promise? Plays it in a real (headless) browser against a
// website that goes down, vanishes, changes hands, or sends bad updates.
//   node packaging/web/test.mjs [SHOTS_DIR]     after packaging/build-web.sh
// OLD_SITE=dir   also tests moving on from a 0.2.0 copy.   BROWSER=path   Chromium-type
import { spawn, execFileSync } from "node:child_process";
import fs from "node:fs"; import http from "node:http"; import os from "node:os"; import path from "node:path";
const ROOT = path.resolve(import.meta.dirname, "../.."), SITE = ROOT + "/target/web", SHOTS = process.argv[2];
const BROWSER = process.env.BROWSER || "/opt/brave.com/brave/brave-browser";
const W = fs.mkdtempSync(path.join(os.tmpdir(), "newshound-web-"));
// stopped early: close the browsers and leave nothing behind
const groups = new Set();
for (const sig of ["SIGTERM", "SIGINT", "SIGHUP"]) process.on(sig, () => {
  for (const g of groups) try { process.kill(-g, "SIGKILL"); } catch {}
  fs.rmSync(W, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
  process.exit(1);
});
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const until = async (f, ms = 25000) => { for (const end = Date.now() + ms; Date.now() < end; await sleep(150)) { const v = await f(); if (v) return v; } return null; };

// a changed copy of the site; js is added to the game's script
const variant = (name, version, js) => {
  const d = `${W}/${name}`; fs.cpSync(SITE, d, { recursive: true });
  const f = d + "/newshound.js"; fs.writeFileSync(f, js + "\n" + fs.readFileSync(f, "utf8"));
  execFileSync("python3", [ROOT + "/packaging/web/edition.py", d, version]);
  return d;
};
const V2 = variant("v2", "9.0.0", 'window.MARK = "v2";');
const DEAD = variant("dead", "9.1.0", 'window.MARK = "dead"; throw new Error("broken version");');
const BAD = variant("bad", "9.2.0", 'window.MARK = "bad";');
fs.truncateSync(BAD + "/newshound.wasm", 500000);
const OLDER = variant("older", "0.0.1", 'window.MARK = "older";');

const website = async (dir) => {
  const s = { dir, mode: "up", asked: [] };
  const h = http.createServer((q, r) => {
    const p = q.url.split("?")[0]; s.asked.push(p);
    if (s.mode === "gone") { r.writeHead(404, { "Content-Type": "text/html" }); return r.end("<h1>Not found</h1>"); }
    if (s.mode === "parked") { r.writeHead(200, { "Content-Type": "text/html" }); return r.end("<h1>This domain is for sale</h1>"); }
    const f = s.dir + (p === "/" ? "/index.html" : p);
    if (!fs.existsSync(f)) { r.writeHead(404); return r.end(); }
    const type = { html: "text/html", js: "text/javascript", wasm: "application/wasm", png: "image/png", json: "application/json" }[f.split(".").pop()] || "application/octet-stream";
    r.writeHead(200, { "Content-Type": type, "Cache-Control": "no-cache" }); r.end(fs.readFileSync(f));
  });
  await new Promise((ok) => h.listen(0, "127.0.0.1", ok));
  s.url = `http://localhost:${h.address().port}/`;
  s.down = () => { h.close(); h.closeAllConnections(); };
  return s;
};

const browser = async (name) => {
  const prof = `${W}/prof-${name}`; let ps, ws, id = 0, wait = {};
  const send = (method, params = {}) => new Promise((r) => { wait[++id] = r; ws.send(JSON.stringify({ id, method, params })); });
  const b = {
    async start() {
      fs.rmSync(prof + "/DevToolsActivePort", { force: true });
      ps = spawn(BROWSER, ["--headless=new", "--remote-debugging-port=0", "--user-data-dir=" + prof, "--no-first-run", "--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--mute-audio", "about:blank"], { stdio: "ignore", detached: true }); groups.add(ps.pid);
      const port = await until(() => fs.existsSync(prof + "/DevToolsActivePort") && fs.readFileSync(prof + "/DevToolsActivePort", "utf8").split("\n")[0]);
      const t = await until(async () => (await (await fetch(`http://127.0.0.1:${port}/json`)).json()).find((x) => x.type === "page"));
      ws = new WebSocket(t.webSocketDebuggerUrl); await new Promise((r) => (ws.onopen = r));
      ws.onmessage = (m) => { const d = JSON.parse(m.data); if (d.id) wait[d.id](d.result || d.error); };
      await send("Page.enable"); await send("Runtime.enable");
      await b.size(820, 1180);
    },
    send,
    size: (w, h) => send("Emulation.setDeviceMetricsOverride", { width: w, height: h, deviceScaleFactor: 1, mobile: true }),
    async stop() { await Promise.race([send("Browser.close"), sleep(2000)]); try { process.kill(-ps.pid); } catch {} groups.delete(ps.pid); await sleep(400); },
    ev: async (e) => (await send("Runtime.evaluate", { expression: e, awaitPromise: true })).result?.value,
    // open the address; which copy came up, or why nothing did
    async open(url) {
      await send("Page.navigate", { url: "about:blank" });
      const nav = await send("Page.navigate", { url });
      if (nav.errorText) return nav.errorText;
      await until(() => b.ev('document.readyState==="complete"'));
      const up = await until(() => b.ev('!!document.getElementById("glcanvas") && !document.getElementById("splash")'), 9000);
      return (up ? "" : "stuck ") + (await b.ev('window.MARK || (document.getElementById("glcanvas") ? "v1" : document.body.innerText)'));
    },
    // make it this hour of the day where the player is
    async hour(h) {
      const u = new Date().getUTCHours(); let o = h - u; if (o < -12) o += 24; if (o > 14) o -= 24;
      await send("Emulation.setTimezoneOverride", { timezoneId: o ? `Etc/GMT${o > 0 ? "-" : "+"}${Math.abs(o)}` : "Etc/GMT" });
    },
    // the colour of the paper in the corners of squares on the screen: [x, y, size]
    async paper(at) {
      const png = (await send("Page.captureScreenshot")).data;
      return JSON.parse(await b.ev(`(async()=>{const i=new Image();i.src="data:image/png;base64,${png}";await i.decode();const c=document.createElement("canvas");c.width=i.width;c.height=i.height;const x=c.getContext("2d");x.drawImage(i,0,0);const k=i.width/innerWidth;
        return JSON.stringify(${JSON.stringify(at)}.map(([X,Y,S])=>{const t=[];for(const a of[-1,1])for(const b of[-1,1]){const d=x.getImageData((X+a*S*.40)*k-2,(Y+b*S*.40)*k-2,4,4).data;for(let q=0;q<d.length;q+=4)t.push(d[q+2])}t.sort((a,b)=>a-b);return t[t.length>>1]}))})()`));
    },
    // how much of the screen is the red of the pencil
    async red() {
      const png = (await send("Page.captureScreenshot")).data;
      return b.ev(`(async()=>{const i=new Image();i.src="data:image/png;base64,${png}";await i.decode();const c=document.createElement("canvas");c.width=i.width;c.height=i.height;const x=c.getContext("2d");x.drawImage(i,0,0);const d=x.getImageData(0,0,c.width,c.height).data;let n=0;for(let q=0;q<d.length;q+=4)if(d[q]>140&&d[q+1]<80&&d[q+2]<80)n++;return n})()`);
    },
    kept: () => until(() => b.ev("document.getElementById('glcanvas').dataset.kept")),
    async key(code, key) { for (const type of ["keyDown", "keyUp"]) { await send("Input.dispatchKeyEvent", { type, code, key, windowsVirtualKeyCode: key.length > 1 ? 13 : key.toUpperCase().charCodeAt(0) }); await sleep(120); } },
    state: () => b.ev("document.getElementById('glcanvas').dataset.update"),
    // the Updates button, then "Check for updates"; the answer
    async update() {
      // (a busy computer draws slowly: press again if the game hadn't put the sheet up yet, or wasn't listening for U)
      const before = await b.state(); await b.ev("delete document.getElementById('glcanvas').dataset.update");
      let pressed = 0; await b.key("KeyU", "u");
      for (; pressed < 8 && !(await b.state()); pressed++) { if (pressed % 3 === 2) await b.key("KeyU", "u"); await sleep(1000); await b.key("Enter", "Enter"); }
      const done = await until(async () => { const s = await b.state(); return s && !["checking", "fetching"].includes(s) && s; });
      return done || `stuck: ${await b.state()} after ${pressed} presses (was ${before})`;
    },
    caches: () => b.ev("caches.keys().then(k=>k.filter(n=>n!=='newshound-kept').length)"),
    async shot(n) { if (SHOTS) { await sleep(500); fs.writeFileSync(`${SHOTS}/${n}.png`, Buffer.from((await send("Page.captureScreenshot")).data, "base64")); } },
  };
  await b.start(); return b;
};

const tests = {
  async "website down"(b, s, is) {
    is("first visit", await b.open(s.url), "v1"); is("kept", !!(await b.kept()), true);
    s.down(); await b.stop(); await b.start();
    for (let i = 0; i < 3; i++) is("opens " + i, await b.open(s.url), "v1");
    is("opens with ?query", await b.open(s.url + "?from=home"), "v1");
    is("opens index.html", await b.open(s.url + "index.html"), "v1");
    is("download page, offline", await b.open(s.url + "get/"), "v1");
    is("check", await b.update(), "away"); await b.shot("away"); is("still opens", await b.open(s.url), "v1");
  },
  async "website gone, then sold"(b, s, is) {
    await b.open(s.url); await b.kept();
    s.mode = "gone"; for (let i = 0; i < 2; i++) is("gone " + i, await b.open(s.url), "v1");
    is("check, gone", await b.update(), "away");
    s.mode = "parked"; await b.stop(); await b.start();
    for (let i = 0; i < 3; i++) is("sold " + i, await b.open(s.url), "v1");
    is("check, sold", await b.update(), "spoiled"); is("after", await b.open(s.url), "v1");
  },
  async "update only when asked"(b, s, is) {
    await b.open(s.url); await b.kept(); await sleep(2000); is("nothing newer", await b.update(), "latest"); await b.shot("latest");
    const save = JSON.stringify({ slots: [null, { seed: 7, theme: 0, issue: 1, found: [2], clues: [], secs: 50 }, null], best: [null, 61, null], solved: [0, 4, 0], level: 1, issue: 1, muted: true });
    s.dir = V2; s.asked = []; for (let i = 0; i < 3; i++) is("not by itself " + i, await b.open(s.url), "v1");
    is("asked the site only for sw.js", s.asked.filter((p) => p !== "/sw.js").join(), "");
    await b.open("about:blank"); await b.open(s.url + "edition.json").catch(() => {});
    await b.ev(`localStorage.setItem("newshound-save",${JSON.stringify(save)});localStorage.setItem("newshound-save-at",Date.now()+1e6)`);
    is("v1 again", await b.open(s.url), "v1"); is("update", await b.update(), "ready"); await b.shot("ready");
    await b.key("Enter", "Enter"); is("opens new", await until(() => b.ev("window.MARK")), "v2");
    await until(() => b.ev('!document.getElementById("splash")')); await sleep(2500);
    is("one copy left", await b.caches(), 1); is("best time kept", await b.ev('JSON.parse(localStorage.getItem("newshound-save")).best[1]'), 61);
    s.dir = OLDER; is("never backwards", await b.update(), "latest");
    s.down(); await b.stop(); await b.start(); is("new one offline", await b.open(s.url), "v2");
  },
  async "spoiled update"(b, s, is) {
    await b.open(s.url); await b.kept(); s.dir = BAD;
    is("refused", await b.update(), "spoiled"); is("no leftovers", await b.caches(), 1); await b.shot("spoiled");
    s.down(); is("old one opens", await b.open(s.url), "v1");
  },
  async "update that can't start"(b, s, is) {
    await b.open(s.url); await b.kept(); s.dir = DEAD; is("taken", await b.update(), "ready"); s.down();
    is("try 1", await b.open(s.url), "stuck dead"); is("try 2", await b.open(s.url), "stuck dead");
    is("back to the old one", await b.open(s.url), "v1"); is("and stays", await b.open(s.url), "v1");
  },
  // a page with its list done: sweep up the letters left over by touch, get the word wrong, then right
  async "a hint for a chosen word"(b, s, is) {
    await b.size(390, 844);
    is("opens", await b.open(s.url), "v1"); await sleep(1500);
    const save = (k) => b.ev(`JSON.parse(localStorage.getItem("newshound-save")).${k}`);
    const touch = (type, x, y) => b.send("Input.dispatchTouchEvent", { type, touchPoints: type === "touchEnd" ? [] : [{ x, y }] });
    const tap = async (x, y) => { await touch("touchStart", x, y); await sleep(200); await touch("touchEnd"); await sleep(400); };
    // before Hint is pressed, the list does nothing
    await tap(60, 530); is("only when asked", await save("slots[0].clues.length"), 0);
    await tap(65, 799); await b.shot("hint-1");
    // down on one word, slide to the next, let go
    await touch("touchStart", 60, 495); await sleep(250); await touch("touchMove", 60, 527); await sleep(400); await b.shot("hint-2"); await touch("touchEnd");
    is("the word under the finger", await until(() => save("slots[0].clues.join()")), "1"); await b.shot("hint-3");
    await tap(65, 799); await tap(65, 799); await tap(60, 495); is("cancelled", await save("slots[0].clues.join()"), "1");
  },
  async "one of each a day"(b, s, is) {
    const save = (k) => b.ev(`JSON.parse(localStorage.getItem("newshound-save")).${k}`);
    const edit = async (js) => { await b.send("Page.navigate", { url: s.url + "edition.json" }); await sleep(500); await b.ev(`(()=>{const v=JSON.parse(localStorage.getItem("newshound-save"));${js};localStorage.setItem("newshound-save",JSON.stringify(v));localStorage.setItem("newshound-save-at",Date.now()+1e6)})()`); };
    const touch = (type, x, y) => b.send("Input.dispatchTouchEvent", { type, touchPoints: type === "touchEnd" ? [] : [{ x, y }] });
    const tap = async (x, y) => { await touch("touchStart", x, y); await sleep(200); await touch("touchEnd"); await sleep(700); };
    const today = () => b.ev(`(d=>[d.getFullYear(),d.getMonth()+1,d.getDate()].map(n=>String(n).padStart(2,"0")).join("-"))(new Date())`);
    await b.size(390, 844); await b.hour(10);
    is("opens", await b.open(s.url), "v1"); await sleep(1500);
    await tap(199, 750); await b.shot("day-1"); is("no evening puzzle at ten", await save("level"), 0); is("none made", await save("slots[1]"), null);
    const day = await today(), first = await save("issue");
    const solve = `const p=v.slots[0];p.found=p.words.map((_,i)=>i);p.named=true;v.solved[0]=1;v.level=0;`;
    await edit(solve + `v.done=["${day}","",""]`); await b.open(s.url); await sleep(1500); await b.shot("day-2");
    await tap(78, 750); is("solved today: it stays", await save("issue"), first); is("and stays solved", await save("slots[0].named"), true);
    await edit(solve + `v.done=["2020-01-01","",""]`); await b.open(s.url); await sleep(1500);
    is("solved another day: a new one", await until(() => save("issue")), first + 1); is("not begun", await save("slots[0].found.length"), 0);
    await b.hour(20); await b.open(s.url); await sleep(1500); await tap(199, 750); await b.shot("day-3"); is("an evening puzzle at eight", await until(() => save("level")), 1);
    // new puzzles: as many as you like, and the daily ones are left alone
    const daily = await save("slots.map(q=>q&&q.issue).join()"), N = [325, 799], sizes = new Set();
    await tap(...N); await b.shot("day-4"); is("a new puzzle", await until(() => save("extra.issue")), first + 3); is("on its own page", await save("level"), 3);
    for (let i = 0; i < 9 && sizes.size < 2; i++) { sizes.add(await save("extra.grid.length")); await tap(...N); }
    is("another and another, of more than one size", sizes.size, 2);
    const mine = await save("extra.issue"); await tap(78, 750); await tap(...N); is("back to the one that was begun", await save("extra.issue"), mine);
    is("the daily ones are left alone", await save("slots.map(q=>q&&q.issue).join()"), daily);
    await tap(199, 750); is("back to the evening", await until(() => save("level")), 1);
    await b.hour(9); await b.open(s.url); await sleep(1500); is("next morning", await until(async () => (await save("level")) === 0 ? "morning" : 0), "morning"); is("the evening one is kept", await save("slots[1].grid.length"), 100);
  },
  // the pencil stands in for a mouse: a finger, or the page settling to a new size, must never bring it out
  async "no pencil without a mouse"(b, s, is) {
    const touch = (type, x, y) => b.send("Input.dispatchTouchEvent", { type, touchPoints: type === "touchEnd" ? [] : [{ x, y }] });
    const mouse = (x, y) => b.send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y });
    const resize = async () => { await b.size(820, 1100); await sleep(900); await b.size(820, 1180); await sleep(1200); };
    is("opens", await b.open(s.url), "v1"); await sleep(2500);
    const bare = await b.red(), out = async () => (await b.red()) - bare > 400;
    await resize(); is("new size", await out(), false);
    await mouse(300, 800); await sleep(900); is("one stray mouse event", await out(), false);
    await resize(); is("new size after it", await out(), false);
    await touch("touchStart", 12, 700); await sleep(200); await touch("touchEnd"); await sleep(900); is("a tap", await out(), false);
    await resize(); is("new size after a tap", await out(), false); await b.shot("pencil-none");
    for (let k = 0; k < 12; k++) { await mouse(300 + k * 5, 700 + k * 5); await sleep(80); }
    await sleep(600); is("a real mouse", await out(), true); await b.shot("pencil-mouse");
    await touch("touchStart", 12, 700); await sleep(200); await touch("touchEnd"); await sleep(900); is("a finger again", await out(), false);
  },
  async "the missing word"(b, s, is) {
    const slot = {"seed":1798734061449686,"theme":0,"issue":1,"grid":"GPLHCWBCNTARIDAAHUSRNAGERMBAEEGWHCAOMIREPNTKELPONFLSHIPWRECKAPORTHOLEKNAUFOGHORNKTSCOMPASSILECAPTAIN","words":[["CABIN",[4,0],[8,4]],["CAPTAIN",[3,9],[9,9]],["COMPASS",[3,8],[9,8]],["CRAB",[3,3],[6,0]],["DECK",[3,1],[3,4]],["FOGHORN",[3,7],[9,7]],["GANGPLANK",[0,0],[0,8]],["HAMMOCK",[3,0],[9,6]],["KELP",[3,4],[6,4]],["LIGHTHOUSE",[2,0],[2,9]],["MAST",[6,3],[9,0]],["PIER",[6,4],[9,1]],["PORTHOLE",[1,6],[8,6]],["PRAWN",[1,0],[1,4]],["REEF",[9,1],[9,4]],["ROPE",[4,2],[7,5]],["SHIPWRECK",[1,5],[9,5]],["WHARF",[5,0],[9,4]]],"secret":"NAUTICAL","found":[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17],"clues":[],"secs":40};
    const save = JSON.stringify({ slots: [null, slot, null], best: [null, 61, null], level: 1, issue: 1, muted: true });
    const kept = (k) => b.ev(`JSON.parse(localStorage.getItem("newshound-save")).${k}`);
    const touch = (type, x, y) => b.send("Input.dispatchTouchEvent", { type, touchPoints: type === "touchEnd" ? [] : [{ x, y }] });
    const type = async (word) => { for (const c of word) { await b.send("Input.dispatchKeyEvent", { type: "keyDown", key: c, code: "Key" + c, text: c, windowsVirtualKeyCode: c.charCodeAt(0) }); await b.send("Input.dispatchKeyEvent", { type: "keyUp", key: c, code: "Key" + c, windowsVirtualKeyCode: c.charCodeAt(0) }); await sleep(90); } };
    await b.open(s.url + "edition.json").catch(() => {});
    await b.ev(`localStorage.setItem("newshound-save",${JSON.stringify(save)});localStorage.setItem("newshound-save-at",Date.now()+1e6)`);
    await b.hour(20);
    is("opens", await b.open(s.url), "v1"); await sleep(1500); await b.shot("missing-1");
    const tap = async (i) => { const at = [112 + ((i % 10) + 0.5) * 59.57, 188 + (Math.floor(i / 10) + 0.5) * 59.57]; await touch("touchStart", ...at); await sleep(150); await touch("touchEnd"); await sleep(150); };
    const covered = new Set(slot.words.flatMap(([w, a, z]) => [...w].map((_, k) => a[0] + Math.sign(z[0] - a[0]) * k + 10 * (a[1] + Math.sign(z[1] - a[1]) * k))));
    const spare = [...slot.grid].map((_, i) => i).filter((i) => !covered.has(i));
    await tap([...covered][0]); await tap(spare[0]); is("a circled letter doesn't count", await until(() => kept("slots[1].spare.join()")), String(spare[0]));
    await sleep(900);
    { // every letter of every word is shaded, also the one tapped by mistake, and the rest are not
      const sq = (i) => [112 + ((i % 10) + 0.5) * 59.57, 188 + (Math.floor(i / 10) + 0.5) * 59.57, 59.57];
      const all = [...slot.grid].map((_, i) => i).filter((i) => i !== spare[0]), blue = await b.paper(all.map(sq));
      const dark = all.filter((_, k) => blue[k] < 185);
      is("shaded letters", dark.join(), all.filter((i) => covered.has(i)).join());
      if (process.env.SHADES) console.log(all.map((i, k) => (covered.has(i) ? "" : "*") + blue[k]).join(" "));
    }
    for (const i of spare.slice(1)) await tap(i);
    is("letters picked up", await until(() => kept("slots[1].spare.length")), slot.secret.length);
    await sleep(2500); await b.shot("missing-2");
    await type([...slot.secret].reverse().join("")); await sleep(700); await b.shot("missing-3"); is("wrong order", await kept("slots[1].named"), false);
    for (let i = 0; i < slot.secret.length; i++) { for (const t of ["keyDown", "keyUp"]) await b.send("Input.dispatchKeyEvent", { type: t, key: "Backspace", code: "Backspace", windowsVirtualKeyCode: 8 }); await sleep(260); }
    await type(slot.secret); is("right order", await until(() => kept("slots[1].named")), true); await sleep(3600); await b.shot("missing-4");
    is("its own best time", await kept("times[1] > 40"), true); is("the old one kept", await kept("best[1]"), 61); is("solved", await kept("solved[1]"), 1);
    await sleep(3500); await b.shot("missing-5");
  },
};
if (process.env.OLD_SITE) tests["moving on from 0.2.0"] = async (b, s, is) => {
  is("0.2.0", await b.open(s.url), "v1"); await until(() => b.ev("caches.keys().then(k=>k.length)")); await sleep(1500);
  s.dir = SITE; await b.open(s.url); await until(() => b.ev("caches.has('newshound-kept')")); await sleep(1000);
  is("0.3", await b.open(s.url), "v1"); is("kept", !!(await b.kept()), true); is("one copy", await b.caches(), 1);
  s.down(); is("offline", await b.open(s.url), "v1"); is("has Updates", await b.update(), "away");
};

const only = process.env.ONLY; let bad = 0;
await Promise.all(Object.entries(tests).filter(([n]) => !only || n.includes(only)).map(async ([name, run], i) => {
  const s = await website(name.includes("0.2.0") ? process.env.OLD_SITE : SITE); let b, n = 0;
  const wrong = [], is = (what, got, want) => { n++; if (got !== want) wrong.push(`${what}: got ${JSON.stringify(got)}, wanted ${JSON.stringify(want)}`); };
  try { b = await browser("p" + i); await run(b, s, is); } catch (e) { wrong.push(String(e.stack).slice(0, 300)); }
  if (b) await b.stop();
  s.down(); bad += wrong.length;
  console.log(wrong.length ? "FAIL" : "ok  ", name, `(${n} checks)`, wrong.map((w) => "\n      " + w).join(""));
}));
fs.rmSync(W, { recursive: true, force: true });
process.exit(bad ? 1 : 0);
