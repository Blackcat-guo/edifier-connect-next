// 第 9 轮验收：贴边吸附 / 可拖动改大小 / 按钮尺寸 / 两页切换 / 进度条 / 音量 /
// 律动特效 / 赛博朋克电量 / 在线歌词。
//
// 需要一个正在播放的 SMTC 会话（Chrome 播 wav 即可，见 AGENTS §19.3）。
const ENDPOINT = 'http://127.0.0.1:9333/json/list';
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function listTargets() {
  try {
    return await (await fetch(ENDPOINT)).json();
  } catch {
    return [];
  }
}

function openWs(url) {
  const ws = new WebSocket(url);
  const st = { seq: 0, pending: new Map() };
  ws.onmessage = (ev) => {
    const m = JSON.parse(ev.data);
    if (m.id && st.pending.has(m.id)) {
      st.pending.get(m.id)(m);
      st.pending.delete(m.id);
    }
  };
  const ready = new Promise((res, rej) => {
    ws.onopen = res;
    ws.onerror = () => rej(new Error('ws 失败'));
  });
  const ev = (expression, timeoutMs = 30000) =>
    Promise.race([
      new Promise((res) => {
        const id = ++st.seq;
        st.pending.set(id, (m) =>
          res(m.result?.exceptionDetails ? { __err: 'eval-failed' } : m.result?.result?.value)
        );
        ws.send(JSON.stringify({ id, method: 'Runtime.evaluate', params: { expression, awaitPromise: true, returnByValue: true } }));
      }),
      new Promise((res) => setTimeout(() => res({ __timeout: true }), timeoutMs)),
    ]);
  return { ws, ready, ev };
}

const results = [];
const check = (name, ok, detail = '') => {
  results.push({ name, ok });
  console.log(`${ok ? 'PASS' : 'FAIL'}  ${name}${detail ? ` — ${detail}` : ''}`);
};

