//! 诊断：验证「静默命令（0x91/0x48 本机无回包）是否会把连接拖死」。
//!
//! 复现路径：应用连上后会补查 0x91/0x48，两者在本机都不回包，各等 2.5s；
//! 期间设备可能把 LE 链路断掉，之后所有写入都报「该对象已关闭 (0x80000013)」。
//!
//! 用法：`cargo run -q -p winble --bin silence`

use std::time::Duration;

fn hex(d: &[u8]) -> String {
    d.iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(" ")
}

async fn once(link: &winble::Link, label: &str, frame: Vec<u8>, wait_ms: u64) {
    let r = link.send(&frame).await;
    let mut got = Vec::new();
    let deadline = std::time::Instant::now() + Duration::from_millis(wait_ms);
    while std::time::Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(40)).await;
        got.extend(link.drain().concat());
        if !got.is_empty() {
            break;
        }
    }
    println!(
        "{label} 写 {} → {} / 回包 {}",
        if r.is_ok() { "ok" } else { "失败" },
        hex(&frame),
        if got.is_empty() { "（无）".to_string() } else { hex(&got) }
    );
    if let Err(e) = r {
        println!("  写入错误：{e}");
    }
}

#[tokio::main]
async fn main() {
    let advs = winble::watch_advertisements(8000).await;
    let Some(a) = advs.iter().find(|a| a.name.to_uppercase().contains("EDIFIER")) else {
        println!("没扫到 EDIFIER 广播");
        return;
    };
    println!("目标 {} 名 {:?}", winble::format_mac(a.mac), a.name);
    let link = match winble::Link::connect_edifier(a.mac).await {
        Ok(l) => l,
        Err(e) => {
            println!("建链失败：{e}");
            return;
        }
    };
    println!("[OK] 建链");

    once(&link, "1 电量", winble::rfcomm::encode_v1(0xD0, &[]), 1500).await;
    // 0x91 高清编码查询：本机无回包，模拟应用里的 2.5s 等待
    once(&link, "2 静默0x91", winble::rfcomm::encode_v1(0x91, &[]), 2500).await;
    once(&link, "3 电量", winble::rfcomm::encode_v1(0xD0, &[]), 1500).await;
    println!("… 空转 5 秒（模拟泵循环无命令）");
    tokio::time::sleep(Duration::from_secs(5)).await;
    once(&link, "4 电量", winble::rfcomm::encode_v1(0xD0, &[]), 1500).await;
    once(&link, "5 降噪", winble::rfcomm::encode_v1(0xC1, &[1]), 1500).await;
    println!("结束，连态={}", link.is_connected());
}
