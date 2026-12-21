//! 前端契约：命令名与返回结构。改这里的字段必须同步 `app/src/lib/types.ts`。

use std::sync::Arc;
use std::time::Instant;

use edifier_core::commands;
use edifier_core::frame::Dialect;
use edifier_core::{Session, Snapshot};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tokio::sync::Mutex;

use crate::ble::{BtleLink, Engine, FoundDevice};
use crate::preset::{self, Preset};
use crate::settings::AppSettings;

pub struct AppState {
    pub engine: Arc<Engine>,
    pub session: Arc<Mutex<Option<Session<BtleLink>>>>,
    pub address: Arc<Mutex<Option<String>>>,
    /// 最近连接的型号名（来自产品库，用于界面展示）。
    pub model: Arc<Mutex<Option<String>>>,
    /// 耳机 MAC（来自扫描广播的厂商数据），仅用于匹配系统音频端点（见 audio.rs）。
    pub mac: Arc<Mutex<Option<String>>>,
    /// 开机预设（需求 5）。
    pub preset: Arc<Mutex<Preset>>,
    /// 用户设置：悬浮窗快捷键（需求 8）与升级源（需求 14）。
    pub settings: Arc<Mutex<AppSettings>>,
    /// 配置目录（预设 JSON 落盘位置）。
    pub config_dir: std::path::PathBuf,
    /// 上次因锁定改回 ANC 的时间（冷却用）。
    pub lock_at: Arc<std::sync::Mutex<Option<Instant>>>,
    /// 上次自动重建 BLE 链路的时间（冷却用）。
    ///
    /// 为什么需要它：写音频编码档位（`0x49`）会让耳机重配音频链路，BLE 连接随即失效
    /// （2026-10-23 02:00 实测：写完 0x49 回包正常，之后所有写入报 0x800704C7 →
    /// 0x80000013）。链路死了必须重建，否则界面看起来「连着」但一条命令都发不出去。
    pub relink_at: Arc<std::sync::Mutex<Option<Instant>>>,
    /// 客户端倒计时关机（需求 6 的软实现，见 timer.rs）。
    pub countdown: Arc<Mutex<Option<crate::timer::Countdown>>>,
    /// 迷你窗当前尺寸（逻辑像素）。用标准库锁：`show_floating_only` 是同步函数，
    /// 托盘菜单与窗口命令都会调它，那里拿不到 tokio 的 async 锁。
    pub floating_dims: Arc<std::sync::Mutex<(u32, u32)>>,
    /// 满电提示的「上膛」标记：未满电时为 true，跨到 100% 时消耗掉并发一次事件。
    pub charge_alert_armed: Arc<std::sync::Mutex<bool>>,
    /// 两窗都隐藏的起始时刻（用于「托盘-only 定时回收页面资源」）。
    pub idle_since: Arc<std::sync::Mutex<Option<Instant>>>,
}

/// 给前端的设备状态（camelCase，与 types.ts 一一对应）。
#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct StateDto {
    pub connected: bool,
    pub model: Option<String>,
    pub battery_percent: Option<u8>,
    pub anc_level: Option<u8>,
    pub anc_group: Option<u8>,
    pub eq_level: Option<u8>,
    pub time_off_minutes: Option<u16>,
    pub in_ear_on: Option<bool>,
    pub one_to_two_on: Option<bool>,
    pub wind_noise_on: Option<bool>,
    /// 游戏/低延迟是否开启（只有场景组 0 的机型有值）。依据 `0x08/0x09` 回包。
    pub game_on: Option<bool>,
    /// 游戏/场景模式组号（`0x08` 回包 `payload[0]`）。非 0 表示该机型是场景表机型，
    /// 当前版本没有场景表，不提供切换。
    pub game_group: Option<u8>,
    /// 设备名（`0xC9` 回包，UTF-8）。与产品库型号名不同：用户可能改过广播名。
    pub device_name: Option<String>,
    /// 固件版本（`0xC6` 回包，字节用点连接）。
    pub firmware_version: Option<String>,
    pub supports_anc: bool,
    pub supports_timer_shutdown: bool,
    /// 支持「直接关机」`0xCE`（能力位 `0xD8` 字节 10 bit0）。
    ///
    /// 与 `supports_timer_shutdown` 是两件事：定时关机（`0xD1`）能设不等于能立刻关机。
    /// 倒计时到点发的就是 `0xCE`，所以门控必须用这一位，不能拿定时位顶替。
    pub supports_shutdown: bool,
    pub supports_in_ear: bool,
    pub supports_wind_noise: bool,
    pub supports_one_to_two: bool,
    /// 游戏/低延迟能力位（`0xD8[17] bit6`）。真机 W820NB 为 true。
    pub supports_game_mode: bool,
    pub tws_left: Option<u8>,
    pub tws_right: Option<u8>,
    pub box_battery: Option<u8>,
    pub charging: bool,
    /// 充电状态是不是「插着 USB 线」推断出来的（而不是设备自报）。
    ///
    /// 本机 W820NB 实测 `0xF2`（设备状态/充电位）**无回包**，所以拿不到设备自报的充电位；
    /// 而插着数据线时耳机确实在被充电。界面上要把这两件事分开说，不能让用户以为
    /// 是设备告诉我们的。
    pub charging_by_cable: bool,
    pub dialect_v2: bool,
    /// 系统音频端点的采样率（需求 9）。协议里没有「当前采样率」命令，
    /// 只能读系统端点格式，语义边界见 `audio.rs` 顶部说明。
    pub sample_rate_hz: Option<u32>,
    /// 形如「48 kHz · 立体声 · 24 bit」，没读到就是 None（界面显示未知，不编造）。
    pub audio_format: Option<String>,
    /// 命中的系统端点友好名，便于用户核对是不是他以为的那只耳机。
    pub audio_device: Option<String>,
    /// 客户端倒计时剩余秒数（None = 没有在计时）。
    pub countdown_secs: Option<u32>,
    /// 倒计时文案 mm:ss（前端不再实现一套格式化）。
    pub countdown_label: Option<String>,
    /// 是否检测到漫步者 USB 有线音频端点（即插着数据线）。需求 3 的可观测证据：
    /// 该值只表示「线插着」，不表示「能通过 USB 控制耳机」——后者本机型不支持。
    pub wired_usb: bool,
    /// USB 有线端点的格式文案（如「48 kHz · 立体声 · 16 bit」）。
    pub wired_audio_format: Option<String>,
    /// 当前降噪档位的中文名（按设备自报的 `ncGroupIndex` 查官方档位表）。
    /// 名字表未收录该组号时为 `None`，界面显示数字而不是编一个名字。
    pub anc_name: Option<String>,
    /// 当前音效档位的中文名（按 `eqGroupIndex` 查官方档位表）。
    pub eq_name: Option<String>,
    /// 该机型可选的降噪档位（含「是否带可调增益」），供界面直接渲染按钮。
    pub anc_modes: Vec<AncModeDto>,
    /// 该机型可选的音效档位。
    pub eq_presets: Vec<EqPresetDto>,
}

/// 一档降噪模式（前端渲染用）。
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AncModeDto {
    pub level: u8,
    pub name: String,
    /// 该档带可调增益（官方 0–31）：界面要额外给一个增益滑杆。
    pub adjustable_gain: bool,
}

/// 一档音效（前端渲染用）。
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EqPresetDto {
    pub level: u8,
    pub name: String,
}

