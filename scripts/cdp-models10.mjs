const list = await (await fetch("http://127.0.0.1:9333/json/list")).json();
const t = list.find((x) => x.url === "http://localhost:1421/");
const ws = new WebSocket(t.webSocketDebuggerUrl);
let id = 0; const pending = new Map();
ws.addEventListener("message", (e) => { const m = JSON.parse(e.data); if (m.id && pending.has(m.id)) { pending.get(m.id)(m); pending.delete(m.id); } });
await new Promise((r) => ws.addEventListener("open", r));
const send = (method, params) => new Promise((res) => { const mid = ++id; pending.set(mid, res); ws.send(JSON.stringify({ id: mid, method, params })); });
const ev = async (expr) => (await send("Runtime.evaluate", { expression: expr, returnByValue: true, awaitPromise: true, userGesture: true })).result?.result?.value;
const invoke = (cmd, args) => `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(cmd)}, ${JSON.stringify(args)})`;
for (const q of ["NeoBuds", "neobuds", "Neo"]) {
  console.log(q, await ev(`${invoke("list_supported_models", { query: q })}.then(v => "n=" + v.length + " " + JSON.stringify(v.slice(0,2).map(x=>x.name))).catch(e => "ERR " + e)`));
}
ws.close();