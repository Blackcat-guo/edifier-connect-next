//! 一次会话里连发多条只读查询：`cargo run -p winble --bin seq -- C9 D0 CC 48`
//!
//! 目的：验证「设备是否每条命令都回」，还是「一个 SPP 会话只回第一条」。
//! 连接被拒（0x8007277C）时按 2s/4s/6s 退避重试——实测连续开关会话会触发设备侧限流。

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
fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02X}")).collect::<Vec<_>>().join(" ")
}

#[cfg(windows)]
fn parse(buf: &mut Vec<u8>) {
    loop {
        if buf.is_empty() {
            return;
        }
        let Some(start) = buf.iter().position(|b| *b == 0xBB || *b == 0xCC) else {
            println!("       [raw] {}", hex(buf));
            buf.clear();
            return;
        };
        if start > 0 {
            buf.drain(..start);
        }
        if buf.len() < 2 {
            return;
        }
        let len = buf[1] as usize;
        let total = len + 4;
        if buf.len() < total {
            return;
        }
        let frame: Vec<u8> = buf.drain(..total).collect();
        let want = ((frame[total - 2] as u16) << 8) | frame[total - 1] as u16;
        let got = frame[..total - 2]
            .iter()
            .fold(0x2019u16, |a, b| a.wrapping_add(*b as u16));
        let text = String::from_utf8_lossy(&frame[3..total - 2]).to_string();
        let printable = !text.is_empty() && text.chars().all(|c| !c.is_control());
        println!(
            "       [frame] op=0x{:02X} payload={}{}{}",
            frame[2],
            hex(&frame[3..total - 2]),
            if printable { format!("  \"{text}\"") } else { String::new() },
            if want == got {
                String::new()
            } else {
                format!("  CRC MISMATCH (期望 {want:04X} 实际 {got:04X})")
            }
        );
    }
}

#[cfg(windows)]
#[tokio::main]
async fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        args = vec!["D8".into(), "D0".into(), "48".into()];
    }
    let mac_text = if args.last().map(|s| s.len() >= 12).unwrap_or(false) && args.last().unwrap().contains(':') || args.last().map(|s| s.len() == 12 && s.chars().all(|c| c.is_ascii_hexdigit())).unwrap_or(false) {
        args.pop().unwrap()
    } else {
        "CC14BC1E960E".into()
    };
    let Some(mac) = winble::parse_mac(&mac_text) else {
        eprintln!("[ABORT] MAC 无法解析");
        return;
    };

    let mut link = None;
    for attempt in 0..4 {
        match winble::rfcomm::RfcommLink::connect(mac).await {
            Ok(l) => {
                link = Some(l);
                break;
            }
            Err(x) => {
                println!("[RETRY {attempt}] 连接失败：{x}");
                tokio::time::sleep(std::time::Duration::from_secs(2 + attempt * 2)).await;
            }
        }
    }
    let Some(link) = link else {
        eprintln!("[FAIL] 连不上");
        return;
    };
    println!("[OK] 已连接，将连发 {} 条命令", args.len());

    let mut buf: Vec<u8> = Vec::new();
    for text in &args {
        let Ok(opcode) = u8::from_str_radix(text.trim_start_matches("0x"), 16) else {
            println!("[SKIP] 非法 opcode：{text}");
            continue;
        };
        let frame = v1(opcode, &[]);
        println!("\n[TX] 0x{opcode:02X}: {}", hex(&frame));
        if link.send(&frame).await.is_err() {
            println!("[ERR] 写失败");
            return;
        }
        let mut got = 0usize;
        let win: u64 = std::env::var("WINDOW").ok().and_then(|s| s.parse().ok()).unwrap_or(5);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(win);
        while std::time::Instant::now() < deadline {
            match tokio::time::timeout(
                std::time::Duration::from_millis(500),
                link.read_once(512),
            )
            .await
            {
                Ok(Ok(v)) if v.is_empty() => {
                    println!("[CLOSED] 对端关闭链路");
                    return;
                }
                Ok(Ok(v)) => {
                    got += v.len();
                    buf.extend_from_slice(&v);
                    parse(&mut buf);
                }
                Ok(Err(x)) => {
                    println!("[ERR] {x}");
                    return;
                }
                Err(_) => {}
            }
        }
        if got == 0 {
            println!("       ({win}s 内无回包)");
        }
    }

    link.disconnect();
    println!("\n[DONE]");
}

#[cfg(not(windows))]
fn main() {
    eprintln!("只在 Windows 可用");
}