fn to_dto(
    snap: &Snapshot,
    dialect: Dialect,
    connected: bool,
    model: Option<String>,
    mac: Option<&str>,
    countdown: Option<(u32, String)>,
) -> StateDto {
    let caps = snap.capabilities.as_ref();
    // MAC 来自广播（`FoundDevice.mac`），用来在多个渲染端点里精确认出这只耳机；
    // 没有 MAC 时 `audio::find_best` 退化为「A2DP 接口优先」，见 audio.rs 注释。
    let audio = crate::audio::current(model.as_deref(), mac);
    let wired = crate::audio::wired_usb();
    // 降噪/音效名字与可选项一律按设备自报的组号查官方档位表（core::tables）。
    // 组号还没读到时表为空，界面就只显示数字——不拿别的机型的表冒充。
    let anc_group = snap.anc_group;
    // 音效组号来自 `0xD8` 能力位的 `payload[13]`，与降噪组号不同源。
    let eq_group = caps.map(|c| c.eq_group_index).filter(|g| *g != 0);
    let anc_modes: Vec<AncModeDto> = anc_group
        .map(|g| {
            edifier_core::tables::anc_modes(g)
                .into_iter()
                .map(|m| AncModeDto {
                    level: m.level,
                    name: m.name.to_string(),
                    adjustable_gain: m.adjustable_gain,
                })
                .collect()
        })
        .unwrap_or_default();
    let eq_presets: Vec<EqPresetDto> = eq_group
        .map(|g| {
            edifier_core::tables::eq_presets(g)
                .into_iter()
                .map(|p| EqPresetDto {
                    level: p.level,
                    name: p.name.to_string(),
                })
                .collect()
        })
        .unwrap_or_default();
    StateDto {
        connected,
        sample_rate_hz: audio.as_ref().map(|a| a.sample_rate),
        audio_format: audio.as_ref().map(|a| a.summary()),
        audio_device: audio.map(|a| a.device),
        countdown_secs: countdown.as_ref().map(|(s, _)| *s),
        countdown_label: countdown.map(|(_, l)| l),
        // 有线端点是独立事实：插着线就有，和蓝牙链路是否活着无关。
        wired_usb: wired.is_some(),
        wired_audio_format: wired.as_ref().map(|w| w.summary()),
        anc_name: anc_group
            .zip(snap.anc_level)
            .and_then(|(g, l)| edifier_core::tables::anc_name(g, l))
            .map(str::to_string),
        eq_name: eq_group
            .zip(snap.eq_level)
            .and_then(|(g, l)| edifier_core::tables::eq_name(g, l))
            .map(str::to_string),
        anc_modes,
        eq_presets,
        model,
        battery_percent: snap.battery_percent,
        anc_level: snap.anc_level,
        anc_group: snap.anc_group,
        eq_level: snap.eq_level,
        time_off_minutes: snap.time_off,
        in_ear_on: snap.in_ear_on,
        one_to_two_on: snap.one_to_two_on,
        wind_noise_on: snap.wind_noise_on,
        game_on: snap.game_on,
        game_group: snap.game.map(|g| g.group),
        device_name: snap.device_name.clone(),
        firmware_version: snap.firmware_version.clone(),
        supports_anc: caps.map(|c| c.supports_anc()).unwrap_or(false),
        supports_timer_shutdown: caps.map(|c| c.is_support_timer_shutdown).unwrap_or(false),
        supports_shutdown: caps.map(|c| c.is_support_shutdown).unwrap_or(false),
        supports_in_ear: caps.map(|c| c.is_support_in_ear).unwrap_or(false),
        supports_wind_noise: caps.map(|c| c.is_support_wind_noise).unwrap_or(false),
        supports_one_to_two: caps.map(|c| c.is_support_one_to_two).unwrap_or(false),
        supports_game_mode: caps.map(|c| c.is_support_game_mode).unwrap_or(false),
        tws_left: snap.device_state.map(|s| s.left),
        tws_right: snap.device_state.map(|s| s.right),
        box_battery: snap.device_state.map(|s| s.battery),
        // 设备自报优先；拿不到（本机 0xF2 无回包）且插着 USB 线时，按「正在充电」显示，
        // 但用 `charging_by_cable` 标出这是推断值。
        charging: snap.device_state.map(|s| s.charging).unwrap_or(false) || wired.is_some(),
        charging_by_cable: snap.device_state.is_none() && wired.is_some(),
        dialect_v2: matches!(dialect, Dialect::V2),
    }
}

/// 扫描附近可识别的 Edifier 设备。
#[tauri::command]
pub async fn scan_devices(state: State<'_, AppState>, duration_ms: Option<u64>) -> Result<Vec<FoundDevice>, String> {
    state.engine.scan(duration_ms.unwrap_or(6000)).await
}

/// 经典蓝牙链路状态：`"connected"` / `"disconnected"` / `"unknown"`。
///
/// 用于区分「耳机没配对」和「配对了但链路没建立」——后者在插着 USB 线时是常态
/// （实测 Win32 `fConnected=false`，于是 RFCOMM 建链必然 0x8007277C）。
#[tauri::command]
pub async fn link_state(address: String) -> Result<String, String> {
    #[cfg(windows)]
    {
        let mac =
            winble::parse_mac(&address).ok_or_else(|| format!("地址格式不认识：{address}"))?;
        return match winble::rfcomm::classic_connected(mac) {
            Some(true) => Ok("connected".into()),
            Some(false) => Ok("disconnected".into()),
            None => Ok("unknown".into()),
        };
    }
    // Android 的「经典链路是否建立」由系统侧决定，应用看不到；返回 unknown 而不是猜。
    #[cfg(not(windows))]
    {
        let _ = address;
        Ok("unknown".into())
    }
}

/// 打开 Windows 的蓝牙设置页，让用户手动把耳机连上（系统级动作，应用无权代劳）。
#[tauri::command]
pub async fn open_bluetooth_settings() -> Result<(), String> {
    #[cfg(windows)]
    {
        std::process::Command::new("cmd")
            .args(["/c", "start", "", "ms-settings:bluetooth"])
            .spawn()
            .map(|_| ())
            .map_err(|e| format!("打开蓝牙设置失败：{e}"))
    }
    #[cfg(not(windows))]
    {
        Err("当前平台未实现：仅 Windows 提供蓝牙设置入口".into())
    }
}

/// 系统侧 A2DP 能力与采样率（Android 有公开 API，Windows 没有）。
///
/// 为什么需要它：协议侧的 `0x91`（HD 编码档）与 `0x48`（LDAC 档）在部分固件上**不回包**
/// （本机 Windows 真机实测如此），应用层已不再自动查询这两条（见 `core/src/session.rs`）。
/// Android 侧走系统公开 API（`AudioManager` 的 A2DP 输出端点），能在没有回包时也知道
/// 「端点支持哪些采样率、协商出哪些编码」；Windows 侧没有等价 API，返回 `available=false`。
///
/// ⚠️ 事实边界（对着 `android-36/android.jar` 的 `javap` 输出核对过）：
/// `BluetoothA2dp` **没有公开的 `getCodecStatus()`**，所以「此刻实际在用哪个编码」拿不到。
/// 公开 API 只能给出「支持的编码集合」和「端点支持的采样率」，因此本命令**不谎报当前编码**。
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CodecStatus {
    /// 是否读到了端点信息（读不到时其余字段没有意义）。
    pub available: bool,
    /// 手机与这副耳机协商出的可用编码集合（如 `["SBC", "AAC", "LDAC"]`）。
    pub supported_codecs: Vec<String>,
    /// 已连接的 A2DP 设备名。
    pub connected_devices: Vec<String>,
    /// A2DP 输出端点支持的采样率（Hz，升序）。
    pub sample_rates: Vec<u32>,
    /// 端点支持的采样率上限（最接近「能跑多高」的值；0 = 未知）。
    pub sample_rate_hz: u32,
    /// 位深（公开 API 没有直接字段；蓝牙 A2DP 通行 16 bit）。
    pub bits_per_sample: u32,
    /// 端点名（如 `EDIFIER W820NB 双金标版`）。
    pub endpoint: String,
    /// 说清这次读到了什么、没读到什么。
    pub note: String,
}

#[tauri::command]
pub async fn get_codec_status() -> Result<CodecStatus, String> {
    #[cfg(target_os = "android")]
    {
        let handle = tauri_plugin_blebridge::bridge()
            .ok_or_else(|| "Android BLE 桥尚未注册（插件初始化失败）".to_string())?;
        #[derive(serde::Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Raw {
            available: bool,
            supported_codecs: Vec<String>,
            connected_devices: Vec<String>,
            sample_rates: Vec<u32>,
            sample_rate_hz: u32,
            bits_per_sample: u32,
            endpoint: String,
            note: String,
        }
        let raw: Raw = handle
            .run_mobile_plugin("codecStatus", serde_json::json!({}))
            .map_err(|e| format!("读取系统 A2DP 能力失败：{e}"))?;
        Ok(CodecStatus {
            available: raw.available,
            supported_codecs: raw.supported_codecs,
            connected_devices: raw.connected_devices,
            sample_rates: raw.sample_rates,
            sample_rate_hz: raw.sample_rate_hz,
            bits_per_sample: raw.bits_per_sample,
            endpoint: raw.endpoint,
            note: raw.note,
        })
    }
    #[cfg(not(target_os = "android"))]
    {
        Ok(CodecStatus {
            available: false,
            supported_codecs: Vec::new(),
            connected_devices: Vec::new(),
            sample_rates: Vec::new(),
            sample_rate_hz: 0,
            bits_per_sample: 0,
            endpoint: String::new(),
            note: "Windows 不公开 A2DP 编码状态 API；本机采样率取自渲染端点格式（见状态卡）".into(),
        })
    }
}

/// 当前系统媒体会话（Windows SMTC）。没有媒体在播放时返回 `available=false`。
///
/// 这是「桌面歌词」的前置能力（需求 17）：先能稳定读到歌名/歌手/播放状态，
/// 再谈歌词来源。Android 侧暂不提供（返回不可用）。
///
/// `preferred` 来自 `settings.preferredPlayer`：指定了播放器就优先读它，
/// 没指定（空串）跟随系统当前会话。见 `media::pick_session` 的回落规则。
#[tauri::command]
pub async fn get_media_info(
    state: State<'_, AppState>,
) -> Result<crate::media::MediaInfo, String> {
    let preferred = state.settings.lock().await.preferred_player.clone();
    Ok(crate::media::snapshot(&preferred).await)
}

/// 列出当前所有 SMTC 媒体会话：识别「现在正在用哪个播放器」，也给设置页当候选。
///
/// 只读枚举，不改变任何会话状态。非 Windows 返回空表。
#[tauri::command]
pub async fn list_media_sessions(
    state: State<'_, AppState>,
) -> Result<Vec<crate::media::MediaSessionInfo>, String> {
    let preferred = state.settings.lock().await.preferred_player.clone();
    Ok(crate::media::list_sessions(&preferred).await)
}

