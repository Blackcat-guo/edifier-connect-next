//! Windows 系统媒体信息与控制（SMTC = System Media Transport Controls）。
//!
//! 为什么用它：Windows 没有给第三方应用「读当前播放器歌名」的通用公开 API，
//! 但 `Windows.Media.Control` 是系统给媒体浮层用的官方接口（Win11 音量面板那个），
//! 能读到当前会话的标题/歌手/来源与播放状态，并可以发 play/pause/next/prev。
//! 这里只做「媒体信息 + 播放控制」，不碰歌词来源（需求 17 的前置条件之一）。
//!
//! 事实边界：
//! - 只有 Windows 有 SMTC；Android 返回 `available=false`。
//! - 没有活动会话是正常状态（不是错误），不写日志、不刷屏。
//! - 播放器可以拒绝控制（`TryPlayAsync` 返回 false），如实报错，不假装成功。
//! - WinRT 异步不是 `Send`：与 `ble.rs` 同一手法，整段丢进 `spawn_blocking` +
//!   单线程运行时，只把纯数据带回。

use serde::Serialize;

/// 当前媒体会话快照（对应前端 `MediaInfo`）。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaInfo {
    /// 是否读到了活动会话。false 时其余字段都没有意义。
    pub available: bool,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    /// 来源应用 AUMID，例如 `SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify`。
    pub source_app: Option<String>,
    pub playing: bool,
    pub can_play: bool,
    pub can_pause: bool,
    pub can_next: bool,
    pub can_prev: bool,
    /// 当前播放位置（毫秒，来自 SMTC 时间轴）。读不到为 `None`。
    /// 歌词同步靠它：`Position` 是系统给媒体浮层的同一个值，不需要另开通道。
    pub position_ms: Option<u64>,
    /// 当前曲目总时长（毫秒）。读不到为 `None`。
    pub duration_ms: Option<u64>,
    /// 读这个位置时的本地时钟（Unix 毫秒）。
    ///
    /// 前端按 `position_ms + (now - captured_at_ms)` 外推，就不必为歌词把轮询调密
    /// （3 s 一次就够，界面仍然按毫秒对齐）。做法借鉴 `oneincase/media-bridge` 的
    /// `Playback::position_at()`：轮询只给锚点，位置由消费端自己算。
    pub captured_at_ms: u64,
}

/// 媒体控制动作。解析成功后才会去碰系统会话。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaAction {
    Toggle,
    Play,
    Pause,
    Next,
    Previous,
}

impl MediaAction {
    /// 只接受固定几个动作名，未知动作直接报错（不把任意字符串传给系统）。
    pub fn parse(value: &str) -> Result<Self, String> {
        match value {
            "toggle" => Ok(MediaAction::Toggle),
            "play" => Ok(MediaAction::Play),
            "pause" => Ok(MediaAction::Pause),
            "next" => Ok(MediaAction::Next),
            "previous" | "prev" => Ok(MediaAction::Previous),
            other => Err(format!(
                "未知的媒体控制动作「{other}」，只接受 toggle/play/pause/next/previous"
            )),
        }
    }
}

/// 跳到指定播放位置（毫秒）。
///
/// 走 SMTC 的 `TryChangePlaybackPositionAsync`：支持 seek 的播放器会真的跳过去，
/// 不支持的返回 false —— 如实报错，不假装成功（进度条要回弹到原位）。
pub async fn seek(position_ms: u64, preferred: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        let preferred = preferred.to_string();
        return worker::run(move || async move { win::seek(position_ms, &preferred).await }).await;
    }
    #[cfg(not(windows))]
    {
        let _ = (position_ms, preferred);
        Err("当前平台不支持跳转播放位置（仅 Windows 提供 SMTC）".into())
    }
}

/// 一个 SMTC 媒体会话（用于「识别当前正在用的播放器」与播放器预设选择）。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaSessionInfo {
    /// 会话来源的 AUMID（如 `SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify`）。
    pub source_app: String,
    /// 面向用户的短名（由 `player_label` 从 AUMID 推出，例如 Spotify / 网易云音乐）。
    pub label: String,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub playing: bool,
    /// 是不是系统当前的「正在播放」会话。
    pub is_current: bool,
    /// 用户是否指定监控它。
    pub preferred: bool,
}

