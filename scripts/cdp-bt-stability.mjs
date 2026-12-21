// 纯蓝牙（拔线后）稳定性对照：连上后静置 60s，每 2s 记一次状态，中途写一次 ANC。
// 用途：判断「插线时 BLE 抖动」是不是有线优先/音频重配导致，而不是我们的 GATT 用法有问题。
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function target() {
  const res = await fetch('http://127.0.0.1:9333/json/list');
  const list = await res.json();
  const page = list.find((t) => t.type === 'page' && !t.url.includes('#/floating'));
  if (!page) throw new Error('找不到主窗口 target');
  return page.webSocketDebuggerUrl;
}

function makeInvoke(ws) {
  let id = 0;
  const waiting = new Map();
  ws.addEventListener('message', (ev) => {
    const msg = JSON.parse(ev.data);
    if (msg.id && waiting.has(msg.id)) {
      waiting.get(msg.id)(msg);
      waiting.delete(msg.id);
    }
  });
  const send = (method, params) =>
    new Promise((resolve, reject) => {
      const myId = ++id;
      waiting.set(myId, (m) =>
        m.error ? reject(new Error(JSON.stringify(m.error))) : resolve(m.result)
      );
      ws.send(JSON.stringify({ id: myId, method, params }));
    });
  const call = async (cmd, args = {}) => {
    const r = await send('Runtime.evaluate', {
      expression: `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(cmd)}, ${JSON.stringify(args)})`,
      awaitPromise: true,
      returnByValue: true,
    });
    if (r.exceptionDetails) {
      const v = r.exceptionDetails.exception?.value ?? r.exceptionDetails.text;
      throw new Error(String(v));
    }
    return r.result.value;
  };
  return call;
}

const ws = new WebSocket(await target());
await new Promise((r) => ws.addEventListener('open', r, { once: true }));
const call = makeInvoke(ws);

const line = (tag, s) =>
  `${tag} conn=${s.connected ? 'Y' : 'N'} wired=${s.wiredUsb ? 'Y' : 'N'} batt=${s.batteryPercent ?? '-'} anc=${s.ancLevel ?? '-'} eq=${s.eqLevel ?? '-'} ldac=${s.ldacMode ?? '-'} fmt=${s.audioFormat ?? '-'}`;

// 若已连着就别重连（耳机被占用时不再广播，重连必然失败）。
let s = await call('get_state');
if (!s.connected) {
  let dev = null;
  for (let attempt = 1; attempt <= 3 && !dev; attempt += 1) {
    const devices = await call('scan_devices', { durationMs: 8000 });
    dev = devices.find((d) => (d.name || '').toUpperCase().includes('EDIF'));
    if (!dev) console.log(`[scan] 第 ${attempt} 轮没扫到漫步者广播：`, devices.map((d) => d.name || d.address));
  }
  if (!dev) {
    console.log('[scan] 三轮都没扫到，放弃（请确认耳机开机且没被手机占用）');
    ws.close();
    process.exit(2);
  }
  s = await call('connect_device', { address: dev.address, mac: dev.mac });
  console.log(line('[connect]', s));
}

let drops = 0;
let prev = s.connected;
for (let i = 1; i <= 30; i += 1) {
  if (i === 8) {
    const t = await call('set_anc_level', { level: 1 }).catch((e) => 'ERR ' + e.message);
    console.log(`[t=${i * 2}s] 写 ANC=1 → ${t}`);
  }
  await sleep(2000);
  const cur = await call('get_state');
  if (prev && !cur.connected) drops += 1;
  prev = cur.connected;
  if (i % 5 === 0 || !cur.connected) console.log(`[t=${i * 2}s] ${line('', cur)}`);
}
console.log(`[summary] 60s 内掉链次数 = ${drops}`);
ws.close();
