//! EDIFIER 蓝牙耳机协议核心。
//!
//! 这个 crate 不碰蓝牙栈、不碰 UI：只有帧编解码、操作码表、产品库查询。
//! Windows（Tauri）与 Android（Tauri + 平台 BLE）共用同一份，协议逻辑只写一次。
//!
//! 全部依据来自 EDIFIER Connect 8.5.3 的静态逆向，证据见
//! `docs/PROTOCOL_SOURCE_8.5.3.md` 与 `docs/PROTOCOL_PAYLOADS_8.5.3.md`。

pub mod commands;
pub mod link;
pub mod session;
pub mod frame;
pub mod opcodes;
pub mod product;
pub mod tables;
pub mod version;

pub use commands::{Capabilities, Command, DeviceState};
pub use link::{Link, LinkError, MockLink};
pub use session::{Session, Snapshot, Update};
pub use frame::{Dialect, Frame, FrameAssembler, FrameError};
pub use product::{Gatt, Product, ProductDb, EDIFIER_MANUFACTURER_ID};

/// 从广播厂商数据里读出协商参数。
///
/// 依据 `BLEManager.java:1046-1058`：厂商 ID 为 Edifier 时
/// `ble_version = data[len-2]`、`encryption = data[len-1]`，且 MAC 是前 6 字节；
/// 否则兜底 `(1, 0)`。返回 `(mac_hex_upper, dialect, encryption)`。
pub fn parse_advertisement(manufacturer_id: u16, data: &[u8]) -> (Option<String>, Dialect, u8) {
    let mac = if data.len() >= 6 {
        Some(
            data[..6]
                .iter()
                .map(|b| format!("{b:02X}"))
                .collect::<String>(),
        )
    } else {
        None
    };
    if manufacturer_id != EDIFIER_MANUFACTURER_ID || data.len() < 2 {
        return (mac, Dialect::V1, 0);
    }
    let ble_version = data[data.len() - 2];
    let encryption = data[data.len() - 1];
    (mac, Dialect::from_ble_version(ble_version), encryption)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edifier_advertisement_yields_negotiated_values() {
        // 6 字节 MAC + 若干中间字节 + bleVersion + encryption
        let data = [0xCC, 0x14, 0xBC, 0x1E, 0x96, 0x0E, 0x00, 0x01, 0x00];
        let (mac, dialect, encryption) = parse_advertisement(EDIFIER_MANUFACTURER_ID, &data);
        assert_eq!(mac.as_deref(), Some("CC14BC1E960E"));
        assert_eq!(dialect, Dialect::V1);
        assert_eq!(encryption, 0x00);
    }

    #[test]
    fn v2_dialect_and_xor_come_from_last_two_bytes() {
        let data = [1, 2, 3, 4, 5, 6, 0x02, 0x10];
        let (_, dialect, encryption) = parse_advertisement(EDIFIER_MANUFACTURER_ID, &data);
        assert_eq!(dialect, Dialect::V2);
        assert_eq!(encryption, 16);
    }

    #[test]
    fn foreign_manufacturer_falls_back_to_v1_plaintext() {
        let data = [1, 2, 3, 4, 5, 6, 0x02, 0x10];
        let (_, dialect, encryption) = parse_advertisement(0x004C, &data);
        assert_eq!(dialect, Dialect::V1);
        assert_eq!(encryption, 0);
    }
}

