//! 需求 14：升级渠道（检查新版本 → 下载 → 校验 → 启动安装）。
//!
//! 设计取舍（避免走弯路）：
//! 1. **只认 https**：升级源与下载地址都必须是 `https://`，否则直接报错。
//!    从 http 或未知域名拉安装包等于给别人留后门。
//! 2. **必须校验 sha256**：清单里没有 64 位十六进制 sha256 就拒绝安装。
//!    「下载完直接双击」是这个功能里最容易写出来的安全事故。
//! 3. **不新增 HTTP 依赖**：Windows 自带 `curl.exe` 与 `certutil.exe`，
//!    本仓库的「零新增依赖」约定优先，因此走子进程（隐藏窗口，见 `hide_window`）。
//! 4. **不自动安装**：`check` 只返回「有没有新版本」，安装必须由用户点一次确认。
//! 5. **Android 走官方渠道**：本机没有安卓真机可验收，`check` 在非 Windows 上
//!    明确返回错误而不是假装成功。

use serde::{Deserialize, Serialize};

/// 单个平台的安装包描述。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAsset {
    pub url: String,
    pub sha256: String,
    /// 字节数，仅用于展示；校验以 sha256 为准，不信任这个值。
    #[serde(default)]
    pub size: Option<u64>,
}

/// 升级清单（`feed` 指向的 JSON）。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateManifest {
    pub version: String,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub windows: Option<UpdateAsset>,
    #[serde(default)]
    pub android: Option<UpdateAsset>,
}

/// 前端拿到的「有新版本」结果。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AvailableUpdate {
    pub version: String,
    pub notes: Option<String>,
    pub url: String,
    pub sha256: String,
    pub size: Option<u64>,
}

/// 升级源与下载地址只允许 https。
fn require_https(url: &str) -> Result<(), String> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return Err("升级地址为空".to_string());
    }
    if !trimmed.starts_with("https://") {
        return Err(format!("升级地址必须是 https://，收到 {trimmed}"));
    }
    Ok(())
}

/// 校验 sha256 形状：64 位十六进制，大小写不敏感。
fn normalize_sha256(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim().to_ascii_lowercase();
    if trimmed.len() != 64 || !trimmed.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!(
            "升级清单里的 sha256 不是 64 位十六进制（收到 {} 个字符），拒绝安装",
            trimmed.len()
        ));
    }
    Ok(trimmed)
}

/// 按下载地址猜安装包后缀，只接受 msi / exe。
fn installer_kind(url: &str) -> Result<&'static str, String> {
    let path = url.split(['?', '#']).next().unwrap_or(url).to_ascii_lowercase();
    if path.ends_with(".msi") {
        Ok("msi")
    } else if path.ends_with(".exe") {
        Ok("exe")
    } else {
        Err(format!(
            "安装包后缀只支持 .msi / .exe，收到 {url}（不猜，避免把任意文件当安装器执行）"
        ))
    }
}

/// 从清单里挑出当前平台的安装包。
fn asset_for_platform(manifest: &UpdateManifest) -> Option<&UpdateAsset> {
    if cfg!(windows) {
        manifest.windows.as_ref()
    } else {
        manifest.android.as_ref()
    }
}

/// 解析清单文本（单独抽出来以便单测）。
fn parse_manifest(body: &str) -> Result<UpdateManifest, String> {
    serde_json::from_str::<UpdateManifest>(body)
        .map_err(|e| format!("升级清单不是合法 JSON 或字段不全：{e}"))
}

/// GitHub Release API 的极简投影（只取升级需要的字段）。
///
/// 为什么支持它：发布在 GitHub 上是最省事的渠道，`releases/latest` 自带
/// `browser_download_url` 与 `digest`（形如 `sha256:<64hex>`），
/// 不需要自己搭服务器、也不需要另写一份清单。
#[derive(Debug, Deserialize)]
struct GhRelease {
    tag_name: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    assets: Vec<GhAsset>,
}

