//! Windows BLE 直连传输层（WinRT）。
//!
//! 为什么不用 `btleplug`：它的 WinRT 后端只能连「刚被扫描到」的外设
//! （`WinRTAdapter::add_peripheral` 直接返回 `NotSupported`）。而耳机被经典蓝牙
//! （A2DP/HFP）占用时**不再广播**，扫描必然落空——那正是「一边听歌一边调降噪」的
//! 真实场景。WinRT 的 `BluetoothLEDevice::FromBluetoothAddressAsync` 可以凭已配对
//! 地址直连 GATT。
//!
//! 三个已实测的 Windows 坑（这里都绕过了，别改回去）：
//! 1. `windows-future` 的 `IntoFuture` 在 tokio 工作线程上 `await` 会秒回
//!    `Err(0x00000000)`（文案「操作成功完成」），而 `op.Status()` 仍是 `Started`。
//!    所以统一走 `wait_op()` 轮询 `Status()`，不要 `.await` 那些 WinRT 操作。
//! 2. 直连后首次 `GetCharacteristicsAsync` 可能返回 `AccessDenied`；先跑一次
//!    `Pairing::PairAsync`（结果忽略，本机实测 `Failed` 也会解锁），再枚举即 `Success`。
//! 3. 不建 `GattSession` 并 `MaintainConnection=true`，链路会在枚举/读写之间掉。

use uuid::Uuid;

/// 经典蓝牙 RFCOMM 传输层（自定义 SPP 服务）。见 `rfcomm.rs` 文件头。
#[cfg(windows)]
pub mod rfcomm;

pub type Chunk = Vec<u8>;

#[derive(Debug)]
pub struct ConnectError(pub String);

impl std::fmt::Display for ConnectError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for ConnectError {}

pub type Result<T> = std::result::Result<T, ConnectError>;

pub(crate) fn e(msg: impl Into<String>) -> ConnectError {
    ConnectError(msg.into())
}

/// `AA:BB:CC:DD:EE:FF` / `AABBCCDDEEFF` → WinRT 用的 48 位整数。
pub fn parse_mac(text: &str) -> Option<u64> {
    let hex: String = text.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    if hex.len() != 12 {
        return None;
    }
    u64::from_str_radix(&hex, 16).ok()
}

/// `u64` → `AA:BB:CC:DD:EE:FF`。
pub fn format_mac(mac: u64) -> String {
    let b = mac.to_be_bytes();
    format!(
        "{:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
        b[2], b[3], b[4], b[5], b[6], b[7]
    )
}

/// 一条 BLE 广播。
#[derive(Debug, Clone)]
pub struct Adv {
    pub mac: u64,
    pub name: String,
    pub rssi: i16,
    /// `(厂商 ID, 原始数据)`；Edifier 的厂商 ID 是 2016。
    pub mfr: Vec<(u16, Vec<u8>)>,
}

