//! 一次性写入两帧（同一次 write），验证「设备是否只处理会话里的第一条命令」
//! 还是「我们的第二次写入没到设备」。
//!
//! `cargo run -p winble --bin concat -- D8 D0`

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
#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let a = args.first().cloned().unwrap_or_else(|| "D8".into());
    let b = args.get(1).cloned().unwrap_or_else(|| "D0".into());
    let (Ok(op_a), Ok(op_b)) = (
        u8::from_str_radix(a.trim_start_matches("0x"), 16),
        u8::from_str_radix(b.trim_start_matches("0x"), 16),
    ) else {
        eprintln!("[ABORT] 需要两个十六进制 opcode");
        return;
    };
    let Some(mac) = winble::parse_mac("CC14BC1E960E") else {
        eprintln!("[ABORT] MAC 解析失败");
        return;
    };

    let link = match winble::rfcomm::RfcommLink::connect(mac).await {
        Ok(l) => l,
        Err(x) => {
            eprintln!("[FAIL] 连接失败：{x}");
            return;
        }
    };

    let mut both = v1(op_a, &[]);
    both.extend_from_slice(&v1(op_b, &[]));
    println!("[TX 一次写入两帧] {}", hex(&both));
    if let Err(x) = link.send(&both).await {
        println!("[ERR] {x}");
        return;
    }

    let mut acc: Vec<u8> = Vec::new();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while std::time::Instant::now() < deadline {
        match tokio::time::timeout(std::time::Duration::from_millis(600), link.read_once(512)).await {
            Ok(Ok(v)) if v.is_empty() => {
                println!("[CLOSED]");
                break;
            }
            Ok(Ok(v)) => {
                acc.extend_from_slice(&v);
                println!("[RX] {}", hex(&v));
            }
            Ok(Err(x)) => {
                println!("[ERR] {x}");
                break;
            }
            Err(_) => {}
        }
    }
    if acc.is_empty() {
        println!("[RX] 无回包");
    }
    link.disconnect();
    println!("[DONE]");
}

#[cfg(not(windows))]
fn main() {
    eprintln!("只在 Windows 可用");
}
