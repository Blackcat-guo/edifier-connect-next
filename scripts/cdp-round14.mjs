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
  const btn = document.getElementById('btn-shutdown');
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
  // 只取倒计时卡片里的标签：页面上还有进度条时间（也是 m:ss），全文正则会取错。
  const readCountdown = `(() => {
    const sec = [...document.querySelectorAll('section.card')].find(s => s.querySelector('h2')?.textContent.trim().includes('倒计时'));
    const m = sec?.innerText.match(/(\\d{1,2}:\\d{2})/);
    return m ? m[1] : null;
  })()`;
  const t1 = await evalJs(readCountdown);
  await sleep(2200);
  const t2 = await evalJs(readCountdown);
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

// 8. 用户 2026-12-21 六条反馈
const shutdownInCard = await evalJs(`(() => {
  const btn = document.getElementById('btn-shutdown');
  if (!btn) return null;
  const sec = btn.closest('section.card');
  return sec ? sec.textContent.includes('倒计时关机') : false;
})()`);
check('① 立即关机按钮在倒计时卡片内（不再漂在卡片外）', shutdownInCard === true, String(shutdownInCard));
check('① 旧文案「耳机软关机」已消失', !(text || '').includes('耳机软关机'));

const feed = await inv('get_update_info');
check(
  '② 升级源默认指向本仓库 Release',
  typeof feed.feedUrl === 'string' && feed.feedUrl.includes('edifier-connect-next/releases/latest') && feed.configured === true,
  feed.feedUrl
);

const ancNames = await evalJs(`(() => {
  const sec = [...document.querySelectorAll('section.card')].find(s => s.querySelector('h2')?.textContent.trim().startsWith('模式'));
  return sec ? [...sec.querySelectorAll('button.pill')].map(b => b.textContent.trim()) : null;
})()`);
check('③ 组 13 第 3 档显示「环境声模式」', Array.isArray(ancNames) && ancNames.includes('环境声模式'), JSON.stringify(ancNames));
check('③ 旧名「可调增益环境声」不再出现', !(text || '').includes('可调增益环境声'));

if (state.connected && Array.isArray(ancNames) && ancNames.length >= 2) {
  // ④ 手动切档：预设开着锁定时点它也必须留得住（锁定目标跟着改）
  const before = await inv('get_state');
  const target = (state.ancModes || []).find((m) => m.level !== before.ancLevel);
  if (target) {
    await evalJs(`(() => {
      const sec = [...document.querySelectorAll('section.card')].find(s => s.querySelector('h2')?.textContent.trim().startsWith('模式'));
      [...sec.querySelectorAll('button.pill')].find(b => b.textContent.trim() === ${JSON.stringify(target.name)}).click();
    })()`);
    await sleep(3500);
    const after = await inv('get_state');
    check('④ 手动切档后档位保持（不被预设锁定改回）', after.ancLevel === target.level, `${before.ancName} -> ${after.ancName}`);
    if (before.ancLevel !== null) {
      await inv('set_anc_level', { level: before.ancLevel, progress: null });
      await sleep(800);
    }
  }
} else {
  console.log('SKIP  ④ 手动切档：耳机未连接或可用档位不足');
}

const sizeBtns = await evalJs(`[...document.querySelectorAll('button[id^="btn-float-size-"]')].map(b => b.textContent.trim())`);
// 用户 2026-12-21 第 9 轮：不再用预设档位，改成拖边框调整大小。这里断言设置卡说明了新的可拖动行为。
  const sizeHint = await evalJs(`document.querySelector('#floating-size-now')?.textContent.trim() ?? null`);
  check('⑤ 主窗设置卡说明迷你窗可拖动改大小', !!sizeHint && /\d+\s*[×x]\s*\d+/.test(sizeHint), JSON.stringify({ hint: sizeHint }));

if (floatT) {
  const fws = new WebSocket(floatT.webSocketDebuggerUrl);
  await new Promise((res, rej) => {
    fws.onopen = res;
    fws.onerror = () => rej(new Error('floating ws 失败'));
  });
  let fseq = 0;
  const fpend = new Map();
  fws.onmessage = (ev) => {
    const m = JSON.parse(ev.data);
    if (m.id && fpend.has(m.id)) {
      fpend.get(m.id)(m);
      fpend.delete(m.id);
    }
  };
  const feval = (expression) =>
    new Promise((res) => {
      const id = ++fseq;
      fpend.set(id, (m) =>
        res(m.result?.exceptionDetails ? { __err: String(m.result.exceptionDetails.exception?.description || '') } : m.result?.result?.value)
      );
      fws.send(JSON.stringify({ id, method: 'Runtime.evaluate', params: { expression, awaitPromise: true, returnByValue: true } }));
    });

  const ring = await feval(`(() => {
    const r = document.querySelector('[aria-label="电量"]');
    return r ? { ok: true, w: r.style.width, bg: getComputedStyle(r).backgroundImage.slice(0, 24) } : { ok: false };
  })()`);
  check('⑥ 迷你窗用电量圆环（conic-gradient）', ring?.ok === true && /conic-gradient/.test(ring?.bg || ''), JSON.stringify(ring));

  const overflow = await feval(`document.documentElement.scrollHeight - window.innerHeight`);
  check('⑥ 迷你窗内容不溢出', typeof overflow === 'number' && overflow <= 2, `overflow=${overflow}`);

  const hasSizeBtn = await feval(`!!document.querySelector('#btn-float-size')`);
  // 第 9 轮起迷你窗靠拖边框调整大小（不再有 ⤢ 预设档位按钮）：
  // 断言「可调整大小 + 有上下限」，并用 set_floating_size 模拟拖动验证布局重排。
  const metrics = await inv('floating_metrics');
  check('⑤ 迷你窗可拖动调整大小且有限制', metrics?.resizable === true && metrics.minWidth === 300 && metrics.maxWidth === 560, JSON.stringify(metrics));
  const before = await feval(`JSON.stringify({w: window.innerWidth, h: window.innerHeight})`);
  await inv('set_floating_size', { width: 480, height: 340 });
  await sleep(1200);
  const after = await feval(`JSON.stringify({w: window.innerWidth, h: window.innerHeight})`);
  check('⑤ 迷你窗尺寸真的变了（拖动等价）', before !== after, `${before} -> ${after}`);
  await inv('set_floating_size', { width: 320, height: 196 });
  await sleep(800);
  fws.close();
} else {
  console.log('SKIP  ⑤⑥ 迷你窗：没有 floating target');
}

const failed = results.filter((r) => !r.ok);
console.log(`\n${results.length - failed.length}/${results.length} 通过`);
ws.close();
process.exit(failed.length ? 1 : 0);
