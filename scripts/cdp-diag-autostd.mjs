// 查清「重连后没回标准档」到底是哪条分支：先看预设内容，再看设置，然后手动触发一次
// 「读档 → 下发 → flush → 复核」的最小链路，把每一步的返回值都打出来。
const ENDPOINT = 'http://127.0.0.1:9333/json/list';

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
function evalJs(expression, timeoutMs = 60000) {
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

console.log('== 预设内容（want_anc 会不会覆盖自动标准）');
console.log(JSON.stringify(await call('get_preset'), null, 1));

console.log('\n== 设置（autoStandardOnConnect / autoConnectLast）');
const se = await call('get_settings');
console.log(JSON.stringify({ autoStandardOnConnect: se?.autoStandardOnConnect, autoConnectLast: se?.autoConnectLast }, null, 1));

console.log('\n== 当前状态（应已连接）');
const st = await call('get_state');
console.log(JSON.stringify({ connected: st?.connected, ancGroup: st?.ancGroup, ancLevel: st?.ancLevel, ancName: st?.ancName, eqLevel: st?.eqLevel }, null, 1));

console.log('\n== 手动下发标准档（set_anc_level 1），再复核是否真的变成标准');
console.log('set ->', JSON.stringify(await call('set_anc_level', { level: 1, progress: null })));
await new Promise((r) => setTimeout(r, 2500));
const after = await call('get_state');
console.log(JSON.stringify({ ancLevel: after?.ancLevel, ancName: after?.ancName }, null, 1));

ws.close();
process.exit(0);