/// 读当前这首歌的歌词（悬浮窗歌词显示，用户 2026-12-21 第 5 条）。
///
/// 四级回退，`source` 字段告诉界面这一份是从哪来的：
/// 1. `local` —— 设置里的歌词目录（用户自己放的，最可信）
/// 2. `cache` —— 之前联网取到并落盘的
/// 3. `online` —— 刚联网取到（网易云 → LRCLIB），并已落盘
/// 4. 都没有 → 空歌词（`source` 为 `none`），界面显示歌名而不是假歌词
///
/// 联网只在 1、2 都未命中且设置允许时发生；只发送歌名与歌手。
#[tauri::command]
pub async fn get_lyrics(state: State<'_, AppState>) -> Result<crate::lyrics::Lyrics, String> {
    let (dir, preferred, online_ok, config_dir) = {
        let s = state.settings.lock().await;
        (
            s.lyrics_dir.clone(),
            s.preferred_player.clone(),
            s.online_lyrics,
            state.config_dir.to_path_buf(),
        )
    };
    let info = crate::media::snapshot(&preferred).await;
    let Some(title) = info.title.clone() else {
        return Ok(crate::lyrics::Lyrics::default());
    };
    let artist = info.artist.clone();

    // ① 本地目录
    let local_dir = dir.trim();
    if !local_dir.is_empty() {
        let path = std::path::PathBuf::from(local_dir);
        if path.is_dir() {
            let hit = crate::lyrics::load(&path, &title, artist.as_deref());
            if !hit.lines.is_empty() {
                return Ok(hit.with_source("local"));
            }
        }
        // 目录不存在不再报错：下面还有缓存与联网两级，报错只会让界面弹红条。
    }

    // ② 缓存
    if let Some(hit) = crate::lyrics_online::from_cache(&config_dir, &title, artist.as_deref()) {
        return Ok(hit.with_source("cache"));
    }

    // ③ 联网（用户可在设置里关掉）
    if !online_ok {
        return Ok(crate::lyrics::Lyrics::default());
    }
    let cfg = config_dir.clone();
    let t = title.clone();
    let a = artist.clone();
    let dur = info.duration_ms;
    let fetched = tokio::task::spawn_blocking(move || {
        crate::lyrics_online::fetch_online(&cfg, &t, a.as_deref(), dur)
    })
    .await
    .ok()
    .flatten();
    Ok(match fetched {
        Some(hit) => hit.with_source("online"),
        None => crate::lyrics::Lyrics::default(),
    })
}

/// 把一张本地图片复制进配置目录的 `backgrounds/`，返回落地文件名。
///
/// 为什么要复制而不是直接用原路径：原文件可能被移动/删除，界面就会突然失去背景。
/// 复制到自己的目录里，卸载应用时一起清掉。
#[tauri::command]
pub async fn import_background(
    state: State<'_, AppState>,
    path: String,
) -> Result<String, String> {
    let src = std::path::PathBuf::from(path.trim());
    if !src.is_file() {
        return Err(format!("不是文件：{}", src.display()));
    }
    let ext = src
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .ok_or_else(|| "图片没有扩展名，无法判断格式".to_string())?;
    const ALLOWED: [&str; 5] = ["png", "jpg", "jpeg", "webp", "bmp"];
    if !ALLOWED.contains(&ext.as_str()) {
        return Err(format!("只支持 png/jpg/webp/bmp，收到 .{ext}"));
    }
    let bytes = std::fs::read(&src).map_err(|e| format!("读图片失败：{e}"))?;
    // 20 MB 上限：背景图不需要更大，太大只会让窗口启动变慢。
    if bytes.len() > 20 * 1024 * 1024 {
        return Err(format!(
            "图片太大（{:.1} MB），请用 20 MB 以内的图",
            bytes.len() as f64 / 1048576.0
        ));
    }
    let dir = state.config_dir.join("backgrounds");
    std::fs::create_dir_all(&dir).map_err(|e| format!("创建背景目录失败：{e}"))?;
    // 用内容哈希命名：同一张图重复导入不会堆垃圾，不同图也不会互相覆盖。
    let digest = {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        bytes.hash(&mut h);
        h.finish()
    };
    let name = format!("{digest:016x}.{ext}");
    std::fs::write(dir.join(&name), &bytes).map_err(|e| format!("保存背景图失败：{e}"))?;
    Ok(name)
}

/// 读背景图并返回 data URL（前端直接塞 `background-image`）。
///
/// 不走 `asset:` 协议：那需要额外开权限与作用域，data URL 对几 MB 的图完全够用，
/// 也不用担心路径穿越。
#[tauri::command]
pub async fn read_background(
    state: State<'_, AppState>,
    name: String,
) -> Result<Option<String>, String> {
    if name.trim().is_empty() {
        return Ok(None);
    }
    // 只接受自己写进去的命名格式，杜绝 `../` 之类的路径穿越。
    let safe = name
        .chars()
        .all(|c| c.is_ascii_hexdigit() || c == '.');
    if !safe || name.contains("..") {
        return Err(format!("背景图文件名不合法：{name}"));
    }
    let path = state.config_dir.join("backgrounds").join(&name);
    let bytes = match std::fs::read(&path) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("读背景图失败：{e}")),
    };
    let mime = match path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .as_deref()
    {
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        Some("bmp") => "image/bmp",
        _ => "application/octet-stream",
    };
    use base64::Engine as _;
    let encoded = base64::engine::general_purpose::STANDARD.encode(&bytes);
    Ok(Some(format!("data:{mime};base64,{encoded}")))
}

/// 控制当前媒体会话：`toggle` / `play` / `pause` / `next` / `previous`。
///
/// 播放器可以拒绝（例如直播流没有「下一首」），拒绝时返回中文错误，不假装成功。
#[tauri::command]
pub async fn media_control(action: String, state: State<'_, AppState>) -> Result<(), String> {
    let preferred = state.settings.lock().await.preferred_player.clone();
    crate::media::control(&action, &preferred).await
}

/// 跳到指定播放位置（进度条拖动）。
#[tauri::command]
pub async fn media_seek(
    position_ms: u64,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let preferred = state.settings.lock().await.preferred_player.clone();
    crate::media::seek(position_ms, &preferred).await
}

/// 迷你窗的窗口度量：当前尺寸、上下限、是否可调整大小。
/// 给设置页显示「能拖到多大」与测试断言用。
#[tauri::command]
pub fn floating_metrics(app: AppHandle) -> Result<crate::floating::FloatingMetrics, String> {
    crate::floating::metrics(&app).ok_or_else(|| "悬浮窗当前不存在".to_string())
}

/// 读系统音量（默认渲染端点）。
#[tauri::command]
pub async fn get_volume() -> Result<crate::volume::VolumeInfo, String> {
    crate::volume::read().await
}

/// 设置系统音量（0.0 – 1.0）。
#[tauri::command]
pub async fn set_volume(level: f32) -> Result<crate::volume::VolumeInfo, String> {
    crate::volume::set_level(level).await
}

/// 系统静音开关。
#[tauri::command]
pub async fn set_volume_muted(muted: bool) -> Result<crate::volume::VolumeInfo, String> {
    crate::volume::set_muted(muted).await
}

/// 开/关常驻通知（需求 10：通知栏切降噪 + 显示采样率）。
///
/// 只有 Android 有常驻通知；Windows 侧如实报错，不假装成功。
#[tauri::command]
pub async fn set_notification(enabled: bool) -> Result<String, String> {
    #[cfg(target_os = "android")]
    {
        let handle = tauri_plugin_blebridge::bridge()
            .ok_or_else(|| "Android BLE 桥尚未注册（插件初始化失败）".to_string())?;
        let action = if enabled { "start" } else { "stop" };
        handle
            // 显式给返回类型：这个插件方法不返回数据，用 `()` 明确住，
            // 否则 Android 目标会触发 `dependency_on_unit_never_type_fallback` 硬错误。
            .run_mobile_plugin::<()>("notification", serde_json::json!({ "action": action }))
            .map_err(|e| format!("操作通知失败：{e}"))?;
        Ok(if enabled {
            "常驻通知已开启".to_string()
        } else {
            "常驻通知已关闭".to_string()
        })
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = enabled;
        Err("Windows 没有常驻通知（该能力是安卓版专属）".into())
    }
}

/// 发起系统配对（Android 走 `createBond`；Windows 只能打开系统设置让用户手动配对）。
#[tauri::command]
pub async fn pair_device(address: String) -> Result<String, String> {
    #[cfg(target_os = "android")]
    {
        let handle = tauri_plugin_blebridge::bridge()
            .ok_or_else(|| "Android BLE 桥尚未注册（插件初始化失败）".to_string())?;
        #[derive(serde::Deserialize)]
        struct Raw {
            bonded: bool,
            note: String,
        }
        let raw: Raw = handle
            .run_mobile_plugin("bond", serde_json::json!({ "address": address }))
            .map_err(|e| format!("发起配对失败：{e}"))?;
        if raw.bonded {
            Ok(if raw.note.is_empty() {
                "已配对".to_string()
            } else {
                raw.note
            })
        } else {
            Err(if raw.note.is_empty() {
                "配对未完成".to_string()
            } else {
                raw.note
            })
        }
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = address;
        Err("Windows 上请在系统蓝牙设置里配对（应用无权代替系统完成配对）。已为你打开蓝牙设置页。".into())
    }
}

