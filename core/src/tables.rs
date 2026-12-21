//! 降噪档位表与音效档位表（真源 = 官方 App 的协议配置）。
//!
//! 这两个表**必须按设备自报的组号查**，不能写死：
//! - 降噪组号来自 `0xD8` 回包 `payload[0] & 0x0F`（`ncGroupIndex`）；
//! - 音效组号来自 `0xD8` 回包 `payload[13]`（`eqGroupIndex`）。
//!
//! 依据：`ProtocolConfigurations.java`
//! - `getANC(int groupIndex)`（:215 起，每组一组 `AncConfigBean(档位, 名称, AncEnum, 增益范围...)`）
//! - `getEQ(int groupIndex)`（:2698 起，每组一组 `EqConfigBean(档位, 名称, EqEnum)`）
//!
//! 档位字节就是该表里的第一个字段，`0xC1`（降噪设置）与 `0xC4`（音效设置）直接发它。
//! 本机 W820NB 双金标实测：`nc_group=13`、`eq_group=1` —— 组 13 是
//! 「标准 / 降噪 / 环境声模式」，组 1 是「经典 / 流行 / 古典 / 摇滚」。
//! 组 13 只保留用户确认的三种模式（2026-12-21 用户明确：没有「人声增强」这一档）。
//! 之前 UI 写死的「标准/古典/流行/摇滚/自定义」既错序又多了组 1 不存在的档位，已按本表替换。
//!
//! 未收录的组号返回空表（不猜名字），调用方应退化为显示档位数字。

/// 一档降噪模式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AncMode {
    /// 发 `0xC1` 时用的档位字节。
    pub level: u8,
    /// 官方 App 里显示的名字。
    pub name: &'static str,
    /// 该档位带可调增益（官方 0–31），需要额外传 `progress`。
    pub adjustable_gain: bool,
}

const fn anc(level: u8, name: &'static str) -> AncMode {
    AncMode { level, name, adjustable_gain: false }
}

const fn anc_gain(level: u8, name: &'static str) -> AncMode {
    AncMode { level, name, adjustable_gain: true }
}

/// 按组号取降噪档位表。空表表示该组号未收录。
pub fn anc_modes(group: u8) -> Vec<AncMode> {
    match group {
        1 => vec![anc(1, "降噪关"), anc(2, "降噪"), anc(3, "环境声")],
        2 => vec![anc(1, "环境声关"), anc(2, "环境声")],
        3 => vec![anc(1, "降噪关"), anc(2, "降噪"), anc_gain(3, "可调增益环境声")],
        4 => vec![anc(1, "通透"), anc(2, "关闭")],
        5 => vec![
            anc(1, "降噪关"),
            anc(2, "深度降噪"),
            anc(3, "舒适降噪"),
            anc_gain(4, "可调增益环境声"),
        ],
        6 => vec![
            anc(1, "标准"),
            anc(2, "深度降噪"),
            anc(3, "舒适降噪"),
            anc_gain(4, "可调增益环境声"),
        ],
        7 => vec![anc(1, "降噪关"), anc(2, "降噪开")],
        8 => vec![
            anc(1, "标准"),
            anc(2, "深度降噪"),
            anc(3, "舒适降噪"),
            anc(4, "环境声"),
            anc_gain(5, "可调增益人声增强"),
            anc(6, "防风噪"),
        ],
        9 => vec![anc(1, "标准"), anc(2, "降噪")],
        10 => vec![
            anc(1, "标准"),
            anc(2, "深度降噪"),
            anc(3, "舒适降噪"),
            anc(4, "环境声"),
            anc(5, "防风噪"),
        ],
        11 => vec![anc(1, "标准"), anc(2, "舒适降噪")],
        12 => vec![anc(1, "降噪关"), anc(2, "降噪"), anc_gain(3, "可调增益环境声")],
        // 本机 W820NB 双金标用的就是这一组（0xD8 回包 ncGroupIndex=13）
        // 用户 2026-12-21 确认：这组只有「标准 / 降噪 / 环境声」三种模式，没有「人声增强」。
        13 => vec![
            anc(1, "标准"),
            anc(2, "降噪"),
            // 用户 2026-12-21 反馈：这一档就是「环境声」，加「可调增益」前缀反而看不懂，
            // 按用户要求改名。仅改显示名，档位字节与 adjustable_gain 语义不变。
            anc_gain(3, "环境声模式"),
        ],
        14 => vec![
            anc(1, "降噪关"),
            anc_gain(2, "可调增益人声增强"),
            anc(3, "舒适降噪"),
            anc(4, "深度降噪"),
            anc(5, "自适应降噪"),
        ],
        15 => vec![
            anc(1, "深度降噪模式"),
            anc(2, "舒适降噪模式"),
            anc_gain(3, "可调增益环境声"),
            anc(4, "标准模式"),
            anc(5, "防风噪模式"),
        ],
        16 => vec![
            anc(1, "深度"),
            anc(2, "舒适"),
            anc(3, "防风噪"),
            anc_gain(4, "可调增益环境声"),
            anc(5, "降噪关"),
        ],
        17 => vec![anc(1, "自适应降噪"), anc_gain(2, "可调增益环境声"), anc(3, "降噪关")],
        _ => Vec::new(),
    }
}

