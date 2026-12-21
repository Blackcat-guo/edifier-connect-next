//! Windows 传输层：**BLE GATT（首选）** + 漫步者自定义 SPP（回退）。
//!
//! ## 两条件通道的真实能力（真机实测 2026-10-22，W820NB 双金标 `CC14BC1E960E`）
//! - **插着 USB 线（有线音频在用）**：经典链路 `fConnected=false`，RFCOMM 报
//!   `0x8007277C`，COM5 打开超时；**但 BLE 广播仍在**（`EDIFIER BLE`，RSSI −64dBm），
//!   `BluetoothLEDevice` 直连 GATT 可读可写，`0xD8` 有完整回包。
//!   → 这种情况必须走 BLE。
//! - **没插线**：经典 SPP `00002ffe-…` 每条命令单开会话就能拿到回包；
//!   BLE 广播也在，但 SPP 往返更快。
//! 所以 [`Engine::connect`] 先 BLE、失败再 SPP。
//!
//! ## SPP 一个会话只回应第一条命令
//! 真机实测：同一会话连发 3 条 `0xD0` 只有第 1 条回包，把两条帧拼进一次 write 也一样；
//! 而每条命令单开会话时 `0xD8`/`0xD0`/`0xC9`/`0x48`/`0xC1` 全部正常回 `BB` 帧。
//! 因此 SPP 路径**不维持长连接**：`BtleLink` 只保存待发/收件队列，真正的
//! 「开会话 → 写一条 → 读回包 → 关会话」由 [`flush`] 完成。
//!
//! ## WinRT 异步不是 Send
//! `winble` 的 async 函数会跨 await 持有 `IAsyncOperation`（非 `Send`），不能直接放进
//! Tauri 命令 / `spawn` 的 future。本文件把这类调用统一丢进 `spawn_blocking`，在那边
//! 建单线程运行时跑完，只把纯数据带回来（与 `winble::rfcomm::request_isolated` 同一手法）。
//!
//! 协议语义全部在 `edifier-core`（分帧、校验、解析），本文件只搬字节。

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use edifier_core::link::{Link, LinkError};
use edifier_core::Dialect;
use serde::Serialize;

/// 一条命令等回包的上限。真机回包在 100ms 内到达；留 2.5s 是为了容忍
/// 设备限流后的连接重试（实测错误码 `0x8007277C`）。
const REPLY_WINDOW: Duration = Duration::from_millis(2500);
/// 连接时扫 BLE 广播的时长。
///
/// 广播是否出现取决于耳机当前状态（本机实测）：
/// - 插着 USB-C、音频走 USB 时，3s 内必然扫到；
/// - 纯蓝牙听歌时，LE 广播又稀又弱（实测 22s 窗口才见到一包，rssi −76；10s 窗口常常
///   一条都没有），漏了就只能退到经典 SPP，而 SPP 建链要 15s 量级。
///
/// 所以连接时用**一次长扫**（不是多轮短扫）：`BluetoothLEAdvertisementWatcher` 每次新建
/// 都要无线电预热，扫描前 1–2s 基本收不到包，拆成 3s 一轮等于白等 4 次预热。

/// 连接时那一次长扫的时长（见上方注释：多轮短扫会被预热吃掉）。
const CONNECT_SCAN_MS: u64 = 18000;

/// 扫描结果条目（序列化给前端）。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FoundDevice {
    /// 设备标识；这里就是 MAC 字符串，前端原样回传给 `connect_device`。
    pub address: String,
    pub name: String,
    /// SPP 通道没有 RSSI；`None` 表示未测到信号强度，不编造数值。
    pub rssi: Option<i16>,
    /// 能出现在列表里就说明系统里有该端点（已配对/已登记）。
    pub known: bool,
    /// V2 方言在本机实测**无回包**，固定 false，见模块注释。
    pub dialect_v2: bool,
    /// 加密档字节（0 = 不加密；真机 V1 帧明文收发）。
    pub encryption: u8,
    pub mac: Option<String>,
}

/// 链路类型。两种都在本机实测可用，选择规则见 [`Engine::connect`]。
enum Mode {
    /// 常连接 GATT（BLE）。**插着 USB 线时只有它还能用**：本机实测插线后经典链路
    /// `fConnected=false`、RFCOMM 报 0x8007277C、COM5 打开超时，而 BLE 广播与 GATT
    /// 读写一切正常。
    Gatt(Arc<winble::Link>),
    /// 每条命令单独开一次 RFCOMM 会话（经典 SPP）。耳机未插线时更快。
    Spp,
}

