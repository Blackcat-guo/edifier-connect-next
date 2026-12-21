//! 歌词（悬浮窗歌词显示，用户 2026-12-21 第 5 条）。
//!
//! 歌词来源是本地 `.lrc` 文件：用户在设置里指定一个目录，播放某首歌时按
//! 「标题」或「标题 - 歌手」去找同名文件。**不联网抓歌词**——那既不可靠也会把
//! 歌名发给第三方。
//!
//! 解析规则借鉴了两个 Rust 实现的实战经验（本仓库不引它们的代码，只吸收做法）：
//! - `tranxuanthang/lrcget`：小数秒按位数换算（`.5` = 500 ms，`.05` = 50 ms，
//!   `.005` = 5 ms），一行可带多个时间标签。
//! - `oneincase/media-bridge`：支持 `[offset:±ms]` 整体偏移、剥离增强型 LRC 的
//!   `<00:12.34>` 逐字标签、`[mm:ss:xx]` 三段式按「秒:小数秒」而不是「时:分:秒」解，
//!   以及**没有时间轴的纯文本歌词**单独标记（`synced=false`），不要当成坏文件丢掉。
//!
//! 时间轴本身来自 SMTC 的播放位置（见 `media.rs`），由前端按毫秒比对。

use std::path::{Path, PathBuf};

use serde::Serialize;

/// 一行歌词。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LyricLine {
    /// 该行开始时间（毫秒，未加 offset 的原始值）。
    pub at_ms: u64,
    pub text: String,
}

/// 一份歌词。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Lyrics {
    /// 命中的文件路径；没找到就是 `None`。
    pub path: Option<String>,
    /// 是否有时间轴。`false` 表示这是纯文本歌词（只能整段显示，不能跟着播放走）。
    pub synced: bool,
    /// LRC 头部 `[offset:±ms]` 声明的整体偏移。正值表示歌词整体**晚**出现。
    pub offset_ms: i64,
    /// 这份歌词的来源：`local`（设置里的目录）/ `cache`（之前联网落盘）/ `online`
    /// （刚联网取到）/ `none`（没有歌词）。界面据此显示提示，不猜。
    pub source: String,
    pub lines: Vec<LyricLine>,
}

impl Default for Lyrics {
    /// 「没有歌词」也是一种明确状态，`source` 必须是 `none` 而不是空串——
    /// 空串会让界面分不清「没查」和「查了没有」。
    fn default() -> Self {
        Self {
            path: None,
            synced: false,
            offset_ms: 0,
            source: "none".to_string(),
            lines: Vec::new(),
        }
    }
}

impl Lyrics {
    /// 标上来源（链式，便于 `load` / 在线取词共用）。
    pub fn with_source(mut self, source: &str) -> Self {
        self.source = source.to_string();
        self
    }

    /// 只有测试在用：用来断言「没找到歌词」是空结果而不是错误。
    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }
}

/// 解析 LRC（或纯文本歌词）。
///
/// 容忍真实世界的脏数据：BOM、CRLF、一行多时间标签、增强型 `<mm:ss.xx>` 逐字标签、
/// `[mm:ss:xx]` 非标准写法、`[offset:]` 偏移，以及完全没有时间戳的纯文本歌词。
///
/// 规则：**带时间轴时只保留带时间轴的行**（无时间戳的行排不进时间轴）；
/// **纯文本时保留所有非空行**（包括 `[Verse]` 这类分段标记）。
pub fn parse_lrc(text: &str) -> Lyrics {
    let cleaned = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut offset_ms: i64 = 0;
    let mut timed: Vec<LyricLine> = Vec::new();
    let mut plain: Vec<String> = Vec::new();

    for raw in cleaned.lines() {
        let line = raw.trim_end_matches(['\r', '\n']);
        let (times, metas, rest) = split_tags(line);
        for (key, value) in metas {
            if key == "offset" {
                if let Ok(n) = value.trim().parse::<i64>() {
                    offset_ms = n;
                }
            }
        }
        let body = strip_word_tags(rest).trim().to_string();
        if times.is_empty() {
            if !body.is_empty() {
                plain.push(body);
            }
            continue;
        }
        // 带时间戳但正文为空的行（`[00:05.00]`）直接丢掉：迷你窗只显示一句，
        // 这种行会让歌词「突然空一下」，而上一句继续显示反而更自然。
        if body.is_empty() {
            continue;
        }
        for at_ms in times {
            timed.push(LyricLine {
                at_ms,
                text: body.clone(),
            });
        }
    }

    if !timed.is_empty() {
        timed.sort_by_key(|l| l.at_ms);
        return Lyrics {
            path: None,
            synced: true,
            offset_ms,
            source: "local".to_string(),
            lines: timed,
        };
    }
    Lyrics {
        path: None,
        synced: false,
        offset_ms,
        source: "local".to_string(),
        lines: plain
            .into_iter()
            .map(|text| LyricLine { at_ms: 0, text })
            .collect(),
    }
}

