//! 空闲回收：主窗与悬浮窗都隐藏一段时间后，把两个 webview 销毁以释放内存，
//! 只留下托盘、后台泵、BLE 会话与快捷键继续工作；用户再打开时按配置快速重建。
//!
//! 为什么销毁而不是只隐藏：隐藏的 webview 仍占着渲染进程与前端堆（本机实测两个窗口
//! 常驻约 120–200 MB）。用户 2026-12-21 第 8 条要的就是「只留功能运行、不占页面资源」。
//!
//! 重建必须走 `run_on_main_thread`：窗口只能在主线程创建，而这条逻辑跑在 async 任务里。

use tauri::{AppHandle, Manager, WebviewWindowBuilder, Wry};

use crate::commands::AppState;

/// 两个窗口的 label，和 `tauri.conf.json` 里一致。
pub const MAIN: &str = "main";
pub const FLOATING: &str = "floating";

/// 记一次「两窗都不可见」的开始时刻；任一窗口可见时清空。
pub fn note_visibility(state: &AppState, any_visible: bool) {
    if let Ok(mut since) = state.idle_since.lock() {
        if any_visible {
            *since = None;
        } else if since.is_none() {
            *since = Some(std::time::Instant::now());
        }
    }
}

/// 两窗都隐藏了多久（秒）。从未全部隐藏过就是 `None`。
pub fn idle_secs(state: &AppState) -> Option<u64> {
    state
        .idle_since
        .lock()
        .ok()
        .and_then(|s| s.map(|t| t.elapsed().as_secs()))
}

/// 是否该回收了。`limit_minutes == 0` 表示用户关掉了这个功能。
pub fn should_reclaim(state: &AppState, limit_minutes: u32) -> bool {
    if limit_minutes == 0 {
        return false;
    }
    idle_secs(state).is_some_and(|s| s >= u64::from(limit_minutes) * 60)
}

/// 销毁两个窗口的 webview。返回销毁了几个。
///
/// 调用方必须保证当前两窗都不可见——否则用户正看着的窗口会突然消失。
pub fn reclaim(app: &AppHandle<Wry>) -> usize {
    let mut n = 0;
    for label in [FLOATING, MAIN] {
        if let Some(win) = app.get_webview_window(label) {
            match win.destroy() {
                Ok(()) => {
                    n += 1;
                    eprintln!("[reclaim] 已销毁窗口 {label} 的 webview");
                }
                Err(e) => eprintln!("[reclaim] 销毁 {label} 失败：{e}"),
            }
        }
    }
    n
}

/// 确保某个窗口存在；不存在就按启动配置重建并（可选）显示。
///
/// 返回 `true` 表示这次是新建的。
///
/// **同步等主线程建完再返回**：调用方（`set_window_mode` / 托盘左键 / 第二个实例的
/// `focus.req`）拿到控制权后马上就要 `show()`，异步投递会让它当次拿不到窗口，
/// 表现就是「点了没反应」。这里用 `run_on_main_thread` + channel 阻塞到建成为止
/// （建一个窗口是几十毫秒级，不会卡住 UI）。
pub fn ensure_window(app: &AppHandle<Wry>, label: &str, show: bool) -> bool {
    if app.get_webview_window(label).is_some() {
        return false;
    }
    let app_for_thread = app.clone();
    let label_owned = label.to_string();
    let (tx, rx) = std::sync::mpsc::channel::<()>();
    let spawned = app.run_on_main_thread(move || {
        // 再查一次：主线程排队期间别的路径可能已经建好了。
        if app_for_thread.get_webview_window(&label_owned).is_none() {
            if let Some(cfg) = app_for_thread
                .config()
                .app
                .windows
                .iter()
                .find(|w| w.label == label_owned)
                .cloned()
            {
                match WebviewWindowBuilder::from_config(&app_for_thread, &cfg) {
                    Ok(builder) => {
                        // `from_config` 已带上 url / 透明 / 置顶 / 无边框等全部启动配置，
                        // 这里先建成不可见，再由调用方决定是否显示。
                        let builder = builder
                            .visible(false)
                            .title(cfg.title.clone())
                            .inner_size(cfg.width, cfg.height);
                        match builder.build() {
                            Ok(win) => {
                                eprintln!("[reclaim] 已重建窗口 {label_owned}");
                                if label_owned == FLOATING {
                                    crate::floating::apply_limits(&win);
                                }
                                if show {
                                    let _ = win.show();
                                    let _ = win.set_focus();
                                }
                            }
                            Err(e) => eprintln!("[reclaim] 重建 {label_owned} 失败：{e}"),
                        }
                    }
                    Err(e) => eprintln!("[reclaim] 读取 {label_owned} 配置失败：{e}"),
                }
            } else {
                eprintln!("[reclaim] 配置里找不到窗口 {label_owned}，无法重建");
            }
        }
        let _ = tx.send(());
    });
    if let Err(e) = spawned {
        eprintln!("[reclaim] 投递主线程失败：{e}");
        return false;
    }
    // 等主线程建完；超时只是兜底，不让调用方无限挂着。
    let _ = rx.recv_timeout(std::time::Duration::from_secs(5));
    true
}
