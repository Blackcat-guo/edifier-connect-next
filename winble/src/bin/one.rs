//! 单条命令长窗口探针：`cargo run -p winble --bin one -- D0 12`（opcode 十六进制，监听秒数）。
//!
//! 用途：某些命令的回包可能晚到（实测 0xD8 秒回，0xCC/0xD0 在 2.7s 窗口内无回包），
//! 这里给足窗口，看是「不支持」还是「慢」。

#[cfg(windows)]
fn v1(opcode: u8, payload: &[u8]) -> Vec<u8> {
    let mut sum: u16 = 0x2019;
    let mut v = vec![0xAAu8, (payload.len() + 1) as u8, opcode];
    v.extend_from_slice(payload);
    for b in &v {
        sum = sum.wrapping_add(*b as u16);
    }
    v.push((sum >> 8) as u8);
    v.push((sum & 0xFF) as u8);
    v
}

#[cfg(windows)]
fn v2(app_code: u8, opcode: u8, payload: &[u8]) -> Vec<u8> {
    let mut v = vec![0xAAu8, app_code, opcode, 0, payload.len() as u8];
    v.extend_from_slice(payload);
    let sum: u16 = v.iter().fold(0u16, |a, b| a.wrapping_add(*b as u16));
    v.push((sum & 0xFF) as u8);
    v
}

#[cfg(windows)]
fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02X}")).collect::<Vec<_>>().join(" ")
}

#[cfg(windows)]
#[tokio::main]
async fn main() {
    let mut args = std::env::args().skip(1);
    let opcode_text = args.next().unwrap_or_else(|| "D0".into());
    let secs: u64 = args
        .next()
        .and_then(|s| s.parse().ok())
        .unwrap_or(10);
    let mac_text = args.next().unwrap_or_else(|| "CC14BC1E960E".into());
    // 支持 "C1:02" 这种「opcode:载荷十六进制」写法
    let (op_part, payload_part) = match opcode_text.split_once(':') {
        Some((a, b)) => (a.to_string(), b.to_string()),
        None => (opcode_text.clone(), String::new()),
    };
    let payload: Vec<u8> = (0..payload_part.len() / 2)
        .filter_map(|i| u8::from_str_radix(&payload_part[i * 2..i * 2 + 2], 16).ok())
        .collect();
    let Ok(opcode) = u8::from_str_radix(op_part.trim_start_matches("0x"), 16) else {
        eprintln!("[ABORT] opcode 不是两位十六进制");
        return;
    };
    let Some(mac) = winble::parse_mac(&mac_text) else {
        eprintln!("[ABORT] MAC 无法解析");
        return;
    };

    let link = match winble::rfcomm::RfcommLink::connect(mac).await {
        Ok(l) => l,
        Err(x) => {
            eprintln!("[FAIL] 连接失败：{x}");
            return;
        }
    };
    println!("[OK] 已连接，目标 opcode=0x{opcode:02X}，监听 {secs}s");

    for (tag, frame) in [("V1", v1(opcode, &payload)), ("V2", v2(0xEC, opcode, &payload))] {
        println!("\n[TX {tag}] {}", hex(&frame));
        if link.send(&frame).await.is_err() {
            println!("[ERR] 写失败");
            break;
        }
        let mut acc: Vec<u8> = Vec::new();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(secs);
        while std::time::Instant::now() < deadline {
            match tokio::time::timeout(
                std::time::Duration::from_millis(500),
                link.read_once(512),
            )
            .await
            {
                Ok(Ok(v)) if v.is_empty() => {
                    println!("[CLOSED] 对端关闭");
                    return;
                }
                Ok(Ok(v)) => {
                    acc.extend_from_slice(&v);
                    println!("[RX {tag}] {}", hex(&v));
                }
                Ok(Err(x)) => {
                    println!("[ERR] {x}");
                    break;
                }
                Err(_) => {}
            }
        }
        if acc.is_empty() {
            println!("[RX {tag}] (整个窗口无回包)");
        }
    }

    link.disconnect();
    println!("\n[DONE]");
}

#[cfg(not(windows))]
fn main() {
    eprintln!("只在 Windows 可用");
}