/// 会话式链路：写入进 `pending`，收到的字节进 `incoming`。
#[derive(Clone)]
pub struct BtleLink {
    mac: u64,
    mode: Arc<Mode>,
    pending: Arc<Mutex<VecDeque<Vec<u8>>>>,
    incoming: Arc<Mutex<VecDeque<u8>>>,
    connected: Arc<AtomicBool>,
}

impl BtleLink {
    pub fn mac(&self) -> u64 {
        self.mac
    }

    pub(crate) fn take_pending(&self) -> Vec<Vec<u8>> {
        self.pending.lock().unwrap().drain(..).collect()
    }

    fn feed(&self, bytes: &[u8]) {
        self.incoming.lock().unwrap().extend(bytes.iter().copied());
    }

    pub fn set_connected(&self, on: bool) {
        self.connected.store(on, Ordering::SeqCst);
    }
}

impl Link for BtleLink {
    fn send(&mut self, frame: &[u8]) -> Result<(), LinkError> {
        if !self.connected.load(Ordering::SeqCst) {
            return Err(LinkError::Disconnected);
        }
        self.pending.lock().unwrap().push_back(frame.to_vec());
        Ok(())
    }

    fn incoming(&mut self) -> Option<Vec<u8>> {
        let mut q = self.incoming.lock().unwrap();
        if q.is_empty() {
            None
        } else {
            Some(q.drain(..).collect())
        }
    }

    fn is_connected(&self) -> bool {
        self.connected.load(Ordering::SeqCst)
    }
}

/// 把一条 V1 线帧拆成 `(opcode, payload)`：`AA | len | opcode | payload | crc_hi | crc_lo`。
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

/// 把设备回包重组成 `BB` 开头的 V1 线帧，交给 `FrameAssembler` 走统一解析路径。
fn to_v1_wire(opcode: u8, payload: &[u8]) -> Vec<u8> {
    // 注意：校验和必须按 **BB 头**重算。直接把 AA 帧的首字节改成 BB 会让 CRC 失配，
    // 于是 `FrameAssembler` 把每一帧都当坏帧丢弃（曾经的表现是「flush 成功 4 条，
    // 但快照全空」）。
    let mut sum: u16 = 0x2019;
    let mut wire = vec![0xBBu8, (payload.len() + 1) as u8, opcode];
    wire.extend_from_slice(payload);
    for b in &wire {
        sum = sum.wrapping_add(*b as u16);
    }
    wire.push((sum >> 8) as u8);
    wire.push((sum & 0xFF) as u8);
    wire
}

/// 建一个单线程运行时（在 `spawn_blocking` 的线程里用）。
fn local_runtime() -> Result<tokio::runtime::Runtime, String> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| format!("建单线程运行时失败：{e}"))
}

/// 扫一遍 BLE 广播（线程外跑，只带回纯数据）。
async fn adv_scan(millis: u64) -> Vec<winble::Adv> {
    tokio::task::spawn_blocking(move || match local_runtime() {
        Ok(rt) => rt.block_on(winble::watch_advertisements(millis)),
        Err(e) => {
            eprintln!("[ble] {e}");
            Vec::new()
        }
    })
    .await
    .unwrap_or_default()
}

/// 建 GATT 常连接（线程外跑完再把 `Link` 带回来）。
async fn gatt_connect(mac: u64) -> Result<winble::Link, String> {
    tokio::task::spawn_blocking(move || -> Result<winble::Link, String> {
        let rt = local_runtime()?;
        rt.block_on(async move {
            // 先按地址直取（设备在广播时最可靠）；拿不到再走「系统已登记的 LE 记录」。
            // 后者不要求设备正在广播——耳机被连上后常常停掉广播，这条是兜底。
            match winble::Link::connect_edifier(mac).await {
                Ok(l) => Ok(l),
                Err(first) => match winble::Link::connect_paired(mac).await {
                    Ok(l) => Ok(l),
                    Err(second) => Err(format!(
                        "BLE 建链失败（{}）：按地址 {first}；按已配对记录 {second}",
                        winble::format_mac(mac)
                    )),
                },
            }
        })
    })
    .await
    .map_err(|e| format!("建链任务失败：{e}"))?
}

