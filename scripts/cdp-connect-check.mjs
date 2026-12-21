// 连一次真机并把关键字段打出来（连不上也要给出干净结论）。
const ENDPOINT = 'http://127.0.0.1:9333/json/list';

const list = await (await fetch(ENDPOINT)).json();
const main = list.find((t) => !t.url.includes('#/floating'));
if (!main) {
  console.log('没有主窗 target');
  process.exit(1);
}
const ws = new WebSocket(main.webSocketDebuggerUrl);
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
      pending.set(id, (m) => {
        if (m.result?.exceptionDetails) {
          res({ __err: String(m.result.exceptionDetails.exception?.description || '').slice(0, 300) });
        } else {
          res(m.result?.result?.value);
        }
      });
      ws.send(
        JSON.stringify({
          id,
          method: 'Runtime.evaluate',
          params: { expression, awaitPromise: true, returnByValue: true },
        })
      );
    }),
    new Promise((res) => setTimeout(() => res({ __timeout: timeoutMs }), timeoutMs)),
  ]);
}
const invoke = (cmd, args = {}) =>
  `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(cmd)}, ${JSON.stringify(args)})`;

console.log('== connect_device');
// 用 try/catch 把 IPC 的 reject 文案拿回来（否则 evaluate 只给 undefined，看不到原因）。
const dto = await evalJs(
  `(async () => { try { return await ${invoke('connect_device', {
    address: 'CC:14:BC:1E:96:0E',
    mac: 'CC:14:BC:1E:96:0E',
  })}; } catch (e) { return { __err: String(e) }; } })()`
);
if (dto?.__err) {
  console.log('连接失败：', dto.__err);
} else if (dto?.__timeout) {
  console.log('连接超时（90s 内没回来）');
} else {
  console.log(
    JSON.stringify(
      {
        connected: dto?.connected,
        model: dto?.model,
        ancGroup: dto?.ancGroup,
        ancLevel: dto?.ancLevel,
        ancName: dto?.ancName,
        ancModes: dto?.ancModes,
        eqLevel: dto?.eqLevel,
        eqName: dto?.eqName,
        eqPresets: dto?.eqPresets,
        battery: dto?.batteryPercent,
      },
      null,
      1
    )
  );
  console.log('\n== 悬浮窗文本（连上后应显示可切换的档位）');
  const floatT = (await (await fetch(ENDPOINT)).json()).find((t) => t.url.includes('#/floating'));
  if (floatT) {
    const ws2 = new WebSocket(floatT.webSocketDebuggerUrl);
    await new Promise((res) => (ws2.onopen = res));
    let s2 = 0;
    const p2 = new Map();
    ws2.onmessage = (ev) => {
      const m = JSON.parse(ev.data);
      if (m.id && p2.has(m.id)) {
        p2.get(m.id)(m);
        p2.delete(m.id);
      }
    };
    const t2 = await new Promise((res) => {
      const id = ++s2;
      p2.set(id, (m) => res(m.result?.result?.value));
      ws2.send(
        JSON.stringify({
          id,
          method: 'Runtime.evaluate',
          params: { expression: 'document.body.innerText', returnByValue: true },
        })
      );
    });
    console.log(String(t2).split('\n').map((l) => l.trim()).filter(Boolean).slice(0, 25).join('\n'));
    ws2.close();
  }
}
ws.close();
process.exit(0);
