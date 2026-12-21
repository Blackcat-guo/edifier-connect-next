// 连上耳机后再核一次「Windows 专属区块在场 / 安卓专属区块不在场」。
const list = await (await fetch('http://127.0.0.1:9333/json/list')).json();
const main = list.find((t) => /tauri\.localhost\/$/.test(t.url));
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
const inv = (cmd, args = {}) => ev(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(cmd)}, ${JSON.stringify(args)})`);

const MAC = 'CC:14:BC:1E:96:0E';
console.log('[连接]', await inv('connect_device', { address: MAC, mac: MAC }));
await new Promise((r) => setTimeout(r, 2500));
console.log('[状态]', await ev(`window.__TAURI_INTERNALS__.invoke('get_state').then(s => JSON.stringify({connected:s.connected, model:s.model, anc:s.ancLevel, batt:s.batteryPercent, fmt:s.audioFormat, ldac:s.ldacMode}))`));
const text = await ev('document.body.innerText');
for (const [name, want] of [
  ['Windows 专属：端点格式', true],
  ['Windows 专属：耳机自报档位', true],
  ['安卓专属：常驻通知', false],
  ['安卓专属：配对', false],
  ['安卓专属：系统 A2DP 编码', false],
]) {
  const got = text.includes(name.replace(/.*：/, ''));
  console.log(`${got === want ? 'PASS' : 'FAIL'}  ${name}: 期望 ${want} 实际 ${got}`);
}
ws.close();
