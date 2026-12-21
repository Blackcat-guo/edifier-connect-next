//! 托盘图标与菜单（需求：托盘里能切降噪/音效/游戏模式、开关迷你模式、退出）。
//!
//! 为什么勾选状态要单独刷新：Windows 的托盘菜单是原生菜单，状态不会自己跟着设备走，
//! 所以后台泵每发现状态变化就调一次 [`refresh`]，否则用户看到的勾选会和耳机实际档位对不上。
//!
//! 菜单项的 id 是唯一契约，格式固定：`anc-<档位>` / `eq-<档位>` / `game-mode` /
//! `floating` / `show-main` / `reconnect` / `quit`。改 id 必须同时改 [`on_menu_event`] 里的匹配。
//!
//! 交互口径：**左键点托盘直接回主窗，右键才弹菜单**（Windows 常见习惯）。
//! 旧代码把 `show_menu_on_left_click` 设为 true，左键只弹菜单；与 AGENTS §5.5 记录的
//! 目标行为相反，2026-10-27 一并纠正。

use tauri::menu::{CheckMenuItem, IsMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Wry};

use crate::commands::AppState;

/// 菜单槽位：档位字节的**候选全集**（不是「这台耳机一定有这些档位」）。
///
/// 真实档位名与个数由官方组表决定（`core::tables`），而组号要连上设备读 `0xD8` 才知道。
/// 所以菜单先按全集建好、标签写成「模式 N / 音效 N」，连上之后 [`refresh`] 再用组表
/// 把标签改成真名、并把该组不存在的档位隐藏起来。**不要**在这里写死「标准/古典/流行/摇滚」——
/// 那是旧版的错表（2026-10-24 用户报「音效预设有问题」的原因之一）。
pub const ANC_SLOTS: [u8; 7] = [1, 2, 3, 4, 5, 6, 7];

/// 音效槽位全集（EQ 组表最大到 7）。
pub const EQ_SLOTS: [u8; 8] = [0, 1, 2, 3, 4, 5, 6, 7];

/// 菜单项句柄：托盘存活期间要一直持有，用来同步勾选状态。
pub struct TrayHandles {
    pub anc: Vec<CheckMenuItem<Wry>>,
    pub eq: Vec<CheckMenuItem<Wry>>,
    pub anc_menu: Submenu<Wry>,
    pub eq_menu: Submenu<Wry>,
    /// 顶层菜单：能力位为假时要整项摘掉「游戏模式」，只能从顶层菜单上动手。
    pub menu: Menu<Wry>,
    /// 当前子菜单里实际挂着哪些档位。Tauri 2 的菜单项没有 `set_visible`，
    /// 要「只显示存在的档位」只能增删子菜单项，这里记着上一次的集合用于比对。
    /// `None` 表示现在挂的是「未连接」占位项。
    pub anc_shown: std::sync::Mutex<Option<Vec<u8>>>,
    pub eq_shown: std::sync::Mutex<Option<Vec<u8>>>,
    pub anc_placeholder: MenuItem<Wry>,
    pub eq_placeholder: MenuItem<Wry>,
    pub game: CheckMenuItem<Wry>,
    pub floating: CheckMenuItem<Wry>,
}

/// 托管状态：菜单句柄 + 托盘图标本体。
///
/// 图标必须一直活着，否则 Windows 上图标会在第一帧后消失（`TrayIcon` 的 Drop 会移除图标）。
/// 用 `Mutex` 包一层只是为了满足 `Sync`，逻辑上从不会被并发访问。
pub struct TrayRuntime {
    pub handles: TrayHandles,
    pub icon: std::sync::Mutex<TrayIcon<Wry>>,
}

