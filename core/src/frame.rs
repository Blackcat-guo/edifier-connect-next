//! EDIFIER 帧编解码。
//!
//! 依据：EDIFIER Connect 8.5.3 静态逆向（jadx 反编译 Java 源码）。
//!
//! - 组装：`CommandBean.java:178-195`
//! - 校验与 XOR：`CommandManager.java:1500-1544`
//! - v1 校验种子：`AudiophileProtocolBridge.java:45`（`V1_CRC_BASE = 8217 = 0x2019`），
//!   校验侧 `AudiophileProtocolBridge.java:909`
//!
//! 两种方言由**广播厂商数据**决定（`BLEManager.java:1088-1089`）：
//! `ble_version = manufacturerData[n-2]`、`encryption = manufacturerData[n-1]`；
//! 厂商 ID 不是 Edifier(0x07E0) 时兜底 `ble_version = 1`、`encryption = 0`
//! （`BLEManager.java:1053-1057`）。

/// v1 校验种子。`AudiophileProtocolBridge.V1_CRC_BASE`。
pub const V1_CRC_SEED: u16 = 0x2019;

/// 帧头（发送方向）。`ECCommand.java:671` `SendHeader = 170`。
pub const HEADER_TX: u8 = 0xAA;
/// 设备→主机的「命令响应」帧头。依据 `CommandManager` 收帧分支与
/// `docs/PROTOCOL_SOURCE_8.5.3.md`（RX 侧两个帧头）。
pub const HEADER_RX_RESPONSE: u8 = 0xBB;
/// 设备→主机的「写确认 / 异步通知」帧头。
pub const HEADER_RX_NOTIFY: u8 = 0xCC;

/// 收帧时可接受的帧头集合（发送只允许 `HEADER_TX`）。
pub fn is_rx_header(b: u8) -> bool {
    matches!(b, HEADER_RX_RESPONSE | HEADER_RX_NOTIFY)
}

/// `EncryptionCode.Encryption10` 的 key 位与 XOR 值（`EncryptionCode` 枚举）。
const ENCRYPTION10_KEY: u8 = 16;
const ENCRYPTION10_XOR: u8 = 0xA5;

/// 线上方言。数值即广播里读出的 `bleVersion`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dialect {
    /// `bleVersion <= 1`：`AA len opcode payload crcHi crcLo`，16 位校验带种子。
    V1,
    /// `bleVersion >= 2`：`AA appCode opcode lenHi lenLo payload crcLo`，1 字节校验无种子。
    V2,
}

impl Dialect {
    /// 从广播厂商数据的两字节协商值构造。
    pub fn from_ble_version(ble_version: u8) -> Self {
        if ble_version <= 1 {
            Dialect::V1
        } else {
            Dialect::V2
        }
    }
}

/// 已解码的一帧。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub header: u8,
    /// 仅 v2 有值；v1 恒为 `None`。
    pub app_code: Option<u8>,
    pub opcode: u8,
    pub payload: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrameError {
    /// 缓冲不足，调用方应继续等后续通知。
    Incomplete,
    /// 帧头不是 `0xAA`；调用方应按 1 字节步进丢弃后重试。
    BadHeader(u8),
    /// 校验不匹配。帧字节已被丢弃。
    ChecksumMismatch { expected: u16, actual: u16 },
    /// 声明的长度与实际缓冲不符（或越界）。
    BadLength { declared: usize, available: usize },
}

/// 把 payload 按 `EncryptionCode` 规则做 XOR（加解密同一个函数，XOR 自反）。
fn xor_payload(payload: &[u8], encryption: u8) -> Vec<u8> {
    if encryption != ENCRYPTION10_KEY {
        return payload.to_vec();
    }
    payload.iter().map(|b| b ^ ENCRYPTION10_XOR).collect()
}

/// 计算 v1 校验：`(0x2019 + 逐字节无符号累加) & 0xFFFF`，累加范围**含帧头与长度与 opcode
/// 与 payload**（`CommandManager.addCRC` 对传入的整个数组求和，调用方传入的正是完整前缀）。
pub fn v1_checksum(bytes: &[u8]) -> u16 {
    let sum = bytes.iter().fold(u32::from(V1_CRC_SEED), |acc, b| acc + u32::from(*b));
    (sum & 0xFFFF) as u16
}

/// 计算 v2 校验：逐字节无符号累加后取低 8 位，**无种子**。
pub fn v2_checksum(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0u8, |acc, b| acc.wrapping_add(*b))
}

