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

/// 注册（或改注册）悬浮窗快捷键。返回失败原因，调用方决定是提示还是回滚。
///
/// 先全量注销再注册：插件没有「按加速键注销」的等价 API，全量注销也保证不会
/// 出现「新旧两个键同时生效」这种幽灵行为。
#[cfg(desktop)]
pub fn register_floating_shortcut(app: &AppHandle, accelerator: &str) -> Result<(), String> {
    let parsed = Shortcut::from_str(accelerator)
        .map_err(|e| format!("快捷键「{accelerator}」无法解析：{e}"))?;
    let gs = app.global_shortcut();
    let _ = gs.unregister_all();
    let handle = app.clone();
    gs.on_shortcut(parsed, move |_app, _sc, event: ShortcutEvent| {
        if event.state() == ShortcutState::Pressed {
            if let Some(win) = handle.get_webview_window("floating") {
                let visible = win.is_visible().unwrap_or(false);
                let _ = if visible { win.hide() } else { win.show() };
            }
        }
    })
    .map_err(|e| format!("注册快捷键「{accelerator}」失败（可能已被其它程序占用）：{e}"))
}

/// 移动端没有系统级全局快捷键。保留同名函数是为了让 `set_settings` 不必按平台分叉，
/// 但**返回错误而不是 `Ok(())`**：静默成功会让用户以为快捷键已生效（§7 静默 no-op 是缺陷）。
#[cfg(not(desktop))]
pub fn register_floating_shortcut(_app: &AppHandle, _accelerator: &str) -> Result<(), String> {
    Err(String::from("当前平台不支持全局快捷键（仅桌面版提供）"))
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
            let shortcut_accel = settings.floating_shortcut.clone();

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
                // （ANC 档位 / 音效 / LDAC）。等 1.5 s 是为了让托盘、快捷键与前台界面先就绪，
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
                    loop {
                        tick = tick.wrapping_add(1);
                        // 第二个实例请求把主窗亮出来（单实例守卫写下的 focus.req）。
                        if let Ok(dir) = bg.path().app_config_dir() {
                            let req = dir.join("focus.req");
                            if req.exists() {
                                let _ = std::fs::remove_file(&req);
                                let _ = crate::commands::set_window_mode(bg.clone(), "main".into());
                            }
                        }
                        {
                            let state = bg.state::<AppState>();
                            let mut guard = state.session.lock().await;
                            let mut dead = false;
                            if let Some(s) = guard.as_mut() {
                                // 传输层是「一条命令一次会话」，所以先把排队的帧打出去，
                                // 回包进收件队列后再统一解帧（见 src/ble.rs lush）。
                                let link = s.link_mut().clone();
                                crate::ble::flush(link, s).await;
                                let updates = s.pump();
                                // 需求 9：能力位一到手就补查高清档位/LDAC 档位
                                // （EDC 也是拿到 `0xD8` 后才查，不支持就不发）。
                                if updates.contains(&edifier_core::session::Update::Capabilities) {
                                    if let Err(e) = s.capability_queries() {
                                        eprintln!("[hd] 补查失败：{e}");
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
                                    match s.execute(&edifier_core::commands::shutdown()) {
                                        Ok(()) => {
                                            let link = s.link_mut().clone();
                                            crate::ble::flush(link, s).await;
                                            let _ = s.pump();
                                        }
                                        Err(e) => eprintln!("[timer] 下发软关机失败：{e}"),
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
                            //
                            // 本机实测（2026-10-23 02:00）：写 `0x49`（LDAC 档位）会让耳机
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
                            //
                            // 为什么必须「一直试」而不是试一次：写 `0x49`（LDAC 档位）会让
                            // 耳机重配音频链路并**短暂停止广播**（本机实测 02:30：立刻重连
                            // 报「没有找到该设备的漫步者 SPP 服务」，因为此时既没广播、经典
                            // 链路也没起来）。只试一次就放弃，用户看到的就是「写个 LDAC 就
                            // 彻底连不上了」。冷却 4s 重试即可自愈。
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
            if let Err(e) = register_floating_shortcut(app.handle(), &shortcut_accel) {
                eprintln!("[shortcut] {e}");
                app.handle().emit("app-error", e).ok();
            }
            #[cfg(not(desktop))]
            let _ = &shortcut_accel;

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
            commands::set_ldac_mode,
            commands::open_sound_settings,
            commands::link_state,
            commands::open_bluetooth_settings,
            commands::set_hd_level,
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
            commands::reconnect_last,
            commands::get_preset,
            commands::set_preset,
            commands::get_settings,
            commands::launch_at_startup_state,
            commands::set_settings,
            commands::get_update_info,
            commands::set_countdown,
            commands::cancel_countdown,
            commands::get_ldac_stack,
            commands::list_known_devices,
            commands::forget_device,
            commands::list_supported_models,
            commands::check_update,
            commands::install_update,
            commands::get_codec_status,
            commands::get_media_info,
            commands::media_control,
            commands::set_notification,
            commands::pair_device,
        ])
        .run(tauri::generate_context!())
        .expect("启动 Tauri 应用失败");
}








