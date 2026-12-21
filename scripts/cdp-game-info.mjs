// 运行时验收：游戏模式 / 设备名 / 固件版本 / 双设备门控。
// 走真实应用 IPC + DOM 断言；游戏模式会先开再关，失败时用 IPC 兜底恢复关闭。
const ENDPOINT = 'http://127.0.0.1:9333/json/list';
const ADDR = 'CC:14:BC:1E:96:0E';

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
function evalJs(expression, timeoutMs = 120000) {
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
const call = (cmd, args = {}) =>
  evalJs(
    `(async () => { try { return await window.__TAURI_INTERNALS__.invoke(${JSON.stringify(cmd)}, ${JSON.stringify(args)}); } catch (e) { return { __err: String(e) }; } })()`
  );
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const brief = (s) => ({
  connected: s?.connected,
  model: s?.model,
  deviceName: s?.deviceName,
  firmwareVersion: s?.firmwareVersion,
  gameOn: s?.gameOn,
  gameGroup: s?.gameGroup,
  supportsGameMode: s?.supportsGameMode,
  supportsOneToTwo: s?.supportsOneToTwo,
  supportsWindNoise: s?.supportsWindNoise,
});

const checks = [];
const check = (name, ok, detail = '') => {
  checks.push({ name, ok, detail });
  console.log(`${ok ? 'PASS' : 'FAIL'}  ${name}${detail ? ` — ${detail}` : ''}`);
};

console.log('== 复用/建立连接 ==');
// 应用启动时会自动连回「我的设备」；先等它连上，避免和自动连接抢独占通道。
let dto = await call('get_state');
for (let i = 0; i < 25 && !dto?.connected; i++) {
  await sleep(1000);
  dto = await call('get_state');
}
if (!dto?.connected) {
  dto = await call('connect_device', { address: ADDR, mac: ADDR });
}
console.log(JSON.stringify(brief(dto), null, 1));
if (!dto?.connected) {
  console.error('连不上，终止', dto?.__err ?? '');
  ws.close();
  process.exit(1);
}

// 能力位到手后后台会补查名称/版本/游戏状态，等它们落进快照。
let st = null;
for (let i = 0; i < 20; i++) {
  await sleep(1000);
  st = await call('get_state');
  if (st?.deviceName && st?.firmwareVersion && st?.gameGroup !== null && st?.gameGroup !== undefined) break;
}
console.log('\n== 状态 ==');
console.log(JSON.stringify(brief(st), null, 1));

check('游戏模式能力位为真', st?.supportsGameMode === true, String(st?.supportsGameMode));
check('游戏模式组为 0（简单开关）', st?.gameGroup === 0, String(st?.gameGroup));
check('游戏模式状态已读到（0/1）', st?.gameOn === false || st?.gameOn === true, String(st?.gameOn));
check('设备名来自 0xC9', (st?.deviceName ?? '').includes('W820NB'), st?.deviceName ?? 'null');
check('固件版本来自 0xC6', /^\d+(\.\d+)+$/.test(st?.firmwareVersion ?? ''), st?.firmwareVersion ?? 'null');
check('双设备能力位为假（本机）', st?.supportsOneToTwo === false, String(st?.supportsOneToTwo));

const text = String((await evalJs('document.body.innerText')) ?? '');
check('UI 出现游戏模式开关', text.includes('游戏模式（低延迟）'));
check('UI 出现设备名', text.includes(st?.deviceName ?? '__never__'));
check('UI 出现固件版本', text.includes(st?.firmwareVersion ?? '__never__'));
check('UI 不再显示双设备连接（不支持项已移除）', !text.includes('双设备连接') && !text.includes('该机型未声明支持'));

const before = await evalJs(
  `(() => { const el = document.querySelector('#chk-game-mode'); return el ? { disabled: el.disabled, checked: el.checked } : null; })()`
);
check('游戏模式开关存在且可操作', !!before && before.disabled === false, JSON.stringify(before));

// 真机开/关闭环：先把设备归到关闭，再用 UI 点开、点关，最后 IPC 兜底确保关闭。
if (before && before.disabled === false) {
  const click = () => evalJs(`document.querySelector('#chk-game-mode').click()`);
  const stateOf = async (want, label) => {
    await sleep(6000);
    let s = await call('get_state');
    if (s?.gameOn !== want) {
      // 游戏模式切换会让耳机短暂重配链路；给自动重连留一轮余量。
      await sleep(8000);
      s = await call('get_state');
    }
    console.log(`${label} ->`, JSON.stringify({ gameOn: s?.gameOn, connected: s?.connected }));
    return s;
  };

  console.log('\n== UI 点击：先归零 ==');
  if (before.checked) {
    await click();
    const s0 = await stateOf(false, '归零');
    check('UI 点击后设备回读为关', s0?.gameOn === false, String(s0?.gameOn));
  }

  console.log('\n== UI 点击：开 ==');
  await click();
  const onState = await stateOf(true, '开');
  check('UI 开启后设备回读为开', onState?.gameOn === true, String(onState?.gameOn));

  console.log('\n== UI 点击：关 ==');
  const checkboxNow = await evalJs(
    `(() => { const el = document.querySelector('#chk-game-mode'); return el ? { disabled: el.disabled } : null; })()`
  );
  if (checkboxNow && !checkboxNow.disabled) {
    await click();
  } else {
    console.log('复选框当前不可点，改用 IPC 关闭');
    await call('set_game_mode', { on: false });
  }
  let offState = await stateOf(false, '关');
  if (offState?.gameOn !== false) {
    console.log('兜底：再发一次 IPC 关闭');
    await call('set_game_mode', { on: false });
    offState = await stateOf(false, '兜底关');
  }
  check('结束时设备游戏模式已关闭', offState?.gameOn === false, String(offState?.gameOn));
}

const failed = checks.filter((c) => !c.ok);
console.log(`\n[summary] ${checks.length - failed.length}/${checks.length} 项通过`);
ws.close();
process.exit(failed.length ? 1 : 0);