/// 档位字节 → 降噪模式名。未收录返回 `None`（调用方显示数字，不编名字）。
pub fn anc_name(group: u8, level: u8) -> Option<&'static str> {
    anc_modes(group)
        .into_iter()
        .find(|m| m.level == level)
        .map(|m| m.name)
}

/// 「标准/关闭」那一档的档位字节：连接后自动切到它时用。
///
/// 官方各组里这一档的措辞不统一（标准 / 标准模式 / 降噪关 / 关闭 / 环境声关 …），
/// 所以按名字前缀判断；都不匹配时退化为表首项（官方表里「最轻」的一档总在前面）。
pub fn anc_default_level(group: u8) -> Option<u8> {
    let modes = anc_modes(group);
    if modes.is_empty() {
        return None;
    }
    const OFF_LIKE: [&str; 6] = ["标准", "降噪关", "关闭", "环境声关", "降噪开", "通透"];
    for m in &modes {
        if OFF_LIKE.iter().any(|k| m.name.starts_with(k)) {
            return Some(m.level);
        }
    }
    Some(modes[0].level)
}

/// 一档音效。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EqPreset {
    pub level: u8,
    pub name: &'static str,
}

const fn eq(level: u8, name: &'static str) -> EqPreset {
    EqPreset { level, name }
}

