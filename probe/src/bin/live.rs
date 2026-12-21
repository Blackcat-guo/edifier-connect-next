//! 真机只读探针（WinRT 直连，不依赖广播）。
//!
//! 耳机被经典蓝牙占用时不再广播，`probe`（扫描版）必然落空；本程序按已配对 MAC
//! 直连 GATT，把该机型支持的**查询**命令跑一遍并打印原始帧与解析结果。
//!
//! 用法：`cargo run -q -p probe --bin live -- CC:14:BC:1E:96:0E`
//!
//! 只发查询类命令（`0xD8 0xCC 0xD0 0x91 0x48 0xD5 0xD3 0xF2 0xC6 0xC9`），
//! 不改任何设置，可安全反复跑。

use std::time::Duration;

use edifier_core::commands as cmd;
use edifier_core::frame::{self, Dialect, Frame, FrameAssembler};
use edifier_core::product::ProductDb;

/// 一条查询命令的往返结果。
struct Round {
    opcode: u8,
    tx: Vec<u8>,
    rx: Option<Frame>,
    raw: Vec<u8>,
}

async fn ask(
    link: &winble::Link,
    dialect: Dialect,
    encryption: u8,
    command: cmd::Command,
    timeout: Duration,
) -> Round {
    let tx = frame::encode(
        dialect,
        command.app_code,
        command.opcode,
        &command.payload,
        encryption,
    );
    let mut asm = FrameAssembler::new();
    let mut raw = Vec::new();
    let mut answer = None;

    if let Err(err) = link.send(&tx).await {
        eprintln!("  ! 写入失败：{err}");
        return Round {
            opcode: command.opcode,
            tx,
            rx: None,
            raw,
        };
    }

    let deadline = tokio::time::Instant::now() + timeout;
    while tokio::time::Instant::now() < deadline {
        for chunk in link.drain() {
            raw.extend_from_slice(&chunk);
            asm.push(&chunk);
            loop {
                match asm.try_next(dialect, encryption) {
                    Ok(Some(f)) => {
                        if answer.is_none() && f.opcode == command.opcode {
                            answer = Some(f);
                        }
                    }
                    Ok(None) => break,
                    Err(_) => continue,
                }
            }
        }
        if answer.is_some() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(40)).await;
    }

    Round {
        opcode: command.opcode,
        tx,
        rx: answer,
        raw,
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn show(round: &Round, note: &str) {
    println!("\n── {:#04X} {note}", round.opcode);
    println!("   TX {}", hex(&round.tx));
    match &round.rx {
        Some(f) => {
            println!("   RX header={:#04X} app={:?} payload {}", f.header, f.app_code, hex(&f.payload));
        }
        None => {
            println!("   RX （无应答 / 超时）原始字节 {}", hex(&round.raw));
        }
    }
}

#[tokio::main]
async fn main() {
    let arg = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "CC:14:BC:1E:96:0E".to_owned());
    let Some(mac) = winble::parse_mac(&arg) else {
        eprintln!("MAC 解析失败：{arg}");
        return;
    };

    // 型号：按名字挑 W820NB，并取其 GATT 三元组（产品库是唯一真源）。
    let db = ProductDb::builtin();
    println!("[DB] 候选（名字含 W820NB 且有 GATT）：");
    for p in db.all().iter().filter(|p| p.name.contains("W820NB")) {
        println!("     - {} search={:?} gatt={:?}", p.name, p.search_uuid, p.gatt().map(|g| g.service));
    }
    let picked = db
        .all()
        .iter()
        .filter_map(|p| p.gatt().map(|g| (p, g)))
        .find(|(p, _)| p.name.contains("双金标"))
        .or_else(|| {
            db.all()
                .iter()
                .filter_map(|p| p.gatt().map(|g| (p, g)))
                .find(|(p, _)| p.name.contains("W820NB"))
        });
    let Some((product, gatt)) = picked else {
        eprintln!("产品库里没有可用的 GATT 三元组");
        return;
    };
    println!(
        "[DB] {} search={:?}\n     service={} notify={} write={}",
        product.name, product.search_uuid, gatt.service, gatt.notify, gatt.write
    );

    let svc = match uuid::Uuid::parse_str(&gatt.service) {
        Ok(u) => u,
        Err(e) => {
            eprintln!("service UUID 非法：{e}");
            return;
        }
    };
    let notify = match uuid::Uuid::parse_str(&gatt.notify) {
        Ok(u) => u,
        Err(e) => {
            eprintln!("notify UUID 非法：{e}");
            return;
        }
    };
    let write = match uuid::Uuid::parse_str(&gatt.write) {
        Ok(u) => u,
        Err(e) => {
            eprintln!("write UUID 非法：{e}");
            return;
        }
    };

    println!("[LINK] 直连 {} …", winble::format_mac(mac));
    let link = match winble::Link::connect(mac, svc, notify, write).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("[FAIL] {e}");
            return;
        }
    };
    println!(
        "[LINK] 已连接 name={:?} mac={} connected={}",
        link.name(),
        winble::format_mac(link.mac()),
        link.is_connected()
    );

    // 方言未知：V1 无应答则试 V2（真实机型多为 V2，但先用 V1 探测）。
    let mut dialect = Dialect::V1;
    let mut probe = ask(
        &link,
        Dialect::V1,
        0,
        cmd::capabilities_query(),
        Duration::from_millis(1200),
    )
    .await;
    if probe.rx.is_none() {
        println!("[DIALECT] V1 无应答，改试 V2");
        dialect = Dialect::V2;
        probe = ask(
            &link,
            Dialect::V2,
            0,
            cmd::capabilities_query(),
            Duration::from_millis(1500),
        )
        .await;
    }
    show(&probe, "能力位（0xD8）");
    let Some(caps_frame) = probe.rx.clone() else {
        println!("\n[ABORT] V1/V2 都没有能力位应答，后续命令不发（可能未配对/被占用/固件忙）");
        return;
    };
    let caps = cmd::Capabilities::parse(&caps_frame.payload);
    println!("   caps = {caps:?}");
    let group = caps.nc_group_index;

    for (command, note) in [
        (cmd::anc_query(), "当前 ANC 档位（0xCC）"),
        (cmd::battery_query(), "电量（0xD0）"),
        (cmd::eq_query(), "EQ 档位（0xD5）"),
        (cmd::time_off_query(), "定时关机（0xD3）"),
        (cmd::device_state_query(), "TWS/头戴状态（0xF2）"),
        (cmd::version_query(), "固件版本（0xC6）"),
        (cmd::name_query(), "设备名（0xC9）"),
    ] {
        let r = ask(&link, dialect, 0, command, Duration::from_millis(1500)).await;
        show(&r, note);
        if let Some(f) = &r.rx {
            match r.opcode {
                0xCC => println!("   → parse_anc = {:?}", cmd::parse_anc(dialect, &f.payload, group)),
                0xD0 => println!("   → 电量 = {:?}%", cmd::parse_battery_percent(&f.payload)),
                0xD5 => println!("   → EQ 档位 = {:?}", cmd::parse_eq(&f.payload)),
                0xD3 => println!("   → 定时 = {} 分钟", cmd::parse_time_off_minutes(&f.payload)),
                0xF2 => println!("   → 状态 = {:?}", cmd::parse_device_state(&f.payload)),
                0xC6 => println!(
                    "   → 版本 = {}",
                    f.payload.iter().map(|b| b.to_string()).collect::<Vec<_>>().join(".")
                ),
                0xC9 => println!("   → 名称 = {:?}", String::from_utf8_lossy(&f.payload)),
                _ => {}
            }
        }
    }

    // 采样率/LDAC：只在能力位说支持时才查（与 EDC 行为一致）。
    if caps.is_support_ldac {
        let r = ask(&link, dialect, 0, cmd::hd_codec_query(), Duration::from_millis(1500)).await;
        show(&r, "高清编码/采样率（0x91）");
        if let Some(f) = &r.rx {
            println!("   → hd = {:?}", cmd::parse_hd_codec(&f.payload));
        }
        let r = ask(&link, dialect, 0, cmd::ldac_query(), Duration::from_millis(1500)).await;
        show(&r, "LDAC 模式（0x48）");
        if let Some(f) = &r.rx {
            println!("   → ldac = {:?}", cmd::parse_ldac_mode(&f.payload));
        }
    } else {
        println!("\n[SKIP] 能力位未声明 LDAC，跳过 0x91/0x48");
    }

    println!("\n[DONE] 只读探针结束");
}