/// 把 AUMID 翻译成用户认得的播放器名。
///
/// 不查注册表、不猜：只按 AUMID 前缀匹配一份常见播放器的内置表，认不出就原样返回
/// AUMID（截断显示），**不编一个名字**。这份表同时用于设置页的「播放器预设」。
pub fn player_label(aumid: &str) -> String {
    const KNOWN: [(&str, &str); 26] = [
        ("spotify", "Spotify"),
        ("qqmusic", "QQ音乐"),
        ("cloudmusic", "网易云音乐"),
        ("netease", "网易云音乐"),
        ("kugou", "酷狗音乐"),
        ("kwmusic", "酷我音乐"),
        ("kuwo", "酷我音乐"),
        ("apple", "Apple Music"),
        ("itunes", "iTunes"),
        ("foobar2000", "foobar2000"),
        ("musicbee", "MusicBee"),
        ("zunemusic", "媒体播放器"),
        ("aimp", "AIMP"),
        ("potplayer", "PotPlayer"),
        ("migu", "咪咕音乐"),
        ("winamp", "Winamp"),
        ("mediamonkey", "MediaMonkey"),
        ("strawberry", "Strawberry"),
        ("lxmusic", "洛雪音乐"),
        ("yesplaymusic", "YesPlayMusic"),
        // 本机真实在用的两个（2026-12-21 实测）：
        // Folia 是 MSIX 打包应用，SMTC 报的是包身份 `top.izuna.foliamajor`；
        // 波点音乐是 Win32 程序 `D:\Software\bodian\bodian_pc.exe`（公司 cn.wenyu.bodian）。
        ("izuna", "Folia"),
        ("folia", "Folia"),
        ("bodian", "波点音乐"),
        // 浏览器里放歌也会走 SMTC；标出来，免得用户看到一串 AUMID 不知道是谁。
        ("chrome", "Chrome 网页媒体"),
        ("msedge", "Edge 网页媒体"),
        ("firefox", "Firefox 网页媒体"),
    ];
    let lower = aumid.to_lowercase();
    for (needle, label) in KNOWN {
        if lower.contains(needle) {
            return label.to_string();
        }
    }
    // 认不出就保留原名：太长时截断，不带猜测。
    if aumid.chars().count() > 28 {
        format!("{}…", aumid.chars().take(27).collect::<String>())
    } else {
        aumid.to_string()
    }
}

/// 读当前媒体会话。`preferred` 非空时优先读该播放器的会话，找不到再回落到系统当前会话。
/// 没有活动会话返回 `MediaInfo::default()`。
pub async fn snapshot(preferred: &str) -> MediaInfo {
    #[cfg(windows)]
    {
        let preferred = preferred.to_string();
        return match worker::run(move || async move {
            match win::read(&preferred).await {
                Ok(info) => Ok(info),
                Err(e) => {
                    // 没有会话是常态，read() 用 Ok(default) 表示；走到这里才是异常。
                    eprintln!("[media] 读取系统媒体信息失败：{e}");
                    Ok(MediaInfo::default())
                }
            }
        })
        .await
        {
            Ok(info) => info,
            Err(e) => {
                eprintln!("[media] {e}");
                MediaInfo::default()
            }
        };
    }
    #[cfg(not(windows))]
    {
        let _ = preferred;
        MediaInfo::default()
    }
}

/// 列出所有 SMTC 媒体会话（识别当前在用的播放器 + 给设置页列候选）。
///
/// 非 Windows 返回空表（SMTC 是 Windows 专属）。
pub async fn list_sessions(preferred: &str) -> Vec<MediaSessionInfo> {
    #[cfg(windows)]
    {
        let preferred = preferred.to_string();
        let preferred_for_job = preferred.clone();
        return match worker::run(move || async move { win::list_sessions(&preferred_for_job).await })
            .await
        {
            Ok(list) => list
                .into_iter()
                .map(|mut s| {
                    s.label = player_label(&s.source_app);
                    s.preferred = !preferred.is_empty() && s.source_app == preferred;
                    s
                })
                .collect(),
            Err(e) => {
                eprintln!("[media] 枚举媒体会话失败：{e}");
                Vec::new()
            }
        };
    }
    #[cfg(not(windows))]
    {
        let _ = preferred;
        Vec::new()
    }
}

/// 执行一次媒体控制。没有会话/播放器拒绝都会返回中文错误。
/// `preferred` 与 `snapshot` 用同一套会话选择逻辑，保证「看到谁就控制谁」。
pub async fn control(action: &str, preferred: &str) -> Result<(), String> {
    let action = MediaAction::parse(action)?;
    #[cfg(windows)]
    {
        let preferred = preferred.to_string();
        return worker::run(move || async move { win::control(action, &preferred).await }).await;
    }
    #[cfg(not(windows))]
    {
        let _ = (action, preferred);
        Err("当前平台未实现系统媒体控制（仅 Windows 提供 SMTC）".into())
    }
}