/// 按组号取音效档位表。空表表示该组号未收录。
pub fn eq_presets(group: u8) -> Vec<EqPreset> {
    match group {
        // 本机 W820NB 双金标用的就是这一组（0xD8 回包 eqGroupIndex=1）
        1 => vec![eq(0, "经典"), eq(1, "流行"), eq(2, "古典"), eq(3, "摇滚")],
        2 => vec![
            eq(0, "经典"),
            eq(1, "流行"),
            eq(2, "古典"),
            eq(3, "摇滚"),
            eq(4, "舞曲"),
            eq(5, "蓝调"),
        ],
        3 => vec![eq(0, "经典"), eq(1, "流行"), eq(2, "摇滚")],
        4 => vec![eq(0, "经典"), eq(1, "流行"), eq(2, "古典"), eq(3, "摇滚"), eq(4, "自定义")],
        5 => vec![eq(0, "左耳均衡"), eq(1, "右耳均衡")],
        6 => vec![eq(0, "标准"), eq(1, "全景声"), eq(2, "游戏")],
        7 => vec![eq(0, "纯正"), eq(1, "动感"), eq(2, "发烧友")],
        8 => vec![eq(0, "纯正"), eq(1, "动感"), eq(2, "全景声"), eq(3, "发烧友")],
        9 => vec![eq(0, "纯正"), eq(1, "HIFI"), eq(2, "STAX")],
        10 | 16 => vec![
            eq(0, "经典"),
            eq(1, "监听"),
            eq(2, "动态"),
            eq(3, "人声"),
            eq(4, "自设"),
        ],
        11 => vec![eq(0, "空间"), eq(1, "游戏"), eq(2, "纯正"), eq(3, "动感"), eq(4, "发烧友")],
        12 => vec![eq(0, "音乐"), eq(1, "游戏"), eq(2, "电影"), eq(3, "DIY")],
        13 => vec![eq(0, "影院"), eq(1, "游戏"), eq(2, "自定义")],
        14 => vec![eq(0, "音乐"), eq(1, "游戏"), eq(2, "电影")],
        15 => vec![eq(0, "音乐"), eq(1, "电影"), eq(2, "游戏"), eq(3, "DIY")],
        17 => vec![eq(0, "经典"), eq(1, "低音增强")],
        18 => vec![eq(0, "经典"), eq(1, "监听"), eq(2, "游戏"), eq(3, "人声"), eq(4, "自设")],
        19 => vec![eq(0, "音乐"), eq(1, "监听"), eq(2, "游戏"), eq(3, "电影"), eq(4, "DIY")],
        20 => vec![eq(0, "经典"), eq(1, "流行"), eq(2, "低音增强")],
        21 => vec![eq(0, "电影"), eq(1, "音乐"), eq(2, "新闻"), eq(3, "游戏"), eq(4, "自设")],
        22 => vec![eq(0, "原声"), eq(1, "动感"), eq(2, "监听"), eq(3, "发烧友")],
        23 => vec![eq(0, "原声"), eq(1, "动感"), eq(2, "静电"), eq(3, "发烧友")],
        // 官方表里组 24 缺档位 2（不是笔误，照抄）
        24 => vec![eq(0, "经典"), eq(1, "动感"), eq(3, "自定义")],
        25 => vec![eq(0, "经典"), eq(1, "重低音"), eq(2, "人声"), eq(3, "自设")],
        26 => vec![eq(0, "经典"), eq(1, "流行"), eq(2, "古典"), eq(3, "摇滚"), eq(4, "影院")],
        27 => vec![
            eq(0, "经典"),
            eq(1, "古典"),
            eq(2, "重低音"),
            eq(3, "摇滚"),
            eq(4, "发烧友"),
        ],
        28 => vec![eq(0, "音乐"), eq(1, "游戏"), eq(2, "电影"), eq(3, "户外")],
        29 => vec![eq(0, "经典"), eq(1, "低音增强"), eq(2, "清晰人声"), eq(3, "高音增强")],
        32 => vec![eq(0, "纯正"), eq(1, "动感"), eq(2, "人声"), eq(3, "发烧友")],
        33 => vec![eq(0, "流行"), eq(1, "古典"), eq(2, "摇滚"), eq(3, "自设")],
        34 => vec![eq(0, "经典"), eq(1, "重低音"), eq(2, "人声"), eq(3, "自定义")],
        35 => vec![
            eq(0, "经典"),
            eq(1, "流行"),
            eq(2, "古典"),
            eq(3, "摇滚"),
            eq(4, "影院"),
            eq(5, "自定义"),
        ],
        37 => vec![
            eq(0, "纯正"),
            eq(1, "动感"),
            eq(2, "人声"),
            eq(3, "低音增强"),
            eq(4, "高音增强"),
            eq(5, "发烧友"),
        ],
        38 => vec![eq(0, "演唱会"), eq(1, "剧场"), eq(2, "HIFI现场")],
        39 => vec![eq(0, "电影"), eq(1, "音乐"), eq(2, "新闻"), eq(3, "游戏")],
        40 => vec![
            eq(0, "音乐"),
            eq(1, "派对"),
            eq(2, "听书"),
            eq(3, "电影"),
            eq(4, "游戏"),
            eq(5, "DIY"),
        ],
        41 => vec![eq(0, "音乐"), eq(1, "FPS"), eq(2, "RTS"), eq(3, "电影"), eq(4, "DIY")],
        42 => vec![eq(0, "经典"), eq(1, "重低音"), eq(2, "摇滚"), eq(3, "发烧友")],
        43 => vec![eq(0, "标准"), eq(1, "动感"), eq(2, "静电"), eq(3, "发烧友")],
        44 => vec![eq(0, "音乐"), eq(1, "电影"), eq(2, "游戏"), eq(3, "K歌"), eq(4, "自设")],
        45 => vec![eq(0, "纯正"), eq(1, "动感"), eq(2, "人声"), eq(3, "重低音"), eq(4, "自定义")],
        // 官方表里组 46 没有档位 4
        46 => vec![
            eq(0, "经典"),
            eq(1, "低音增强"),
            eq(2, "清晰人声"),
            eq(3, "高音增强"),
            eq(5, "空间音效"),
        ],
        48 => vec![eq(0, "音乐"), eq(1, "游戏"), eq(2, "电影"), eq(3, "户外"), eq(4, "DIY")],
        49 => vec![eq(0, "EDIFIER"), eq(1, "爵士"), eq(2, "摇滚"), eq(3, "自定义")],
        51 => vec![eq(0, "EDIFIER"), eq(1, "动感"), eq(2, "自定义")],
        52 => vec![
            eq(0, "EDIFIER"),
            eq(1, "爵士"),
            eq(2, "摇滚"),
            eq(3, "低音"),
            eq(4, "发烧友"),
        ],
        53 => vec![
            eq(0, "经典"),
            eq(1, "低音增强"),
            eq(2, "清晰人声"),
            eq(3, "高音增强"),
            eq(4, "自定义"),
        ],
        54 => vec![
            eq(0, "经典"),
            eq(1, "低音增强"),
            eq(2, "清晰人声"),
            eq(3, "高音增强"),
            eq(4, "空间音效"),
            eq(5, "自定义"),
        ],
        55 => vec![
            eq(0, "EDIFIER"),
            eq(1, "动感"),
            eq(2, "人声"),
            eq(3, "低音增强"),
            eq(4, "高音增强"),
            eq(5, "发烧友"),
        ],
        56 => vec![eq(0, "纯正"), eq(1, "动感"), eq(2, "人声"), eq(3, "重低音"), eq(4, "发烧友")],
        57 => vec![
            eq(0, "经典"),
            eq(1, "低音增强"),
            eq(2, "清晰人声"),
            eq(3, "高音增强"),
            eq(4, "空间音效"),
            eq(5, "隐私保护"),
        ],
        58 => vec![eq(0, "经典"), eq(1, "流行"), eq(2, "古典"), eq(3, "摇滚"), eq(4, "空间音效")],
        59 => vec![
            eq(0, "经典"),
            eq(1, "低音增强"),
            eq(2, "清晰人声"),
            eq(3, "高音增强"),
            eq(4, "发烧友"),
        ],
        60 => vec![
            eq(0, "EDIFIER"),
            eq(1, "低音增强"),
            eq(2, "清晰人声"),
            eq(3, "高音增强"),
            eq(4, "自定义"),
        ],
        61 => vec![
            eq(0, "经典"),
            eq(1, "流行"),
            eq(2, "古典"),
            eq(3, "摇滚"),
            eq(4, "影院"),
            eq(5, "DIY"),
        ],
        // 官方表里 30/31/36/47/50 等返回 null
        _ => Vec::new(),
    }
}

