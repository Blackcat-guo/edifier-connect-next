/** 一个 ANC 档位：level 是发给设备的档位字节（= 该机型组表下标）。可调增益档才带滑杆。 */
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

/** 与 Rust 侧 `commands.rs::StateDto` 一一对应。改字段必须同步两侧。 */
export interface StateDto {
  connected: boolean;
  model: string | null;
  batteryPercent: number | null;
  ancLevel: number | null;
  /// 当前档位的中文名（后端按官方组表算好；未知为 null）。
  ancName: string | null;
  /// 该机型真实支持的档位表（组表），UI 直接渲染，不再硬编码。
  ancModes: AncMode[];
  ancGroup: number | null;
  eqLevel: number | null;
  /// 当前音效的中文名（按 EQ 组表算好）。
  eqName: string | null;
  /// 该机型 EQ 组表（W820NB 的组 1 是 经典/流行/古典/摇滚）。
  eqPresets: EqPreset[];
  timeOffMinutes: number | null;
  inEarOn: boolean | null;
  oneToTwoOn: boolean | null;
  windNoiseOn: boolean | null;
  /** 游戏/低延迟是否开启；只有场景组 0 的机型有值。 */
  gameOn: boolean | null;
  /** 游戏/场景模式组号（0 = 简单开关；非 0 表示当前版本没有该机场景表）。 */
  gameGroup: number | null;
  /** 设备名（0xC9 回包）。与产品库型号不同：用户可能改过广播名。 */
  deviceName: string | null;
  /** 固件版本（0xC6 回包，字节用点连接）。 */
  firmwareVersion: string | null;
  supportsAnc: boolean;
  supportsTimerShutdown: boolean;
  /** 支持直接关机（0xCE）；倒计时到点发的就是它，与定时关机是两件事。 */
  supportsShutdown: boolean;
  supportsInEar: boolean;
  supportsWindNoise: boolean;
  supportsOneToTwo: boolean;
  supportsGameMode: boolean;
  twsLeft: number | null;
  twsRight: number | null;
  boxBattery: number | null;
  charging: boolean;
  /** 充电状态是「插着 USB 线」推断出来的，而不是设备自报（本机 0xF2 无回包）。 */
  chargingByCable: boolean;
  dialectV2: boolean;
  /** 系统音频端点采样率（协议里没有这个值，见 src-tauri/src/audio.rs）。 */
  sampleRateHz: number | null;
  /** 形如「48 kHz · 立体声 · 24 bit」。 */
  audioFormat: string | null;
  /** 命中的系统端点名，供用户核对是不是那只耳机。 */
  audioDevice: string | null;
  /** 客户端倒计时剩余秒数（null = 没在计时）。 */
  countdownSecs: number | null;
  /** 倒计时文案 mm:ss / h:mm:ss。 */
  countdownLabel: string | null;
  /** 是否检测到漫步者 USB 有线音频端点（插着数据线时为 true）。 */
  wiredUsb: boolean;
  /** USB 有线端点的格式文案。 */
  wiredAudioFormat: string | null;
}

/**
 * 当前系统媒体会话（Windows SMTC）。
 *
 * `available=false` 表示没有正在播放/暂停的媒体会话；其余字段没有意义。
 * 播放器可以拒绝控制，所以按钮是否可点以 `can*` 为准。
 */
export interface MediaInfo {
  available: boolean;
  title: string | null;
  artist: string | null;
  album: string | null;
  /** 来源应用 AUMID，例如 Spotify / Edge。 */
  sourceApp: string | null;
  playing: boolean;
  canPlay: boolean;
  canPause: boolean;
  canNext: boolean;
  canPrev: boolean;
  /** 当前播放位置（毫秒）。歌词同步靠它；读不到为 null。 */
  positionMs: number | null;
  /** 当前曲目总时长（毫秒）。 */
  durationMs: number | null;
  /**
   * 读 `positionMs` 时的本地时钟（Unix 毫秒）。
   *
   * 前端用 `positionMs + (Date.now() - capturedAtMs)` 外推当前位置，所以 3 s 一次的
   * 轮询也够用，歌词仍然按毫秒对齐（做法借鉴 oneincase/media-bridge 的 position_at）。
   */
  capturedAtMs: number;
}

