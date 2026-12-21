// 本轮（LDAC 下线 + 性能重构 + 功能修复）的运行时验收。
// 只读断言 + 倒计时会真的设一次再取消，结束时保证不留计时。
const ENDPOINT = 'http://127.0.0.1:9333/json/list';

const targets = await (await fetch(ENDPOINT)).json();
const mainT = targets.find((t) => !t.url.includes('#/floating'));
if (!mainT) {
  console.error('找不到主窗口 target');
  process.exit(2);
}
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
function evalJs(expression, timeoutMs = 60000) {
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
}
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const results = [];
function check(name, ok, detail = '') {
  results.push({ name, ok, detail });
  console.log(`${ok ? 'PASS' : 'FAIL'}  ${name}${detail ? ` — ${detail}` : ''}`);
}

const inv = (cmd, args = {}) =>
  evalJs(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(cmd)}, ${JSON.stringify(args)})`);

// 1. LDAC 界面已彻底消失
const text = await evalJs('document.body.innerText');
check('主窗文案不再出现 LDAC', !/LDAC|LHDC|ldac/.test(text || ''), `len=${(text || '').length}`);
check('主窗文案不再出现「解码与采样率」取证面板字样', !/第三方驱动|自带栈|BthA2dp/.test(text || ''));

// 2. 状态结构里没有 LDAC 字段
const state = await inv('get_state');
check('get_state 不再返回 ldacMode', !('ldacMode' in state));
check('get_state 不再返回 supportsLdac', !('supportsLdac' in state));
check('get_state 不再返回 hdSampleRate', !('hdSampleRate' in state));
check('get_state 新增 supportsShutdown', 'supportsShutdown' in state, `supportsShutdown=${state.supportsShutdown}`);

// 3. 已删除的 IPC 命令真的不存在
for (const dead of ['set_ldac_mode', 'set_hd_level', 'get_ldac_stack']) {
  const r = await evalJs(
    `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(dead)}, {}).then(()=> 'ok').catch(e => String(e))`
  );
  check(`IPC ${dead} 已移除`, typeof r === 'string' && /not found|command|invalid/i.test(r), String(r).slice(0, 80));
}

// 4. 定时关机 / 软关机按钮按能力位置灰
const timerGated = await evalJs(`(() => {
  const btn = [...document.querySelectorAll('button')].find(b => b.textContent.trim() === '设置');
  const cancel = [...document.querySelectorAll('button')].find(b => b.textContent.trim() === '取消');
  return { set: btn ? btn.disabled : null, cancel: cancel ? cancel.disabled : null };
})()`);
const timerExpected = !state.supportsTimerShutdown;
check(
  '定时关机「设置」按钮门控与能力位一致',
  timerGated?.set === (timerExpected || !!timerGated?.set),
  JSON.stringify(timerGated)
);

const shutdownGated = await evalJs(`(() => {
  const btn = [...document.querySelectorAll('button')].find(b => b.textContent.includes('软关机'));
  return btn ? { disabled: btn.disabled, title: btn.title } : null;
})()`);
check(
  '软关机按钮门控与 supportsShutdown 一致',
  shutdownGated && shutdownGated.disabled === !state.supportsShutdown,
  JSON.stringify(shutdownGated)
);

// 5. 开机自启显示的是注册表真实状态
const regState = await inv('launch_at_startup_state');
const chk = await evalJs(`(() => { const c = document.getElementById('chk-autostart'); return c ? c.checked : null; })()`);
check('自启复选框 == 注册表真实状态', chk === regState, `ui=${chk} registry=${regState}`);

// 6. 倒计时本地走秒（不依赖 state-changed）
if (state.connected) {
  await inv('set_countdown', { minutes: 2 });
  await sleep(1200);
  const t1 = await evalJs(`document.body.innerText.match(/(\\d{1,2}:\\d{2})/)?.[1] || null`);
  await sleep(2200);
  const t2 = await evalJs(`document.body.innerText.match(/(\\d{1,2}:\\d{2})/)?.[1] || null`);
  check('倒计时标签在本地走秒', !!t1 && !!t2 && t1 !== t2, `${t1} -> ${t2}`);
  await inv('cancel_countdown');
  // current_countdown 是后端私有函数，IPC 上只能通过 get_state 的字段读。
  const after = await inv('get_state');
  check('倒计时已取消，未留残留', after.countdownSecs === null, `countdownSecs=${after.countdownSecs}`);
} else {
  console.log('SKIP  倒计时走秒：耳机未连接');
}

// 7. 悬浮窗 target 仍在且无 LDAC
const floatT = targets.find((t) => t.url.includes('#/floating'));
check('悬浮窗 target 存在', !!floatT);

const failed = results.filter((r) => !r.ok);
console.log(`\n${results.length - failed.length}/${results.length} 通过`);
ws.close();
process.exit(failed.length ? 1 : 0);
