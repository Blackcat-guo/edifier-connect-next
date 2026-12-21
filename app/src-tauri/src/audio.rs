//! 系统音频端点信息（需求 9：悬浮窗显示「所使用的采样率」）。
//!
//! 依据：本耳机协议里**没有**「当前采样率」命令。8.5.3 里能读到的只有
//! `0x68`（回 1 字节）与 `0x91`（回 2 字节）两个解码能力值，且源码里没有枚举量值表
//! （见 `docs/PROTOCOL_PAYLOADS_8.5.3.md` §5/§9）。所以采样率只能从系统侧音频端点取。
//!
//! 取法（只读注册表，不改任何系统设置）：
//! `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\Render\{端点GUID}\Properties`
//! - `{a45c254e-df1c-4efd-8020-67d146a850e0},2`（PKEY_Device_FriendlyName）：显示名，实测常是「耳机」这种泛称
//! - `{b3f8fa53-0004-438e-9003-51a46e139bfc},2`（PKEY_DeviceInterface_FriendlyName）：
//!   接口实例路径，例如 `{1}.BTHENUM\{0000110B-0000-1000-8000-00805F9B34FB}_LOCALMFG&0002\8&…&CC14BC1E960E_C00000000`
//!   ——这里才有「是不是蓝牙、哪个 profile、哪只耳机（MAC）」的信息
//! - `{f19f064d-082c-4e27-bc73-6882a1bb8e4c},0`（PKEY_AudioEngine_DeviceFormat）：设备格式
//!
//! **实测格式布局（2026-10-22 本机取证）**：该 blob **不是**裸 WAVEFORMATEX，前面有 8 字节头
//! `41 00 00 00 01 00 00 00`，WAVEFORMATEX(EXTENSIBLE) 从偏移 **8** 开始。原始样本：
//! - A2DP 端点：`41 00 00 00 01 00 00 00 | fe ff 02 00 80 bb 00 00 00 ee 02 00 04 00 10 00`
//!   → 0xFFFE(EXTENSIBLE) / 2ch / **48000 Hz** / 192000 Bps / blockAlign 4 / 16 bit
//! - HFP 端点：`… | fe ff 01 00 80 3e 00 00 00 7d 00 00 02 00 10 00` → 1ch / **16000 Hz**（免提通道，不是听歌速率）
//! - 另一 A2DP 端点：`… | fe ff 02 00 44 ac 00 00 10 b1 02 00 04 00 10 00` → 2ch / **44100 Hz**
//! 所以必须按 profile 选端点（`0000110B` = A2DP），否则会拿到免提的 16 kHz 而显示成「耳机采样率」。
//!
//! 诚实边界：这是**系统渲染端点**的格式，不是耳机链路协商值；系统用 SBC/AAC/LDAC 哪一档、
//! 是否重采样，Windows 都不通过公开 API 暴露。界面标的必须是「系统端点」，不能写成耳机采样率。

/// blob 头长度（实测；见文件头注释的三组样本）。
const BLOB_HEADER: usize = 8;

/// A2DP profile 的服务 UUID 片段（注册表接口路径里全大写，比较时统一小写）。
const A2DP_MARKER: &str = "0000110b";

fn parse_at(blob: &[u8], off: usize) -> Option<(u32, u16, u16)> {
    if blob.len() < off + 18 {
        return None;
    }
    let tag = u16::from_le_bytes([blob[off], blob[off + 1]]);
    // 只接受 PCM(1) 与 WAVE_FORMAT_EXTENSIBLE(0xFFFE)，其它（含错位读到的垃圾）一律不放行。
    if tag != 1 && tag != 0xFFFE {
        return None;
    }
    let channels = u16::from_le_bytes([blob[off + 2], blob[off + 3]]);
    let rate = u32::from_le_bytes([blob[off + 4], blob[off + 5], blob[off + 6], blob[off + 7]]);
    let bits = u16::from_le_bytes([blob[off + 14], blob[off + 15]]);
    if !(8_000..=768_000).contains(&rate) || channels == 0 || channels > 32 || bits == 0 || bits > 64 {
        return None;
    }
    Some((rate, channels, bits))
}

