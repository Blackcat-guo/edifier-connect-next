//! Android 传输层：GATT（Kotlin 桥）+ 与 Windows 完全相同的公开面。
//!
//! Windows 版（`ble.rs`）用 WinRT；Android 的 GATT 是 Java 对象，只能经 Tauri 移动插件
//! （`plugins/android-ble`）转成 Rust 可调用的命令。这里负责：
//!
//! 1. `Engine::scan/connect/disconnect` → 插件 `scan/connect/disconnect`；
//! 2. `Link::send` 只把待发帧排队（与 Windows 一致），真正收发在 `flush` 里做；
//! 3. `flush` 一轮里对每条待发帧：写 → 轮询 `drain` 取回包（窗口 2.5 s / `0x49` 4.5 s），
//!    把回包重组成 `BB` 线帧交给会话解析。
//!
//! **未在真机验证过**（开发机 `adb devices` 为空）：编译通过 ≠ 跑通。首次上手机时按
//! AGENTS.md §8 的清单逐条确认，别把「编译过」当「能用」。

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use edifier_core::frame::Dialect;
use edifier_core::link::{Link, LinkError};
use serde::{Deserialize, Serialize};
use tauri_plugin_blebridge::bridge;

const REPLY_WINDOW: Duration = Duration::from_millis(2500);
const LDAC_SET_WINDOW: Duration = Duration::from_millis(4500);
const DRAIN_TICK: Duration = Duration::from_millis(60);

/// 扫描结果。字段与 Windows 版一致，前端无需分平台分支。
#[derive(Debug, Clone, Serialize)]
pub struct FoundDevice {
    pub address: String,
    pub name: String,
    pub rssi: Option<i16>,
    pub known: bool,
    pub dialect_v2: bool,
    pub encryption: u8,
    pub mac: String,
}

#[derive(Clone)]
pub struct BtleLink {
    mac: u64,
    name: String,
    connected: Arc<AtomicBool>,
    pending: Arc<Mutex<VecDeque<Vec<u8>>>>,
    inbox: Arc<Mutex<VecDeque<Vec<u8>>>>,
}

impl BtleLink {
    pub fn mac(&self) -> u64 {
        self.mac
    }

    pub fn name(&self) -> String {
        self.name.clone()
    }

    pub fn is_connected(&self) -> bool {
        self.connected.load(Ordering::SeqCst)
    }

    pub fn set_connected(&self, on: bool) {
        self.connected.store(on, Ordering::SeqCst);
    }

    fn take_pending(&self) -> Vec<Vec<u8>> {
        let mut q = match self.pending.lock() {
            Ok(q) => q,
            Err(p) => p.into_inner(),
        };
        q.drain(..).collect()
    }
}

impl Link for BtleLink {
    fn send(&mut self, frame: &[u8]) -> Result<(), LinkError> {
        if !self.is_connected() {
            return Err(LinkError::Disconnected);
        }
        match self.pending.lock() {
            Ok(mut q) => q.push_back(frame.to_vec()),
            Err(p) => p.into_inner().push_back(frame.to_vec()),
        }
        Ok(())
    }

    fn incoming(&mut self) -> Option<Vec<u8>> {
        let mut q = match self.inbox.lock() {
            Ok(q) => q,
            Err(p) => p.into_inner(),
        };
        // inbox 里存的是「每次通知的原始分片」，一次返回一片（与 Windows 侧同构），
        // 拼帧由 edifier_core::frame 负责。
        q.pop_front()
    }

    fn is_connected(&self) -> bool {
        self.connected.load(Ordering::SeqCst)
    }
}

// ---------------------------------------------------------------- 桥调用

#[derive(Debug, Deserialize)]
struct DeviceDto {
    address: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    rssi: Option<i16>,
}

#[derive(Debug, Deserialize)]
struct ScanReply {
    #[serde(default)]
    devices: Vec<DeviceDto>,
}

#[derive(Debug, Deserialize)]
struct ConnectReply {
    #[serde(default)]
    name: String,
}

#[derive(Debug, Deserialize)]
struct DrainReply {
    #[serde(default)]
    chunks: Vec<String>,
}

