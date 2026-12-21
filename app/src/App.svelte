<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "./lib/api";
  import type { FoundDevice, Settings, StateDto, UpdateInfo } from "./lib/types";
  import { emptyState } from "./lib/types";
  import MainView from "./components/MainView.svelte";
  import FloatingView from "./components/FloatingView.svelte";

  // 双窗口分流：悬浮窗走 index.html#/floating，其余是主窗。
  const isFloating = window.location.hash.startsWith("#/floating");
  // CSS 用 data-window 区分「透明悬浮窗」与「带底色的主窗」。
  document.documentElement.dataset.window = isFloating ? "floating" : "main";

  let snap = $state<StateDto>(emptyState());
  let devices = $state<FoundDevice[]>([]);
  let scanning = $state(false);
  let busy = $state(false);
  let error = $state<string | null>(null);
  /**
   * 系统侧 A2DP 能力（Android 才有真值；Windows 恒为 available=false）。
   * 需求 9/10 的「采样率」在 Android 上以它为准，因为协议侧的 0x91/0x48 在部分固件不回包。
   */
  let codec = $state<import("./lib/types").CodecStatus | null>(null);
  /** 系统媒体会话（Windows SMTC）；Android 不轮询，保持 null。 */
  let media = $state<import("./lib/types").MediaInfo | null>(null);
  /** 当前歌词（本地 .lrc）。空 lines 表示没找到。 */
  let lyrics = $state<import("./lib/types").Lyrics>({ path: null, synced: false, offsetMs: 0, source: "", lines: [] });
  /// 每秒递增，用来驱动歌词行随时间重算（位置靠外推，不是每拍都问后端）。
  let tick = $state(0);
  /** 背景图 data URL（主窗 / 悬浮窗各一份）。 */
  let mainBg = $state<string | null>(null);
  let floatingBg = $state<string | null>(null);
  const isAndroid = /Android/i.test(navigator.userAgent);
  let preset = $state<api.Preset>({ enabled: false, ancLevel: null, eqLevel: null, lockAnc: false });
  let settings = $state<Settings>({ floatingShortcut: "Ctrl+Alt+E", updateFeed: "", knownDevices: [], theme: "dark", watermark: true, autoStandardOnConnect: true, autoConnectLast: true, launchAtStartup: false, floatingWidth: 320, floatingHeight: 196, shortcuts: [], accent: "", mainBackground: "", floatingBackground: "", backgroundDim: 60, lyricsDir: "", idleReclaimMinutes: 0, chargeAlert: true, preferredPlayer: "", lyricOffsetMs: 0, musicModeAuto: true, onlineLyrics: true, visualEffects: true });
  let myDevices = $state<import("./lib/types").KnownDevice[]>([]);
  let models = $state<import("./lib/types").ModelInfo[]>([]);
  let updateInfo = $state<UpdateInfo | null>(null);
  // 需求 14：检查更新的结果。null = 还没查/没有新版本；字符串 = 给用户看的一句结论。
  let available = $state<import("./lib/types").AvailableUpdate | null>(null);
  let updateMsg = $state<string | null>(null);
  let updateBusy = $state(false);
  /** 一次性提示（配对成功之类），与错误分开显示。 */
  let notice = $state<string | null>(null);

  /** 统一处理 IPC 失败：把后端中文错误原样展示，不要静默。 */
  async function guard<T>(label: string, fn: () => Promise<T>): Promise<T | null> {
    error = null;
    busy = true;
    try {
      return await fn();
    } catch (e) {
      error = `${label}：${typeof e === "string" ? e : String(e)}`;
      return null;
    } finally {
      busy = false;
    }
  }

  /**
   * 后台刷新：不碰 `busy`。
   *
   * 状态事件 300 ms 就来一次，如果也走 `guard`，界面每 300 ms 就整体置灰一次，
   * 用户看到的「点了没反应」多半来自这里。后台读失败只在控制台留痕，不弹红条。
   */
  async function quietly<T>(label: string, fn: () => Promise<T>): Promise<T | null> {
    try {
      return await fn();
    } catch (e) {
      console.warn(`${label}失败`, e);
      return null;
    }
  }

  // 状态事件在设备活跃时每 300 ms 就来一次，而每次 sync 都要一次 IPC + 一次注册表读取。
  // 同一时刻只允许一个在飞，后来的合并成「结束后再来一次」，避免事件堆积时把 IPC 打爆。
  let syncInFlight = false;
  let syncQueued = false;
  const sync = async () => {
    if (syncInFlight) {
      syncQueued = true;
      return;
    }
    syncInFlight = true;
    try {
      do {
        syncQueued = false;
        const s = await quietly("读取状态", api.getState);
        if (s) snap = s;
      } while (syncQueued);
    } finally {
      syncInFlight = false;
    }
  };

  async function scan() {
    scanning = true;
    devices = (await guard("扫描", () => api.scanDevices(6000))) ?? [];
    scanning = false;
  }

  async function connect(address: string, mac?: string | null) {
    const s = await guard("连接", () => api.connectDevice(address, mac));
    if (s) {
      snap = s;
      devices = [];
      // 连上后后端会把这台记进「我的设备」，这里同步拉一次，免得界面还是「还没连过」。
      myDevices = await api.listKnownDevices();
      return;
    }
    // 连接失败时补一条链路诊断：区分「链路没建立」与「链路在但设备拒答」。
    // 前者用户自己能修（插着 USB 线、或被手机等其它主机占用 → 去蓝牙设置手动连），
    // 后者才是我们要查的问题，所以只在 disconnected 时追加提示。
    try {
      const st = await api.linkState(address);
      if (st === "disconnected") {
        error = `${error ?? "连接失败"}\n蓝牙链路未建立：耳机已配对但没有连上本机（插着 USB 线、或正被其它主机占用时常见）。可在 Windows 蓝牙设置里手动连接后再试。`;
      }
    } catch (e) {
      // 诊断失败不能盖掉原始错误，只记录。
      console.warn("链路诊断失败", e);
    }
  }

  async function disconnect() {
    await guard("断开", api.disconnectDevice);
    await sync();
    myDevices = await api.listKnownDevices();
  }

  /** 开机自启的真实状态（注册表）。settings.launchAtStartup 只是我们记的意图。 */
  let launchStart = $state(false);

  const setAnc = (level: number, progress: number | null = null) =>
    guard("设置降噪", async () => {
      await api.setAncLevel(level, progress);
      await sync();
    });

  // 窗口模式：迷你与主窗互斥（后端 set_window_mode 会关掉另一个）。
  const setWindowMode = (mode: "main" | "floating") =>
    guard("切换窗口", () => api.setWindowMode(mode));

  // 迷你窗尺寸（用户 2026-12-21 第 5 条）：后端校验范围并落盘，回读实际生效值。
  const setFloatSize = (width: number, height: number) =>
    guard("调整迷你窗大小", async () => {
      const [w, h] = await api.setFloatingSize(width, height);
      settings = { ...settings, floatingWidth: w, floatingHeight: h };
    });

  // 开机自启：写注册表后回读真实状态，不靠本地猜测。
  const setAutostart = (enabled: boolean) =>
    guard("设置开机自启", async () => {
      await api.setSettings({ ...settings, launchAtStartup: enabled });
      launchStart = await api.launchAtStartupState();
    });
  const setEq = (level: number) => guard("设置音效", async () => {
    await api.setEqLevel(level);
    await sync();
  });
  const setTimer = (m: number) => guard("设置定时关机", async () => {
    await api.setTimeOff(m);
    await sync();
  });
  const cancelTimer = () => guard("取消定时关机", async () => {
    await api.cancelTimeOff();
    await sync();
  });
  // 需求 6 软实现：客户端倒计时关机（到点由后端发 0xCE）。
  const setCountdown = (m: number) => guard("开始倒计时", async () => {
    await api.setCountdown(m);
    await sync();
  });
  const cancelCountdown = () => guard("取消倒计时", async () => {
    await api.cancelCountdown();
    await sync();
  });
  const toggleInEar = (on: boolean) => guard("入耳检测", () => api.setInEar(on));
  const toggleOneToTwo = (on: boolean) => guard("双设备连接", () => api.setOneToTwo(on));
  // 游戏模式/风噪：命令返回刷新后的完整状态，直接替换本地快照（不等下一次轮询）。
  const toggleGameMode = (on: boolean) =>
    guard("游戏模式", async () => {
      snap = await api.setGameMode(on);
    });
  const toggleWindNoise = (on: boolean) =>
    guard("风噪抑制", async () => {
      snap = await api.setWindNoise(on);
    });
  const refreshDeviceInfo = () =>
    guard("刷新设备信息", async () => {
      snap = await api.refreshDeviceInfo();
    });
  async function savePreset(p: api.Preset) {
    const saved = await guard("保存预设", () => api.setPreset(p));
    if (saved) preset = saved;
  }

  const shutdown = () => guard("关机", async () => {
    await api.shutdownDevice();
    await disconnect();
  });

  /**
   * 读系统侧 A2DP 能力（编码集合 + 端点采样率）。
   *
   * Windows 侧这条命令恒返回 available=false（系统不公开该 API），所以失败不算错误；
   * 但 Android 上它是需求 9/10「采样率」的真源，失败要报出来而不是静默。
   */
  async function refreshCodec() {
    try {
      codec = await api.getCodecStatus();
    } catch (e) {
      const msg = String(e);
      // Windows 的实现永远成功；这里只把真正的失败显示出来。
      if (!/不支持|不公开|尚未注册/.test(msg)) error = `读取系统音频能力失败：${msg}`;
    }
  }

  /**
   * 读系统媒体会话（Windows SMTC）。没有会话是常态，不报错、不打扰。
   * 轮询间隔 3 s：媒体信息变化不频繁，而每次读取都要走一次 WinRT 会话查询。
   */
  async function refreshMedia() {
    if (isAndroid) return;
    try {
      media = await api.getMediaInfo();
    } catch (e) {
      // 读取失败不弹红条（可能是播放器刚退出）；保留上一次快照即可。
      console.warn("读取系统媒体信息失败", e);
    }
  }

  /**
   * 读歌词。只在「标题变了」或「歌词目录变了」时重新读盘——
   * 每 3 s 重读一次 .lrc 是白花 IO，而歌词内容在播放期间不会变。
   */
  let lyricsKey = "";
  async function refreshLyrics() {
    if (isAndroid) return;
    const dir = settings.lyricsDir.trim();
    const key = `${dir}|${media?.title ?? ""}|${media?.artist ?? ""}`;
    if (!dir || !media?.title) {
      if (lyrics.lines.length) lyrics = { path: null, synced: false, offsetMs: 0, source: "", lines: [] };
      lyricsKey = key;
      return;
    }
    // 只缓存「命中」：没找到歌词时不锁 key，下一拍还会再找 —— 用户很可能在播放中
    // 才把 .lrc 丢进目录。缓存未命中会让它永远看不见（media-bridge 的踩坑记录）。
    if (key === lyricsKey && lyrics.lines.length > 0) return;
    lyricsKey = key;
    try {
      lyrics = await api.getLyrics();
    } catch (e) {
      // 目录不存在等错误不打断播放：清空歌词并在控制台留痕。
      console.warn("读取歌词失败", e);
      lyrics = { path: null, synced: false, offsetMs: 0, source: "", lines: [] };
    }
  }

  /**
   * 当前播放位置（毫秒，外推后）。
   *
   * SMTC 3 s 才轮询一次，直接拿 `positionMs` 算歌词会让句子「三秒一跳」。这里按
   * `positionMs + (now - capturedAtMs)` 外推，做法与 `oneincase/media-bridge` 的
   * `Playback::position_at()` 一致：轮询只提供锚点，位置由消费端自己算。
   *
   * `tick` 每秒递增，驱动重新计算（否则派生值不会自己随时间变）。
   */
  const playbackPos = $derived.by(() => {
    void tick;
    if (!media?.available || media.positionMs === null) return null;
    const elapsed = media.playing ? Math.max(0, Date.now() - (media.capturedAtMs || 0)) : 0;
    const pos = media.positionMs + elapsed;
    return media.durationMs ? Math.min(pos, media.durationMs) : pos;
  });

  /**
   * 当前歌词行的下标（0-based），前奏阶段为 -1。
   *
   * 位置 = 外推后的播放位置；偏移 = LRC 自带的 `[offset:]` + 用户在设置里手动微调
   * （`settings.lyricOffsetMs`，两者都是「正值 = 歌词晚出现」）。二分找「最后一个
   * atMs <= t 的行」。
   */
  const lyricIndex = $derived.by(() => {
    const pos = playbackPos;
    if (!lyrics.synced || !lyrics.lines.length || pos === null) return -1;
    const t = pos - (lyrics.offsetMs || 0) - (settings.lyricOffsetMs || 0);
    let lo = 0;
    let hi = lyrics.lines.length - 1;
    let hit = -1;
    while (lo <= hi) {
      const mid = (lo + hi) >> 1;
      if (lyrics.lines[mid].atMs <= t) {
        hit = mid;
        lo = mid + 1;
      } else {
        hi = mid - 1;
      }
    }
    return hit;
  });

  /** 当前该显示的歌词行文本；没有就是 null。 */
  const currentLyric = $derived(lyricIndex >= 0 ? lyrics.lines[lyricIndex].text : null);

  /**
   * 应用自定义强调色（用户 2026-12-21 第 6 条 DIY 主题）。
   *
   * 只覆盖 `--accent` / `--accent-hover` / `--accent-glow` 三个令牌，其余配色仍走
   * 内置令牌——这样 DIY 不会把可读性（文字对比、按钮描边）一起改坏。
   * 空串表示恢复默认：删掉内联变量，让 `app.css` 的令牌生效。
   */
  function applyAccent(hex: string) {
    const root = document.documentElement;
    const value = (hex || "").trim();
    if (!/^#[0-9a-fA-F]{3,6}$/.test(value)) {
      root.style.removeProperty("--accent");
      root.style.removeProperty("--accent-hover");
      root.style.removeProperty("--accent-glow");
      return;
    }
    root.style.setProperty("--accent", value);
    root.style.setProperty("--accent-hover", value);
    root.style.setProperty("--accent-glow", hexToRgba(value, 0.38));
  }

  /**
   * 强调色跟着 `settings.accent` 自动应用。
   *
   * 放在 `$effect` 里而不是只在 `saveSettings` 里调用：设置也可能从别处被改
   * （快捷键切主题、托盘、测试脚本直接调 `set_settings`），界面必须跟着变。
   */
  $effect(() => {
    applyAccent(settings.accent);
  });

  /** 背景图文件名变了就重读；同样用 `$effect` 兜住所有改动来源。 */
  $effect(() => {
    void loadBackgrounds(settings.mainBackground, settings.floatingBackground);
  });

  /** `#rgb` / `#rrggbb` → `rgba(r,g,b,a)`。给强调色的辉光用。 */
  function hexToRgba(hex: string, alpha: number): string {
    let h = hex.replace("#", "");
    if (h.length === 3) h = h.split("").map((c) => c + c).join("");
    const n = Number.parseInt(h, 16);
    const r = (n >> 16) & 255;
    const g = (n >> 8) & 255;
    const b = n & 255;
    return `rgba(${r}, ${g}, ${b}, ${alpha})`;
  }

  /** 读两张背景图（主窗 / 悬浮窗）。文件名变了才重新读。 */
  async function loadBackgrounds(mainName: string, floatName: string) {
    mainBg = mainName ? await api.readBackground(mainName).catch(() => null) : null;
    floatingBg = floatName ? await api.readBackground(floatName).catch(() => null) : null;
  }

  /**
   * 导入背景图：把用户选的路径交给后端复制进配置目录，再把文件名存进设置。
   * `which` 决定写哪个字段（主窗 / 悬浮窗）。
   */
  async function importBackground(which: "main" | "floating", path: string) {
    if (!path.trim()) return;
    const name = await guard("导入背景图", () => api.importBackground(path.trim()));
    if (!name) return;
    await saveSettings(
      which === "main" ? { mainBackground: name } : { floatingBackground: name },
    );
  }

  /** 清掉背景图（恢复默认底色 / 透明）。 */
  async function clearBackground(which: "main" | "floating") {
    await saveSettings(which === "main" ? { mainBackground: "" } : { floatingBackground: "" });
  }

  const controlMedia = (action: "toggle" | "play" | "pause" | "next" | "previous") =>
    guard("媒体控制", async () => {
      await api.mediaControl(action);
      await refreshMedia();
    });

  // ── 系统音量（WASAPI 默认渲染端点，改的就是耳机响度）────────────────────────
  let volume = $state<import("./lib/types").VolumeInfo | null>(null);

  async function refreshVolume() {
    if (isAndroid) return;
    try {
      volume = await api.getVolume();
    } catch (e) {
      // 读不到音量不弹红条：不影响播放/歌词主链路。
      console.warn("读取系统音量失败", e);
    }
  }

  async function applyVolume(level: number) {
    try {
      volume = await api.setVolume(Math.min(1, Math.max(0, level)));
    } catch (e) {
      error = `设置音量失败：${String(e)}`;
    }
  }

  async function toggleMute() {
    if (!volume) await refreshVolume();
    try {
      volume = await api.setVolumeMuted(!(volume?.muted ?? false));
    } catch (e) {
      error = `静音切换失败：${String(e)}`;
    }
  }

  /** 进度条拖动：跳到指定毫秒。失败时回读真实位置，进度条会弹回去。 */
  async function seekMedia(positionMs: number) {
    try {
      await api.mediaSeek(positionMs);
    } catch (e) {
      error = `跳转失败：${String(e)}`;
    }
    await refreshMedia();
  }

  // 打开系统「蓝牙设置」：插线时蓝牙链路常常不通，用户需要一条直达路径手动连接。
  async function openBluetooth() {
    try {
      await api.openBluetoothSettings();
    } catch (e) {
      error = `打开蓝牙设置失败：${String(e)}`;
    }
  }

  async function openSettings() {
    try {
      await api.openSoundSettings();
    } catch (e) {
      error = `打开声音设置失败：${String(e)}`;
    }
  }

  /**
   * 保存设置：接收**字段补丁**而不是整份设置对象。
   *
   * 以前 MainView 传 `{...settings, x}`，而 `settings` 是它拿到的 prop——用户连着点两下
   * （比如先切主题、再关水印）时，第二次的补丁里还带着第一下之前的旧字段，会把刚保存的
   * 改动写回去。改成补丁后，合并总是发生在最新状态上。
   */
  async function saveSettings(patch: Partial<Settings>) {
    const next: Settings = { ...settings, ...patch };
    const saved = await guard("保存设置", () => api.setSettings(next));
    if (saved) {
      settings = saved;
      applyTheme(settings.theme);
      updateInfo = await api.getUpdateInfo();
    }
  }

  /**
   * 应用主题（需求 15）。
   *
   * `system` 必须在这里解析成 light/dark 再写到 `data-theme` 上，**不能**只靠 CSS 的
   * `prefers-color-scheme`：那样一来「手动选深色」会被系统浅色顶掉，三档语义就丢了。
   * 同时监听系统切换，否则停在 `system` 时用户改系统主题界面不会跟。
   */
  function applyTheme(mode: Settings["theme"]) {
    const dark = typeof window !== "undefined" && window.matchMedia
      ? window.matchMedia("(prefers-color-scheme: light)").matches === false
      : true;
    const resolved = mode === "system" ? (dark ? "dark" : "light") : mode;
    if (typeof document !== "undefined") {
      document.documentElement.dataset.theme = resolved;
    }
  }

  /** 检索产品库（「支持的型号」）。空关键字也允许，后端返回前 60 条。 */
  async function searchModels(query: string) {
    models = (await guard("检索型号", () => api.listSupportedModels(query))) ?? [];
  }

  /** 从「我的设备」移除一台；后端会如实报告「不存在」。 */
  async function forgetDevice(mac: string) {
    const next = await guard("忘记设备", () => api.forgetDevice(mac));
    if (next) myDevices = next;
  }

  /**
   * 发起系统配对。
   *
   * Android 会走 `createBond`（系统弹配对确认框，可能长达 30 秒）；Windows 做不到，
   * 后端会返回「请在系统蓝牙设置里配对」。两边都不静默：成功/失败都进提示行。
   */
  async function pairDevice(mac: string) {
    notice = null;
    const done = await guard(`配对 ${mac}`, () => api.pairDevice(mac));
    if (done) notice = done;
  }

  /**
   * 开/关常驻通知（需求 10，安卓版专属）。
   *
   * Windows 上后端会明确报「安卓版专属」，这里把那句原样显示出来，不假装成功。
   */
  async function toggleNotification(enabled: boolean) {
    const done = await guard(enabled ? "开启常驻通知" : "关闭常驻通知", () =>
      api.setNotification(enabled),
    );
    if (done) notice = done;
  }

  /**
   * 检查新版本（需求 14）。
   *
   * 三种结果分开说清楚，不要都显示成「已是最新」：
   * 没配升级源 / 已是最新 / 有新版本。
   */
  async function checkUpdate() {
    updateBusy = true;
    updateMsg = null;
    try {
      // 先刷新一次配置：升级源可能刚在别处被改过（例如设置卡直接写入），
      // 用旧的 updateInfo 判定会给出「还没配置」的假结论。
      updateInfo = await api.getUpdateInfo();
      const found = await api.checkUpdate();
      available = found;
      if (found) {
        updateMsg = `发现新版本 ${found.version}。`;
      } else if (!updateInfo.configured) {
        updateMsg = "还没配置升级源：在下面填入 https 的清单地址并保存。";
      } else {
        updateMsg = `当前 ${updateInfo.currentVersion} 已是最新版本。`;
      }
    } catch (e) {
      available = null;
      updateMsg = `检查更新失败：${typeof e === "string" ? e : String(e)}`;
    } finally {
      updateBusy = false;
    }
  }

  /** 下载 → 校验 → 启动安装器。sha256 不匹配时后端会删掉文件并报错。 */
  async function installUpdate() {
    if (!available) return;
    updateBusy = true;
    updateMsg = `正在下载 ${available.version} …`;
    try {
      const path = await api.installUpdate(available.url, available.sha256, available.version);
      updateMsg = `安装包已校验并启动安装：${path}。按安装向导完成后重启应用即可。`;
    } catch (e) {
      updateMsg = `更新失败：${typeof e === "string" ? e : String(e)}`;
    } finally {
      updateBusy = false;
    }
  }

  onMount(() => {
    const unlisteners: Array<() => void> = [];
    void (async () => {
      // 一次状态事件只做一轮同步：以前三个监听器各自 invoke，每 300 ms 打三次 IPC。
      unlisteners.push(
        await api.onStateChanged(() => {
          void sync();
          if (isAndroid) void refreshCodec();
        }),
      );
      unlisteners.push(await api.onDeviceDisconnected(() => void sync()));
      unlisteners.push(await api.onBleError((m) => (error = `蓝牙：${m}`)));
      unlisteners.push(await api.onAppError((m) => (error = m)));
      // 中性提示（例如「主窗口已收进托盘」）：走 notice 而不是 error，不弹红条。
      unlisteners.push(await api.onAppNotice((m) => (notice = m)));
      // 倒计时到点：后端已发软关机，这里只同步状态并提示用户。
      unlisteners.push(await api.onCountdownFired(() => { error = null; void sync(); }));
      await sync();
      if (isAndroid) await refreshCodec();
      if (!isAndroid) {
        await refreshMedia();
        void refreshVolume();
        // 窗口不可见（最小化/被遮住）时不必轮询：每次读都要起一次 WinRT 会话查询。
        const mediaTimer = setInterval(() => {
          if (document.visibilityState === "visible") {
            void refreshMedia();
            void refreshLyrics();
            void refreshVolume();
          }
        }, 3000);
        unlisteners.push(() => clearInterval(mediaTimer));
        const onVisible = () => {
          if (document.visibilityState === "visible") {
            void refreshMedia();
            void refreshVolume();
          }
        };
        document.addEventListener("visibilitychange", onVisible);
        unlisteners.push(() => document.removeEventListener("visibilitychange", onVisible));
        // 歌词行要靠本地时钟外推位置，1 s 一拍就够（人眼分辨不出更细的跳句）。
        const tickTimer = setInterval(() => {
          if (document.visibilityState === "visible") tick++;
        }, 1000);
        unlisteners.push(() => clearInterval(tickTimer));
      }
      preset = await api.getPreset();
      settings = await api.getSettings();
      // 开机自启的真实状态在注册表里，不在设置文件里：设置文件只记「用户想开」，
      // 用户可能用别的工具删过 Run 项、或程序换了安装路径。启动时读一次，界面才不说谎。
      launchStart = await api.launchAtStartupState();
      // 主题要在读到设置后立刻应用一次，否则冷启动会先闪一帧默认深色（浅色用户可见）。
      applyTheme(settings.theme);
      // 跟随系统时系统主题变了要跟着变；非 system 档这个监听无副作用。
      if (typeof window !== "undefined" && window.matchMedia) {
        const mq = window.matchMedia("(prefers-color-scheme: light)");
        const onScheme = () => {
          if (settings.theme === "system") applyTheme("system");
        };
        mq.addEventListener("change", onScheme);
        unlisteners.push(() => mq.removeEventListener("change", onScheme));
      }
      myDevices = await api.listKnownDevices();
      updateInfo = await api.getUpdateInfo();
      // 设置读到了才有歌词目录：这里补一次，否则冷启动时悬浮窗不显示歌词。
      void refreshLyrics();
      // DIY 外观：把强调色写成 CSS 变量，背景图读成 data URL 交给两个视图。
      // 强调色与背景图由上面的  负责应用。
      // 满电提示（用户 2026-12-21 第 4 条）：后端只在刚跨到 100% 时发一次。
      unlisteners.push(
        await api.onChargeFull(() => {
          notice = "耳机电量已充满 100%";
        }),
      );
      // 设置变更广播：另一个窗口改了设置时，本窗口要跟着更新（否则「设置了不生效」）。
      unlisteners.push(
        await api.onSettingsChanged((next) => {
          settings = next;
          // 歌词目录/播放器可能刚变：立刻重算，不等下一次 3 s 轮询。
          void refreshLyrics();
        }),
      );
    })();
    return () => unlisteners.forEach((fn) => fn());
  });
