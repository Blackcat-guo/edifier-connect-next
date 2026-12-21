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
  supportsLdac: boolean;
  supportsLhdc: boolean;
  supportsInEar: boolean;
  supportsWindNoise: boolean;
  supportsOneToTwo: boolean;
  supportsGameMode: boolean;
  twsLeft: number | null;
  twsRight: number | null;
  boxBattery: number | null;
  charging: boolean;
  dialectV2: boolean;
  /** 系统音频端点采样率（协议里没有这个值，见 src-tauri/src/audio.rs）。 */
  sampleRateHz: number | null;
  /** 形如「48 kHz · 立体声 · 24 bit」。 */
  audioFormat: string | null;
  /** 命中的系统端点名，供用户核对是不是那只耳机。 */
  audioDevice: string | null;
  /** 设备自报的采样率档位文案（协议 0x91），如「96 kHz」。 */
  hdSampleRate: string | null;
  /** 该机型的高清档位组号（0x91 回包自带，排障用）。 */
  hdGroup: number | null;
  /** LDAC 档位文案（协议 0x48），如「最高音质」。 */
  ldacMode: string | null;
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
  supportsLdac: false,
  supportsLhdc: false,
  supportsInEar: false,
  supportsWindNoise: false,
  supportsOneToTwo: false,
  supportsGameMode: false,
  twsLeft: null,
  twsRight: null,
  boxBattery: null,
  charging: false,
  dialectV2: false,
  sampleRateHz: null,
  audioFormat: null,
  audioDevice: null,
  hdSampleRate: null,
  hdGroup: null,
  ldacMode: null,
  countdownSecs: null,
  countdownLabel: null,
  wiredUsb: false,
  wiredAudioFormat: null,
});


/// Windows 侧「LDAC 能不能真用」的取证结果（来自后端 `get_ldac_stack`）。
/// 只报事实：Windows 版本、第三方蓝牙音频驱动、系统端点格式；结论由界面按这三条拼。
export interface LdacStack {
  windowsBuild: string | null;
  thirdPartyDrivers: string[];
  endpointFormat: string | null;
  endpointRate: number | null;
  /// 端点绑定的驱动 INF（如 `microsoft_bluetooth_a2dp_src.inf`）。
  endpointDriverInf: string | null;
  /// 端点绑定的驱动服务名（如 `BthA2dpSrc`）。
  endpointDriverService: string | null;
  /// 系统在用的是微软自带 A2DP 栈（只支持 SBC/AAC ⇒ 不可能走 LDAC）。
  inboxA2dpStack: boolean;
}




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