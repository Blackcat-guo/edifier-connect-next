/** 全部 IPC 的唯一出口：组件里不直接 invoke。 */
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { FoundDevice, Settings, StateDto, UpdateInfo } from "./types";

export const scanDevices = (durationMs?: number) =>
  invoke<FoundDevice[]>("scan_devices", { durationMs });

/** `mac` 来自扫描结果的厂商数据，用于精确认出系统音频端点（采样率显示）。 */
export const connectDevice = (address: string, mac?: string | null) =>
  invoke<StateDto>("connect_device", { address, mac: mac ?? null });

export const disconnectDevice = () => invoke<void>("disconnect_device");

export const getState = () => invoke<StateDto>("get_state");

export const refreshState = () => invoke<void>("refresh_state");

/** 第二个参数只有「可调增益」档位才用（0..31）；其它档位传 null/省略。 */
export const setAncLevel = (level: number, progress: number | null = null) =>
  invoke<void>("set_anc_level", { level, progress });

export const setEqLevel = (level: number) => invoke<void>("set_eq_level", { level });

export const setTimeOff = (minutes: number) => invoke<void>("set_time_off", { minutes });

export const cancelTimeOff = () => invoke<void>("cancel_time_off");

export const setInEar = (on: boolean) => invoke<void>("set_in_ear", { on });

export const setOneToTwo = (on: boolean) => invoke<void>("set_one_to_two", { on });

/** 游戏/低延迟模式（协议 0x09）。返回刷新后的状态，便于界面立刻同步。 */
export const setGameMode = (on: boolean) => invoke<StateDto>("set_game_mode", { on });

/** 风噪抑制（协议 0x5D）。按 0xD8[18] bit4 门控。 */
export const setWindNoise = (on: boolean) => invoke<StateDto>("set_wind_noise", { on });

/** 重新查询设备名/固件版本/游戏模式等只读信息。 */
export const refreshDeviceInfo = () => invoke<StateDto>("refresh_device_info");

/** 当前系统媒体会话（Windows SMTC）；没有会话时 available=false。 */
export const getMediaInfo = () => invoke<import("./types").MediaInfo>("get_media_info");

/** 枚举所有 SMTC 媒体会话（识别当前在用的播放器 / 给设置页列候选）。非 Windows 为空表。 */
export const listMediaSessions = () =>
  invoke<import("./types").MediaSessionInfo[]>("list_media_sessions");

/** 跳到指定播放位置（毫秒）。走 SMTC 的 TryChangePlaybackPositionAsync。 */
export const mediaSeek = (positionMs: number) =>
  invoke<void>("media_seek", { positionMs: Math.round(positionMs) });

/** 读系统音量（默认渲染端点）。 */
export const getVolume = () => invoke<import("./types").VolumeInfo>("get_volume");

/** 设置系统音量（0.0 – 1.0）。 */
export const setVolume = (level: number) =>
  invoke<import("./types").VolumeInfo>("set_volume", { level });

/** 系统静音开关。 */
export const setVolumeMuted = (muted: boolean) =>
  invoke<import("./types").VolumeInfo>("set_volume_muted", { muted });

/** 迷你窗窗口度量：当前尺寸、上下限、是否可调整大小。 */
export const floatingMetrics = () =>
  invoke<{
    width: number;
    height: number;
    minWidth: number;
    minHeight: number;
    maxWidth: number;
    maxHeight: number;
    resizable: boolean;
  }>("floating_metrics");

/** 当前这首歌的歌词（本地 .lrc，按标题找）。没配目录或没找到都返回空歌词。 */
export const getLyrics = () => invoke<import("./types").Lyrics>("get_lyrics");

/** 把本地图片复制进配置目录，返回落地文件名（导入背景图用）。 */
export const importBackground = (path: string) =>
  invoke<string>("import_background", { path });

/** 读背景图并返回 data URL；文件不存在返回 null。 */
export const readBackground = (name: string) =>
  invoke<string | null>("read_background", { name });

/** 充满电时由后端推送（只在刚跨到 100% 时发一次）。 */
export const onChargeFull = (cb: () => void): Promise<UnlistenFn> =>
  listen("charge-full", () => cb());

/**
 * 设置被改动时推送（`set_settings` 落盘后广播）。
 *
 * 两个窗口各自持有一份前端 settings：主窗改了背景图/歌词目录/强调色后，
 * 悬浮窗必须靠这个事件才知道要重新渲染。
 */
export const onSettingsChanged = (cb: (s: import("./types").Settings) => void): Promise<UnlistenFn> =>
  listen<import("./types").Settings>("settings-changed", (e) => cb(e.payload));

/** 控制当前媒体会话。`toggle` 按当前状态播放/暂停。 */
export const mediaControl = (action: "toggle" | "play" | "pause" | "next" | "previous") =>
  invoke<void>("media_control", { action });

export const shutdownDevice = () => invoke<void>("shutdown_device");

export const toggleFloating = () => invoke<boolean>("toggle_floating");

/** 切窗口模式：mini 与主窗互斥，只显示一个（托盘菜单走同一条命令）。 */
export const setWindowMode = (mode: "main" | "floating") => invoke<void>("set_window_mode", { mode });

