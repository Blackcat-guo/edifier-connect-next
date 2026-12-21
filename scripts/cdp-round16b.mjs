// 第 7 轮歌词验收（含位置外推）：真实 SMTC 媒体 + 真实 .lrc 文件。
// 需要一个正在播放、且标题可读的媒体会话（scripts/play.html 起 Chrome 即可）。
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
const media = await inv('get_media_info');
if (!media?.title) {
  console.log('SKIP 歌词验收：当前没有播放中的媒体（先跑 scripts/play.html）');
  main.ws.close();
  process.exit(0);
}
check('SMTC 位置带外推锚点 capturedAtMs', typeof media.capturedAtMs === 'number' && media.capturedAtMs > 0, String(media.capturedAtMs));

// 造一份 6 秒 4 句的歌词，正好覆盖测试用音频的时长。
const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'edifier-lrc-'));
const safe = String(media.title).replace(/[\\/:*?"<>|]/g, '_');
const lines = ['第一句歌词', '第二句歌词', '第三句歌词', '第四句歌词'];
const lrc = lines.map((t, i) => `[00:0${i}.00]${t}`).join('\n') + '\n';
fs.writeFileSync(path.join(dir, `${safe}.lrc`), lrc, 'utf8');

const saved = await invResult('set_settings', { settings: { ...settings0, lyricsDir: dir } });
check('歌词目录能保存', saved === 'ok', saved.slice(0, 80));
await main.ev(`(() => {
  const el = document.querySelector('#inp-lyrics-dir');
  if (!el) return false;
  el.value = ${JSON.stringify(dir)};
  el.dispatchEvent(new Event('change', { bubbles: true }));
  return true;
})()`);
await sleep(1500);

const got = await inv('get_lyrics');
check('get_lyrics 命中刚写的文件', !!got?.path && got.lines.length === 4, JSON.stringify({ path: !!got?.path, n: got?.lines?.length, synced: got?.synced }));
check('解析结果标记为有时间轴', got?.synced === true, String(got?.synced));
check('行时间正确', got?.lines?.[3]?.atMs === 3000, JSON.stringify(got?.lines?.map((l) => l.atMs)));

// 悬浮窗：歌词行应随播放位置变化（6 秒循环音频，观察 8 秒内至少出现 2 种不同句子）
targets = await listTargets();
const floatT = targets.find((t) => t.url.includes('#/floating'));
if (!floatT) {
  console.log('SKIP 悬浮窗：没有 floating target');
} else {
  const f = openWs(floatT.webSocketDebuggerUrl);
  await f.ready;
  await inv('set_window_mode', { mode: 'floating' });
  await sleep(1500);
  const seen = new Set();
  for (let i = 0; i < 16; i++) {
    const text = await f.ev(`(() => { const el = document.querySelector('#float-lyric'); return el ? el.textContent.trim() : null; })()`);
    if (text) seen.add(text);
    await sleep(500);
  }
  check('悬浮窗显示歌词行', seen.size > 0, JSON.stringify([...seen]));
  check('歌词行随播放推进而切换（外推生效）', seen.size >= 2, `观察到 ${seen.size} 种：${JSON.stringify([...seen])}`);
  const overflow = await f.ev(`document.documentElement.scrollHeight - innerHeight`);
  check('有歌词时悬浮窗不溢出', typeof overflow === 'number' && overflow <= 2, String(overflow));

  // 清空目录后歌词行应消失
  await main.ev(`window.__TAURI_INTERNALS__.invoke('set_settings', { settings: ${JSON.stringify({ ...settings0, lyricsDir: '' })} })`);
  await main.ev(`(() => { const el = document.querySelector('#inp-lyrics-dir'); if (el) { el.value = ''; el.dispatchEvent(new Event('change', { bubbles: true })); } return true; })()`);
  await sleep(5000);
  const gone = await f.ev(`document.querySelector('#float-lyric') ? 'still-there' : 'gone'`);
  check('清空歌词目录后不显示歌词行', gone === 'gone', String(gone));
  await inv('set_window_mode', { mode: 'main' });
  await sleep(400);
  f.ws.close();
}

// 纯文本歌词：没有时间戳时标 synced=false，界面不该按时间切句
const plainDir = fs.mkdtempSync(path.join(os.tmpdir(), 'edifier-lrc-plain-'));
fs.writeFileSync(path.join(plainDir, `${safe}.lrc`), '第一行\n[Verse]\n第二行\n', 'utf8');
await inv('set_settings', { settings: { ...settings0, lyricsDir: plainDir } });
await main.ev(`(() => { const el = document.querySelector('#inp-lyrics-dir'); if (el) { el.value = ${JSON.stringify(plainDir)}; el.dispatchEvent(new Event('change', { bubbles: true })); } return true; })()`);
await sleep(1500);
const plain = await inv('get_lyrics');
check('纯文本歌词标 synced=false', plain?.synced === false && plain?.lines?.length === 3, JSON.stringify({ synced: plain?.synced, n: plain?.lines?.length }));

await inv('set_settings', { settings: settings0 });
fs.rmSync(dir, { recursive: true, force: true });
fs.rmSync(plainDir, { recursive: true, force: true });

const failed = results.filter((r) => !r.ok);
console.log(`\n${results.length - failed.length}/${results.length} 通过`);
main.ws.close();
process.exit(failed.length ? 1 : 0);
