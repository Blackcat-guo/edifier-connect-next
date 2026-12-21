//! 用户设置（需求 8 全局快捷键自定义、需求 14 升级渠道预留）。
//!
//! 落盘位置与应用预设同目录（`app_config_dir`），文件名 `settings.json`。
//! 快捷键用 Tauri 的加速键字符串（如 `Ctrl+Alt+E`），注册前必须能解析——
//! 解析不了的字符串直接报错，不允许「悄悄用回默认键」这种界面与行为不一致。

use std::path::Path;

use serde::{Deserialize, Serialize};

/// 默认快捷键：与旧版硬编码值一致，升级不会改变手感。
pub const DEFAULT_FLOATING_SHORTCUT: &str = "Ctrl+Alt+E";

/// 默认升级源：本软件自己的 GitHub Release（用户 2026-12-21 要求「默认为该软件的 GitHub 仓库」）。
///
/// 仓库是公开的，未登录也能读 `releases/latest`；没有发布过版本时 GitHub 回 404，
/// `update::check` 会把它翻译成「该仓库还没有发布任何版本」，不会谎报「已是最新」。
pub const DEFAULT_UPDATE_FEED: &str =
    "https://api.github.com/repos/Blackcat-guo/edifier-connect-next/releases/latest";

/// 迷你窗默认尺寸（逻辑像素）。与 `tauri.conf.json` 的初始值保持一致。
pub const DEFAULT_FLOATING_W: u32 = 320;
pub const DEFAULT_FLOATING_H: u32 = 196;

/// 迷你窗尺寸允许范围。太小会挤掉媒体行，太大就失去「迷你」的意义。
/// 用户 2026-12-21 第 9 轮：悬浮窗要能拖动调整大小，这里是最小/最大边界。
pub const FLOATING_W_RANGE: (u32, u32) = (300, 560);
pub const FLOATING_H_RANGE: (u32, u32) = (188, 420);
/// 上下限的别名（窗口约束那边用更直白的名字）。
pub const MIN_FLOATING_W: u32 = FLOATING_W_RANGE.0;
pub const MAX_FLOATING_W: u32 = FLOATING_W_RANGE.1;
pub const MIN_FLOATING_H: u32 = FLOATING_H_RANGE.0;
pub const MAX_FLOATING_H: u32 = FLOATING_H_RANGE.1;

