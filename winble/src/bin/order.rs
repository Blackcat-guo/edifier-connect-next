//! 诊断：验证「先写 0x49（LDAC 档位）会不会把 BLE 链路弄死」。
//!
//! 应用日志里 0xC8/0xD8/0xCC/0xD0/0xD5/0xC4/0x49 全部成功，紧接的第一条 0xC1
//! 就报「操作已被取消 (0x800704C7)」，随后所有写入报「该对象已关闭」。
//! 怀疑：改 LDAC 档位会让耳机重配音频链路，顺带把 BLE 连接重置。
//!
//! 用法：`cargo run -q -p winble --bin order`

use std::time::Duration;

fn hex(d: &[u8]) -> String {
    d.iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(" ")
}

async fn once(link: &winble::Link, label: &str, frame: Vec<u8>, wait_ms: u64) -> bool {
    let ok = link.send(&frame).await;
    let mut got = Vec::new();
    let deadline = std::time::Instant::now() + Duration::from_millis(wait_ms);
    while std::time::Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(40)).await;
        got.extend(link.drain().concat());
        if !got.is_empty() {
            break;
        }
    }
    let ok = ok.is_ok();
    println!(
        "{label} {} {} → 回包 {}",
        if ok { "写 ok" } else { "写 失败" },
        hex(&frame),
        if got.is_empty() { "（无）".to_string() } else { hex(&got) }
    );
    ok
}

#[tokio::main]
async fn main() {
    let advs = winble::watch_advertisements(8000).await;
    let Some(a) = advs.iter().find(|a| a.name.to_uppercase().contains("EDIFIER")) else {
        println!("没扫到 EDIFIER 广播");
        return;
    };
    let link = match winble::Link::connect_edifier(a.mac).await {
        Ok(l) => l,
        Err(e) => {
            println!("建链失败：{e}");
            return;
        }
    };
    println!("[OK] 建链 {}", winble::format_mac(a.mac));

    once(&link, "1 电量", winble::rfcomm::encode_v1(0xD0, &[]), 1500).await;
    // 应用里紧接着写的是 0x49（LDAC=最高音质）
    once(&link, "2 LDAC=2", winble::rfcomm::encode_v1(0x49, &[2]), 4500).await;
    tokio::time::sleep(Duration::from_millis(800)).await;
    once(&link, "3 电量", winble::rfcomm::encode_v1(0xD0, &[]), 1500).await;
    once(&link, "4 降噪=1", winble::rfcomm::encode_v1(0xC1, &[1]), 1500).await;
    once(&link, "5 电量", winble::rfcomm::encode_v1(0xD0, &[]), 1500).await;
}