/// 创建托盘图标与菜单。`checked` 由调用方按当前快照传入，避免一上来就显示错档位。
pub fn build(app: &AppHandle<Wry>) -> tauri::Result<TrayRuntime> {
    let anc_items = ANC_SLOTS
        .iter()
        .map(|level| {
            CheckMenuItem::with_id(
                app,
                format!("anc-{level}"),
                format!("模式 {level}"),
                true,
                false,
                None::<&str>,
            )
        })
        .collect::<tauri::Result<Vec<_>>>()?;
    let anc_refs: Vec<&dyn IsMenuItem<Wry>> = anc_items
        .iter()
        .map(|i| i as &dyn IsMenuItem<Wry>)
        .collect();
    let anc_menu = Submenu::with_items(app, "降噪模式", true, &anc_refs)?;

    let eq_items = EQ_SLOTS
        .iter()
        .map(|level| {
            CheckMenuItem::with_id(
                app,
                format!("eq-{level}"),
                format!("音效 {level}"),
                true,
                false,
                None::<&str>,
            )
        })
        .collect::<tauri::Result<Vec<_>>>()?;
    let eq_refs: Vec<&dyn IsMenuItem<Wry>> = eq_items
        .iter()
        .map(|i| i as &dyn IsMenuItem<Wry>)
        .collect();
    let eq_menu = Submenu::with_items(app, "音效预设", true, &eq_refs)?;

    // 游戏模式只有一台设备、一个开关，和 ANC/EQ 的档位列表不同，直接放顶层。
    // 能力位不支持时由 `refresh()` 直接移除这一项（用户 2026-12-21 第 9 条：
    // 托盘里不留「该机型不支持」这种空白/禁用占位项）。
    let game = CheckMenuItem::with_id(app, "game-mode", "游戏模式", true, false, None::<&str>)?;
    let floating = CheckMenuItem::with_id(app, "floating", "迷你模式", true, false, None::<&str>)?;
    let show_main = MenuItem::with_id(app, "show-main", "显示主窗口", true, None::<&str>)?;
    let reconnect = MenuItem::with_id(app, "reconnect", "重新连接", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
    let sep1 = PredefinedMenuItem::separator(app)?;
    let sep2 = PredefinedMenuItem::separator(app)?;

    // 未连接时的占位项：两个子菜单不能是空的（空子菜单在 Windows 上点不开）。
    let anc_placeholder =
        MenuItem::with_id(app, "anc-placeholder", "连接耳机后可用", false, None::<&str>)?;
    let eq_placeholder =
        MenuItem::with_id(app, "eq-placeholder", "连接耳机后可用", false, None::<&str>)?;

    let menu = Menu::with_items(
        app,
        &[
            &anc_menu as &dyn IsMenuItem<Wry>,
            &eq_menu,
            &game,
            &sep1,
            &floating,
            &show_main,
            &reconnect,
            &sep2,
            &quit,
        ],
    )?;

    let mut builder = TrayIconBuilder::with_id("main");
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    let icon = builder
        .tooltip("EDIFIER Connect Next")
        .menu(&menu)
        // 左键回主窗，右键才弹菜单（Windows 习惯）。菜单仍然可从右键打开。
        .show_menu_on_left_click(false)
        .on_menu_event(on_menu_event)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle().clone();
                if let Err(e) = crate::commands::set_window_mode(app, "main".into()) {
                    eprintln!("[tray] 左键回主窗失败：{e}");
                }
            }
        })
        .build(app)?;

    Ok(TrayRuntime {
        handles: TrayHandles {
            anc: anc_items,
            eq: eq_items,
            anc_menu,
            eq_menu,
            menu,
            // 建菜单时两个子菜单里放的是全部槽位，占位项还没挂上。
            anc_shown: std::sync::Mutex::new(Some(ANC_SLOTS.to_vec())),
            eq_shown: std::sync::Mutex::new(Some(EQ_SLOTS.to_vec())),
            anc_placeholder,
            eq_placeholder,
            game,
            floating,
        },
        icon: std::sync::Mutex::new(icon),
    })
}