/// 主动扫描 BLE 广播若干毫秒（去重按 MAC）。
pub async fn watch_advertisements(millis: u64) -> Vec<Adv> {
    #[cfg(windows)]
    {
        win::watch_advertisements(millis).await
    }
    #[cfg(not(windows))]
    {
        let _ = millis;
        Vec::new()
    }
}
#[cfg(windows)]
mod win {
    use super::{e, parse_mac, Chunk, Result};
    use std::collections::VecDeque;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};
    use uuid::Uuid;
    use windows::Devices::Bluetooth::GenericAttributeProfile::{
        GattCharacteristic, GattClientCharacteristicConfigurationDescriptorValue,
        GattCommunicationStatus, GattDeviceService, GattSession, GattValueChangedEventArgs,
    };
    use windows::Devices::Bluetooth::BluetoothLEDevice;
    use windows::Devices::Enumeration::DeviceInformation;
    use windows::Foundation::TypedEventHandler;
    use windows::Security::Cryptography::CryptographicBuffer;
    use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};

    fn as_uuid(g: windows::core::GUID) -> Uuid {
        Uuid::from_u128(g.to_u128())
    }

    fn init_com() {
        // 幂等：已初始化时返回 S_FALSE（RPC_E_CHANGED_MODE 亦可忽略）。
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
    }

    /// 等一个 WinRT 异步操作完成。见文件头「坑 1」。
    async fn wait_op<T: windows::core::RuntimeType + 'static>(
        op: windows_future::IAsyncOperation<T>,
    ) -> Result<T> {
        use windows_future::AsyncStatus;
        loop {
            match op.Status() {
                Ok(AsyncStatus::Completed) => {
                    return match op.GetResults() {
                        Ok(v) => Ok(v),
                        Err(x) => {
                            eprintln!(
                                "[DBG] GetResults 失败 code={:?} msg={:?}",
                                x.code(),
                                x.message()
                            );
                            Err(e(format!("取异步结果失败：{x}")))
                        }
                    };
                }
                Ok(AsyncStatus::Canceled) => return Err(e("异步操作被取消")),
                Ok(AsyncStatus::Error) => {
                    let code = op
                        .ErrorCode()
                        .map(|c| format!("{c:?}"))
                        .unwrap_or_else(|_| "未知".into());
                    return Err(e(format!("异步操作出错：{code}")));
                }
                Ok(_) => tokio::time::sleep(std::time::Duration::from_millis(20)).await,
                Err(x) => return Err(e(format!("读异步状态失败：{x}"))),
            }
        }
    }

    /// 交给工作线程执行的一条 BLE 指令。
    enum Cmd {
        Write {
            data: Vec<u8>,
            ack: tokio::sync::oneshot::Sender<Result<()>>,
        },
        Shutdown,
    }

    /// 建链完成后由工作线程长期持有的 WinRT 对象。
    ///
    /// 为什么必须单独一个线程持有：本机实测（2026-10-23）把 `GattCharacteristic`
    /// 从「创建它的单线程运行时」带走、在别处（应用里 300ms 泵循环）使用，写入会
    /// 持续返回 `HRESULT(0x80000013)`（对象已释放）。连接当下能写、随后全失败，
    /// 就是这个原因。解决办法不是重试，而是让「创建对象」和「使用对象」始终在
    /// 同一个常驻线程 + 同一个运行时里。
    struct Devices {
        /// 必须一直持有：WinRT 的特征对象依附于设备对象，设备被释放后
        /// 写入会报「该对象已关闭 (0x80000013)」。本机实测过这个坑——
        /// 因此它从不被读取，也绝不能删，`allow` 是给这个「仅存活」用途的。
        #[allow(dead_code)]
        dev: BluetoothLEDevice,
        write: GattCharacteristic,
        notify: GattCharacteristic,
        session: GattSession,
        token: i64,
    }

    /// 建链入口的两种取设备方式。
    enum Start {
        /// 按地址直接取设备（设备在广播/已配对都行）。
        Auto(u64, Option<(Uuid, Uuid, Uuid)>),
        /// 从「系统已登记的 LE 记录」取设备（不要求正在广播）。
        Paired(u64),
    }

    /// 对外只暴露一个句柄：所有 WinRT 调用都转发给专属工作线程。
    pub struct Link {
        name: String,
        mac: u64,
        tx: tokio::sync::mpsc::UnboundedSender<Cmd>,
        connected: Arc<AtomicBool>,
        rx: Arc<Mutex<VecDeque<Chunk>>>,
    }

    impl Link {
        /// 按「已知型号的三元组」建链（UUID 来自产品库）。
        pub async fn connect(
            mac: u64,
            service: Uuid,
            notify_uuid: Uuid,
            write_uuid: Uuid,
        ) -> Result<Self> {
            Self::start(Start::Auto(mac, Some((service, notify_uuid, write_uuid)))).await
        }

        /// 不知道型号时建链：服务/特征都按漫步者的 UUID 规律现场发现。
        ///
        /// 为什么需要它：BLE 广播里只带名字（本机为 `EDIFIER BLE`）与厂商数据，
        /// **不带型号**；而插着 USB 线时（有线音频在用）耳机只保留这条 BLE 通道，
        /// 型号根本问不到。此时按「服务 UUID 后缀固定」发现比猜型号可靠。
        pub async fn connect_edifier(mac: u64) -> Result<Self> {
            Self::start(Start::Auto(mac, None)).await
        }

        /// 走「系统已登记的 LE 设备」建链：**不要求设备正在广播**。
        ///
        /// 这是 EDC-Lite（btleplug）当年能连上的真实原因：它按 `DeviceInformation`
        /// 枚举已配对设备再 `FromIdAsync`，而 `FromBluetoothAddressAsync` 在设备
        /// 不广播时返回 null。本机实测：耳机插着 USB 线、既不广播、经典链路也断，
        /// 但系统里仍有它的 LE 记录。
        pub async fn connect_paired(mac: u64) -> Result<Self> {
            Self::start(Start::Paired(mac)).await
        }

        async fn start(start: Start) -> Result<Self> {
            let rx: Arc<Mutex<VecDeque<Chunk>>> = Arc::new(Mutex::new(VecDeque::new()));
            let connected = Arc::new(AtomicBool::new(true));
            let (tx, mut cmd_rx) = tokio::sync::mpsc::unbounded_channel::<Cmd>();
            let (init_tx, init_rx) = tokio::sync::oneshot::channel::<Result<(String, u64)>>();

            let sink = rx.clone();
            let flag = connected.clone();
            std::thread::Builder::new()
                .name("winble-gatt".into())
                .spawn(move || {
                    let rt = match tokio::runtime::Builder::new_current_thread()
                        .enable_all()
                        .build()
                    {
                        Ok(rt) => rt,
                        Err(x) => {
                            let _ = init_tx.send(Err(e(format!("建 BLE 运行时失败：{x}"))));
                            return;
                        }
                    };
                    rt.block_on(async move {
                        let opened = open(start, sink).await;
                        let (dev, mac, name) = match opened {
                            Ok(v) => v,
                            Err(x) => {
                                let _ = init_tx.send(Err(x));
                                return;
                            }
                        };
                        eprintln!("[winble] 建链完成 线程 {:?}", std::thread::current().id());
                        flag.store(true, Ordering::Relaxed);
                        if init_tx.send(Ok((name, mac))).is_err() {
                            teardown(dev);
                            return;
                        }
                        while let Some(cmd) = cmd_rx.recv().await {
                            match cmd {
                                Cmd::Write { data, ack } => {
                                    let res = write_all(&dev.write, &data).await;
                                    if res.is_err() {
                                        flag.store(false, Ordering::Relaxed);
                                    }
                                    let _ = ack.send(res);
                                }
                                Cmd::Shutdown => break,
                            }
                        }
                        teardown(dev);
                    });
                })
                .map_err(|x| e(format!("启动 BLE 工作线程失败：{x}")))?;

            let (name, mac) = match init_rx.await {
                Ok(Ok(v)) => v,
                Ok(Err(x)) => return Err(x),
                Err(_) => return Err(e("BLE 工作线程未回报建链结果")),
            };

            Ok(Self {
                name,
                mac,
                tx,
                connected,
                rx,
            })
        }

        pub fn name(&self) -> &str {
            &self.name
        }

        pub fn mac(&self) -> u64 {
            self.mac
        }

        pub fn is_connected(&self) -> bool {
            self.connected.load(Ordering::Relaxed)
        }

        pub async fn send(&self, data: &[u8]) -> Result<()> {
            let (ack, wait) = tokio::sync::oneshot::channel();
            self.tx
                .send(Cmd::Write {
                    data: data.to_vec(),
                    ack,
                })
                .map_err(|_| e("BLE 工作线程已退出，无法发送"))?;
            wait.await.map_err(|_| e("BLE 工作线程已退出，未拿到写入结果"))?
        }

        pub fn drain(&self) -> Vec<Chunk> {
            match self.rx.lock() {
                Ok(mut q) => q.drain(..).collect(),
                Err(_) => Vec::new(),
            }
        }

        pub fn disconnect(&mut self) {
            self.connected.store(false, Ordering::Relaxed);
            // 工作线程收到后自行摘订阅、关会话；失败只说明线程已经退出。
            let _ = self.tx.send(Cmd::Shutdown);
        }
    }

    /// 在工作线程上完成整条建链流程，返回（对象、MAC、名字）。
    async fn open(
        start: Start,
        sink: Arc<Mutex<VecDeque<Chunk>>>,
    ) -> Result<(Devices, u64, String)> {
        init_com();
        let (dev, mac, uuids) = match start {
            Start::Auto(mac, uuids) => {
                let op = BluetoothLEDevice::FromBluetoothAddressAsync(mac)
                    .map_err(|x| e(format!("构造取设备操作失败：{x}")))?;
                let dev = wait_op(op).await?;
                (dev, mac, uuids)
            }
            Start::Paired(mac) => (acquire_paired(mac).await?, mac, None),
        };

        let name = dev.Name().map(|s| s.to_string()).unwrap_or_default();
        let has_id = dev.BluetoothDeviceId().is_ok();
        if name.is_empty() && !has_id {
            return Err(e(format!(
                "{} 不存在（未配对或不在范围）",
                super::format_mac(mac)
            )));
        }

        // 坑 2：先踢一次配对把 GATT 缓存打开，成败都继续。
        if let Ok(di) = dev.DeviceInformation() {
            if let Ok(pairing) = di.Pairing() {
                if let Ok(op) = pairing.PairAsync() {
                    let _ = wait_op(op).await;
                }
            }
        }

        // 坑 3：维持连接。
        let device_id = dev
            .BluetoothDeviceId()
            .map_err(|x| e(format!("取 BluetoothDeviceId 失败：{x}")))?;
        let session = wait_op(
            GattSession::FromDeviceIdAsync(&device_id)
                .map_err(|x| e(format!("建 GattSession 失败：{x}")))?,
        )
        .await?;
        let _ = session.SetMaintainConnection(true);

        let (notify, write) = match uuids {
            Some((service, notify_uuid, write_uuid)) => {
                let svc = find_service(&dev, service).await?;
                find_characteristics(&svc, notify_uuid, write_uuid).await?
            }
            None => {
                let svc = find_edifier_service(&dev).await?;
                find_edifier_characteristics(&svc).await?
            }
        };

        let handler = TypedEventHandler::<GattCharacteristic, GattValueChangedEventArgs>::new(
            move |_c, args| {
                let Some(args) = args.as_ref() else {
                    return Ok(());
                };
                let Ok(buf) = args.CharacteristicValue() else {
                    return Ok(());
                };
                let Ok(reader) = windows::Storage::Streams::DataReader::FromBuffer(&buf) else {
                    return Ok(());
                };
                let len = buf.Length().unwrap_or(0) as usize;
                let mut bytes = vec![0u8; len];
                if reader.ReadBytes(&mut bytes).is_ok() {
                    if let Ok(mut q) = sink.lock() {
                        q.push_back(bytes);
                    }
                }
                Ok(())
            },
        );
        let token = notify
            .ValueChanged(&handler)
            .map_err(|x| e(format!("订阅通知失败：{x}")))?;
        let cccd = wait_op(
            notify
                .WriteClientCharacteristicConfigurationDescriptorAsync(
                    GattClientCharacteristicConfigurationDescriptorValue::Notify,
                )
                .map_err(|x| e(format!("写 CCCD 失败：{x}")))?,
        )
        .await?;
        if cccd != GattCommunicationStatus::Success {
            return Err(e(format!("写 CCCD 未成功：{cccd:?}")));
        }

        Ok((
            Devices {
                dev,
                write,
                notify,
                session,
                token,
            },
            mac,
            name,
        ))
    }

    async fn write_all(write: &GattCharacteristic, data: &[u8]) -> Result<()> {
        use windows_future::AsyncStatus;
        let buf = CryptographicBuffer::CreateFromByteArray(data)
            .map_err(|x| e(format!("构造写缓冲失败：{x}")))?;
        let op = write
            .WriteValueWithResultAsync(&buf)
            .map_err(|x| e(format!("写入失败：{x}")))?;
        // 必须等到 Completed 后调用 GetResults 把结果**取走**。
        //
        // 本机实测（2026-10-23）：只轮询 Status 就把 IAsyncOperation 丢掉，前几次写入
        // 还正常，随后开始报「操作已被取消 (0x800704C7)」并演变成「该对象已关闭
        // (0x80000013)」——所有命令都写不进设备。原因就是被丢弃的未消费异步操作会
        // 连带取消同名特征上后续的操作。
        loop {
            match op.Status() {
                Ok(AsyncStatus::Completed) => break,
                Ok(AsyncStatus::Canceled) => return Err(e("写入被取消")),
                Ok(AsyncStatus::Error) => {
                    let code = op
                        .ErrorCode()
                        .map(|c| format!("{c:?}"))
                        .unwrap_or_else(|_| "未知".into());
                    return Err(e(format!("写入出错：{code}")));
                }
                Ok(_) => tokio::time::sleep(std::time::Duration::from_millis(20)).await,
                Err(x) => return Err(e(format!("读写入状态失败：{x}"))),
            }
        }
        let res = op
            .GetResults()
            .map_err(|x| e(format!("取写入结果失败：{x}")))?;
        let status = res.Status().unwrap_or(GattCommunicationStatus::Unreachable);
        if status != GattCommunicationStatus::Success {
            return Err(e(format!("写入未成功（{status:?}）")));
        }
        Ok(())
    }


    fn teardown(dev: Devices) {
        eprintln!("[winble] teardown 在线程 {:?}", std::thread::current().id());
        let _ = dev.notify.RemoveValueChanged(dev.token);
        // Drop 里不能 await：发起后即丢弃，Windows 会在会话关闭时自己收尾。
        if let Ok(op) = dev
            .notify
            .WriteClientCharacteristicConfigurationDescriptorAsync(
                GattClientCharacteristicConfigurationDescriptorValue::None,
            )
        {
            drop(op);
        }
        let _ = dev.session.SetMaintainConnection(false);
        let _ = dev.session.Close();
    }

    /// 列出系统里已登记的 LE 设备（**不看广播**）。
    ///
    /// 用途：耳机插着 USB 线时既不广播、经典链路也断，但系统里仍有它的 LE 记录，
    /// 凭记录就能连（EDC-Lite 用的 btleplug 正是这条路）。
    pub async fn list_paired_le() -> Result<Vec<(String, String)>> {
        init_com();
        use windows::Devices::Enumeration::DeviceInformation;
        let selector = BluetoothLEDevice::GetDeviceSelectorFromPairingState(true)
            .map_err(|x| e(format!("取 LE 选择器失败：{x}")))?;
        let op = DeviceInformation::FindAllAsyncAqsFilter(&selector)
            .map_err(|x| e(format!("枚举 LE 设备失败：{x}")))?;
        let list = wait_op(op).await?;
        let mut out = Vec::new();
        for i in 0..list.Size().unwrap_or(0) {
            let Ok(di) = list.GetAt(i) else { continue };
            let id = di.Id().map(|s| s.to_string()).unwrap_or_default();
            let name = di.Name().map(|s| s.to_string()).unwrap_or_default();
            out.push((id, name));
        }
        Ok(out)
    }

    /// 从「已登记的 LE 设备」里找出 MAC 匹配的那一个并换成 `BluetoothLEDevice`。
    async fn acquire_paired(mac: u64) -> Result<BluetoothLEDevice> {
        let wanted = super::format_mac(mac).to_lowercase();
        let list = list_paired_le().await?;
        let found = list
            .iter()
            .find(|(id, _)| id.to_lowercase().contains(&wanted))
            .ok_or_else(|| {
                let ids = list
                    .iter()
                    .map(|(id, name)| format!("{name}<{id}>"))
                    .collect::<Vec<_>>()
                    .join("; ");
                e(format!(
                    "系统里没有 {wanted} 的 LE 记录（已有：{ids}）"
                ))
            })?;
        let id = windows::core::HSTRING::from(found.0.as_str());
        let op = BluetoothLEDevice::FromIdAsync(&id)
            .map_err(|x| e(format!("按 id 取设备失败：{x}")))?;
        wait_op(op).await
    }

    /// 列出系统「知道的」LE 设备（**不要求已配对**，也不要求正在广播）。
    ///
    /// 与 `list_paired_le` 的区别：这里用 `GetDeviceSelector()`（系统缓存的全量 LE 记录，
    /// btleplug 的 WinRT 后端走的就是这一套），而不是 `...FromPairingState(true)`。
    pub async fn list_known_le() -> Result<Vec<(String, String)>> {
        init_com();
        use windows::Devices::Enumeration::DeviceInformation;
        let selector = BluetoothLEDevice::GetDeviceSelector()
            .map_err(|x| e(format!("取全量 LE 选择器失败：{x}")))?;
        let op = DeviceInformation::FindAllAsyncAqsFilter(&selector)
            .map_err(|x| e(format!("枚举全量 LE 设备失败：{x}")))?;
        let list = wait_op(op).await?;
        let mut out = Vec::new();
        for i in 0..list.Size().unwrap_or(0) {
            let Ok(di) = list.GetAt(i) else { continue };
            let id = di.Id().map(|s| s.to_string()).unwrap_or_default();
            let name = di.Name().map(|s| s.to_string()).unwrap_or_default();
            out.push((id, name));
        }
        Ok(out)
    }


    async fn find_service(dev: &BluetoothLEDevice, want: Uuid) -> Result<GattDeviceService> {
        let mut last = String::new();
        for _ in 0..6 {
            let op = match dev.GetGattServicesAsync() {
                Ok(op) => op,
                Err(x) => {
                    last = format!("取服务失败：{x}");
                    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
                    continue;
                }
            };
            let res = match wait_op(op).await {
                Ok(r) => r,
                Err(x) => {
                    last = format!("{x}");
                    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
                    continue;
                }
            };
            let status = res.Status().unwrap_or(GattCommunicationStatus::Unreachable);
            if status == GattCommunicationStatus::Success {
                if let Ok(list) = res.Services() {
                    for i in 0..list.Size().unwrap_or(0) {
                        let Ok(s) = list.GetAt(i) else { continue };
                        let Ok(g) = s.Uuid() else { continue };
                        if as_uuid(g) == want {
                            return Ok(s);
                        }
                    }
                }
                last = format!("服务列表里没有 {want}");
            } else {
                last = format!("状态 {status:?}");
            }
            tokio::time::sleep(std::time::Duration::from_millis(300)).await;
        }
        Err(e(format!("找不到厂商服务：{last}")))
    }

    async fn find_characteristics(
        svc: &GattDeviceService,
        notify: Uuid,
        write: Uuid,
    ) -> Result<(GattCharacteristic, GattCharacteristic)> {
        let mut last = String::new();
        for _ in 0..6 {
            let op = match svc.GetCharacteristicsAsync() {
                Ok(op) => op,
                Err(x) => {
                    last = format!("取特征失败：{x}");
                    tokio::time::sleep(std::time::Duration::from_millis(400)).await;
                    continue;
                }
            };
            let res = match wait_op(op).await {
                Ok(r) => r,
                Err(x) => {
                    last = format!("{x}");
                    tokio::time::sleep(std::time::Duration::from_millis(400)).await;
                    continue;
                }
            };
            let status = res.Status().unwrap_or(GattCommunicationStatus::Unreachable);
            if status == GattCommunicationStatus::Success {
                let (mut n, mut w) = (None, None);
                if let Ok(list) = res.Characteristics() {
                    for i in 0..list.Size().unwrap_or(0) {
                        let Ok(c) = list.GetAt(i) else { continue };
                        let Ok(g) = c.Uuid() else { continue };
                        let guid = as_uuid(g);
                        if guid == notify {
                            n = Some(c);
                        } else if guid == write {
                            w = Some(c);
                        }
                    }
                }
                match (n, w) {
                    (Some(n), Some(w)) => return Ok((n, w)),
                    (n, w) => {
                        last = format!("缺特征：notify 缺={} write 缺={}", n.is_none(), w.is_none())
                    }
                }
            } else {
                last = format!("特征枚举 {status:?}");
            }
            tokio::time::sleep(std::time::Duration::from_millis(400)).await;
        }
        Err(e(format!("找不到读写特征：{last}")))
    }

    /// 漫步者厂商服务 UUID 的固定后缀：型号只变高 4 位
    /// （W820NB 双金标版 = `48097901-1a48-11e9-ab14-d663bd873d93`，见 docs/CAPABILITY_MATRIX_8.5.3.md）。
    const EDIFIER_UUID_SUFFIX: &str = "-1a48-11e9-ab14-d663bd873d93";

    /// 按 UUID 后缀发现厂商服务（不知道型号时的路径）。
    async fn find_edifier_service(dev: &BluetoothLEDevice) -> Result<GattDeviceService> {
        use windows::Devices::Bluetooth::GenericAttributeProfile::GattDeviceServicesResult;
        let mut last = String::new();
        for _ in 0..6 {
            let res: GattDeviceServicesResult = match dev.GetGattServicesAsync() {
                Ok(op) => match wait_op(op).await {
                    Ok(r) => r,
                    Err(x) => {
                        last = format!("{x}");
                        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
                        continue;
                    }
                },
                Err(x) => {
                    last = format!("取服务失败：{x}");
                    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
                    continue;
                }
            };
            let status = res.Status().unwrap_or(GattCommunicationStatus::Unreachable);
            if status == GattCommunicationStatus::Success {
                if let Ok(list) = res.Services() {
                    for i in 0..list.Size().unwrap_or(0) {
                        let Ok(s) = list.GetAt(i) else { continue };
                        let Ok(g) = s.Uuid() else { continue };
                        if as_uuid(g).to_string().ends_with(EDIFIER_UUID_SUFFIX) {
                            return Ok(s);
                        }
                    }
                }
                last = "服务列表里没有漫步者厂商服务".into();
            } else {
                last = format!("状态 {status:?}");
            }
            tokio::time::sleep(std::time::Duration::from_millis(300)).await;
        }
        Err(e(format!("找不到漫步者厂商服务：{last}")))
    }

    /// 在厂商服务里按「能力」挑读写特征：能 Notify 的做通知，能 Write 的做写入。
    async fn find_edifier_characteristics(
        svc: &GattDeviceService,
    ) -> Result<(GattCharacteristic, GattCharacteristic)> {
        use windows::Devices::Bluetooth::GenericAttributeProfile::GattCharacteristicProperties;
        let mut last = String::new();
        for _ in 0..6 {
            let res = match svc.GetCharacteristicsAsync() {
                Ok(op) => match wait_op(op).await {
                    Ok(r) => r,
                    Err(x) => {
                        last = format!("{x}");
                        tokio::time::sleep(std::time::Duration::from_millis(400)).await;
                        continue;
                    }
                },
                Err(x) => {
                    last = format!("取特征失败：{x}");
                    tokio::time::sleep(std::time::Duration::from_millis(400)).await;
                    continue;
                }
            };
            let status = res.Status().unwrap_or(GattCommunicationStatus::Unreachable);
            if status == GattCommunicationStatus::Success {
                let (mut n, mut w) = (None, None);
                if let Ok(list) = res.Characteristics() {
                    for i in 0..list.Size().unwrap_or(0) {
                        let Ok(c) = list.GetAt(i) else { continue };
                        let p = c
                            .CharacteristicProperties()
                            .unwrap_or(GattCharacteristicProperties::None);
                        if p.contains(GattCharacteristicProperties::Notify) && n.is_none() {
                            n = Some(c);
                        } else if (p.contains(GattCharacteristicProperties::Write)
                            || p.contains(GattCharacteristicProperties::WriteWithoutResponse))
                            && w.is_none()
                        {
                            w = Some(c);
                        }
                    }
                }
                match (n, w) {
                    (Some(n), Some(w)) => return Ok((n, w)),
                    (n, w) => {
                        last = format!(
                            "缺特征：notify 缺={} write 缺={}",
                            n.is_none(),
                            w.is_none()
                        )
                    }
                }
            } else {
                last = format!("特征枚举 {status:?}");
            }
            tokio::time::sleep(std::time::Duration::from_millis(400)).await;
        }
        Err(e(format!("找不到读写特征：{last}")))
    }

    /// 主动扫描 BLE 广播（含扫描响应里的 LocalName）。
    ///
    /// 用途有二：① 未配对/刚开机时发现设备；② 读厂商数据里的 `bleVersion`/`encryption`
    /// 协商参数（EDC 的做法，见 `docs/PROTOCOL_SOURCE_8.5.3.md` §0）。
    pub async fn watch_advertisements(millis: u64) -> Vec<super::Adv> {
        use windows::Devices::Bluetooth::Advertisement::{
            BluetoothLEAdvertisementReceivedEventArgs, BluetoothLEAdvertisementWatcher,
            BluetoothLEScanningMode,
        };
        init_com();
        let found: Arc<Mutex<Vec<super::Adv>>> = Arc::new(Mutex::new(Vec::new()));
        let sink = found.clone();
        let watcher = match BluetoothLEAdvertisementWatcher::new() {
            Ok(w) => w,
            Err(_) => return Vec::new(),
        };
        let _ = watcher.SetScanningMode(BluetoothLEScanningMode::Active);
        let handler = TypedEventHandler::<
            BluetoothLEAdvertisementWatcher,
            BluetoothLEAdvertisementReceivedEventArgs,
        >::new(move |_w, args| {
            let Some(args) = args.as_ref() else {
                return Ok(());
            };
            let mac = args.BluetoothAddress().unwrap_or(0);
            let rssi = args.RawSignalStrengthInDBm().unwrap_or(0);
            let mut name = String::new();
            let mut mfr: Vec<(u16, Vec<u8>)> = Vec::new();
            if let Ok(adv) = args.Advertisement() {
                name = adv.LocalName().map(|s| s.to_string()).unwrap_or_default();
                if let Ok(list) = adv.ManufacturerData() {
                    for i in 0..list.Size().unwrap_or(0) {
                        let Ok(item) = list.GetAt(i) else { continue };
                        let company = item.CompanyId().unwrap_or(0);
                        let mut bytes = Vec::new();
                        if let Ok(buf) = item.Data() {
                            let len = buf.Length().unwrap_or(0) as usize;
                            if len > 0 {
                                if let Ok(reader) =
                                    windows::Storage::Streams::DataReader::FromBuffer(&buf)
                                {
                                    let mut tmp = vec![0u8; len];
                                    if reader.ReadBytes(&mut tmp).is_ok() {
                                        bytes = tmp;
                                    }
                                }
                            }
                        }
                        mfr.push((company, bytes));
                    }
                }
            }
            if let Ok(mut q) = sink.lock() {
                if !q.iter().any(|a| a.mac == mac) {
                    q.push(super::Adv { mac, name, rssi, mfr });
                }
            }
            Ok(())
        });
        if watcher.Received(&handler).is_err() {
            return Vec::new();
        }
        if watcher.Start().is_err() {
            return Vec::new();
        }
        tokio::time::sleep(std::time::Duration::from_millis(millis)).await;
        let _ = watcher.Stop();
        let out = match found.lock() {
            Ok(q) => q.clone(),
            Err(_) => Vec::new(),
        };
        out
    }
    /// 列出 Windows 已知的 BLE 端点（含已配对、未广播的耳机），返回 (地址, 名字)。
    pub async fn list_known() -> Vec<(u64, String)> {
        init_com();
        let mut out = Vec::new();
        let Ok(selector) = BluetoothLEDevice::GetDeviceSelectorFromPairingState(true) else {
            return out;
        };
        let Ok(op) = DeviceInformation::FindAllAsyncAqsFilter(&selector) else {
            return out;
        };
        let Ok(list) = wait_op(op).await else {
            return out;
        };
        for i in 0..list.Size().unwrap_or(0) {
            let Ok(info) = list.GetAt(i) else { continue };
            let name = info.Name().map(|s| s.to_string()).unwrap_or_default();
            let id = info.Id().map(|s| s.to_string()).unwrap_or_default();
            // id 形如 BluetoothLE#BluetoothLE<本地适配器>-<目标地址>
            if let Some(tail) = id.rsplit('-').next() {
                if let Some(mac) = parse_mac(tail) {
                    out.push((mac, name));
                }
            }
        }
        out
    }
}

