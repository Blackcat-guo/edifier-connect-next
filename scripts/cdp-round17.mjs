// 第 8 轮验收（2026-12-21 用户）：迷你窗音乐模式 + 歌词上下翻页 + 播放器识别/指定。
//
// 前置：有一个正在播放、标题可读的 SMTC 会话（scripts/play.html 用 Chrome 播 wav）。
// 没在播放时脚本会 SKIP 并退出 0 —— 音乐模式的触发条件本身就是「正在播放」。
const ENDPOINT = 'http://127.0.0.1:9333/json/list';
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const fs = await import('node:fs');
const os = await import('node:os');
const path = await import('node:path');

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
  // 页面里把 Promise 拒绝折成字符串，外层就能直接断言。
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

let targets = await listTargets();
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
if (!media0?.available || !media0?.playing) {
  console.log('SKIP 第 8 轮音乐模式验收：当前没有正在播放的媒体（先跑 Chrome play.html）');
  main.ws.close();
  process.exit(0);
}

// ── 准备歌词：6 句按曲目时长铺开（短测试音频 1 s 一句，真实歌曲 20 s+ 一句）──
const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'edifier-lrc8-'));
const safe = String(media0.title).replace(/[\\/:*?"<>|]/g, '_');
const LINES = ['第一句歌词', '第二句歌词', '第三句歌词', '第四句歌词', '第五句歌词', '第六句歌词'];
const dur = Number(media0.durationMs) || 6000;
const stepMs = Math.max(1000, Math.min(20000, Math.floor(dur / 8)));
const stamp = (ms) => {
  const m = Math.floor(ms / 60000);
  const s = Math.floor((ms % 60000) / 1000);
  const cs = Math.floor((ms % 1000) / 10);
  return `[${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}.${String(cs).padStart(2, '0')}]`;
};
fs.writeFileSync(
  path.join(dir, `${safe}.lrc`),
  LINES.map((t, i) => `${stamp(i * stepMs)}${t}`).join('\n') + '\n',
  'utf8'
);
const savedDir = await invResult('set_settings', { settings: { ...settings0, lyricsDir: dir, musicModeAuto: true } });
check('歌词目录与音乐模式设置已保存', savedDir === 'ok', savedDir.slice(0, 80));

// ── 播放器识别 ────────────────────────────────────────────────────────────
const sessions = await inv('list_media_sessions');
check('list_media_sessions 识别到正在用的播放器', Array.isArray(sessions) && sessions.length >= 1, JSON.stringify(sessions).slice(0, 200));
const me = sessions.find((s) => s.isCurrent) || sessions[0];
check('识别出的播放器有可读名字（不是一串裸 AUMID）', !!me && !!me.label && !me.label.includes('…'), String(me?.label));
check('识别出的播放器正在播放', !!me?.playing, String(me?.playing));

// 指定播放器 → 仍然监控它；指定一个不存在的 → 回落当前会话（不能变成"永远没媒体"）
const r1 = await invResult('set_settings', { settings: { ...settings0, lyricsDir: dir, preferredPlayer: me.sourceApp } });
const m1 = await inv('get_media_info');
check('指定播放器后仍能读到该会话', r1 === 'ok' && m1.available && m1.sourceApp === me.sourceApp, JSON.stringify({ ok: r1 === 'ok', src: m1.sourceApp === me.sourceApp }));
const r2 = await invResult('set_settings', { settings: { ...settings0, lyricsDir: dir, preferredPlayer: 'NoSuchPlayer.exe' } });
const m2 = await inv('get_media_info');
check('指定了不存在的播放器时回落到当前会话', r2 === 'ok' && m2.available && m2.playing, JSON.stringify({ ok: r2 === 'ok', available: m2.available, playing: m2.playing }));
// 恢复「自动」
await inv('set_settings', { settings: { ...settings0, lyricsDir: dir } });
await main.ev(`(() => { const el = document.querySelector('#inp-lyrics-dir'); if (el) { el.value = ${JSON.stringify(dir)}; el.dispatchEvent(new Event('change', { bubbles: true })); } return true; })()`);
await sleep(900);

// ── 主窗设置界面 ─────────────────────────────────────────────────────────
const uiMain = await main.ev(`(() => {
  const sel = document.querySelector('#sel-preferred-player');
  return JSON.stringify({
    sel: !!sel,
    options: sel ? [...sel.options].map(o => o.textContent.trim()) : [],
    scan: !!document.querySelector('#btn-scan-players'),
    minus: !!document.querySelector('#btn-lyric-offset-minus'),
    plus: !!document.querySelector('#btn-lyric-offset-plus'),
    reset: !!document.querySelector('#btn-lyric-offset-reset'),
    chk: !!document.querySelector('#chk-music-mode'),
  });
})()`);
const u = JSON.parse(uiMain);
check('主窗有播放器下拉与「重新检测」', u.sel && u.scan, JSON.stringify({ sel: u.sel, scan: u.scan }));
check('播放器下拉含「自动」与检测到的播放器名', u.options[0]?.includes('自动') && u.options.some((o) => o.includes('Chrome')), JSON.stringify(u.options));
check('主窗有歌词偏移 −0.5s / +0.5s / 归零 与音乐模式开关', u.minus && u.plus && u.reset && u.chk);

// 歌词偏移：点 +0.5s（界面里叫 +0.5s 的那个其实是把 offset 减 500 → 歌词提前）
await main.ev(`document.querySelector('#btn-lyric-offset-plus').click()`);
await sleep(700);
const off1 = (await inv('get_settings')).lyricOffsetMs;
check('点「+0.5s」把歌词偏移改成 -500 ms', off1 === -500, String(off1));
await main.ev(`document.querySelector('#btn-lyric-offset-reset').click()`);
await sleep(700);
check('点「归零」把偏移清回 0', (await inv('get_settings')).lyricOffsetMs === 0, String((await inv('get_settings')).lyricOffsetMs));

// ── 迷你窗：音乐模式自动进入 ─────────────────────────────────────────────
await inv('set_window_mode', { mode: 'floating' });
await sleep(1600);
targets = await listTargets();
const floatT = targets.find((t) => t.url.includes('#/floating'));
if (!floatT) {
  console.log('SKIP 迷你窗断言：没有 floating target');
} else {
  const f = openWs(floatT.webSocketDebuggerUrl);
  await f.ready;
  const probe = () =>
    f.ev(`(() => {
      const root = document.querySelector('.floating-root');
      const ring = document.querySelector('#music-battery');
      const ly = document.querySelector('#float-lyric');
      const lines = [...document.querySelectorAll('.music-line')].map(e => e.textContent.trim());
      const btn = (id) => { const b = document.querySelector(id); return b ? { disabled: b.disabled } : null; };
      const r = ring ? ring.getBoundingClientRect() : null;
      return JSON.stringify({
        mode: root?.dataset.mode ?? null,
        tier: root?.dataset.tier ?? null,
        ring: r ? { w: Math.round(r.width), h: Math.round(r.height), right: Math.round(innerWidth - r.right), top: Math.round(r.top) } : null,
        lyric: ly ? ly.textContent.trim() : null,
        lines,
        back: !!document.querySelector('#btn-lyric-back'),
        pager: !!document.querySelector('#btn-lyric-prev') && !!document.querySelector('#btn-lyric-next'),
        noLyric: !!document.querySelector('#music-no-lyric'),
        controls: { prev: btn('#btn-float-media-prev'), toggle: btn('#btn-float-media-toggle'), next: btn('#btn-float-media-next') },
        overflow: document.documentElement.scrollHeight - innerHeight,
        innerW: innerWidth, innerH: innerHeight,
      });
    })()`);

  let p = JSON.parse(await probe());
  check('播放中自动进入音乐模式（data-mode=music）', p.mode === 'music', `mode=${p.mode} tier=${p.tier} ${p.innerW}×${p.innerH}`);
  check('右上角只有一个很小的圆环电量', !!p.ring && p.ring.w <= 32 && p.ring.right <= 24 && p.ring.top <= 16, JSON.stringify(p.ring));
  check('歌词区显示当前歌词行', LINES.includes(p.lyric), `"${p.lyric}"`);
  // 第一句没有「上一句」，所以首尾露 2 行、中间露 3 行。
  check('歌词区露当前句与上下相邻句', p.lines.length >= 2 && p.lines.length <= 3, JSON.stringify(p.lines));
  check('有上下翻页按钮', p.pager);
  check('音乐模式下不溢出', p.overflow <= 2, `overflow=${p.overflow}`);
  check(
    '底部有上一首/播放暂停/下一首',
    !!p.controls.prev && !!p.controls.toggle && !!p.controls.next,
    JSON.stringify(p.controls)
  );

  // 翻下一句
  const before = p.lyric;
  await f.ev(`document.querySelector('#btn-lyric-next').click()`);
  await sleep(350);
  let q = JSON.parse(await probe());
  check('点 ▼ 翻到下一句（焦点行变化）', q.lyric !== before && LINES.includes(q.lyric), `${before} -> ${q.lyric}`);
  check('翻页后出现「回到当前」', q.back === true);
  check('翻页时歌词仍在三行内', q.lines.length >= 2 && q.lines.length <= 3, JSON.stringify(q.lines));

  // 点「回到当前」
  await f.ev(`document.querySelector('#btn-lyric-back').click()`);
  await sleep(350);
  let r = JSON.parse(await probe());
  check('点「回到当前」后回到跟随播放', r.back === false && LINES.includes(r.lyric), `"${r.lyric}"`);

  // 键盘 ↓ 翻页，↑ 翻回
  await f.ev(`window.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true }))`);
  await sleep(350);
  let k1 = JSON.parse(await probe());
  check('按 ↓ 也能翻到下一句', k1.lyric !== r.lyric, `${r.lyric} -> ${k1.lyric}`);
  await f.ev(`window.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowUp', bubbles: true }))`);
  await sleep(350);
  let k2 = JSON.parse(await probe());
  // 不能断言「等于最初那一句」：歌词随播放前进，↑ 回到的是**当前**那一句。
  // 正确的判据是「相对 k1 往回走了」——即不等于 k1，且仍是有效歌词行。
  check('按 ↑ 往回翻一句', k2.lyric !== k1.lyric && LINES.includes(k2.lyric), `${k1.lyric} -> ${k2.lyric}`);

  // 滚轮向下翻页
  await f.ev(`(() => { const el = document.querySelector('#music-lyrics'); el.dispatchEvent(new WheelEvent('wheel', { deltaY: 120, bubbles: true, cancelable: true })); return true; })()`);
  await sleep(350);
  let w1 = JSON.parse(await probe());
  check('滚轮向下也能翻页', w1.lyric !== r.lyric, `${r.lyric} -> ${w1.lyric}`);
  await f.ev(`document.querySelector('#btn-lyric-back').click()`);
  await sleep(300);

  // 手动回设备界面
  await f.ev(`document.querySelector('#btn-music-to-device').click()`);
  await sleep(400);
  let d = JSON.parse(await probe());
  check('点「设备」回到耳机控制界面', d.mode === 'device', `mode=${d.mode}`);
  check('设备界面原有档位按钮仍在', (await f.ev(`document.querySelectorAll('.pill.active, .pill').length`)) > 0);

  // 暂停 → 自动退出音乐模式；恢复播放 → 又自动进入
  await inv('media_control', { action: 'pause' });
  await sleep(1200);
  let pz = JSON.parse(await probe());
  check('暂停播放后留在/回到设备界面', pz.mode === 'device', `mode=${pz.mode}`);
  // 先手动切回音乐页再恢复播放：这样断言的是「播放状态变化会重置手动视图」，
  // 而不是「手动停在设备页时会不会被自动拽回去」（后者按设计不该发生）。
  await f.ev(`(() => { const b = document.querySelector('#btn-music-view'); if (b) b.click(); return !!b; })()`);
  await sleep(300);
  await inv('media_control', { action: 'toggle' });
  await sleep(3800); // 等前端 3 s 的媒体轮询拿到「正在播放」
  let rs = JSON.parse(await probe());
  check('恢复播放后自动回到音乐模式', rs.mode === 'music', `mode=${rs.mode} lyric="${rs.lyric}"`);

  // 没有歌词时：显示歌名，不假装有词
  await inv('set_settings', { settings: { ...settings0, lyricsDir: '' } });
  await sleep(1600);
  let nl = JSON.parse(await probe());
  check('没有歌词时显示歌名（不显示假歌词）', nl.noLyric === true && nl.lyric === null, JSON.stringify({ noLyric: nl.noLyric, lyric: nl.lyric }));
  check('无歌词时也不溢出', nl.overflow <= 2, `overflow=${nl.overflow}`);

  // 关掉「自动进入音乐模式」→ 停在设备界面
  await inv('set_settings', { settings: { ...settings0, lyricsDir: dir, musicModeAuto: false } });
  await sleep(1600);
  let off = JSON.parse(await probe());
  check('关闭自动音乐模式后停在设备界面', off.mode === 'device', `mode=${off.mode}`);
  await inv('set_settings', { settings: { ...settings0, lyricsDir: dir, musicModeAuto: true } });
  await sleep(1200);

  await inv('set_window_mode', { mode: 'main' });
  await sleep(400);
  f.ws.close();
}

await inv('set_settings', { settings: settings0 });
fs.rmSync(dir, { recursive: true, force: true });

const failed = results.filter((r) => !r.ok);
console.log(`\n${results.length - failed.length}/${results.length} 通过`);
main.ws.close();
process.exit(failed.length ? 1 : 0);
