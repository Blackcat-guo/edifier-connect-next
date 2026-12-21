//! 经典蓝牙 RFCOMM 传输层（WinRT），用于连漫步者的**自定义 SPP 服务**。
//!
//! 为什么需要它：W820NB 双金标版被本机经典蓝牙（A2DP/HFP）占用时
//! - 不再广播（12s 扫描零条 Edifier 厂商数据，2026-10-22 实测）
//! - 也拿不到 LE 端点（`BluetoothLEDevice::FromBluetoothAddressAsync` 返回 null）
//! 而官方 App 的控制通道是经典蓝牙 RFCOMM，服务 UUID 写死在
//! `product_connect/connect/spp/SPPManager.java:18`：
//! `EDF00000-EDFE-DFED-FEDF-EDFEDFEDFEDF`（**不是**标准 SPP 的 00001101）。
//! 同一文件 `:320` 用 `createRfcommSocketToServiceRecord(sppUUID)` 建链，
//! `:925` 发送 `commandBean.getRawData()`——即 SPP 上跑的是与 BLE 相同的
//! `AA/BB/CC` 帧（`core::frame` 的 V1/V2 编解码直接复用）。
//!
//! ⚠ 与 BLE 不同，SPP 是**字节流**：一次 read 可能拿到半帧或多帧，
//! 必须由调用方用 `core::frame::FrameAssembler` 重组，不能假设「一次读 = 一帧」。
//!
//! 实现选择：直接用 `IOutputStream::WriteAsync` / `IInputStream::ReadAsync`
//! + `CryptographicBuffer`，不走 `DataWriter`/`DataReader`——后者在 windows 0.62
//! 里没有带流的构造函数（`DataWriter::new()` 是无参的），而 buffer 路线代码更少、
//! 且能精确控制每次读的字节数。

#![cfg(windows)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use windows::core::GUID;
use windows::Devices::Bluetooth::Rfcomm::{RfcommDeviceService, RfcommServiceId};
use windows::Devices::Enumeration::DeviceInformation;
use windows::Networking::Sockets::StreamSocket;
use windows::Security::Cryptography::CryptographicBuffer;
use windows::Storage::Streams::{Buffer, IBuffer, InputStreamOptions};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
use windows_future::{IAsyncAction, IAsyncOperation, IAsyncOperationWithProgress};

/// 漫步者自定义 SPP 服务 UUID（来源见文件头）。
pub const EDIFIER_SPP: GUID = GUID::from_u128(0xEDF00000_EDFE_DFED_FEDF_EDFE_DFED_FEDF);

#[derive(Debug)]
pub struct RfcommError(pub String);

impl std::fmt::Display for RfcommError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for RfcommError {}

type Res<T> = std::result::Result<T, RfcommError>;

fn e(msg: impl Into<String>) -> RfcommError {
    RfcommError(msg.into())
}

fn init_com() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
}

/// 等 WinRT 异步操作。**不要 `.await`**：windows-future 的 `IntoFuture`
/// 在 tokio 工作线程上会秒回 Err(0)——与 BLE 侧同一个坑（见 lib.rs 文件头坑 1）。
async fn wait_op<T: windows::core::RuntimeType + 'static>(op: IAsyncOperation<T>) -> Res<T> {
    use windows_future::AsyncStatus;
    loop {
        match op.Status() {
            Ok(AsyncStatus::Completed) => {
                return op.GetResults().map_err(|x| e(format!("取异步结果失败：{x}")))
            }
            Ok(AsyncStatus::Canceled) => return Err(e("异步操作被取消")),
            Ok(AsyncStatus::Error) => {
                let code = op.ErrorCode().map(|c| c.0).unwrap_or(0);
                return Err(e(format!("异步操作失败：0x{code:08X}")));
            }
            _ => tokio::time::sleep(std::time::Duration::from_millis(15)).await,
        }
    }
}