/// 从 `PKEY_AudioEngine_DeviceFormat` 的 blob 取 (采样率, 声道数, 位深)。
///
/// 先按实测布局（偏移 8）解析，失败再按裸 WAVEFORMATEX（偏移 0）解析——
/// 不同来源/版本的封装可能不同，两条都试才不至于静默丢掉信息。
pub fn parse_waveformatex(blob: &[u8]) -> Option<(u32, u16, u16)> {
    parse_at(blob, BLOB_HEADER).or_else(|| parse_at(blob, 0))
}

/// 人类可读描述，给界面直接显示。
pub fn describe(rate: u32, channels: u16, bits: u16) -> String {
    let ch = match channels {
        1 => "单声道".to_string(),
        2 => "立体声".to_string(),
        n => format!("{n} 声道"),
    };
    if rate % 1000 == 0 {
        format!("{} kHz · {ch} · {bits} bit", rate / 1000)
    } else {
        format!("{:.1} kHz · {ch} · {bits} bit", rate as f64 / 1000.0)
    }
}

/// 一个音频端点。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EndpointFormat {
    pub device: String,
    pub sample_rate: u32,
    pub channels: u16,
    pub bits: u16,
    /// 该端点绑定的驱动（注册表 `DEVPKEY_Device_DriverInfPath` 原值，形如
    /// `microsoft_bluetooth_a2dp_src.inf:00a2c5fc:...:BthA2dpSrc:10.0.26100.1:BTHENUM\...`）。
    /// 这是判断「系统在用哪家的 A2DP 栈」的机器可读证据。
    pub driver: Option<String>,
    /// 端点接口路径（`DEVPKEY_Device_Interface`）。蓝牙端点为
    /// `{1}.BTHENUM\{0000110B-...}_LOCALMFG&0002\8&..._CC14BC1E960E`；USB 有线端点为
    /// `{1}.USB\VID_2D99&PID_E029&MI_00\9&...&0000`（本机实测，见 `wired_usb`）。
    pub interface: String,
}

impl EndpointFormat {
    pub fn summary(&self) -> String {
        describe(self.sample_rate, self.channels, self.bits)
    }

    /// 该端点是否走 USB 有线音频。
    pub fn is_usb(&self) -> bool {
        is_usb_interface(&self.interface)
    }
}

/// 漫步者 USB 厂商 ID（本机实测 `USB\VID_2D99&PID_E029` 为 W820NB 双金标版的有线音频+媒体键复合设备）。
const EDIFIER_USB_VID: &str = "usb\\vid_2d99";

/// MMDevices 端点 `DeviceState` 的语义判定：只有 `1` 表示当前在位。
///
/// 取值来自 Windows 音频端点状态位（1=ACTIVE 2=DISABLED 4=NOTPRESENT 8=UNPLUGGED），
/// 本机实测：插着 USB-C 时漫步者端点 `DeviceState=1`，拔线后变成别的值。
pub fn endpoint_active(state: u32) -> bool {
    state == 1
}

/// 接口路径是否指向漫步者的 USB 有线音频端点。
/// 依据（本机实测 2026-10-22，注册表 `MMDevices\Audio\Render\{guid}\Properties`）：
/// 有线时出现 `{1}.USB\VID_2D99&PID_E029&MI_00\9&2DA35906&1&0000`，驱动
/// `wdma_usb.inf:...:USBAudio:...:USB\Class_01`；蓝牙时是 `{1}.BTHENUM\{0000110B-...}`。
pub fn is_usb_interface(interface: &str) -> bool {
    interface.to_lowercase().contains(EDIFIER_USB_VID)
}