/// 主题取值（需求 15）。`system` 跟随系统深浅色。
pub const THEMES: [&str; 3] = ["dark", "light", "system"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    /// 显示/隐藏悬浮窗的全局快捷键（需求 8）。
    #[serde(default = "default_shortcut")]
    pub floating_shortcut: String,
    /// 升级源地址（需求 14 预留）。默认指向本仓库的 GitHub Release。
    #[serde(default = "default_update_feed")]
    pub update_feed: String,
    /// 「我的设备」列表（需求 11）：连上过的耳机按 MAC 记住，供再次连接 / 忘记。
    #[serde(default)]
    pub known_devices: Vec<KnownDevice>,
    /// 主题（需求 15）：`dark` / `light` / `system`。默认 `dark` 与旧观感一致。
    #[serde(default = "default_theme")]
    pub theme: String,
    /// 右下角型号水印（需求 16）。默认开——需求就是「有水印」，要给的是关掉的开关。
    #[serde(default = "default_true")]
    pub watermark: bool,
    /// 连上耳机后自动切回「标准/关闭」那一档降噪（需求 3，用户 2026-10-24 提的第 3 条）。
    /// 默认开：用户抱怨过「连上后还停在上一台的降噪档」。
    #[serde(default = "default_true")]
    pub auto_standard_on_connect: bool,
    /// 应用启动时自动连回上次那台耳机（需求 2 的「开机」部分）。
    #[serde(default = "default_true")]
    pub auto_connect_last: bool,
    /// 开机自启（写入 `HKCU\...\Run`）。默认关：改注册表要用户显式同意。
    #[serde(default)]
    pub launch_at_startup: bool,
    /// 迷你窗宽度（逻辑像素）。用户 2026-12-21 第 5 条：迷你窗要能自己调大小。
    #[serde(default = "default_floating_w")]
    pub floating_width: u32,
    /// 迷你窗高度（逻辑像素）。
    #[serde(default = "default_floating_h")]
    pub floating_height: u32,
    /// 附加快捷键绑定（用户 2026-12-21 第 7 条：可指定功能的多快捷键）。
    /// `floating_shortcut` 仍然是「显示/隐藏悬浮窗」的主键，这里只放额外动作。
    #[serde(default)]
    pub shortcuts: Vec<ShortcutBinding>,
    /// 主题强调色（`#rrggbb`）。空串表示用内置令牌色，不做 DIY。
    #[serde(default)]
    pub accent: String,
    /// 主窗背景图文件名（存在配置目录的 `backgrounds/` 下）。空串表示不用背景图。
    #[serde(default)]
    pub main_background: String,
    /// 悬浮窗背景图文件名。空串表示悬浮窗保持默认透明背景。
    #[serde(default)]
    pub floating_background: String,
    /// 背景图之上压的暗化层强度（0-90 %），保证文字仍然可读。
    #[serde(default = "default_background_dim")]
    pub background_dim: u8,
    /// 歌词目录（放 `.lrc` 文件）。空串表示不启用歌词。
    #[serde(default)]
    pub lyrics_dir: String,
    /// 主窗与悬浮窗都隐藏超过这么多分钟后回收页面资源（0 = 不回收）。
    #[serde(default)]
    pub idle_reclaim_minutes: u32,
    /// 电量充到 100% 时弹提示。
    #[serde(default = "default_true")]
    pub charge_alert: bool,
    /// 指定要监控的播放器（AUMID，如 `SpotifyAB.SpotifyMusic_...!Spotify`）。
    ///
    /// 空串 = 跟随系统当前会话（SMTC 的 `GetCurrentSession`）。指定后优先读该播放器；
    /// 它不在运行时回落到系统当前会话，避免「指定了一个没开的播放器就永远没歌词」。
    #[serde(default)]
    pub preferred_player: String,
    /// 歌词整体偏移微调（毫秒，正值 = 歌词晚出现）。加到 LRC 自带 `[offset:]` 之上。
    #[serde(default)]
    pub lyric_offset_ms: i64,
    /// 检测到音乐正在播放时，迷你窗自动切到「音乐模式」界面（用户 2026-12-21 第 8 轮第 1 条）。
    #[serde(default = "default_true")]
    pub music_mode_auto: bool,
    /// 本地没有歌词时允许联网取词（只发送歌名与歌手）。
    ///
    /// 默认开：用户明确要求「必须有歌词」。关掉后只用本地目录与已缓存的结果。
    #[serde(default = "default_true")]
    pub online_lyrics: bool,
    /// 随音乐跳动的特效（迷你窗音乐模式）。
    #[serde(default = "default_true")]
    pub visual_effects: bool,
}

/// 一条「动作 → 快捷键」绑定。动作名是固定枚举（见 `SHORTCUT_ACTIONS`）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShortcutBinding {
    /// 动作 id，如 `toggle-floating` / `anc-2` / `media-next`。
    pub action: String,
    /// Tauri 加速键字符串，如 `Ctrl+Alt+D`。
    pub accelerator: String,
}

/// 允许绑定的动作清单。界面按这个列表渲染，后端按它校验——
/// 两处共用一份，避免「界面能选、后端不认」。
pub const SHORTCUT_ACTIONS: [&str; 16] = [
    "toggle-floating",
    "show-main",
    "reconnect",
    "anc-1",
    "anc-2",
    "anc-3",
    "eq-0",
    "eq-1",
    "eq-2",
    "eq-3",
    "game-mode",
    "media-toggle",
    "media-next",
    "media-prev",
    "shutdown",
    "toggle-theme",
];

/// 空闲回收分钟数上限（一天）。
pub const IDLE_RECLAIM_MAX_MINUTES: u32 = 1440;

fn default_background_dim() -> u8 {
    60
}

fn default_floating_w() -> u32 {
    DEFAULT_FLOATING_W
}

fn default_floating_h() -> u32 {
    DEFAULT_FLOATING_H
}

fn default_update_feed() -> String {
    DEFAULT_UPDATE_FEED.to_string()
}

fn default_theme() -> String {
    "dark".to_string()
}

