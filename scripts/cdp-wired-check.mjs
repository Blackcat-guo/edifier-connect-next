// 插线状态下的读/写全项验证（EQ、电量、采样率、LDAC 写后自愈）。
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

const show = (tag, s) =>
  console.log(
    `[${tag}] connected=${s.connected} model=${s.model ?? '-'} batt=${s.batteryPercent} anc=${s.ancLevel}/${s.ancGroup} eq=${s.eqLevel} ldac=${s.ldacMode} hd=${s.hdSampleRate ?? '-'}/${s.hdGroup ?? '-'} rate=${s.sampleRateHz ?? '-'} fmt=${s.audioFormat ?? '-'} wired=${s.wiredUsb}`
  );

const devices = await call('scan_devices');
const dev = devices.find((d) => (d.name || '').includes('EDIFIER')) ?? devices[0];
let dto = await call('connect_device', { address: dev.address, mac: dev.mac });
show('connect', dto);
await sleep(2500);
show('+2.5s', await call('get_state'));

console.log('[write] EQ=2');
await call('set_eq_level', { level: 2 }).catch((e) => console.log('  ERR', e.message));
await sleep(1500);
show('eq后', await call('get_state'));

console.log('[write] LDAC=2（会断链，验自愈）');
await call('set_ldac_mode', { mode: 2 }).catch((e) => console.log('  ERR', e.message));
for (let i = 1; i <= 5; i += 1) {
  await sleep(3000);
  const s = await call('get_state');
  show(`+${i * 3}s`, s);
}

console.log('[write] ANC=1（自愈后能否真写）');
await call('set_anc_level', { level: 1 }).catch((e) => console.log('  ERR', e.message));
await sleep(1500);
show('anc后', await call('get_state'));
ws.close();
