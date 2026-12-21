//! 系统音量（WASAPI 默认渲染端点的 `IAudioEndpointVolume`）。
//!
//! 为什么用系统音量而不是播放器音量：SMTC **没有**音量接口（`oneincase/media-bridge`
//! 的 README 也明确写了 Windows 上不提供音量写入，因为 GSMTC 没有这个概念）。用户要
//! 「音量调节」，能真实生效的只有系统端点音量——它改的就是耳机听到的响度。
//!
//! 边界要说清：这是**整个系统输出**的音量，不是单个播放器的音量。界面上按「系统音量」
//! 呈现，不写成「播放器音量」。
//!
//! 实现走 COM：`CoInitializeEx` 在这条线程只做一次（与本仓库 `media.rs` 同一手法），
//! 每次读写都重新 `CoCreateInstance` 枚举器太贵，所以把端点音量接口缓存在线程本地。

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VolumeInfo {
    /// 0.0 – 1.0 的主音量。
    pub level: f32,
    pub muted: bool,
    /// 端点友好名，便于用户核对改的是不是他以为的那个设备。
    pub device: Option<String>,
}

/// 读系统音量。失败返回中文错误（不静默返回 0）。
pub async fn read() -> Result<VolumeInfo, String> {
    #[cfg(windows)]
    {
        return worker::run(|| async { win::read().await }).await;
    }
    #[cfg(not(windows))]
    {
        Err("当前平台不支持读取系统音量（仅 Windows 提供 WASAPI）".into())
    }
}

/// 设置主音量（0.0 – 1.0，越界夹到范围内）。
pub async fn set_level(level: f32) -> Result<VolumeInfo, String> {
    #[cfg(windows)]
    {
        let level = level.clamp(0.0, 1.0);
        return worker::run(move || async move { win::set_level(level).await }).await;
    }
    #[cfg(not(windows))]
    {
        let _ = level;
        Err("当前平台不支持设置系统音量（仅 Windows 提供 WASAPI）".into())
    }
}

/// 静音开关。
pub async fn set_muted(muted: bool) -> Result<VolumeInfo, String> {
    #[cfg(windows)]
    {
        return worker::run(move || async move { win::set_muted(muted).await }).await;
    }
    #[cfg(not(windows))]
    {
        let _ = muted;
        Err("当前平台不支持静音控制（仅 Windows 提供 WASAPI）".into())
    }
}

/// 常驻工作线程：COM 只初始化一次，所有端点音量调用都排到它上面。
#[cfg(windows)]
mod worker {
    use std::sync::OnceLock;

    type Job = Box<dyn FnOnce(&tokio::runtime::Runtime) + Send + 'static>;

    static TX: OnceLock<std::sync::mpsc::Sender<Job>> = OnceLock::new();

    fn sender() -> &'static std::sync::mpsc::Sender<Job> {
        TX.get_or_init(|| {
            let (tx, rx) = std::sync::mpsc::channel::<Job>();
            std::thread::Builder::new()
                .name("wasapi".into())
                .spawn(move || {
                    let rt = match tokio::runtime::Builder::new_current_thread()
                        .enable_all()
                        .build()
                    {
                        Ok(rt) => rt,
                        Err(e) => {
                            eprintln!("[volume] 工作线程启动失败：{e}");
                            return;
                        }
                    };
                    super::win::init_com();
                    while let Ok(job) = rx.recv() {
                        job(&rt);
                    }
                })
                .expect("创建音量线程失败");
            tx
        })
    }

    pub async fn run<T, F, Fut>(f: F) -> Result<T, String>
    where
        T: Send + 'static,
        F: FnOnce() -> Fut + Send + 'static,
        Fut: std::future::Future<Output = Result<T, String>> + 'static,
    {
        let (otx, orx) = tokio::sync::oneshot::channel();
        let job: Job = Box::new(move |rt| {
            let _ = otx.send(rt.block_on(f()));
        });
        sender()
            .send(job)
            .map_err(|_| "音量线程已退出（应用正在关闭？）".to_string())?;
        orx.await.map_err(|_| "音量任务被取消".to_string())?
    }
}

#[cfg(windows)]
mod win {
    use super::VolumeInfo;
    use windows::core::GUID;
    use windows::Win32::Foundation::PROPERTYKEY;
    use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
    use windows::Win32::Media::Audio::{
        eRender, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator, ERole,
    };
    use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED, STGM_READ,
    };

    pub fn init_com() {
        // 幂等：已初始化时返回 S_FALSE / RPC_E_CHANGED_MODE，均可忽略。
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
    }

    /// 默认渲染端点（耳机当前在用的那个输出）。
    fn default_device() -> Result<IMMDevice, String> {
        unsafe {
            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                    .map_err(|e| format!("创建音频设备枚举器失败：{e}"))?;
            enumerator
                .GetDefaultAudioEndpoint(eRender, ERole(0))
                .map_err(|e| format!("取默认播放设备失败（没有可用的输出设备？）：{e}"))
        }
    }

    /// 端点友好名。读不到就 `None`（不编名字）。
    fn device_name(device: &IMMDevice) -> Option<String> {
        unsafe {
            let store = device.OpenPropertyStore(STGM_READ).ok()?;
            // PKEY_Device_FriendlyName = {a45c254e-df1c-4efd-8020-67d146a850e0}, 14
            let key = PROPERTYKEY {
                fmtid: GUID::from_u128(0xa45c254e_df1c_4efd_8020_67d146a850e0),
                pid: 14,
            };
            let value: PROPVARIANT = store.GetValue(&key).ok()?;
            let text = value.to_string();
            let trimmed = text.trim().trim_matches('\0').trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            }
        }
    }

    fn endpoint_volume() -> Result<IAudioEndpointVolume, String> {
        let device = default_device()?;
        unsafe {
            device
                .Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None)
                .map_err(|e| format!("打开音量控制失败：{e}"))
        }
    }

    fn snapshot(volume: &IAudioEndpointVolume) -> Result<VolumeInfo, String> {
        unsafe {
            let level = volume
                .GetMasterVolumeLevelScalar()
                .map_err(|e| format!("读主音量失败：{e}"))?;
            let muted = volume
                .GetMute()
                .map(|m| m.as_bool())
                .map_err(|e| format!("读静音状态失败：{e}"))?;
            let device = default_device().ok().and_then(|d| device_name(&d));
            Ok(VolumeInfo {
                level,
                muted,
                device,
            })
        }
    }

    pub async fn read() -> Result<VolumeInfo, String> {
        let volume = endpoint_volume()?;
        snapshot(&volume)
    }

    pub async fn set_level(level: f32) -> Result<VolumeInfo, String> {
        let volume = endpoint_volume()?;
        unsafe {
            volume
                .SetMasterVolumeLevelScalar(level, std::ptr::null())
                .map_err(|e| format!("设置音量失败：{e}"))?;
        }
        snapshot(&volume)
    }

    pub async fn set_muted(muted: bool) -> Result<VolumeInfo, String> {
        let volume = endpoint_volume()?;
        unsafe {
            volume
                .SetMute(muted, std::ptr::null())
                .map_err(|e| format!("设置静音失败：{e}"))?;
        }
        snapshot(&volume)
    }


}