/// 重新连上次用过的耳机（托盘「重新连接」用）。
///
/// 不新增状态：地址与 MAC 就在 `AppState` 里（上一次连接成功后留下的）。
/// 没连过任何设备时返回明确错误，不静默什么都不做。
#[tauri::command]
pub async fn reconnect_last(app: AppHandle) -> Result<(), String> {
    // `app.state()` 借的是 `State<'_>`，先绑到局部变量上再取锁，避免临时值被提前释放。
    let inner = app.state::<AppState>();
    let address = inner.address.lock().await.clone();
    let mac = inner.mac.lock().await.clone();
    let address = address.ok_or_else(|| String::from("还没连过任何耳机，先到主窗口搜索并连接"))?;
    connect_impl(app.clone(), inner.inner(), address, mac)
        .await
        .map(|_| ())
}
/// 连接并做首轮查询（能力位 → ANC → 电量 → EQ）。
#[tauri::command]
pub async fn connect_device(
    app: AppHandle,
    state: State<'_, AppState>,
    address: String,
    // 前端从扫描结果里带过来的耳机 MAC（12 位十六进制）；缺省时只按 A2DP 接口匹配音频端点。
    mac: Option<String>,
) -> Result<StateDto, String> {
    connect_impl(app, state.inner(), address, mac).await
}

/// 连接实现。拆成独立函数是为了让「启动时自动连回上次那台」（需求 2 的「开机」部分，
/// 见 `lib.rs` 的 setup）复用同一套逻辑，不必去构造一个假的 `State`。
pub async fn connect_impl(
    app: AppHandle,
    state: &AppState,
    address: String,
    mac: Option<String>,
) -> Result<StateDto, String> {
    // 已经连着同一台就别重连。
    //
    // 为什么需要这一条：耳机被本应用占用 GATT 会话后**会停止广播**，此时再调一次
    // connect_device 必然扫不到它（实测 02:35：前端重复点「连接」→ 报「没找到 SPP 服务」，
    // 界面看起来像连不上，其实一直连着）。幂等返回当前快照才是符合直觉的行为。
    {
        let guard = state.session.lock().await;
        let same = state
            .address
            .lock()
            .await
            .as_deref()
            .map(|a| a.eq_ignore_ascii_case(&address))
            .unwrap_or(false);
        if let Some(s) = guard.as_ref() {
            if same && s.is_connected() {
                let model = state.model.lock().await.clone();
                let mac_now = state.mac.lock().await.clone();
                let countdown = current_countdown(state).await;
                return Ok(to_dto(
                    s.snapshot(),
                    s.dialect(),
                    s.is_connected(),
                    model,
                    mac_now.as_deref(),
                    countdown,
                ));
            }
        }
    }

    // 硬超时：两层传输（BLE 两轮 18s+8s，再退经典 SPP）叠加起来可能接近半分钟，
    // 加上系统层面的等待就会变成「点了连接一直转」。给用户一个明确的失败上限，
    // 比无限等待更接近可用（用户反馈第 1 条「BLE 通道老是不可用」很大程度是这个体感）。
    const CONNECT_BUDGET: std::time::Duration = std::time::Duration::from_secs(45);
    let connected = tokio::time::timeout(CONNECT_BUDGET, state.engine.connect(&address)).await;
    let (link, dialect, encryption, model) = match connected {
        Ok(result) => result.map_err(|e| {
            // 插着 USB-C 数据线时，本机型（W820NB）会把音频切到 USB、经典蓝牙链路起不来
            // （实测 RFCOMM 查询报 0x8007277C、标准 SPP 口 COM5 打开超时）。
            //
            // 但**插线时 BLE 仍然可用**（2026-10-22 19:04 / 23:30 两次实测：广播
            // CC:14:B0:1E:96:0E「EDIFIER BLE」，GATT 连上后 0xD8/0xCC/0xD0 都有回包）。
            // 所以这时的「连不上」不是「插线导致不能控」，而是「此刻没扫到耳机广播」——
            // 耳机休眠、正被别的设备占用、或刚写完音频编码档位正在重配音频链路都会这样。
            // 文案必须写成可操作的建议，不能再说「拔线才能控」（那是错的）。
            if crate::audio::wired_usb().is_some() {
                format!(
                    "{e}\n已检测到 USB 有线音频端点。插线时经典蓝牙链路不可用，但蓝牙低功耗\
                     控制通道是可用的——现在的失败原因是没扫到耳机广播（耳机休眠、被其它设备\
                     占用、或刚切换过音频编码都需要几秒）。请点「重新搜索」；仍失败就在蓝牙\
                     设置里确认耳机在线，或把耳机重新开机。"
                )
            } else {
                e.to_string()
            }
        })?,
        Err(_) => {
            return Err(format!(
                "连接超时（45 秒）：没扫到耳机的控制通道。常见原因：耳机没开机／已连到手机\
                 或其它电脑／刚切换过音频编码还在重配。请把耳机开机、断开其它主机的蓝牙\
                 后再试（{address}）。"
            ))
        }
    };
    let link_for_flush = link.clone();
    let mut session = Session::new(link, dialect, encryption);
    session
        .initial_queries()
        .map_err(|e| format!("下发查询失败：{e}"))?;
    crate::ble::flush(link_for_flush, &mut session).await;
    let mut guard = state.session.lock().await;
    *guard = Some(session);
    *state.address.lock().await = Some(address.clone());
    *state.model.lock().await = Some(model.clone());
    *state.mac.lock().await = mac.clone();

    // 先把首轮回包（含 0xD8）解析进快照，否则下面读到的 `capabilities` 还是 None，
    // ANC 组号/音效组号都会是空，预设会被误判成「该机型不支持」而跳过。
    session_pump_first(&mut guard);

    // 需求 5：连上就套用音效预设。
    // 档位要按**设备自报的音效组号**校验：不同组的档位语义不同（组 1 只有
    // 经典/流行/古典/摇滚 四档），不校验就会把越界档位发给设备、静默无效。
    let preset = state.preset.lock().await.clone();
    if let (Some(eq), Some(s)) = (preset.want_eq(), guard.as_mut()) {
        let group = s
            .snapshot()
            .capabilities
            .as_ref()
            .map(|c| c.eq_group_index)
            .unwrap_or(0);
        if group == 0 {
            eprintln!("[preset] 还没读到音效组号，跳过音效预设 {eq}");
        } else if edifier_core::tables::eq_name(group, eq).is_none() {
            eprintln!("[preset] 音效组 {group} 没有档位 {eq}（官方档位表里查不到），未下发");
        } else if let Err(e) = s.execute(&commands::eq_set(eq)) {
            eprintln!("[preset] 下发音效预设失败：{e}");
        }
    }

    // 需求 2 + 3（用户 2026-10-24 第 2、3 条）：
    //   · 开机预设里的 ANC 档位（`preset.want_anc()`）连上就套用；
    //   · 没配预设、且用户开着「连上后自动标准模式」时，切回该组表里
    //     「标准/降噪关/关闭」那一档（`core::tables::anc_default_level`）。
    // 两者都不做时保持设备原样——不擅自改用户状态。
    //
    // 档位字节一定要按**设备自报的组号**校验：组 13（本机）是 1 标准 / 2 降噪 /
    // 3 环境声模式；组 6 的 1 却是「标准」而 2 是「深度降噪」。
    // 组号还没读到时（group == 0）一律不发——猜组号是错的。
    {
        let group = guard.as_ref().and_then(|s| s.snapshot().anc_group).unwrap_or(0);
        if group != 0 {
            let auto_standard = state.settings.lock().await.auto_standard_on_connect;
            let wanted = preset
                .want_anc()
                .or_else(|| if auto_standard { edifier_core::tables::anc_default_level(group) } else { None });
            match wanted {
                Some(level) => {
                    let known = edifier_core::tables::anc_name(group, level);
                    if known.is_none() {
                        eprintln!(
                            "[preset] ANC 组 {group} 没有档位 {level}（官方档位表里查不到），未下发"
                        );
                    } else if let Some(s) = guard.as_mut() {
                        // 带可调增益的那一档要把增益一起发，否则设备会停在 0。
                        let progress = edifier_core::tables::anc_modes(group)
                            .into_iter()
                            .find(|m| m.level == level && m.adjustable_gain)
                            .map(|_| 16u8);
                        if let Err(e) =
                            s.execute(&commands::anc_set(s.dialect(), group, level, progress))
                        {
                            eprintln!("[preset] 下发 ANC 档位失败：{e}");
                        }
                    }
                }
                None => eprintln!("[preset] 该机型 ANC 组 {group} 没有「标准」类档位，保持设备原样"),
            }
        } else {
            eprintln!("[preset] 还没读到 ANC 组号，跳过自动档位");
        }
    }

    // 能力位已在上面 `session_pump_first` 消费掉，后台泵**看不到**那次 Capabilities 更新
    // （`updates.contains(Capabilities)` 永远为假）。所以设备信息/游戏状态的补查
    // 必须在这里显式排队：漏掉这一步的现场表现就是「连上了但设备名/固件版本/游戏模式一直是空」。
    // 这里只排队不 flush：连接返回后再由后台泵逐条发出，避免把连接时长再拉长几秒。
    {
        if let Some(s) = guard.as_mut() {
            if let Err(e) = s.capability_queries() {
                eprintln!("[caps] 补查排队失败：{e}");
            }
        }
    }

    // 记进「我的设备」（需求 11）：只记真的连上并读到型号的，连不上不留垃圾条目。
    {
        let record = crate::settings::KnownDevice {
            // 身份用耳机自报的经典 MAC（BLE 广播地址在部分机型上与它不同，不能当身份）。
            mac: mac.clone().unwrap_or_else(|| address.clone()),
            name: if model.is_empty() { address.clone() } else { model.clone() },
            model: model.clone(),
            last_seen: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0),
        };
        let mut guard = state.settings.lock().await;
        let mut next = guard.clone();
        next.remember_device(record);
        if let Err(e) = crate::settings::save(&state.config_dir, &next) {
            // 记住设备失败不该毁掉一次成功连接，但要留痕（不静默）。
            eprintln!("[devices] 保存「我的设备」失败：{e}");
        } else {
            *guard = next;
        }
    }

    // 让前端立刻拿到一次状态，不必等 ticker。
    let snapshot = {
        // 先泵一轮，把设备可能已经回的通知收进来。
        let Some(s) = guard.as_mut() else {
            return Err("会话意外丢失".into());
        };
        let _ = app.emit("state-changed", ());
        to_dto(
            s.snapshot(),
            s.dialect(),
            s.is_connected(),
            Some(model),
            mac.as_deref(),
            current_countdown(state).await,
        )
    };
    Ok(snapshot)
}