#[derive(Debug, Deserialize)]
struct GhAsset {
    name: String,
    #[serde(default)]
    size: Option<u64>,
    browser_download_url: String,
    /// GitHub 对较新上传的资产会给出 `sha256:<hex>`；老资产没有这个字段。
    #[serde(default)]
    digest: Option<String>,
}

/// 判断响应体像不像 GitHub Release（`tag_name` + `assets` 同时存在）。
fn looks_like_github_release(body: &str) -> bool {
    match serde_json::from_str::<serde_json::Value>(body) {
        Ok(v) => v.get("tag_name").is_some() && v.get("assets").is_some(),
        Err(_) => false,
    }
}

fn is_windows_installer(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".msi") || lower.ends_with(".exe")
}

/// 把 GitHub 资产转成 `UpdateAsset`。`digest` 缺失就报错——没有 sha256 就不允许安装。
fn gh_asset(asset: &GhAsset) -> Result<UpdateAsset, String> {
    let digest = asset.digest.as_deref().unwrap_or("").trim();
    let sha256 = digest
        .strip_prefix("sha256:")
        .ok_or_else(|| {
            format!(
                "GitHub 资产 {} 没有 sha256 digest（旧上传没有该字段）。\
                 请重新上传安装包，或改用自建清单并提供 sha256",
                asset.name
            )
        })?
        .to_string();
    Ok(UpdateAsset {
        url: asset.browser_download_url.clone(),
        sha256,
        size: asset.size,
    })
}

/// 把 GitHub Release 响应体转成本项目的清单结构。
fn parse_github_release(body: &str) -> Result<UpdateManifest, String> {
    let rel: GhRelease = serde_json::from_str(body)
        .map_err(|e| format!("GitHub Release 响应解析失败：{e}"))?;
    // tag 常见写法是 `v0.2.0`，版本比较只认纯数字点号。
    let version = rel
        .tag_name
        .trim()
        .trim_start_matches(['v', 'V'])
        .to_string();
    if version.is_empty() {
        return Err(format!("GitHub Release 的 tag 为空：{:?}", rel.tag_name));
    }
    let windows = rel
        .assets
        .iter()
        .find(|a| is_windows_installer(&a.name))
        .map(gh_asset)
        .transpose()?;
    let android = rel
        .assets
        .iter()
        .find(|a| a.name.to_ascii_lowercase().ends_with(".apk"))
        .map(gh_asset)
        .transpose()?;
    Ok(UpdateManifest {
        version,
        notes: rel.body,
        windows,
        android,
    })
}