async fn wait_action(op: IAsyncAction) -> Res<()> {
    use windows_future::AsyncStatus;
    loop {
        match op.Status() {
            Ok(AsyncStatus::Completed) => {
                return op.GetResults().map_err(|x| e(format!("操作失败：{x}")))
            }
            Ok(AsyncStatus::Canceled) => return Err(e("异步操作被取消")),
            Ok(AsyncStatus::Error) => {
                let code = op.ErrorCode().map(|c| c.0).unwrap_or(0);
                return Err(e(format!("异步操作失败：0x{code:08X}")));
            }
            _ => tokio::time::sleep(std::time::Duration::from_millis(15)).await,
        }
    }
}

/// 带进度的异步操作（`WriteAsync`/`ReadAsync` 都是这一族）。
async fn wait_progress<T, P>(op: IAsyncOperationWithProgress<T, P>) -> Res<T>
where
    T: windows::core::RuntimeType + 'static,
    P: windows::core::RuntimeType + 'static,
{
    use windows_future::AsyncStatus;
    loop {
        match op.Status() {
            Ok(AsyncStatus::Completed) => {
                return op.GetResults().map_err(|x| e(format!("取异步结果失败：{x}")))
            }
            Ok(AsyncStatus::Canceled) => return Err(e("异步操作被取消")),
            Ok(AsyncStatus::Error) => {
                let code = op.ErrorCode().map(|c| c.0).unwrap_or(0);
                return Err(e(format!("异步操作失败：0x{code:08X}")));
            }
            _ => tokio::time::sleep(std::time::Duration::from_millis(15)).await,
        }
    }
}

/// 一条已建立的 RFCOMM 链路（字节流语义）。
pub struct RfcommLink {
    socket: StreamSocket,
    out: windows::Storage::Streams::IOutputStream,
    inp: windows::Storage::Streams::IInputStream,
    inbox: Mutex<Vec<u8>>,
    connected: AtomicBool,
    service_name: String,
}

impl RfcommLink {
    /// 按已配对的经典蓝牙地址连漫步者自定义 SPP 服务。
    ///
    /// `mac` 是 48 位整数（`AA:BB:CC:DD:EE:FF` 去掉冒号）。
    pub async fn connect(mac: u64) -> Res<Self> {
        init_com();

        // 1) 先按服务 UUID 找 RFCOMM 服务端点。WinRT 的 selector 会做 SDP 查询，
        //    所以设备必须已与本机配对（本机 W820NB 双金标已配对）。
        let sid = RfcommServiceId::FromUuid(EDIFIER_SPP)
            .map_err(|x| e(format!("构造服务 Id 失败：{x}")))?;
        let selector = RfcommDeviceService::GetDeviceSelector(&sid)
            .map_err(|x| e(format!("取 RFCOMM selector 失败：{x}")))?;
        let list = wait_op(
            DeviceInformation::FindAllAsyncAqsFilter(&selector)
                .map_err(|x| e(format!("枚举 RFCOMM 服务失败：{x}")))?,
        )
        .await?;

        // 2) 只保留地址匹配的那台。DeviceInformation.Id 形如
        //    `Bluetooth#Bluetooth<本地适配器>-<目标 MAC>...`。
        let mut chosen: Option<String> = None;
        let mut service_name = String::new();
        for i in 0..list.Size().unwrap_or(0) {
            let Ok(info) = list.GetAt(i) else { continue };
            let id = info.Id().map(|s| s.to_string()).unwrap_or_default();
            // 只能比「设备那半段」的 MAC，不能在整个 id 里找子串：
            // id 形如 `Bluetooth#Bluetooth3c:9c:0f:80:46:01-cc:14:bc:1e:96:0e#RFCOMM:0:{edf00000-...}`，
            // 前半段是**本机适配器**的 MAC，尾部 GUID 里还含 `edfedfedfedf` 这种伪 MAC。
            // 早先按「整串 contains」比较会全部匹配上，等于没过滤。
            if mac_from_device_id(&id) != Some(mac) {
                continue;
            }
            service_name = info.Name().map(|s| s.to_string()).unwrap_or_default();
            chosen = Some(id);
            break;
        }
        let Some(service_id) = chosen else {
            return Err(e(
                "没有找到该设备的漫步者 SPP 服务（EDF00000-EDFE-DFED-FEDF-EDFEDFEDFEDF）。\
                 可能原因：设备未与本机配对，或固件不暴露该服务。"
                    .to_string(),
            ));
        };

        // 3) 打开服务并建 StreamSocket。
        let service = wait_op(
            RfcommDeviceService::FromIdAsync(&windows::core::HSTRING::from(service_id))
                .map_err(|x| e(format!("打开 RFCOMM 服务失败：{x}")))?,
        )
        .await?;

        let socket = StreamSocket::new().map_err(|x| e(format!("建 socket 失败：{x}")))?;
        let host = service
            .ConnectionHostName()
            .map_err(|x| e(format!("取服务主机名失败：{x}")))?;
        let svc = service
            .ConnectionServiceName()
            .map_err(|x| e(format!("取服务名失败：{x}")))?;
        wait_action(
            socket
                .ConnectAsync(&host, &svc)
                .map_err(|x| e(format!("连接 RFCOMM 失败：{x}")))?,
        )
        .await?;

        let out = socket.OutputStream().map_err(|x| e(format!("取输出流失败：{x}")))?;
        let inp = socket.InputStream().map_err(|x| e(format!("取输入流失败：{x}")))?;

        Ok(Self {
            socket,
            out,
            inp,
            inbox: Mutex::new(Vec::new()),
            connected: AtomicBool::new(true),
            service_name,
        })
    }

