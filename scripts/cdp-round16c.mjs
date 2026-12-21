// 空闲回收的真实验收：把回收时间设成 1 分钟，两窗隐藏后等后台泵真的销毁 webview，
// 再用托盘同一路径（set_window_mode）把它重建回来。
// 全程约 70 s；结束时还原设置。
const ENDPOINT = 'http://127.0.0.1:9333/json/list';
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function listTargets() {
  try {
    return await (await fetch(ENDPOINT)).json();
  } catch {
    return [];
  }
}

async function mainWs() {
  const targets = await listTargets();
  const t = targets.find((x) => !x.url.includes('#/floating'));
  if (!t) return null;
  const ws = new WebSocket(t.webSocketDebuggerUrl);
  const st = { seq: 0, pending: new Map() };
  ws.onmessage = (ev) => {
    const m = JSON.parse(ev.data);
    if (m.id && st.pending.has(m.id)) {
      st.pending.get(m.id)(m);
      st.pending.delete(m.id);
    }
  };
  await new Promise((res, rej) => {
    ws.onopen = res;
    ws.onerror = () => rej(new Error('ws 失败'));
  });
  const ev = (expression, timeoutMs = 30000) =>
    Promise.race([
      new Promise((res) => {
        const id = ++st.seq;
        st.pending.set(id, (m) => res(m.result?.exceptionDetails ? { __err: 'eval-failed' } : m.result?.result?.value));
        ws.send(JSON.stringify({ id, method: 'Runtime.evaluate', params: { expression, awaitPromise: true, returnByValue: true } }));
      }),
      new Promise((res) => setTimeout(() => res({ __timeout: true }), timeoutMs)),
    ]);
  return { ws, ev };
}

const results = [];
const check = (name, ok, detail = '') => {
  results.push({ name, ok });
  console.log(`${ok ? 'PASS' : 'FAIL'}  ${name}${detail ? ` — ${detail}` : ''}`);
};

let m = await mainWs();
if (!m) {
  console.error('找不到主窗口 target');
  process.exit(2);
}
const inv = (cmd, args = {}) =>
  m.ev(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(cmd)}, ${JSON.stringify(args)})`);

const settings0 = await inv('get_settings');
check('起始两窗都在', (await listTargets()).length >= 2, `targets=${(await listTargets()).length}`);

// 1 分钟回收
await inv('set_settings', { settings: { ...settings0, idleReclaimMinutes: 1 } });
// 两个窗口都隐藏：直接用窗口 API（capabilities 里已允许 allow-hide）。
await m.ev(
  "(async () => {" +
    " const w = window.__TAURI_INTERNALS__;" +
    " await w.invoke('plugin:window|hide', { label: 'main' }).catch(() => {});" +
    " await w.invoke('plugin:window|hide', { label: 'floating' }).catch(() => {});" +
    " return true;" +
    "})()"
);
await sleep(1200);
const hiddenTargets = await listTargets();
// 窗口 hide 后 target 仍在（webview 还在，只是不可见）——这正是回收前应有的状态。
check('隐藏后 webview 仍在（还没到回收时间）', hiddenTargets.length >= 1, `targets=${hiddenTargets.length}`);

console.log('等待后台泵到点回收（约 65 s）…');
let reclaimed = false;
for (let i = 0; i < 40; i++) {
  await sleep(2000);
  const t = await listTargets();
  if (t.length === 0) {
    reclaimed = true;
    console.log(`  到点：webview 已销毁（第 ${(i + 1) * 2} s 检测到 targets=0）`);
    break;
  }
}
check('两窗隐藏超时后 webview 被销毁', reclaimed, reclaimed ? 'targets=0' : `targets=${(await listTargets()).length}`);

if (reclaimed) {
  // 通过快捷键/托盘的同一路径把主窗叫回来：set_window_mode 会触发重建。
  // 这时已经没有可用的 CDP 连接，只能重新拉 target 列表等它出现。
  const t2 = (await listTargets())[0];
  if (t2) {
    // 竟然还有 target：直接用（理论上不会走到这里）。
    console.log('  仍有 target，直接复用');
  }
  // 用托盘「显示主窗口」等价路径：调用 hide_window 的反面不可用，这里改用重新打开 exe
  // 会触发单实例守卫的 focus.req → 第一个实例把主窗建回来。这正是「快速打开」要验的路径。
  const { spawn } = await import('node:child_process');
  const exe = process.env.EDIFIER_EXE;
  if (exe) {
    spawn(exe, [], { detached: true, stdio: 'ignore' }).unref();
    console.log('  已用第二个实例触发 focus.req（单实例守卫）');
    let back = false;
    for (let i = 0; i < 20; i++) {
      await sleep(1000);
      const t = await listTargets();
      if (t.length > 0) {
        back = true;
        console.log(`  窗口已重建（第 ${i + 1} s，targets=${t.length}）`);
        break;
      }
    }
    check('触发后窗口被重建并可再次连上 CDP', back, back ? 'targets>0' : 'targets=0');
  } else {
    console.log('SKIP 重建：未提供 EDIFIER_EXE 环境变量');
  }
}

// 还原设置（若窗口还在）
m = await mainWs();
if (m) {
  await m.ev(`window.__TAURI_INTERNALS__.invoke('set_settings', { settings: ${JSON.stringify(settings0)} })`);
  m.ws.close();
}

const failed = results.filter((r) => !r.ok);
console.log(`\n${results.length - failed.length}/${results.length} 通过`);
process.exit(failed.length ? 1 : 0);