/// 一条常驻的 SMTC 工作线程。
///
/// 旧写法每次读取都 `spawn_blocking` 新建运行时 + `CoInitializeEx`，前端每 3 s 轮询
/// 一次就等于每 3 s 起一套运行时与 COM apartment，纯属白烧。这里改成一条线程：
/// 运行时与 COM 初始化只做一次，之后所有 SMTC 调用都排到这条线程上。
///
/// WinRT 对象不是 `Send`，所以任务闭包在**工作线程上**创建 future、也只在那条线程上
/// 轮询与丢弃；跨线程只传 `Send` 的结果值。
#[cfg(windows)]
mod worker {
    use std::sync::OnceLock;

    type Job = Box<dyn FnOnce(&tokio::runtime::Runtime) + Send + 'static>;

    static TX: OnceLock<std::sync::mpsc::Sender<Job>> = OnceLock::new();

    fn sender() -> &'static std::sync::mpsc::Sender<Job> {
        TX.get_or_init(|| {
            let (tx, rx) = std::sync::mpsc::channel::<Job>();
            std::thread::Builder::new()
                .name("smtc".into())
                .spawn(move || {
                    let rt = match super::single_thread_runtime() {
                        Ok(rt) => rt,
                        Err(e) => {
                            eprintln!("[media] 媒体线程启动失败：{e}");
                            return;
                        }
                    };
                    super::win::init_com();
                    while let Ok(job) = rx.recv() {
                        job(&rt);
                    }
                })
                .expect("创建媒体线程失败");
            tx
        })
    }

    pub async fn run<T, F, Fut>(f: F) -> Result<T, String>
    where
        T: Send + 'static,
        F: FnOnce() -> Fut + Send + 'static,
        Fut: std::future::Future<Output = Result<T, String>> + 'static,
    {
        let (otx, orx) = tokio::sync::oneshot::channel();
        let job: Job = Box::new(move |rt| {
            let _ = otx.send(rt.block_on(f()));
        });
        sender()
            .send(job)
            .map_err(|_| "媒体线程已退出（应用正在关闭？）".to_string())?;
        orx.await.map_err(|_| "媒体任务被取消".to_string())?
    }
}

#[cfg(windows)]
fn single_thread_runtime() -> Result<tokio::runtime::Runtime, String> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| format!("建单线程运行时失败：{e}"))
}

#[cfg(windows)]
mod win {
    use super::{MediaAction, MediaInfo};
    use windows::Media::Control::{
        GlobalSystemMediaTransportControlsSession,
        GlobalSystemMediaTransportControlsSessionManager,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus,
    };
    use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
    use windows_future::{AsyncStatus, IAsyncOperation};

    pub fn init_com() {
        // 幂等：已初始化时返回 S_FALSE / RPC_E_CHANGED_MODE，均可忽略。
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
    }

