//! 链路诊断：`cargo run -q -p winble --bin link -- CC:14:BC:1E:96:0E`
//!
//! 目的：分清「插线时蓝牙到底还有没有链路」。分别看三条独立证据——
//! ① 经典蓝牙 `BluetoothDevice.ConnectionStatus`（ACL 链路是否活着）；
//! ② 自定义 SPP 服务的 selector 数量（服务记录有没有被发布）；
//! ③ BLE `BluetoothLEDevice` 能否拿到、以及自定义 GATT 服务在不在。
//! 三条各自独立，缺一条就说明不能靠那条通道控制。

#[cfg(windows)]
#[tokio::main]
async fn main() {
    let arg = std::env::args().nth(1).unwrap_or_else(|| "CC:14:BC:1E:96:0E".into());
    let Some(mac) = winble::parse_mac(&arg) else {
        eprintln!("MAC 解析失败：{arg}");
        return;
    };
    println!("MAC = {} (0x{mac:012X})", winble::format_mac(mac));

    // ① 经典蓝牙链路状态
    match winble::rfcomm::classic_status(mac).await {
        Ok(s) => println!("[CLASSIC] {s}"),
        Err(e) => println!("[CLASSIC] 查询失败：{e}"),
    }

    // ② 自定义 SPP 服务记录
    match winble::rfcomm::rfcomm_service_count(mac).await {
        Ok(n) => println!("[SPP] 自定义服务实例数 = {n}"),
        Err(e) => println!("[SPP] 查询失败：{e}"),
    }

    // ②a 尝试拉起链路（只在当前断开时才有意义）
    println!("[FORCE] {}", winble::rfcomm::force_link(mac).map(|s| s).unwrap_or_else(|e| e.0));
    std::thread::sleep(std::time::Duration::from_millis(1500));
    match winble::rfcomm::classic_status(mac).await {
        Ok(s) => println!("[CLASSIC-AFTER] {s}"),
        Err(e) => println!("[CLASSIC-AFTER] {e}"),
    }

    // ②b 逐步建链诊断
    match winble::rfcomm::rfcomm_deep(mac).await {
        Ok(lines) => lines.iter().for_each(|l| println!("{l}")),
        Err(e) => println!("[SPP-DEEP] 失败：{e}"),
    }

    // ③ BLE GATT
    match winble::rfcomm::ble_probe(mac).await {
        Ok(s) => println!("[BLE] {s}"),
        Err(e) => println!("[BLE] 失败：{e}"),
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("仅 Windows 支持");
}



