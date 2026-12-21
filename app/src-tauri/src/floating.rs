//! 迷你窗的窗口级行为：可拖动调整大小（带上下限）、贴边吸附、记住用户拖出来的尺寸。
//!
//! 尺寸上下限与 `settings.rs` 的 `FLOATING_*_RANGE` 是同一组数：设置校验、窗口约束、
//! 前端密度分档三处必须一致，否则会出现「拖到某个尺寸后设置保存失败」这种自相矛盾。

use tauri::{AppHandle, LogicalSize, Manager, PhysicalPosition, WebviewWindow, Wry};

use crate::commands::AppState;
use crate::settings::{FLOATING_H_RANGE, FLOATING_W_RANGE, MAX_FLOATING_H, MAX_FLOATING_W, MIN_FLOATING_H, MIN_FLOATING_W};

/// 贴边吸附的触发距离（逻辑像素）：窗口边离工作区边小于它就吸过去。
///
/// 取 12 而不是更大：`place_floating` 默认停在距右下角 14 px 的位置，阈值必须比它小，
/// 否则程序自己摆的位置会被当成「用户拖到边缘」而吸走。
const SNAP_DISTANCE: f64 = 12.0;

/// 给悬浮窗装上窗口级约束：可调整大小 + 上下限。
///
/// `tauri.conf.json` 里也写了同样一份（`resizable` / `minWidth` / …），这里是运行时
/// 再确认一次：窗口可能被 `ensure_window` 按配置重建，两处一致才稳。
pub fn apply_limits(win: &WebviewWindow) {
    let _ = win.set_resizable(true);
    let _ = win.set_min_size(Some(LogicalSize::new(
        f64::from(MIN_FLOATING_W),
        f64::from(MIN_FLOATING_H),
    )));
    let _ = win.set_max_size(Some(LogicalSize::new(
        f64::from(MAX_FLOATING_W),
        f64::from(MAX_FLOATING_H),
    )));
}

/// 把宽度夹到允许范围（用户在拖边时系统本身也会按 min/max 限制，这里再兜一层）。
pub fn clamp_size(w: u32, h: u32) -> (u32, u32) {
    (
        w.clamp(FLOATING_W_RANGE.0, FLOATING_W_RANGE.1),
        h.clamp(FLOATING_H_RANGE.0, FLOATING_H_RANGE.1),
    )
}

/// 记录用户拖出来的尺寸：更新内存里的当前尺寸，并把设置落盘。
///
/// 只在尺寸真的变了才写盘（拖动过程中会连发很多 `Resized` 事件，每次都写盘纯属浪费）。
pub fn remember_size(app: &AppHandle, w: u32, h: u32) {
    let (w, h) = clamp_size(w, h);
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let changed = {
        let mut dims = match state.floating_dims.lock() {
            Ok(d) => d,
            Err(_) => return,
        };
        let changed = *dims != (w, h);
        *dims = (w, h);
        changed
    };
    if !changed {
        return;
    }
    // 先把要用的 Arc 与路径拷出来：`State` 借用了 app，而 tokio 的 guard 又借用了
    // `state.settings`，直接在里面用会让借用跨到 `state` 析构之后（E0597）。
    let settings_arc = state.settings.clone();
    let config_dir = state.config_dir.clone();
    drop(state);
    // 设置用 try_lock 拿一份快照（同步上下文不能 await，拿不到就这一拍跳过）。
    let snapshot = settings_arc.try_lock().map(|s| s.clone()).ok();
    let mut settings = match snapshot {
        Some(s) => s,
        None => return,
    };
    if settings.floating_width == w && settings.floating_height == h {
        return;
    }
    settings.floating_width = w;
    settings.floating_height = h;
    if let Err(e) = crate::settings::save(&config_dir, &settings) {
        eprintln!("[floating] 保存尺寸失败：{e}");
    }
    // 内存里的 settings 也同步一份，下一次 `get_settings` 才看得到。
    // 用 `match` + 显式作用域：`try_lock` 返回的 Result 里的 guard 借用了 settings_arc，
    // 必须在这个块内析构，否则编译器认为借用活到函数末尾（E0597）。
    match settings_arc.try_lock() {
        Ok(mut guard) => {
            guard.floating_width = w;
            guard.floating_height = h;
        }
        Err(_) => {}
    };
}

/// 贴边吸附：窗口任一边离工作区（扣掉任务栏）边小于 `SNAP_DISTANCE` 就贴过去。
///
/// 返回 `true` 表示这次移动了窗口。拖动时 `Moved` 会连续触发，吸上去之后的坐标已经
/// 在边上（距离 0），不会再被触发，所以不需要额外防抖。
pub fn snap_to_edge(win: &tauri::Window) -> bool {
    let Ok(pos) = win.outer_position() else {
        return false;
    };
    let Ok(size) = win.outer_size() else {
        return false;
    };
    let scale = win.scale_factor().unwrap_or(1.0);
    // 用窗口所在显示器的工作区：多屏时贴的是鼠标所在那块屏，不是主屏。
    let monitor = match win.current_monitor() {
        Ok(Some(m)) => m,
        _ => match win.primary_monitor() {
            Ok(Some(m)) => m,
            _ => return false,
        },
    };
    let area = monitor.work_area();
    let (ax, ay) = (area.position.x, area.position.y);
    let (aw, ah) = (area.size.width as i32, area.size.height as i32);
    let threshold = (SNAP_DISTANCE * scale).round() as i32;

    let mut x = pos.x;
    let mut y = pos.y;
    let left = x - ax;
    let right = (ax + aw) - (x + size.width as i32);
    let top = y - ay;
    let bottom = (ay + ah) - (y + size.height as i32);
    let mut snapped = false;
    if left >= -threshold && left <= threshold {
        x = ax;
        snapped = true;
    } else if right >= -threshold && right <= threshold {
        x = ax + aw - size.width as i32;
        snapped = true;
    }
    if top >= -threshold && top <= threshold {
        y = ay;
        snapped = true;
    } else if bottom >= -threshold && bottom <= threshold {
        y = ay + ah - size.height as i32;
        snapped = true;
    }
    if !snapped {
        return false;
    }
    if x == pos.x && y == pos.y {
        // 已经在贴边位置：不动，避免自我触发循环。
        return false;
    }
    win.set_position(PhysicalPosition::new(x, y)).is_ok()
}

/// 给前端的窗口度量（测试与设置页的说明用）：当前尺寸、上下限、是否可调大小。
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FloatingMetrics {
    pub width: u32,
    pub height: u32,
    pub min_width: u32,
    pub min_height: u32,
    pub max_width: u32,
    pub max_height: u32,
    pub resizable: bool,
}

/// 读迷你窗当前的窗口度量（逻辑像素）。窗口不存在时返回 `None`。
pub fn metrics(app: &AppHandle<Wry>) -> Option<FloatingMetrics> {
    let win = app.get_webview_window(crate::reclaim::FLOATING)?;
    let size = win.inner_size().ok()?;
    let scale = win.scale_factor().unwrap_or(1.0);
    let w = (f64::from(size.width) / scale).round() as u32;
    let h = (f64::from(size.height) / scale).round() as u32;
    Some(FloatingMetrics {
        width: w,
        height: h,
        min_width: MIN_FLOATING_W,
        min_height: MIN_FLOATING_H,
        max_width: MAX_FLOATING_W,
        max_height: MAX_FLOATING_H,
        resizable: win.is_resizable().unwrap_or(false),
    })
}
