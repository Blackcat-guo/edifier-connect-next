//! 在线歌词：本地没有 `.lrc` 时按「歌名 + 歌手」联网取词，拿到就落盘缓存。
//!
//! 为什么需要它：本地目录里没放歌词的用户，界面就只能是「没有歌词」——用户原话
//! 「没有歌词看个寂寞啊」。所以按 `oneincase/media-bridge` 的分级思路做四级回退：
//!
//! 1. 本地目录（用户自己放的，最可信）—— 在 `lyrics.rs`
//! 2. 缓存目录（本模块取到过的，按 `歌手 - 歌名` 落盘）
//! 3. 网易云音乐公开接口（搜索 + 歌词，本机实测可用，返回带时间轴的 LRC）
//! 4. LRCLIB 公开接口（国际曲库兜底）
//!
//! **隐私边界**：只有本地与缓存都未命中时才会联网，且只发送歌名与歌手——这两个值
//! 本来就在系统媒体浮层上公开显示。设置里可以关掉联网（`onlineLyrics`）。
//!
//! 实现约束：全程用 `curl.exe`（Windows 自带）而不是引 HTTP 依赖。理由与本仓库
//! `update.rs` 一致：少一个 TLS 栈，交叉编译也少一堆麻烦；调用全部包在
//! `spawn_blocking` 里，不阻塞 async 执行器。

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Deserialize;

use crate::lyrics::{parse_lrc, Lyrics};

/// 一次联网取词的总预算。超时就当没有，界面照常工作。
const ONLINE_BUDGET: Duration = Duration::from_secs(12);

/// 缓存目录名（配置目录下）。
const CACHE_SUBDIR: &str = "lyrics";

/// 把「歌手 - 歌名」洗成安全的文件名。
fn sanitize(name: &str, max: usize) -> String {
    let mut out = String::with_capacity(name.len());
    for ch in name.chars() {
        match ch {
            '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => out.push('_'),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    let trimmed = out.trim().trim_matches('.').to_string();
    if trimmed.is_empty() {
        return "unknown".into();
    }
    if trimmed.chars().count() > max {
        trimmed.chars().take(max).collect()
    } else {
        trimmed
    }
}

/// 缓存文件路径：`<config>/lyrics/<歌手> - <歌名>.lrc`。
pub fn cache_path(config_dir: &Path, title: &str, artist: Option<&str>) -> PathBuf {
    let base = match artist.map(str::trim).filter(|a| !a.is_empty()) {
        Some(a) => format!("{} - {}", sanitize(a, 60), sanitize(title, 80)),
        None => sanitize(title, 120),
    };
    config_dir.join(CACHE_SUBDIR).join(format!("{base}.lrc"))
}

/// 从缓存目录读歌词（第二级回退）。
pub fn from_cache(config_dir: &Path, title: &str, artist: Option<&str>) -> Option<Lyrics> {
    let path = cache_path(config_dir, title, artist);
    let bytes = std::fs::read(&path).ok()?;
    if bytes.is_empty() {
        return None;
    }
    let text = String::from_utf8_lossy(&bytes);
    let mut parsed = parse_lrc(&text);
    if parsed.lines.is_empty() {
        return None;
    }
    parsed.path = Some(path.to_string_lossy().to_string());
    Some(parsed)
}

/// 把歌词写进缓存（在线命中后落盘，下次走本地路径）。
pub fn write_cache(config_dir: &Path, title: &str, artist: Option<&str>, raw: &str) -> Option<PathBuf> {
    let path = cache_path(config_dir, title, artist);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).ok()?;
    }
    std::fs::write(&path, raw).ok()?;
    Some(path)
}

/// `curl.exe` 取一段文本。失败/超时返回 `None`（调用方当作「这一级没有」）。
fn curl(url: &str, timeout: Duration) -> Option<String> {
    let out = std::process::Command::new("curl.exe")
        .args([
            "-s",
            "-L",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--max-time",
            &timeout.as_secs().to_string(),
            "-A",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) edifier-connect-next",
            url,
        ])
        .output()
        .ok()?;
    if !out.status.success() || out.stdout.is_empty() {
        return None;
    }
    String::from_utf8(out.stdout).ok()
}

/// 极简 URL 编码（只覆盖查询参数要用的字符，不引依赖）。
fn urlencode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 3);
    for b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(*b as char),
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

// ── 网易云音乐 ────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
struct NeSong {
    id: i64,
    name: String,
    #[serde(default)]
    artists: Vec<NeArtist>,
    #[serde(default)]
    duration: i64,
}

#[derive(Deserialize)]
struct NeArtist {
    #[serde(default)]
    name: String,
}

#[derive(Deserialize)]
struct NeSearch {
    result: Option<NeSearchResult>,
}

#[derive(Deserialize)]
struct NeSearchResult {
    #[serde(default)]
    songs: Vec<NeSong>,
}