#[tauri::command]
pub async fn disconnect_device(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let mut guard = state.session.lock().await;
    *guard = None;
    // 倒计时必须一起清掉：后台泵的到期检查在 `if let Some(session)` 里，
    // 断开时不清就会「静默过期」，等下次连上第一条 tick 立刻发 0xCE 把耳机断掉。
    let cancelled = state.countdown.lock().await.take().is_some();
    let addr = state.address.lock().await.take();
    if let Some(addr) = addr {
        state.engine.disconnect(&addr).await;
    }
    if cancelled {
        app.emit("countdown-cancelled", ()).ok();
    }
    app.emit("state-changed", ()).ok();
    Ok(())
}

/// 读当前快照（前端首帧与轮询都会用）。
#[tauri::command]
pub async fn get_state(state: State<'_, AppState>) -> Result<StateDto, String> {
    let mut guard = state.session.lock().await;
    let Some(s) = guard.as_mut() else {
        // 未连接也要报「有线音频端点」：这正是用户需要知道的信息
        // （插着线时蓝牙链路常常不通，界面必须先说清这一点，而不是等连接失败才说）。
        let mut dto = StateDto::default();
        if let Some(w) = crate::audio::wired_usb() {
            dto.wired_usb = true;
            dto.wired_audio_format = Some(w.summary());
            // 插着线就是在充电：未连接时也要把充电状态说清楚（用户 2026-12-21 第 2 条）。
            dto.charging = true;
            dto.charging_by_cable = true;
        }
        return Ok(dto);
    };
    s.pump();
    let model = state.model.lock().await.clone();
    let mac = state.mac.lock().await.clone();
    Ok(to_dto(
        s.snapshot(),
        s.dialect(),
        s.is_connected(),
        model,
        mac.as_deref(),
        current_countdown(&state).await,
    ))
}

/// 主动刷新：把常用状态再查一遍。
#[tauri::command]
pub async fn refresh_state(state: State<'_, AppState>) -> Result<(), String> {
    let mut guard = state.session.lock().await;
    let Some(s) = guard.as_mut() else {
        return Err("尚未连接设备".into());
    };
    s.initial_queries().map_err(|e| e.to_string())?;
    // 游戏/风噪/入耳/双设备这些补查依赖能力位，能力位可能已在快照里（刷新时不必等新回包）。
    s.capability_queries().map_err(|e| e.to_string())
}

/// 把会话里已排队的回包解析进快照（只做一次 pump，不额外发帧）。
fn session_pump_first(guard: &mut Option<Session<crate::ble::BtleLink>>) {
    if let Some(s) = guard.as_mut() {
        s.pump();
    }
}

/// 立刻把待发帧送出去、把回包解析进快照，返回成功收到回包的条数。
///
/// 为什么需要它：`s.execute()` 只是把帧排进队列，真正发送要等后台泵下一拍
/// （300 ms）+ 一个回包窗口。用户点「降噪」后前端立刻 `sync()`，读到的是**改之前**
/// 的档位，界面看着像没反应；再等一次 `state-changed` 才跳过去，体感就是「切模式慢」。
/// 写命令自己走一遍收发，界面拿到的就是设备确认后的值。
///
/// 与后台泵一样松锁做 I/O：不重复「持锁等网络」那个把 `get_state` 一起堵住的老毛病。
async fn flush_now(state: &AppState) -> usize {
    let drained = {
        let mut guard = state.session.lock().await;
        guard.as_mut().map(|s| {
            let link = s.link_mut().clone();
            let frames = link.take_pending();
            (link, frames)
        })
    };
    let Some((link, frames)) = drained else {
        return 0;
    };
    if frames.is_empty() {
        return 0;
    }
    let (replies, ok, _dead) = crate::ble::send_pending(link, frames).await;
    let mut guard = state.session.lock().await;
    if let Some(s) = guard.as_mut() {
        for wire in replies {
            s.push_rx(&wire);
        }
        s.pump();
    }
    ok
}

/// 用当前会话快照构造前端 DTO（写操作后立刻回给界面用）。
async fn dto_now(state: &AppState, s: &mut Session<crate::ble::BtleLink>) -> StateDto {
    let model = state.model.lock().await.clone();
    let mac = state.mac.lock().await.clone();
    to_dto(
        s.snapshot(),
        s.dialect(),
        s.is_connected(),
        model,
        mac.as_deref(),
        current_countdown(state).await,
    )
}

/// 主动补查设备信息/开关状态（名称、版本、游戏模式、风噪、入耳、双设备等）。
///
/// 只按能力位发查询，不碰任何设置类命令；用于「设备信息 → 刷新」按钮。
#[tauri::command]
pub async fn refresh_device_info(state: State<'_, AppState>) -> Result<StateDto, String> {
    {
        let mut guard = state.session.lock().await;
        let Some(s) = guard.as_mut() else {
            return Err("尚未连接设备".into());
        };
        s.capability_queries().map_err(|e| e.to_string())?;
    }
    // 松锁再收发：这条查询要等好几个回包窗口，持锁等会把界面其它调用一起堵住。
    let ok = flush_now(&state).await;
    if ok == 0 {
        return Err("设备信息查询没有发出或没有回包：链路可能已断开，应用会自动重连".into());
    }
    let mut guard = state.session.lock().await;
    let Some(s) = guard.as_mut() else {
        return Err("尚未连接设备".into());
    };
    Ok(dto_now(&state, s).await)
}

/// 切换游戏/低延迟模式（`0x09`，载荷 `[sceneIndex]`）。
///
/// 证据：`D8Bean.B17Bean.isSupportGameMode`（`0xD8[17] bit6`）与
/// `CommandManager.queryGameState/setSceneModeState`（product_connect 版）。
/// 只支持 `groupIndex == 0` 的简单开关机型；带场景表的机型语义未取证，直接拒绝，
/// 不拿一个猜的档位去改设备。
#[tauri::command]
pub async fn set_game_mode(state: State<'_, AppState>, on: bool) -> Result<StateDto, String> {
    let mut guard = state.session.lock().await;
    let Some(s) = guard.as_mut() else {
        return Err("尚未连接设备".into());
    };
    let caps = s
        .snapshot()
        .capabilities
        .clone()
        .ok_or_else(|| "还没读到设备能力位（0xD8），请先刷新设备信息".to_string())?;
    if !caps.is_support_game_mode {
        return Err("该机型未声明支持游戏模式（0xD8 字节 17 bit6=false），未发送命令".into());
    }
    let group = s
        .snapshot()
        .game
        .map(|g| g.group)
        .ok_or_else(|| "还没读到游戏模式状态（0x08 回包），请先刷新设备信息".to_string())?;
    if group != 0 {
        return Err(format!(
            "该机型使用场景模式组 {group}，当前版本没有该机的场景表，未发送命令"
        ));
    }
    s.execute(&commands::game_set(u8::from(on), None))
        .map_err(|e| e.to_string())?;
    drop(guard);
    if flush_now(&state).await == 0 {
        return Err("游戏模式命令没有发出或没有回包：链路可能已断开，应用会自动重连".into());
    }
    let mut guard = state.session.lock().await;
    let Some(s) = guard.as_mut() else {
        return Err("尚未连接设备".into());
    };
    Ok(dto_now(&state, s).await)
}

/// 风噪抑制开关（`0x5D`，载荷 `[0|1]`）。按 `0xD8[18] bit4` 门控。
#[tauri::command]
pub async fn set_wind_noise(state: State<'_, AppState>, on: bool) -> Result<StateDto, String> {
    let mut guard = state.session.lock().await;
    let Some(s) = guard.as_mut() else {
        return Err("尚未连接设备".into());
    };
    if !s
        .snapshot()
        .capabilities
        .as_ref()
        .is_some_and(|c| c.is_support_wind_noise)
    {
        return Err("该机型未声明支持风噪抑制设置（0xD8 字节 18 bit4=false），未发送命令".into());
    }
    s.execute(&commands::wind_noise_set(on))
        .map_err(|e| e.to_string())?;
    drop(guard);
    if flush_now(&state).await == 0 {
        return Err("风噪命令没有发出或没有回包：链路可能已断开，应用会自动重连".into());
    }
    let mut guard = state.session.lock().await;
    let Some(s) = guard.as_mut() else {
        return Err("尚未连接设备".into());
    };
    Ok(dto_now(&state, s).await)
}

