// 基本窗口功能 + 主题滚动条 + 托盘前置条件的运行时验证（只读 + 窗口操作，不改设备状态）。
const list = await (await fetch('http://127.0.0.1:9333/json/list')).json();
const main = list.find((t) => t.url === 'http://tauri.localhost/' || /tauri\.localhost\/$/.test(t.url));
if (!main) throw new Error('找不到主窗 target：' + JSON.stringify(list.map((t) => t.url)));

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
  if (r.result?.exceptionDetails) return 'EXC ' + JSON.stringify(r.result.exceptionDetails.text);
  return r.result?.result?.value;
};

const inv = (cmd, args = {}) =>
  ev(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(cmd)}, ${JSON.stringify(args)})`);

console.log('[1 DOM]', await ev(`JSON.stringify({
  min: !!document.querySelector('[aria-label="最小化"]'),
  maxAny: !!document.querySelector('[aria-label="最大化"]') || !!document.querySelector('[aria-label="还原"]'),
  close: !!document.querySelector('[aria-label="关闭"]'),
  dragRegions: document.querySelectorAll('[data-tauri-drag-region]').length,
  scrollbarRule: [...document.styleSheets].flatMap((s) => { try { return [...s.cssRules]; } catch { return []; } })
    .some((r) => r.selectorText === '::-webkit-scrollbar'),
  winBtnRules: [...document.styleSheets].flatMap((s) => { try { return [...s.cssRules]; } catch { return []; } })
    .some((r) => r.selectorText === '.winbtn')
})`));

console.log('[2 初始]', await ev(`JSON.stringify({
  max: await window.__TAURI_INTERNALS__.invoke('plugin:window|is_maximized', {label:'main'}),
  min: await window.__TAURI_INTERNALS__.invoke('plugin:window|is_minimized', {label:'main'}),
  visible: await window.__TAURI_INTERNALS__.invoke('plugin:window|is_visible', {label:'main'})
})`.replace('JSON.stringify({', 'JSON.stringify({')));

const click = (sel) =>
  ev(`(() => { const b = document.querySelector('${sel}'); if (!b) return 'missing';
    b.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true, view: window })); return 'clicked'; })()`);

console.log('[3 点最大化]', await click('[aria-label="最大化"]'));
await new Promise((r) => setTimeout(r, 900));
console.log('[3 后]', await ev(`JSON.stringify({
  max: await window.__TAURI_INTERNALS__.invoke('plugin:window|is_maximized', {label:'main'}),
  label: (document.querySelector('[aria-label="还原"]') ? '还原' : '最大化')
})`));

console.log('[4 点还原]', await click('[aria-label="还原"]'));
await new Promise((r) => setTimeout(r, 900));
console.log('[4 后]', await inv('plugin:window|is_maximized', { label: 'main' }));

console.log('[5 点最小化]', await click('[aria-label="最小化"]'));
await new Promise((r) => setTimeout(r, 900));
console.log('[5 后]', await inv('plugin:window|is_minimized', { label: 'main' }));
await inv('plugin:window|unminimize', { label: 'main' });
await new Promise((r) => setTimeout(r, 600));
console.log('[5 复原]', await inv('plugin:window|is_minimized', { label: 'main' }));

console.log('[6 点关闭]', await click('[aria-label="关闭"]'));
await new Promise((r) => setTimeout(r, 1200));
let visible = 'CDP已断（窗口已销毁）';
try {
  visible = await inv('plugin:window|is_visible', { label: 'main' });
} catch (e) {
  visible = 'CDP 错误：' + e;
}
console.log('[6 后 is_visible]', visible);
console.log('[7 notice 文案]', await ev(`(() => {
  const t = document.body.innerText || '';
  const i = t.indexOf('托盘');
  return i < 0 ? '（界面里没有托盘相关文案）' : t.slice(Math.max(0, i - 40), i + 40).replace(/\\n/g, ' | ');
})()`));
ws.close();