/** 调迷你窗尺寸（用户 2026-12-21 第 5 条）。后端会校验范围并落盘，返回实际生效值。 */
export const setFloatingSize = (width: number, height: number) =>
  invoke<[number, number]>("set_floating_size", { width, height });

/** 开机自启的真实状态（读注册表；安卓恒 false）。 */
export const launchAtStartupState = () => invoke<boolean>("launch_at_startup_state");

/// 客户端倒计时关机（本机计时，到点发 0xCE；与设备侧 setTimeOff 不同）。
export const setCountdown = (minutes: number) => invoke<void>("set_countdown", { minutes });
export const cancelCountdown = () => invoke<void>("cancel_countdown");

/// 倒计时到点已执行软关机时由后端推送。
export const onCountdownFired = (cb: () => void): Promise<UnlistenFn> =>
  listen("countdown-fired", () => cb());

/** 设备状态变化（后台泵每有更新就发一次）。 */
export const onStateChanged = (cb: () => void): Promise<UnlistenFn> =>
  listen("state-changed", () => cb());

export const onDeviceDisconnected = (cb: () => void): Promise<UnlistenFn> =>
  listen("device-disconnected", () => cb());

export const onBleError = (cb: (msg: string) => void): Promise<UnlistenFn> =>
  listen<string>("ble-error", (e) => cb(e.payload));

/** 开机预设（需求 5）：连上耳机自动套用，可锁定 ANC。 */
export interface Preset {
  enabled: boolean;
  ancLevel: number | null;
  eqLevel: number | null;
  lockAnc: boolean;
}

export const getPreset = () => invoke<Preset>("get_preset");
export const setPreset = (preset: Preset) => invoke<Preset>("set_preset", { preset });

/** 用户设置（需求 8 快捷键 / 需求 14 升级源）。 */
export const getSettings = () => invoke<Settings>("get_settings");
export const setSettings = (settings: Settings) => invoke<Settings>("set_settings", { settings });

/** 升级渠道信息（预留，只读配置，不联网）。 */
/// 打开 Windows「声音设置」（核对当前音频端点与格式用）。
export const openSoundSettings = () => invoke<void>("open_sound_settings");

export const getUpdateInfo = () => invoke<UpdateInfo>("get_update_info");

/** 非蓝牙类启动/设置错误（例如快捷键被占用）。 */
export const onAppError = (cb: (msg: string) => void): Promise<UnlistenFn> =>
  listen<string>("app-error", (e) => cb(e.payload));

/** 中性提示（例如「主窗口已收进托盘」）——不是错误，用通知样式显示。 */
export const onAppNotice = (cb: (msg: string) => void): Promise<UnlistenFn> =>
  listen<string>("app-notice", (e) => cb(e.payload));




/** 经典蓝牙链路状态："connected" / "disconnected" / "unknown"。 */
export const linkState = (address: string) => invoke<string>("link_state", { address });

/** 打开 Windows 蓝牙设置（让用户手动连上耳机，系统动作应用不代劳）。 */
export const openBluetoothSettings = () => invoke<void>("open_bluetooth_settings");

/** 「我的设备」：连上过并被记住的耳机，最近一次在前（需求 11）。 */
export const listKnownDevices = () =>
  invoke<import("./types").KnownDevice[]>("list_known_devices");

/** 忘掉一台设备；返回删完后的列表（不存在时后端如实报错）。 */
export const forgetDevice = (mac: string) =>
  invoke<import("./types").KnownDevice[]>("forget_device", { mac });

/** 「支持的型号」检索（产品库 345 条，最多 60 条返回）。 */
export const listSupportedModels = (query?: string) =>
  invoke<import("./types").ModelInfo[]>("list_supported_models", { query: query ?? null });

/**
 * 检查新版本（需求 14）。未配置升级源时返回 null（不是错误）。
 *
 * 只判断「有没有新版本」；安装要用户再点一次，见 `installUpdate`。
 */
export const checkUpdate = () => invoke<import("./types").AvailableUpdate | null>("check_update");

/**
 * 下载 → 校验 sha256 → 启动安装器。返回安装包落地路径。
 *
 * 三个参数原样回传 `checkUpdate` 的结果；Rust 侧会再校验一遍（https / sha256 / 后缀）。
 */
export const installUpdate = (url: string, sha256: string, version: string) =>
  invoke<string>("install_update", { url, sha256, version });


/**
 * 读系统侧 A2DP 编码与采样率。
 *
 * 为什么单独一条命令：协议侧的 `0x91`/`0x48` 在部分固件不回包（本机 Windows 实测如此），
 * Android 的系统 API 才是「此刻实际在用什么编码」的可靠来源。Windows 侧如实返回
 * `available:false`，采样率仍看渲染端点格式。
 */
export const getCodecStatus = () => invoke<import("./types").CodecStatus>("get_codec_status");

/**
 * 开/关常驻通知（需求 10，安卓版专属）。
 *
 * 通知里能切降噪档位并显示采样率；Windows 侧后端会明确报「安卓版专属」。
 */
export const setNotification = (enabled: boolean) =>
  invoke<string>("set_notification", { enabled });

/**
 * 发起系统配对：Android 走 `createBond`（会弹系统配对确认），Windows 只能引导到系统设置。
 */
export const pairDevice = (address: string) => invoke<string>("pair_device", { address });