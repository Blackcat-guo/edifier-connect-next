//! 真机探针：连上 W820NB 双金标版，把「协议事实」从文档变成实测字节。
//!
//! 只做读取：扫到设备 → 连上并订阅通知 → 依次发能力位/ANC/电量查询并打印原始回包。
//! **不发任何写设置的帧**，不会改动用户耳机的任何设置。
//!
//! 运行：`cargo run -p probe`（需要耳机开机且在附近；本机已配对该耳机）。

use std::time::Duration;

use btleplug::api::{
    Central, CharPropFlags, Characteristic, Manager as _, Peripheral as _, ScanFilter, WriteType,
};
use btleplug::platform::{Adapter, Manager, Peripheral};
use edifier_core::commands;
use edifier_core::frame::Dialect;
use edifier_core::{parse_advertisement, ProductDb, EDIFIER_MANUFACTURER_ID};
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::time::{sleep, timeout, Instant};

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn pmsg(tag: &str, text: &str) {
    println!("[{tag}] {text}");
}

async fn first_adapter() -> Adapter {
    let manager = Manager::new().await.expect("初始化 BLE 管理器失败");
    let adapters = manager.adapters().await.expect("枚举适配器失败");
    adapters.into_iter().next().expect("本机没有 BLE 适配器")
}

/// 扫描并返回目标耳机；同时打印所有 Edifier 厂商数据，用于确证 bleVersion/encryption。
async fn find_target(adapter: &Adapter) -> Option<Peripheral> {
    adapter.start_scan(ScanFilter::default()).await.ok()?;
    let deadline = Instant::now() + Duration::from_secs(15);
    let mut seen_edifier = false;
    while Instant::now() < deadline {
        if let Ok(list) = adapter.peripherals().await {
            for p in list {
                let Ok(Some(props)) = p.properties().await else {
                    continue;
                };
                let name = props.local_name.clone().unwrap_or_default();
                if let Some(data) = props.manufacturer_data.get(&EDIFIER_MANUFACTURER_ID) {
                    seen_edifier = true;
                    let (mac, dialect, enc) = parse_advertisement(EDIFIER_MANUFACTURER_ID, data);
                    pmsg(
                        "ADV",
                        &format!(
                            "name={name:?} addr={} mac={mac:?} dialect={dialect:?} encryption={enc} raw=[{}]",
                            p.address(),
                            hex(data)
                        ),
                    );
                }
                if name.contains("W820NB") || name.contains("EDIFIER") {
                    pmsg("HIT", &format!("name={name:?} addr={}", p.address()));
                    adapter.stop_scan().await.ok();
                    return Some(p);
                }
            }
        }
        sleep(Duration::from_millis(500)).await;
    }
    adapter.stop_scan().await.ok();
    if !seen_edifier {
        pmsg(
            "MISS",
            "扫描期间没有收到 Edifier 厂商数据（耳机可能未开机/不在范围/已被其它主机占用）",
        );
    }
    None
}

/// 发一帧并收集 `wait_ms` 内的全部通知；返回累计收到的字节（空＝无应答）。
async fn roundtrip(
    peripheral: &Peripheral,
    write_ch: &Characteristic,
    rx: &mut UnboundedReceiver<Vec<u8>>,
    label: &str,
    frame: &[u8],
    wait_ms: u64,
) -> Vec<u8> {
    pmsg("TX", &format!("{label} -> {}", hex(frame)));
    if let Err(e) = peripheral
        .write(write_ch, frame, WriteType::WithoutResponse)
        .await
    {
        pmsg("ERR", &format!("{label} 写入失败：{e}"));
        return Vec::new();
    }
    let mut acc = Vec::new();
    let deadline = Instant::now() + Duration::from_millis(wait_ms);
    loop {
        match timeout(
            deadline.saturating_duration_since(Instant::now()),
            rx.recv(),
        )
        .await
        {
            Ok(Some(chunk)) => {
                pmsg("RX", &format!("{label} <- {}", hex(&chunk)));
                acc.extend_from_slice(&chunk);
            }
            _ => break,
        }
    }
    if acc.is_empty() {
        pmsg("NORESP", &format!("{label} 在 {wait_ms}ms 内没有任何通知"));
    }
    acc
}

