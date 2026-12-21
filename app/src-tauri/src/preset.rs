//! 开机预设（需求 5）：耳机开机/重连后自动套用指定模式，并可选「锁定」
//! 模式——用户在耳机上按键切走后自动改回来。
//!
//! 纯逻辑集中在这里（可单测），文件读写只做一次 JSON 往返。

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// 开机预设。字段全部 Option：未设置就不下发，避免误改用户当前状态。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Preset {
    /// 总开关：false 时任何字段都不生效。
    pub enabled: bool,
    /// 目标 ANC 档位（语义由该机型的 ANC 组表决定）。
    pub anc_level: Option<u8>,
    /// 目标音效档位（0 标准 / 1 古典 / 2 流行 / 3 摇滚）。
    pub eq_level: Option<u8>,
    /// 锁定 ANC：设备上被切走后自动改回 `anc_level`。
    pub lock_anc: bool,
    /// 目标 LDAC 档位（0 关闭 / 1 标准音质 / 2 最高音质），None = 不动。
    /// 需求「windows 要适配 LDAC 音质」：连上就把耳机侧档位恢复成用户选的那档，
    /// 避免每次重连掉回默认。系统侧能不能真走 LDAC 由 `audio::ldac_stack` 单独取证。
    pub ldac_mode: Option<u8>,
}

impl Preset {
    pub fn want_eq(&self) -> Option<u8> {
        if self.enabled {
            self.eq_level
        } else {
            None
        }
    }

    /// 预设里的 ANC 档位（需求 2：开机/重连后自动套用）。
    ///
    /// 档位语义由设备自报的 ANC 组表决定（`core::tables::anc_modes`），
    /// 所以这里只回「用户选的那个字节」，是否合法交给下发前那一步按组表校验。
    pub fn want_anc(&self) -> Option<u8> {
        if self.enabled {
            self.anc_level
        } else {
            None
        }
    }

    /// 预设里的 LDAC 档位。`0`（关闭）是合法值，不能和「未设置」混为一谈。
    pub fn want_ldac(&self) -> Option<u8> {
        if self.enabled {
            self.ldac_mode
        } else {
            None
        }
    }

    /// 当前档位是否需要被纠正回预设值。
    ///
    /// `current == None` 表示还没读到设备状态：不纠正，免得刚连上就发命令。
    pub fn needs_lock(&self, current_anc: Option<u8>) -> Option<u8> {
        if !self.enabled || !self.lock_anc {
            return None;
        }
        let want = self.anc_level?;
        match current_anc {
            Some(cur) if cur != want => Some(want),
            _ => None,
        }
    }

    /// 档位合法性：ANC 档位是组表下标（1..=7），EQ 是 EQ 组表下标（0..=7 是跨机型的并集上限）。
    pub fn validate(&self) -> Result<(), String> {
        if let Some(anc) = self.anc_level {
            if !(1..=7).contains(&anc) {
                return Err(format!("ANC 档位必须是 1-7，收到 {anc}"));
            }
        }
        if let Some(eq) = self.eq_level {
            // 档位上限按官方组表最大档位（组 2 是 0..=5）。具体这一台支持到几，
            // 下发前用 `core::tables::eq_presets(group)` 再校验一次——表里没有就不发。
            if eq > 7 {
                return Err(format!("音效档位必须是 0-7，收到 {eq}"));
            }
        }
        if let Some(ldac) = self.ldac_mode {
            if ldac > 2 {
                return Err(format!("LDAC 档位必须是 0-2（0 关闭 / 1 标准 / 2 最高），收到 {ldac}"));
            }
        }
        Ok(())
    }
}

fn preset_path(dir: &Path) -> PathBuf {
    dir.join("preset.json")
}

/// 读预设；文件不存在或损坏都退回默认值（不阻塞启动）。
pub fn load(dir: &Path) -> Preset {
    let Ok(text) = std::fs::read_to_string(preset_path(dir)) else {
        return Preset::default();
    };
    serde_json::from_str(&text).unwrap_or_default()
}

pub fn save(dir: &Path, p: &Preset) -> Result<(), String> {
    p.validate()?;
    std::fs::create_dir_all(dir).map_err(|e| format!("创建配置目录失败：{e}"))?;
    let text = serde_json::to_string_pretty(p).map_err(|e| format!("序列化预设失败：{e}"))?;
    std::fs::write(preset_path(dir), text).map_err(|e| format!("写入预设失败：{e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_preset_wants_nothing() {
        let p = Preset {
            enabled: false,
            anc_level: Some(2),
            eq_level: Some(1),
            lock_anc: true,
            ldac_mode: None,
        };
        assert_eq!(p.needs_lock(Some(1)), None);
        assert_eq!(p.want_eq(), None);
        assert_eq!(p.needs_lock(Some(1)), None);
    }

    #[test]
    fn lock_only_fires_on_mismatch() {
        let p = Preset {
            enabled: true,
            anc_level: Some(2),
            eq_level: None,
            lock_anc: true,
            ldac_mode: None,
        };
        assert_eq!(p.needs_lock(Some(2)), None, "已经是目标档位不该重发");
        assert_eq!(p.needs_lock(Some(3)), Some(2), "被切走要改回来");
        assert_eq!(p.needs_lock(None), None, "还没读到状态就发命令会打架");
    }

    #[test]
    fn lock_requires_switch() {
        let p = Preset {
            enabled: true,
            anc_level: Some(2),
            eq_level: None,
            lock_anc: false,
            ldac_mode: None,
        };
        assert_eq!(p.needs_lock(Some(3)), None);
    }

    #[test]
    fn validate_rejects_out_of_range() {
        assert!(Preset { enabled: true, anc_level: Some(0), ..Default::default() }
            .validate()
            .is_err());
        assert!(Preset { enabled: true, anc_level: Some(8), ..Default::default() }
            .validate()
            .is_err());
        // 4 在跨机型并集里合法（组 2 有 0..=5），所以这里测并集上限之外的值；
        // 具体某台耳机支持到几由 `set_eq_level` 用 `tables::eq_name(group, level)` 再挡一次。
        assert!(Preset { enabled: true, eq_level: Some(8), ..Default::default() }
            .validate()
            .is_err());
        assert!(Preset {
            enabled: true,
            anc_level: Some(7),
            eq_level: Some(3),
            lock_anc: true,
            ldac_mode: None,
        }
        .validate()
        .is_ok());
    }

    #[test]
    fn save_then_load_roundtrip() {
        let dir = std::env::temp_dir().join("edifier-connect-next-preset-test");
        let _ = std::fs::remove_dir_all(&dir);
        let p = Preset {
            enabled: true,
            anc_level: Some(2),
            eq_level: Some(1),
            lock_anc: true,
            ldac_mode: None,
        };
        save(&dir, &p).expect("写入预设");
        assert_eq!(load(&dir), p);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn load_missing_file_is_default() {
        let dir = std::env::temp_dir().join("edifier-connect-next-preset-absent");
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(load(&dir), Preset::default());
    }
}