/// 把勾选状态与标签刷成设备当前值。
///
/// `anc_group` / `eq_group` 来自 `0xD8` 能力位（`ncGroupIndex` / `eqGroupIndex`）。读到组号后：
/// 标签改成官方组表里的真名，并把该组**不存在**的档位从子菜单里摘掉——否则菜单会列出
/// 一堆设备根本没有的档位（旧版硬编码 5 档，其中「自定义」W820NB 根本没有，这就是
/// 「音效预设不对」）。Tauri 2 的 `CheckMenuItem` 没有 `set_visible`，所以这里是
/// **重建子菜单项**：集合变了才动菜单，没变只更新勾选。
/// `None` 表示还没读到组号，此时挂一条「连接耳机后可用」的占位项（空子菜单点不开）。
pub fn refresh(
    rt: &TrayRuntime,
    anc_group: Option<u8>,
    eq_group: Option<u8>,
    anc: Option<u8>,
    eq: Option<u8>,
    game_supported: bool,
    game_on: Option<bool>,
    floating_visible: bool,
) {
    // 只在组号已知时才谈「这个组有哪些档位」；未知时显示全部槽位名（不猜名字）。
    let anc_want: Option<Vec<u8>> = anc_group.map(|g| {
        edifier_core::tables::anc_modes(g)
            .into_iter()
            .map(|m| m.level)
            .collect()
    });
    let eq_want: Option<Vec<u8>> = eq_group.map(|g| {
        edifier_core::tables::eq_presets(g)
            .into_iter()
            .map(|p| p.level)
            .collect()
    });

    rebuild_submenu(
        &rt.handles.anc_menu,
        &rt.handles.anc,
        &rt.handles.anc_shown,
        &rt.handles.anc_placeholder,
        ANC_SLOTS.as_slice(),
        anc_want.as_deref(),
        |level| {
            anc_group
                .and_then(|g| edifier_core::tables::anc_name(g, level))
                .map(str::to_string)
                .unwrap_or_else(|| format!("模式 {level}"))
        },
    );
    rebuild_submenu(
        &rt.handles.eq_menu,
        &rt.handles.eq,
        &rt.handles.eq_shown,
        &rt.handles.eq_placeholder,
        EQ_SLOTS.as_slice(),
        eq_want.as_deref(),
        |level| {
            eq_group
                .and_then(|g| edifier_core::tables::eq_name(g, level))
                .map(str::to_string)
                .unwrap_or_else(|| format!("音效 {level}"))
        },
    );

    for (i, item) in rt.handles.anc.iter().enumerate() {
        let _ = item.set_checked(anc == Some(ANC_SLOTS[i]));
    }
    for (i, item) in rt.handles.eq.iter().enumerate() {
        let _ = item.set_checked(eq == Some(EQ_SLOTS[i]));
    }

    // 游戏模式：不支持时直接摘掉，不留禁用占位（用户 2026-12-21 第 9 条）。
    let present = rt
        .handles
        .menu
        .get(&tauri::menu::MenuId::new("game-mode"))
        .is_some();
    match (game_supported, present) {
        (true, false) => {
            let _ = rt.handles.menu.append(&rt.handles.game);
        }
        (false, true) => {
            let _ = rt.handles.menu.remove(&rt.handles.game);
        }
        _ => {}
    }
    if game_supported {
        let _ = rt.handles.game.set_text("游戏模式（低延迟）");
        let _ = rt.handles.game.set_checked(game_on == Some(true));
    }
    let _ = rt.handles.floating.set_checked(floating_visible);
}