/** 一行歌词（与 Rust `lyrics::LyricLine` 对齐）。 */
export interface LyricLine {
  atMs: number;
  text: string;
}

/** 一份歌词（与 Rust `lyrics::Lyrics` 对齐）。 */
export interface Lyrics {
  path: string | null;
  /** 是否有时间轴；false 表示纯文本歌词，只能整段显示。 */
  synced: boolean;
  /** LRC 头部 `[offset:]` 偏移（毫秒）。正值表示歌词整体晚出现。 */
  offsetMs: number;
  /** 来源：`local` / `cache` / `online` / `none`。 */
  source: string;
  lines: LyricLine[];
}

/** 系统音量（与 Rust `volume::VolumeInfo` 对齐）。 */
export interface VolumeInfo {
  /** 0.0 – 1.0。 */
  level: number;
  muted: boolean;
  /** 默认播放端点名（改的就是它）。 */
  device: string | null;
}

/** 一条「动作 → 快捷键」绑定（与 Rust `settings::ShortcutBinding` 对齐）。 */
export interface ShortcutBinding {
  action: string;
  accelerator: string;
}

/** 一个 SMTC 媒体会话（与 Rust `media::MediaSessionInfo` 对齐）。 */
export interface MediaSessionInfo {
  /** 来源 AUMID，如 `SpotifyAB.SpotifyMusic_...!Spotify`。 */
  sourceApp: string;
  /** 面向用户的播放器名（未知时就是 AUMID 截断）。 */
  label: string;
  title: string | null;
  artist: string | null;
  playing: boolean;
  /** 是不是系统当前的「正在播放」会话。 */
  isCurrent: boolean;
  /** 用户是否指定监控它。 */
  preferred: boolean;
}

/** 用户设置（与 Rust `settings::AppSettings` 对齐）。 */
export interface Settings {
  /** 显示/隐藏悬浮窗的全局快捷键，如 Ctrl+Alt+E。 */
  floatingShortcut: string;
  /** 升级源地址（需求 14 预留），留空表示未配置。 */
  updateFeed: string;
  /** 「我的设备」：连上过的耳机（需求 11）。 */
  knownDevices: KnownDevice[];
  /** 主题（需求 15）：`dark` / `light` / `system`。 */
  theme: "dark" | "light" | "system";
  /** 右下角型号水印开关（需求 16），默认开。 */
  watermark: boolean;
  /** 连接后自动切「标准」模式（需求：用户 2026-10-24 第 3 条）。默认开。 */
  autoStandardOnConnect: boolean;
  /** 启动时自动连接「我的设备」里最近一台。默认开。 */
  autoConnectLast: boolean;
  /** 是否已写开机自启（界面以 launch_at_startup_state 的真实注册表值为准）。 */
  launchAtStartup: boolean;
  /** 迷你窗宽度（逻辑像素，280-560）。用户 2026-12-21 第 5 条：迷你窗要能调大小。 */
  floatingWidth: number;
  /** 迷你窗高度（逻辑像素，150-420）。 */
  floatingHeight: number;
  /** 附加快捷键绑定（用户 2026-12-21 第 7 条）。 */
  shortcuts: ShortcutBinding[];
  /** 主题强调色 `#rrggbb`；空串表示用内置配色。 */
  accent: string;
  /** 主窗背景图文件名（配置目录 backgrounds/ 下）；空串表示不用。 */
  mainBackground: string;
  /** 悬浮窗背景图文件名；空串表示保持默认透明。 */
  floatingBackground: string;
  /** 背景图暗化强度 0-90（%）。 */
  backgroundDim: number;
  /** 歌词目录（.lrc 文件所在）；空串表示不启用歌词。 */
  lyricsDir: string;
  /** 两窗都隐藏超过这么多分钟后回收页面资源（0 = 不回收）。 */
  idleReclaimMinutes: number;
  /** 充满电时弹提示。 */
  chargeAlert: boolean;
  /** 指定监控的播放器（AUMID）；空串 = 跟随系统当前会话。 */
  preferredPlayer: string;
  /** 歌词整体偏移微调（毫秒，正值 = 歌词晚出现），加在 LRC 自带 offset 之上。 */
  lyricOffsetMs: number;
  /** 检测到音乐正在播放时，迷你窗自动切到「音乐模式」。 */
  musicModeAuto: boolean;
  /** 本地没有歌词时允许联网取词（只发送歌名与歌手）。 */
  onlineLyrics: boolean;
  /** 随音乐跳动的律动特效。 */
  visualEffects: boolean;
}

