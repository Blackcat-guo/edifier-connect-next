//! 版本号比较（需求 14：升级渠道）。
//!
//! 只做一件事：判断「远端版本」是否比「本地版本」新。放在 `core` 里是因为
//! 它是纯逻辑、两端共用，并且值得用单测把边界钉死（`1.2.10` 必须大于 `1.2.9`，
//! 字符串比较会得出相反答案）。

/// 把 `1.2.3` / `v1.2.3` / `1.2.3-beta.1` 解析成数字段。
///
/// 预发布后缀（`-` 之后）直接丢弃：本项目的更新渠道只发布正式版，
/// 拿 `1.2.3-beta` 和 `1.2.3` 比大小没有业务意义，不如不去猜。
/// 任何非数字段返回 `None`，调用方据此报错而不是猜一个版本。
pub fn parse(version: &str) -> Option<Vec<u64>> {
    let trimmed = version.trim();
    let without_prefix = trimmed.strip_prefix('v').unwrap_or(trimmed);
    let core = without_prefix
        .split(['-', '+'])
        .next()
        .unwrap_or(without_prefix);
    if core.is_empty() {
        return None;
    }
    core.split('.')
        .map(|part| {
            if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
                None
            } else {
                part.parse::<u64>().ok()
            }
        })
        .collect()
}

/// 远端版本是否比本地版本新。任一侧解析失败一律返回 `false`（不谎报有新版本）。
pub fn is_newer(candidate: &str, current: &str) -> bool {
    let (Some(a), Some(b)) = (parse(candidate), parse(current)) else {
        return false;
    };
    // 逐段比较，缺的段按 0 补齐：1.2 == 1.2.0
    let len = a.len().max(b.len());
    for i in 0..len {
        let x = a.get(i).copied().unwrap_or(0);
        let y = b.get(i).copied().unwrap_or(0);
        if x != y {
            return x > y;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numeric_compare_not_string_compare() {
        // 字符串比较会把 "1.2.10" 判成小于 "1.2.9"，这正是要防的错
        assert!(is_newer("0.1.10", "0.1.9"));
        assert!(!is_newer("0.1.9", "0.1.10"));
    }

    #[test]
    fn same_version_is_not_newer() {
        assert!(!is_newer("0.1.0", "0.1.0"));
        assert!(!is_newer("v0.1.0", "0.1.0"));
    }

    #[test]
    fn missing_segments_count_as_zero() {
        assert!(!is_newer("0.1", "0.1.0"));
        assert!(is_newer("0.1.1", "0.1"));
    }

    #[test]
    fn prerelease_suffix_is_ignored() {
        assert!(!is_newer("0.1.0-beta.2", "0.1.0"));
        assert!(is_newer("0.1.1-beta.2", "0.1.0"));
    }

    #[test]
    fn invalid_versions_never_claim_newer() {
        assert!(!is_newer("abc", "0.1.0"));
        assert!(!is_newer("0.1.0", "abc"));
        assert!(!is_newer("", "0.1.0"));
        assert!(!is_newer("0.1.x", "0.1.0"));
        assert_eq!(parse("1..2"), None);
    }

    // ───────────── 多位段 / v 前缀 / 四位段（本轮补充） ─────────────

    #[test]
    fn multi_digit_segments_compare_numerically() {
        // 防住：1.10.0 被判成比 1.9.9 旧（字符串比较），升级提示永远不会弹。
        assert!(is_newer("1.10.0", "1.9.9"));
        assert!(!is_newer("1.9.9", "1.10.0"));
    }

    #[test]
    fn v_prefix_and_four_segment_versions_parse() {
        // 防住：带 v 前缀或四位段的版本被整条判为非法 → 更新渠道对这类 tag 永远静默。
        assert_eq!(parse("v1.2.3"), Some(vec![1, 2, 3]));
        assert!(is_newer("v1.2.3", "1.2.2"), "带前缀的远端版本仍要比得出来");
        assert_eq!(parse("1.2.3.4"), Some(vec![1, 2, 3, 4]), "四位段要能解析");
        assert!(is_newer("1.2.3.4", "1.2.3"));
        assert!(!is_newer("1.2.3", "1.2.3.4"));
        assert_eq!(parse("  1.2.3  "), Some(vec![1, 2, 3]), "两端空白要裁掉");
    }

    #[test]
    fn blank_or_non_numeric_segments_parse_to_none() {
        // 防住：把 "abc" / "v" / "1.x.3" 猜成一个版本号，从而谎报「有新版本」。
        assert_eq!(parse(""), None);
        assert_eq!(parse("v"), None);
        assert_eq!(parse("abc"), None);
        assert_eq!(parse("1.x.3"), None);
        assert_eq!(parse("1."), None, "空段不是 0，必须报错");
        assert_eq!(parse("1.2.3+build.5"), Some(vec![1, 2, 3]), "构建元数据按文档丢弃");
    }
}
