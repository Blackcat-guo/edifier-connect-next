//! 诊断：走「系统已登记的 LE 设备」建链，**不要求设备正在广播**。
//!
//! 这是 EDC-Lite（btleplug）当年在「耳机插着 USB 线」时仍能发命令的真实路径：
//! 按 `DeviceInformation` 枚举已配对设备 → `FromIdAsync` → GATT。
//!
//! 用法：`cargo run -q -p winble --bin paired`

use std::time::Duration;

#[tokio::main]
async fn main() {
    match winble::Link::list_paired_le_diag().await {
        Ok(list) => {
            println!("[LE-PAIRED] 共 {} 条", list.len());
            for (id, name) in &list {
                println!("  - {name} <{id}>");
            }
        }
        Err(e) => println!("[LE-PAIRED] 失败：{e}"),
    }

    // 经典 MAC 与广播 MAC 都试（本机实测两者差一个字节）。
    let candidates: Vec<u64> = std::env::args()
        .skip(1)
        .filter_map(|s| winble::parse_mac(&s))
        .collect();
    let candidates = if candidates.is_empty() {
        vec![0xCC14BC1E960E, 0xCC14B01E960E]
    } else {
        candidates
    };

    for mac in candidates {
        println!("=== 按已登记记录连 {}", winble::format_mac(mac));
        match winble::Link::connect_paired(mac).await {
            Ok(link) => {
                println!("[OK] name={:?} connected={}", link.name(), link.is_connected());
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