</script>

{#if isFloating}
  <FloatingView
    {snap}
    {busy}
    {media}
    lyric={currentLyric}
    {lyrics}
    {lyricIndex}
    playbackPos={playbackPos}
    musicModeAuto={settings.musicModeAuto}
    visualEffects={settings.visualEffects}
    {volume}
    onseek={seekMedia}
    onvolume={applyVolume}
    onmute={toggleMute}
    background={floatingBg}
    backgroundDim={settings.backgroundDim}
    floatingWidth={settings.floatingWidth}
    floatingHeight={settings.floatingHeight}
    onsetanc={setAnc}
    onseteq={setEq}
    onmediacontrol={controlMedia}
    onwindowmode={setWindowMode}
    onfloatsize={setFloatSize}
  />
{:else}
  <MainView
    {snap}
    {codec}
    {media}
    onmediacontrol={controlMedia}
    onseek={seekMedia}
    {volume}
    onvolume={applyVolume}
    onmute={toggleMute}
    onopensettings={() => void openSettings()}
    onopenbluetooth={() => void openBluetooth()}
    {myDevices}
    {models}
    onsearchmodels={searchModels}
    onwindowmode={setWindowMode}
    onfloatsize={setFloatSize}
    launchAtStartup={launchStart}
    onautostart={setAutostart}
    onforget={forgetDevice}
    onpair={pairDevice}
    notice={notice}
    {devices}
    {scanning}
    {busy}
    {error}
    onscan={scan}
    onconnect={connect}
    ondisconnect={disconnect}
    onsetanc={setAnc}
    onseteq={setEq}
    onsettimer={setTimer}
    oncanceltimer={cancelTimer}
    onsetcountdown={setCountdown}
    oncancelcountdown={cancelCountdown}
    ontoggleinear={toggleInEar}
    ontoggleonetotwo={toggleOneToTwo}
    onsetgamemode={toggleGameMode}
    onsetwindnoise={toggleWindNoise}
    onrefreshdeviceinfo={refreshDeviceInfo}
    onshutdown={shutdown}
    onrefresh={() => guard("刷新", api.refreshState)}
    onfloating={() => guard("悬浮窗", api.toggleFloating)}
    {preset}
    onsavepreset={savePreset}
    {settings}
    {updateInfo}
    onsavesettings={saveSettings}
    {available}
    {updateMsg}
    {updateBusy}
    oncheckupdate={() => void checkUpdate()}
    oninstallupdate={() => void installUpdate()}
    onsetnotification={(enabled) => void toggleNotification(enabled)}
    background={mainBg}
    onimportbackground={importBackground}
    onclearbackground={clearBackground}
  />
{/if}






