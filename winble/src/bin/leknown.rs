//! 诊断：不依赖广播，直接按 LE 地址连 GATT。
//!
//! 背景：本机实测耳机插着 USB 线时，经典链路 `fConnected=0`、RFCOMM 报
//! `0x8007277C`；而它的 BLE 广播只在某些时刻出现。若 Windows 侧还缓存着这条
//! LE 链路，`BluetoothLEDevice.FromBluetoothAddressAsync` 就能直接连上，
//! 不需要先扫到广播。
//!
//! 用法：`cargo run -q -p winble --bin leknown -- <MAC 空格或冒号分隔，可多个>`

use std::time::Duration;

#[tokio::main]
async fn main() {
    let mut targets: Vec<u64> = std::env::args()
        .skip(1)
        .filter_map(|s| winble::parse_mac(&s))
        .collect();
    if targets.is_empty() {
        // 默认两枚：经典 MAC 与其 BLE 广播 MAC（本机实测只差一个字节）。
        targets = vec![0xCC14BC1E960E, 0xCC14B01E960E];
    }
    for mac in targets {
        println!("=== {}", winble::format_mac(mac));
        match winble::Link::connect_edifier(mac).await {
            Ok(link) => {
                println!("[OK] 已连上 name={:?} connected={}", link.name(), link.is_connected());
                let frame = winble::rfcomm::encode_v1(0xD8, &[]);
                match link.send(&frame).await {
                    Ok(()) => {
                        tokio::time::sleep(Duration::from_millis(2000)).await;
                        let mut acc = Vec::new();
                        for chunk in link.drain() {
                            acc.extend_from_slice(&chunk);
                        }
                        if acc.is_empty() {
                            println!("[0xD8] 无回包");
                        } else {
                            println!(
                                "[0xD8] {} 字节：{}",
                                acc.len(),
                                acc.iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(" ")
                            );
                        }
                    }
                    Err(e) => println!("[0xD8] 写失败：{e}"),
                }
            }
            Err(e) => println!("[FAIL] {e}"),
        }
    }
}
