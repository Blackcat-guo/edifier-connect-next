// 端到端验 CDP：连设备 → 写 LDAC 档位（该写会让耳机重配音频链路，BLE 必断）
// → 等泵循环自动重建 → 再查状态、再发一条 ANC，看是否恢复可控。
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
    if (r.exceptionDetails) throw new Error('IPC 异常：' + JSON.stringify(r.exceptionDetails));
    return r.result.value;
  };
  return call;
}

const ws = new WebSocket(await target());
await new Promise((r) => ws.addEventListener('open', r, { once: true }));
const call = makeInvoke(ws);

const devices = await call('scan_devices');
const targetAddr = devices[0]?.address;
console.log('[scan]', devices.length, '台，选', targetAddr, devices[0]?.name);

const dto = await call('connect_device', { address: targetAddr, mac: devices[0]?.mac });
console.log('[connect] connected=%s anc=%s eq=%s ldac=%s', dto.connected, dto.ancLevel, dto.eqLevel, dto.ldacMode);

console.log('[step] 写 LDAC=2（预期：耳机重配音频链路 → BLE 断）');
await call('set_ldac_mode', { mode: 2 }).catch((e) => console.log('  set_ldac_mode 报错：', e.message));
for (let i = 1; i <= 4; i += 1) {
  await sleep(3000);
  const s = await call('get_state');
  console.log(`  +${i * 3}s connected=${s.connected} ldac=${s.ldacMode} batt=${s.batteryPercent}`);
}

console.log('[step] 自动重建后再发 ANC=1');
const t = await call('set_anc_level', { level: 1 }).catch((e) => 'ERR ' + e.message);
console.log('  set_anc_level →', t);
await sleep(1500);
const after = await call('get_state');
console.log('[final] connected=%s anc=%s eq=%s batt=%s ldac=%s',
  after.connected, after.ancLevel, after.eqLevel, after.batteryPercent, after.ldacMode);
ws.close();
