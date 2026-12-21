//! 应用装配：状态、后台泵循环、全局快捷键、双窗口。
//!
//! 每个 `#[tauri::command]` 都在 `commands.rs`；这里只负责把它们挂进 Builder。

pub mod audio;
// 传输层分平台：Windows 走 WinRT GATT + 经典 SPP；其它目标用同名的 Android/占位实现。
// 两边公开面（FoundDevice / BtleLink / Engine / flush）必须保持一致，commands.rs 才能不变。
#[cfg(windows)]
#[path = "ble.rs"]
pub mod ble;
#[cfg(not(windows))]
#[path = "ble_android.rs"]
pub mod ble;
mod timer;
mod autostart;
mod commands;
// 系统媒体信息/控制（Windows SMTC；其它平台返回不可用）。
mod media;
// 歌词：本地 .lrc 解析 + 按标题找文件（悬浮窗歌词显示）。
mod lyrics;
// 在线歌词：本地没有时联网取词（网易云 → LRCLIB），命中后落盘缓存。
mod lyrics_online;
// 系统音量（WASAPI 默认渲染端点）。SMTC 没有音量接口，能真正改响度的只有它。
mod volume;
// 迷你窗窗口行为：可拖动改大小（带上下限）、贴边吸附、记住尺寸。
mod floating;
// 空闲回收：两窗都隐藏一段时间后销毁 webview 释放内存，需要时再重建。
mod reclaim;
mod preset;
mod settings;
// 托盘是桌面端专属能力（移动端没有系统托盘），所以整模块只在 desktop 下编译。
#[cfg(desktop)]
mod tray;
mod update;

use std::sync::Arc;
use std::time::Duration;

#[cfg(desktop)]
use std::str::FromStr;
use tauri::{AppHandle, Emitter, Manager};
#[cfg(desktop)]
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutEvent, ShortcutState};
use tokio::sync::Mutex;

use ble::Engine;
use commands::AppState;

/// 注册（或改注册）全部全局快捷键：悬浮窗主键 + 用户在设置里绑定的动作键。
///
/// 先全量注销再注册：插件没有「按加速键注销」的等价 API，全量注销也保证不会
/// 出现「新旧两个键同时生效」这种幽灵行为。
#[cfg(desktop)]
pub fn register_shortcuts(app: &AppHandle, settings: &crate::settings::AppSettings) -> Result<(), String> {
    let gs = app.global_shortcut();
    let _ = gs.unregister_all();

    let floating = Shortcut::from_str(&settings.floating_shortcut)
        .map_err(|e| format!("快捷键「{}」无法解析：{e}", settings.floating_shortcut))?;
    let handle = app.clone();
    gs.on_shortcut(floating, move |_app, _sc, event: ShortcutEvent| {
        if event.state() == ShortcutState::Pressed {
            if let Some(win) = handle.get_webview_window("floating") {
                let visible = win.is_visible().unwrap_or(false);
                let _ = if visible { win.hide() } else { win.show() };
            }
        }
    })
    .map_err(|e| {
        format!(
            "注册快捷键「{}」失败（可能已被其它程序占用）：{e}",
            settings.floating_shortcut
        )
    })?;

    for binding in &settings.shortcuts {
        let action = binding.action.clone();
        let accel = binding.accelerator.clone();
        let parsed = Shortcut::from_str(&accel)
            .map_err(|e| format!("快捷键「{accel}」无法解析：{e}"))?;
        let handle = app.clone();
        gs.on_shortcut(parsed, move |_app, _sc, event: ShortcutEvent| {
            if event.state() != ShortcutState::Pressed {
                return;
            }
            let handle = handle.clone();
            let action = action.clone();
            tauri::async_runtime::spawn(async move {
                if let Err(e) = run_shortcut_action(&handle, &action).await {
                    eprintln!("[shortcut] {action}：{e}");
                    handle.emit("app-error", e).ok();
                }
            });
        })
        .map_err(|e| format!("注册快捷键「{accel}」（动作 {binding_action}）失败：{e}", binding_action = binding.action))?;
    }
    Ok(())
}

/// 移动端没有系统级全局快捷键。返回错误而不是 `Ok(())`：
/// 静默成功会让用户以为快捷键已生效（§7 静默 no-op 是缺陷）。
#[cfg(not(desktop))]
pub fn register_shortcuts(_app: &AppHandle, _settings: &crate::settings::AppSettings) -> Result<(), String> {
    Err(String::from("当前平台不支持全局快捷键（仅桌面版提供）"))
}

