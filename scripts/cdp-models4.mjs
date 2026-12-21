const list = await (await fetch("http://127.0.0.1:9333/json/list")).json();
const t = list.find((x) => x.url === "http://localhost:1421/");
const ws = new WebSocket(t.webSocketDebuggerUrl);
let id = 0; const pending = new Map();
ws.addEventListener("message", (e) => { const m = JSON.parse(e.data); if (m.id && pending.has(m.id)) { pending.get(m.id)(m); pending.delete(m.id); } });
await new Promise((r) => ws.addEventListener("open", r));
const send = (method, params) => new Promise((res) => { const mid = ++id; pending.set(mid, res); ws.send(JSON.stringify({ id: mid, method, params })); });
const ev = async (expr) => (await send("Runtime.evaluate", { expression: expr, returnByValue: true, awaitPromise: true, userGesture: true })).result?.result?.value;

// 让输入框拿到焦点并逐字输入，触发 oninput
await ev(`(() => { const i = document.getElementById("inp-model-query"); i.focus(); })()`);
await send("Input.insertText", { text: "NeoBuds" });
await new Promise((r) => setTimeout(r, 900));
console.log("rows", await ev(`document.querySelectorAll("section ul li").length`));
console.log("sample", await ev(`(() => { const u = document.querySelectorAll("section ul li"); return JSON.stringify(Array.from(u).slice(0,3).map(li => li.innerText.replace(/\\n/g, " | "))); })()`));
console.log("text", await ev(`document.body.innerText.includes("NeoBuds")`));
ws.close();