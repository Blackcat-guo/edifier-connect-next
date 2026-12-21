// 验证 Windows 版界面不再出现安卓专属项（常驻通知 / 配对 / 系统 A2DP 编码），
// 且 Windows 专属项（端点格式 / 托盘提示）在场。
const list = await (await fetch('http://127.0.0.1:9333/json/list')).json();
const main = list.find((t) => /tauri\.localhost\/$/.test(t.url));
if (!main) throw new Error('找不到主窗');
const ws = new WebSocket(main.webSocketDebuggerUrl);
let seq = 0;
const pending = new Map();
ws.addEventListener('message', (e) => {
  const m = JSON.parse(e.data);
  if (m.id && pending.has(m.id)) {
    pending.get(m.id)(m);
    pending.delete(m.id);
  }
});
await new Promise((r) => ws.addEventListener('open', r, { once: true }));
const ev = async (expression) => {
  const id = ++seq;
  const r = await new Promise((res) => {
    pending.set(id, res);
    ws.send(JSON.stringify({ id, method: 'Runtime.evaluate', params: { expression, awaitPromise: true, returnByValue: true } }));
  });
  return r.result?.result?.value;
};

const text = await ev('document.body.innerText');
const rows = [
  ['安卓专属：常驻通知块', text.includes('常驻通知'), false],
  ['安卓专属：配对按钮', text.includes('配对'), false],
  ['安卓专属：系统 A2DP 编码清单', text.includes('系统协商出的可用编码'), false],
  ['安卓专属：系统 A2DP 端点', text.includes('系统 A2DP 端点'), false],
  ['Windows 专属：端点格式', text.includes('Windows 端点格式'), true],
  ['Windows 专属：窗口按钮 3 个', (await ev(`document.querySelectorAll('.winbtn').length`)) >= 3, true],
  ['Windows 专属：可拖动标题栏', (await ev(`document.querySelectorAll('[data-tauri-drag-region]').length`)) >= 1, true],
];
let bad = 0;
for (const [name, got, want] of rows) {
  const ok = got === want;
  if (!ok) bad++;
  console.log(`${ok ? 'PASS' : 'FAIL'}  ${name}: 期望 ${want} 实际 ${got}`);
}
console.log(bad === 0 ? '\n全部符合预期' : `\n${bad} 项不符`);
ws.close();