/// 取漫步者 USB 有线音频端点（插着 USB-C 数据线时存在）。
///
/// 存在的意义不是「走 USB 控制耳机」——实测该 HID 接口没有 Output/Feature 报告，
/// 控制通道始终是蓝牙 SPP。这里只用于告诉用户「现在是插着线的」，
/// 并作为需求 3「插线时蓝牙控制照旧可用」的可观测证据。
pub fn wired_usb() -> Option<EndpointFormat> {
    imp::candidates()
        .into_iter()
        .filter(|c| is_usb_interface(&c.interface))
        .filter_map(|c| {
            let (rate, channels, bits) = parse_waveformatex(&c.blob)?;
            Some(EndpointFormat {
                device: c.label,
                sample_rate: rate,
                channels,
                bits,
                driver: c.driver,
                interface: c.interface,
            })
        })
        .max_by_key(|e| e.sample_rate)
}

/// 候选端点打分：MAC 命中 > A2DP/USB 接口 > 名字命中。
fn score(interface: &str, label: &str, mac: Option<&str>, keyword: Option<&str>) -> i32 {
    let iface = interface.to_lowercase();
    let name = label.to_lowercase();
    let mut s = 0;
    if let Some(m) = mac {
        let m = m.to_lowercase().replace([':', '-'], "");
        if m.len() >= 6 && iface.contains(&m) {
            s += 4;
        }
    }
    if iface.contains(A2DP_MARKER) || iface.contains("usb") {
        s += 2;
    }
    if let Some(k) = keyword {
        let k = k.to_lowercase();
        if !k.is_empty() && (name.contains(&k) || iface.contains(&k)) {
            s += 1;
        }
    }
    s
}

/// 带缓存地取当前端点（逐键枚举注册表约数毫秒，不值得每 300ms 泵一次）。
/// 缓存 3 秒；型号或 MAC 变化立即失效。
pub fn current(model: Option<&str>, mac: Option<&str>) -> Option<EndpointFormat> {
    use std::sync::{Mutex, OnceLock};
    use std::time::{Duration, Instant};

    type Cache = Option<(Instant, String, Option<EndpointFormat>)>;
    static CACHE: OnceLock<Mutex<Cache>> = OnceLock::new();
    let key = format!("{}|{}", model.unwrap_or_default(), mac.unwrap_or_default());
    let lock = CACHE.get_or_init(|| Mutex::new(None));

    if let Ok(guard) = lock.lock() {
        if let Some((at, cached_key, value)) = guard.as_ref() {
            if *cached_key == key && at.elapsed() < Duration::from_secs(3) {
                return value.clone();
            }
        }
    }

    let found = find_best(model, mac);
    if let Ok(mut guard) = lock.lock() {
        *guard = Some((Instant::now(), key, found.clone()));
    }
    found
}

/// 在所有渲染端点里挑一个最像「当前耳机」的。
pub fn find_best(model: Option<&str>, mac: Option<&str>) -> Option<EndpointFormat> {
    imp::candidates()
        .into_iter()
        .filter_map(|c| {
            let (rate, channels, bits) = parse_waveformatex(&c.blob)?;
            let s = score(&c.interface, &c.label, mac, model);
            Some((
                s,
                EndpointFormat {
                    device: c.label,
                    sample_rate: rate,
                    channels,
                    bits,
                    driver: c.driver,
                    interface: c.interface,
                },
            ))
        })
        .max_by(|a, b| a.0.cmp(&b.0).then(a.1.sample_rate.cmp(&b.1.sample_rate)))
        .map(|(_, e)| e)
}

#[cfg(windows)]
mod imp {
    use winreg::enums::{HKEY_LOCAL_MACHINE, KEY_READ};
    use winreg::RegKey;

    const RENDER_PATH: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\Render";
    const PKEY_FRIENDLY_NAME: &str = "{a45c254e-df1c-4efd-8020-67d146a850e0},2";
    const PKEY_INTERFACE_NAME: &str = "{b3f8fa53-0004-438e-9003-51a46e139bfc},2";
    const PKEY_DEVICE_FORMAT: &str = "{f19f064d-082c-4e27-bc73-6882a1bb8e4c},0";
    /// DEVPKEY_Device_DriverInfPath（本机实测值形如
    /// `microsoft_bluetooth_a2dp_src.inf:00a2c5fc7d8ad5f7:BthA2dpSrc:10.0.26100.1:BTHENUM\{...}`）。
    const PKEY_DRIVER: &str = "{83da6326-97a6-4088-9453-a1923f573b29},3";