/// 组装一帧。
///
/// `app_code` 仅在 v2 生效；v1 会忽略它。`encryption` 取广播里的协商值。
pub fn encode(dialect: Dialect, app_code: u8, opcode: u8, payload: &[u8], encryption: u8) -> Vec<u8> {
    let mut out = Vec::with_capacity(payload.len() + 6);
    match dialect {
        Dialect::V1 => {
            // 长度字段 = opcode(1) + payload.len()。`CommandBean.java:188` `bArr.length + 1`。
            let len = payload.len() + 1;
            out.push(HEADER_TX);
            out.push(len as u8);
            out.push(opcode);
            out.extend_from_slice(payload);
            let crc = v1_checksum(&out);
            out.push((crc >> 8) as u8);
            out.push((crc & 0xFF) as u8);
        }
        Dialect::V2 => {
            // 长度字段 = payload.len()，不含 appCode/opcode。`CommandBean.java:192-194`。
            let len = payload.len();
            out.push(HEADER_TX);
            out.push(app_code);
            out.push(opcode);
            out.push(((len >> 8) & 0xFF) as u8);
            out.push((len & 0xFF) as u8);
            out.extend_from_slice(&xor_payload(payload, encryption));
            let crc = v2_checksum(&out);
            out.push(crc);
        }
    }
    out
}

/// 尝试从缓冲区头部解出一帧，返回 `(帧, 消耗字节数)`。
///
/// 语义与 `FrameAssembler` 一致：`Incomplete` 表示还要更多数据；`BadHeader` 表示
/// 调用方应丢 1 字节重试；`ChecksumMismatch` 表示该帧已被丢弃，调用方应继续 drain。
pub fn decode(buf: &[u8], dialect: Dialect, encryption: u8) -> Result<(Frame, usize), FrameError> {
    if buf.is_empty() {
        return Err(FrameError::Incomplete);
    }
    if !matches!(
        buf[0],
        HEADER_TX | HEADER_RX_RESPONSE | HEADER_RX_NOTIFY
    ) {
        return Err(FrameError::BadHeader(buf[0]));
    }
    match dialect {
        Dialect::V1 => decode_v1(buf, encryption),
        Dialect::V2 => decode_v2(buf, encryption),
    }
}

fn decode_v1(buf: &[u8], encryption: u8) -> Result<(Frame, usize), FrameError> {
    if buf.len() < 2 {
        return Err(FrameError::Incomplete);
    }
    // 长度字段 = opcode + payload，故整帧 = 2(头+长度) + len + 2(校验)。
    let declared = usize::from(buf[1]);
    let total = declared + 4;
    if buf.len() < total {
        return Err(FrameError::Incomplete);
    }
    let body = &buf[..total - 2];
    let actual = (u16::from(buf[total - 2]) << 8) | u16::from(buf[total - 1]);
    let expected = v1_checksum(body);
    if actual != expected {
        return Err(FrameError::ChecksumMismatch { expected, actual });
    }
    let payload_start = 3;
    let payload_end = total - 2;
    let payload = if payload_end > payload_start {
        xor_payload(&buf[payload_start..payload_end], encryption)
    } else {
        Vec::new()
    };
    Ok((
        Frame {
            header: buf[0],
            app_code: None,
            opcode: buf[2],
            payload,
        },
        total,
    ))
}

fn decode_v2(buf: &[u8], encryption: u8) -> Result<(Frame, usize), FrameError> {
    if buf.len() < 5 {
        return Err(FrameError::Incomplete);
    }
    // 解析侧把长度再 `& 255`（`CommandBean.java:40`），即 v2 只支持长度 < 256 的载荷。
    let declared = (((u16::from(buf[3]) << 8) + u16::from(buf[4])) & 0xFF) as usize;
    let total = 5 + declared + 1;
    if buf.len() < total {
        return Err(FrameError::Incomplete);
    }
    let body = &buf[..total - 1];
    let actual = u16::from(buf[total - 1]);
    let expected = u16::from(v2_checksum(body));
    if actual != expected {
        return Err(FrameError::ChecksumMismatch { expected, actual });
    }
    let payload_end = total - 1;
    let payload = if payload_end > 5 {
        xor_payload(&buf[5..payload_end], encryption)
    } else {
        Vec::new()
    };
    Ok((
        Frame {
            header: buf[0],
            app_code: Some(buf[1]),
            opcode: buf[2],
            payload,
        },
        total,
    ))
}