/// GATT 上发一帧并等回包，返回原始 `BB` 线帧（分多条通知时直接拼接，装配器能处理）。
async fn gatt_roundtrip(
    link: Arc<winble::Link>,
    frame: Vec<u8>,
    within: Duration,
) -> Result<Vec<u8>, String> {
    tokio::task::spawn_blocking(move || -> Result<Vec<u8>, String> {
        let rt = local_runtime()?;
        rt.block_on(async move {
            link.send(&frame)
                .await
                .map_err(|e| format!("写入失败：{e}"))?;
            let deadline = std::time::Instant::now() + within;
            let mut acc: Vec<u8> = Vec::new();
            loop {
                tokio::time::sleep(Duration::from_millis(40)).await;
                for chunk in link.drain() {
                    acc.extend_from_slice(&chunk);
                }
                if !acc.is_empty() {
                    return Ok(acc);
                }
                if std::time::Instant::now() >= deadline {
                    return Err("等回包超时".to_string());
                }
            }
        })
    })
    .await
    .map_err(|e| format!("往返任务失败：{e}"))?
}

/// 回包超时不是「链路死了」。
///
/// 本机实测（2026-10-27）：W820NB 的 `0x91`/`0x48` **写出成功但没有回包**。
/// 旧逻辑把所有 Err 一律判死链，于是连上后补查高清档位 → 超时 → 链路被判死 →
/// 后台重连，表现就是「刚连上又不稳」，而设备其实一直在线。
/// 只有**写入层面**的错误（HRESULT、拒绝、未成功）才说明链路坏了。
///
/// 两种超时文案：BLE `等回包超时`；经典 SPP `设备没有回应 0xXX（…ms 内无回包）`。
fn is_reply_timeout(msg: &str) -> bool {
    msg.contains("等回包超时") || msg.contains("没有回应")
}

/// 依次执行待发命令（每条一次会话），把回包塞回收件队列。
///
/// 返回成功条数；失败带操作码写日志，不静默吞掉。连接级失败会断开链路状态，
/// 让上层看到「已断开」而不是一直假装在线。
pub async fn flush(link: BtleLink, session: &mut edifier_core::Session<BtleLink>) -> usize {
    let frames = link.take_pending();
    let (replies, ok, _dead) = send_pending(link, frames).await;
    for wire in replies {
        session.push_rx(&wire);
    }
    ok
}

/// 全局收发串行锁。
///
/// 为什么必须有：命令路径（`flush_now`）与后台泵（`send_pending`）现在都可能发起收发，
/// 而 BLE 回包没有操作码关联（先到的字节算谁的说不准）。两条并发收发会互相抢回包，
/// 表现是「点了模式，界面跳到别的档位」或「命令明明生效了却报超时」。
/// 串行化之后任何时刻只有一条收发在飞，回包归属才是确定的。
static FLUSH_GATE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// 只做线上收发，不碰会话：把给定帧发出去、把回包按到达顺序收集回来。
///
/// 单独拆出来是为了让调用方**不必在持有会话锁的情况下等网络**。
/// 旧写法把 `flush` 放在会话锁里，一条超时命令（2.5 s）就会把 `get_state`、
/// 所有按钮点击一起堵在后面——用户看到的就是「点了半天才动」。
///
/// 返回 `(回包列表, 成功条数, 是否判死链)`。
pub async fn send_pending(link: BtleLink, frames: Vec<Vec<u8>>) -> (Vec<Vec<u8>>, usize, bool) {
    let _serial = FLUSH_GATE.lock().await;
    let mac = link.mac();
    let mut replies = Vec::new();
    let mut ok = 0;
    for frame in frames {
        // 逐字节拼字符串只在调试时才做：正式版每条命令都这样格式化会白烧 CPU。
        if trace_frames() {
            eprintln!("[flush] 发 {} 字节 {}", frame.len(), hex(&frame));
        }
        let Some((opcode, payload)) = split_v1(&frame) else {
            eprintln!("[spp] 待发帧无法解析：{}", hex(&frame));
            continue;
        };
        let within = REPLY_WINDOW;
        let reply = match &*link.mode {
            Mode::Gatt(l) => gatt_roundtrip(l.clone(), frame.clone(), within).await,
            Mode::Spp => {
                winble::rfcomm::request_isolated(mac, opcode, &payload, within)
                    .await
                    .map(|r| to_v1_wire(r.opcode, &r.payload))
                    .map_err(|e| e.0)
            }
        };
        match reply {
            Ok(wire) => {
                if trace_frames() {
                    eprintln!("[flush] 0x{opcode:02X} 回 {} 字节", wire.len());
                }
                replies.push(wire);
                ok += 1;
            }
            Err(e) => {
                if is_reply_timeout(&e) {
                    // 设备没回包 ≠ 链路死了：继续发后面的命令，别把整条队列堵死。
                    eprintln!("[link] 0x{opcode:02X} 无回包（不判死链，继续）：{e}");
                    continue;
                }
                eprintln!("[link] 0x{opcode:02X} 失败：{e}");
                // 写失败一律判定链路已死，而不是只认几种文案。
                //
                // 本机实测（2026-10-23 02:20）：切音频编码档位后耳机重配音频链路，
                // 之后每次写都报 `HRESULT(0x80000013)`（该对象已关闭）。旧逻辑只匹配
                // 「连不上/拒绝/未成功」，这条文案不在其中 → `is_connected()` 恒真 →
                // 泵循环以为一切正常，既不重建链路也不通知前端，界面就成了「连着但点不动」。
                // 一条命令一次会话的设计下，一次写失败等于这条会话废了，必须立刻标记断链。
                link.set_connected(false);
                return (replies, ok, true);
            }
        }
    }
    (replies, ok, false)
}