/// 把子菜单项对齐到「本机型真实存在的档位」。
///
/// `slots` 是全量槽位（菜单项句柄按它建立，下标即槽位），`want` 是本次应该显示的档位；
/// `want == None` 表示还没读到组号，挂占位项。集合与上次一致时不动菜单，避免每次状态
/// 变化都重建原生菜单（Windows 上重建有可见闪烁）。
fn rebuild_submenu<F>(
    menu: &Submenu<Wry>,
    items: &[CheckMenuItem<Wry>],
    shown: &std::sync::Mutex<Option<Vec<u8>>>,
    placeholder: &MenuItem<Wry>,
    slots: &[u8],
    want: Option<&[u8]>,
    label: F,
) where
    F: Fn(u8) -> String,
{
    let mut guard = match shown.lock() {
        Ok(g) => g,
        Err(_) => return,
    };
    let want_vec: Option<Vec<u8>> = want.map(|w| w.to_vec());
    if *guard == want_vec {
        // 集合没变：只刷新文字（档位名来自组表，组号变了文字才需要变，这里顺手保证一致）。
        if let Some(list) = want_vec.as_deref() {
            for level in list {
                if let Some(idx) = slots.iter().position(|s| s == level) {
                    let _ = items[idx].set_text(label(*level));
                }
            }
        }
        return;
    }
    // 集合变了：清空后按需重挂。逐个移除比 remove_at 更稳（顺序与句柄无关）。
    let existing = menu.items().unwrap_or_default();
    for kind in existing {
        let _ = menu.remove(&kind);
    }
    match want_vec.as_deref() {
        Some(list) if !list.is_empty() => {
            for level in list {
                if let Some(idx) = slots.iter().position(|s| s == level) {
                    let _ = items[idx].set_text(label(*level));
                    let _ = menu.append(&items[idx]);
                }
            }
        }
        _ => {
            let _ = menu.append(placeholder);
        }
    }
    *guard = want_vec;
}

/// 托盘悬停提示：不打开主窗时用户唯一能看到的状态，所以每次状态变化都刷。
pub fn set_tooltip(rt: &TrayRuntime, text: &str) {
    if let Ok(icon) = rt.icon.lock() {
        let _ = icon.set_tooltip(Some(text));
    }
}

fn on_menu_event(app: &AppHandle<Wry>, event: MenuEvent) {
    let id = event.id().as_ref().to_string();
    let app = app.clone();
    // 菜单回调在主线程同步执行，命令是异步的，所以挪到异步运行时里跑；
    // 失败一律走 `app-error` 事件让界面显示原因，不静默。
    tauri::async_runtime::spawn(async move {
        let outcome = match id.as_str() {
            "floating" => crate::commands::set_window_mode(app.clone(), "floating".into()),
            "show-main" => crate::commands::set_window_mode(app.clone(), "main".into()),
            // 托盘里直接重连：设备掉线后不必回主窗找按钮。
            "reconnect" => crate::commands::reconnect_last(app.clone()).await,
            // 游戏模式是单个开关：按当前快照取反，不支持时命令层会拒绝并给原因。
            "game-mode" => {
                let st = app.state::<AppState>();
                let current = {
                    let guard = st.session.lock().await;
                    guard
                        .as_ref()
                        .and_then(|s| s.snapshot().game_on)
                        .unwrap_or(false)
                };
                crate::commands::set_game_mode(st, !current)
                    .await
                    .map(|_| ())
            }
            "quit" => {
                app.exit(0);
                Ok(())
            }
            other => {
                if let Some(rest) = other.strip_prefix("anc-") {
                    match rest.parse::<u8>() {
                        Ok(level) => {
                            // 托盘菜单只给档位；可调增益那一档由命令层给默认增益（16）。
                            crate::commands::set_anc_level(app.state::<AppState>(), level, None).await
                        }
                        Err(e) => Err(format!("菜单项 id「{other}」不是合法档位：{e}")),
                    }
                } else if let Some(rest) = other.strip_prefix("eq-") {
                    match rest.parse::<u8>() {
                        Ok(level) => {
                            crate::commands::set_eq_level(app.state::<AppState>(), level).await
                        }
                        Err(e) => Err(format!("菜单项 id「{other}」不是合法档位：{e}")),
                    }
                } else {
                    Err(format!("未识别的托盘菜单项：{other}"))
                }
            }
        };
        if let Err(e) = outcome {
            eprintln!("[tray] {e}");
            app.emit("app-error", e).ok();
        }
        app.emit("state-changed", ()).ok();
    });
}