/// 在 Windows 下隐藏子进程控制台窗口（否则每次检查更新都闪黑框）。
#[cfg(windows)]
fn hide_window(cmd: &mut std::process::Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    cmd.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn hide_window(_cmd: &mut std::process::Command) {}

#[cfg(windows)]
fn curl_get(url: &str) -> Result<String, String> {
    require_https(url)?;
    let mut cmd = std::process::Command::new("curl.exe");
    // `--proto-redir =https` 是安全闸门：只校验初始 URL 的协议不够，
    // 服务器完全可以 302 到 http:// 再下发一份可被中间人改写的清单。
    cmd.args([
        "-sS",
        "--fail",
        "--max-time",
        "20",
        "-L",
        "--proto-redir",
        "=https",
        url,
    ]);
    hide_window(&mut cmd);
    let out = cmd
        .output()
        .map_err(|e| format!("调用 curl 失败：{e}"))?;
    if !out.status.success() {
        return Err(format!(
            "拉取升级清单失败：curl 退出码 {:?}，{}",
            out.status.code(),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

#[cfg(not(windows))]
fn curl_get(_url: &str) -> Result<String, String> {
    Err("当前平台不支持应用内检查更新（仅 Windows 版提供）".to_string())
}

/// 检查新版本。`feed` 为空表示用户没配升级源 → 返回 `Ok(None)`，不是错误。
pub async fn check(feed: &str, current: &str) -> Result<Option<AvailableUpdate>, String> {
    if feed.trim().is_empty() {
        return Ok(None);
    }
    require_https(feed)?;
    // curl 是同步子进程（`Command::output()` 会一直阻塞到进程退出）：
    // 直接在这个 async fn 里调用会把 Tauri 的异步工作线程卡住，界面跟着卡。
    let feed_owned = feed.to_string();
    let body = tokio::task::spawn_blocking(move || curl_get(&feed_owned))
        .await
        .map_err(|e| format!("拉取升级清单的任务失败：{e}"))??;
    // 两种渠道共用一条检查路径：GitHub Release API，或自建 JSON 清单。
    let manifest = if looks_like_github_release(&body) {
        parse_github_release(&body)?
    } else {
        parse_manifest(&body)?
    };
    if !edifier_core::version::is_newer(&manifest.version, current) {
        return Ok(None);
    }
    let Some(asset) = asset_for_platform(&manifest) else {
        return Err(format!(
            "清单里的新版本 {} 没有提供当前平台的安装包",
            manifest.version
        ));
    };
    require_https(&asset.url)?;
    installer_kind(&asset.url)?;
    let sha256 = normalize_sha256(&asset.sha256)?;
    Ok(Some(AvailableUpdate {
        version: manifest.version.clone(),
        notes: manifest.notes.clone(),
        url: asset.url.clone(),
        sha256,
        size: asset.size,
    }))
}

#[cfg(windows)]
fn download(url: &str, dest: &std::path::Path) -> Result<(), String> {
    let mut cmd = std::process::Command::new("curl.exe");
    cmd.args([
        "-sS",
        "--fail",
        "--max-time",
        "600",
        "-L",
        "--proto-redir",
        "=https",
        "-o",
    ]);
    cmd.arg(dest);
    cmd.arg(url);
    hide_window(&mut cmd);
    let out = cmd
        .output()
        .map_err(|e| format!("调用 curl 下载失败：{e}"))?;
    if !out.status.success() {
        return Err(format!(
            "下载安装包失败：curl 退出码 {:?}，{}",
            out.status.code(),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(())
}

#[cfg(not(windows))]
fn download(_url: &str, _dest: &std::path::Path) -> Result<(), String> {
    Err("当前平台不支持应用内下载安装包（仅 Windows 版提供）".to_string())
}

#[cfg(windows)]
fn file_sha256(path: &std::path::Path) -> Result<String, String> {
    let mut cmd = std::process::Command::new("certutil.exe");
    cmd.arg("-hashfile");
    cmd.arg(path);
    cmd.arg("SHA256");
    hide_window(&mut cmd);
    let out = cmd
        .output()
        .map_err(|e| format!("调用 certutil 计算 sha256 失败：{e}"))?;
    if !out.status.success() {
        return Err(format!(
            "计算安装包 sha256 失败：certutil 退出码 {:?}",
            out.status.code()
        ));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    // certutil 输出形如：`SHA256 hash of file x:` / `<64 hex>` / `CertUtil: ...`
    let hash_line = text
        .lines()
        .map(str::trim)
        .find(|line| line.len() == 64 && line.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or_else(|| format!("certutil 输出里找不到 sha256：{text}"))?;
    Ok(hash_line.to_ascii_lowercase())
}

#[cfg(not(windows))]
fn file_sha256(_path: &std::path::Path) -> Result<String, String> {
    Err("当前平台不支持计算安装包 sha256（仅 Windows 版提供）".to_string())
}

/// 下载 → 校验 → 启动安装器。返回安装包落地路径。
///
/// 校验不通过会删掉文件并报错：宁可让用户重来，也不执行来路不明的二进制。
pub async fn download_and_install(
    url: &str,
    expected_sha256: &str,
    version: &str,
) -> Result<String, String> {
    require_https(url)?;
    let expected = normalize_sha256(expected_sha256)?;
    let kind = installer_kind(url)?;

    let dest = std::env::temp_dir().join(format!(
        "edifier-connect-next-{}-update.{}",
        version
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' { c } else { '_' })
            .collect::<String>(),
        kind
    ));
    if dest.exists() {
        std::fs::remove_file(&dest)
            .map_err(|e| format!("删除上一次残留的安装包失败：{e}"))?;
    }

    // 下载和算 sha256 都是同步子进程（最多 10 分钟），必须挪出异步线程，
    // 否则整个界面在下载期间无响应——用户会以为程序死了。
    let url_owned = url.to_string();
    let dest_owned = dest.clone();
    tokio::task::spawn_blocking(move || {
        download(&url_owned, &dest_owned)?;
        file_sha256(&dest_owned)
    })
    .await
    .map_err(|e| format!("下载安装包的任务失败：{e}"))?
    .and_then(|actual| {
        if actual == expected {
            Ok(actual)
        } else {
            Err(format!(
                "安装包校验失败（期望 {expected}，实际 {actual}），已删除未执行的下载文件"
            ))
        }
    })
    .map_err(|e| {
        // 校验失败/下载失败都要把残留文件清掉：留在 temp 里下次会被当成「上一次残留」再删一次，
        // 更重要的是别让人手工点开一个没校验过的安装包。
        let _ = std::fs::remove_file(&dest);
        e
    })?;

    #[cfg(windows)]
    {
        let mut cmd = if kind == "msi" {
            let mut c = std::process::Command::new("msiexec.exe");
            c.arg("/i").arg(&dest).args(["/passive", "/norestart"]);
            c
        } else {
            let c = std::process::Command::new(&dest);
            c
        };
        cmd.spawn()
            .map_err(|e| format!("启动安装程序失败（安装包已校验通过，留在 {}）：{e}", dest.display()))?;
    }
    #[cfg(not(windows))]
    {
        return Err(format!(
            "当前平台不支持启动安装程序（安装包已下载到 {}）",
            dest.display()
        ));
    }

    Ok(dest.display().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD_SHA: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    #[test]
    fn manifest_parses_camel_case_and_optional_fields() {
        let body = format!(
            r#"{{"version":"0.2.0","notes":"修了插线","windows":{{"url":"https://x/app.msi","sha256":"{GOOD_SHA}"}}}}"#
        );
        let m = parse_manifest(&body).expect("应能解析");
        assert_eq!(m.version, "0.2.0");
        assert!(m.notes.is_some());
        assert!(m.windows.is_some());
        assert!(m.android.is_none());
    }

    #[test]
    fn manifest_requires_version_only() {
        let m = parse_manifest(r#"{"version":"1.0.0"}"#).expect("version 必需，其余可缺");
        assert_eq!(m.version, "1.0.0");
        assert!(m.windows.is_none());
    }

    #[test]
    fn bad_json_is_reported_not_swallowed() {
        let err = parse_manifest("not json").unwrap_err();
        assert!(err.contains("升级清单"), "错误文案要能看懂：{err}");
    }

    #[test]
    fn http_urls_are_rejected() {
        assert!(require_https("http://example.com/feed.json").is_err());
        assert!(require_https("https://example.com/feed.json").is_ok());
        assert!(require_https("   ").is_err());
    }

    #[test]
    fn sha256_must_be_64_hex_chars() {
        assert_eq!(normalize_sha256(GOOD_SHA).unwrap(), GOOD_SHA);
        assert_eq!(
            normalize_sha256(&GOOD_SHA.to_ascii_uppercase()).unwrap(),
            GOOD_SHA
        );
        assert!(normalize_sha256("deadbeef").is_err());
        assert!(normalize_sha256(&format!("{GOOD_SHA}z")).is_err());
    }

    #[test]
    fn installer_kind_only_accepts_msi_and_exe() {
        assert_eq!(installer_kind("https://x/a.msi").unwrap(), "msi");
        assert_eq!(installer_kind("https://x/a.exe?sig=1").unwrap(), "exe");
        assert!(installer_kind("https://x/a.zip").is_err());
        assert!(installer_kind("https://x/a.msi.bak").is_err());
    }

    #[tokio::test]
    async fn empty_feed_means_no_update_not_an_error() {
        assert!(check("", "0.1.0").await.unwrap().is_none());
        assert!(check("   ", "0.1.0").await.unwrap().is_none());
    }

    #[tokio::test]
    async fn non_https_feed_is_rejected_before_any_network_call() {
        let err = check("http://127.0.0.1/feed.json", "0.1.0").await.unwrap_err();
        assert!(err.contains("https"), "要说明只接受 https：{err}");
    }

    /// 真的去调一次 `certutil` 算哈希，验证「从输出里挑 64 位十六进制」这段解析没写错。
    /// `sha256("abc")` 是公开常量，写死它比再实现一遍 sha256 更能证明工具链对得上。
    #[cfg(windows)]
    #[test]
    fn certutil_output_is_parsed_from_real_file() {
        let path = std::env::temp_dir().join("edifier-shasum-probe.txt");
        std::fs::write(&path, b"abc").expect("写临时文件");
        let hash = file_sha256(&path).expect("应能算出 sha256");
        let _ = std::fs::remove_file(&path);
        assert_eq!(
            hash,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    /// 取自 GitHub Release API 的真实字段形状（此处精简了无关字段）。
    fn gh_body(tag: &str, digest: Option<&str>) -> String {
        let digest_field = match digest {
            Some(d) => format!(r#","digest":"{d}""#),
            None => String::new(),
        };
        format!(
            r#"{{"tag_name":"{tag}","name":"{tag}","body":"修了插线","assets":[
                {{"name":"EDC-Lite_0.2.0_x64-setup.exe","size":123456,
                  "browser_download_url":"https://github.com/o/r/releases/download/{tag}/setup.exe"{digest_field}}},
                {{"name":"EDC-Lite-0.2.0.apk","size":999,
                  "browser_download_url":"https://github.com/o/r/releases/download/{tag}/app.apk"{digest_field}}}
            ]}}"#
        )
    }

    #[test]
    fn github_release_is_recognized_and_converted() {
        let body = gh_body("v0.2.0", Some(&format!("sha256:{GOOD_SHA}")));
        assert!(looks_like_github_release(&body), "应识别为 GitHub 形态");
        let m = parse_github_release(&body).expect("应能解析");
        assert_eq!(m.version, "0.2.0", "`v` 前缀要剥掉，否则版本比较会错");
        assert_eq!(m.notes.as_deref(), Some("修了插线"));
        let win = m.windows.expect("应挑出 .exe 资产");
        assert!(win.url.ends_with("setup.exe"));
        assert_eq!(win.sha256, GOOD_SHA);
        assert_eq!(win.size, Some(123_456));
        let apk = m.android.expect("应挑出 .apk 资产");
        assert!(apk.url.ends_with("app.apk"));
    }

    #[test]
    fn github_release_without_digest_is_rejected() {
        let body = gh_body("v0.2.0", None);
        let err = parse_github_release(&body).unwrap_err();
        assert!(err.contains("sha256"), "要说明缺的是 sha256：{err}");
        assert!(err.contains("digest"), "要指出缺的是哪个字段：{err}");
    }

    #[test]
    fn github_release_without_windows_asset_leaves_none() {
        let body = r#"{"tag_name":"v0.2.0","assets":[
            {"name":"notes.txt","browser_download_url":"https://g/x.txt","digest":"sha256:aa"}
        ]}"#;
        let m = parse_github_release(body).expect("应能解析");
        assert!(m.windows.is_none());
        assert!(m.android.is_none());
    }

    #[test]
    fn custom_manifest_is_not_mistaken_for_github() {
        let body = format!(r#"{{"version":"0.2.0","windows":{{"url":"https://x/a.msi","sha256":"{GOOD_SHA}"}}}}"#);
        assert!(!looks_like_github_release(&body));
        assert!(looks_like_github_release(&gh_body("v1", Some("sha256:aa"))));
    }
}
