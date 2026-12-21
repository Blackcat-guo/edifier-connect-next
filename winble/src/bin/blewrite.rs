//! 真机写入实验：BLE GATT 直发 ANC / EQ 设置帧，打印回包。
//!
//! 用法：`cargo run -q -p winble --bin blewrite -- C1:02 C4:02`
//! 每个参数是 `OPCODE:PAYLOAD`（都按十六进制，PAYLOAD 可空）。
//!
//! 为什么要它：应用里的 `set_anc_level` 报了成功但状态没变，需要把「帧到底发出去没有、
//! 设备到底回没回」跟应用的封包逻辑分开验证。

use std::time::Duration;

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        println!("用法：blewrite OPCODE:PAYLOAD ...（例 C1:02 C4:02）");
        return;
    }

    // 先扫广播找漫步者（广播地址可能与经典 MAC 不同，这里不预设）。
    let scan_ms: u64 = std::env::var("SCAN_MS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(6000);
    let advs = winble::watch_advertisements(scan_ms).await;
    let Some(adv) = advs
        .iter()
        .find(|a| a.name.to_uppercase().contains("EDIFIER"))
    else {
        println!("广播里没有漫步者设备（扫了 {scan_ms} ms，共 {} 条）", advs.len());
        return;
    };
    println!("目标：{} ({})", winble::format_mac(adv.mac), adv.name);

    let link = match winble::Link::connect_edifier(adv.mac).await {
        Ok(l) => l,
        Err(e) => {
            println!("[FAIL] 建链失败：{e}");
            return;
        }
    };
    println!("[OK] 已连上 GATT");

    for spec in args {
        let (op_hex, payload_hex) = spec.split_once(':').unwrap_or((spec.as_str(), ""));
        let opcode = u8::from_str_radix(op_hex, 16).expect("opcode 十六进制");
        let payload: Vec<u8> = (0..payload_hex.len() / 2)
            .map(|i| u8::from_str_radix(&payload_hex[i * 2..i * 2 + 2], 16).expect("payload 十六进制"))
            .collect();
        let frame = winble::rfcomm::encode_v1(opcode, &payload);
        println!(
            "→ {:02X} 载荷 {} 帧 {}",
            opcode,
            payload_hex,
            frame.iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(" ")
        );
        if let Err(e) = link.send(&frame).await {
            println!("  写失败：{e}");
            continue;
        }
        tokio::time::sleep(Duration::from_millis(2500)).await;
        let mut acc = Vec::new();
        for chunk in link.drain() {
            acc.extend_from_slice(&chunk);
        }
        if acc.is_empty() {
            println!("  ← 无回包");
        } else {
            println!(
                "  ← {} 字节：{}",
                acc.len(),
                acc.iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(" ")
            );
        }
    }
}
