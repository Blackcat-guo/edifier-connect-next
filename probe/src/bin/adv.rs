//! 扫 6 秒 BLE 广播，打印全部设备 + Edifier 厂商数据解析。
//! 用法：`cargo run -q -p probe --bin adv`

use edifier_core::{parse_advertisement, EDIFIER_MANUFACTURER_ID};

#[tokio::main]
async fn main() {
    let ms: u64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(6000);
    println!("扫描 BLE 广播 {ms} ms …");
    let list = winble::watch_advertisements(ms).await;
    println!("共 {} 个广播：", list.len());
    for a in &list {
        let edifier = a
            .mfr
            .iter()
            .find(|(id, _)| *id == EDIFIER_MANUFACTURER_ID)
            .map(|(_, data)| parse_advertisement(EDIFIER_MANUFACTURER_ID, data));
        println!(
            "  {} {:>4}dBm name={:?} mfr={:?}{}",
            winble::format_mac(a.mac),
            a.rssi,
            a.name,
            a.mfr
                .iter()
                .map(|(id, d)| format!(
                    "{id}:{}",
                    d.iter().map(|b| format!("{b:02X}")).collect::<String>()
                ))
                .collect::<Vec<_>>(),
            match edifier {
                Some((mac, dialect, enc)) => format!("  ← Edifier mac={mac:?} {dialect:?} enc={enc}"),
                None => String::new(),
            }
        );
    }
}
