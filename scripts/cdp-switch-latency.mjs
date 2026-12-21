// 测「切模式」的端到端延迟：IPC 调用返回到 get_state 读回新档位。
// 用户反馈过 edc-lite 切模式慢，本轮把「等下一个泵 tick」改成了 flush_now 即时收发，
// 这个脚本就是量它的：如果还慢，说明瓶颈在别处（设备回包 2.5 s 窗口）。
const ENDPOINT = 'http://127.0.0.1:9333/json/list';

const targets = await (await fetch(ENDPOINT)).json();
const mainT = targets.find((t) => !t.url.includes('#/floating'));
const ws = new WebSocket(mainT.webSocketDebuggerUrl);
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
const ev = (expression, timeoutMs = 60000) =>
  Promise.race([
    new Promise((res) => {
      const id = ++seq;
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
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const state = await ev(`window.__TAURI_INTERNALS__.invoke('get_state')`);
if (!state.connected) {
  console.log('SKIP  耳机未连接，无法测切换延迟');
  ws.close();
  process.exit(0);
}

const modes = state.ancModes.map((m) => m.level);
const original = state.ancLevel;
console.log(`当前档位 ${original}（${state.ancName}），可选 ${modes.join('/')}`);

// 挑一个和当前不同的档位，避免「写相同值」被设备直接吞掉。
const target = modes.find((l) => l !== original) ?? original;

const t0 = Date.now();
const err = await ev(
  `window.__TAURI_INTERNALS__.invoke('set_anc_level', { level: ${target}, progress: null }).then(() => null).catch(e => String(e))`
);
const tCall = Date.now() - t0;
if (err) {
  console.log(`FAIL  set_anc_level 报错：${String(err).slice(0, 160)}`);
  ws.close();
  process.exit(1);
}

// 命令返回时快照应已更新（flush_now 里做了 pump）；再读一次确认。
const after = await ev(`window.__TAURI_INTERNALS__.invoke('get_state')`);
const tTotal = Date.now() - t0;

console.log(`set_anc_level(${target}) 返回耗时 ${tCall} ms`);
console.log(`读回 ancLevel=${after.ancLevel}（期望 ${target}）`);
console.log(`${after.ancLevel === target ? 'PASS' : 'FAIL'}  命令返回时快照已是新档位`);

// 恢复原档位。设备回包窗口是 2500 ms，写完后立刻读可能还是旧值，
// 所以这里轮询等它落地，而不是睡固定 600 ms 就断言。
if (original !== null && original !== target) {
  await ev(`window.__TAURI_INTERNALS__.invoke('set_anc_level', { level: ${original}, progress: null }).catch(() => null)`);
  let back = null;
  for (let i = 0; i < 8; i++) {
    await sleep(500);
    back = await ev(`window.__TAURI_INTERNALS__.invoke('get_state')`);
    if (back.ancLevel === original) break;
  }
  console.log(`${back?.ancLevel === original ? 'PASS' : 'FAIL'}  已恢复原档位 ${original}（读回 ${back?.ancLevel}）`);
}

// 对照：旧实现在等下一个 300 ms 泵 tick 时，这里至少会多 300 ms。
console.log(`总耗时 ${tTotal} ms`);
ws.close();