fn default_true() -> bool {
    true
}

/// 一台连过的耳机。「我的设备」只展示我们真的连上过并读到型号的那些。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KnownDevice {
    /// 经典 MAC（`CC:14:BC:1E:96:0E`）。BLE 广播地址在部分机型上与它不同，故只用它做身份。
    pub mac: String,
    /// 设备自报的名字（`0xC9`）。
    pub name: String,
    /// 产品库里查到的型号名；查不到就留空（不猜）。
    #[serde(default)]
    pub model: String,
    /// 最近一次连上的 Unix 秒。
    #[serde(default)]
    pub last_seen: u64,
}

fn default_shortcut() -> String {
    DEFAULT_FLOATING_SHORTCUT.to_string()
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            floating_shortcut: default_shortcut(),
            update_feed: default_update_feed(),
            known_devices: Vec::new(),
            theme: default_theme(),
            watermark: true,
            auto_standard_on_connect: true,
            auto_connect_last: true,
            launch_at_startup: false,
            floating_width: DEFAULT_FLOATING_W,
            floating_height: DEFAULT_FLOATING_H,
            shortcuts: Vec::new(),
            accent: String::new(),
            main_background: String::new(),
            floating_background: String::new(),
            background_dim: default_background_dim(),
            lyrics_dir: String::new(),
            idle_reclaim_minutes: 0,
            charge_alert: true,
            preferred_player: String::new(),
            lyric_offset_ms: 0,
            music_mode_auto: true,
            online_lyrics: true,
            visual_effects: true,
        }
    }
}

impl AppSettings {
    /// 校验：快捷键必须能被解析；升级源留空合法（表示关闭更新检查）；主题只能是三个已知值。
    pub fn validate(&self) -> Result<(), String> {
        validate_shortcut(&self.floating_shortcut)?;
        if !self.update_feed.is_empty() && !self.update_feed.starts_with("https://") {
            return Err("升级源必须是 https:// 地址（留空表示关闭更新检查）".into());
        }
        if !THEMES.contains(&self.theme.as_str()) {
            return Err(format!(
                "主题只能是 dark / light / system，收到 {}",
                self.theme
            ));
        }
        if !(FLOATING_W_RANGE.0..=FLOATING_W_RANGE.1).contains(&self.floating_width) {
            return Err(format!(
                "迷你窗宽度必须在 {}-{} 之间，收到 {}",
                FLOATING_W_RANGE.0, FLOATING_W_RANGE.1, self.floating_width
            ));
        }
        if !(FLOATING_H_RANGE.0..=FLOATING_H_RANGE.1).contains(&self.floating_height) {
            return Err(format!(
                "迷你窗高度必须在 {}-{} 之间，收到 {}",
                FLOATING_H_RANGE.0, FLOATING_H_RANGE.1, self.floating_height
            ));
        }
        if !self.accent.is_empty() && !is_hex_color(&self.accent) {
            return Err(format!(
                "强调色必须是 #rrggbb 形式，收到 {}",
                self.accent
            ));
        }
        if self.background_dim > 90 {
            return Err(format!(
                "背景暗化不能超过 90%（否则内容看不清），收到 {}",
                self.background_dim
            ));
        }
        if self.idle_reclaim_minutes > IDLE_RECLAIM_MAX_MINUTES {
            return Err(format!(
                "空闲回收时间不能超过 {IDLE_RECLAIM_MAX_MINUTES} 分钟，收到 {}",
                self.idle_reclaim_minutes
            ));
        }
        if !(-30_000..=30_000).contains(&self.lyric_offset_ms) {
            return Err(format!(
                "歌词偏移必须在 -30000..30000 毫秒之间，收到 {}",
                self.lyric_offset_ms
            ));
        }
        // 播放器 AUMID 只允许字母数字与 . _ - ! ，不接受任意字符（它会进日志与设置文件）。
        if !self.preferred_player.is_empty()
            && !self
                .preferred_player
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '!'))
        {
            return Err(format!(
                "播放器标识不合法：{}（应为 AUMID，只含字母数字与 . _ - !）",
                self.preferred_player
            ));
        }
        if self.shortcuts.len() > SHORTCUT_ACTIONS.len() {
            return Err("快捷键绑定条数超出动作总数".into());
        }
        let mut seen: Vec<&str> = Vec::new();
        let mut keys: Vec<String> = Vec::new();
        for b in &self.shortcuts {
            if !SHORTCUT_ACTIONS.contains(&b.action.as_str()) {
                return Err(format!("未知的快捷键动作：{}", b.action));
            }
            if seen.contains(&b.action.as_str()) {
                return Err(format!("动作 {} 绑定了不止一次", b.action));
            }
            seen.push(&b.action);
            validate_shortcut(&b.accelerator)?;
            // 两个动作绑同一个键时，系统只会把事件发给先注册的那个，必须提前拒绝。
            let norm = b.accelerator.trim().to_lowercase();
            if norm == self.floating_shortcut.trim().to_lowercase() {
                return Err(format!(
                    "快捷键 {} 与「显示/隐藏悬浮窗」重复",
                    b.accelerator
                ));
            }
            if keys.contains(&norm) {
                return Err(format!("快捷键 {} 被两个动作占用", b.accelerator));
            }
            keys.push(norm);
        }
        Ok(())
    }

    /// 记录一次成功连接：同 MAC 覆盖（保留首次顺序），最新一次排到最前。
    pub fn remember_device(&mut self, device: KnownDevice) {
        self.known_devices.retain(|d| !d.mac.eq_ignore_ascii_case(&device.mac));
        self.known_devices.insert(0, device);
        self.known_devices.truncate(20);
    }

    /// 忘记一台设备；返回是否真的删掉了。
    pub fn forget_device(&mut self, mac: &str) -> bool {
        let before = self.known_devices.len();
        self.known_devices.retain(|d| !d.mac.eq_ignore_ascii_case(mac));
        self.known_devices.len() != before
    }

    /// 实际生效的升级源。
    ///
    /// 空串表示「用内置默认」，不是「关闭更新」——旧版存档里这一项恒为空，
    /// 若把空当成关闭，升级到本版后所有老用户都收不到更新提示。
    pub fn resolved_update_feed(&self) -> &str {
        let t = self.update_feed.trim();
        if t.is_empty() {
            DEFAULT_UPDATE_FEED
        } else {
            t
        }
    }
}