/// 档位字节 → 音效名。未收录返回 `None`。
pub fn eq_name(group: u8, level: u8) -> Option<&'static str> {
    eq_presets(group)
        .into_iter()
        .find(|p| p.level == level)
        .map(|p| p.name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn w820nb_anc_group_13_matches_official_table() {
        // 用户 2026-12-21 确认：组 13 只有三种模式 —— 1 标准 / 2 降噪 / 3 环境声模式。
        // 第 3 档在 UI 上显示为「环境声模式」（用户 2026-12-21 第 3 条），
        // 档位字节与 adjustable_gain 语义不变，只是名字更好懂。
        assert_eq!(anc_name(13, 1), Some("标准"));
        assert_eq!(anc_name(13, 2), Some("降噪"));
        assert_eq!(anc_name(13, 3), Some("环境声模式"));
        assert_eq!(anc_name(13, 4), None, "组 13 没有「人声增强」这一档（用户明确只有三种模式）");
        assert_eq!(anc_name(13, 5), None, "组 13 没有第 5 档，不能编个名字出来");
        assert_eq!(anc_default_level(13), Some(1), "连接后应回到「标准」");
    }

    #[test]
    fn w820nb_eq_group_1_matches_official_table() {
        // 依据 getEQ(1)：0 经典 / 1 流行 / 2 古典 / 3 摇滚（组 1 没有「自定义」）
        let presets = eq_presets(1);
        assert_eq!(presets.len(), 4);
        assert_eq!(eq_name(1, 0), Some("经典"));
        assert_eq!(eq_name(1, 1), Some("流行"));
        assert_eq!(eq_name(1, 2), Some("古典"));
        assert_eq!(eq_name(1, 3), Some("摇滚"));
        assert_eq!(eq_name(1, 4), None, "组 1 没有第 4 档（自定义）");
    }

    #[test]
    fn adjustable_gain_flag_is_set_only_where_official_table_says_so() {
        let g13 = anc_modes(13);
        let gain: Vec<u8> = g13
            .iter()
            .filter(|m| m.adjustable_gain)
            .map(|m| m.level)
            .collect();
        assert_eq!(gain, vec![3], "组 13 只有「可调增益环境声」带增益");
    }

    #[test]
    fn unknown_group_returns_empty_tables_instead_of_guessing() {
        assert!(anc_modes(18).is_empty());
        assert!(eq_presets(30).is_empty());
        assert_eq!(anc_name(61, 2), None);
        assert_eq!(anc_default_level(18), None);
    }

    #[test]
    fn default_level_is_the_standard_like_mode_not_the_loudest() {
        // 组 6 第一个就是「标准」；组 16 的「降噪关」在第 5 位，也要找得到
        assert_eq!(anc_default_level(6), Some(1));
        assert_eq!(anc_default_level(16), Some(5));
        assert_eq!(anc_default_level(1), Some(1));
    }
}
