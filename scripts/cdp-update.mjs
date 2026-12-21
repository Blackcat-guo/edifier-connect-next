// 需求 14（升级渠道）的 IPC 行为验证：重点验「安全闸门」，不是「能装上」。
// 用法：node scripts/cdp-update.mjs
const TARGET = "http://localhost:1421/";
const list = await (await fetch("http://127.0.0.1:9333/json/list")).json();
const t = list.find((x) => x.url === TARGET);
if (!t) {
  console.log("没找到主窗口 target");
  process.exit(1);
}
const ws = new WebSocket(t.webSocketDebuggerUrl);
let id = 0;
const pending = new Map();
ws.addEventListener("message", (e) => {
  const m = JSON.parse(e.data);
  if (m.id && pending.has(m.id)) {
    pending.get(m.id)(m);
    pending.delete(m.id);
  }
});
await new Promise((r) => ws.addEventListener("open", r));
const send = (method, params) =>
  new Promise((res) => {
    const mid = ++id;
    pending.set(mid, res);
    ws.send(JSON.stringify({ id: mid, method, params }));
  });
const ev = async (expr) => {
  const r = await send("Runtime.evaluate", {
    expression: expr,
    returnByValue: true,
    awaitPromise: true,
    userGesture: true,
  });
  if (r.result?.exceptionDetails) {
    return "THROW " + (r.result.exceptionDetails.exception?.description ?? r.result.exceptionDetails.text);
  }
  return r.result?.result?.value;
};
const invoke = (cmd, args) =>
  `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(cmd)}, ${JSON.stringify(args)})`;
const show = (v) => (v === undefined ? "(undefined)" : JSON.stringify(v));

const GOOD = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

console.log("1) 未配置升级源时 check_update 应返回 null（不是错误）");
console.log("   ", show(await ev(`${invoke("check_update", {})}.then(v => v).catch(e => "ERR " + e)`)));

console.log("2) http 升级源必须被拒（settings 校验）");
console.log(
  "   ",
  show(
    await ev(
      `${invoke("set_settings", { settings: { floatingShortcut: "Ctrl+Alt+E", updateFeed: "http://127.0.0.1:9/latest.json", knownDevices: [] } })}
        .then(v => "UNEXPECTED_OK")
        .catch(e => "ERR " + e)`,
    ),
  ),
);

console.log("3) https 但不可达：错误要如实暴露，不能当作「已是最新」");
await ev(
  `${invoke("set_settings", { settings: { floatingShortcut: "Ctrl+Alt+E", updateFeed: "https://127.0.0.1:9/latest.json", knownDevices: [] } })}.catch(() => null)`,
);
console.log("   ", show(await ev(`${invoke("check_update", {})}.then(v => v).catch(e => "ERR " + e)`)));

console.log("4) 安装包 URL 是 http → 拒绝");
console.log(
  "   ",
  show(
    await ev(
      `${invoke("install_update", { url: "http://x/a.exe", sha256: "${GOOD}", version: "9.9.9" })}
        .then(() => "UNEXPECTED_OK").catch(e => "ERR " + e)`,
    ),
  ),
);

console.log("5) 后缀不是 msi/exe → 拒绝（不把任意文件当安装器执行）");
console.log(
  "   ",
  show(
    await ev(
      `${invoke("install_update", { url: "https://x/a.zip", sha256: "${GOOD}", version: "9.9.9" })}
        .then(() => "UNEXPECTED_OK").catch(e => "ERR " + e)`,
    ),
  ),
);

console.log("6) sha256 形状不对 → 在下载之前就拒绝");
console.log(
  "   ",
  show(
    await ev(
      `${invoke("install_update", { url: "https://x/a.exe", sha256: "deadbeef", version: "9.9.9" })}
        .then(() => "UNEXPECTED_OK").catch(e => "ERR " + e)`,
    ),
  ),
);

console.log("7) 点「检查更新」后界面要出现结论文案");
await ev(`document.getElementById("btn-check-update")?.dispatchEvent(new MouseEvent("click", { bubbles: true }))`);
await new Promise((r) => setTimeout(r, 2500));
console.log("   ", show(await ev(`document.getElementById("update-msg")?.innerText ?? null`)));

console.log("8) 清理：把升级源恢复成空");
await ev(
  `${invoke("set_settings", { settings: { floatingShortcut: "Ctrl+Alt+E", updateFeed: "", knownDevices: [] } })}.catch(e => "ERR " + e)`,
);

ws.close();
