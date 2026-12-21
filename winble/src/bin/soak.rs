//! 诊断：连上后按 300ms 周期连写 20 次，看第几次开始报 0x80000013。
//!
//! 目的：把「应用里泵循环写入全失败」拆成可复现的最小场景。
//! 用法：`cargo run -q -p winble --bin soak`（扫描 8s 找 EDIFIER 广播）

use std::time::Duration;

fn hex(d: &[u8]) -> String {
    d.iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(" ")
}

#[tokio::main]
async fn main() {
    let advs = winble::watch_advertisements(8000).await;
    let Some(a) = advs
        .iter()
        .find(|a| a.name.to_uppercase().contains("EDIFIER"))
    else {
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
    println!("[OK] 建链完成");

    // V1 方言：0xD8 能力位 / 0xD0 电量 / 0xC1 降噪（[档位]）
    for i in 0..20 {
        let frame: Vec<u8> = match i % 3 {
            0 => winble::rfcomm::encode_v1(0xD8, &[]),
            1 => winble::rfcomm::encode_v1(0xD0, &[]),
            _ => winble::rfcomm::encode_v1(0xC1, &[1 + (i % 2) as u8]),
        };
        let r = link.send(&frame).await;
        let mut got = Vec::new();
        for _ in 0..25 {
            tokio::time::sleep(Duration::from_millis(40)).await;
            got.extend(link.drain().concat());
            if !got.is_empty() {
                break;
            }
        }
        match r {
            Ok(()) => println!(
                "#{i:02} 写成功 {} → 回包 {}",
                hex(&frame),
                if got.is_empty() { "（无）".into() } else { hex(&got) }
            ),
            Err(e) => println!("#{i:02} 写失败 {}：{e}", hex(&frame)),
        }
        tokio::time::sleep(Duration::from_millis(300)).await;
    }
}