/// 执行一个快捷键动作。动作名来自 `settings::SHORTCUT_ACTIONS`，未知动作直接报错。
#[cfg(desktop)]
pub async fn run_shortcut_action(app: &AppHandle, action: &str) -> Result<(), String> {
    use tauri::Manager;
    let st = app.state::<commands::AppState>();
    match action {
        "toggle-floating" => {
            commands::toggle_floating(app.clone()).map(|_| ())
        }
        "show-main" => commands::set_window_mode(app.clone(), "main".into()),
        "reconnect" => commands::reconnect_last(app.clone()).await,
        "game-mode" => {
            let on = st
                .session
                .lock()
                .await
                .as_ref()
                .and_then(|s| s.snapshot().game_on)
                .unwrap_or(false);
            commands::set_game_mode(st.clone(), !on).await.map(|_| ())
        }
        "media-toggle" | "media-next" | "media-prev" => {
            let action = match action {
                "media-toggle" => "toggle",
                "media-next" => "next",
                _ => "previous",
            };
            let preferred = st.settings.lock().await.preferred_player.clone();
            crate::media::control(action, &preferred).await
        }
        "shutdown" => commands::shutdown_device(st.clone()).await,
        "toggle-theme" => {
            let mut s = st.settings.lock().await.clone();
            // 深色 ↔ 浅色直接互换；跟随系统时切到与当前系统相反的固定主题，
            // 保证快捷键按下去一定有肉眼可见的变化。
            s.theme = match s.theme.as_str() {
                "light" => "dark".into(),
                "dark" => "light".into(),
                _ => {
                    if crate::commands::system_prefers_light() {
                        "dark".into()
                    } else {
                        "light".into()
                    }
                }
            };
            commands::set_settings(app.clone(), st.clone(), s).await.map(|_| ())
        }
        other if other.starts_with("anc-") => {
            let level: u8 = other[4..].parse().map_err(|_| format!("动作「{other}」不是合法档位"))?;
            commands::set_anc_level(st.clone(), level, None).await
        }
        other if other.starts_with("eq-") => {
            let level: u8 = other[3..].parse().map_err(|_| format!("动作「{other}」不是合法档位"))?;
            commands::set_eq_level(st.clone(), level).await
        }
        other => Err(format!("未知的快捷键动作：{other}")),
    }
}

#[cfg(not(desktop))]
pub async fn run_shortcut_action(_app: &AppHandle, action: &str) -> Result<(), String> {
    Err(format!("当前平台不支持快捷键动作 {action}"))
}

/// 兼容旧调用点：只注册悬浮窗主键（等价于「没有额外绑定」）。
#[cfg(desktop)]
pub fn register_floating_shortcut(app: &AppHandle, accelerator: &str) -> Result<(), String> {
    let mut s = crate::settings::AppSettings::default();
    s.floating_shortcut = accelerator.to_string();
    s.shortcuts.clear();
    register_shortcuts(app, &s)
}

