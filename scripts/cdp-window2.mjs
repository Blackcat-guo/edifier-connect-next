// 验证：悬浮窗（迷你模式）定位留白 + 最小化/还原 + 关闭收进托盘后进程仍活。
const list = await (await fetch('http://127.0.0.1:9333/json/list')).json();
const main = list.find((t) => /tauri\.localhost\/$/.test(t.url));
if (!main) throw new Error('找不到主窗：' + JSON.stringify(list.map((t) => t.url)));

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

const send = (method, params) =>
  new Promise((res) => {
    const id = ++seq;
    pending.set(id, res);
    ws.send(JSON.stringify({ id, method, params }));
  });
const ev = async (expression) => {
  const r = await send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true });
  if (r.result?.exceptionDetails) return 'EXC ' + r.result.exceptionDetails.text;
  return r.result?.result?.value;
};

const ok = (label, v) => console.log(label, JSON.stringify(v));

// —— 1) 悬浮窗定位
ok('[floating 显示]', await ev(`window.__TAURI_INTERNALS__.invoke('toggle_floating')`));
await new Promise((r) => setTimeout(r, 900));
ok('[floating 位置]', await ev(`window.__TAURI_INTERNALS__.invoke('plugin:window|outer_position', {label:'floating'})`));
ok('[floating 尺寸]', await ev(`window.__TAURI_INTERNALS__.invoke('plugin:window|outer_size', {label:'floating'})`));
ok('[floating 可见]', await ev(`window.__TAURI_INTERNALS__.invoke('plugin:window|is_visible', {label:'floating'})`));
ok('[屏幕尺寸]', await ev(`window.__TAURI_INTERNALS__.invoke('plugin:window|current_monitor')`));
ok('[工作区]', await ev(`window.__TAURI_INTERNALS__.invoke('plugin:window|available_monitors')`));

// —— 2) 最小化 / 还原（上次复现有 600ms 不够的问题，这次等 1.5s）
ok('[最小化前]', await ev(`window.__TAURI_INTERNALS__.invoke('plugin:window|is_minimized', {label:'main'})`));
ok('[点最小化]', await ev(`(() => { const b=document.querySelector('[aria-label="最小化"]'); b.dispatchEvent(new MouseEvent('click',{bubbles:true,cancelable:true,view:window})); return 'clicked'; })()`));
await new Promise((r) => setTimeout(r, 1500));
ok('[最小化后]', await ev(`window.__TAURI_INTERNALS__.invoke('plugin:window|is_minimized', {label:'main'})`));
ok('[调 unminimize]', await ev(`window.__TAURI_INTERNALS__.invoke('plugin:window|unminimize', {label:'main'})`));
await new Promise((r) => setTimeout(r, 1500));
ok('[还原后]', await ev(`JSON.stringify({min: await window.__TAURI_INTERNALS__.invoke('plugin:window|is_minimized',{label:'main'}), vis: await window.__TAURI_INTERNALS__.invoke('plugin:window|is_visible',{label:'main'})})`));

// —— 3) 关闭主窗 → 应收进托盘（窗口隐藏、进程存活、有 notice 文案）
ok('[点关闭]', await ev(`(() => { const b=document.querySelector('[aria-label="关闭"]'); b.dispatchEvent(new MouseEvent('click',{bubbles:true,cancelable:true,view:window})); return 'clicked'; })()`));
await new Promise((r) => setTimeout(r, 1200));
ok('[关闭后可见]', await ev(`window.__TAURI_INTERNALS__.invoke('plugin:window|is_visible', {label:'main'})`));
ok('[notice]', await ev(`(document.body.innerText.match(/托盘[^\\n]*/) || ['(无)'])[0]`));
ws.close();