    pub fn service_name(&self) -> &str {
        &self.service_name
    }

    pub fn is_connected(&self) -> bool {
        self.connected.load(Ordering::Relaxed)
    }

    /// 写出一段字节（SPP 一般可整帧写；调用方负责分片策略）。
    pub async fn send(&self, data: &[u8]) -> Res<()> {
        let buf: IBuffer = CryptographicBuffer::CreateFromByteArray(data)
            .map_err(|x| e(format!("建写缓冲失败：{x}")))?;
        let n = wait_progress(
            self.out
                .WriteAsync(&buf)
                .map_err(|x| e(format!("提交写失败：{x}")))?,
        )
        .await?;
        if (n as usize) < data.len() {
            return Err(e(format!("只写出 {n}/{} 字节", data.len())));
        }
        Ok(())
    }

    /// 读一次（最多 `max` 字节）；返回 0 表示对端已关闭。
    pub async fn read_once(&self, max: u32) -> Res<Vec<u8>> {
        // Buffer::new() + SetCapacity 是 windows 0.62 里分配 IBuffer 的写法
        // （CryptographicBuffer::Create 在这个版本不存在）。
        let buf = Buffer::Create(max).map_err(|x| e(format!("建读缓冲失败：{x}")))?;

        let got = wait_progress(
            self.inp
                .ReadAsync(&buf, max, InputStreamOptions::Partial)
                .map_err(|x| e(format!("提交读失败：{x}")))?,
        )
        .await?;
        let n = got.Length().unwrap_or(0);
        if n == 0 {
            self.connected.store(false, Ordering::Relaxed);
            return Ok(Vec::new());
        }
        let mut arr = windows::core::Array::<u8>::new();
        CryptographicBuffer::CopyToByteArray(&got, &mut arr)
            .map_err(|x| e(format!("取读缓冲失败：{x}")))?;
        let bytes = arr.as_slice().to_vec();
        self.push(&bytes);
        Ok(bytes)
    }

    fn push(&self, chunk: &[u8]) {
        if let Ok(mut q) = self.inbox.lock() {
            q.extend_from_slice(chunk);
        }
    }

    /// 取走目前收到的全部字节（字节流，不保证帧边界）。
    pub fn drain(&self) -> Vec<u8> {
        match self.inbox.lock() {
            Ok(mut q) => std::mem::take(&mut *q),
            Err(_) => Vec::new(),
        }
    }

    pub fn disconnect(&self) {
        self.connected.store(false, Ordering::Relaxed);
        let _ = self.socket.Close();
    }
}

impl Drop for RfcommLink {
    fn drop(&mut self) {
        self.disconnect();
    }
}

