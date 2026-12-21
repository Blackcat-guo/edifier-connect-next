const list = await (await fetch("http://127.0.0.1:9333/json/list")).json();
const t = list.find((x) => x.url === "http://localhost:1421/");
const ws = new WebSocket(t.webSocketDebuggerUrl);
let id = 0; const pending = new Map();
ws.addEventListener("message", (e) => { const m = JSON.parse(e.data); if (m.id && pending.has(m.id)) { pending.get(m.id)(m); pending.delete(m.id); } });
await new Promise((r) => ws.addEventListener("open", r));
const send = (method, params) => new Promise((res) => { const mid = ++id; pending.set(mid, res); ws.send(JSON.stringify({ id: mid, method, params })); });
const ev = async (expr) => (await send("Runtime.evaluate", { expression: expr, returnByValue: true, awaitPromise: true, userGesture: true })).result?.result?.value;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

// 先把面板打开（HMR 后状态会重置，所以每次都从关闭/打开重新走一遍）
if (!(await ev(`!!document.getElementById("inp-model-query")`))) {
  await ev(`document.getElementById("btn-support-models").dispatchEvent(new MouseEvent("click", { bubbles: true }))`);
  await sleep(400);
}
console.log("opened", await ev(`!!document.getElementById("inp-model-query")`));
await ev(`document.getElementById("inp-model-query").focus()`);
await send("Input.insertText", { text: "NeoBuds" });
await sleep(1200);
console.log("queryValue", await ev(`document.getElementById("inp-model-query").value`));
console.log("errorBanner", await ev(`document.body.innerText.includes("检索型号")`));
console.log("rows", await ev(`document.querySelectorAll("section ul li").length`));
console.log("sample", await ev(`JSON.stringify(Array.from(document.querySelectorAll("section ul li")).slice(0,3).map(li => li.innerText.replace(/\\n/g," | ")))`));
ws.close();