/// 一条已建立的 BLE 链路。
pub struct Link {
    #[cfg(windows)]
    inner: win::Link,
    #[cfg(not(windows))]
    _marker: (),
}

impl Link {
    /// 按 MAC 直连 GATT 并订阅通知。
    pub async fn connect(
        mac: u64,
        service: Uuid,
        notify: Uuid,
        write: Uuid,
    ) -> std::result::Result<Self, ConnectError> {
        #[cfg(windows)]
        {
            return Ok(Self {
                inner: win::Link::connect(mac, service, notify, write).await?,
            });
        }
        #[cfg(not(windows))]
        {
            let _ = (mac, service, notify, write);
            Err(ConnectError("本平台没有 WinRT BLE".into()))
        }
    }

    /// 按 MAC 直连 GATT，服务与特征现场发现（不知道型号时用）。
    pub async fn connect_edifier(mac: u64) -> std::result::Result<Self, ConnectError> {
        #[cfg(windows)]
        {
            return Ok(Self {
                inner: win::Link::connect_edifier(mac).await?,
            });
        }
        #[cfg(not(windows))]
        {
            let _ = mac;
            Err(ConnectError("本平台没有 WinRT BLE".into()))
        }
    }

    /// 走「系统已登记的 LE 记录」建链，**不要求设备正在广播**。
    pub async fn connect_paired(mac: u64) -> std::result::Result<Self, ConnectError> {
        #[cfg(windows)]
        {
            return Ok(Self {
                inner: win::Link::connect_paired(mac).await?,
            });
        }
        #[cfg(not(windows))]
        {
            let _ = mac;
            Err(ConnectError("本平台没有 WinRT BLE".into()))
        }
    }