/** 一台连过的耳机（与 Rust `settings::KnownDevice` 对齐）。 */
export interface KnownDevice {
  mac: string;
  name: string;
  /** 产品库型号名；查不到为空串。 */
  model: string;
  /** 最近一次连上的 Unix 秒。 */
  lastSeen: number;
}

/** 产品库里的一个型号（与 Rust `commands::ModelInfo` 对齐）。 */
export interface ModelInfo {
  name: string;
  model: string;
  isTws: boolean;
  hasGatt: boolean;
  headsetType: number;
}

/** 升级渠道状态（与 Rust `commands::UpdateInfo` 对齐）。 */
export interface UpdateInfo {
  configured: boolean;
  feedUrl: string;
  currentVersion: string;
}

/**
 * 升级清单里「有新版本」的结果（与 Rust `update::AvailableUpdate` 对齐）。
 *
 * `sha256` 由 Rust 侧校验形状、下载后再核对文件，前端只负责原样回传。
 */
export interface AvailableUpdate {
  version: string;
  notes: string | null;
  url: string;
  sha256: string;
  size: number | null;
}

export interface FoundDevice {
  address: string;
  name: string;
  rssi: number | null;
  known: boolean;
  dialectV2: boolean;
  encryption: number;
  mac: string | null;
}

export const emptyState = (): StateDto => ({
  connected: false,
  model: null,
  batteryPercent: null,
  ancLevel: null,
  ancName: null,
  ancModes: [],
  eqName: null,
  eqPresets: [],
  ancGroup: null,
  eqLevel: null,
  timeOffMinutes: null,
  inEarOn: null,
  oneToTwoOn: null,
  windNoiseOn: null,
  gameOn: null,
  gameGroup: null,
  deviceName: null,
  firmwareVersion: null,
  supportsAnc: false,
  supportsTimerShutdown: false,
  supportsShutdown: false,
  supportsInEar: false,
  supportsWindNoise: false,
  supportsOneToTwo: false,
  supportsGameMode: false,
  twsLeft: null,
  twsRight: null,
  boxBattery: null,
  charging: false,
  chargingByCable: false,
  dialectV2: false,
  sampleRateHz: null,
  audioFormat: null,
  audioDevice: null,
  countdownSecs: null,
  countdownLabel: null,
  wiredUsb: false,
  wiredAudioFormat: null,
});



/**
 * 系统侧 A2DP 能力与采样率。
 *
 * ⚠️ 事实边界：`BluetoothA2dp` 没有公开的 `getCodecStatus()`（对着 android-36 的
 * `android.jar` 用 `javap` 核对过），所以「此刻实际在用哪个编码」系统不开放。
 * 公开 API 只能给出：协商出的**可用编码集合**、**端点支持的采样率**。本对象不谎报当前编码。
 */
export interface CodecStatus {
  available: boolean;
  supportedCodecs: string[];
  connectedDevices: string[];
  sampleRates: number[];
  sampleRateHz: number;
  bitsPerSample: number;
  endpoint: string;
  note: string;
}
