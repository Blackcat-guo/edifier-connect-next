//! 真机探针：连漫步者自定义 SPP 服务（经典蓝牙），发只读查询并打印原始回包。
//!
//! 用法：
//! ```text
//! cargo run -p winble --bin rfcomm_probe                 # 默认 CC14BC1E960E（W820NB 双金标）
//! cargo run -p winble --bin rfcomm_probe -- CC14BC1E960E
//! ```
//!
//! 只发**只读**查询，不发设置类命令。每个 opcode 先试 V1 帧、再试 V2 帧，
//! 因为「设备用哪种方言回话」本身就是要测的东西（0xD8 已实测回 V1 的 `BB` 帧）。

#[cfg(windows)]
use std::time::{Duration, Instant};

/// V1 帧：`AA | len(=1+payload) | opcode | payload | crc_hi | crc_lo`，crc = 0x2019 + 各字节。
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

/// V2 帧：`AA | appCode | opcode | len_hi | len_lo | payload | crc`，crc = 低字节和。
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

/// 从字节流里按 V1 规则切帧并校验 CRC，打印可读结果。
#[cfg(windows)]
fn parse_and_print(buf: &mut Vec<u8>) {
    loop {
        if buf.is_empty() {
            return;
        }
        // 找帧头
        let Some(start) = buf.iter().position(|b| *b == 0xBB || *b == 0xCC) else {
            println!("       [raw] {}", hex(buf));
            buf.clear();
            return;
        };
        if start > 0 {
            println!("       [skip {}] {}", start, hex(&buf[..start]));
            buf.drain(..start);
        }
        if buf.len() < 2 {
            return;
        }
        let len = buf[1] as usize;
        let total = len + 4; // hdr + len + body(len) + crc(2)
        if buf.len() < total {
            return; // 半帧，等后续字节
        }
        let frame: Vec<u8> = buf.drain(..total).collect();
        let want = ((frame[total - 2] as u16) << 8) | frame[total - 1] as u16;
        let got = frame[..total - 2]
            .iter()
            .fold(0x2019u16, |a, b| a.wrapping_add(*b as u16));
        let opcode = frame[2];
        let payload = &frame[3..total - 2];
        let text = String::from_utf8_lossy(payload).to_string();
        let printable = text.chars().all(|c| !c.is_control()) && !text.is_empty();
        println!(
            "       [frame] op=0x{opcode:02X} len={len} crc={} payload={}{}{}",
            if want == got { "ok" } else { "MISMATCH" },
            hex(payload),
            if printable {
                format!("  \"{text}\"")
            } else {
                String::new()
            },
            if want == got {
                String::new()
            } else {
                format!("  (期望 {want:04X} 实际 {got:04X})")
            }
        );
    }
}

#[cfg(windows)]
async fn drain_for(
    link: &winble::rfcomm::RfcommLink,
    ms: u64,
    buf: &mut Vec<u8>,
    quiet: bool,
) -> usize {
    let deadline = Instant::now() + Duration::from_millis(ms);
    let mut total = 0usize;
    while Instant::now() < deadline {
        match tokio::time::timeout(Duration::from_millis(400), link.read_once(512)).await {
            Ok(Ok(v)) if v.is_empty() => {
                println!("       [closed] 对端关闭链路");
                break;
            }
            Ok(Ok(v)) => {
                total += v.len();
                buf.extend_from_slice(&v);
                parse_and_print(buf);
            }
            Ok(Err(x)) => {
                println!("       [err] 读错误：{x}");
                break;
            }
            Err(_) => {
                if Instant::now() >= deadline {
                    break;
                }
            }
        }
    }
    if quiet && total == 0 {
        println!("       (无回包)");
    }
    total
}

#[cfg(windows)]
#[tokio::main]
async fn main() {
    let mac_text = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "CC14BC1E960E".into());
    let Some(mac) = winble::parse_mac(&mac_text) else {
        eprintln!("[ABORT] MAC 无法解析：{mac_text}");
        return;
    };

    let found = winble::rfcomm::list_edifier_spp().await;
    for (id, name) in &found {
        println!("[SPP ] name={name:?} id={id}");
    }
    if found.is_empty() {
        println!("[MISS] 没有发现漫步者 SPP 服务端点");
    }

    println!("[STEP] 连接 {mac_text} 的漫步者 SPP 服务...");
    let link = match winble::rfcomm::RfcommLink::connect(mac).await {
        Ok(l) => {
            println!("[OK  ] 已连接 service={:?}", l.service_name());
            l
        }
        Err(x) => {
            eprintln!("[FAIL] 连接失败：{x}");
            return;
        }
    };

    let mut buf: Vec<u8> = Vec::new();
    let silence: u64 = std::env::var("SILENCE")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1500);
    if silence > 0 {
        println!("\n[--] 先静听 {silence}ms，看设备是否主动推送");
        drain_for(&link, silence, &mut buf, true).await;
    }

    // 只读查询：能力 / 降噪 / 电量 / 版本 / MAC / 名称 / HD 编码 / LDAC
    for (label, opcode) in [
        ("caps 0xD8", 0xD8u8),
        ("anc 0xCC", 0xCC),
        ("battery 0xD0", 0xD0),
        ("version 0xC6", 0xC6),
        ("mac 0xC8", 0xC8),
        ("name 0xC9", 0xC9),
        ("hd-codec 0x91", 0x91),
        ("ldac 0x48", 0x48),
    ] {
        let f = v1(opcode, &[]);
        println!("\n[TX] {label} V1: {}", hex(&f));
        if link.send(&f).await.is_err() {
            println!("       [err] 写失败");
            break;
        }
        let mut got = 0;
        for _ in 0..3 {
            got += drain_for(&link, 900, &mut buf, false).await;
        }
        if got == 0 {
            println!("       (V1 无回包，改试 V2)");
            let f2 = v2(0, opcode, &[]);
            println!("[TX] {label} V2: {}", hex(&f2));
            if link.send(&f2).await.is_err() {
                println!("       [err] 写失败");
                break;
            }
            let mut got2 = 0;
            for _ in 0..3 {
                got2 += drain_for(&link, 900, &mut buf, false).await;
            }
            if got2 == 0 {
                println!("       (V2 也无回包)");
            }
        }
    }

    link.disconnect();
    println!("\n[DONE] 已断开");
}

#[cfg(not(windows))]
fn main() {
    eprintln!("此探针只在 Windows 上可用");
}

