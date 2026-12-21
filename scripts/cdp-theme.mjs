// 需求 15（深色/浅色/跟随系统）+ 需求 16（右下角型号水印）的运行时验收。
//
// 为什么用真 MouseEvent 而不是直接调 invoke：
//   主题按钮走的是 `onsavesettings` → `saveSettings` → `applyTheme` 这条链路，
//   直接调 set_settings 只写盘、不会碰 DOM，测出来的是假通过。
const PORT = process.env.CDP_PORT ?? '9333';
const list = await (await fetch(`http://127.0.0.1:${PORT}/json/list`)).json();
// 主窗判定：release（内嵌资源）是 `http://tauri.localhost/`，dev 是 `http://localhost:1421/`。
// 两者都不能带 `#/floating`——那是迷你窗，跑的是另一套组件。
const main = list.find((t) => /^http:\/\/(tauri\.localhost|localhost)(:\d+)?\/$/.test(t.url));
if (!main) throw new Error(`找不到主窗，现有 targets：${list.map((t) => t.url).join(' | ')}`);

const ws = new WebSocket(main.webSocketDebuggerUrl);
let seq = 0;
const pending = new Map();
ws.addEventListener('message', (e) => {
  const m = JSON.parse(e.data);
  if (m.id && pending.has(m.id)) {
    pending.get(m.id)(m);
    pending.delete(m.id);
  }
});
await new Promise((r) => ws.addEventListener('open', r, { once: true }));
const ev = async (expression) => {
  const id = ++seq;
  const r = await new Promise((res) => {
    pending.set(id, res);
    ws.send(
      JSON.stringify({
        id,
        method: 'Runtime.evaluate',
        params: { expression, awaitPromise: true, returnByValue: true },
      }),
    );
  });
  if (r.result?.exceptionDetails) {
    throw new Error(JSON.stringify(r.result.exceptionDetails.exception?.description ?? r.result.exceptionDetails));
  }
  return r.result?.result?.value;
};
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const results = [];
const check = (name, actual, expected) => {
  const ok = typeof expected === 'function' ? expected(actual) : actual === expected;
  results.push([ok ? 'PASS' : 'FAIL', name, JSON.stringify(actual)]);
};

// 刷新一次，清掉上一个会话的 HMR 残留状态。
await ev('location.reload()');
await sleep(1800);

const theme = () => ev('document.documentElement.dataset.theme');
// 不能量 body 的背景：body 是透明的，真正的底色画在外层容器/`body::before` 上，
// 量 `getComputedStyle(document.body).backgroundColor` 恒为 rgba(0,0,0,0)（会假失败）。
// 直接读令牌本身——换主题改的就是这些变量，这才是判据。
const bg = () => ev('getComputedStyle(document.documentElement).getPropertyValue("--bg-0").trim()');

check('冷启动主题是深色', await theme(), 'dark');
const darkBg = await bg();

// 切浅色：点按钮（真事件），等设置写盘回传后再看 DOM。
await ev(`(() => {
  const b = document.querySelector('#btn-theme-light');
  if (!b) throw new Error('找不到 btn-theme-light');
  b.dispatchEvent(new MouseEvent('click', { bubbles: true }));
  return true;
})()`);
await sleep(900);
check('点「浅色」后 data-theme', await theme(), 'light');
const lightBg = await bg();
check('浅色底色与深色不同', lightBg !== darkBg, (v) => v === true);
// 不写死色值：调色板会改，判据是「浅色主题的底色确实亮、深色确实暗」。
const luma = (hex) => {
  const m = /^#?([0-9a-f]{6})$/i.exec(String(hex || '').trim());
  if (!m) return null;
  const n = parseInt(m[1], 16);
  return (((n >> 16) & 255) * 0.2126 + ((n >> 8) & 255) * 0.7152 + (n & 255) * 0.0722);
};
const lightLuma = luma(lightBg);
const darkLuma = luma(darkBg);
check('浅色底色确实偏亮', lightBg, () => lightLuma !== null && lightLuma > 180);
check('深色底色确实偏暗', darkBg, () => darkLuma !== null && darkLuma < 60);

