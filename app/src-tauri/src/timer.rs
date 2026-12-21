//! 客户端倒计时关机（需求 6 的「软实现」）。
//!
//! 为什么不直接用设备的 `0xD1`：设备侧的定时关机单位**未确证**（命令文档 §7 标着
//! 「单位未确证」，`0xD1` 载荷是 2 字节大端，可能是分钟也可能是 5 分钟档），
//! 且本机实测 `0xD1` 没有回包可用来校验。与其猜单位，不如在客户端自己计时，
//! 到点发 `0xCE`（软关机，这条是真机验过有回包的）。
//!
//! 设备侧定时（`0xD1`）仍然保留在 `commands.rs::set_time_off`，两者语义不同：
//! 那个是「耳机自己关机」，这个是「到点让耳机关机」——UI 上也分开显示。

use std::time::{Duration, Instant};

/// 倒计时任务。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Countdown {
    pub deadline: Instant,
    pub minutes: u16,
}

/// 允许的分钟范围（1 分钟 ~ 12 小时，与 UI 输入上限一致）。
pub const MIN_MINUTES: u16 = 1;
pub const MAX_MINUTES: u16 = 720;

impl Countdown {
    /// 校验并创建；越界返回中文错误（项目约定：错误文案直接给用户看）。
    pub fn new(minutes: u16, now: Instant) -> Result<Self, String> {
        if !(MIN_MINUTES..=MAX_MINUTES).contains(&minutes) {
            return Err(format!("倒计时请填 {MIN_MINUTES}–{MAX_MINUTES} 分钟"));
        }
        Ok(Self {
            deadline: now + Duration::from_secs(u64::from(minutes) * 60),
            minutes,
        })
    }

    pub fn expired(&self, now: Instant) -> bool {
        now >= self.deadline
    }

    /// 剩余秒数（向上取整：剩 0.4s 显示 1s，不让界面先显示 00:00 再等一会儿才执行）。
    pub fn remaining_secs(&self, now: Instant) -> u32 {
        let left = self.deadline.saturating_duration_since(now);
        let secs = left.as_secs();
        if left.subsec_millis() > 0 {
            (secs + 1).min(u64::from(u32::MAX)) as u32
        } else {
            secs.min(u64::from(u32::MAX)) as u32
        }
    }

    /// `mm:ss` / `h:mm:ss` 文案。
    pub fn label(&self, now: Instant) -> String {
        let total = self.remaining_secs(now);
        let (h, m, s) = (total / 3600, (total % 3600) / 60, total % 60);
        if h > 0 {
            format!("{h}:{m:02}:{s:02}")
        } else {
            format!("{m:02}:{s:02}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_out_of_range() {
        let now = Instant::now();
        assert!(Countdown::new(0, now).is_err());
        assert!(Countdown::new(MAX_MINUTES + 1, now).is_err());
        assert!(Countdown::new(1, now).is_ok());
        assert!(Countdown::new(MAX_MINUTES, now).is_ok());
    }

    #[test]
    fn counts_down_and_expires() {
        let now = Instant::now();
        let c = Countdown::new(2, now).expect("2 分钟合法");
        assert_eq!(c.minutes, 2);
        assert_eq!(c.remaining_secs(now), 120);
        assert_eq!(c.label(now), "02:00");
        assert!(!c.expired(now));
        assert!(c.expired(now + Duration::from_secs(120)));
        assert_eq!(c.remaining_secs(now + Duration::from_secs(119)), 1);
        assert_eq!(c.label(now + Duration::from_secs(119)), "00:01");
    }

    #[test]
    fn rounds_up_partial_seconds() {
        let now = Instant::now();
        let c = Countdown::new(1, now).expect("1 分钟合法");
        // 剩 59.6s 时显示 60s，避免「显示 0 但还没执行」。
        let t = now + Duration::from_millis(400);
        assert_eq!(c.remaining_secs(t), 60);
    }

    #[test]
    fn label_shows_hours_when_needed() {
        let now = Instant::now();
        let c = Countdown::new(90, now).expect("90 分钟合法");
        assert_eq!(c.label(now), "1:30:00");
    }
}
