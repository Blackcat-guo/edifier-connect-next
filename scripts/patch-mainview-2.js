// MainView 第二轮改动：档位表驱动 + 开机/自动连接/自动标准开关 + 当前模式实时名称。
const fs = require("node:fs");
const path = "app/src/components/MainView.svelte";
let s = fs.readFileSync(path, "utf8");
const before = s;
const fail = (m) => {
  console.error(`未命中：${m}`);
  process.exit(1);
};
const need = (needle, name) => {
  const i = s.indexOf(needle);
  if (i < 0) fail(name);
  return i;
};

// 1) props：onsetanc 增加 progress；新增 onwindowmode / launchAtStartup / onautostart
const p1 = need("    onsetanc: (level: number) => void;", "props onsetanc");
s = s.replace(
  "    onsetanc: (level: number) => void;",
  `    /// 切档；第二个参数只有「可调增益」档位才用得上（0..31），其它档位传 null。
    onsetanc: (level: number, progress: number | null) => void;
    /// 切窗口模式：mini 与主窗互斥，只显示一个。
    onwindowmode: (mode: "main" | "floating") => void;
    /// 开机自启的**真实**状态（读注册表，不信配置文件）。
    launchAtStartup: boolean;
    onautostart: (enabled: boolean) => void;`
);

// 2) 删掉硬编码档位表，改成状态 + 派生
const ancLabelStart = need("  // ANC 档位语义随机型变化", "ancLabel 注释");
const pctStart = need("  const pct = (v: number | null)", "pct");
s =
  s.slice(0, ancLabelStart) +
  `  // 档位名与档位集合由后端按官方组表算好（core/src/tables.rs），前端不再硬编码。
  //
  // 为什么必须改：本机 W820NB 的 eq_group = 1，官方表给的四档是
  // 0=经典 / 1=流行 / 2=古典 / 3=摇滚——旧硬编码写成「标准/古典/流行/摇滚/自定义」，
  // 把流行与古典对调、还多出一个设备根本没有的「自定义」，用户看到的就是「音效预设不对」。
  // 增益档（环境声可调）才显示滑杆，范围 0..31，默认 16（官方 basedevice.ui 的 initialValue）。
  let ancGain = $state(16);
  const gainMode = $derived(
    snap.ancModes.find((m) => m.level === snap.ancLevel && m.adjustableGain) ?? null
  );

` +
  s.slice(pctStart);

// 3) 降噪区标题显示当前模式名
s = s.replace(
  '<h2 class="text-sm font-semibold">降噪模式</h2>',
  [
    '<h2 class="text-sm font-semibold">',
    "            降噪模式",
    '            <span class="ml-2 text-[11px] font-normal text-[var(--text-dim)]">',
    '              当前：{snap.ancName ?? (snap.ancLevel === null ? "未知" : "档位 " + snap.ancLevel)}',
    "            </span>",
    "          </h2>",
  ].join("\n")
);
// 4) 音效区标题显示当前音效名
s = s.replace(
  '<h2 class="mb-2 text-sm font-semibold">音效预设</h2>',
  [
    '<h2 class="mb-2 text-sm font-semibold">',
    "          音效预设",
    '          <span class="ml-2 text-[11px] font-normal text-[var(--text-dim)]">',
    '            当前：{snap.eqName ?? (snap.eqLevel === null ? "未知" : "档位 " + snap.eqLevel)}',
    "          </span>",
    "        </h2>",
  ].join("\n")
);
// 5) 降噪区脚注改成实话
s = s.replace(
  "          档位字节取自该机型 ANC 组表下标；组 {snap.ancGroup ?? \"?\"} 的完整语义以设备能力位为准。",
  "          档位名取自官方组表（组 {snap.ancGroup ?? \"?\"}），只列出该组真实支持的档位。"
);

// 6) 开机预设卡：档位也用组表（未连接时给 W820NB 实测组 13 的默认三档作回退）
const presetAncStart = need("{#each [1, 2, 3, 4, 5] as lv (lv)}", "预设 ANC each");
const presetAncEnd = s.indexOf("{/each}", presetAncStart);
s =
  s.slice(0, presetAncStart) +
  `{#each presetAncOptions as mode (mode.level)}
            <button
              class="pill"
              class:active={preset.ancLevel === mode.level}
              disabled={!preset.enabled}
              onclick={() => onsavepreset({ ...preset, ancLevel: mode.level })}
            >
              {mode.name}
            </button>
          {/each}` +
  s.slice(presetAncEnd + "{/each}".length);

