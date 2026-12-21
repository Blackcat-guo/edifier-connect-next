// 验收用户 7 条反馈里能自动验证的部分：直接打 IPC + 读 DOM 文本（不模拟点击）。
// 每个 evaluate 都有 6s 超时，任何一步失败都不会拖死进程。
const ENDPOINT = 'http://127.0.0.1:9333/json/list';

function withTimeout(promise, ms, label) {
  return Promise.race([
    promise,
    new Promise((_, rej) => setTimeout(() => rej(new Error('超时: ' + label)), ms)),
  ]);
}

async function openTarget(t) {
  const ws = new WebSocket(t.webSocketDebuggerUrl);
  await withTimeout(
    new Promise((res, rej) => {
      ws.onopen = res;
      ws.onerror = () => rej(new Error('ws 连接失败'));
    }),
    6000,
    'ws open ' + t.id
  );
  let seq = 0;
  const pending = new Map();
  ws.onmessage = (ev) => {
    const m = JSON.parse(ev.data);
    if (m.id && pending.has(m.id)) {
      pending.get(m.id)(m);
      pending.delete(m.id);
    }
  };
  const evalJs = async (expression) => {
    const id = ++seq;
    const reply = await withTimeout(
      new Promise((res) => {
        pending.set(id, res);
        ws.send(
          JSON.stringify({
            id,
            method: 'Runtime.evaluate',
            params: { expression, awaitPromise: true, returnByValue: true },
          })
        );
      }),
      6000,
      'evaluate ' + expression.slice(0, 40)
    );
    if (reply.result?.exceptionDetails) {
      return {
        __err: String(reply.result.exceptionDetails.exception?.description || '').slice(0, 300),
      };
    }
    return reply.result?.result?.value;
  };
  return { evalJs, close: () => ws.close() };
}

const invokeExpr = (cmd, args = {}) =>
  `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(cmd)}, ${JSON.stringify(args)})`;

const list = await (await fetch(ENDPOINT)).json();
const mainT = list.find((t) => !t.url.includes('#/floating'));
const floatT = list.find((t) => t.url.includes('#/floating'));
if (!mainT) {
  console.log('没有主窗 target');
  process.exit(1);
}

const main = await openTarget(mainT);

console.log('== 1) get_state');
const st = await main.evalJs(`(async () => await ${invokeExpr('get_state')})()`);
console.log(
  JSON.stringify(
    {
      connected: st?.connected,
      ancGroup: st?.ancGroup,
      ancLevel: st?.ancLevel,
      ancName: st?.ancName,
      ancModes: st?.ancModes,
      eqLevel: st?.eqLevel,
      eqName: st?.eqName,
      eqPresets: st?.eqPresets,
      err: st?.__err,
    },
    null,
    1
  )
);

console.log('\n== 2) get_settings');
const se = await main.evalJs(`(async () => await ${invokeExpr('get_settings')})()`);
console.log(
  JSON.stringify(
    {
      autoStandardOnConnect: se?.autoStandardOnConnect,
      autoConnectLast: se?.autoConnectLast,
      launchAtStartup: se?.launchAtStartup,
      theme: se?.theme,
      watermark: se?.watermark,
      err: se?.__err,
    },
    null,
    1
  )
);

console.log('\n== 3) launch_at_startup_state');
console.log(
  JSON.stringify(await main.evalJs(`(async () => await ${invokeExpr('launch_at_startup_state')})()`))
);

console.log('\n== 4) 主窗 DOM 文本（前 45 行）');
const text = await main.evalJs('document.body.innerText');
console.log(
  String(text)
    .split('\n')
    .map((l) => l.trim())
    .filter(Boolean)
    .slice(0, 45)
    .join('\n')
);

console.log('\n== 5) 悬浮窗 DOM 文本（前 30 行；检查迷你模式内能否切模式/音效）');
if (floatT) {
  const f = await openTarget(floatT);
  const t2 = await f.evalJs('document.body.innerText');
  console.log(
    String(t2)
      .split('\n')
      .map((l) => l.trim())
      .filter(Boolean)
      .slice(0, 30)
      .join('\n')
  );
  f.close();
} else {
  console.log('（无悬浮窗 target）');
}

console.log('\n== 6) set_window_mode 互斥验证');
console.log(
  'floating ->',
  JSON.stringify(await main.evalJs(`(async () => await ${invokeExpr('set_window_mode', { mode: 'floating' })})()`))
);
await new Promise((r) => setTimeout(r, 800));
console.log(
  'main ->',
  JSON.stringify(await main.evalJs(`(async () => await ${invokeExpr('set_window_mode', { mode: 'main' })})()`))
);

main.close();
console.log('\nDONE');
process.exit(0);