/// 流式重组器：把碎片化的 BLE 通知拼成完整帧。
///
/// 与 `CommandManager` 的接收逻辑对应（长度自洽校验见 `CommandManager.java:970,973`）。
#[derive(Debug, Default)]
pub struct FrameAssembler {
    buf: Vec<u8>,
}

impl FrameAssembler {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, chunk: &[u8]) {
        self.buf.extend_from_slice(chunk);
    }

    pub fn is_empty(&self) -> bool {
        self.buf.is_empty()
    }

    /// 取下一帧。返回 `Ok(None)` 表示缓冲不足（保持不动）。
    pub fn try_next(&mut self, dialect: Dialect, encryption: u8) -> Result<Option<Frame>, FrameError> {
        loop {
            if self.buf.is_empty() {
                return Ok(None);
            }
            match decode(&self.buf, dialect, encryption) {
                Ok((frame, used)) => {
                    self.buf.drain(..used);
                    return Ok(Some(frame));
                }
                Err(FrameError::Incomplete) => return Ok(None),
                Err(FrameError::BadHeader(_)) => {
                    // 非法帧头按 1 字节步进丢弃，避免缓冲被永久污染。
                    self.buf.remove(0);
                }
                Err(FrameError::ChecksumMismatch { .. }) => {
                    // 校验失败：丢掉帧头这一字节后继续 drain，行为与上层期望一致。
                    self.buf.remove(0);
                }
                Err(e @ FrameError::BadLength { .. }) => return Err(e),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v1_checksum_matches_known_capture() {
        // 已知抓包：ANC 设为「降噪」→ `AA 02 C1 01` + 校验。
        // 手算：0x2019 + 0xAA + 0x02 + 0xC1 + 0x01 = 0x2187。
        let frame = encode(Dialect::V1, 0, crate::opcodes::ANC_SET, &[0x01], 0);
        assert_eq!(frame, vec![0xAA, 0x02, 0xC1, 0x01, 0x21, 0x87]);
        assert_eq!(v1_checksum(&[0xAA, 0x02, 0xC1, 0x01]), 0x2187);
    }

    #[test]
    fn v1_roundtrip_keeps_payload() {
        let payload = [0x02, 0x03, 0x04];
        let bytes = encode(Dialect::V1, 0, crate::opcodes::EQ_SET, &payload, 0);
        let (frame, used) = decode(&bytes, Dialect::V1, 0).expect("decode");
        assert_eq!(used, bytes.len());
        assert_eq!(frame.opcode, crate::opcodes::EQ_SET);
        assert_eq!(frame.payload, payload);
        assert_eq!(frame.app_code, None);
    }

    #[test]
    fn v2_layout_and_single_byte_crc() {
        // AA | appCode | opcode | lenHi | lenLo | payload | crcLo
        let bytes = encode(Dialect::V2, 236, 0xC1, &[0x02], 0);
        assert_eq!(&bytes[..5], &[0xAA, 0xEC, 0xC1, 0x00, 0x01]);
        // 累加 0xAA+0xEC+0xC1+0x00+0x01+0x02 = 0x25A → 低 8 位 0x5A
        assert_eq!(*bytes.last().unwrap(), 0x5A);
    }

    #[test]
    fn v2_xor_applied_only_when_encryption_is_16() {
        let plain = encode(Dialect::V2, 236, 0xC1, &[0x02, 0x03], 0);
        let masked = encode(Dialect::V2, 236, 0xC1, &[0x02, 0x03], 16);
        assert_eq!(plain[5], 0x02);
        assert_eq!(masked[5], 0x02 ^ 0xA5);
        // 解密后应还原
        let (frame, _) = decode(&masked, Dialect::V2, 16).expect("decode");
        assert_eq!(frame.payload, vec![0x02, 0x03]);
    }

    #[test]
    fn bad_header_is_reported_so_stream_can_resync() {
        // 0xBB/0xCC 是合法 RX 帧头，不能再当垃圾字节；真正的非法头用 0x00。
        let err = decode(&[0x00, 0x02, 0xC1], Dialect::V1, 0).unwrap_err();
        assert_eq!(err, FrameError::BadHeader(0x00));
    }

    #[test]
    fn checksum_mismatch_is_detected() {
        let mut bytes = encode(Dialect::V1, 0, crate::opcodes::ANC_SET, &[0x01], 0);
        let last = bytes.len() - 1;
        bytes[last] ^= 0xFF;
        match decode(&bytes, Dialect::V1, 0) {
            Err(FrameError::ChecksumMismatch { .. }) => {}
            other => panic!("expected checksum mismatch, got {other:?}"),
        }
    }

    #[test]
    fn assembler_joins_fragmented_notifications() {
        let bytes = encode(Dialect::V1, 0, crate::opcodes::BATTERY_QUERY, &[0x64], 0);
        let mut asm = FrameAssembler::new();
        // 逐字节喂入，模拟 MTU=1 的极端分片。
        for (i, b) in bytes.iter().enumerate() {
            asm.push(&[*b]);
            let got = asm.try_next(Dialect::V1, 0).expect("no error");
            if i + 1 < bytes.len() {
                assert!(got.is_none(), "不应在帧未完时产出");
            } else {
                let frame = got.expect("完整帧");
                assert_eq!(frame.opcode, crate::opcodes::BATTERY_QUERY);
                assert_eq!(frame.payload, vec![0x64]);
            }
        }
        assert!(asm.is_empty());
    }

    #[test]
    fn assembler_skips_leading_garbage() {
        let bytes = encode(Dialect::V1, 0, crate::opcodes::ANC_QUERY, &[], 0);
        let mut asm = FrameAssembler::new();
        asm.push(&[0x11, 0x22]); // 噪声
        asm.push(&bytes);
        let frame = asm.try_next(Dialect::V1, 0).expect("no error").expect("帧");
        assert_eq!(frame.opcode, crate::opcodes::ANC_QUERY);
        assert!(asm.is_empty());
    }

    #[test]
    fn dialect_selection_follows_advertised_version() {
        assert_eq!(Dialect::from_ble_version(0), Dialect::V1);
        assert_eq!(Dialect::from_ble_version(1), Dialect::V1);
        assert_eq!(Dialect::from_ble_version(2), Dialect::V2);
        assert_eq!(Dialect::from_ble_version(255), Dialect::V2);
    }
    /// RX 帧头（0xBB/0xCC）必须能解出来：早期实现只认 0xAA，导致「设备应答被当成
    /// 垃圾字节丢弃」——症状就是连上了但电量/ANC 永远读不到。
    #[test]
    fn rx_headers_are_accepted_and_preserved() {
        for header in [crate::frame::HEADER_RX_RESPONSE, crate::frame::HEADER_RX_NOTIFY] {
            let mut body = vec![header, 0x02, crate::opcodes::BATTERY_QUERY, 0x56];
            let csum = v1_checksum(&body);
            body.push((csum >> 8) as u8);
            body.push((csum & 0xFF) as u8);
            let (frame, used) = decode(&body, Dialect::V1, 0).expect("RX 帧必须能解");
            assert_eq!(used, body.len());
            assert_eq!(frame.header, header);
            assert_eq!(frame.payload, vec![0x56]);
        }
        assert!(is_rx_header(HEADER_RX_RESPONSE));
        assert!(!is_rx_header(HEADER_TX));
    }

    // ───────────── 帧头差异 / 篡改敏感 / 分片（本轮补充） ─────────────

    #[test]
    fn v2_header_puts_appcode_where_v1_puts_length() {
        // 防住：把 v2 当成「v1 多一字节」来解析——v1 的 [1] 是长度，v2 的 [1] 是 appCode；
        // 混用会把带 appCode 的命令读成超长帧，卡死后续整条消息流。
        let v1 = encode(Dialect::V1, 0xEC, crate::opcodes::ANC_SET, &[0x01], 0);
        let v2 = encode(Dialect::V2, 0xEC, crate::opcodes::ANC_SET, &[0x01], 0);
        // 真机抓包已知值：AA 02 C1 01 21 87。
        assert_eq!(v1, vec![0xAA, 0x02, 0xC1, 0x01, 0x21, 0x87]);
        assert_eq!(v1[1], 0x02, "v1 的 [1] 是「opcode + payload」长度");
        assert_eq!(v2[1], 0xEC, "v2 的 [1] 是 appCode；v1 传 0xEC 会被忽略");
        assert_eq!(v2[2], v1[2], "操作码在两方言里同位");
        assert_eq!(&v2[3..5], &[0x00, 0x01], "v2 用 2 字节大端长度承载 payload 长度");
        assert_eq!(v2[5], v1[3], "载荷起点分别为 v2 第 6 字节、v1 第 4 字节");
        assert_eq!(v2.len(), v1.len() + 1, "v2 = +appCode +1 字节长度 -1 字节校验");
        assert_eq!(
            *v2.last().expect("非空"),
            v2_checksum(&v2[..v2.len() - 1]),
            "v2 末尾是单字节、无种子累加校验"
        );
    }

    #[test]
    fn one_byte_tamper_breaks_checksum_in_both_dialects() {
        // 防住：校验只覆盖帧头/长度而漏掉载荷或操作码——那样篡改一个字节仍能通过，
        // 坏数据会被当作真回包写进快照（例如把电量 0x5D 翻成 0xDD）。
        let v1 = encode(Dialect::V1, 0, crate::opcodes::BATTERY_QUERY, &[0x5D, 0x00], 0);
        let v2 = encode(Dialect::V2, 0xEC, crate::opcodes::BATTERY_QUERY, &[0x5D, 0x00], 0);

        // v1：改载荷首字节（[3]）
        let mut bad = v1.clone();
        bad[3] ^= 0x01;
        match decode(&bad, Dialect::V1, 0) {
            Err(FrameError::ChecksumMismatch { expected, actual }) => assert_ne!(expected, actual),
            other => panic!("v1 载荷被篡改必须校验失败，实际 {other:?}"),
        }

        // v1：改操作码字节（[2]）
        let mut bad = v1.clone();
        bad[2] ^= 0x01;
        assert!(
            matches!(decode(&bad, Dialect::V1, 0), Err(FrameError::ChecksumMismatch { .. })),
            "v1 操作码被篡改必须校验失败"
        );

        // v2：改载荷首字节（[5]）
        let mut bad = v2.clone();
        bad[5] ^= 0x01;
        match decode(&bad, Dialect::V2, 0) {
            Err(FrameError::ChecksumMismatch { expected, actual }) => assert_ne!(expected, actual),
            other => panic!("v2 载荷被篡改必须校验失败，实际 {other:?}"),
        }

        // 反向对照：未篡改的同一帧必须能过，证明上面的失败不是编码本身坏了。
        assert!(decode(&v1, Dialect::V1, 0).is_ok());
        assert!(decode(&v2, Dialect::V2, 0).is_ok());
    }

    #[test]
    fn assembler_joins_two_half_notifications_into_one_frame() {
        // 防住：按 MTU 切成两条通知时把前半包当「不完整就丢弃」直接扔掉——症状是长回包
        // （21 字节能力位）永远读不到，能力位一直为空。
        let bytes = encode(
            Dialect::V1,
            0,
            crate::opcodes::DEVICE_FUNCTION_QUERY,
            &[0x0D, 0x01, 0x01],
            0,
        );
        let (head, tail) = bytes.split_at(3);
        let mut asm = FrameAssembler::new();
        asm.push(head);
        assert!(
            asm.try_next(Dialect::V1, 0).expect("半包不应报错").is_none(),
            "半包时不得产出帧"
        );
        assert!(!asm.is_empty(), "半包必须留在缓冲里等后半段");
        asm.push(tail);
        let frame = asm
            .try_next(Dialect::V1, 0)
            .expect("完整后应能解")
            .expect("应有帧");
        assert_eq!(frame.opcode, crate::opcodes::DEVICE_FUNCTION_QUERY);
        assert_eq!(frame.payload, vec![0x0D, 0x01, 0x01]);
        assert!(asm.is_empty());
    }

    #[test]
    fn assembler_drains_two_frames_from_one_notification() {
        // 防住：一条通知里塞两条短回包时只解第一条、把第二条留到下一次（表现为状态更新
        // 晚一拍，或因缓冲不清而永久错位）。
        let a = encode(Dialect::V1, 0, crate::opcodes::BATTERY_QUERY, &[86], 0);
        let b = encode(Dialect::V1, 0, crate::opcodes::EQ_QUERY, &[2], 0);
        let mut asm = FrameAssembler::new();
        asm.push(&[a, b].concat());
        let first = asm.try_next(Dialect::V1, 0).expect("no error").expect("第一帧");
        assert_eq!(first.opcode, crate::opcodes::BATTERY_QUERY);
        let second = asm.try_next(Dialect::V1, 0).expect("no error").expect("第二帧");
        assert_eq!(second.opcode, crate::opcodes::EQ_QUERY);
        assert!(asm.try_next(Dialect::V1, 0).expect("no error").is_none());
        assert!(asm.is_empty());
    }
}