// 7) 开机预设卡的音效也用组表
const presetEqStart = need('{#each Object.entries({ 0: "标准", 1: "古典", 2: "流行", 3: "摇滚" }) as [k, name] (k)}', "预设 EQ each");
const presetEqEnd = s.indexOf("{/each}", presetEqStart);
s =
  s.slice(0, presetEqStart) +
  `{#each presetEqOptions as p (p.level)}
            <button
              class="pill"
              class:active={preset.eqLevel === p.level}
              disabled={!preset.enabled}
              onclick={() => onsavepreset({ ...preset, eqLevel: p.level })}
            >
              {p.name}
            </button>
          {/each}` +
  s.slice(presetEqEnd + "{/each}".length);

// 8) 派生：预设卡用的档位集合（连上就用设备的，没连就用回退表）
s = s.replace(
  "  let timerInput = $state(30);",
  `  // 预设卡在「未连接」时也要能选档，所以给一份回退表：W820NB 实测组 13 的前三档与 EQ 组 1 四档。
  const presetAncOptions = $derived(
    snap.ancModes.length
      ? snap.ancModes
      : [
          { level: 1, name: "标准", adjustableGain: false },
          { level: 2, name: "降噪", adjustableGain: false },
          { level: 3, name: "环境声", adjustableGain: true },
        ]
  );
  const presetEqOptions = $derived(
    snap.eqPresets.length
      ? snap.eqPresets
      : [
          { level: 0, name: "经典" },
          { level: 1, name: "流行" },
          { level: 2, name: "古典" },
          { level: 3, name: "摇滚" },
        ]
  );

  let timerInput = $state(30);`
);

// 9) 设置卡：开机自启 / 启动自动连接 / 连上自动标准
// 锚点只用一行的前缀，再回退到它所在行的行首（避免 CRLF 与缩进差异）。
const vIdx = need("        当前版本 {updateInfo?.currentVersion", "版本段");
const pTag = s.lastIndexOf('<p class="mb-2 text-[11px] text-[var(--text-dim)]">', vIdx);
if (pTag < 0) fail("版本段 <p>");
const versionPara = s.lastIndexOf("\n", pTag) + 1;
s =
  s.slice(0, versionPara) +
  `      <!-- 开机自启与连接策略：都存后端 settings；Windows 的自启写 HKCU\\...\\Run（值名 EDC-Next）。 -->
      <label class="mb-3 flex items-center justify-between text-[12px] text-[var(--text-dim)]">
        <span>
          开机自启动
          <span class="ml-1 text-[11px]">{isDesktop ? "（写注册表 Run 项）" : "（安卓不支持）"}</span>
        </span>
        <input
          id="chk-autostart"
          type="checkbox"
          checked={launchAtStartup}
          onchange={(e) => onautostart(e.currentTarget.checked)}
        />
      </label>
      <label class="mb-3 flex items-center justify-between text-[12px] text-[var(--text-dim)]">
        <span>
          启动时自动连接上次的耳机
          {#if !settings.knownDevices.length}
            <span class="ml-1 text-[11px]">（还没有连过的耳机）</span>
          {/if}
        </span>
        <input
          id="chk-auto-connect"
          type="checkbox"
          checked={settings.autoConnectLast}
          onchange={(e) => onsavesettings({ autoConnectLast: e.currentTarget.checked })}
        />
      </label>
      <label class="mb-3 flex items-center justify-between text-[12px] text-[var(--text-dim)]">
        <span>
          连接后自动切「标准」模式
          <span class="ml-1 text-[11px]">（关掉则保持耳机原本的档位）</span>
        </span>
        <input
          id="chk-auto-standard"
          type="checkbox"
          checked={settings.autoStandardOnConnect}
          onchange={(e) => onsavesettings({ autoStandardOnConnect: e.currentTarget.checked })}
        />
      </label>

` +
  s.slice(versionPara);

if (s === before) fail("整体无变化");
fs.writeFileSync(path, s);
console.log(`MainView 已改，长度 ${before.length} → ${s.length}`);