/// 是否打印逐帧收发字节。
///
/// 默认关：泵循环每 300ms 就可能发命令，正式版逐字节格式化会一直占 CPU。
/// 排障时设环境变量 `EDC_TRACE=1` 打开，行为与以前一致。
fn trace_frames() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("EDC_TRACE").is_some_and(|v| !v.is_empty() && v != "0"))
}

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// 解析 `0xC8` 回包里的 MAC（`BB | len | C8 | 6 字节 | crc2`）。
///
/// 回包可能带 1 字节长度前缀之类的差异，所以两种位置都试：载荷前 6 字节，
/// 或跳过 1 字节后的 6 字节。读不出合法 MAC 就返回 `None`（不猜）。
fn parse_mac_reply(wire: &[u8]) -> Option<String> {
    if wire.len() < 9 || wire[0] != 0xBB || wire[2] != edifier_core::opcodes::MAC_QUERY {
        return None;
    }
    let payload_end = wire.len() - 2;
    let body = &wire[3..payload_end];
    for skip in 0..=1usize {
        if body.len() >= skip + 6 {
            let mac = &body[skip..skip + 6];
            if mac.iter().any(|b| *b != 0) {
                return Some(
                    mac.iter()
                        .map(|b| format!("{b:02X}"))
                        .collect::<Vec<_>>()
                        .join(":"),
                );
            }
        }
    }
    None
}


/// 传输引擎：列端点 + 建链。真正的往返在 [`flush`] 里。
pub struct Engine;

impl Engine {
    pub async fn new() -> Result<Self, String> {
        // 自定义 SPP 不需要初始化适配器。
        Ok(Engine)
    }

    /// 列出可连目标：BLE 广播里带名字的设备 + 系统里登记过的 SPP 端点。
    ///
    /// 两条路都要列，因为它们对应两种现实状态：耳机没插线时经典链路在、BLE 广播也在；
    /// **插着 USB 线时经典链路是断的，只剩 BLE 广播**（本机实测）。
    pub async fn scan(&self, duration_ms: u64) -> Result<Vec<FoundDevice>, String> {
        let mut out = Vec::new();
        let seen_mac = |out: &Vec<FoundDevice>, mac: &str| out.iter().any(|d| d.address == mac);

        // 1) BLE 广播（带 RSSI，可未连接）
        for adv in adv_scan(duration_ms).await {
            let mac = winble::format_mac(adv.mac);
            if seen_mac(&out, &mac) {
                continue;
            }
            let name = if adv.name.is_empty() {
                format!("未命名设备 {}", mac)
            } else {
                adv.name.clone()
            };
            out.push(FoundDevice {
                address: mac.clone(),
                name,
                rssi: Some(adv.rssi),
                known: true,
                dialect_v2: false,
                // 广播里的加密档在厂商数据尾部；这里不解析就当 0（V1 明文），connect 会实测确认。
                encryption: 0,
                mac: Some(mac),
            });
        }

        // 2) 经典 SPP 端点（已配对/已登记）
        let list = winble::rfcomm::list_edifier_spp().await;
        for (id, service_name) in list {
            let Some(mac_u64) = winble::rfcomm::mac_from_device_id(&id) else {
                eprintln!("[spp] 跳过无法解析 MAC 的端点：{id}");
                continue;
            };
            let mac = winble::format_mac(mac_u64);
            if seen_mac(&out, &mac) {
                continue;
            }
            eprintln!("[spp] 端点 id={id}");
            out.push(FoundDevice {
                address: mac.clone(),
                name: if service_name.is_empty() {
                    format!("未命名设备 {}", mac)
                } else {
                    service_name
                },
                rssi: None,
                known: true,
                dialect_v2: false,
                encryption: 0,
                mac: Some(mac),
            });
        }
        Ok(out)
    }