    pub struct Candidate {
        pub label: String,
        pub interface: String,
        pub blob: Vec<u8>,
        pub driver: Option<String>,
    }

    pub fn candidates() -> Vec<Candidate> {
        let mut out = Vec::new();
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        let Ok(render) = hklm.open_subkey_with_flags(RENDER_PATH, KEY_READ) else {
            return out;
        };
        for guid in render.enum_keys().flatten() {
            // 端点是否「当前在位」。
            //
            // MMDevices 下的端点键在设备拔掉后**不会被删除**，只会把 `DeviceState`
            // 从 1(ACTIVE) 改掉（2=禁用 / 4=不存在 / 8=未插入）。只判断「注册表里有没有
            // 这个键」会把拔掉的线永久当成「还插着」——本机实测 2026-10-23 02:32：用户
            // 已拔线，界面仍显示「已插线（USB 有线音频）」，因为端点键还在。
            let active = render
                .open_subkey_with_flags(&guid, KEY_READ)
                .ok()
                .and_then(|k| k.get_value::<u32, _>("DeviceState").ok())
                .map(super::endpoint_active)
                // 老系统没有该值时保守按「在位」处理，宁可多显示一行提示，
                // 也不要让「插线检测」在缺少字段的机器上永远失效。
                .unwrap_or(true);
            if !active {
                continue;
            }
            let Ok(props) = render.open_subkey_with_flags(format!(r"{guid}\Properties"), KEY_READ) else {
                continue;
            };
            let label: String = match props.get_value(PKEY_FRIENDLY_NAME) {
                Ok(v) => v,
                Err(_) => continue,
            };
            let interface: String = props.get_value(PKEY_INTERFACE_NAME).unwrap_or_default();
            let Ok(raw) = props.get_raw_value(PKEY_DEVICE_FORMAT) else {
                continue;
            };
            let driver: Option<String> = props.get_value(PKEY_DRIVER).ok();
            // `get_raw_value` 返回 `RegValue.bytes: Cow<[u8]>`（注册表 REG_BINARY 原样字节，未做类型转换）。
            out.push(Candidate { label, interface, blob: raw.bytes.to_vec(), driver });
        }
        out
    }
}

#[cfg(not(windows))]
mod imp {
    pub struct Candidate {
        pub label: String,
        pub interface: String,
        pub blob: Vec<u8>,
        pub driver: Option<String>,
    }

    /// 非 Windows 平台暂不支持（本 crate 目前只出 Windows 产物）。
    pub fn candidates() -> Vec<Candidate> {
        Vec::new()
    }
}

#[cfg(test)]
mod ldac_stack_tests {
    use super::*;

    #[test]
    fn reads_a_plausible_windows_build() {
        // 本机实测：CurrentBuildNumber 形如 26100（可能带 UBR）。读不到就直接失败，
        // 免得「检测器写错了」被静默吞掉。
        let build = windows_build().expect("应能读到 CurrentBuildNumber");
        let major: u32 = build
            .split('.')
            .next()
            .and_then(|s| s.parse().ok())
            .expect("版本号应是数字");
        assert!(major >= 10_000, "Windows 10 及以上的内部版本号应 >= 10000，实得 {build}");
    }

    #[test]
    fn stack_reports_build_and_keeps_endpoint_fields_consistent() {
        let s = ldac_stack(None, None);
        assert!(s.windows_build.is_some());
        // 端点是「读得到才有」，读到时格式文案与采样率必须同时存在（不能只有一半）。
        assert_eq!(s.endpoint_format.is_some(), s.endpoint_rate.is_some());
        // 第三方驱动列表是事实型输出：不塞占位字符串。
        assert!(s.third_party_drivers.iter().all(|d| !d.trim().is_empty()));
    }
}
#[cfg(test)]
mod driver_binding_tests {
    use super::*;

