// 诊断：设置是否被写坏 + 当前能否扫到/连上耳机。
const ENDPOINT = 'http://127.0.0.1:9333/json/list';
const ADDR = 'CC:14:BC:1E:96:0E';

const t = (await (await fetch(ENDPOINT)).json()).find((x) => !x.url.includes('#/floating'));
const ws = new WebSocket(t.webSocketDebuggerUrl);
await new Promise((res, rej) => {
  ws.onopen = res;
  ws.onerror = () => rej(new Error('ws 失败'));
});
let seq = 0;
const pending = new Map();
ws.onmessage = (ev) => {
  const m = JSON.parse(ev.data);
  if (m.id && pending.has(m.id)) {
    pending.get(m.id)(m);
    pending.delete(m.id);
  }
};
function evalJs(expression, timeoutMs = 120000) {
  const id = ++seq;
  return Promise.race([
    new Promise((res) => {
      pending.set(id, (m) =>
        res(
          m.result?.exceptionDetails
            ? { __err: String(m.result.exceptionDetails.exception?.description || '').slice(0, 300) }
            : m.result?.result?.value
        )
      );
      ws.send(
        JSON.stringify({
          id,
          method: 'Runtime.evaluate',
          params: { expression, awaitPromise: true, returnByValue: true },
        })
      );
    }),
    new Promise((res) => setTimeout(() => res({ __timeout: true }), timeoutMs)),
  ]);
}
const call = (cmd, args = {}) =>
  evalJs(
    `(async () => { try { return await window.__TAURI_INTERNALS__.invoke(${JSON.stringify(cmd)}, ${JSON.stringify(args)}); } catch (e) { return { __err: String(e) }; } })()`
  );

const s = await call('get_settings');
console.log('settings keys =', s && !s.__err ? Object.keys(s).join(', ') : s);
console.log('settings =', JSON.stringify(s));

console.log('\n扫描（最多 30 s）…');
const scan = await call('scan_devices', { durationMs: 30000 });
console.log('scan =', JSON.stringify(scan).slice(0, 400));

console.log('\n直接连接…');
const re = await call('connect_device', { address: ADDR, mac: ADDR });
console.log('connect =', JSON.stringify(re).slice(0, 400));

const st = await call('get_state');
console.log(
  'state =',
  JSON.stringify({ connected: st?.connected, ancLevel: st?.ancLevel, ancName: st?.ancName, eqLevel: st?.eqLevel, eqName: st?.eqName, battery: st?.batteryPercent })
);

ws.close();
process.exit(0);
