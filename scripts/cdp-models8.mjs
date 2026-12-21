const list = await (await fetch("http://127.0.0.1:9333/json/list")).json();
const t = list.find((x) => x.url === "http://localhost:1421/");
const ws = new WebSocket(t.webSocketDebuggerUrl);
let id = 0; const pending = new Map();
ws.addEventListener("message", (e) => { const m = JSON.parse(e.data); if (m.id && pending.has(m.id)) { pending.get(m.id)(m); pending.delete(m.id); } });
await new Promise((r) => ws.addEventListener("open", r));
const send = (method, params) => new Promise((res) => { const mid = ++id; pending.set(mid, res); ws.send(JSON.stringify({ id: mid, method, params })); });
const ev = async (expr) => (await send("Runtime.evaluate", { expression: expr, returnByValue: true, awaitPromise: true, userGesture: true })).result?.result?.value;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

if (!(await ev(`!!document.getElementById("inp-model-query")`))) {
  await ev(`document.getElementById("btn-support-models").dispatchEvent(new MouseEvent("click", { bubbles: true }))`);
  await sleep(500);
}
// 明确派发 input 事件：Input.insertText 在 WebView2 里不保证触发框架的 oninput
await ev(`(() => { const i = document.getElementById("inp-model-query"); i.value = "NeoBuds"; i.dispatchEvent(new Event("input", { bubbles: true })); })()`);
await sleep(1500);
console.log("rows", await ev(`document.querySelectorAll("section ul li").length`));
console.log("sample", await ev(`JSON.stringify(Array.from(document.querySelectorAll("section ul li")).slice(0,4).map(li => li.innerText.replace(/\\n/g," | ")))`));
console.log("err", await ev(`document.body.innerText.includes("检索型号")`));
ws.close();