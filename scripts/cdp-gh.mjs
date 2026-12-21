// 需求 14 的 GitHub 渠道验证：只做「检查更新」，绝不下载/安装别人的包。
// 用 obsidian-releases 的 latest（真实 .exe + digest）当被测样本，验证：
//   ① 能识别 GitHub Release 形态  ② 剥掉 tag 的 v 前缀  ③ 从 digest 取 sha256
// 用法：node scripts/cdp-gh.mjs
const FEED = "https://api.github.com/repos/obsidianmd/obsidian-releases/releases/latest";

const list = await (await fetch("http://127.0.0.1:9333/json/list")).json();
const t = list.find((x) => x.url === "http://localhost:1421/");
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
  if (r.result?.exceptionDetails) return "THROW " + JSON.stringify(r.result.exceptionDetails.text);
  return r.result?.result?.value;
};
const invoke = (cmd, args) =>
  "window.__TAURI_INTERNALS__.invoke(" + JSON.stringify(cmd) + ", " + JSON.stringify(args) + ")";
const show = (v) => (v === undefined ? "(undefined)" : JSON.stringify(v));
const settingsWith = (feed) => ({ floatingShortcut: "Ctrl+Alt+E", updateFeed: feed, knownDevices: [] });

console.log("0) 当前版本信息");
console.log("   ", show(await ev(invoke("get_update_info", {}) + ".catch(e => 'ERR ' + e)")));

console.log("1) 配置 GitHub 升级源");
console.log(
  "   ",
  show(
    await ev(
      invoke("set_settings", { settings: settingsWith(FEED) }) +
        ".then(() => 'ok').catch(e => 'ERR ' + e)",
    ),
  ),
);

console.log("2) check_update：应返回 Obsidian 1.14.5 与它的 sha256（只检查，不下载）");
const res = await ev(invoke("check_update", {}) + ".then(v => v).catch(e => 'ERR ' + e)");
console.log("   ", show(res));

console.log("3) 界面点「检查更新」后文案");
await ev('document.getElementById("btn-check-update")?.dispatchEvent(new MouseEvent("click", { bubbles: true }))');
await new Promise((r) => setTimeout(r, 4000));
console.log("   ", show(await ev('document.getElementById("update-msg")?.innerText ?? null')));
console.log("   安装按钮是否出现:", show(await ev('!!document.getElementById("btn-install-update")')));

console.log("4) 清理：升级源恢复为空");
await ev(invoke("set_settings", { settings: settingsWith("") }) + ".catch(e => 'ERR ' + e)");

ws.close();