/// 快捷键字符串的基本形态校验（修饰键 + 一个主键）。
///
/// 真正的合法性由 `tauri_plugin_global_shortcut::Shortcut::from_str` 决定，
/// 这里先挡住空串与缺主键这类明显错误，避免拿解析错误当用户提示。
pub fn validate_shortcut(text: &str) -> Result<(), String> {
    let t = text.trim();
    if t.is_empty() {
        return Err("快捷键不能为空".into());
    }
    let parts: Vec<&str> = t.split('+').collect();
    if parts.len() < 2 {
        return Err("快捷键至少要有一个修饰键，例如 Ctrl+Alt+E".into());
    }
    if parts.iter().any(|p| p.trim().is_empty()) {
        return Err("快捷键里有空的键位（检查是否多写了 +）".into());
    }
    Ok(())
}

fn path(dir: &Path) -> std::path::PathBuf {
    dir.join("settings.json")
}

/// `#rrggbb`（允许 `#rgb` 简写）判定。只用于 DIY 强调色，不引入解析库。
fn is_hex_color(text: &str) -> bool {
    let t = text.trim();
    let body = match t.strip_prefix('#') {
        Some(rest) => rest,
        None => return false,
    };
    if body.len() != 6 && body.len() != 3 {
        return false;
    }
    body.chars().all(|c| c.is_ascii_hexdigit())
}

/// 读设置；文件不存在或损坏都退回默认值（不阻断启动）。
pub fn load(dir: &Path) -> AppSettings {
    match std::fs::read_to_string(path(dir)) {
        Ok(text) => match serde_json::from_str::<AppSettings>(&text) {
            Ok(s) if s.validate().is_ok() => s,
            Ok(s) => {
                eprintln!("[settings] 存档不合法（{}），用默认值", s.floating_shortcut);
                AppSettings::default()
            }
            Err(e) => {
                eprintln!("[settings] 解析失败：{e}，用默认值");
                AppSettings::default()
            }
        },
        Err(_) => AppSettings::default(),
    }
}