    /// 建链：**先 BLE，后经典 SPP**。
    ///
    /// 顺序不能反：插着 USB 线（有线音频在用）时经典链路整套失效，而 BLE 仍然可用；
    /// 反过来只会在「用户插着线」时永远连不上。两种方式都先用一条 `0xD8` 验证通道，
    /// 不可用就报错，不让前端进入假「已连接」。
    pub async fn connect(&self, address: &str) -> Result<(BtleLink, Dialect, u8, String), String> {
        let mac = winble::parse_mac(address)
            .ok_or_else(|| format!("地址无法解析成 MAC：{address}"))?;
        // 快路径：Windows 已经用经典蓝牙连着这副耳机（在放音乐）时，RFCOMM 建链
        // 只要几百毫秒；而 BLE 广播在这种状态下经常稀疏甚至扫不到，按下面的两轮
        // 扫描顺序会先白等 26 s。用户 2026-12-21 问「有没有快速连接的方法」，
        // 这条是最有效的：连着经典链路就直连 SPP，失败再退回扫描。
        if winble::rfcomm::classic_connected(mac) == Some(true) {
            match Self::connect_spp(mac, address).await {
                Ok(v) => {
                    eprintln!("[link] 经典链路已连接，走 SPP 快路径建链成功");
                    return Ok(v);
                }
                Err(e) => {
                    eprintln!("[link] 经典链路已连接但 SPP 建链失败（{e}），改走 BLE 扫描");
                }
            }
        }
        // BLE 优先，最多试两轮。
        //
        // 为什么重试而不是一次定生死：用户报「BLE 通道老是不可用」，而失败原因几乎都是
        // 「这一轮广播里没扫到它」——耳机可能刚开机、刚被手机释放、刚写完 LDAC 档位在重配
        // 音频链路，广播都是断续的。第一轮 18 s 长扫（无线电预热要几秒，短扫必空），
        // 第二轮 8 s 并隔 1.2 s，两轮都没有才退回经典 SPP。
        let mut ble_err = String::new();
        for (round, scan_ms) in [(1u8, CONNECT_SCAN_MS), (2u8, 8000u64)] {
            match Self::connect_ble(mac, scan_ms).await {
                Ok(v) => return Ok(v),
                Err(e) => {
                    eprintln!("[link] BLE 第 {round} 轮失败（扫 {scan_ms} ms）：{e}");
                    ble_err = e;
                    if round == 1 {
                        tokio::time::sleep(Duration::from_millis(1200)).await;
                    }
                }
            }
        }
        eprintln!("[link] BLE 两轮都不可用（{ble_err}），改用经典 SPP");
        Self::connect_spp(mac, address).await
    }

