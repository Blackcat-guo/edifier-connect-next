// App.svelte 接线：setAnc 支持可调增益、窗口互切、开机自启、迷你窗控件。
const fs = require("node:fs");
const file = "app/src/App.svelte";
let s = fs.readFileSync(file, "utf8").replace(/\r\n/g, "\n");
const before = s;
const fail = (m) => {
  console.error(`未命中：${m}`);
  process.exit(1);
};
const rep = (needle, replacement, name) => {
  if (!s.includes(needle)) fail(name);
  s = s.replace(needle, replacement);
};

// 1) setAnc 接受 progress（可调增益档位）
rep(
  `  const setAnc = (level: number) => guard("设置降噪", async () => {
    await api.setAncLevel(level);
    await sync();
  });`,
  `  const setAnc = (level: number, progress: number | null = null) =>
    guard("设置降噪", async () => {
      await api.setAncLevel(level, progress);
      await sync();
    });

  // 窗口模式：迷你与主窗互斥（后端 set_window_mode 会关掉另一个）。
  const setWindowMode = (mode: "main" | "floating") =>
    guard("切换窗口", () => api.setWindowMode(mode));

  // 开机自启：写注册表后回读真实状态，不靠本地猜测。
  const setAutostart = (enabled: boolean) =>
    guard("设置开机自启", async () => {
      await api.setSettings({ ...settings, launchAtStartup: enabled });
      launchStart = await api.launchAtStartupState();
    });`,
  "setAnc"
);

// 2) 悬浮窗 props：可切档 + 回主窗
rep(
  `  <FloatingView {snap} shortcut={settings.floatingShortcut} />`,
  `  <FloatingView
    {snap}
    {busy}
    onsetanc={setAnc}
    onseteq={setEq}
    onwindowmode={setWindowMode}
  />`,
  "FloatingView 调用"
);

// 3) MainView 新增 props
rep(
  `    onsearchmodels={searchModels}`,
  `    onsearchmodels={searchModels}
    onwindowmode={setWindowMode}
    launchAtStartup={launchStart}
    onautostart={setAutostart}`,
  "MainView 新 props"
);

// 4) launchStart 状态 + 挂载时读真实值
rep(
  `  const setAnc = (level: number, progress: number | null = null) =>`,
  `  /** 开机自启的真实状态（注册表）。settings.launchAtStartup 只是我们记的意图。 */
  let launchStart = $state(false);

  const setAnc = (level: number, progress: number | null = null) =>`,
  "launchStart 定义"
);

fs.writeFileSync(file, s);
console.log(`App.svelte: ${before.length} → ${s.length}`);