#[derive(Serialize)]
struct ScanArgs {
    #[serde(rename = "durationMs")]
    duration_ms: u64,
}

#[derive(Serialize)]
struct ConnectArgs {
    address: String,
}

#[derive(Serialize)]
struct WriteArgs {
    data: String,
}

fn call<T: serde::de::DeserializeOwned>(command: &str, payload: impl Serialize) -> Result<T, String> {
    let handle = bridge().ok_or_else(|| "Android BLE 桥尚未注册（插件初始化失败）".to_string())?;
    handle
        .run_mobile_plugin::<T>(command, payload)
        .map_err(|e| format!("蓝牙桥调用 {command} 失败：{e}"))
}

fn hex_upper(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02X}")).collect()
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    let t = text.trim();
    if t.len() % 2 != 0 {
        return None;
    }
    let mut out = Vec::with_capacity(t.len() / 2);
    let bytes = t.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let hi = (bytes[i] as char).to_digit(16)?;
        let lo = (bytes[i + 1] as char).to_digit(16)?;
        out.push(((hi << 4) | lo) as u8);
        i += 2;
    }
    Some(out)
}

/// 把 `CC:14:BC:1E:96:0E` 解析成 u64（与 Windows 侧 `parse_mac` 语义一致）。
fn parse_mac(text: &str) -> Option<u64> {
    let digits: String = text.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    if digits.len() != 12 {
        return None;
    }
    u64::from_str_radix(&digits, 16).ok()
}

/// 把一条 V1 线帧拆成 `(opcode, payload)`。
fn split_v1(frame: &[u8]) -> Option<(u8, Vec<u8>)> {
    if frame.len() < 5 || frame[0] != 0xAA {
        return None;
    }
    let len = frame[1] as usize;
    if len == 0 || frame.len() < len + 3 {
        return None;
    }
    Some((frame[2], frame[3..3 + len - 1].to_vec()))
}

/// 把设备回包 `BB | len | opcode | payload | crc` 重组成带 BB 头的完整线帧。
///
/// 必须按 BB 头重算校验和：直接把 AA 改 BB 会被 `FrameAssembler` 整帧丢弃
/// （AGENTS.md §7）。`len` 覆盖 opcode + payload。
fn to_v1_wire(opcode: u8, payload: &[u8]) -> Vec<u8> {
    let mut body = vec![0xBBu8, payload.len() as u8 + 1, opcode];
    body.extend_from_slice(payload);
    let csum = edifier_core::frame::v1_checksum(&body);
    body.push((csum >> 8) as u8);
    body.push((csum & 0xFF) as u8);
    body
}

/// 从累积缓冲里切出完整一帧 `(opcode, payload)`；不足一帧返回 `None`。
fn take_reply(buffer: &mut Vec<u8>) -> Option<(u8, Vec<u8>)> {
    // 丢掉前导噪声：重连后偶尔会收到上一会话的残片。
    if buffer.first().is_some_and(|b| *b != 0xBB) {
        match buffer.iter().position(|b| *b == 0xBB) {
            Some(pos) => {
                buffer.drain(..pos);
            }
            None => {
                buffer.clear();
                return None;
            }
        }
    }
    if buffer.len() < 3 {
        return None;
    }
    let len = buffer[1] as usize;
    if len == 0 {
        buffer.drain(..1);
        return None;
    }
    let total = len + 3; // 头 1 + len 1 + (opcode+payload) len + crc 2
    if buffer.len() < total {
        return None;
    }
    let opcode = buffer[2];
    let payload = buffer[3..1 + len].to_vec();
    buffer.drain(..total);
    Some((opcode, payload))
}