    /// BLE 路径：广播里找漫步者设备 → 自动发现厂商服务 → `0xD8` 验证。
    ///
    /// 广播地址**未必等于**本机登记的经典 MAC（本机实测经典 `CC:14:BC:1E:96:0E`
    /// 而广播 `CC:14:B0:1E:96:0E`，只差一个字节），所以不能只按 MAC 认人。做法是：
    /// 先按 MAC/名字收集候选，再逐个连上去问 `0xC8`（设备自报 MAC），对得上才算数。
    async fn connect_ble(mac: u64, scan_ms: u64) -> Result<(BtleLink, Dialect, u8, String), String> {
        // 长扫，理由见 [`CONNECT_SCAN_MS`] 的注释（短扫会被无线电预热吃掉）。
        let advs = adv_scan(scan_ms).await;
        let mut candidates: Vec<u64> = advs
            .iter()
            // 名字只认前缀 `EDIF`：本机实测同一只耳机在不同状态下广播名不同——
            // 插线时是 `EDIFIER BLE`，纯蓝牙时是 `edif`（2026-10-23 02:5x 实测）。
            // 只匹配 `EDIFIER` 会把正在广播的耳机漏掉，然后误报「没有设备」。
            .filter(|a| a.mac == mac || a.name.to_uppercase().contains("EDIF"))
            .map(|a| a.mac)
            .collect();
        candidates.dedup();
        // 精确 MAC 命中的排前面，其余按广播顺序。
        candidates.sort_by_key(|m| if *m == mac { 0 } else { 1 });
        if candidates.is_empty() {
            return Err("广播里没有找到漫步者设备".to_string());
        }

        let mut last = String::new();
        for le_mac in candidates.into_iter().take(3) {
            let link = match gatt_connect(le_mac).await {
                Ok(l) => Arc::new(l),
                Err(e) => {
                    last = e;
                    continue;
                }
            };
            // 认人：`0xC8` 回包是**设备自报的 MAC**，以它为准。
            //
            // 为什么不能拿广播地址去比对：本机实测经典 `CC:14:BC:1E:96:0E`、广播
            // `CC:14:B0:1E:96:0E`，差一个字节；用广播地址当「期望值」会把真设备判成
            // 冒牌货（2026-10-23 01:05 就是这样把自己拦在门外的）。
            let mut device_mac = le_mac;
            match gatt_roundtrip(
                link.clone(),
                winble::rfcomm::encode_v1(edifier_core::opcodes::MAC_QUERY, &[]),
                REPLY_WINDOW,
            )
            .await
            {
                Ok(w) => match parse_mac_reply(&w).as_deref().and_then(winble::parse_mac) {
                    Some(rep) => {
                        if rep != le_mac {
                            eprintln!(
                                "[ble] 广播地址 {} 自报 MAC 为 {}，按自报 MAC 记录身份",
                                winble::format_mac(le_mac),
                                winble::format_mac(rep)
                            );
                        }
                        device_mac = rep;
                    }
                    None => eprintln!(
                        "[ble] {} 的 0xC8 回包读不出 MAC，先按广播地址继续",
                        winble::format_mac(le_mac)
                    ),
                },
                Err(e) => {
                    // 读不到自报 MAC 时无法确认身份，但也不该因此拒连：
                    // 记日志，继续用 0xD8 能力位回包做可用性验证。
                    eprintln!("[ble] {} 未回 0xC8（{e}），改按 0xD8 验证", winble::format_mac(le_mac));
                }
            }
            let wire = gatt_roundtrip(
                link.clone(),
                winble::rfcomm::encode_v1(edifier_core::opcodes::DEVICE_FUNCTION_QUERY, &[]),
                REPLY_WINDOW,
            )
            .await
            .map_err(|e| format!("BLE 通道没有回能力位数据：{e}"))?;
            let (dialect, enc) = Self::snapshot_from(&wire)?;
            let ble = BtleLink {
                mac: device_mac,
                mode: Arc::new(Mode::Gatt(link)),
                pending: Arc::new(Mutex::new(VecDeque::new())),
                incoming: Arc::new(Mutex::new(VecDeque::new())),
                connected: Arc::new(AtomicBool::new(true)),
            };
            ble.feed(&wire);
            let name = Self::query_name(device_mac, &ble).await;
            return Ok((ble, dialect, enc, name));
        }
        Err(if last.is_empty() {
            "BLE 通道没有可用设备".to_string()
        } else {
            last
        })
    }

    /// 经典 SPP 路径：每条命令一次会话。
    async fn connect_spp(mac: u64, address: &str) -> Result<(BtleLink, Dialect, u8, String), String> {
        let probe = winble::rfcomm::request_isolated(
            mac,
            edifier_core::opcodes::DEVICE_FUNCTION_QUERY,
            &[],
            REPLY_WINDOW,
        )
        .await
        .map_err(|e| format!("连不上耳机的控制通道（{address}）：{e}"))?;
        if probe.payload.is_empty() {
            return Err("耳机的控制通道没有回能力位数据，无法确定型号能力".into());
        }
        let link = BtleLink {
            mac,
            mode: Arc::new(Mode::Spp),
            pending: Arc::new(Mutex::new(VecDeque::new())),
            incoming: Arc::new(Mutex::new(VecDeque::new())),
            connected: Arc::new(AtomicBool::new(true)),
        };
        link.feed(&to_v1_wire(probe.opcode, &probe.payload));
        let name = Self::query_name(mac, &link).await;
        Ok((link, Dialect::V1, 0, name))
    }

