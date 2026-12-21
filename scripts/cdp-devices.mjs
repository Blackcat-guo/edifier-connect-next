// 验证需求 11：「我的设备」+「支持的型号」在真实运行的应用里可用。
// 用法：node cdp-devices.mjs
const TARGET_HINT = "localhost:1421/";
const list = await (await fetch("http://127.0.0.1:9333/json/list")).json();
const target = list.find((t) => t.url.endsWith(TARGET_HINT) || t.url === "http://localhost:1421/");
if (!target) {
  console.log("没找到主窗口 target");
  process.exit(1);
}
const ws = new WebSocket(target.webSocketDebuggerUrl);
let id = 0;
const pending = new Map();
ws.addEventListener("message", (ev) => {
  const msg = JSON.parse(ev.data);
  if (msg.id && pending.has(msg.id)) {
    pending.get(msg.id)(msg);
    pending.delete(msg.id);
  }
});
await new Promise((r) => ws.addEventListener("open", r));

function send(method, params) {
  const mid = ++id;
  return new Promise((resolve) => {
    pending.set(mid, resolve);
    ws.send(JSON.stringify({ id: mid, method, params }));
  });
}

async function evalJs(expression) {
  const r = await send("Runtime.evaluate", {
    expression,
    returnByValue: true,
    awaitPromise: true,
    userGesture: true,
  });
  if (r.result?.exceptionDetails) {
    return { error: r.result.exceptionDetails.text + " " + (r.result.exceptionDetails.exception?.description ?? "") };
  }
  return r.result?.result?.value;
}

const invoke = (cmd, args) =>
  `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(cmd)}, ${JSON.stringify(args)})`;

console.log("--- 1) 页面是否出现「我的设备」卡片");
console.log(await evalJs(`(() => {
  const text = document.body.innerText;
  return JSON.stringify({
    hasMyDevices: text.includes("我的设备"),
    hasSupportBtn: !!document.getElementById("btn-support-models"),
    hasScan: !!document.getElementById("btn-scan"),
  });
})()`));

console.log("--- 2) list_known_devices 直连 IPC");
console.log(await evalJs(`${invoke("list_known_devices", {})}.then(v => JSON.stringify(v)).catch(e => "ERR " + e)`));

console.log("--- 3) list_supported_models 关键字 W820");
console.log(
  await evalJs(
    `${invoke("list_supported_models", { query: "W820" })}
      .then(v => JSON.stringify({ count: v.length, first: v.slice(0, 3) }))
      .catch(e => "ERR " + e)`,
  ),
);

console.log("--- 4) list_supported_models 空关键字（应 ≤60 条）");
console.log(
  await evalJs(
    `${invoke("list_supported_models", { query: null })}
      .then(v => JSON.stringify({ count: v.length, sample: v.slice(0, 2) }))
      .catch(e => "ERR " + e)`,
  ),
);

console.log("--- 5) forget_device 对不存在的 MAC 应如实报错");
console.log(
  await evalJs(
    `${invoke("forget_device", { mac: "FF:FF:FF:FF:FF:FF" })}
      .then(v => "UNEXPECTED_OK " + JSON.stringify(v))
      .catch(e => "EXPECTED_ERR " + e)`,
  ),
);

console.log("--- 6) 点「查看支持的型号」后页面是否出现输入框");
console.log(
  await evalJs(`(() => {
  document.getElementById("btn-support-models")?.click();
  const input = document.getElementById("inp-model-query");
  return JSON.stringify({ inputShown: !!input });
})()`),
);

ws.close();
