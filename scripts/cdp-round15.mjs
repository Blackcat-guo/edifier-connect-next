// 第 5 轮（2026-12-21 用户 8 条反馈）的运行时验收。
// 真机 CDP：主窗 + 迷你窗两个 target。只做可逆操作（切档后都会还原）。
import { readFileSync, existsSync, statSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const ENDPOINT = 'http://127.0.0.1:9333/json/list';
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const targets = await (await fetch(ENDPOINT)).json();
const mainT = targets.find((t) => !t.url.includes('#/floating'));
const floatT = targets.find((t) => t.url.includes('#/floating'));
if (!mainT) {
  console.error('找不到主窗口 target');
  process.exit(2);
}

const ws = new WebSocket(mainT.webSocketDebuggerUrl);
await new Promise((res, rej) => {
  ws.onopen = res;
  ws.onerror = () => rej(new Error('main ws 失败'));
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
      ws.send(JSON.stringify({ id, method: 'Runtime.evaluate', params: { expression, awaitPromise: true, returnByValue: true } }));
    }),
    new Promise((res) => setTimeout(() => res({ __timeout: true }), timeoutMs)),
  ]);
}
const inv = (cmd, args = {}) =>
  evalJs(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(cmd)}, ${JSON.stringify(args)})`);

const results = [];
function check(name, ok, detail = '') {
  results.push({ name, ok });
  console.log(`${ok ? 'PASS' : 'FAIL'}  ${name}${detail ? ` — ${detail}` : ''}`);
}

let fws = null;
let fseq = 0;
const fpend = new Map();
if (floatT) {
  fws = new WebSocket(floatT.webSocketDebuggerUrl);
  await new Promise((res, rej) => {
    fws.onopen = res;
    fws.onerror = () => rej(new Error('floating ws 失败'));
  });
  fws.onmessage = (ev) => {
    const m = JSON.parse(ev.data);
    if (m.id && fpend.has(m.id)) {
      fpend.get(m.id)(m);
      fpend.delete(m.id);
    }
  };
}
const feval = (expression) =>
  new Promise((res) => {
    const id = ++fseq;
    fpend.set(id, (m) =>
      res(m.result?.exceptionDetails ? { __err: String(m.result.exceptionDetails.exception?.description || '') } : m.result?.result?.value)
    );
    fws.send(JSON.stringify({ id, method: 'Runtime.evaluate', params: { expression, awaitPromise: true, returnByValue: true } }));
  });

// ---------- ③ 只出免安装单文件 ----------
const conf = JSON.parse(readFileSync(path.join(ROOT, 'app/src-tauri/tauri.conf.json'), 'utf8'));
check('③ tauri.conf bundle.active === false', conf.bundle?.active === false);
check('③ tauri.conf 不再有 bundle.targets(msi)', !('targets' in (conf.bundle || {})));
const wf = readFileSync(path.join(ROOT, '.github/workflows/build.yml'), 'utf8');
check('④ CI 上传裸 exe 路径', wf.includes('target/release/edifier-connect-next.exe') && !wf.includes('bundle/msi'));
const exePath = path.join(ROOT, 'target/release/edifier-connect-next.exe');
check('③ 免安装 exe 存在', existsSync(exePath), existsSync(exePath) ? `${(statSync(exePath).size / 1048576).toFixed(2)} MB` : '');
const msiPath = path.join(ROOT, 'target/release/bundle/msi/EDIFIER Connect Next_0.1.0_x64_en-US.msi');
check('③ 没有产出新的 MSI（旧 MSI 比 exe 旧）', !existsSync(msiPath) || statSync(msiPath).mtimeMs < statSync(exePath).mtimeMs);

// ---------- ② 不支持的功能直接移除 ----------
const state = await inv('get_state');
check('前提：耳机已连接', state.connected === true, state.model || '');
const text = (await evalJs('document.body.innerText')) || '';
check('② 入耳检测（supportsInEar=false）已从界面移除', state.supportsInEar === false && !text.includes('入耳检测'));
check('② 双设备连接（supportsOneToTwo=false）已从界面移除', state.supportsOneToTwo === false && !text.includes('双设备连接'));
check('② 功能开关整卡消失（没有可显示项）', !text.includes('功能开关'));
check('② 不再出现「该机型未声明支持」类置灰文案', !/该机型未声明支持|未报告支持|未声明支持/.test(text));
check('② 风噪抑制（supportsWindNoise=false）不出现', state.supportsWindNoise === false && !text.includes('风噪抑制'));
check('② 支持的游戏模式仍保留', state.supportsGameMode === true && (await evalJs(`!!document.querySelector('#chk-game-mode')`)) === true);

// ---------- ⑤ 当前模式/音效显示且切换即变 ----------
const curAnc = await evalJs(`document.querySelector('#cur-anc')?.textContent || ''`);
const curEq = await evalJs(`document.querySelector('#cur-eq')?.textContent || ''`);
check('⑤ 主窗 hero 显示当前降噪模式', curAnc.includes(state.ancName || '\u0000'), curAnc);
check('⑤ 主窗 hero 显示当前音效', curEq.includes(state.eqName || '\u0000'), curEq);

const eqClick = await evalJs(`(async () => {
  const sec = [...document.querySelectorAll('section.card')].find(s => s.querySelector('h2')?.textContent.includes('音效预设'));
  if (!sec) return null;
  const btn = [...sec.querySelectorAll('button.pill')].find(b => b.textContent.trim() !== ${JSON.stringify(state.eqName)});
  if (!btn) return null;
  const el = document.querySelector('#cur-eq');
  const before = el.textContent;
  const t0 = performance.now();
  btn.click();
  const t = await new Promise(res => {
    const mo = new MutationObserver(() => {
      if (el.textContent !== before) { mo.disconnect(); res(Math.round(performance.now() - t0)); }
    });
    mo.observe(el, { childList: true, subtree: true, characterData: true });
    setTimeout(() => res(-1), 5000);
  });
  return { name: btn.textContent.trim(), before, after: el.textContent, t };
})()`);
check('⑤ 点击音效预设后 #cur-eq 立即更新（<1s）', !!eqClick && eqClick.t >= 0 && eqClick.t < 1000 && eqClick.after.includes(eqClick.name), JSON.stringify(eqClick));
await sleep(500);
if (eqClick) {
  const after = await inv('get_state');
  check('⑤ 音效切换后状态真的是新档位', after.eqName === eqClick.name, `${state.eqName} -> ${after.eqName}`);
  await inv('set_eq_level', { level: state.eqLevel });
  await sleep(1000);
}

// 注：先测音效再测模式——真机刚切过 ANC 后的一小段时间里 EQ 写不进去（设备侧行为），
// 和界面显示无关；顺序反了会误报「点音效没反应」。
const ancClick = await evalJs(`(async () => {
  const sec = [...document.querySelectorAll('section.card')].find(s => s.querySelector('h2')?.textContent.trim().startsWith('模式'));
  if (!sec) return null;
  const btn = [...sec.querySelectorAll('button.pill')].find(b => b.textContent.trim() !== ${JSON.stringify(state.ancName)});
  if (!btn) return null;
  const el = document.querySelector('#cur-anc');
  const before = el.textContent;
  const t0 = performance.now();
  btn.click();
  const t = await new Promise(res => {
    const mo = new MutationObserver(() => {
      if (el.textContent !== before) { mo.disconnect(); res(Math.round(performance.now() - t0)); }
    });
    mo.observe(el, { childList: true, subtree: true, characterData: true });
    setTimeout(() => res(-1), 5000);
  });
  return { name: btn.textContent.trim(), before, after: el.textContent, t };
})()`);
check('⑤ 点击降噪档位后 #cur-anc 立即更新（<1s）', !!ancClick && ancClick.t >= 0 && ancClick.t < 1000 && ancClick.after.includes(ancClick.name), JSON.stringify(ancClick));
await sleep(500);
if (ancClick) {
  const after = await inv('get_state');
  check('⑤ 切换后状态真的是新档位', after.ancName === ancClick.name, `${state.ancName} -> ${after.ancName}`);
  await inv('set_anc_level', { level: state.ancLevel, progress: null });
  await sleep(600);
}

// ---------- ⑥ 开机预设卡不再挤成一行 ----------
const presetLayout = await evalJs(`(() => {
  const s = [...document.querySelectorAll('section.card')].find(x => x.textContent.includes('开机预设'));
  if (!s) return null;
  const bs = [...s.querySelectorAll('button.pill')].map(b => ({ t: b.textContent.trim(), top: Math.round(b.getBoundingClientRect().top) }));
  const tops = [...new Set(bs.map(b => b.top))];
  return { n: bs.length, tops, hasAncLabel: s.textContent.includes('降噪档位'), hasEqLabel: s.textContent.includes('音效预设'), span: tops.length > 1 ? tops[tops.length-1] - tops[0] : 0 };
})()`);
check('⑥ 预设卡有「降噪档位」「音效预设」两组标签', presetLayout?.hasAncLabel === true && presetLayout?.hasEqLabel === true);
check('⑥ 7 个档位按钮分成两行（不再挤一行）', presetLayout?.n === 7 && presetLayout?.tops?.length === 2 && presetLayout?.span >= 40, JSON.stringify(presetLayout));

// ---------- ⑧ 新 logo 已在界面里 ----------
const logo = await evalJs(`(() => { const i = document.querySelector('header img[src="/logo.svg"]'); return i ? { nw: i.naturalWidth, h: Math.round(i.getBoundingClientRect().height) } : null; })()`);
check('⑧ 主窗标题栏显示新 logo（/logo.svg）', !!logo && logo.nw > 0 && logo.h >= 20, JSON.stringify(logo));
check('⑧ index.html 已挂 favicon', (await evalJs(`document.querySelector('link[rel="icon"]')?.getAttribute('href')`)) === '/logo.svg');

// ---------- ① 迷你窗三档实时重排 ----------
if (floatT) {
  await inv('set_window_mode', { mode: 'floating' });
  await sleep(500);
  // 第 9 轮起迷你窗可拖到任意尺寸（300×188 – 560×420），密度按实测高度分档：
  // vh>=260 → l，>=205 → m，否则 s。旧的三档预设尺寸断言不再适用。
  // 实测值（音乐页取的是小圆环，设备页是 D.ring；这里断言 tier 与字号，环径按实测）。
  const expect = { 300: { tier: 's', ring: '30px', font: '10px' }, 340: { tier: 'm', ring: '34px', font: '11px' }, 420: { tier: 'l', ring: '40px', font: '12px' } };
  for (const [w, h] of [[300, 188], [340, 240], [420, 320]]) {
    await inv('set_floating_size', { width: w, height: h });
    await sleep(700);
    const m = await feval(`(() => {
      const root = document.querySelector('.floating-root');
      const ring = document.querySelector('[aria-label="电量"]');
      const num = ring ? ring.querySelector('.num') : null;
      const btn = document.querySelector('#btn-float-size') ?? document.querySelector('#btn-float-media-toggle');
      return JSON.stringify({ w: innerWidth, h: innerHeight, tier: root?.dataset.tier, vh: root?.dataset.vh,
        overflow: document.documentElement.scrollHeight - innerHeight,
        ring: ring?.style.width, font: num ? getComputedStyle(num).fontSize : null,
        btnH: btn ? Math.round(btn.getBoundingClientRect().height) : null });
    })()`);
    const o = JSON.parse(m);
    const e = expect[w];
    check(`① 迷你窗 ${w}×${h} 布局实时重排（tier=${e.tier}）`, o.w === w && o.h === h && o.tier === e.tier && o.ring === e.ring && o.font === e.font && o.overflow <= 2, m);
  }
  await inv('set_floating_size', { width: 320, height: 196 });
  await sleep(300);
  await inv('set_window_mode', { mode: 'main' });
  await sleep(300);
  check('① 迷你窗尺寸回到默认档', (await feval('JSON.stringify({w:innerWidth,h:innerHeight})')) === JSON.stringify({ w: 320, h: 196 }), await feval('JSON.stringify({w:innerWidth,h:innerHeight})'));
  fws.close();
} else {
  console.log('SKIP ① 迷你窗：没有 floating target');
}

const failed = results.filter((r) => !r.ok);
console.log(`\n${results.length - failed.length}/${results.length} 通过`);
ws.close();
process.exit(failed.length ? 1 : 0);