/// 拆行首的所有 `[...]` 标签，返回（时间戳列表, 元数据键值, 剩余正文）。
fn split_tags(line: &str) -> (Vec<u64>, Vec<(String, String)>, &str) {
    let mut times = Vec::new();
    let mut metas = Vec::new();
    let mut rest = line;
    loop {
        let trimmed = rest.trim_start();
        let Some(after_open) = trimmed.strip_prefix('[') else {
            rest = trimmed;
            break;
        };
        let Some(close) = after_open.find(']') else {
            rest = trimmed;
            break;
        };
        let inside = &after_open[..close];
        let after = &after_open[close + 1..];
        if let Some(ms) = parse_timestamp(inside) {
            times.push(ms);
            rest = after;
            continue;
        }
        if let Some(kv) = split_meta(inside) {
            metas.push(kv);
            rest = after;
            continue;
        }
        // 形如 `[00:75.00]`（秒数越界）的坏时间戳：整行丢掉，别把标签当正文显示出来。
        if looks_like_timestamp(inside) {
            rest = "";
            break;
        }
        // 既不是时间戳也不是 `k:v`（例如 `[Chorus]`）：不当标签，整段留给正文。
        rest = trimmed;
        break;
    }
    (times, metas, rest)
}

/// `key:value` 形式的元数据标签。键只认字母，避免把 `[Chorus]` 误判成元数据。
fn split_meta(inside: &str) -> Option<(String, String)> {
    let (key, value) = inside.split_once(':')?;
    let key = key.trim().to_ascii_lowercase();
    if key.is_empty() || !key.chars().all(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    Some((key, value.trim().to_string()))
}

/// 括号里长得像时间戳但 `parse_timestamp` 拒了（典型是 `[00:75.00]` 秒数越界）。
///
/// 这种行必须整行丢掉：当正文留着会在界面上显示成 `[00:75.00]秒数越界`。
fn looks_like_timestamp(inside: &str) -> bool {
    let s = inside.trim();
    let mut parts = s.split(':');
    let Some(first) = parts.next() else { return false };
    let Some(second) = parts.next() else { return false };
    !first.trim().is_empty()
        && first.trim().chars().all(|c| c.is_ascii_digit())
        && second
            .trim()
            .split('.')
            .next()
            .is_some_and(|secs| !secs.is_empty() && secs.chars().all(|c| c.is_ascii_digit()))
}

/// `mm:ss` / `mm:ss.x` / `mm:ss.xx` / `mm:ss.xxx` / `mm:ss:xx` → 毫秒。
///
/// 三段式按 **`mm:ss:frac`** 解，不按 `hh:mm:ss`：LRC 的时间戳从不用小时，
/// 而中文歌词站大量用 `[00:12:34]` 表示 12.34 秒；当成小时会差三个数量级。
fn parse_timestamp(inside: &str) -> Option<u64> {
    let s = inside.trim();
    if s.is_empty() {
        return None;
    }
    let parts: Vec<&str> = s.split(':').collect();
    let (minutes_part, secs_part, frac_part) = match parts.len() {
        2 => (parts[0], parts[1], None),
        3 => (parts[0], parts[1], Some(parts[2])),
        _ => return None,
    };
    let minutes: u64 = minutes_part.trim().parse().ok()?;
    let (secs, frac_ms) = match secs_part.split_once('.') {
        Some((s, f)) => (s.trim().parse::<u64>().ok()?, frac_to_ms(f)),
        None => match frac_part {
            Some(f) => (secs_part.trim().parse::<u64>().ok()?, frac_to_ms(f)),
            None => (secs_part.trim().parse::<u64>().ok()?, 0),
        },
    };
    if secs >= 60 {
        return None;
    }
    Some(minutes * 60_000 + secs * 1_000 + frac_ms)
}

/// 小数秒 → 毫秒：1 位 = 百毫秒，2 位 = 十毫秒，3 位 = 毫秒，更多位截到毫秒。
fn frac_to_ms(frac: &str) -> u64 {
    let digits: String = frac.trim().chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        return 0;
    }
    let Ok(value) = digits.parse::<u64>() else {
        return 0;
    };
    match digits.len() {
        1 => value * 100,
        2 => value * 10,
        3 => value,
        n => value / 10u64.pow((n - 3) as u32),
    }
}