/// 列出本机可发现的漫步者 SPP 服务端点（诊断用）：(设备 Id, 服务名)。
pub async fn list_edifier_spp() -> Vec<(String, String)> {
    init_com();
    let mut out = Vec::new();
    let Ok(sid) = RfcommServiceId::FromUuid(EDIFIER_SPP) else {
        return out;
    };
    let Ok(sel) = RfcommDeviceService::GetDeviceSelector(&sid) else {
        return out;
    };
    let Ok(op) = DeviceInformation::FindAllAsyncAqsFilter(&sel) else {
        return out;
    };
    let Ok(list) = wait_op(op).await else {
        return out;
    };
    for i in 0..list.Size().unwrap_or(0) {
        let Ok(info) = list.GetAt(i) else { continue };
        out.push((
            info.Id().map(|s| s.to_string()).unwrap_or_default(),
            info.Name().map(|s| s.to_string()).unwrap_or_default(),
        ));
    }
    out
}




// ───────────────────────── 单命令往返（实测工作方式） ─────────────────────────
//
// 真机实测（2026-10-22，W820NB 双金标 CC14BC1E960E）：
// **一个 RFCOMM 会话只会被回应第一条命令**——连发 3 条 0xD0 只有第 1 条有回包；
// 把两条帧拼进同一次 write 也一样（只有第一条被处理）。而每条命令单开会话时
// 0xD8 / 0xD0 / 0xC9 / 0x48 / 0xC1 全都正常回 `BB` 帧。
// 所以传输层按「命令 = 一次会话」实现（`request`），并在连接被拒时退避重试
// （连续开关会话会触发设备限流，实测错误码 0x8007277C）。

/// 一帧设备回包：`BB | len | opcode | payload | crc_hi | crc_lo`。
#[derive(Debug, Clone)]
pub struct Reply {
    pub opcode: u8,
    pub payload: Vec<u8>,
}