/// 发一条命令，并用 core 的帧解码器把回包解出来（校验和不过就如实报错）。
async fn ask(
    peripheral: &Peripheral,
    write_ch: &Characteristic,
    rx: &mut UnboundedReceiver<Vec<u8>>,
    label: &str,
    cmd: edifier_core::commands::Command,
    dialect: Dialect,
) -> Option<Vec<u8>> {
    let frame = cmd.encode(dialect, 0);
    let acc = roundtrip(peripheral, write_ch, rx, label, &frame, 2500).await;
    if acc.is_empty() {
        return None;
    }
    match edifier_core::frame::decode(&acc, dialect, 0) {
        Ok((f, used)) => {
            pmsg(
                "DEC",
                &format!(
                    "{label} opcode=0x{:02X} payload={} (用掉 {used}/{} 字节)",
                    f.opcode,
                    hex(&f.payload),
                    acc.len()
                ),
            );
            Some(f.payload)
        }
        Err(e) => {
            pmsg("DEC", &format!("{label} 解码失败：{e:?}"));
            None
        }
    }
}

#[tokio::main]
async fn main() {
    let db = ProductDb::builtin();
    let target = db
        .by_model("W820NB 双金标版")
        .expect("产品库必须含该型号");
    let gatt = target.gatt().expect("该型号应有 GATT 三元组");
    pmsg(
        "DB",
        &format!(
            "model={} search={:?} service={} notify={} write={} tws={}",
            target.model,
            target.search_uuid.as_deref().unwrap_or("-"),
            gatt.service,
            gatt.notify,
            gatt.write,
            target.is_tws
        ),
    );

    let adapter = first_adapter().await;
    pmsg("ADAPTER", &format!("{:?}", adapter.adapter_info().await));

    let Some(peripheral) = find_target(&adapter).await else {
        pmsg("ABORT", "未找到耳机，结束（未做任何写操作）");
        return;
    };

    if let Err(e) = peripheral.connect().await {
        pmsg("ABORT", &format!("连接失败：{e}"));
        return;
    }
    pmsg("CONN", "已连接");
    if let Err(e) = peripheral.discover_services().await {
        pmsg("ABORT", &format!("发现服务失败：{e}"));
        return;
    }
    for ch in peripheral.characteristics() {
        let f = ch.properties;
        pmsg(
            "CHAR",
            &format!(
                "{} notify={} write={} wwr={} read={}",
                ch.uuid,
                f.contains(CharPropFlags::NOTIFY) || f.contains(CharPropFlags::INDICATE),
                f.contains(CharPropFlags::WRITE),
                f.contains(CharPropFlags::WRITE_WITHOUT_RESPONSE),
                f.contains(CharPropFlags::READ),
            ),
        );
    }

    let notify_uuid: uuid::Uuid = gatt.notify.parse().expect("通知 UUID 解析失败");
    let write_uuid: uuid::Uuid = gatt.write.parse().expect("写 UUID 解析失败");
    let service_uuid: uuid::Uuid = gatt.service.parse().expect("服务 UUID 解析失败");
    let has_service = peripheral.services().iter().any(|s| s.uuid == service_uuid);
    pmsg("SVC", &format!("产品库服务 UUID 存在={has_service}"));

    let chans = peripheral.characteristics();
    let Some(notify_ch) = chans.iter().find(|c| c.uuid == notify_uuid).cloned() else {
        pmsg("ABORT", "没有产品库里的通知特征；请对比上面 CHAR 列表");
        return;
    };
    let Some(write_ch) = chans.iter().find(|c| c.uuid == write_uuid).cloned() else {
        pmsg("ABORT", "没有产品库里的写特征；请对比上面 CHAR 列表");
        return;
    };

    if let Err(e) = peripheral.subscribe(&notify_ch).await {
        pmsg("ABORT", &format!("订阅通知失败：{e}"));
        return;
    }
    pmsg("SUB", "已订阅通知");

    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<Vec<u8>>();
    let mut notif = match peripheral.notifications().await {
        Ok(s) => s,
        Err(e) => {
            pmsg("ABORT", &format!("取通知流失败：{e}"));
            return;
        }
    };
    let reader = tokio::spawn(async move {
        use futures::StreamExt;
        while let Some(data) = notif.next().await {
            if tx.send(data.value).is_err() {
                break;
            }
        }
    });

    // v1/v2 由广播协商，W820NB 属于哪套文档未确证：先 v1，全无应答再试 v2。
    let mut any = false;
    for (dialect, label) in [
        (Dialect::V1, "caps(0xD8)"),
        (Dialect::V1, "anc(0xCC)"),
        (Dialect::V1, "battery(0xD0)"),
    ] {
        let cmd = match label {
            "caps(0xD8)" => commands::capabilities_query(),
            "anc(0xCC)" => commands::anc_query(),
            _ => commands::battery_query(),
        };
        any |= ask(&peripheral, &write_ch, &mut rx, label, cmd, dialect)
            .await
            .is_some();
    }

    if !any {
        pmsg("RETRY", "v1 全程无应答，改试 v2 帧格式");
        for (label, cmd) in [
            ("caps(0xD8)@v2", commands::capabilities_query()),
            ("anc(0xCC)@v2", commands::anc_query()),
            ("battery(0xD0)@v2", commands::battery_query()),
        ] {
            ask(&peripheral, &write_ch, &mut rx, label, cmd, Dialect::V2).await;
        }
    }

    // 需求 9：采样率档位与 LDAC。两者回包都自带组号/枚举值，直接翻译成人话打印出来，
    // 便于确证「组表下标 ≠ 全局语义」这条结论。
    let mut caps: Option<Vec<u8>> = None;
    if let Some(p) = ask(
        &peripheral,
        &write_ch,
        &mut rx,
        "caps-again(0xD8)",
        commands::capabilities_query(),
        Dialect::V1,
    )
    .await
    {
        caps = Some(p);
    }
    let ldac_supported = caps
        .as_deref()
        .map(edifier_core::commands::Capabilities::parse)
        .map(|c| c.is_support_ldac)
        .unwrap_or(false);
    pmsg("CAPS", &format!("LDAC 支持={ldac_supported}（来自 0xD8 [18] bit2）"));

    if let Some(p) = ask(
        &peripheral,
        &write_ch,
        &mut rx,
        "hd_codec(0x91)",
        commands::hd_codec_query(),
        Dialect::V1,
    )
    .await
    {
        match edifier_core::commands::parse_hd_codec(&p) {
            Some(hd) => pmsg(
                "HD",
                &format!(
                    "组={} LDAC={:?} LHDC={:?}",
                    hd.group,
                    hd.ldac.map(|r| r.label()),
                    hd.lhdc.map(|r| r.label())
                ),
            ),
            None => pmsg("HD", "回包形状与该组号不匹配（core 拒绝猜，按未知处理）"),
        }
    }

    if let Some(p) = ask(
        &peripheral,
        &write_ch,
        &mut rx,
        "ldac(0x48)",
        commands::ldac_query(),
        Dialect::V1,
    )
    .await
    {
        match edifier_core::commands::parse_ldac_mode(&p) {
            Some(m) => pmsg("LDAC", &format!("当前档位={:?}", m.label())),
            None => pmsg("LDAC", "回包无法识别为 LDAC 档位"),
        }
    }

    reader.abort();
    peripheral.disconnect().await.ok();
    pmsg("DONE", "已断开；本次未发送任何设置类命令");
}