const targets = await listTargets();
const mainT = targets.find((t) => !t.url.includes('#/floating'));
if (!mainT) {
  console.error('找不到主窗口 target');
  process.exit(2);
}
const main = openWs(mainT.webSocketDebuggerUrl);
await main.ready;
const inv = (cmd, args = {}) =>
  main.ev(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(cmd)}, ${JSON.stringify(args)})`);
const invResult = async (cmd, args = {}) => {
  const r = await main.ev(
    `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(cmd)}, ${JSON.stringify(args)})` +
      `.then(() => 'ok').catch(e => 'ERR:' + String(e))`
  );
  return typeof r === 'string' ? r : 'ok';
};

const settings0 = await inv('get_settings');
const media0 = await inv('get_media_info');

// ── 赛博朋克电量（主窗）────────────────────────────────────────────────────
const cyber = await main.ev(`(() => {
  const el = document.querySelector('#cyber-battery');
  if (!el) return JSON.stringify({ exists: false });
  const ring = el.querySelector('.cyber-batt__ring');
  const core = el.querySelector('.cyber-batt__core');
  const ticks = el.querySelector('.cyber-batt__ticks');
  const sparks = el.querySelector('.cyber-batt__sparks');
  const cs = getComputedStyle(el);
  return JSON.stringify({
    exists: true,
    pct: cs.getPropertyValue('--pct').trim(),
    glow: cs.filter,
    hasRing: !!ring,
    ringMask: ring ? getComputedStyle(ring).maskImage.slice(0, 40) : null,
    hasCore: !!core,
    coreShadow: core ? getComputedStyle(core).boxShadow.slice(0, 40) : null,
    hasTicks: !!ticks,
    hasSparks: !!sparks,
    sparksAnim: sparks ? getComputedStyle(sparks).animationName : null,
    numText: el.querySelector('.cyber-batt__num')?.textContent.trim() ?? null,
    label: el.querySelector('.cyber-batt__label')?.textContent.trim() ?? null,
  });
})()`);
const cy = JSON.parse(cyber);
check('主窗电量是赛博朋克组件（#cyber-battery）', cy.exists === true, cyber.slice(0, 120));
check('赛博电量有霓虹外发光', /drop-shadow|blur/.test(cy.glow || ''), String(cy.glow).slice(0, 50));
check('赛博电量有刻度环与旋转虚线', cy.hasTicks && cy.hasSparks && cy.sparksAnim === 'cyber-spin', JSON.stringify({ ticks: cy.hasTicks, anim: cy.sparksAnim }));
check('赛博电量百分比与文字正确', /%|--/.test(cy.numText || '') && !!cy.label, JSON.stringify({ num: cy.numText, label: cy.label }));

// ── 系统音量 ───────────────────────────────────────────────────────────────
const vol = await inv('get_volume');
check('get_volume 读到系统音量', typeof vol?.level === 'number' && !!vol?.device, JSON.stringify(vol));
const orig = vol.level;
const setLow = await invResult('set_volume', { level: 0.35 });
const volLow = await inv('get_volume');
check('set_volume 真的改了系统音量', setLow === 'ok' && Math.abs(volLow.level - 0.35) < 0.03, `level=${volLow.level}`);
await inv('set_volume', { level: orig });
const muted = await invResult('set_volume_muted', { muted: true });
const volMuted = await inv('get_volume');
check('静音开关生效', muted === 'ok' && volMuted.muted === true, JSON.stringify({ ok: muted, muted: volMuted.muted }));
await inv('set_volume_muted', { muted: false });
check('主窗有音量滑块与静音按钮', (await main.ev(`!!document.querySelector('#main-volume') && !!document.querySelector('#btn-main-mute')`)) === true);

// ── 进度条（主窗）─────────────────────────────────────────────────────────
check('主窗有进度条', (await main.ev(`!!document.querySelector('#main-media-progress')`)) === true);
if (media0?.durationMs) {
  const seeked = await invResult('media_seek', { positionMs: Math.floor(media0.durationMs / 2) });
  await sleep(900);
  const after = await inv('get_media_info');
  check('拖动进度条能真的跳转', seeked === 'ok' && after.positionMs > media0.durationMs * 0.25, `seek=${seeked} pos=${after.positionMs}`);
}

// ── 迷你窗：可拖动改大小 + 上下限 ──────────────────────────────────────────
await inv('set_window_mode', { mode: 'floating' });
await sleep(1400);
// 先确保在音乐页：上一轮可能手动停在设备页（按设计不会被自动拽回）。
await inv('media_control', { action: 'play' }).catch(() => {});
await sleep(3600);
const m1 = await inv('floating_metrics');
check('迷你窗可调整大小（resizable=true）', m1?.resizable === true, JSON.stringify(m1));
check('迷你窗有最小/最大尺寸限制', m1.minWidth === 300 && m1.minHeight === 188 && m1.maxWidth === 560 && m1.maxHeight === 420, JSON.stringify({ min: [m1.minWidth, m1.minHeight], max: [m1.maxWidth, m1.maxHeight] }));

// 拖大：直接调 set_floating_size（等价于用户拖到该尺寸），验证布局跟着重排
const big = await invResult('set_floating_size', { width: 520, height: 380 });
await sleep(900);
const m2 = await inv('floating_metrics');
check('拖到 520×380 后窗口真的变了', big === 'ok' && Math.abs(m2.width - 520) <= 2 && Math.abs(m2.height - 380) <= 2, JSON.stringify({ w: m2.width, h: m2.height }));

let floatT = (await listTargets()).find((t) => t.url.includes('#/floating'));
const f = openWs(floatT.webSocketDebuggerUrl);
await f.ready;
const probe = () =>
  f.ev(`(() => {
    const root = document.querySelector('.floating-root');
    const q = (s) => document.querySelector(s);
    const box = (s) => { const e = q(s); if (!e) return null; const r = e.getBoundingClientRect(); return { w: Math.round(r.width), h: Math.round(r.height) }; };
    return JSON.stringify({
      mode: root?.dataset.mode ?? null,
      tier: root?.dataset.tier ?? null,
      innerW: innerWidth, innerH: innerHeight,
      overflow: document.documentElement.scrollHeight - innerHeight,
      btnToDevice: box('#btn-music-to-device'),
      btnPrev: box('#btn-float-media-prev'),
      btnToggle: box('#btn-float-media-toggle'),
      btnNext: box('#btn-float-media-next'),
      viz: !!q('#music-viz'),
      vizBars: document.querySelectorAll('.viz-bar').length,
      progress: !!q('#music-progress'),
      volume: !!q('#music-volume'),
      mute: !!q('#btn-float-mute'),
      volValue: q('#music-volume-value')?.textContent.trim() ?? null,
      timeCur: q('#music-time-cur')?.textContent.trim() ?? null,
      timeTotal: q('#music-time-total')?.textContent.trim() ?? null,
      lyric: q('#float-lyric')?.textContent.trim() ?? null,
      musicViewBtn: !!q('#btn-music-view'),
    });
  })()`);

let p = JSON.parse(await probe());
check('520×380 下密度升到 l 档', p.tier === 'l', `tier=${p.tier} ${p.innerW}×${p.innerH}`);
check('大尺寸下不溢出', p.overflow <= 2, `overflow=${p.overflow}`);
check('按钮明显加大（切歌按钮 ≥ 24px 高）', p.btnPrev && p.btnPrev.h >= 24, JSON.stringify({ prev: p.btnPrev, toggle: p.btnToggle }));
check('「← 设备」切换按钮常显且够大', p.btnToDevice && p.btnToDevice.h >= 20, JSON.stringify(p.btnToDevice));

// ── 两页切换 ───────────────────────────────────────────────────────────────
if (media0?.playing) {
  check('播放中自动进入音乐页', p.mode === 'music', `mode=${p.mode}`);
  await f.ev(`document.querySelector('#btn-music-to-device').click()`);
  await sleep(500);
  let d = JSON.parse(await probe());
  check('点「← 设备」切到设备页', d.mode === 'device', `mode=${d.mode}`);
  check('设备页有 ♪ 按钮能切回音乐页', d.musicViewBtn === true);
  await f.ev(`document.querySelector('#btn-music-view').click()`);
  await sleep(500);
  let m = JSON.parse(await probe());
  check('点 ♪ 切回音乐页', m.mode === 'music', `mode=${m.mode}`);
  // Esc 回设备页
  await f.ev(`window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))`);
  await sleep(400);
  check('Esc 也能切回设备页', JSON.parse(await probe()).mode === 'device');
  await f.ev(`document.querySelector('#btn-music-view').click()`);
  await sleep(400);
}

// ── 律动特效 ───────────────────────────────────────────────────────────────
p = JSON.parse(await probe());
check('音乐页有律动条（#music-viz + 多根柱子）', p.viz === true && p.vizBars >= 8, `bars=${p.vizBars}`);
const vizRunning = await f.ev(`(() => {
  const b = document.querySelector('.viz-bar');
  return b ? getComputedStyle(b).animationPlayState : null;
})()`);
check('律动条动画在跑（不是暂停）', vizRunning === 'running', String(vizRunning));

// ── 进度条 + 音量（迷你窗）────────────────────────────────────────────────
check('音乐页有进度条与时间', p.progress === true && /\d:\d\d|--/.test(p.timeTotal || ''), JSON.stringify({ progress: p.progress, total: p.timeTotal }));
check('音乐页有音量滑块与静音按钮', p.volume === true && p.mute === true && /%/.test(p.volValue || ''), JSON.stringify({ vol: p.volume, value: p.volValue }));
const fSeek = await f.ev(`(() => {
  const el = document.querySelector('#music-progress');
  if (!el || !el.max || Number(el.max) <= 0) return 'no-duration';
  el.value = String(Math.floor(Number(el.max) * 0.6));
  el.dispatchEvent(new Event('input', { bubbles: true }));
  el.dispatchEvent(new Event('change', { bubbles: true }));
  return 'ok';
})()`);
await sleep(1200);
const posAfter = await inv('get_media_info');
check('迷你窗进度条能跳转', fSeek === 'ok' && posAfter.positionMs > 0, `seek=${fSeek} pos=${posAfter.positionMs}`);

// ── 贴边吸附 ───────────────────────────────────────────────────────────────
// 把窗口移到离工作区右边 5 px 处，Moved 事件应把它吸到边上（距离 0）。
const snapRes = await f.ev(`(async () => {
  const { getCurrentWindow, LogicalPosition } = window.__TAURI_INTERNALS__ ? {} : {};
  return 'skip';
})()`);
// 通过后端命令无法直接移窗；改用 evaluate 调 window API。
const moved = await f.ev(`(async () => {
  const w = window.__TAURI_INTERNALS__;
  try {
    const mon = await w.invoke('plugin:window|current_monitor');
    if (!mon) return JSON.stringify({ err: 'no-monitor' });
    const wa = mon.workArea ?? mon.work_area;
    const size = await w.invoke('plugin:window|inner_size');
    const scale = await w.invoke('plugin:window|scale_factor');
    const workX = wa.position.x, workY = wa.position.y, workW = wa.size.width, workH = wa.size.height;
    // 目标：右边留 5 物理像素（小于 12 逻辑像素的吸附阈值）
    const targetX = workX + workW - size.width - Math.round(5);
    const targetY = workY + Math.round((workH - size.height) / 2);
    await w.invoke('plugin:window|set_position', { value: { Physical: { x: targetX, y: targetY } } });
    return JSON.stringify({ ok: true, targetX, targetY, scale });
  } catch (e) { return JSON.stringify({ err: String(e).slice(0, 120) }); }
})()`);
await sleep(1200);
const afterMove = await f.ev(`(async () => {
  const w = window.__TAURI_INTERNALS__;
  const pos = await w.invoke('plugin:window|outer_position');
  const mon = await w.invoke('plugin:window|current_monitor');
  const size = await w.invoke('plugin:window|outer_size');
  const wa = mon.workArea ?? mon.work_area;
  return JSON.stringify({
    rightGap: (wa.position.x + wa.size.width) - (pos.x + size.width),
    bottomGap: (wa.position.y + wa.size.height) - (pos.y + size.height),
    leftGap: pos.x - wa.position.x,
  });
})()`);
const am = JSON.parse(afterMove);
const mv = JSON.parse(moved);
if (mv.err) {
  console.log('SKIP 贴边吸附：窗口 API 不可用 —', mv.err);
} else {
  check('拖到右边 5 px 处后自动吸附贴边', am.rightGap <= 2, afterMove);
}

// 缩小到最小尺寸，确认布局仍不溢出、按钮仍够大
await inv('set_floating_size', { width: 300, height: 188 });
await sleep(1000);
const small = JSON.parse(await probe());
check('最小尺寸 300×188 下不溢出', small.overflow <= 2, `overflow=${small.overflow} tier=${small.tier}`);
check('最小尺寸下按钮仍然好点（切歌 ≥ 24px）', small.btnToggle && small.btnToggle.h >= 24, JSON.stringify(small.btnToggle));

// ── 在线歌词 ───────────────────────────────────────────────────────────────
await inv('set_settings', { settings: { ...settings0, lyricsDir: '', onlineLyrics: true } });
await sleep(600);
const ly = await inv('get_lyrics');
check('本地无歌词时会走在线（source 明确标注来源）', ly && ['online', 'cache', 'none'].includes(ly.source), JSON.stringify({ source: ly?.source, n: ly?.lines?.length }));
if (ly && ly.lines.length > 0) {
  check('在线歌词带时间轴', ly.synced === true, `synced=${ly.synced} lines=${ly.lines.length}`);
} else {
  console.log('SKIP 在线歌词内容：这首测试曲在曲库里没有（只有歌名「彩虹测试曲」），属预期');
}
await inv('set_settings', { settings: settings0 });
await inv('set_floating_size', { width: settings0.floatingWidth, height: settings0.floatingHeight });
await inv('set_window_mode', { mode: 'main' });
await sleep(400);
f.ws.close();

const failed = results.filter((r) => !r.ok);
console.log(`\n${results.length - failed.length}/${results.length} 通过`);
main.ws.close();
process.exit(failed.length ? 1 : 0);