/// 发一轮待发帧，把回包喂给会话。返回成功的条数。
pub async fn flush(link: BtleLink, session: &mut edifier_core::Session<BtleLink>) -> usize {
    let mut ok = 0usize;
    for frame in link.take_pending() {
        let Some((opcode, _payload)) = split_v1(&frame) else {
            eprintln!("[android] 待发帧无法解析：{}", hex_upper(&frame));
            continue;
        };
        let within = if opcode == edifier_core::opcodes::LDAC_STATE_SET {
            LDAC_SET_WINDOW
        } else {
            REPLY_WINDOW
        };
        if let Err(e) = call::<serde_json::Value>(
            "write",
            WriteArgs {
                data: hex_upper(&frame),
            },
        ) {
            eprintln!("[android] 0x{opcode:02X} 写失败：{e}");
            link.set_connected(false);
            break;
        }

        let deadline = Instant::now() + within;
        let mut buffer: Vec<u8> = Vec::new();
        let mut wire: Option<Vec<u8>> = None;
        while Instant::now() < deadline {
            tokio::time::sleep(DRAIN_TICK).await;
            match call::<DrainReply>("drain", serde_json::json!({})) {
                Ok(reply) => {
                    for chunk in reply.chunks {
                        if let Some(bytes) = unhex(&chunk) {
                            buffer.extend_from_slice(&bytes);
                        }
                    }
                }
                Err(e) => {
                    eprintln!("[android] drain 失败：{e}");
                    break;
                }
            }
            while let Some((got_op, payload)) = take_reply(&mut buffer) {
                if got_op == opcode {
                    wire = Some(to_v1_wire(got_op, &payload));
                    break;
                }
                // 别的 opcode 的迟到回包/异步通知：照样交给会话，不丢。
                session.push_rx(&to_v1_wire(got_op, &payload));
            }
            if wire.is_some() {
                break;
            }
        }

        match wire {
            Some(w) => {
                session.push_rx(&w);
                ok += 1;
            }
            None => {
                eprintln!(
                    "[android] 0x{opcode:02X} 等回包超时（{} ms）",
                    within.as_millis()
                );
                // 与 Windows 同一策略：一条命令等不到回包就判链路可疑，交给上层重连。
                link.set_connected(false);
                break;
            }
        }
    }
    ok
}

// ---------------------------------------------------------------- Engine

pub struct Engine;

impl Engine {
    pub async fn new() -> Result<Self, String> {
        if bridge().is_none() {
            return Err(String::from(
                "Android 蓝牙桥未注册：插件 tauri-plugin-blebridge 初始化失败",
            ));
        }
        Ok(Self)
    }

    pub async fn scan(&self, duration_ms: u64) -> Result<Vec<FoundDevice>, String> {
        let reply: ScanReply = call(
            "scan",
            ScanArgs {
                duration_ms: duration_ms.max(1000),
            },
        )?;
        Ok(reply
            .devices
            .into_iter()
            .map(|d| {
                // 是否漫步者：与 Windows 侧同口径（前缀 EDIF 或含 EDIFIER）。
                let upper = d.name.to_uppercase();
                let known = upper.starts_with("EDIF") || upper.contains("EDIFIER");
                FoundDevice {
                    mac: d.address.clone(),
                    address: d.address.clone(),
                    name: if d.name.trim().is_empty() {
                        format!("未命名设备 {}", d.address)
                    } else {
                        d.name.clone()
                    },
                    rssi: d.rssi,
                    known,
                    // 方言/加密位在厂商数据里；W820NB 双金标实测 V1/0。
                    // 其它型号要解析厂商数据后再定（AGENTS.md §8 未验证项）。
                    dialect_v2: false,
                    encryption: 0,
                }
            })
            .collect())
    }

    pub async fn connect(&self, address: &str) -> Result<(BtleLink, Dialect, u8, String), String> {
        let mac = parse_mac(address).ok_or_else(|| format!("地址格式不认识：{address}"))?;
        let reply: ConnectReply = call(
            "connect",
            ConnectArgs {
                address: address.to_string(),
            },
        )?;
        let name = if reply.name.trim().is_empty() {
            String::from("EDIFIER 耳机")
        } else {
            reply.name
        };
        let link = BtleLink {
            mac,
            name: name.clone(),
            connected: Arc::new(AtomicBool::new(true)),
            pending: Arc::new(Mutex::new(VecDeque::new())),
            inbox: Arc::new(Mutex::new(VecDeque::new())),
        };
        Ok((link, Dialect::V1, 0, name))
    }

    pub async fn disconnect(&self, _address: &str) {
        if let Err(e) = call::<serde_json::Value>("disconnect", serde_json::json!({})) {
            eprintln!("[android] 断开失败：{e}");
        }
    }
}
