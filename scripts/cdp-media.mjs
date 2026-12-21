// 媒体卡 / 迷你窗媒体行 / 悬浮窗布局验收（Windows SMTC）。
// 没有正在播放的媒体时应显示占位文案；有会话时应显示标题并允许受支持的控制。
const ENDPOINT = 'http://127.0.0.1:9333/json/list';

const targets = await (await fetch(ENDPOINT)).json();
const mainT = targets.find((t) => !t.url.includes('#/floating'));
const floatT = targets.find((t) => t.url.includes('#/floating'));

async function attach(t) {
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
  const evalJs = (expression, timeoutMs = 30000) => {
    const id = ++seq;
    return Promise.race([
      new Promise((res) => {
        pending.set(id, (m) =>
          res(
            m.result?.exceptionDetails
              ? { __err: String(m.result.exceptionDetails.exception?.description || '').slice(0, 400) }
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
  };
  return { evalJs, close: () => ws.close() };
}

const main = await attach(mainT);
const call = (cmd, args = {}) =>
  main.evalJs(
    `(async () => { try { return await window.__TAURI_INTERNALS__.invoke(${JSON.stringify(cmd)}, ${JSON.stringify(args)}); } catch (e) { return { __err: String(e) }; } })()`
  );

const checks = [];
const check = (name, ok, detail = '') => {
  checks.push({ name, ok });
  console.log(`${ok ? 'PASS' : 'FAIL'}  ${name}${detail ? ` — ${detail}` : ''}`);
};

const media = await call('get_media_info');
console.log('media =', JSON.stringify(media));
check('get_media_info 返回对象', !!media && !media.__err);
check('没有会话时 available=false 且不报错', media?.available === true || media?.available === false);

const mainText = String((await main.evalJs('document.body.innerText')) ?? '');
if (media?.available) {
  check('主窗出现「正在播放」卡', mainText.includes('正在播放'));
  check('主窗显示标题或未知标题', mainText.includes(media.title ?? '未知标题') || mainText.includes('未知标题'));
} else {
  check('没有媒体时不显示「正在播放」卡', !mainText.includes('正在播放'));
}

// 迷你窗默认是隐藏的；先真正显示它，测到的才是用户看到的内容尺寸。
await call('set_window_mode', { mode: 'floating' });
await new Promise((r) => setTimeout(r, 1200));

const floatNow = (await (await fetch(ENDPOINT)).json()).find((t) => t.url.includes('#/floating'));
if (floatNow) {
  const f = await attach(floatNow);
  const text = String((await f.evalJs('document.body.innerText')) ?? '');
  const layout = await f.evalJs(`(() => {
    const app = document.querySelector('#app') || document.body;
    const de = document.documentElement;
    return {
      appScroll: app.scrollHeight,
      appClient: app.clientHeight,
      docScroll: de.scrollHeight,
      docClient: de.clientHeight,
      innerH: window.innerHeight,
      text: (document.body.innerText || '').slice(0, 600),
    };
  })()`);
  console.log('floating layout =', JSON.stringify({ ...layout, text: undefined }));
  console.log('floating text =', String(layout?.text ?? '').split('\n').map((s) => s.trim()).filter(Boolean).join(' | '));
  check('悬浮窗无纵向溢出', !!layout && layout.docScroll <= layout.innerH + 1, JSON.stringify(layout));
  const buttons = await f.evalJs(
    `[...document.querySelectorAll('#btn-float-media-prev,#btn-float-media-toggle,#btn-float-media-next')].map(b => ({id:b.id, disabled:b.disabled}))`
  );
  check(
    '悬浮窗媒体行存在（三个按钮）',
    Array.isArray(buttons) && buttons.length === 3,
    JSON.stringify(buttons)
  );
  if (!media?.available) {
    check('无会话时媒体按钮全部禁用', Array.isArray(buttons) && buttons.every((b) => b.disabled), JSON.stringify(buttons));
  }
  f.close();
} else {
  check('找到悬浮窗 target', false);
}

// 恢复主窗，避免验收脚本把用户留在迷你模式。
await call('set_window_mode', { mode: 'main' });

const failed = checks.filter((c) => !c.ok);
console.log(`\n[summary] ${checks.length - failed.length}/${checks.length} 项通过`);
main.close();
process.exit(failed.length ? 1 : 0);