/// V1 帧编码：`AA | len(=1+payload) | opcode | payload | crc(16 位大端, 种子 0x2019)`。
pub fn encode_v1(opcode: u8, payload: &[u8]) -> Vec<u8> {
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

/// 从字节流里切出一帧并校验 CRC；返回 `Some((frame, total))`。
fn take_frame(buf: &[u8]) -> Option<(Reply, usize)> {
    let start = buf.iter().position(|b| *b == 0xBB || *b == 0xCC)?;
    if buf.len() < start + 2 {
        return None;
    }
    let len = buf[start + 1] as usize;
    let total = len + 4;
    if buf.len() < start + total {
        return None;
    }
    let frame = &buf[start..start + total];
    let want = ((frame[total - 2] as u16) << 8) | frame[total - 1] as u16;
    let got = frame[..total - 2]
        .iter()
        .fold(0x2019u16, |a, b| a.wrapping_add(*b as u16));
    if want != got {
        // CRC 不对就丢弃该帧头，继续找下一帧（不静默接受坏帧）
        return Some((
            Reply {
                opcode: 0,
                payload: Vec::new(),
            },
            start + 1,
        ));
    }
    Some((
        Reply {
            opcode: frame[2],
            payload: frame[3..total - 2].to_vec(),
        },
        start + total,
    ))
}

/// 发一条命令并等它的回包（一次会话一条命令，见上方说明）。
pub async fn request(mac: u64, opcode: u8, payload: &[u8], within: std::time::Duration) -> Res<Reply> {
    let link = connect_with_retry(mac).await?;
    let frame = encode_v1(opcode, payload);
    link.send(&frame).await?;
    let deadline = std::time::Instant::now() + within;
    let mut buf: Vec<u8> = Vec::new();
    let mut fallback: Option<Reply> = None;
    while std::time::Instant::now() < deadline {
        let left = deadline.saturating_duration_since(std::time::Instant::now());
        let chunk = match tokio::time::timeout(left.min(std::time::Duration::from_millis(400)), link.read_once(512)).await {
            Ok(Ok(v)) if v.is_empty() => break,
            Ok(Ok(v)) => v,
            Ok(Err(x)) => {
                link.disconnect();
                return Err(x);
            }
            Err(_) => continue,
        };
        buf.extend_from_slice(&chunk);
        while let Some((reply, used)) = take_frame(&buf) {
            buf.drain(..used);
            if reply.opcode == opcode {
                link.disconnect();
                return Ok(reply);
            }
            if reply.opcode != 0 && fallback.is_none() {
                fallback = Some(reply);
            }
        }
    }
    link.disconnect();
    match fallback {
        Some(r) => Err(e(format!(
            "设备回了其它命令（op=0x{:02X}），没有 0x{opcode:02X} 的应答",
            r.opcode
        ))),
        None => Err(e(format!("设备没有回应 0x{opcode:02X}（{}ms 内无回包）", within.as_millis()))),
    }
}

/// 连接 + 退避重试（限流时 0x8007277C）。
pub async fn connect_with_retry(mac: u64) -> Res<RfcommLink> {
    let mut last = None;
    for attempt in 0..4u64 {
        match RfcommLink::connect(mac).await {
            Ok(l) => return Ok(l),
            Err(x) => {
                last = Some(x);
                tokio::time::sleep(std::time::Duration::from_millis(1500 + attempt * 1500)).await;
            }
        }
    }
    Err(last.unwrap_or_else(|| e("连接失败且没有错误信息")))
}

/// [`request`] 的线程隔离版本：WinRT 的 COM 接口对象不是 `Send`，
/// 直接在 Tauri 的异步命令里 await 会让 furture 失去 `Send`（编译报
/// `NonNull<c_void> cannot be sent between threads safely`）。
/// 这里把整条往返放进 `spawn_blocking` + 单线程运行时里跑完，只把 `Reply` 带回来。
pub async fn request_isolated(
    mac: u64,
    opcode: u8,
    payload: &[u8],
    within: std::time::Duration,
) -> Res<Reply> {
    let payload = payload.to_vec();
    tokio::task::spawn_blocking(move || {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|x| e(format!("创建运行时失败：{x}")))?;
        rt.block_on(request(mac, opcode, &payload, within))
    })
    .await
    .map_err(|x| e(format!("控制通道任务失败：{x}")))?
}


/// 从 Windows 的蓝牙服务设备 Id 里取出**设备侧** MAC。
///
/// Id 形如：
/// `Bluetooth#Bluetooth3c:9c:0f:80:46:01-cc:14:bc:1e:96:0e#RFCOMM:00000000:{edf00000-...}`
/// 第二段里 `-` 前是本机适配器 MAC，`-` 后才是设备 MAC；尾部 GUID 含形似 MAC 的
/// `edfedfedfedf`，所以必须按段解析，不能全文找 12 位十六进制。
pub fn mac_from_device_id(id: &str) -> Option<u64> {
    let mut parts = id.split('#');
    let _ = parts.next();
    let link = parts.next()?;
    let tail = link.rsplit('-').next()?;
    let digits: String = tail.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    if digits.len() != 12 {
        return None;
    }
    u64::from_str_radix(&digits, 16).ok()
}

/// 排障：经典蓝牙 ACL 链路状态（`Connected` 才说明链路活着）。
///
/// 与 RFCOMM 建链分开看：链路活着但服务查不到 ≠ 链路断了，两者的修法完全不同。
pub async fn classic_status(mac: u64) -> Res<String> {
    init_com();
    let op = windows::Devices::Bluetooth::BluetoothDevice::FromBluetoothAddressAsync(mac)
        .map_err(|x| e(format!("取蓝牙设备失败：{x}")))?;
    let dev = wait_op(op).await?;
    // windows 0.62 的 GetResults 直接给对象（不是 Result）：设备不存在时是**空对象**，
    // 只能靠调用属性时是否报错来区分，所以这里先读属性再判断。
    let name = dev.Name().map(|s| s.to_string()).unwrap_or_default();
    match dev.ConnectionStatus() {
        Ok(st) => Ok(format!("ConnectionStatus={st:?} name={name}")),
        Err(x) => Ok(format!("设备对象不可用（{x}）：地址未知或蓝牙栈未响应")),
    }
}

