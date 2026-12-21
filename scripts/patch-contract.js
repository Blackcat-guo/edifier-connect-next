// 前后端契约对齐：StateDto 增加档位名称/表，Settings 增加开机与连接策略，
// api 增加 setWindowMode / launchAtStartupState，setAncLevel 支持可调增益。
const fs = require("node:fs");

const fail = (m) => {
  console.error(`未命中：${m}`);
  process.exit(1);
};
const patch = (file, edits) => {
  let s = fs.readFileSync(file, "utf8");
  const before = s;
  for (const [needle, replacement, name] of edits) {
    if (!s.includes(needle)) fail(`${file} → ${name}`);
    s = s.replace(needle, replacement);
  }
  fs.writeFileSync(file, s);
  console.log(`${file}: ${before.length} → ${s.length}`);
};

// ---------------- types.ts ----------------
patch("app/src/lib/types.ts", [
  [
    "  ancLevel: number | null;",
    `  ancLevel: number | null;
  /// 当前档位的中文名（后端按官方组表算好；未知为 null）。
  ancName: string | null;
  /// 该机型真实支持的档位表（组表），UI 直接渲染，不再硬编码。
  ancModes: AncMode[];`,
    "StateDto.ancLevel",
  ],
  [
    "  eqLevel: number | null;",
    `  eqLevel: number | null;
  /// 当前音效的中文名（按 EQ 组表算好）。
  eqName: string | null;
  /// 该机型 EQ 组表（W820NB 的组 1 是 经典/流行/古典/摇滚）。
  eqPresets: EqPreset[];`,
    "StateDto.eqLevel",
  ],
  [
    "  ancLevel: null,",
    `  ancLevel: null,
  ancName: null,
  ancModes: [],
  eqName: null,
  eqPresets: [],`,
    "emptyState",
  ],
  [
    "  watermark: boolean;",
    `  watermark: boolean;
  /** 连接后自动切「标准」模式（需求：用户 2026-10-24 第 3 条）。默认开。 */
  autoStandardOnConnect: boolean;
  /** 启动时自动连接「我的设备」里最近一台。默认开。 */
  autoConnectLast: boolean;
  /** 是否已写开机自启（界面以 launch_at_startup_state 的真实注册表值为准）。 */
  launchAtStartup: boolean;`,
    "Settings.watermark",
  ],
]);

// 头部追加两个新类型（放在文件开头，避免依赖顺序问题）。
{
  const file = "app/src/lib/types.ts";
  let s = fs.readFileSync(file, "utf8");
  if (!s.includes("export interface AncMode")) {
    s =
      `/** 一个 ANC 档位：level 是发给设备的档位字节（= 该机型组表下标）。可调增益档才带滑杆。 */
export interface AncMode {
  level: number;
  name: string;
  adjustableGain: boolean;
}

/** 一个音效档位。 */
export interface EqPreset {
  level: number;
  name: string;
}

` + s;
    fs.writeFileSync(file, s);
    console.log("types.ts: 已插入 AncMode/EqPreset");
  }
}

// ---------------- api.ts ----------------
patch("app/src/lib/api.ts", [
  [
    'export const setAncLevel = (level: number) => invoke<void>("set_anc_level", { level });',
    `/** 第二个参数只有「可调增益」档位才用（0..31）；其它档位传 null/省略。 */
export const setAncLevel = (level: number, progress: number | null = null) =>
  invoke<void>("set_anc_level", { level, progress });`,
    "setAncLevel",
  ],
  [
    'export const toggleFloating = () => invoke<boolean>("toggle_floating");',
    `export const toggleFloating = () => invoke<boolean>("toggle_floating");

/** 切窗口模式：mini 与主窗互斥，只显示一个（托盘菜单走同一条命令）。 */
export const setWindowMode = (mode: "main" | "floating") => invoke<void>("set_window_mode", { mode });

/** 开机自启的真实状态（读注册表；安卓恒 false）。 */
export const launchAtStartupState = () => invoke<boolean>("launch_at_startup_state");`,
    "toggleFloating",
  ],
]);

console.log("契约对齐完成");