/// 单实例守卫：同一台机器只允许一个进程占用耳机的控制通道。
///
/// 为什么需要：BLE/SPP 控制通道是独占的（真机实测——被本应用占用时耳机停止广播，
/// 第二个实例再连会把第一个挤掉），两个实例同时跑就表现成「BLE 老是不可用」。
///
/// 第二个实例不抢通道：写一个 `focus.req` 文件让第一个实例把主窗亮出来，然后自己退出。
/// 锁用文件系统排他锁（`File::try_lock`，标准库自带，不引依赖），进程退出由系统释放，
/// 不会留下「上次崩溃后打不开」的死锁。
#[cfg(desktop)]
fn single_instance_guard() -> Option<std::path::PathBuf> {
    let dir = std::env::var_os("APPDATA")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("com.edifier.connectnext");
    let _ = std::fs::create_dir_all(&dir);
    let file = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(dir.join("instance.lock"))
        .ok()?;
    match file.try_lock() {
        Ok(()) => {
            // 句柄刻意不释放：锁要一直持有到进程退出（OS 回收时自动解锁）。
            std::mem::forget(file);
            Some(dir)
        }
        Err(_) => {
            let _ = std::fs::write(dir.join("focus.req"), b"1");
            None
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();
    // 已有实例在跑就让位，只请求它把主窗亮出来（见 single_instance_guard）。
    #[cfg(desktop)]
    if single_instance_guard().is_none() {
        return;
    }
    #[cfg(desktop)]
    let builder = builder.plugin(tauri_plugin_global_shortcut::Builder::new().build());
    // Android：注册 GATT 桥插件（Kotlin 侧 BluetoothGatt → Rust 命令）。
    #[cfg(target_os = "android")]
    let builder = builder.plugin(tauri_plugin_blebridge::init());
    builder
        // 关闭主窗 = 收进托盘，而不是退出进程。
        //
        // 理由：有了托盘之后，「✕」如果直接把进程干掉，托盘就没有意义了（用户右键托盘
        // 选「退出」才是明确的退出意图）。所以拦掉主窗的 CloseRequested 改成 hide，
        // 并广播一条提示，避免用户以为程序已经退出。
        // 悬浮窗不拦：它是附带窗口，关掉就该关掉。
        .on_window_event(|window, event| {
            // 迷你窗：用户拖动改大小要记住（并夹到上下限内），拖到屏幕边缘要吸附。
            if window.label() == "floating" {
                match event {
                    tauri::WindowEvent::Resized(size) => {
                        let scale = window.scale_factor().unwrap_or(1.0);
                        let w = (f64::from(size.width) / scale).round() as u32;
                        let h = (f64::from(size.height) / scale).round() as u32;
                        crate::floating::remember_size(window.app_handle(), w, h);
                    }
                    tauri::WindowEvent::Moved(_) => {
                        crate::floating::snap_to_edge(window);
                    }
                    _ => {}
                }
            }
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "main" {
                    api.prevent_close();
                    let _ = window.hide();
                    let _ = window.app_handle().emit(
                        "app-notice",
                        String::from("主窗口已收进托盘；右键托盘图标可退出程序"),
                    );
                }
            }
        })
        .setup(|app| {
            // 预设存在应用配置目录（Windows: %APPDATA%\com.edifier.connectnext）。
            let config_dir = app
                .path()
                .app_config_dir()
                .unwrap_or_else(|_| std::env::temp_dir().join("edifier-connect-next"));
            let preset = preset::load(&config_dir);
            let settings = settings::load(&config_dir);
            // 快捷键注册在 setup 末尾用原值；状态里存一份给 set_settings 读旧值。
            let settings_for_state = settings.clone();
            let shortcut_settings = settings.clone();

            // 蓝牙引擎在 Tauri 的异步运行时里初始化；失败不 panic，把错误带给前端。
            let handle = app.handle().clone();
            let dir_for_state = config_dir.clone();
            tauri::async_runtime::spawn(async move {
                let engine = match Engine::new().await {
                    Ok(e) => Arc::new(e),
                    Err(e) => {
                        eprintln!("[ble] 初始化失败：{e}");
                        handle.emit("ble-error", e).ok();
                        return;
                    }
                };
                let session = Arc::new(Mutex::new(None));
                // 迷你窗尺寸从设置里恢复（用户 2026-12-21 第 5 条：迷你窗可调大小）。
                let dims = (
                    settings_for_state.floating_width,
                    settings_for_state.floating_height,
                );
                handle.manage(AppState {
                    engine: engine.clone(),
                    session: session.clone(),
                    address: Arc::new(Mutex::new(None)),
                    model: Arc::new(Mutex::new(None)),
                    mac: Arc::new(Mutex::new(None)),
                    preset: Arc::new(Mutex::new(preset)),
                    settings: Arc::new(Mutex::new(settings_for_state)),
                    config_dir: dir_for_state,
                    lock_at: Arc::new(std::sync::Mutex::new(None)),
                    relink_at: Arc::new(std::sync::Mutex::new(None)),
                    countdown: Arc::new(Mutex::new(None)),
                    floating_dims: Arc::new(std::sync::Mutex::new(dims)),
                    charge_alert_armed: Arc::new(std::sync::Mutex::new(true)),
                    idle_since: Arc::new(std::sync::Mutex::new(None)),
                });
                handle.emit("ble-ready", ()).ok();

                // 托盘图标与菜单：切降噪/音效档位、开关迷你模式、退出。
                //
                // 放在 AppState 托管之后创建，菜单回调里才能 `state::<AppState>()` 拿到会话。
                // 创建失败不算致命错误（没有托盘也能用主窗口），但必须让用户看到原因。
                #[cfg(desktop)]
                match crate::tray::build(&handle) {
                    Ok(rt) => {
                        // 成功日志：托盘是原生资源，CDP 里查不到它，这行日志是
                        // 「托盘真的建起来了」唯一可复核的证据（见 AGENTS.md §8）。
                        eprintln!(
                            "[tray] 已创建托盘图标（菜单：降噪模式 / 音效预设 / 游戏模式 / 迷你模式 / 显示主窗口 / 重新连接 / 退出）"
                        );
                        handle.manage(rt);
                    }
                    Err(e) => {
                        eprintln!("[tray] 创建托盘失败：{e}");
                        handle.emit("app-error", format!("创建托盘图标失败：{e}")).ok();
                    }
                }

                // 需求 2 的「开机」部分（用户 2026-10-24 第 2 条）：
                // 启动后自动连回「我的设备」里最近那台，连上后由 connect_impl 套用开机预设
                // （ANC 档位 / 音效）。等 1.5 s 是为了让托盘、快捷键与前台界面先就绪，
                // 避免连接日志和窗口创建抢同一个 WinRT apartment。
                //
                // 失败只在日志与事件里如实说明，不重试轰炸耳机（它可能正被手机占用）。
                {
                    let auto = handle.clone();
                    tauri::async_runtime::spawn(async move {
                        tokio::time::sleep(std::time::Duration::from_millis(1500)).await;
                        let st = auto.state::<AppState>();
                        let device = {
                            let s = st.settings.lock().await;
                            if !s.auto_connect_last {
                                eprintln!("[startup] 已关闭「启动时自动连接」，跳过");
                                return;
                            }
                            s.known_devices.first().cloned()
                        };
                        let Some(dev) = device else {
                            eprintln!("[startup] 「我的设备」还是空的，跳过自动连接");
                            return;
                        };
                        eprintln!("[startup] 自动连接上次设备 {}（开机预设将在连上后套用）", dev.mac);
                        match crate::commands::connect_impl(
                            auto.clone(),
                            st.inner(),
                            dev.mac.clone(),
                            Some(dev.mac.clone()),
                        )
                        .await
                        {
                            Ok(_) => {
                                auto.emit("state-changed", ()).ok();
                            }
                            Err(e) => {
                                eprintln!("[startup] 自动连接失败：{e}");
                                auto.emit("auto-connect-failed", e).ok();
                            }
                        }
                    });
                }

                // 后台泵：解帧进快照 → 纠正被切走的预设 → 定期补查电量 → 通知前端。
                let bg = handle.clone();
                tauri::async_runtime::spawn(async move {
                    let mut tick: u32 = 0;
                    // 配置目录只在启动时算一次：旧写法每个 tick 都走一遍 `app_config_dir()`，
                    // 300 ms 一次纯属白花。
                    let focus_req = bg
                        .path()
                        .app_config_dir()
                        .ok()
                        .map(|d| d.join("focus.req"));
                    loop {
                        tick = tick.wrapping_add(1);
                        // 第二个实例请求把主窗亮出来（单实例守卫写下的 focus.req）。
                        // 每 4 拍（约 1.2 s）看一次就够——这是人手触发的事件，不是实时信号。
                        if tick % 4 == 1 {
                            if let Some(req) = focus_req.as_ref() {
                                if req.exists() {
                                    let _ = std::fs::remove_file(req);
                                    let _ = crate::commands::set_window_mode(bg.clone(), "main".into());
                                }
                            }
                        }
                        // 空闲回收（用户 2026-12-21 第 8 条）：两窗都隐藏超过设定时长，
                        // 就把 webview 销毁掉，只留托盘/泵/BLE 继续跑。每 4 拍查一次即可。
                        //
                        // 可见性由这里主动查，**不依赖窗口事件**：实测 `hide()` 不产生
                        // 任何 `WindowEvent`，靠事件记时会永远停在「未开始」。
                        if tick % 4 == 2 {
                            let state = bg.state::<AppState>();
                            let any_visible = [crate::reclaim::MAIN, crate::reclaim::FLOATING]
                                .iter()
                                .any(|label| {
                                    bg.get_webview_window(label)
                                        .and_then(|w| w.is_visible().ok())
                                        .unwrap_or(false)
                                });
                            crate::reclaim::note_visibility(&state, any_visible);
                            let limit = state
                                .settings
                                .try_lock()
                                .map(|s| s.idle_reclaim_minutes)
                                .unwrap_or(0);
                            if !any_visible && crate::reclaim::should_reclaim(&state, limit) {
                                crate::reclaim::reclaim(&bg);
                                // 回收后清掉计时，避免下一拍立刻又触发。
                                crate::reclaim::note_visibility(&state, true);
                            }
                        }
                        {
                            let state = bg.state::<AppState>();
                            // 把「等网络」挪到会话锁外面。
                            //
                            // 旧写法是「持锁 → flush.await」：一条超时命令要等满 2.5 s，
                            // 这期间 `get_state` 和所有按钮命令都排在锁后面，用户看到的就是
                            // 「点了半天界面才动」。现在锁内只取待发帧与链路句柄，松锁做 I/O，
                            // 回包再抢锁塞回会话。
                            let drained = {
                                let mut guard = state.session.lock().await;
                                guard.as_mut().map(|s| {
                                    let link = s.link_mut().clone();
                                    let frames = link.take_pending();
                                    (link, frames)
                                })
                            };
                            if let Some((link, frames)) = drained {
                                if !frames.is_empty() {
                                    let (replies, _ok, _dead) =
                                        crate::ble::send_pending(link, frames).await;
                                    let mut guard = state.session.lock().await;
                                    if let Some(s) = guard.as_mut() {
                                        for wire in replies {
                                            s.push_rx(&wire);
                                        }
                                    }
                                }
                            }
                            let mut guard = state.session.lock().await;
                            let mut dead = false;
                            if let Some(s) = guard.as_mut() {
                                let updates = s.pump();
                                // 能力位一到手就补查设备名/固件/游戏/风噪等（拿到 `0xD8` 才查，不支持就不发）。
                                // 高清档位与 LDAC 档位已不再自动补查：Windows 侧用不到，见 core/session.rs。
                                if updates.contains(&edifier_core::session::Update::Capabilities) {
                                    if let Err(e) = s.capability_queries() {
                                        eprintln!("[caps] 补查失败：{e}");
                                    }
                                }
                                let p = state.preset.lock().await.clone();
                                let mut changed = !updates.is_empty();

                                // 需求 6 的软实现：客户端倒计时到点就发 `0xCE` 软关机
                                // （这条是真机验过有回包的），然后清掉计时并通知前端。
                                let expired = {
                                    let cd = state.countdown.lock().await;
                                    cd.map(|c| c.expired(std::time::Instant::now()))
                                        .unwrap_or(false)
                                };
                                if expired {
                                    // 0xCE 的开关是 `is_support_shutdown`（字节 10 bit0），
                                    // 不是定时关机位——能设定时 ≠ 能立刻关机。没这一位就别发。
                                    let can_shutdown = s
                                        .snapshot()
                                        .capabilities
                                        .as_ref()
                                        .is_some_and(|c| c.is_support_shutdown);
                                    if can_shutdown {
                                        match s.execute(&edifier_core::commands::shutdown()) {
                                            Ok(()) => {
                                                let link = s.link_mut().clone();
                                                crate::ble::flush(link, s).await;
                                                let _ = s.pump();
                                            }
                                            Err(e) => eprintln!("[timer] 下发软关机失败：{e}"),
                                        }
                                    } else {
                                        eprintln!(
                                            "[timer] 该机型未声明支持直接关机（0xD8 字节 10 bit0=false），倒计时到点只清计时"
                                        );
                                    }
                                    *state.countdown.lock().await = None;
                                    bg.emit("countdown-fired", ()).ok();
                                    changed = true;
                                }

                                // 需求 5：预设锁定——模式在耳机上被切走后改回来。
                                // 冷却 2s，避免与用户连点/回包延迟打架。
                                if let Some(want) = p.needs_lock(s.snapshot().anc_level) {
                                    let cool = {
                                        let mut at = state.lock_at.lock().unwrap();
                                        let ready = at
                                            .map(|t| t.elapsed() >= Duration::from_secs(2))
                                            .unwrap_or(true);
                                        if ready {
                                            *at = Some(std::time::Instant::now());
                                        }
                                        ready
                                    };
                                    if cool {
                                        if let Some(group) = s.snapshot().anc_group {
                                            let cmd = edifier_core::commands::anc_set(
                                                s.dialect(),
                                                group,
                                                want,
                                                None,
                                            );
                                            match s.execute(&cmd) {
                                                Ok(()) => changed = true,
                                                Err(e) => eprintln!("[preset] 回写 ANC 失败：{e}"),
                                            }
                                        }
                                    }
                                }

                                // 需求 7：实时电量——每 5s 补查一次，动画/断连后不会显示陈旧值。
                                if tick % 17 == 0 {
                                    let cmd = edifier_core::commands::battery_query();
                                    s.execute(&cmd).ok();
                                }

                                // 充满提示（用户 2026-12-21 第 4 条）：只在「充电中且刚跨到 100%」
                                // 时提示一次，避免每拍都弹。
                                {
                                    let snap = s.snapshot();
                                    let full = snap.battery_percent == Some(100);
                                    let wired = crate::audio::wired_usb().is_some();
                                    let charging = snap
                                        .device_state
                                        .map(|d| d.charging)
                                        .unwrap_or(false)
                                        || wired;
                                    let just_full = bg
                                        .try_state::<AppState>()
                                        .map(|st| {
                                            let mut armed = st.charge_alert_armed.lock().unwrap();
                                            // 未满时重新上膛；满电且上膛过才提示一次。
                                            if !full {
                                                *armed = true;
                                                false
                                            } else {
                                                let was = *armed;
                                                *armed = false;
                                                was && charging
                                            }
                                        })
                                        .unwrap_or(false);
                                    if just_full {
                                        let alert_on = bg
                                            .try_state::<AppState>()
                                            .map(|st| {
                                                st.settings
                                                    .try_lock()
                                                    .map(|s| s.charge_alert)
                                                    .unwrap_or(true)
                                            })
                                            .unwrap_or(true);
                                        if alert_on {
                                            bg.emit("charge-full", ()).ok();
                                        }
                                    }
                                }

                                if changed {
                                    bg.emit("state-changed", ()).ok();
                                    // 原生菜单不会自己跟着设备走：有变化就同步勾选，
                                    // 否则用户看到的勾会和耳机实际档位对不上。
                                    #[cfg(desktop)]
                                    if let Some(rt) = bg.try_state::<crate::tray::TrayRuntime>() {
                                        let snap = s.snapshot();
                                        let floating = bg
                                            .get_webview_window("floating")
                                            .and_then(|w| w.is_visible().ok())
                                            .unwrap_or(false);
                                        // 组号一并传入：托盘标签按官方组表显示真名，组里没有的档位禁用掉。
                                        let eq_group = snap
                                            .capabilities
                                            .as_ref()
                                            .map(|c| c.eq_group_index)
                                            .filter(|g| *g != 0);
                                        let game_supported = snap
                                            .capabilities
                                            .as_ref()
                                            .is_some_and(|c| c.is_support_game_mode);
                                        crate::tray::refresh(
                                            &rt,
                                            snap.anc_group,
                                            eq_group,
                                            snap.anc_level,
                                            snap.eq_level,
                                            game_supported,
                                            snap.game_on,
                                            floating,
                                        );
                                        // 托盘 tooltip：不打开主窗时用户唯一能看到的状态。
                                        let batt = snap
                                            .battery_percent
                                            .map(|p| format!("{p}%"))
                                            .unwrap_or_else(|| "--".to_string());
                                        let mode = snap
                                            .anc_group
                                            .and_then(|g| {
                                                edifier_core::tables::anc_name(
                                                    g,
                                                    snap.anc_level.unwrap_or(0),
                                                )
                                            })
                                            .unwrap_or("模式未知");
                                        let game = if snap.game_on == Some(true) {
                                            " · 游戏模式"
                                        } else {
                                            ""
                                        };
                                        let tip =
                                            format!("EDIFIER Connect Next — 电量 {batt} · {mode}{game}");
                                        crate::tray::set_tooltip(&rt, &tip);
                                    }
                                }
                                dead = !s.is_connected();
                            }

                            // 链路死了要自己重建，不能只把会话丢掉。
                            // 本机实测（2026-10-23 02:00）：有些写入（例如切换音频编码档位）会让耳机
                            // 重配音频链路，BLE 连接随即失效——写完回包正常，之后所有写入报
                            // 0x800704C7（已取消）→ 0x80000013（该对象已关闭）。用户看到的是
                            // 「连着但什么都点不动」。所以这里静默重连一次（冷却 5s）。
                            if dead {
                                // 先如实告诉前端断了，再尝试重连——顺序不能反，
                                // 否则界面会在「已连接」与「未连接」之间闪。
                                *guard = None;
                                bg.emit("device-disconnected", ()).ok();
                            }

                            // 自动重连：只要用户没有主动断开（`state.address` 仍在），
                            // 会话丢了就要一直试着恢复。
                            // 为什么必须「一直试」而不是试一次：重配音频链路时耳机会
                            // **短暂停止广播**（本机实测 02:30：立刻重连会报「没有找到该设备的
                            // 漫步者 SPP 服务」，因为此时既没广播、经典链路也没起来）。只试一次就放弃，
                            // 用户看到的就是「改个设置就彻底连不上了」。冷却 4s 重试即可自愈。
                            if guard.is_none() {
                                let addr = state.address.lock().await.clone();
                                if let Some(addr) = addr {
                                    let ready = {
                                        let mut at = state.relink_at.lock().unwrap();
                                        let ready = at
                                            .map(|t| t.elapsed() >= Duration::from_secs(4))
                                            .unwrap_or(true);
                                        if ready {
                                            *at = Some(std::time::Instant::now());
                                        }
                                        ready
                                    };
                                    if ready {
                                        match state.engine.connect(&addr).await {
                                            Ok((link, dialect, enc, name)) => {
                                                let mut fresh = edifier_core::Session::new(
                                                    link, dialect, enc,
                                                );
                                                let l = fresh.link_mut().clone();
                                                crate::ble::flush(l, &mut fresh).await;
                                                fresh.pump();
                                                *guard = Some(fresh);
                                                *state.model.lock().await = Some(name);
                                                eprintln!("[relink] 链路已恢复（{addr}）");
                                                bg.emit("state-changed", ()).ok();
                                            }
                                            Err(e) => eprintln!("[relink] 尚未恢复：{e}"),
                                        }
                                    }
                                }
                            }
                        }
                        tokio::time::sleep(Duration::from_millis(300)).await;
                    }
                });
            });

            // 全局快捷键：开关悬浮窗（需求 8，键位可由用户在设置里改）。
            // 注册失败不 panic——被别的程序占用是常见情况，界面必须能看到原因。
            // 移动端不注册（`register_floating_shortcut` 会返回明确错误），因此这里只做桌面。
            #[cfg(desktop)]
            if let Err(e) = register_shortcuts(app.handle(), &shortcut_settings) {
                eprintln!("[shortcut] {e}");
                app.handle().emit("app-error", e).ok();
            }
            #[cfg(not(desktop))]
            let _ = &shortcut_settings;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::scan_devices,
            commands::connect_device,
            commands::disconnect_device,
            commands::get_state,
            commands::refresh_state,
            commands::set_anc_level,
            commands::set_eq_level,
            commands::open_sound_settings,
            commands::link_state,
            commands::open_bluetooth_settings,
            commands::set_time_off,
            commands::cancel_time_off,
            commands::set_in_ear,
            commands::set_one_to_two,
            commands::set_game_mode,
            commands::set_wind_noise,
            commands::refresh_device_info,
            commands::shutdown_device,
            commands::toggle_floating,
            commands::set_window_mode,
            commands::set_floating_size,
            commands::reconnect_last,
            commands::get_preset,
            commands::set_preset,
            commands::get_settings,
            commands::launch_at_startup_state,
            commands::set_settings,
            commands::get_update_info,
            commands::set_countdown,
            commands::cancel_countdown,
            commands::list_known_devices,
            commands::forget_device,
            commands::list_supported_models,
            commands::check_update,
            commands::install_update,
            commands::get_codec_status,
            commands::get_media_info,
            commands::list_media_sessions,
            commands::media_control,
            commands::media_seek,
            commands::get_volume,
            commands::set_volume,
            commands::set_volume_muted,
            commands::floating_metrics,
            commands::get_lyrics,
            commands::import_background,
            commands::read_background,
            commands::set_notification,
            commands::pair_device,
        ])
        .run(tauri::generate_context!())
        .expect("启动 Tauri 应用失败");
}