/// 排障：自定义 SPP 服务在本机的实例数（>0 才有建链可能）。
pub async fn rfcomm_service_count(mac: u64) -> Res<usize> {
    init_com();
    let sid = RfcommServiceId::FromUuid(EDIFIER_SPP).map_err(|x| e(format!("构造服务 Id 失败：{x}")))?;
    let selector = RfcommDeviceService::GetDeviceSelector(&sid)
        .map_err(|x| e(format!("取 RFCOMM selector 失败：{x}")))?;
    let list = wait_op(
        DeviceInformation::FindAllAsyncAqsFilter(&selector)
            .map_err(|x| e(format!("枚举 RFCOMM 服务失败：{x}")))?,
    )
    .await?;
    let mut n = 0usize;
    for i in 0..list.Size().unwrap_or(0) {
        if let Ok(info) = list.GetAt(i) {
            let id = info.Id().map(|s| s.to_string()).unwrap_or_default();
            if mac_from_device_id(&id) == Some(mac) {
                n += 1;
            }
        }
    }
    Ok(n)
}

/// 排障：BLE 侧能否拿到设备与自定义 GATT 服务。
///
/// 用途：判断「插线时还能不能走 BLE GATT 控制」——官方 Android App 走的正是 GATT，
/// 如果这条通而 RFCOMM 不通，就走 GATT。
pub async fn ble_probe(mac: u64) -> Res<String> {
    init_com();
    let op = windows::Devices::Bluetooth::BluetoothLEDevice::FromBluetoothAddressAsync(mac)
        .map_err(|x| e(format!("取 LE 设备失败：{x}")))?;
    let dev = wait_op(op).await?;
    let status = match dev.ConnectionStatus() {
        Ok(st) => format!("{st:?}"),
        Err(x) => return Ok(format!("LE 设备对象不可用（{x}）：当前不是可连接的 LE 设备")),
    };
    let services = match wait_op(
        dev.GetGattServicesAsync()
            .map_err(|x| e(format!("枚举 GATT 服务失败：{x}")))?,
    )
    .await
    {
        Ok(r) => r,
        Err(x) => return Ok(format!("ConnectionStatus={status} 枚举服务失败：{x}")),
    };
    let list = services.Services().map_err(|x| e(format!("取服务表失败：{x}")))?;
    let mut uuids: Vec<String> = Vec::new();
    for i in 0..list.Size().unwrap_or(0) {
        if let Ok(svc) = list.GetAt(i) {
            if let Ok(u) = svc.Uuid() {
                uuids.push(format!("{u:?}"));
            }
        }
    }
    Ok(format!(
        "ConnectionStatus={status} 服务数={} uuids={uuids:?}",
        uuids.len()
    ))
}



