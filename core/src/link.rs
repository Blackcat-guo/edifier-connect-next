//! 链路抽象：只负责「把字节发出去」「把字节收进来」。
//!
//! 刻意**不绑定异步运行时**：Windows（btleplug，tokio）与 Android（Tauri + 平台 GATT）
//! 的线程模型不同，两者都能实现这个同步 trait：平台侧在自己的回调/线程里调用
//! [`Link::send`] 与 [`Link::incoming`]，本 crate 只做协议。

/// 链路错误。文案中文，直接可以露给用户（项目约定）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkError {
    /// 物理链路已断开。
    Disconnected,
    /// 写入被平台拒绝（特征只读、MTU 不足、GATT 忙等）。
    WriteFailed(String),
    /// 该链路不支持本次操作（例如未实现通知订阅）。
    Unsupported(&'static str),
}

impl core::fmt::Display for LinkError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            LinkError::Disconnected => write!(f, "蓝牙连接已断开"),
            LinkError::WriteFailed(why) => write!(f, "写入失败：{why}"),
            LinkError::Unsupported(what) => write!(f, "当前连接不支持该操作：{what}"),
        }
    }
}

impl std::error::Error for LinkError {}

/// 一条可写可收的 BLE 链路。
pub trait Link {
    /// 发送一整帧（已含帧头与校验）。
    fn send(&mut self, frame: &[u8]) -> Result<(), LinkError>;

    /// 非阻塞地取下一段收到的字节（可能是半帧，交给 `FrameAssembler` 重组）。
    /// 返回 `None` 表示暂时没有数据。
    fn incoming(&mut self) -> Option<Vec<u8>>;

    /// 链路当前是否仍然连着。
    fn is_connected(&self) -> bool;
}

/// 内存链路，用于单测与「无硬件演示」。记录所有写出的帧，并按预置队列返回收到的字节。
#[derive(Debug, Default)]
pub struct MockLink {
    pub written: Vec<Vec<u8>>,
    rx: std::collections::VecDeque<Vec<u8>>,
    connected: bool,
}

impl MockLink {
    pub fn new(connected: bool) -> Self {
        Self {
            written: Vec::new(),
            rx: std::collections::VecDeque::new(),
            connected,
        }
    }

    /// 排队一段「设备将发来」的字节。
    pub fn push_rx(&mut self, bytes: impl Into<Vec<u8>>) {
        self.rx.push_back(bytes.into());
    }
}

impl Link for MockLink {
    fn send(&mut self, frame: &[u8]) -> Result<(), LinkError> {
        if !self.connected {
            return Err(LinkError::Disconnected);
        }
        self.written.push(frame.to_vec());
        Ok(())
    }

    fn incoming(&mut self) -> Option<Vec<u8>> {
        self.rx.pop_front()
    }

    fn is_connected(&self) -> bool {
        self.connected
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mock_link_records_writes_and_drains_rx() {
        let mut link = MockLink::new(true);
        link.push_rx(vec![0xBB, 0x00]);
        link.send(&[0xAA, 0x02, 0xCC, 0x11, 0x22]).unwrap();
        assert_eq!(link.written.len(), 1);
        assert_eq!(link.incoming(), Some(vec![0xBB, 0x00]));
        assert_eq!(link.incoming(), None);
    }

    #[test]
    fn disconnected_link_refuses_writes_with_chinese_message() {
        let mut link = MockLink::new(false);
        let err = link.send(&[0xAA]).unwrap_err();
        assert_eq!(err, LinkError::Disconnected);
        assert_eq!(err.to_string(), "蓝牙连接已断开");
    }
}