    /// 本机实测原值（`{83da6326-...},3`），照抄不做修饰。
    const REAL: &str = r"microsoft_bluetooth_a2dp_src.inf:00a2c5fc7d8ad5f7:BthA2dpSrc:10.0.26100.1:BTHENUM\{0000110B-0000-1000-8000-00805F9B34FB}";

    #[test]
    fn splits_inf_and_service_from_real_binding() {
        let (inf, service) = parse_driver_binding(REAL).expect("本机原值应能解析");
        assert_eq!(inf, "microsoft_bluetooth_a2dp_src.inf");
        assert_eq!(service, "BthA2dpSrc");
    }

    #[test]
    fn rejects_malformed_bindings_instead_of_guessing() {
        assert_eq!(parse_driver_binding(""), None);
        assert_eq!(parse_driver_binding("onlyone"), None);
        assert_eq!(parse_driver_binding("a.inf:hash"), None);
        // service 为空也算不合格：不能让调用方把空串当成「有第三方驱动」。
        assert_eq!(parse_driver_binding("a.inf:hash:"), None);
    }

    #[test]
    fn inbox_stack_is_detected_on_this_machine() {
        let s = ldac_stack(None, None);
        if let Some(service) = s.endpoint_driver_service.as_deref() {
            // 本机当前绑定的是微软自带栈；若将来装了第三方驱动，这个断言会失效，
            // 所以只在驱动名确实是 BthA2dp* 时要求 true，其余只做一致性检查。
            if service.starts_with("BthA2dp") {
                assert!(s.inbox_a2dp_stack, "驱动是 {service} 却报不是自带栈");
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    /// 本机实测的 A2DP 端点 blob（48 kHz / 立体声 / 16 bit），前 8 字节是头。
    fn a2dp_48k() -> Vec<u8> {
        let mut v = vec![0x41, 0, 0, 0, 0x01, 0, 0, 0];
        v.extend_from_slice(&[0xfe, 0xff, 0x02, 0x00, 0x80, 0xbb, 0x00, 0x00]);
        v.extend_from_slice(&[0x00, 0xee, 0x02, 0x00, 0x04, 0x00, 0x10, 0x00]);
        v.extend_from_slice(&[0x16, 0x00, 0x10, 0x00]);
        v
    }

    /// 本机实测的 HFP（免提）端点 blob：16 kHz / 单声道 / 16 bit。
    fn hfp_16k() -> Vec<u8> {
        let mut v = vec![0x41, 0, 0, 0, 0x01, 0, 0, 0];
        v.extend_from_slice(&[0xfe, 0xff, 0x01, 0x00, 0x80, 0x3e, 0x00, 0x00]);
        v.extend_from_slice(&[0x00, 0x7d, 0x00, 0x00, 0x02, 0x00, 0x10, 0x00]);
        v.extend_from_slice(&[0x16, 0x00, 0x10, 0x00]);
        v
    }

    /// 本机实测的另一 A2DP 端点：44.1 kHz / 立体声 / 16 bit。
    fn a2dp_44k() -> Vec<u8> {
        let mut v = vec![0x41, 0, 0, 0, 0x01, 0, 0, 0];
        v.extend_from_slice(&[0xfe, 0xff, 0x02, 0x00, 0x44, 0xac, 0x00, 0x00]);
        v.extend_from_slice(&[0x10, 0xb1, 0x02, 0x00, 0x04, 0x00, 0x10, 0x00]);
        v.extend_from_slice(&[0x16, 0x00, 0x10, 0x00]);
        v
    }

    #[test]
    fn parses_real_windows_blobs() {
        assert_eq!(parse_waveformatex(&a2dp_48k()), Some((48_000, 2, 16)));
        assert_eq!(parse_waveformatex(&hfp_16k()), Some((16_000, 1, 16)));
        assert_eq!(parse_waveformatex(&a2dp_44k()), Some((44_100, 2, 16)));
    }

    #[test]
    fn also_accepts_bare_waveformatex() {
        // 没有 8 字节头的裸 WAVEFORMATEX（PCM，48 kHz，立体声，16 bit）。
        let mut v = vec![0x01, 0x00, 0x02, 0x00, 0x80, 0xbb, 0x00, 0x00];
        v.extend_from_slice(&[0x00, 0xee, 0x02, 0x00, 0x04, 0x00, 0x10, 0x00, 0x00, 0x00]);
        assert_eq!(parse_waveformatex(&v), Some((48_000, 2, 16)));
    }

    #[test]
    fn rejects_short_or_silly_blocks() {
        assert_eq!(parse_waveformatex(&[]), None);
        assert_eq!(parse_waveformatex(&[0u8; 17]), None);
        // 头里是随机字节、偏移 0/8 都读不出合法 tag 时必须返回 None，而不是编一个数。
        assert_eq!(parse_waveformatex(&[0x99u8; 48]), None);
    }

    #[test]
    fn scores_prefer_mac_then_a2dp() {
        let a2dp = "{1}.BTHENUM\\{0000110B-0000-1000-8000-00805F9B34FB}_LOCALMFG&0002\\8&1D9F43F5&0&CC14BC1E960E_C00000000";
        let hfp = "{1}.BTHHENUM\\BTHHFPAUDIO\\9&3235CB48&0&97";
        let usb = "{1}.USB\\VID_2D99&PID_E029&MI_00\\7&2A1B3C4D&0&0000";
        // 有 MAC 时，命中 MAC 的 A2DP 端点压过其它一切。
        assert!(score(a2dp, "耳机", Some("CC14BC1E960E"), None) > score(hfp, "耳机", Some("CC14BC1E960E"), None));
        // 没给 MAC 时，A2DP / USB 也优于免提通道（16 kHz 那种不能当听歌速率）。
        assert!(score(a2dp, "耳机", None, None) > score(hfp, "耳机", None, None));
        assert!(score(usb, "耳机", None, None) > score(hfp, "耳机", None, None));
        // 名字命中只加 1 分，不会盖过 A2DP 的 2 分。
        assert!(score(a2dp, "耳机", None, None) > score(hfp, "EDIFIER", None, Some("EDIFIER")));
    }

    #[test]
    fn describes_human_readable() {
        assert_eq!(describe(48_000, 2, 24), "48 kHz · 立体声 · 24 bit");
        assert_eq!(describe(44_100, 1, 16), "44.1 kHz · 单声道 · 16 bit");
        assert_eq!(describe(16_000, 1, 16), "16 kHz · 单声道 · 16 bit");
    }

    /// 真机取数验证（依赖本机注册表里有已配对的 W820NB，故默认 ignore）。
    /// 跑法：`cargo test -p edifier-connect-next finds_real_endpoint -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn finds_real_endpoint_on_this_machine() {
        let e = find_best(Some("W820NB"), Some("CC14BC1E960E")).expect("本机应能读到渲染端点格式");
        println!("端点={} 格式={}", e.device, e.summary());
        assert!(e.sample_rate >= 8_000, "采样率不合理：{}", e.sample_rate);
    }
}

/// Windows 蓝牙音频栈的「能不能真的走 LDAC」取证结果。
///
/// 诚实边界：Windows 自带 A2DP 栈不提供 LDAC（只有 SBC / AAC），要真正用 LDAC 必须装
/// 第三方 A2DP 驱动（例如 Alternative A2DP Driver）。这一点**本机无法用公开 API 直接测量**，
/// 所以这里只报「实测得到的事实」：
/// 1. Windows 版本号（注册表真实值）；
/// 2. 除微软自带外，是否装了别的蓝牙音频驱动（扫 Services 得到，名字照抄）；
/// 3. 当前 A2DP 渲染端点的格式（来自 `current()`，48k/16bit 之类）。
/// 结论文案由前端按这三条拼，不在这里编造「已启用 LDAC」。
#[derive(Debug, Clone, serde::Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct LdacStack {
    /// 形如 `26100.1742`（CurrentBuildNumber + UBR）；读不到就是 None。
    pub windows_build: Option<String>,
    /// 非微软的蓝牙音频相关驱动服务显示名（可能为空）。
    pub third_party_drivers: Vec<String>,
    /// 系统 A2DP 端点格式文案（`48 kHz · 立体声 · 16 bit`），与耳机侧 LDAC 档位是两条独立证据。
    pub endpoint_format: Option<String>,
    /// 系统端点采样率（Hz）。
    pub endpoint_rate: Option<u32>,
    /// 该端点绑定的驱动 INF 文件名（`microsoft_bluetooth_a2dp_src.inf` 之类）。
    pub endpoint_driver_inf: Option<String>,
    /// 该端点绑定的驱动服务名（`BthA2dpSrc` 之类）。
    pub endpoint_driver_service: Option<String>,
    /// 端点驱动就是微软自带 A2DP 栈（`BthA2dp*`）时为 true。
    /// 该栈只支持 SBC / AAC，因此为 true 时「Windows 侧走 LDAC」不可能成立——这是**事实判定**，
    /// 依据是驱动绑定值，不是猜。
    pub inbox_a2dp_stack: bool,
    /// 当前系统音频端点是否走 USB 有线（插着 USB-C 数据线）。
    pub endpoint_is_usb: bool,
    /// 漫步者 USB 有线音频端点存在时的事实（含格式），否则 None。
    pub wired_audio: Option<String>,
}

/// 微软自带的蓝牙音频服务/驱动名（不当作「第三方 LDAC 驱动」）。
const INBOX_DRIVERS: [&str; 6] = [
    "BthA2dp",
    "BthAvrcpTg",
    "BthHFEnum",
    "BthMini",
    "BthLEEnum",
    "Microsoft Bluetooth",
];

pub fn ldac_stack(model: Option<&str>, mac: Option<&str>) -> LdacStack {
    let endpoint = current(model, mac);
    let binding = endpoint.as_ref().and_then(|e| e.driver.as_deref()).and_then(parse_driver_binding);
    let (inf, service) = match binding {
        Some((inf, service)) => (Some(inf), Some(service)),
        None => (None, None),
    };
    let inbox = service
        .as_deref()
        .map(|s| s.to_ascii_lowercase().starts_with("btha2dp"))
        .unwrap_or(false);
    let endpoint_is_usb = endpoint.as_ref().map(|e| e.is_usb()).unwrap_or(false);
    let wired = wired_usb();
    LdacStack {
        windows_build: windows_build(),
        third_party_drivers: third_party_bt_audio_drivers(),
        endpoint_rate: endpoint.as_ref().map(|e| e.sample_rate),
        endpoint_format: endpoint.map(|e| e.summary()),
        endpoint_driver_inf: inf,
        endpoint_driver_service: service,
        inbox_a2dp_stack: inbox,
        endpoint_is_usb,
        wired_audio: wired.map(|e| e.summary()),
    }
}

/// 拆注册表里的 `INF:hash:service:version:instance` 绑定串。
///
/// 本机实测原值（W820NB 的 A2DP 渲染端点）：
/// `microsoft_bluetooth_a2dp_src.inf:00a2c5fc7d8ad5f7:BthA2dpSrc:10.0.26100.1:BTHENUM\{0000110B-...}`。
/// 只取前两段有意义的部分（INF 与 service）；格式不符就返回 None，不猜。
pub fn parse_driver_binding(raw: &str) -> Option<(String, String)> {
    let mut parts = raw.split(':');
    let inf = parts.next()?.trim();
    let _hash = parts.next()?;
    let service = parts.next()?.trim();
    if inf.is_empty() || service.is_empty() {
        return None;
    }
    Some((inf.to_string(), service.to_string()))
}

/// 读 `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion` 的 showstopper 版本号。
/// 只有 Windows 有注册表；其它目标返回 `None`（`ldac_stack` 会照实显示「未读到」）。
#[cfg(windows)]
fn windows_build() -> Option<String> {
    let hklm = winreg::RegKey::predef(winreg::enums::HKEY_LOCAL_MACHINE);
    let key = hklm
        .open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")
        .ok()?;
    let build: String = key.get_value("CurrentBuildNumber").ok()?;
    let ubr: Option<u32> = key.get_value("UBR").ok();
    Some(match ubr {
        Some(u) => format!("{build}.{u}"),
        None => build,
    })
}

#[cfg(not(windows))]
fn windows_build() -> Option<String> {
    None
}

/// 扫 `HKLM\SYSTEM\CurrentControlSet\Services` 的 DisplayName，挑出与蓝牙音频相关、
/// 且不是微软自带的驱动。只报**名字**，不猜它支不支持 LDAC（用户自己能认出来）。
#[cfg(windows)]
fn third_party_bt_audio_drivers() -> Vec<String> {
    let hklm = winreg::RegKey::predef(winreg::enums::HKEY_LOCAL_MACHINE);
    let Ok(services) = hklm.open_subkey(r"SYSTEM\CurrentControlSet\Services") else {
        return Vec::new();
    };
    let mut found: Vec<String> = Vec::new();
    for name in services.enum_keys().flatten() {
        let Ok(key) = services.open_subkey(&name) else {
            continue;
        };
        let display: String = key.get_value("DisplayName").unwrap_or_default();
        let probe = format!("{name} {display}").to_lowercase();
        let audio_like = probe.contains("a2dp")
            || probe.contains("bluetooth audio")
            || probe.contains("蓝牙音频")
            || probe.contains("ldac")
            || probe.contains("aptx");
        if !audio_like {
            continue;
        }
        if INBOX_DRIVERS
            .iter()
            .any(|inbox| name.eq_ignore_ascii_case(inbox) || display.contains(inbox))
        {
            continue;
        }
        let label = if display.trim().is_empty() {
            name
        } else {
            format!("{display}（{name}）")
        };
        found.push(label);
    }
    found.sort();
    found.dedup();
    found
}

/// 非 Windows 目标没有这些服务键；返回空表（UI 会显示「未检测到」而不是谎报）。
#[cfg(not(windows))]
fn third_party_bt_audio_drivers() -> Vec<String> {
    Vec::new()
}





#[cfg(test)]
mod wired_tests {
    use super::*;