/// 去掉增强型 LRC 的逐字标签 `<00:12.34>`（保留文本；行时间由行首标签决定）。
///
/// 只剥「看起来像时间」的尖括号，`a < b > c` 这种普通文本原样保留。
fn strip_word_tags(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(pos) = rest.find('<') {
        out.push_str(&rest[..pos]);
        let tail = &rest[pos..];
        match word_tag_len(tail) {
            Some(len) => rest = &tail[len..],
            None => {
                out.push('<');
                rest = &tail[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// `s` 以 `<` 开头时，判断它是不是逐字标签；是则返回含尖括号的字节长度。
fn word_tag_len(s: &str) -> Option<usize> {
    let end = s.find('>')?;
    let inner = s.get(1..end)?;
    if inner.is_empty() || inner.len() > 16 {
        return None;
    }
    let mut parts = inner.split(':');
    let first = parts.next()?;
    if first.is_empty() || !first.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    // 必须还有第二段（秒或小数秒），否则 `a < 1 > b` 会被误剥。
    parts.next()?;
    Some(end + 1)
}

/// 在目录里找这首歌的歌词文件。
///
/// 依次尝试：`标题.lrc` → `标题 - 歌手.lrc` → `歌手 - 标题.lrc`，都不区分大小写。
/// 只找目录第一层，不递归（递归会把整盘扫一遍，用户放几千个文件时会卡）。
pub fn find_file(dir: &Path, title: &str, artist: Option<&str>) -> Option<PathBuf> {
    if title.trim().is_empty() {
        return None;
    }
    let mut names: Vec<String> = vec![format!("{}.lrc", title.trim())];
    if let Some(a) = artist.map(str::trim).filter(|a| !a.is_empty()) {
        names.push(format!("{} - {}.lrc", title.trim(), a));
        names.push(format!("{} - {}.lrc", a, title.trim()));
    }
    let entries = std::fs::read_dir(dir).ok()?;
    let mut files: Vec<(String, PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let is_lrc = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("lrc"));
        if !is_lrc {
            continue;
        }
        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            files.push((name.to_lowercase(), path));
        }
    }
    for want in names {
        let want_lower = want.to_lowercase();
        if let Some((_, path)) = files.iter().find(|(n, _)| *n == want_lower) {
            return Some(path.clone());
        }
    }
    None
}

/// 读取并解析一首歌的歌词。找不到文件返回空 `Lyrics`（不是错误）。
pub fn load(dir: &Path, title: &str, artist: Option<&str>) -> Lyrics {
    let Some(path) = find_file(dir, title, artist) else {
        return Lyrics::default();
    };
    match std::fs::read(&path) {
        // 歌词文件常见 GBK 编码：按 lossy 解码，至少能显示个大概，不整个丢掉。
        Ok(bytes) => {
            let text = String::from_utf8_lossy(&bytes);
            let mut parsed = parse_lrc(&text);
            parsed.path = Some(path.to_string_lossy().to_string());
            parsed
        }
        Err(e) => {
            eprintln!("[lyrics] 读取 {} 失败：{e}", path.display());
            Lyrics::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_basic_timestamps() {
        let lines = parse_lrc("[00:01.00]第一行\n[00:12.50]第二行\n[01:00.123]第三行\n");
        assert!(lines.synced);
        assert_eq!(lines.lines.len(), 3);
        assert_eq!(lines.lines[0], LyricLine { at_ms: 1_000, text: "第一行".into() });
        assert_eq!(lines.lines[1].at_ms, 12_500);
        assert_eq!(lines.lines[2].at_ms, 60_123);
    }

    #[test]
    fn expands_multiple_stamps_and_drops_metadata() {
        let lines = parse_lrc("[ar:某人]\n[ti:某歌]\n[00:10.00][00:20.00]副歌\n");
        assert_eq!(lines.lines.len(), 2, "元信息行不该产出歌词");
        assert_eq!(lines.lines[0].at_ms, 10_000);
        assert_eq!(lines.lines[1].at_ms, 20_000);
        assert!(lines.lines.iter().all(|l| l.text == "副歌"));
    }

    #[test]
    fn drops_empty_text_and_bad_seconds() {
        let lines = parse_lrc("[00:05.00]\n[00:75.00]秒数越界\n[00:06.00]好\n");
        assert_eq!(lines.lines.len(), 1);
        assert_eq!(lines.lines[0].text, "好");
    }

    #[test]
    fn accepts_colon_millis_and_bom() {
        let lines = parse_lrc("\u{feff}[00:03:20]老格式\n");
        assert_eq!(lines.lines.len(), 1);
        assert_eq!(lines.lines[0].at_ms, 3_200, "三段式按 秒:小数秒 解，不是 时:分:秒");
    }

    #[test]
    fn fraction_scales_by_digit_count() {
        // 同一个小数秒写成不同位数，毫秒值必须一致（0.5 s）。
        assert_eq!(frac_to_ms("5"), 500);
        assert_eq!(frac_to_ms("50"), 500);
        assert_eq!(frac_to_ms("500"), 500);
        assert_eq!(frac_to_ms("5000"), 500);
        assert_eq!(frac_to_ms("25"), 250);
        assert_eq!(frac_to_ms("250"), 250);
        assert_eq!(frac_to_ms(""), 0);
        assert_eq!(frac_to_ms("abc"), 0);
    }

    #[test]
    fn sorts_by_time() {
        let lines = parse_lrc("[00:20.00]后\n[00:10.00]前\n");
        assert_eq!(lines.lines[0].text, "前");
        assert_eq!(lines.lines[1].text, "后");
    }

    #[test]
    fn offset_tag_is_reported() {
        let lines = parse_lrc("[offset:+500]\n[00:10.00]a\n");
        assert_eq!(lines.offset_ms, 500);
        let neg = parse_lrc("[offset:-2000]\n[00:10.00]a\n");
        assert_eq!(neg.offset_ms, -2_000);
    }

    #[test]
    fn enhanced_word_tags_are_stripped() {
        let lines = parse_lrc("[00:01.00]<00:01.00>Hel<00:01.30>lo <00:01.60>world\n");
        assert_eq!(lines.lines.len(), 1);
        assert_eq!(lines.lines[0].text, "Hello world");
    }

    #[test]
    fn ordinary_angle_brackets_are_kept() {
        let lines = parse_lrc("[00:01.00]a < b > c\n");
        assert_eq!(lines.lines[0].text, "a < b > c");
    }

    #[test]
    fn plain_text_lyrics_are_marked_unsynced() {
        let lines = parse_lrc("第一行\n\n[Verse 1]\n第二行\n");
        assert!(!lines.synced, "没有时间戳要标成纯文本，而不是当成空文件");
        assert_eq!(lines.lines.len(), 3, "纯文本要保留分段标记");
        assert!(lines.lines.iter().all(|l| l.at_ms == 0));
    }

    #[test]
    fn section_markers_do_not_break_synced_parsing() {
        let lines = parse_lrc("[Chorus]\n[00:01.00]歌词\n");
        assert!(lines.synced);
        assert_eq!(lines.lines.len(), 1, "无时间戳的行排不进时间轴");
        assert_eq!(lines.lines[0].text, "歌词");
    }

    #[test]
    fn finds_lyric_file_case_insensitively() {
        let dir = std::env::temp_dir().join(format!("edifier-lyrics-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("Song.LRC"), "[00:01.00]hi\n").unwrap();
        let found = find_file(&dir, "song", None).expect("大小写不敏感也要找到");
        assert!(found.exists());
        let lyrics = load(&dir, "Song", None);
        assert_eq!(lyrics.lines.len(), 1);
        assert!(lyrics.path.is_some(), "命中时要带出文件路径");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_file_is_empty_not_error() {
        let dir = std::env::temp_dir().join(format!("edifier-lyrics-miss-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let lyrics = load(&dir, "不存在", Some("谁"));
        assert!(lyrics.is_empty());
        assert!(lyrics.path.is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
