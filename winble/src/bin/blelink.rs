//! 只读诊断：有线（USB 音频）状态下耳机还能不能被 BLE 找到并读到 GATT。
//! 用途：用户反馈「EDC-Lite 时代插着线也能控制」，说明控制通道可能走 BLE 而非经典 SPP。
//! 本程序先扫广播（不过滤），再试 FromBluetoothAddressAsync，最后按需连 GATT 读 0xD8。

#[tokio::main]
async fn main() {
    let mac = std::env::args()
        .nth(1)
        .and_then(|s| winble::parse_mac(&s))
        .unwrap_or(0xCC_14_BC_1E_96_0E);
    println!("目标 MAC：{}", winble::format_mac(mac));

    println!("--- 1) 扫 BLE 广播 8 秒（不过滤，打印全部）");
    let adv = winble::watch_advertisements(8000).await;
    println!("[ADV] 共 {} 条", adv.len());
    for a in &adv {
        println!(
            "  {} {:?} rssi={} mfr={:?}",
            winble::format_mac(a.mac),
            a.name,
            a.rssi,
            a.mfr.iter().map(|(id, d)| (*id, d.len())).collect::<Vec<_>>()
        );
    }
    let hit = adv.iter().any(|a| a.mac == mac);
    println!("[ADV] 包含目标：{hit}");

    println!("--- 2) FromBluetoothAddressAsync（不依赖广播）");
    match winble::rfcomm::ble_probe(mac).await {
        Ok(s) => println!("[BLE] {s}"),
        Err(e) => println!("[BLE] 失败：{e}"),
    }

    // 3) 用「广播里的地址」直接连 GATT：有线状态下广播地址与经典 MAC 不同
    //    （实测经典 CC:14:BC:1E:96:0E vs 广播 CC:14:B0:1E:96:0E），所以必须用广播地址。
    let Some(adv_target) = adv.iter().find(|a| a.name.contains("EDIFIER") || a.mac == mac) else {
        println!("--- 3) 广播里没有漫步者设备，跳过 GATT");
        return;
    };
    println!(
        "--- 3) 连 GATT：{} (广播名 {:?})",
        winble::format_mac(adv_target.mac),
        adv_target.name
    );
    let service = uuid::Uuid::parse_str("48097901-1a48-11e9-ab14-d663bd873d93").unwrap();
    let read = uuid::Uuid::parse_str("48090001-1a48-11e9-ab14-d663bd873d93").unwrap();
    let write = uuid::Uuid::parse_str("48090002-1a48-11e9-ab14-d663bd873d93").unwrap();
    match winble::Link::connect(adv_target.mac, service, read, write).await {
        Ok(link) => {
            println!("[GATT] 已连上，发送 0xD8（能力位）");
            // V1 方言：AA 01 D8 21 9C
            if let Err(e) = link.send(&[0xAA, 0x01, 0xD8, 0x21, 0x9C]).await {
                println!("[GATT] 写失败：{e}");
            }
            tokio::time::sleep(std::time::Duration::from_millis(2000)).await;
            for chunk in link.drain() {
                println!("[GATT] 收 {} 字节：{}", chunk.len(), hex(&chunk));
            }
            println!("[GATT] 结束");
        }
        Err(e) => println!("[GATT] 连接失败：{e}"),
    }
}

fn hex(data: &[u8]) -> String {
    data.iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(" ")
}