#[derive(Deserialize)]
struct NeLyric {
    lrc: Option<NeLrc>,
}

#[derive(Deserialize)]
struct NeLrc {
    #[serde(default)]
    lyric: String,
}

/// 网易云：搜索 → 挑最像的一首 → 取歌词。
///
/// 挑法：歌手名必须出现在候选的歌手列表里（归一化后比较），否则宁可不要——
/// 同名不同曲的歌词配上去比没有更糟。时长差超过 20 s 的候选也丢掉。
fn netease(title: &str, artist: Option<&str>, duration_ms: Option<u64>) -> Option<String> {
    let mut query = String::from(title.trim());
    if let Some(a) = artist.map(str::trim).filter(|a| !a.is_empty()) {
        query.push(' ');
        query.push_str(a);
    }
    let url = format!(
        "https://music.163.com/api/search/get/web?s={}&type=1&limit=8",
        urlencode(&query)
    );
    let body = curl(&url, Duration::from_secs(6))?;
    let parsed: NeSearch = serde_json::from_str(&body).ok()?;
    let songs = parsed.result?.songs;
    if songs.is_empty() {
        return None;
    }
    let want_artist = artist.map(|a| a.trim().to_lowercase()).filter(|a| !a.is_empty());
    let want_title = title.trim().to_lowercase();
    let mut best: Option<(i64, i64)> = None; // (score, id)；score 越小越像
    for song in songs {
        let artists: Vec<String> = song.artists.iter().map(|a| a.name.to_lowercase()).collect();
        // 歌手必须对得上（任一命中即可，feat. 的合唱会命中第一个）。
        if let Some(want) = want_artist.as_ref() {
            let hit = artists
                .iter()
                .any(|a| a.contains(want.as_str()) || want.contains(a.as_str()));
            if !hit {
                continue;
            }
        }
        // 歌名：完全相等最好，包含次之。
        let name = song.name.to_lowercase();
        let title_penalty = if name == want_title {
            0
        } else if name.contains(&want_title) || want_title.contains(&name) {
            5
        } else {
            30
        };
        // 时长差（秒）：超过 20 s 直接排除，避免配到现场版/翻唱。
        //
        // 但只在「播放器报的时长可信」时才用它筛：实测播放器/网页经常报一个很短的
        // 时长（甚至 0），拿它去筛会把正确的那首也筛掉——那样用户就永远没有歌词。
        // 判据：至少 30 s 才算可信（正常歌曲都在这个量级以上）。
        let dur_penalty = match duration_ms {
            Some(d) if d >= 30_000 && song.duration > 0 => {
                let diff = (song.duration as f64 / 1000.0 - d as f64 / 1000.0).abs();
                if diff > 20.0 {
                    continue;
                }
                diff as i64
            }
            _ => 0,
        };
        let score = title_penalty + dur_penalty;
        if best.map(|(s, _)| score < s).unwrap_or(true) {
            best = Some((score, song.id));
        }
    }
    let (_, id) = best?;
    let url = format!("https://music.163.com/api/song/lyric?id={id}&lv=1&kv=1&tv=-1");
    let body = curl(&url, Duration::from_secs(6))?;
    let parsed: NeLyric = serde_json::from_str(&body).ok()?;
    let text = parsed.lrc?.lyric;
    if text.trim().is_empty() {
        return None;
    }
    Some(text)
}

// ── LRCLIB ───────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
struct LrcLibHit {
    #[serde(default)]
    duration: f64,
    #[serde(default)]
    instrumental: bool,
    #[serde(default)]
    plain_lyrics: Option<String>,
    #[serde(default)]
    synced_lyrics: Option<String>,
}

/// LRCLIB：先精确接口，未命中再用搜索接口按时长挑最接近的一条。
fn lrclib(title: &str, artist: Option<&str>, duration_ms: Option<u64>) -> Option<String> {
    let pick = |hit: LrcLibHit| -> Option<String> {
        if hit.instrumental {
            return None;
        }
        let text = hit.synced_lyrics.or(hit.plain_lyrics)?;
        if text.trim().is_empty() {
            None
        } else {
            Some(text)
        }
    };
    if let Some(a) = artist.map(str::trim).filter(|a| !a.is_empty()) {
        let mut url = format!(
            "https://lrclib.net/api/get?artist_name={}&track_name={}",
            urlencode(a),
            urlencode(title.trim())
        );
        // 时长只用来做精确匹配提示；不可信（<30 s）时不带，否则会查不到。
        if let Some(d) = duration_ms.filter(|d| *d >= 30_000) {
            url.push_str(&format!("&duration={}", d / 1000));
        }
        if let Some(body) = curl(&url, Duration::from_secs(6)) {
            if let Ok(hit) = serde_json::from_str::<LrcLibHit>(&body) {
                if let Some(text) = pick(hit) {
                    return Some(text);
                }
            }
        }
    }
    let query = format!(
        "{} {}",
        artist.map(str::trim).unwrap_or(""),
        title.trim()
    );
    let url = format!("https://lrclib.net/api/search?q={}", urlencode(query.trim()));
    let body = curl(&url, Duration::from_secs(6))?;
    let hits: Vec<LrcLibHit> = serde_json::from_str(&body).ok()?;
    let target = duration_ms.map(|d| d as f64 / 1000.0).unwrap_or(0.0);
    let mut best: Option<(f64, String)> = None;
    for hit in hits {
        let delta = if target > 1.0 && hit.duration > 1.0 {
            (hit.duration - target).abs()
        } else {
            0.0
        };
        // 同上：只有可信时长（>=30 s）才用它筛候选。
        if target >= 30.0 && delta > 5.0 {
            continue;
        }
        let score = delta + if hit.synced_lyrics.is_some() { 0.0 } else { 30.0 };
        if let Some(text) = pick(hit) {
            if best.as_ref().map(|(s, _)| score < *s).unwrap_or(true) {
                best = Some((score, text));
            }
        }
    }
    best.map(|(_, text)| text)
}