/// 逐步建链诊断：把失败定位到「枚举 → 打开服务 → 建 socket」的哪一步。
///
/// 区别很重要：`FromIdAsync` 成功而 `ConnectAsync` 报 0x8007277C 说明**设备侧拒绝信道**；
/// 两步都失败说明服务记录/栈状态有问题。
pub async fn rfcomm_deep(mac: u64) -> Res<Vec<String>> {
    init_com();
    let mut log = Vec::new();
    let sid = RfcommServiceId::FromUuid(EDIFIER_SPP).map_err(|x| e(format!("构造服务 Id 失败：{x}")))?;
    let selector = RfcommDeviceService::GetDeviceSelector(&sid)
        .map_err(|x| e(format!("取 selector 失败：{x}")))?;
    let list = wait_op(
        DeviceInformation::FindAllAsyncAqsFilter(&selector)
            .map_err(|x| e(format!("枚举失败：{x}")))?,
    )
    .await?;
    let mut service_id = None;
    for i in 0..list.Size().unwrap_or(0) {
        if let Ok(info) = list.GetAt(i) {
            let id = info.Id().map(|s| s.to_string()).unwrap_or_default();
            if mac_from_device_id(&id) == Some(mac) {
                log.push(format!("[1] 服务记录: {id}"));
                service_id = Some(id);
                break;
            }
        }
    }
    let Some(service_id) = service_id else {
        log.push("[1] 没有该设备的 SPP 服务记录".into());
        return Ok(log);
    };

    let t0 = std::time::Instant::now();
    let from_id = match RfcommDeviceService::FromIdAsync(&windows::core::HSTRING::from(service_id.clone())) {
        Ok(op) => op,
        Err(x) => {
            log.push(format!("[2] FromIdAsync 起动失败：{x}"));
            return Ok(log);
        }
    };
    match wait_op(from_id).await {
        Ok(service) => {
            log.push(format!("[2] FromIdAsync 成功（{} ms）", t0.elapsed().as_millis()));
            let name = service
                .ConnectionServiceName()
                .map(|s| s.to_string())
                .unwrap_or_default();
            log.push(format!("[2] 服务名={name}"));
            match StreamSocket::new() {
                Ok(socket) => {
                    let t1 = std::time::Instant::now();
                    match service.ConnectionHostName() {
                        Ok(host) => match socket.ConnectAsync(&host, &windows::core::HSTRING::from(name.clone())) {
                            Ok(op) => match wait_action(op).await {
                                Ok(()) => log.push(format!(
                                    "[3] ConnectAsync 成功（{} ms）—— 信道可用",
                                    t1.elapsed().as_millis()
                                )),
                                Err(x) => log.push(format!(
                                    "[3] ConnectAsync 失败（{} ms）：{x}",
                                    t1.elapsed().as_millis()
                                )),
                            },
                            Err(x) => log.push(format!("[3] 起 ConnectAsync 失败：{x}")),
                        },
                        Err(x) => log.push(format!("[3] 取主机名失败：{x}")),
                    }
                }
                Err(x) => log.push(format!("[3] 建 socket 失败：{x}")),
            }
        }
        Err(x) => log.push(format!("[2] FromIdAsync 失败：{x}")),
    }
    Ok(log)
}


/// 尝试把经典蓝牙链路「拉起来」（不改配对、不改服务状态位，只让栈发起连接）。
///
/// 动机：插着 USB-C 数据线时本机看到的 `BluetoothConnectionStatus` 是 **Disconnected(0)**，
/// 于是 RFCOMM 建链必然失败（0x8007277C）。而设备本身支持有线 + 蓝牙并存，
/// 所以要给「用户希望有线时仍能调耳机」一条可执行的路：主动请求栈连一次。
///
/// 做法：枚举本地无线电 → 取该地址的设备信息 → 对 A2DP Source 服务调
/// `BluetoothSetServiceState(ENABLE)`，这一步会让蓝牙栈向设备发起服务级连接。
/// 返回连接前后的状态，便于判断是否真的连上了（不猜）。
pub fn force_link(mac: u64) -> Res<String> {
    use windows::Win32::Devices::Bluetooth::{
        BluetoothFindFirstRadio, BluetoothGetDeviceInfo, BluetoothSetServiceState,
        BLUETOOTH_DEVICE_INFO, BLUETOOTH_FIND_RADIO_PARAMS,
    };
    use windows::Win32::Foundation::CloseHandle;

    let before = classic_status_blocking(mac);
    unsafe {
        let params = BLUETOOTH_FIND_RADIO_PARAMS {
            dwSize: std::mem::size_of::<BLUETOOTH_FIND_RADIO_PARAMS>() as u32,
        };
        let mut radio = windows::Win32::Foundation::HANDLE::default();
        let find = BluetoothFindFirstRadio(&params, &mut radio)
            .map_err(|x| e(format!("没有可用的蓝牙无线电：{x}")))?;
        let result = (|| -> Res<String> {
            let mut info = BLUETOOTH_DEVICE_INFO {
                dwSize: std::mem::size_of::<BLUETOOTH_DEVICE_INFO>() as u32,
                ..Default::default()
            };
            info.Address.Anonymous.ullLong = mac;
            let hr = BluetoothGetDeviceInfo(Some(radio), &mut info);
            // Win32 版返回 u32 错误码（0 = ERROR_SUCCESS），不是 Result。
            if hr != 0 {
                return Err(e(format!("取设备信息失败：错误码 {hr}")));
            }
            // 0000110B = A2DP Source（本机作为 source 推音频），启用它会触发链路建立。
            let a2dp_src = windows::core::GUID::from_u128(0x0000110b_0000_1000_8000_00805f9b34fb);
            let st = BluetoothSetServiceState(Some(radio), &info, &a2dp_src, 1);
            Ok(format!("BluetoothSetServiceState={st:?}"))
        })();
        let _ = windows::Win32::Devices::Bluetooth::BluetoothFindRadioClose(find);
        let _ = CloseHandle(radio);
        let after = classic_status_blocking(mac);
        match result {
            Ok(st) => Ok(format!("前={before} {st} 后={after}")),
            Err(x) => Err(x),
        }
    }
}