pub fn save(dir: &Path, settings: &AppSettings) -> Result<(), String> {
    settings.validate()?;
    std::fs::create_dir_all(dir).map_err(|e| format!("创建设置目录失败：{e}"))?;
    let text = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    std::fs::write(path(dir), text).map_err(|e| format!("写入设置失败：{e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_valid_and_matches_legacy() {
        let d = AppSettings::default();
        assert_eq!(d.floating_shortcut, "Ctrl+Alt+E");
        assert!(d.validate().is_ok());
    }

    #[test]
    fn theme_accepts_three_values_and_rejects_noise() {
        // 需求 15：主题只能是 dark / light / system。
        // 允许任意字符串会让前端拿着一个不认识的值渲染出「两不像」的界面。
        let mut s = AppSettings::default();
        assert_eq!(s.theme, "dark", "默认仍是深色，升级不改观感");
        for ok in THEMES {
            s.theme = ok.to_string();
            assert!(s.validate().is_ok(), "{ok} 应被接受");
        }
        for bad in ["", "Dark", "auto", "blue"] {
            s.theme = bad.to_string();
            let err = s.validate().expect_err("应拒绝");
            assert!(err.contains("dark / light / system"), "报错要列出合法值：{err}");
        }
    }

    #[test]
    fn watermark_defaults_on_and_old_files_keep_it_on() {
        // 需求 16：水印是默认功能，旧存档缺该键时必须补成 true，
        // 否则「升级后水印莫名消失」会被当成 bug。
        assert!(AppSettings::default().watermark);
        let old = r#"{"floatingShortcut":"Ctrl+Alt+E","updateFeed":""}"#;
        let parsed: AppSettings = serde_json::from_str(old).expect("旧存档要能解析");
        assert!(parsed.watermark, "旧存档缺 watermark 时要补成 true");
        assert_eq!(parsed.theme, "dark", "旧存档缺 theme 时要补成 dark");
    }

    #[test]
    fn shortcut_needs_modifier_and_key() {
        assert!(validate_shortcut("Ctrl+Alt+E").is_ok());
        assert!(validate_shortcut("Alt+Shift+F5").is_ok());
        assert!(validate_shortcut("").is_err());
        assert!(validate_shortcut("E").is_err());
        assert!(validate_shortcut("Ctrl+").is_err());
    }

    #[test]
    fn update_feed_must_be_https_or_empty() {
        let mut s = AppSettings::default();
        s.update_feed.clear();
        assert!(s.validate().is_ok(), "空串合法：表示用内置默认源");
        s.update_feed = "https://example.com/feed.json".into();
        assert!(s.validate().is_ok());
        s.update_feed = "http://example.com/feed.json".into();
        assert!(s.validate().is_err());
    }

    #[test]
    fn empty_update_feed_falls_back_to_builtin_repo() {
        // 用户 2026-12-21 第 2 条：升级源默认指向本软件的 GitHub 仓库。
        // 旧存档里这一项是空串，必须解析成内置默认，而不是「关闭更新」。
        assert_eq!(AppSettings::default().update_feed, DEFAULT_UPDATE_FEED);
        let mut s = AppSettings::default();
        s.update_feed.clear();
        assert_eq!(s.resolved_update_feed(), DEFAULT_UPDATE_FEED);
        s.update_feed = "https://example.com/feed.json".into();
        assert_eq!(s.resolved_update_feed(), "https://example.com/feed.json");
        let old = r#"{"floatingShortcut":"Ctrl+Alt+E","updateFeed":""}"#;
        let parsed: AppSettings = serde_json::from_str(old).expect("旧存档要能解析");
        assert_eq!(parsed.resolved_update_feed(), DEFAULT_UPDATE_FEED);
    }

    #[test]
    fn floating_size_defaults_and_range_are_enforced() {
        // 用户 2026-12-21 第 5 条：迷你窗要能调大小，所以尺寸进设置。
        let mut s = AppSettings::default();
        assert_eq!(s.floating_width, DEFAULT_FLOATING_W);
        assert_eq!(s.floating_height, DEFAULT_FLOATING_H);
        s.floating_width = FLOATING_W_RANGE.0;
        s.floating_height = FLOATING_H_RANGE.1;
        assert!(s.validate().is_ok(), "边界值应被接受");
        s.floating_width = FLOATING_W_RANGE.0 - 1;
        assert!(s.validate().is_err(), "过窄必须拒绝，否则媒体行会被挤掉");
        s.floating_width = DEFAULT_FLOATING_W;
        s.floating_height = FLOATING_H_RANGE.1 + 1;
        assert!(s.validate().is_err(), "过高必须拒绝");
        // 旧存档没有这两个字段，要退化成默认值而不是解析失败。
        let old = r#"{"floatingShortcut":"Ctrl+Alt+E"}"#;
        let parsed: AppSettings = serde_json::from_str(old).expect("旧存档要能解析");
        assert_eq!(parsed.floating_width, DEFAULT_FLOATING_W);
        assert_eq!(parsed.floating_height, DEFAULT_FLOATING_H);
    }

    #[test]
    fn new_appearance_and_shortcut_fields_are_validated() {
        let mut s = AppSettings::default();
        assert!(s.validate().is_ok(), "默认值必须自洽");
        assert_eq!(s.background_dim, 60);
        assert!(s.charge_alert, "满电提示默认开");
        assert_eq!(s.idle_reclaim_minutes, 0, "默认不回收页面资源");

        s.accent = "#0a84ff".into();
        assert!(s.validate().is_ok());
        s.accent = "0a84ff".into();
        assert!(s.validate().is_err(), "缺 # 的色值要拒绝");

        s.accent.clear();
        s.background_dim = 91;
        assert!(s.validate().is_err(), "暗化超过 90% 要拒绝");

        s.background_dim = 60;
        s.idle_reclaim_minutes = IDLE_RECLAIM_MAX_MINUTES + 1;
        assert!(s.validate().is_err());

        s.idle_reclaim_minutes = 0;
        s.shortcuts = vec![ShortcutBinding {
            action: "no-such-action".into(),
            accelerator: "Ctrl+Alt+K".into(),
        }];
        assert!(s.validate().is_err(), "未知动作要拒绝");

        s.shortcuts = vec![
            ShortcutBinding {
                action: "media-next".into(),
                accelerator: "Ctrl+Alt+K".into(),
            },
            ShortcutBinding {
                action: "media-prev".into(),
                accelerator: "Ctrl+Alt+K".into(),
            },
        ];
        assert!(s.validate().is_err(), "同一个键绑两个动作要拒绝");

        s.shortcuts = vec![ShortcutBinding {
            action: "media-next".into(),
            accelerator: DEFAULT_FLOATING_SHORTCUT.into(),
        }];
        assert!(s.validate().is_err(), "与悬浮窗主键冲突要拒绝");

        s.shortcuts = vec![
            ShortcutBinding {
                action: "media-next".into(),
                accelerator: "Ctrl+Alt+K".into(),
            },
            ShortcutBinding {
                action: "media-next".into(),
                accelerator: "Ctrl+Alt+L".into(),
            },
        ];
        assert!(s.validate().is_err(), "同一动作绑两次要拒绝");
    }

    #[test]
    fn old_settings_files_get_new_defaults() {
        // 旧存档没有本轮新增字段，必须补默认值而不是解析失败。
        let old = r#"{"floatingShortcut":"Ctrl+Alt+E","updateFeed":""}"#;
        let parsed: AppSettings = serde_json::from_str(old).expect("旧存档要能解析");
        assert!(parsed.shortcuts.is_empty());
        assert!(parsed.accent.is_empty());
        assert!(parsed.main_background.is_empty());
        assert!(parsed.floating_background.is_empty());
        assert_eq!(parsed.background_dim, 60);
        assert!(parsed.lyrics_dir.is_empty());
        assert_eq!(parsed.idle_reclaim_minutes, 0);
        assert!(parsed.charge_alert);
        assert!(parsed.preferred_player.is_empty(), "旧存档默认跟随系统当前会话");
        assert_eq!(parsed.lyric_offset_ms, 0);
        assert!(parsed.music_mode_auto, "音乐模式自动切换默认开");
    }

    #[test]
    fn player_and_lyric_offset_fields_are_validated() {
        let mut s = AppSettings::default();
        s.preferred_player = "SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify".into();
        assert!(s.validate().is_ok(), "合法 AUMID 应通过");
        s.preferred_player = "C:\\Program Files\\evil.exe".into();
        assert!(s.validate().is_err(), "带路径分隔符的标识要拒绝");
        s.preferred_player.clear();

        s.lyric_offset_ms = -500;
        assert!(s.validate().is_ok());
        s.lyric_offset_ms = 30_001;
        assert!(s.validate().is_err(), "超过 30 s 的偏移要拒绝");
        s.lyric_offset_ms = -30_001;
        assert!(s.validate().is_err());
    }

    #[test]
    fn load_round_trip() {
        let dir = std::env::temp_dir().join(format!("edifier-settings-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let s = AppSettings {
            floating_shortcut: "Ctrl+Shift+Q".into(),
            update_feed: String::new(),
            known_devices: Vec::new(),
            theme: "light".into(),
            watermark: false,
            // 三个新开关显式写反值：round-trip 断言才真的在测序列化，而不是碰巧都等于默认值。
            auto_standard_on_connect: false,
            auto_connect_last: false,
            launch_at_startup: true,
            floating_width: 420,
            floating_height: 300,
            shortcuts: vec![ShortcutBinding {
                action: "media-next".into(),
                accelerator: "Ctrl+Alt+Right".into(),
            }],
            accent: "#ff375f".into(),
            main_background: "main-bg.png".into(),
            floating_background: String::new(),
            background_dim: 40,
            lyrics_dir: "D:\\Lyrics".into(),
            idle_reclaim_minutes: 15,
            charge_alert: false,
            preferred_player: "SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify".into(),
            lyric_offset_ms: -250,
            music_mode_auto: false,
            online_lyrics: false,
            visual_effects: false,
        };
        save(&dir, &s).unwrap();
        assert_eq!(load(&dir), s);
        // 损坏的文件不阻断启动，退回默认值。
        std::fs::write(dir.join("settings.json"), "{ not json").unwrap();
        assert_eq!(load(&dir), AppSettings::default());
        std::fs::remove_dir_all(&dir).ok();
    }

    fn device(mac: &str, name: &str) -> KnownDevice {
        KnownDevice {
            mac: mac.into(),
            name: name.into(),
            model: String::new(),
            last_seen: 0,
        }
    }

    #[test]
    fn remember_moves_to_front_and_dedups_by_mac() {
        let mut s = AppSettings::default();
        s.remember_device(device("CC:14:BC:1E:96:0E", "edif"));
        s.remember_device(device("AA:BB:CC:DD:EE:FF", "other"));
        assert_eq!(s.known_devices[0].mac, "AA:BB:CC:DD:EE:FF");
        // 同 MAC（大小写不同）只保留一条，并排到最前。
        s.remember_device(device("cc:14:bc:1e:96:0e", "edif 改名"));
        assert_eq!(s.known_devices.len(), 2);
        assert_eq!(s.known_devices[0].mac, "cc:14:bc:1e:96:0e");
        assert_eq!(s.known_devices[1].mac, "AA:BB:CC:DD:EE:FF");
    }

    #[test]
    fn forget_reports_whether_it_removed() {
        let mut s = AppSettings::default();
        s.remember_device(device("CC:14:BC:1E:96:0E", "edif"));
        assert!(s.forget_device("cc:14:bc:1e:96:0e"));
        assert!(!s.forget_device("cc:14:bc:1e:96:0e"));
        assert!(s.known_devices.is_empty());
    }

    #[test]
    fn known_devices_survive_old_settings_files() {
        // 旧版 settings.json 没有 knownDevices 字段，必须退化成空列表而不是解析失败。
        let dir = std::env::temp_dir().join(format!("edifier-settings-old-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("settings.json"),
            r#"{"floatingShortcut":"Ctrl+Alt+E","updateFeed":""}"#,
        )
        .unwrap();
        let loaded = load(&dir);
        assert_eq!(loaded.floating_shortcut, "Ctrl+Alt+E");
        assert!(loaded.known_devices.is_empty());
        std::fs::remove_dir_all(&dir).ok();
    }
}