    /// 等一个 WinRT 异步操作（与 winble 同一手法：必须把 IAsyncOperation 消费掉）。
    async fn wait_op<T: windows::core::RuntimeType + 'static>(
        op: IAsyncOperation<T>,
    ) -> Result<T, String> {
        loop {
            match op.Status() {
                Ok(AsyncStatus::Completed) => {
                    return op.GetResults().map_err(|e| format!("取异步结果失败：{e}"));
                }
                Ok(AsyncStatus::Canceled) => return Err("异步操作被取消".into()),
                Ok(AsyncStatus::Error) => {
                    let code = op
                        .ErrorCode()
                        .map(|c| format!("{c:?}"))
                        .unwrap_or_else(|_| "未知".into());
                    return Err(format!("异步操作出错：{code}"));
                }
                Ok(_) => tokio::time::sleep(std::time::Duration::from_millis(20)).await,
                Err(e) => return Err(format!("读异步状态失败：{e}")),
            }
        }
    }

    fn non_empty(value: windows::core::HSTRING) -> Option<String> {
        let text = value.to_string();
        let trimmed = text.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    }

    /// 拿到会话管理器。
    async fn manager() -> Result<GlobalSystemMediaTransportControlsSessionManager, String> {
        wait_op(
            GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
                .map_err(|e| format!("申请媒体会话管理器失败：{e}"))?,
        )
        .await
    }

    /// 按「用户指定的播放器 → 系统当前会话」的顺序挑一个会话来读/控。
    ///
    /// 指定了但该播放器没在运行（或没注册 SMTC）时回落到系统当前会话——否则用户指定过
    /// 一个没开的播放器后，界面会永远显示「没有媒体」，看起来像坏了。
    async fn pick_session(
        preferred: &str,
    ) -> Result<Option<GlobalSystemMediaTransportControlsSession>, String> {
        let manager = manager().await?;
        let want = preferred.trim();
        if !want.is_empty() {
            if let Ok(sessions) = manager.GetSessions() {
                for session in sessions {
                    if session
                        .SourceAppUserModelId()
                        .map(|id| id.to_string() == want)
                        .unwrap_or(false)
                    {
                        return Ok(Some(session));
                    }
                }
            }
        }
        match manager.GetCurrentSession() {
            Ok(session) => Ok(Some(session)),
            // 没有正在播放/暂停的媒体会话：正常状态，不算错误。
            Err(_) => Ok(None),
        }
    }

    /// 枚举全部会话（设置页据此列出正在运行的播放器）。
    pub async fn list_sessions(
        preferred: &str,
    ) -> Result<Vec<super::MediaSessionInfo>, String> {
        let manager = manager().await?;
        let sessions = manager
            .GetSessions()
            .map_err(|e| format!("枚举媒体会话失败：{e}"))?;
        let current_id = manager
            .GetCurrentSession()
            .ok()
            .and_then(|s| s.SourceAppUserModelId().ok())
            .map(|id| id.to_string());
        let want = preferred.trim();
        let mut out = Vec::new();
        for session in sessions {
            let source_app = session
                .SourceAppUserModelId()
                .map(|id| id.to_string())
                .unwrap_or_default();
            if source_app.is_empty() {
                continue;
            }
            let (title, artist) = match session.TryGetMediaPropertiesAsync() {
                Ok(op) => match wait_op(op).await {
                    Ok(props) => (
                        props.Title().ok().and_then(non_empty),
                        props.Artist().ok().and_then(non_empty),
                    ),
                    Err(_) => (None, None),
                },
                Err(_) => (None, None),
            };
            let playing = session
                .GetPlaybackInfo()
                .and_then(|p| p.PlaybackStatus())
                .map(|s| s == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing)
                .unwrap_or(false);
            out.push(super::MediaSessionInfo {
                is_current: current_id.as_deref() == Some(source_app.as_str()),
                preferred: !want.is_empty() && source_app == want,
                playing,
                title,
                artist,
                source_app,
                label: String::new(),
            });
        }
        // 正在播放的排前面，其次系统当前会话，其余按原顺序。
        out.sort_by_key(|s| {
            (
                !s.playing,
                !s.is_current,
                !s.preferred,
            )
        });
        Ok(out)
    }

    pub async fn read(preferred: &str) -> Result<MediaInfo, String> {
        let Some(session) = pick_session(preferred).await? else {
            return Ok(MediaInfo::default());
        };
        let props = wait_op(
            session
                .TryGetMediaPropertiesAsync()
                .map_err(|e| format!("读取媒体属性失败：{e}"))?,
        )
        .await?;
        let playback = session
            .GetPlaybackInfo()
            .map_err(|e| format!("读取播放状态失败：{e}"))?;
        let status = playback
            .PlaybackStatus()
            .map_err(|e| format!("读取播放状态值失败：{e}"))?;
        let controls = playback.Controls().ok();
        let can = |f: fn(&windows::Media::Control::GlobalSystemMediaTransportControlsSessionPlaybackControls) -> windows::core::Result<bool>| {
            controls
                .as_ref()
                .and_then(|c| f(c).ok())
                .unwrap_or(false)
        };
        let timeline = session.GetTimelineProperties().ok();
        // TimeSpan 的单位是 100 ns，换算成毫秒。
        let ms = |ts: windows::Foundation::TimeSpan| -> u64 {
            let ticks = ts.Duration as i64;
            if ticks <= 0 {
                0
            } else {
                (ticks as u64) / 10_000
            }
        };
        let position_ms = timeline
            .as_ref()
            .and_then(|t| t.Position().ok())
            .map(ms)
            .filter(|v| *v > 0);
        let duration_ms = timeline
            .as_ref()
            .and_then(|t| t.EndTime().ok())
            .map(ms)
            .filter(|v| *v > 0);
        Ok(MediaInfo {
            available: true,
            title: props.Title().ok().and_then(non_empty),
            artist: props.Artist().ok().and_then(non_empty),
            album: props.AlbumTitle().ok().and_then(non_empty),
            source_app: session.SourceAppUserModelId().ok().and_then(non_empty),
            playing: status == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing,
            can_play: can(|c| c.IsPlayEnabled()),
            can_pause: can(|c| c.IsPauseEnabled()),
            can_next: can(|c| c.IsNextEnabled()),
            can_prev: can(|c| c.IsPreviousEnabled()),
            position_ms,
            duration_ms,
            captured_at_ms: now_unix_ms(),
        })
    }

    /// 本地时钟（Unix 毫秒）。用系统时间而不是 Instant：前端要拿它和自己的
    /// `Date.now()` 相减，两边必须同一时钟基准。
    fn now_unix_ms() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0)
    }

    pub async fn seek(position_ms: u64, preferred: &str) -> Result<(), String> {
        let Some(session) = pick_session(preferred).await? else {
            return Err("没有正在播放的媒体会话".into());
        };
        // SMTC 的位置单位是 100 ns。
        let ticks = (position_ms as i64).saturating_mul(10_000);
        let ok = wait_op(
            session
                .TryChangePlaybackPositionAsync(ticks)
                .map_err(|e| format!("跳转失败：{e}"))?,
        )
        .await?;
        if ok {
            Ok(())
        } else {
            Err("播放器拒绝了「跳转到该位置」".into())
        }
    }

    pub async fn control(action: MediaAction, preferred: &str) -> Result<(), String> {
        let Some(session) = pick_session(preferred).await? else {
            return Err("没有正在播放的媒体会话".into());
        };
        let playing = session
            .GetPlaybackInfo()
            .and_then(|p| p.PlaybackStatus())
            .map(|s| s == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing)
            .unwrap_or(false);
        let (ok, what) = match action {
            MediaAction::Toggle => {
                if playing {
                    (wait_op(session.TryPauseAsync().map_err(|e| format!("暂停失败：{e}"))?).await?, "暂停")
                } else {
                    (wait_op(session.TryPlayAsync().map_err(|e| format!("播放失败：{e}"))?).await?, "播放")
                }
            }
            MediaAction::Play => (
                wait_op(session.TryPlayAsync().map_err(|e| format!("播放失败：{e}"))?).await?,
                "播放",
            ),
            MediaAction::Pause => (
                wait_op(session.TryPauseAsync().map_err(|e| format!("暂停失败：{e}"))?).await?,
                "暂停",
            ),
            MediaAction::Next => (
                wait_op(session.TrySkipNextAsync().map_err(|e| format!("下一首失败：{e}"))?).await?,
                "下一首",
            ),
            MediaAction::Previous => (
                wait_op(
                    session
                        .TrySkipPreviousAsync()
                        .map_err(|e| format!("上一首失败：{e}"))?,
                )
                .await?,
                "上一首",
            ),
        };
        if ok {
            Ok(())
        } else {
            Err(format!("播放器拒绝了「{what}」操作（可能不支持该控制）"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn player_label_recognizes_mainstream_players() {
        // AUMID 形如 `SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify` / `cloudmusic.exe`，
        // 只按子串认；认不出要原样返回，不能编一个名字。
        assert_eq!(player_label("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"), "Spotify");
        assert_eq!(player_label("cloudmusic.exe"), "网易云音乐");
        assert_eq!(player_label("QQMusic.exe"), "QQ音乐");
        assert_eq!(player_label("kugou.exe"), "酷狗音乐");
        assert_eq!(player_label("KwMusic.exe"), "酷我音乐");
        assert_eq!(player_label("AppleInc.AppleMusic"), "Apple Music");
        assert_eq!(player_label("foobar2000.exe"), "foobar2000");
        // 本机真实在用的两个播放器（2026-12-21 实测的 SMTC 值）：
        assert_eq!(player_label("top.izuna.foliamajor"), "Folia", "Folia 是 MSIX 包身份 AUMID");
        assert_eq!(player_label("D:\\Software\\bodian\\bodian_pc.exe"), "波点音乐");
        assert_eq!(player_label("bodian_pc.exe"), "波点音乐");
        assert_eq!(player_label("unknownplayer.exe"), "unknownplayer.exe");
        let long = "a".repeat(60);
        assert!(player_label(&long).ends_with('…'), "认不出的长 AUMID 要截断");
    }

    #[test]
    fn media_actions_accept_only_known_names() {
        assert_eq!(MediaAction::parse("toggle"), Ok(MediaAction::Toggle));
        assert_eq!(MediaAction::parse("play"), Ok(MediaAction::Play));
        assert_eq!(MediaAction::parse("pause"), Ok(MediaAction::Pause));
        assert_eq!(MediaAction::parse("next"), Ok(MediaAction::Next));
        assert_eq!(MediaAction::parse("prev"), Ok(MediaAction::Previous));
        assert_eq!(MediaAction::parse("previous"), Ok(MediaAction::Previous));
        assert!(MediaAction::parse("rm -rf /").is_err());
        assert!(MediaAction::parse("").is_err());
    }
}