/// 联网取词（阻塞；调用方负责放进 `spawn_blocking`）。
///
/// 先网易云（中文曲库强、带时间轴），再 LRCLIB（国际曲库兜底）。
/// 命中后写入缓存目录，返回解析结果。
pub fn fetch_online(
    config_dir: &Path,
    title: &str,
    artist: Option<&str>,
    duration_ms: Option<u64>,
) -> Option<Lyrics> {
    if title.trim().is_empty() {
        return None;
    }
    let started = std::time::Instant::now();
    let raw = netease(title, artist, duration_ms).or_else(|| {
        if started.elapsed() > ONLINE_BUDGET {
            return None;
        }
        lrclib(title, artist, duration_ms)
    })?;
    let mut parsed = parse_lrc(&raw);
    if parsed.lines.is_empty() {
        return None;
    }
    // 落盘：下次同一首歌直接走缓存，不再联网。
    if let Some(path) = write_cache(config_dir, title, artist, &raw) {
        parsed.path = Some(path.to_string_lossy().to_string());
    }
    Some(parsed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_keeps_names_readable() {
        assert_eq!(sanitize("a/b:c", 40), "a_b_c");
        assert_eq!(sanitize("  名字  ", 40), "名字");
        assert_eq!(sanitize("", 40), "unknown");
        assert_eq!(sanitize("...", 40), "unknown");
        let long = "字".repeat(200);
        assert_eq!(sanitize(&long, 10).chars().count(), 10);
    }

    #[test]
    fn cache_path_uses_artist_and_title() {
        let dir = std::path::Path::new("C:\\cfg");
        let p = cache_path(dir, "rainbow2", Some("达嗔之蜗牛"));
        assert!(p.to_string_lossy().ends_with("lyrics\\达嗔之蜗牛 - rainbow2.lrc"), "{}", p.display());
        let q = cache_path(dir, "solo", None);
        assert!(q.to_string_lossy().ends_with("lyrics\\solo.lrc"));
    }

    #[test]
    fn cache_round_trip() {
        let dir = std::env::temp_dir().join(format!("edifier-online-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let raw = "[00:01.00]第一句\n[00:02.50]第二句\n";
        let path = write_cache(&dir, "歌", Some("手"), raw).expect("写缓存");
        assert!(path.exists());
        let got = from_cache(&dir, "歌", Some("手")).expect("读缓存");
        assert_eq!(got.lines.len(), 2);
        assert_eq!(got.lines[1].at_ms, 2_500);
        assert!(got.path.is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cache_miss_returns_none() {
        let dir = std::env::temp_dir().join(format!("edifier-online-miss-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert!(from_cache(&dir, "没有", None).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn urlencode_escapes_unicode_and_space() {
        assert_eq!(urlencode("a b"), "a%20b");
        assert_eq!(urlencode("周杰伦"), "%E5%91%A8%E6%9D%B0%E4%BC%A6");
        assert_eq!(urlencode("a&b=c"), "a%26b%3Dc");
    }

    #[test]
    #[ignore = "需要联网（走 curl.exe）；用 --ignored 手动跑"]
    fn live_netease_fetch_returns_synced_lyrics() {
        let dir = std::env::temp_dir().join(format!("edifier-live-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let got = fetch_online(&dir, "rainbow2", Some("达嗔之蜗牛"), Some(200_000));
        let got = got.expect("联网应取到 rainbow2 的歌词");
        assert!(got.synced, "应带时间轴");
        assert!(got.lines.len() > 3, "应有若干句，实际 {}", got.lines.len());
        eprintln!("[live] 句数={} 首句={:?}", got.lines.len(), got.lines[0].text);
        // 落盘后应能从缓存再读到（第二级回退）
        let cached = from_cache(&dir, "rainbow2", Some("达嗔之蜗牛")).expect("缓存命中");
        assert_eq!(cached.lines.len(), got.lines.len());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
