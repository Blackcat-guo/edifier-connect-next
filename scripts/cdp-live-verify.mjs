// 真机验收（用户已开机并连上蓝牙）：3 自动标准 / 4 迷你模式切换 / 5 实时名称。
// 只打 IPC + 读 DOM，不模拟鼠标点击；每步都有超时，失败也能给出结论。
const ENDPOINT = 'http://127.0.0.1:9333/json/list';
const ADDR = 'CC:14:BC:1E:96:0E';

const targets = await (await fetch(ENDPOINT)).json();
const mainT = targets.find((t) => !t.url.includes('#/floating'));

async function attach(t) {
  const ws = new WebSocket(t.webSocketDebuggerUrl);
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
  const evalJs = (expression, timeoutMs = 120000) => {
    const id = ++seq;
    return Promise.race([
      new Promise((res) => {
        pending.set(id, (m) => {
          if (m.result?.exceptionDetails) {
            res({ __err: String(m.result.exceptionDetails.exception?.description || '').slice(0, 400) });
          } else {
            res(m.result?.result?.value);
          }
        });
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
  };
  return { evalJs, close: () => ws.close() };
}

const main = await attach(mainT);
const call = (cmd, args = {}) =>
  main.evalJs(
    `(async () => { try { return await window.__TAURI_INTERNALS__.invoke(${JSON.stringify(cmd)}, ${JSON.stringify(args)}); } catch (e) { return { __err: String(e) }; } })()`,
    120000
  );

const brief = (s) =>
  s && !s.__err
    ? {
        connected: s.connected,
        model: s.model,
        ancGroup: s.ancGroup,
        ancLevel: s.ancLevel,
        ancName: s.ancName,
        ancModes: (s.ancModes || []).map((m) => `${m.level}:${m.name}${m.adjustableGain ? '(可调增益)' : ''}`),
        eqLevel: s.eqLevel,
        eqName: s.eqName,
        eqPresets: (s.eqPresets || []).map((p) => `${p.level}:${p.name}`),
        battery: s.batteryPercent,
        dialectV2: s.dialectV2,
      }
    : s;

console.log('== 1) 连接真机');
const dto = await call('connect_device', { address: ADDR, mac: ADDR });
console.log(JSON.stringify(brief(dto), null, 1));
if (dto?.__err || !dto?.connected) {
  console.log('连不上，后面步骤跳过。');
  main.close();
  process.exit(0);
}

console.log('\n== 2) 切到「降噪」（非默认档），为验证「重连后自动回标准」做准备');
const levels = (dto.ancModes || []).map((m) => m.level);
const polluted = levels.includes(2) ? 2 : levels.find((l) => l !== dto.ancLevel);
console.log('目标档位 =', polluted);
console.log(JSON.stringify(brief(await call('set_anc_level', { level: polluted, progress: null }))));

console.log('\n== 3) 断开 → 重连：验证 autoStandardOnConnect 是否把它拉回组表默认档');
await call('disconnect_device');
await new Promise((r) => setTimeout(r, 1500));
const again = await call('connect_device', { address: ADDR, mac: ADDR });
console.log(JSON.stringify(brief(again), null, 1));

console.log('\n== 4) 用返回的 eqPresets 切一次音效，确认真实生效');
if (again?.eqPresets?.length) {
  const other = again.eqPresets.find((p) => p.level !== again.eqLevel);
  if (other) {
    console.log('切到音效 =', other.level, other.name);
    console.log(JSON.stringify(brief(await call('set_eq_level', { level: other.level }))));
  }
}

console.log('\n== 5) 悬浮窗（迷你模式）里是否有可点的模式/音效档位');
const floatT = (await (await fetch(ENDPOINT)).json()).find((t) => t.url.includes('#/floating'));
if (floatT) {
  const f = await attach(floatT);
  const t2 = await f.evalJs('document.body.innerText', 15000);
  console.log(String(t2).split('\n').map((l) => l.trim()).filter(Boolean).slice(0, 30).join('\n'));
  const buttons = await f.evalJs(
    `[...document.querySelectorAll('button')].map((b) => b.innerText.trim()).filter(Boolean).join(' | ')`,
    15000
  );
  console.log('按钮：', buttons);
  f.close();
}

console.log('\n== 6) 主窗当前显示（模式/音效名称）');
const txt = await main.evalJs('document.body.innerText', 15000);
const keep = String(txt)
  .split('\n')
  .map((l) => l.trim())
  .filter((l) => /当前|降噪|音效|模式|电量|未连接/.test(l))
  .slice(0, 14);
console.log(keep.join('\n'));

main.close();
process.exit(0);