    #[test]
    fn only_active_state_counts_as_present() {
        // 1=ACTIVE 才算插着；其余（2 禁用 / 4 不存在 / 8 未插入）都不是。
        assert!(endpoint_active(1));
        for s in [0u32, 2, 3, 4, 8, 0x10] {
            assert!(!endpoint_active(s), "DeviceState={s} 不应判为在位");
        }
    }

    /// 本机实测的两个接口路径原值（2026-10-22，`MMDevices\Audio\Render`）。
    const USB_IFACE: &str =
        r"{1}.USB\VID_2D99&PID_E029&MI_00\9&2DA35906&1&0000";
    const BT_IFACE: &str =
        r"{1}.BTHENUM\{0000110B-0000-1000-8000-00805F9B34FB}_LOCALMFG&0002\8&1D9F43F5&0&CC14BC1E960E";

    #[test]
    fn usb_interface_is_recognized_as_wired() {
        assert!(is_usb_interface(USB_IFACE), "USB 端点接口路径必须判为有线");
        assert!(is_usb_interface(&USB_IFACE.to_lowercase()), "大小写不敏感");
    }

    #[test]
    fn bluetooth_interface_is_not_wired() {
        assert!(!is_usb_interface(BT_IFACE), "蓝牙 A2DP 端点不能判为有线");
        assert!(!is_usb_interface(""), "空串不能判为有线");
    }

    /// 真机取数（插着线时才有值）：验证「有线端点自身字段自洽」。
    /// 未插线时返回 None，本测试同样通过——它断言的是关系，不是硬编码的存在性。
    #[test]
    fn wired_endpoint_is_self_consistent() {
        if let Some(e) = wired_usb() {
            assert!(e.is_usb(), "wired_usb() 返回的端点必须是 USB 接口");
            assert!(e.sample_rate > 0, "采样率必须可解析，拿到 {}", e.sample_rate);
            assert!(
                e.driver.as_deref().map(|d| d.to_lowercase().contains("usb")).unwrap_or(false),
                "USB 端点驱动应含 usb，实际 {:?}",
                e.driver
            );
        }
    }
}