// 跟随系统：本机系统是浅色还是深色都要能落地成两者之一（不是空值）。
await ev(`(() => {
  const b = document.querySelector('#btn-theme-system');
  if (!b) throw new Error('找不到 btn-theme-system');
  b.dispatchEvent(new MouseEvent('click', { bubbles: true }));
  return true;
})()`);
await sleep(900);
check('跟随系统解析成 dark/light', await theme(), (v) => v === 'dark' || v === 'light');

// 持久化：重新读设置，确认落到后端而不是只在内存里。
const saved = await ev('window.__TAURI_INTERNALS__.invoke("get_settings")');
check('设置已落盘（theme=system）', saved?.theme, 'system');

// 水印：先显式打开（不假设磁盘上的现值——旧存档可能是关的，「默认开」由 Rust 单测
// `watermark_defaults_on_and_old_files_keep_it_on` 保证），再验元素行为。
const setWatermark = async (on) => {
  await ev(`(() => {
    const el = document.querySelector('#chk-watermark');
    if (!el) throw new Error('找不到 chk-watermark');
    el.checked = ${on};
    el.dispatchEvent(new Event('change', { bubbles: true }));
    return true;
  })()`);
  await sleep(700);
};
await setWatermark(true);
check('打开开关后 watermark=true', (await ev('window.__TAURI_INTERNALS__.invoke("get_settings")'))?.watermark, true);

// 水印的显示条件必须是「开关开 && 拿到型号」。不能假设启动时未连接——
// 应用会自动重连上次的设备（`lastConnectedMac`），所以这里比对**状态一致性**而不是写死期望值。
const st0 = await ev('window.__TAURI_INTERNALS__.invoke("get_state")');
const hasWm0 = await ev('!!document.querySelector("#model-watermark")');
check(
  `水印显示条件 = 开关 && 有型号（model=${JSON.stringify(st0?.model ?? null)}）`,
  hasWm0,
  st0?.model ? true : false,
);

// 连接耳机 → 水印应显示型号。
const conn = await ev(
  'window.__TAURI_INTERNALS__.invoke("connect_device",{address:"CC:14:BC:1E:96:0E"})',
).catch((e) => ({ error: String(e) }));
check('连接结果', conn?.connected ?? conn, (v) => v === true || typeof v === 'object');
await sleep(700);
const wm = await ev('(() => { const el = document.querySelector("#model-watermark"); return el ? el.innerText.trim() : null; })()');
check('水印显示型号', wm, (v) => typeof v === 'string' && v.includes('W820NB'));
check('水印不可拦截点击', await ev('(() => { const el = document.querySelector("#model-watermark"); return el ? getComputedStyle(el).pointerEvents : null; })()'), 'none');
check('水印不参与选中（select-none）', await ev('(() => { const el = document.querySelector("#model-watermark"); return el ? getComputedStyle(el).userSelect : null; })()'), 'none');

// 关掉水印开关 → 元素消失（设置项真的驱动 UI）。
await setWatermark(false);
check('关掉开关后水印消失', await ev('!!document.querySelector("#model-watermark")'), false);

// 复原：水印开 + 深色，别把用户的机器留在测试状态。
await setWatermark(true);
await ev(`document.querySelector('#btn-theme-dark').dispatchEvent(new MouseEvent('click', { bubbles: true }))`);
await sleep(800);
check('复原为深色', await theme(), 'dark');
check('复原后水印仍在', await ev('!!document.querySelector("#model-watermark")'), true);

for (const [s, n, v] of results) console.log(`${s}  ${n}  ${v}`);
const failed = results.filter((r) => r[0] === 'FAIL').length;
console.log(failed === 0 ? 'ALL PASS' : `${failed} FAILED`);
ws.close();