/// 打开 Windows「声音设置」，便于核对当前音频端点与格式。
///
/// Windows 的 A2DP 编码由系统驱动决定，应用无法更改；这里只给出系统落点，
/// 不替用户改注册表、不静默失败。
#[tauri::command]
pub fn open_sound_settings() -> Result<(), String> {
    #[cfg(windows)]
    {
        std::process::Command::new("cmd")
            .args(["/c", "start", "", "ms-settings:sound"])
            .spawn()
            .map(|_| ())
            .map_err(|e| format!("打开声音设置失败：{e}"))
    }
    #[cfg(not(windows))]
    {
        Err("当前平台未实现：仅 Windows 提供声音设置入口".into())
    }
}

/// 设置 ANC 档位。组号取自已读到能力位（组表决定档位语义）。
///
/// `progress` 只对「带可调增益」的那一档有意义（官方 0–31）；不给时：
/// 该档表里标了 `adjustable_gain` 就默认 16（官方滑杆中位），其余档位传 None。
#[tauri::command]
pub async fn set_anc_level(
    state: State<'_, AppState>,
    level: u8,
    progress: Option<u8>,
) -> Result<(), String> {
    let mut guard = state.session.lock().await;
    let Some(s) = guard.as_mut() else {
        return Err("尚未连接设备".into());
    };
    let group = s.snapshot().anc_group.unwrap_or(0);
    if group == 0 {
        return Err("还没读到该机型的 ANC 组号，请先刷新".into());
    }
    // 组表里没有的档位直接拒绝：乱发档位字节会落到设备上未知的分支。
    if edifier_core::tables::anc_name(group, level).is_none() {
        return Err(format!("该机型的降噪组 {group} 没有档位 {level}"));
    }
    let adjustable = edifier_core::tables::anc_modes(group)
        .into_iter()
        .any(|m| m.level == level && m.adjustable_gain);
    let progress = match (adjustable, progress) {
        (true, Some(p)) if p <= 31 => Some(p),
        (true, Some(p)) => return Err(format!("可调增益范围是 0-31，收到 {p}")),
        (true, None) => Some(16),
        (false, Some(_)) => None,
        (false, None) => None,
    };
    let cmd = commands::anc_set(s.dialect(), group, level, progress);
    s.execute(&cmd).map_err(|e| e.to_string())?;
    drop(guard);
    // 立刻走一轮收发：前端拿到的是设备确认后的档位，不必等后台泵下一拍。
    if flush_now(&state).await == 0 {
        eprintln!("[anc] 档位 {level} 已排队但没有回包（链路可能正忙）");
    }
    // 用户在本应用里主动选档位，等于告诉「锁定」这一档才是目标值。
    //
    // 不同步这一步的话，开了「锁定降噪档位」之后每一次手动切换都会在 2 s 内被泵
    // 改回预设值——用户看到的就是「点了没反应」（2026-12-21 真机复现：预设锁定
    // 1「标准」，点「环境声模式」2 s 后自动跳回「标准」）。锁定要防的是「在耳机上
    // 按键切走」，不是「用户在应用里主动换」。
    {
        let mut preset = state.preset.lock().await;
        if preset.enabled && preset.lock_anc && preset.anc_level != Some(level) {
            let mut next = preset.clone();
            next.anc_level = Some(level);
            if let Err(e) = crate::preset::save(&state.config_dir, &next) {
                eprintln!("[preset] 跟随手动切档更新锁定值失败：{e}");
            } else {
                *preset = next;
            }
        }
    }
    Ok(())
}

#[tauri::command]
pub async fn set_eq_level(state: State<'_, AppState>, level: u8) -> Result<(), String> {
    let mut guard = state.session.lock().await;
    let Some(s) = guard.as_mut() else {
        return Err("尚未连接设备".into());
    };
    // 与降噪同一套规矩：组表里没有的档位不发。
    //
    // 为什么必须校验：EQ 档位名与档位集合**随机型**变（本机 W820NB 的 eq_group=1 只有
    // 0..3 = 经典/流行/古典/摇滚）。旧版前端硬编码 5 档并会发 4（「自定义」），
    // 设备根本没有那个档位——用户看到的就是「音效预设有问题」（2026-10-24 反馈）。
    let group = s.snapshot().capabilities.as_ref().map(|c| c.eq_group_index).unwrap_or(0);
    if group == 0 {
        return Err("该机型未声明 EQ 档位组（设备能力位里 eqGroupIndex=0）".into());
    }
    if edifier_core::tables::eq_name(group, level).is_none() {
        let names = edifier_core::tables::eq_presets(group)
            .into_iter()
            .map(|p| format!("{}={}", p.level, p.name))
            .collect::<Vec<_>>()
            .join(" / ");
        return Err(format!("该机型的音效组 {group} 没有档位 {level}，可选：{names}"));
    }
    s.execute(&commands::eq_set(level)).map_err(|e| e.to_string())?;
    drop(guard);
    if flush_now(&state).await == 0 {
        eprintln!("[eq] 档位 {level} 已排队但没有回包（链路可能正忙）");
    }
    Ok(())
}

/// 定时关机（设备侧 `0xD1`）。单位未确证（文档 §9），先按「分钟」下发。
///
/// 必须先看能力位：`supports_timer_shutdown` 为 false 的机型发这条只会静默无效，
/// 用户点完按钮看不到任何变化——按项目约定「静默 no-op 是缺陷」，这里直接报错。
#[tauri::command]
pub async fn set_time_off(state: State<'_, AppState>, minutes: u16) -> Result<(), String> {
    if minutes == 0 {
        return Err("定时关机分钟数必须大于 0".into());
    }
    let mut guard = state.session.lock().await;
    let Some(s) = guard.as_mut() else {
        return Err("尚未连接设备".into());
    };
    let supports = s
        .snapshot()
        .capabilities
        .as_ref()
        .map(|c| c.is_support_timer_shutdown)
        .unwrap_or(false);
    if !supports {
        return Err("该机型未声明支持定时关机（0xD8 能力位 timer_shutdown=false），未发送命令".into());
    }
    s.execute(&commands::time_off_set(minutes))
        .map_err(|e| e.to_string())?;
    drop(guard);
    // 发出后立刻冲一轮并读快照：不这样做界面要等到下一次后台泵才看到新值，
    // 用户会以为「点了没反应」又点一次。
    let _ = flush_now(&state).await;
    Ok(())
}

#[tauri::command]
pub async fn cancel_time_off(state: State<'_, AppState>) -> Result<(), String> {
    let mut guard = state.session.lock().await;
    let Some(s) = guard.as_mut() else {
        return Err("尚未连接设备".into());
    };
    s.execute(&commands::time_off_cancel())
        .map_err(|e| e.to_string())?;
    drop(guard);
    let _ = flush_now(&state).await;
    Ok(())
}

#[tauri::command]
pub async fn set_in_ear(state: State<'_, AppState>, on: bool) -> Result<(), String> {
    let mut guard = state.session.lock().await;
    let Some(s) = guard.as_mut() else {
        return Err("尚未连接设备".into());
    };
    // 能力位门控：0xD8 的 [17] bit2 明确报不支持时就别发帧。
    // 直接发会「看着成功、其实设备忽略」——§7.12「静默 no-op 是缺陷」。
    // 本机 W820NB 双金标实测 in_ear=false，所以这条分支是真会走到的。
    if !s.snapshot().capabilities.as_ref().is_some_and(|c| c.is_support_in_ear) {
        return Err("该机型未声明支持入耳检测（0xD8 能力位 in_ear=false），未发送命令".into());
    }
    s.execute(&commands::in_ear_set(0, u8::from(on)))
        .map_err(|e| e.to_string())?;
    drop(guard);
    if flush_now(&state).await == 0 {
        eprintln!("[in-ear] 已排队但没有回包（链路可能正忙）");
    }
    Ok(())
}

#[tauri::command]
pub async fn set_one_to_two(state: State<'_, AppState>, on: bool) -> Result<(), String> {
    let mut guard = state.session.lock().await;
    let Some(s) = guard.as_mut() else {
        return Err("尚未连接设备".into());
    };
    // 能力位已取证：`0xD8[20] bit7`（APK `D8Bean.B20Bean.isSupportOnDragTwo`）。
    // 本机 W820NB 该位为 0——旧版无条件展示开关，按下去设备根本不响应，属静默 no-op。
    if !s
        .snapshot()
        .capabilities
        .as_ref()
        .is_some_and(|c| c.is_support_one_to_two)
    {
        return Err(
            "该机型未声明支持双设备连接（0xD8 字节 20 bit7=false），未发送命令".into(),
        );
    }
    if on {
        eprintln!("[one-to-two] 开启请求：能力位已声明支持，下发 0x7D");
    }
    s.execute(&commands::one_to_two_set(None, u8::from(on)))
        .map_err(|e| e.to_string())?;
    drop(guard);
    if flush_now(&state).await == 0 {
        eprintln!("[one-to-two] 已排队但没有回包（链路可能正忙）");
    }
    Ok(())
}

/// 软关机（发完设备会断开）。
///
/// 门控用 `is_support_shutdown`（`0xD8` 字节 10 bit0），不是 `is_support_timer_shutdown`：
/// 「能设定时」不等于「能立刻关」。不支持时拒发，避免按钮点下去什么都不发生。
#[tauri::command]
pub async fn shutdown_device(state: State<'_, AppState>) -> Result<(), String> {
    let mut guard = state.session.lock().await;
    let Some(s) = guard.as_mut() else {
        return Err("尚未连接设备".into());
    };
    let supports = s
        .snapshot()
        .capabilities
        .as_ref()
        .map(|c| c.is_support_shutdown)
        .unwrap_or(false);
    if !supports {
        return Err("该机型未声明支持直接关机（0xD8 字节 10 bit0=false），未发送命令".into());
    }
    s.execute(&commands::shutdown()).map_err(|e| e.to_string())?;
    drop(guard);
    // 关机命令发完设备就断，回包可能收不到；这里只是把帧推出去，失败不报错。
    let _ = flush_now(&state).await;
    Ok(())
}