    pub fn name(&self) -> &str {
        #[cfg(windows)]
        {
            self.inner.name()
        }
        #[cfg(not(windows))]
        {
            ""
        }
    }

    /// 诊断用：列出系统里已登记的 LE 设备 `(id, name)`。
    pub async fn list_paired_le_diag() -> std::result::Result<Vec<(String, String)>, ConnectError> {
        #[cfg(windows)]
        {
            win::list_known_le().await
        }
        #[cfg(not(windows))]
        {
            Err(ConnectError("本平台没有 WinRT BLE".into()))
        }
    }

    pub fn mac(&self) -> u64 {
        #[cfg(windows)]
        {
            self.inner.mac()
        }
        #[cfg(not(windows))]
        {
            0
        }
    }

    pub fn is_connected(&self) -> bool {
        #[cfg(windows)]
        {
            self.inner.is_connected()
        }
        #[cfg(not(windows))]
        {
            false
        }
    }

    pub async fn send(&self, data: &[u8]) -> std::result::Result<(), ConnectError> {
        #[cfg(windows)]
        {
            self.inner.send(data).await
        }
        #[cfg(not(windows))]
        {
            let _ = data;
            Err(ConnectError("本平台没有 WinRT BLE".into()))
        }
    }

    pub fn drain(&self) -> Vec<Chunk> {
        #[cfg(windows)]
        {
            self.inner.drain()
        }
        #[cfg(not(windows))]
        {
            Vec::new()
        }
    }
}

impl Drop for Link {
    fn drop(&mut self) {
        #[cfg(windows)]
        {
            self.inner.disconnect();
        }
    }
}

/// 列出 Windows 已知的 BLE 端点；(地址, 名字)。
pub async fn list_known() -> Vec<(u64, String)> {
    #[cfg(windows)]
    {
        win::list_known().await
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}
