// 专测「重连后 ANC 是否回到预设/标准档」：把设备先放到降噪，再断开重连，看是否被拉回。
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
function evalJs(expression, timeoutMs = 90000) {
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
const state = async () => {
  const s = await call('get_state');
  return { connected: s?.connected, ancLevel: s?.ancLevel, ancName: s?.ancName, eqLevel: s?.eqLevel, eqName: s?.eqName };
};

console.log('开始状态', JSON.stringify(await state()));

console.log('\n1) 明确打开「连接后自动切标准模式」');
const cur = await call('get_settings');
const patched = { ...cur, autoStandardOnConnect: true };
delete patched.knownDevices;
console.log('set_settings ->', JSON.stringify(await call('set_settings', { settings: patched })));

console.log('\n2) 切到降噪（档 2）');
console.log('set_anc_level(2) ->', JSON.stringify(await call('set_anc_level', { level: 2, progress: null })));
await new Promise((r) => setTimeout(r, 2500));
console.log('现在', JSON.stringify(await state()));

console.log('\n3) 断开 → 重连');
console.log('disconnect ->', JSON.stringify(await call('disconnect_device')));
await new Promise((r) => setTimeout(r, 1500));
const re = await call('connect_device', { address: ADDR, mac: ADDR });
console.log('reconnect connected =', re?.connected, ' err =', re?.__err ?? 'none');
await new Promise((r) => setTimeout(r, 3000));
console.log('重连后', JSON.stringify(await state()));

ws.close();
process.exit(0);