    /// 从能力位回包推断方言与加密档（`BB` 帧本身不带这两个字段，V1 帧明文）。
    fn snapshot_from(wire: &[u8]) -> Result<(Dialect, u8), String> {
        if wire.len() < 4 || wire[0] != 0xBB {
            return Err(format!("回包不是 BB 帧：{}", hex(wire)));
        }
        Ok((Dialect::V1, 0))
    }

    /// 型号名：`0xC9` 回包是 UTF-8（真机为 `EDIFIER BLE`）。失败不算错误，留空。
    async fn query_name(mac: u64, link: &BtleLink) -> String {
        let frame = winble::rfcomm::encode_v1(edifier_core::opcodes::NAME_QUERY, &[]);
        let wire = match &*link.mode {
            Mode::Gatt(l) => gatt_roundtrip(l.clone(), frame.clone(), REPLY_WINDOW).await,
            Mode::Spp => winble::rfcomm::request_isolated(
                mac,
                edifier_core::opcodes::NAME_QUERY,
                &[],
                REPLY_WINDOW,
            )
            .await
            .map(|r| to_v1_wire(r.opcode, &r.payload))
            .map_err(|e| e.0),
        };
        match wire {
            Ok(w) => {
                // BB | len | opcode | payload | crc2
                if w.len() > 5 && w[2] == edifier_core::opcodes::NAME_QUERY {
                    let end = w.len() - 2;
                    String::from_utf8_lossy(&w[3..end]).trim().to_string()
                } else {
                    String::new()
                }
            }
            Err(_) => String::new(),
        }
    }

    pub async fn disconnect(&self, _address: &str) {
        // GATT 常连接在 `BtleLink` 释放时关闭；SPP 每条命令自带会话，没有常连接可断。
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_mac_comes_from_the_second_half_of_the_id() {
        // 真实 Id（本机实测）：第一段是本机适配器 MAC，尾部 GUID 里还有 `edfedfedfedf`
        // 这种伪 MAC，早先按「整串找 12 位十六进制」会解析错。
        let id = "Bluetooth#Bluetooth3c:9c:0f:80:46:01-cc:14:bc:1e:96:0e#RFCOMM:00000000:{edf00000-edfe-dfed-fedf-edfedfedfedf}";
        assert_eq!(
            winble::rfcomm::mac_from_device_id(id),
            Some(0xCC14BC1E960E)
        );
        assert_eq!(winble::rfcomm::mac_from_device_id("Bluetooth#nothing"), None);
    }

    #[test]
    fn reply_timeouts_are_not_link_failures() {
        // 本机 W820NB 的 0x91/0x48 就是「写成功、无回包」；不能因此把链路判死。
        assert!(is_reply_timeout("等回包超时"));
        assert!(is_reply_timeout(
            "设备没有回应 0x91（2500ms 内无回包）"
        ));
        // 真正的写失败必须继续走「判死链 + 自动重连」。
        assert!(!is_reply_timeout("写入失败：HRESULT(0x80000013)"));
        assert!(!is_reply_timeout("写入被取消"));
        assert!(!is_reply_timeout("连不上"));
    }

    #[test]
    fn split_and_rewrap_is_accepted_by_the_assembler() {
        let wire = winble::rfcomm::encode_v1(0xD0, &[]);
        let (op, payload) = split_v1(&wire).expect("应能拆出 opcode");
        assert_eq!(op, 0xD0);
        assert!(payload.is_empty());

        // 回包帧是 BB 头，CRC 必须按 BB 重算——这条断言正是为了锁住那个缺陷：
        // 直接把 AA 改 BB 会让每帧都被 `FrameAssembler` 当坏帧丢弃。
        let back = to_v1_wire(op, &payload);
        assert_eq!(back[0], 0xBB);
        let mut asm = edifier_core::frame::FrameAssembler::new();
        asm.push(&back);
        let frame = asm
            .try_next(Dialect::V1, 0)
            .expect("CRC 应校验通过")
            .expect("应解出一帧");
        assert_eq!(frame.header, 0xBB);
        assert_eq!(frame.opcode, 0xD0);
        assert!(frame.payload.is_empty());
    }
}