/// 同步读经典链路状态（`Disconnected`=0 / `Connected`=1），供诊断打印。
pub fn classic_status_blocking(mac: u64) -> String {
    use windows::Win32::Devices::Bluetooth::{
        BluetoothFindFirstRadio, BluetoothGetDeviceInfo, BLUETOOTH_DEVICE_INFO,
        BLUETOOTH_FIND_RADIO_PARAMS,
    };
    use windows::Win32::Foundation::CloseHandle;
    unsafe {
        let params = BLUETOOTH_FIND_RADIO_PARAMS {
            dwSize: std::mem::size_of::<BLUETOOTH_FIND_RADIO_PARAMS>() as u32,
        };
        let mut radio = windows::Win32::Foundation::HANDLE::default();
        let Ok(find) = BluetoothFindFirstRadio(&params, &mut radio) else {
            return "no-radio".into();
        };
        let mut info = BLUETOOTH_DEVICE_INFO {
            dwSize: std::mem::size_of::<BLUETOOTH_DEVICE_INFO>() as u32,
            ..Default::default()
        };
        info.Address.Anonymous.ullLong = mac;
        let hr = BluetoothGetDeviceInfo(Some(radio), &mut info);
        let text = if hr != 0 {
            format!("get-info-failed({hr})")
        } else if info.fConnected.as_bool() {
            "Connected".to_string()
        } else {
            "Disconnected".to_string()
        };
        let _ = windows::Win32::Devices::Bluetooth::BluetoothFindRadioClose(find);
        let _ = CloseHandle(radio);
        text
    }
}



/// 经典蓝牙链路当前是否处于 Connected（供 UI 判断「已配对但没连上」）。
///
/// 语义边界：这是 Win32 `BLUETOOTH_DEVICE_INFO.fConnected` 的直读结果，
/// 只代表 ACL 链路，不代表任何 profile/服务已就绪。
pub fn classic_connected(mac: u64) -> Option<bool> {
    use windows::Win32::Devices::Bluetooth::{
        BluetoothFindFirstRadio, BluetoothGetDeviceInfo, BluetoothFindRadioClose,
        BLUETOOTH_DEVICE_INFO, BLUETOOTH_FIND_RADIO_PARAMS,
    };
    use windows::Win32::Foundation::CloseHandle;
    unsafe {
        let params = BLUETOOTH_FIND_RADIO_PARAMS {
            dwSize: std::mem::size_of::<BLUETOOTH_FIND_RADIO_PARAMS>() as u32,
        };
        let mut radio = windows::Win32::Foundation::HANDLE::default();
        let find = BluetoothFindFirstRadio(&params, &mut radio).ok()?;
        let mut info = BLUETOOTH_DEVICE_INFO {
            dwSize: std::mem::size_of::<BLUETOOTH_DEVICE_INFO>() as u32,
            ..Default::default()
        };
        info.Address.Anonymous.ullLong = mac;
        let hr = BluetoothGetDeviceInfo(Some(radio), &mut info);
        let out = if hr != 0 { None } else { Some(info.fConnected.as_bool()) };
        let _ = BluetoothFindRadioClose(find);
        let _ = CloseHandle(radio);
        out
    }
}