/// 悬浮窗（迷你模式）与屏幕右边缘、任务栏上沿之间留的空白（逻辑像素）。
///
/// 用户要求「迷你模式距离窗口右边以及菜单栏下面都要有一点距离」，所以不贴边。
const FLOATING_GAP: f64 = 14.0;

/// 把悬浮窗的**内容区**定到给定尺寸。
///
/// 第一次 `show()` 之前设置时，本机实测（2026-10-27）会多出 30 px；
/// `show()` 之后再设一次就正确落在目标值。两次都设，既保证首帧不越界，也保证后续稳定。
fn apply_floating_size(win: &tauri::WebviewWindow, w: u32, h: u32) {
    if let Err(e) = win.set_size(tauri::Size::Logical(tauri::LogicalSize::new(
        f64::from(w),
        f64::from(h),
    ))) {
        eprintln!("[floating] 设置尺寸失败：{e}");
    }
}

/// 当前生效的迷你窗尺寸。
///
/// 尺寸存在 `AppState.floating_dims`（普通 Mutex，不用 async 锁）：`show_floating_only`
/// 是同步函数，被托盘菜单与窗口命令共用，拿不到 tokio 锁。
fn floating_dims(app: &AppHandle) -> (u32, u32) {
    app.try_state::<AppState>()
        .map(|st| *st.floating_dims.lock().unwrap())
        .unwrap_or((
            crate::settings::DEFAULT_FLOATING_W,
            crate::settings::DEFAULT_FLOATING_H,
        ))
}

/// 把悬浮窗摆到主显示器**工作区**的右下角。
///
/// 用 `work_area` 而不是 `size`：工作区天然扣掉任务栏，所以「菜单栏下面留一点距离」自动成立，
/// 任务栏挪到显示器上方/侧边时也不会把窗口盖住。
fn place_floating(app: &AppHandle, win: &tauri::WebviewWindow) -> Result<(), String> {
    let Some(monitor) = app.primary_monitor().map_err(|e| e.to_string())? else {
        // 拿不到显示器信息时保持系统给的默认位置，不硬摆一个可能是错的位置。
        return Ok(());
    };
    let area = monitor.work_area();
    let size = win.outer_size().map_err(|e| e.to_string())?;
    let gap = (FLOATING_GAP * monitor.scale_factor()).round() as i32;
    let x = area.position.x + area.size.width as i32 - size.width as i32 - gap;
    let y = area.position.y + area.size.height as i32 - size.height as i32 - gap;
    win.set_position(tauri::Position::Physical(tauri::PhysicalPosition { x, y }))
        .map_err(|e| format!("摆放悬浮窗失败：{e}"))
}

/// 只显示迷你窗、把主窗藏起来（需求 6：两扇窗同时只留一扇）。
///
/// 悬浮窗由启动配置创建，**不能在这里按需重建**：同步命令在主线程里调
/// `WebviewWindowBuilder::build` 会阻塞（2026-10-27 实测页面挂起）。
/// 因此前端把 ✕ 改成 hide，而不是 close，保证窗口对象一直在。
fn show_floating_only(app: &AppHandle) -> Result<bool, String> {
    // 空闲回收可能已经把窗口销毁了：先按配置重建，再走正常的显示流程。
    crate::reclaim::ensure_window(app, crate::reclaim::FLOATING, false);
    let Some(win) = app.get_webview_window("floating") else {
        // 刚发起重建时窗口还没建好（主线程排队）。这不是错误：告诉调用方「稍后再看」。
        eprintln!("[floating] 窗口正在重建，稍后自动显示");
        return Ok(true);
    };
    // 用户 2026-12-21：悬浮窗要能拖动改大小（最小 300×168、最大 560×420）。
    // 每次显示都重申一次约束：窗口可能刚被空闲回收重建过。
    crate::floating::apply_limits(&win);
    // 显式定尺寸：只靠 tauri.conf.json 时本机实测会出现「配置 184、运行时 154」的漂移，
    // 媒体行会被挤到窗口外。show 前后各设一次，见 `apply_floating_size` 注释。
    let (w, h) = floating_dims(app);
    apply_floating_size(&win, w, h);
    win.show().map_err(|e| format!("显示迷你窗失败：{e}"))?;
    apply_floating_size(&win, w, h);
    if let Err(e) = place_floating(app, &win) {
        eprintln!("[floating] {e}");
    }
    let _ = win.set_focus();
    if let Some(main) = app.get_webview_window("main") {
        // 藏主窗失败不算致命（用户仍能看到迷你窗），但要留痕。
        if let Err(e) = main.hide() {
            eprintln!("[floating] 隐藏主窗失败：{e}");
        }
    }
    Ok(true)
}

/// 只显示主窗、把迷你窗藏起来。
fn show_main_only(app: &AppHandle) -> Result<bool, String> {
    // 同 `show_floating_only`：窗口可能已被空闲回收销毁，先重建。
    crate::reclaim::ensure_window(app, crate::reclaim::MAIN, false);
    let Some(main) = app.get_webview_window("main") else {
        eprintln!("[main] 窗口正在重建，稍后自动显示");
        return Ok(true);
    };
    main.show().map_err(|e| format!("显示主窗失败：{e}"))?;
    #[cfg(desktop)]
    let _ = main.unminimize();
    let _ = main.set_focus();
    if let Some(floating) = app.get_webview_window("floating") {
        if let Err(e) = floating.hide() {
            eprintln!("[main] 隐藏迷你窗失败：{e}");
        }
    }
    Ok(true)
}

/// 显示/隐藏悬浮窗（电量 + 采样率）。显示前先摆到右下角。
///
/// 显示时会把主窗藏起来——需求 6：两扇窗互斥，靠按钮或托盘来回切。
#[tauri::command]
pub fn toggle_floating(app: AppHandle) -> Result<bool, String> {
    let win = app
        .get_webview_window("floating")
        .ok_or_else(|| "悬浮窗未创建（请重启应用）".to_string())?;
    let visible = win.is_visible().map_err(|e| e.to_string())?;
    if visible {
        win.hide().map_err(|e| e.to_string())?;
        // 藏掉迷你窗后把主窗还回来，否则用户会对着空桌面找不到应用。
        show_main_only(&app)?;
        Ok(false)
    } else {
        show_floating_only(&app)
    }
}

/// 窗口模式：`"main"` 显示主窗、`"floating"` 显示迷你窗（两者互斥）。
///
/// 主窗「迷你模式」按钮、迷你窗「主窗口」按钮、托盘菜单都走这一条，
/// 保证三处行为一致（需求 6）。
#[tauri::command]
pub fn set_window_mode(app: AppHandle, mode: String) -> Result<(), String> {
    match mode.as_str() {
        "main" => show_main_only(&app).map(|_| ()),
        "floating" => show_floating_only(&app).map(|_| ()),
        other => Err(format!("未知窗口模式：{other}（只接受 main / floating）")),
    }
}

/// 调整迷你窗尺寸并记住（用户 2026-12-21 第 5 条：迷你窗要能自己调大小）。
///
/// 只改尺寸不动位置：用户可能已经把迷你窗拖到了别处，跟着重摆会打断他。
#[tauri::command]
pub async fn set_floating_size(
    app: AppHandle,
    state: State<'_, AppState>,
    width: u32,
    height: u32,
) -> Result<(u32, u32), String> {
    use crate::settings::{FLOATING_H_RANGE, FLOATING_W_RANGE};
    if !(FLOATING_W_RANGE.0..=FLOATING_W_RANGE.1).contains(&width) {
        return Err(format!(
            "迷你窗宽度必须在 {}-{} 之间，收到 {width}",
            FLOATING_W_RANGE.0, FLOATING_W_RANGE.1
        ));
    }
    if !(FLOATING_H_RANGE.0..=FLOATING_H_RANGE.1).contains(&height) {
        return Err(format!(
            "迷你窗高度必须在 {}-{} 之间，收到 {height}",
            FLOATING_H_RANGE.0, FLOATING_H_RANGE.1
        ));
    }

    let win = app
        .get_webview_window("floating")
        .ok_or_else(|| "悬浮窗未创建（请重启应用）".to_string())?;
    apply_floating_size(&win, width, height);
    *state.floating_dims.lock().unwrap() = (width, height);

    // 落盘：下次启动与下次显示迷你窗都按这个尺寸来。
    // 保存失败只记日志——尺寸已经生效，不该因为写盘失败就把界面回退。
    let mut settings = state.settings.lock().await.clone();
    settings.floating_width = width;
    settings.floating_height = height;
    if let Err(e) = crate::settings::save(&state.config_dir, &settings) {
        eprintln!("[floating] 保存尺寸失败：{e}");
    } else {
        *state.settings.lock().await = settings;
    }
    Ok((width, height))
}


/// 读开机预设（需求 5）。
#[tauri::command]
pub async fn get_preset(state: State<'_, AppState>) -> Result<Preset, String> {
    Ok(state.preset.lock().await.clone())
}

/// 写开机预设：先校验再落盘，最后才替换内存值（避免半成品）。
#[tauri::command]
pub async fn set_preset(state: State<'_, AppState>, preset: Preset) -> Result<Preset, String> {
    preset.validate()?;
    preset::save(&state.config_dir, &preset)?;
    *state.preset.lock().await = preset.clone();
    Ok(preset)
}

/// 读用户设置（需求 8/14）。
#[tauri::command]
pub async fn get_settings(state: State<'_, AppState>) -> Result<AppSettings, String> {
    Ok(state.settings.lock().await.clone())
}


/// 开机自启的**真实**状态（读注册表，不读我们自己的配置文件）。
///
/// 为什么不直接信 `settings.launch_at_startup`：用户可能用其它工具删掉了 Run 值，
/// 或者换了安装路径。界面按这个值显示开关，才不会「显示开着其实没开」。
#[tauri::command]
pub async fn launch_at_startup_state() -> Result<bool, String> {
    Ok(crate::autostart::is_enabled())
}
/// 「我的设备」列表（需求 11）：连上过并被记住的耳机，最近一次在前。
#[tauri::command]
pub async fn list_known_devices(
    state: State<'_, AppState>,
) -> Result<Vec<crate::settings::KnownDevice>, String> {
    Ok(state.settings.lock().await.known_devices.clone())
}

/// 从「我的设备」里移除一台；不存在就如实报错，不假装删掉了。
#[tauri::command]
pub async fn forget_device(state: State<'_, AppState>, mac: String) -> Result<Vec<crate::settings::KnownDevice>, String> {
    let mut guard = state.settings.lock().await;
    let mut next = guard.clone();
    if !next.forget_device(&mac) {
        return Err(format!("「我的设备」里没有 {mac}"));
    }
    crate::settings::save(&state.config_dir, &next)?;
    *guard = next.clone();
    Ok(next.known_devices)
}

/// 「支持的型号」检索（需求 11）：来自产品库 345 条，按型号/名称模糊匹配，最多 60 条。
///
/// 返回的是**产品库事实**（型号名、是否 TWS、是否有 GATT 三元组），不是「我们的功能清单」。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelInfo {
    pub name: String,
    pub model: String,
    pub is_tws: bool,
    pub has_gatt: bool,
    pub headset_type: u8,
}

#[tauri::command]
pub async fn list_supported_models(query: Option<String>) -> Result<Vec<ModelInfo>, String> {
    // 产品库是编译期内置的常量表（core ProductDb::shared，进程内只解析一次）。
    let db = edifier_core::product::ProductDb::shared();
    let needle = query.unwrap_or_default().trim().to_lowercase();
    let mut out = Vec::new();
    for p in db.all() {
        if !needle.is_empty()
            && !p.name.to_lowercase().contains(&needle)
            && !p.model.to_lowercase().contains(&needle)
        {
            continue;
        }
        out.push(ModelInfo {
            name: p.name.clone(),
            model: p.model.clone(),
            is_tws: p.is_tws,
            has_gatt: p.gatt().is_some(),
            headset_type: p.headset_type,
        });
        if out.len() >= 60 {
            break;
        }
    }
    Ok(out)
}

/// 写用户设置。
///
/// 顺序：校验 → 落盘 → 改注册 → 才替换内存值。改注册失败时**回滚磁盘与快捷键**，
/// 否则会出现「界面显示新键、实际还是旧键」的谎报（§7 静默 no-op 是缺陷）。
#[tauri::command]
pub async fn set_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: AppSettings,
) -> Result<AppSettings, String> {
    settings.validate()?;
    let old = state.settings.lock().await.clone();
    crate::settings::save(&state.config_dir, &settings)?;

    let shortcut_changed = settings.floating_shortcut != old.floating_shortcut
        || settings.shortcuts != old.shortcuts;
    if shortcut_changed {
        if let Err(e) = crate::register_shortcuts(&app, &settings) {
            let rollback = crate::register_shortcuts(&app, &old);
            crate::settings::save(&state.config_dir, &old).ok();
            return Err(match rollback {
                Ok(()) => format!("{e}（已恢复原快捷键 {}）", old.floating_shortcut),
                Err(r) => format!("{e}；恢复原快捷键也失败：{r}"),
            });
        }
    }

    // 开机自启（需求 2）：只在用户改了开关时才动注册表。
    // 失败要回滚，理由同快捷键：不能出现「界面显示开了、实际没开」。
    //
    // 回滚必须**连快捷键一起退**：前面可能已经把新快捷键注册上去了，
    // 只回滚磁盘会留下「界面显示旧键、实际按新键才响应」的反向谎报。
    if settings.launch_at_startup != old.launch_at_startup {
        if let Err(e) = crate::autostart::apply(settings.launch_at_startup) {
            crate::settings::save(&state.config_dir, &old).ok();
            let mut note = String::new();
            if shortcut_changed {
                if let Err(r) = crate::register_shortcuts(&app, &old) {
                    note = format!("；快捷键也没能退回 {}：{r}", old.floating_shortcut);
                }
            }
            return Err(format!("{e}（设置未改动{note}）"));
        }
    }

    *state.settings.lock().await = settings.clone();
    // 两个窗口各自持有一份前端 settings。主窗改了设置（背景图、歌词目录、强调色）后
    // 悬浮窗不会自己知道，必须广播一次——否则「设置了却不生效」看起来就是 bug。
    app.emit("settings-changed", settings.clone()).ok();
    Ok(settings)
}

/// 系统当前是不是浅色外观。只给「切换主题」快捷键在 `system` 档下判断用：
/// 前端 `applyTheme` 才是真正的解析者，这里只在后端需要一个当前值时才查。
pub fn system_prefers_light() -> bool {
    #[cfg(windows)]
    {
        use winreg::enums::HKEY_CURRENT_USER;
        use winreg::RegKey;
        // `AppsUseLightTheme`：0 = 深色，1 = 浅色；键不存在时按深色处理（与默认主题一致）。
        RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize")
            .and_then(|k| k.get_value::<u32, _>("AppsUseLightTheme"))
            .map(|v| v == 1)
            .unwrap_or(false)
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// 升级渠道信息（需求 14 预留）。只回配置与版本，不做网络请求——
/// 真正的下载/校验留给后续版本，界面据此显示「未配置 / 已配置」而不是假装检查成功。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub configured: bool,
    pub feed_url: String,
    pub current_version: String,
}

#[tauri::command]
pub async fn get_update_info(state: State<'_, AppState>) -> Result<UpdateInfo, String> {
    let s = state.settings.lock().await.clone();
    let feed = s.resolved_update_feed().to_string();
    Ok(UpdateInfo {
        // 内置默认源也算「已配置」：否则界面会说「未配置」而实际上一直在检查本仓库。
        configured: !feed.is_empty(),
        feed_url: feed,
        current_version: env!("CARGO_PKG_VERSION").to_string(),
    })
}



/// 当前倒计时（剩余秒数 + 文案）。过期但尚未被泵执行时仍返回 0 / `00:00`，
/// 由泵负责真正发 `0xCE`（见 lib.rs）。
async fn current_countdown(state: &AppState) -> Option<(u32, String)> {
    let guard = state.countdown.lock().await;
    guard.as_ref().map(|c| {
        let now = Instant::now();
        (c.remaining_secs(now), c.label(now))
    })
}

/// 设置客户端倒计时关机（需求 6 软实现）。
///
/// 与 `set_time_off`（设备侧 `0xD1`）语义不同：这条由本机计时，到点发 `0xCE`。
/// 之所以不依赖设备侧定时：`0xD1` 的单位未确证、也没有回包可校验（见 timer.rs）。
#[tauri::command]
pub async fn set_countdown(
    app: AppHandle,
    state: State<'_, AppState>,
    minutes: u16,
) -> Result<(), String> {
    let c = crate::timer::Countdown::new(minutes, Instant::now())?;
    *state.countdown.lock().await = Some(c);
    app.emit("state-changed", ()).ok();
    Ok(())
}

/// 取消客户端倒计时。
#[tauri::command]
pub async fn cancel_countdown(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let had = state.countdown.lock().await.take();
    if had.is_none() {
        return Err("当前没有在计时的倒计时".into());
    }
    app.emit("state-changed", ()).ok();
    Ok(())
}

/// 检查新版本（需求 14）。未配置升级源时返回 `null`，不当作错误。
///
/// 只做「有没有新版本」的判断，不下载、不安装：安装必须由用户再点一次确认。
#[tauri::command]
pub async fn check_update(
    state: State<'_, AppState>,
) -> Result<Option<crate::update::AvailableUpdate>, String> {
    let feed = state.settings.lock().await.resolved_update_feed().to_string();
    if feed.is_empty() {
        return Err("升级源为空：请在设置里填写 https:// 地址，或恢复默认（本仓库 Release）".into());
    }
    crate::update::check(&feed, env!("CARGO_PKG_VERSION")).await
}

/// 下载 → 校验 sha256 → 启动安装器（需求 14）。
///
/// 三个参数都来自 `check_update` 的返回，前端原样回传；Rust 侧仍会再校验一遍
/// （https、sha256 形状、后缀），不信任前端传来的内容。
#[tauri::command]
pub async fn install_update(
    url: String,
    sha256: String,
    version: String,
) -> Result<String, String> {
    crate::update::download_and_install(&url, &sha256, &version).await
}




