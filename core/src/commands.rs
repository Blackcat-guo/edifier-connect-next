//! 命令构造与应答解析。
//!
//! 每一条都带「依据」位置，指向 `docs/PROTOCOL_PAYLOADS_8.5.3.md`（APK 静态逆向的
//! 字节级取证）。没有取证过的命令不放进来——宁可缺功能，也不发没把握的帧。

use crate::frame::{encode, Dialect};
use crate::opcodes as op;

/// 设备名称上限/分包/重启要求，来自 `0xD8` 的 `payload[3]`。
///
/// 依据（APK 8.5.3）：`lib_edifier_device/bean/enum/BluetoothRenameType.java:9-17`
/// 的 8 个枚举值与三类属性；官方改名页 `RenameBleAc.java:464-470` 用它校验长度，
/// 并由 `CommandManager.setDeviceNameCommand(name, isPackage)`（`:1037-1044`）
/// 在需要分包时把 `packageSize` 设成 20。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenameType {
    Unsupported,
    Bytes24Package,
    Bytes30Package,
    Bytes29Package,
    Bytes35,
    Bytes30,
    Bytes24NoReboot,
    Unknown,
}

impl RenameType {
    pub fn parse(value: u8) -> Self {
        match value {
            0 => RenameType::Unsupported,
            1 => RenameType::Bytes24Package,
            2 => RenameType::Bytes30Package,
            3 => RenameType::Bytes29Package,
            4 => RenameType::Bytes35,
            5 => RenameType::Bytes30,
            6 => RenameType::Bytes24NoReboot,
            _ => RenameType::Unknown,
        }
    }

    /// 名称最大字节数（UTF-8 字节数，不是字符数；0 = 不支持改名）。
    pub fn name_limit(self) -> usize {
        match self {
            RenameType::Bytes24Package | RenameType::Bytes24NoReboot => 24,
            RenameType::Bytes30Package | RenameType::Bytes30 => 30,
            RenameType::Bytes29Package => 29,
            RenameType::Bytes35 => 35,
            RenameType::Unsupported | RenameType::Unknown => 0,
        }
    }

    /// 写入名称是否要求按 20 字节分包（官方 `setPackageSize(20)`）。
    pub fn requires_packet(self) -> bool {
        matches!(
            self,
            RenameType::Bytes24Package | RenameType::Bytes30Package | RenameType::Bytes29Package
        )
    }

    /// 改名后是否需要重启耳机才生效（官方在改名成功提示里区分这一点）。
    pub fn requires_reboot(self) -> bool {
        matches!(
            self,
            RenameType::Bytes24Package
                | RenameType::Bytes30Package
                | RenameType::Bytes29Package
                | RenameType::Bytes35
                | RenameType::Bytes30
        )
    }

    pub fn is_supported(self) -> bool {
        !matches!(self, RenameType::Unsupported | RenameType::Unknown)
    }
}

/// 一条待发命令（不含帧头/校验，`encode` 时补齐）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    pub opcode: u8,
    pub payload: Vec<u8>,
    /// v2 帧头的 appCode。实测设备命令一律为 0（`PROTOCOL_PAYLOADS` §0.1）。
    pub app_code: u8,
}

impl Command {
    pub fn new(opcode: u8, payload: impl Into<Vec<u8>>) -> Self {
        Self {
            opcode,
            payload: payload.into(),
            app_code: 0,
        }
    }

    /// 编成可写进 BLE 特征的整帧。
    pub fn encode(&self, dialect: Dialect, encryption: u8) -> Vec<u8> {
        encode(
            dialect,
            self.app_code,
            self.opcode,
            &self.payload,
            encryption,
        )
    }
}

// ───────────────────────── 查询类（载荷均为空） ─────────────────────────

/// ANC 查询 `0xCC`，载荷 `[]`。依据 §1.1。
pub fn anc_query() -> Command {
    Command::new(op::ANC_QUERY, [])
}

/// EQ 查询 `0xD5`，载荷 `[]`。依据 §2.1。
pub fn eq_query() -> Command {
    Command::new(op::EQ_QUERY, [])
}

/// 电量查询 `0xD0`，载荷 `[]`。依据 §3.1。
pub fn battery_query() -> Command {
    Command::new(op::BATTERY_QUERY, [])
}

/// TWS/设备状态查询 `0xF2`，载荷 `[]`。依据 §3.2。
pub fn device_state_query() -> Command {
    Command::new(op::DEVICE_STATE_QUERY, [])
}

/// 能力位查询 `0xD8`，载荷 `[]`。**连上设备后第一条就该发它**（§4 末尾）。
pub fn capabilities_query() -> Command {
    Command::new(op::DEVICE_FUNCTION_QUERY, [])
}

/// 固件版本查询 `0xC6`。依据 §8。
pub fn version_query() -> Command {
    Command::new(op::VERSION_QUERY, [])
}

/// 设备 MAC 查询 `0xC8`。依据 §8。
pub fn mac_query() -> Command {
    Command::new(op::MAC_QUERY, [])
}

/// 设备名查询 `0xC9`。依据 §8。
pub fn name_query() -> Command {
    Command::new(op::NAME_QUERY, [])
}

/// 设备改名 `0xCA`，载荷为 UTF-8 名称字节。依据 §8 与 APK：
/// `CommandManager.setDeviceNameCommand(nameBytes, isPackage)`（`:1037-1044`）。
///
/// ⚠️ 当 `RenameType::requires_packet()` 为真时，官方把整帧按 20 字节分包发送；
/// 传输层必须先具备分包能力，否则不要调用本构造器（本仓库当前只暴露只读名称查询）。
pub fn name_set(name: &str) -> Command {
    Command::new(op::NAME_SET, name.as_bytes().to_vec())
}

/// 游戏/低延迟查询 `0x08`。依据 §5.1（杜比机型带 1 字节标志）。
pub fn game_query(dolby_supported: bool) -> Command {
    let payload = if dolby_supported { vec![1] } else { Vec::new() };
    Command::new(op::GAME_STATE_QUERY, payload)
}

/// 定时关机查询 `0xD3`，载荷 `[]`。依据 §7.1。
pub fn time_off_query() -> Command {
    Command::new(op::TIME_OFF_QUERY, [])
}

/// 触控映射查询 `0xF0`，载荷 `[combine_index]`（无组合键组传 0）。依据 §6.1。
pub fn tap_query(combine_index: u8) -> Command {
    Command::new(op::TAP_QUERY, [combine_index])
}

/// 入耳检测查询 `0xFB`，载荷 `[]`。依据 §6.3。
pub fn in_ear_query() -> Command {
    Command::new(op::IN_EAR_DETECTION_STATE_QUERY, [])
}

/// 双设备查询 `0x7C`，载荷 `[]`。依据 §6.4。
pub fn one_to_two_query() -> Command {
    Command::new(op::ONE_TO_TWO_QUERY, [])
}

/// 风噪抑制查询 `0x5C`，载荷 `[]`。依据 §5.5。
pub fn wind_noise_query() -> Command {
    Command::new(op::WIND_NOISE_STATE_QUERY, [])
}

// ───────────────────────── 设置类 ─────────────────────────

/// ANC 设置 `0xC1`。
///
/// ⚠ 档位字节是该机型 **ANC 组表的下标**，不是全局语义：组 1 是
/// `1=降噪关 2=降噪 3=环境声`，组 6 是 `1=标准 2=深度降噪 3=舒适降噪 4=可调环境声`。
/// 组号来自 `capabilities().nc_group_index`。依据 §1.2 + 附录 A。
///
/// - v2：`[group, level]`（`progress > 0` 时追加 `[progress]`）
/// - v1：`[level]`（`progress > 0` 时追加 `[progress]`）
pub fn anc_set(dialect: Dialect, group: u8, level: u8, progress: Option<u8>) -> Command {
    let mut payload = Vec::with_capacity(3);
    if matches!(dialect, Dialect::V2) {
        payload.push(group);
    }
    payload.push(level);
    if let Some(p) = progress.filter(|p| *p > 0) {
        payload.push(p);
    }
    Command::new(op::ANC_SET, payload)
}

/// EQ 设置 `0xC4`，载荷 `[level]`。依据 §2.2（不带校准数据时只有 1 字节）。
pub fn eq_set(level: u8) -> Command {
    Command::new(op::EQ_SET, [level])
}

/// 游戏/低延迟设置 `0x09`，载荷 `[rr]`（`menu` 存在时追加）。依据 §5.1。
pub fn game_set(rr: u8, menu: Option<u8>) -> Command {
    let mut payload = vec![rr];
    if let Some(m) = menu {
        payload.push(m);
    }
    Command::new(op::GAME_STATE_SET, payload)
}

/// 定时关机设置 `0xD1`，载荷 2 字节大端。依据 §7.1。
///
/// ⚠ 单位未确证（分钟还是秒），见文档 §9 第 3 条；调用方按分钟传值时需真机补验。
pub fn time_off_set(value: u16) -> Command {
    Command::new(
        op::TIME_OFF_SET,
        [(value >> 8) as u8, (value & 0xFF) as u8],
    )
}

/// 取消定时关机 `0xD2`，载荷 `[]`。依据 §7.1。
pub fn time_off_cancel() -> Command {
    Command::new(op::TIME_OFF_CANCEL, [])
}

/// 软关机 `0xCE`，载荷 `[]`。依据 §7.4（发送后连接会断）。
pub fn shutdown() -> Command {
    Command::new(op::SHUTDOWN, [])
}

/// 触控映射设置 `0xF1`。依据 §6.1：
/// `child_value` 有值时 `[combine, parents..., child]`，否则 `[combine, parents...]`。
pub fn tap_set(combine_index: u8, parent_values: &[u8], child_value: Option<u8>) -> Command {
    let mut payload = Vec::with_capacity(2 + parent_values.len());
    payload.push(combine_index);
    payload.extend_from_slice(parent_values);
    if let Some(child) = child_value {
        payload.push(child);
    }
    Command::new(op::TAP_SET, payload)
}

/// 入耳检测设置 `0xFC`，载荷 `[index, value]`。依据 §6.3。
pub fn in_ear_set(index: u8, value: u8) -> Command {
    Command::new(op::IN_EAR_DETECTION_STATE_SET, [index, value])
}

/// 双设备设置 `0x7D`：`index` 有值时 `[index, value]`，否则 `[value]`。依据 §6.4。
pub fn one_to_two_set(index: Option<u8>, value: u8) -> Command {
    match index {
        Some(i) => Command::new(op::ONE_TO_TWO_SET, [i, value]),
        None => Command::new(op::ONE_TO_TWO_SET, [value]),
    }
}

/// 风噪抑制设置 `0x5D`，载荷 `[0|1]`。依据 §5.5。
pub fn wind_noise_set(on: bool) -> Command {
    Command::new(op::WIND_NOISE_STATE_SET, [u8::from(on)])
}

// ───────────────────────── 应答解析 ─────────────────────────

/// `0xD8` 能力位表解析结果。只解析已取证到 `[20]` 的字段，其余原始字节留档。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Capabilities {
    pub is_tws: bool,
    pub is_peer: bool,
    pub is_r_channel: bool,
    /// ANC 组表组号（`0` = 不支持 ANC）。
    pub nc_group_index: u8,
    /// EQ 档位表组号（与 ANC 组号不同源）。
    pub eq_group_index: u8,
    pub is_support_battery_display: bool,
    pub is_support_get_version: bool,
    pub is_support_timer_shutdown: bool,
    pub is_support_shutdown: bool,
    pub is_support_ldac: bool,
    pub is_support_lhdc: bool,
    /// 高清档位查询/设置（`0x91`/`0x92`）：`payload[22] bit0`。
    ///
    /// 依据 `D8Bean.B22Bean.isSupportHdAudioCodec`（`D8Bean.java:762-776`）。
    /// 旧版把它错误地按「支持 LDAC/LHDC」门控，导致本机 W820NB（21 字节回包、
    /// 不支持 0x91）在连上后每轮都发一条没人回的命令，超时后把链路判死。
    pub is_support_hd_audio_codec: bool,
    pub is_support_in_ear: bool,
    pub is_support_tap_sensitive: bool,
    pub is_support_input_source: bool,
    /// 设备名查询（`0xC9`）：`payload[2] bit0`。
    pub is_support_get_name: bool,
    /// 设备 MAC 查询（`0xC8`）：`payload[4] bit0`。
    pub is_support_get_mac: bool,
    /// 设备 CMEI 查询：`payload[4] bit1`。
    pub is_support_get_cmei: bool,
    /// 改名能力/长度/分包/重启要求：`payload[3]`。见 [`RenameType`]。
    pub rename_type: RenameType,
    /// 触控映射组号：`payload[16]`（0 = 没有触控映射表）。
    pub tap_group_index: u8,
    /// 游戏/低延迟能力位：`payload[17] bit6`。
    ///
    /// 依据 `product_connect/command/bean/base/D8Bean.java:278-296` 的 `B17Bean`
    /// （`isSupportGameMode`）与 `CommandManager.queryGameState`（`:775-789`）。
    /// **本机 W820NB 真机回包该位为 1**（测试 `decodes_real_device_caps_frame` 锁定），
    /// 旧版把它写死成 `false` 并注释成「[20] 之后未取证」，是错的。
    pub is_support_game_mode: bool,
    /// 风噪抑制设置：`payload[18] bit4`。
    pub is_support_wind_noise: bool,
    /// 双设备（一拖二）：`payload[20] bit7`。
    ///
    /// 依据 `D8Bean.B20Bean.isSupportOnDragTwo`。本机 W820NB 该位为 0，
    /// 所以 UI 不应该展示一个按下去没有反应的开关。
    pub is_support_one_to_two: bool,
    /// 有线插拔状态查询（`0xC0`）：`payload[25] bit2`。
    pub is_support_headset_state: bool,
    /// 游戏/场景查询是否需要 App 上报「手机是否支持杜比」：`payload[30] bit7`。
    pub scene_mode_needs_phone_dolby: bool,
    /// 原始载荷（后续字节仍可能新增，保留给上层/日志）。
    pub raw: Vec<u8>,
}

impl Capabilities {
    /// 依据 §4 的字节位表。短包按可用长度截断，缺失字节按 0 位处理。
    pub fn parse(p: &[u8]) -> Self {
        let byte = |i: usize| p.get(i).copied().unwrap_or(0);
        let bit = |i: usize, b: u32| byte(i) & (1 << b) != 0;
        Self {
            is_tws: bit(0, 7),
            is_peer: bit(0, 6),
            is_r_channel: bit(0, 5),
            nc_group_index: byte(0) & 0x0F,
            eq_group_index: byte(13),
            is_support_battery_display: byte(1) != 0,
            is_support_get_version: bit(5, 0),
            is_support_timer_shutdown: byte(9) > 0,
            is_support_shutdown: bit(10, 0),
            is_support_ldac: bit(18, 2),
            is_support_lhdc: bit(18, 1),
            is_support_hd_audio_codec: bit(22, 0),
            is_support_in_ear: bit(17, 2),
            is_support_tap_sensitive: bit(17, 3),
            is_support_input_source: bit(19, 0),
            is_support_get_name: bit(2, 0),
            is_support_get_mac: bit(4, 0),
            is_support_get_cmei: bit(4, 1),
            rename_type: RenameType::parse(byte(3)),
            tap_group_index: byte(16),
            is_support_game_mode: bit(17, 6),
            is_support_wind_noise: bit(18, 4),
            is_support_one_to_two: bit(20, 7),
            is_support_headset_state: bit(25, 2),
            scene_mode_needs_phone_dolby: bit(30, 7),
            raw: p.to_vec(),
        }
    }

    pub fn supports_anc(&self) -> bool {
        self.nc_group_index > 0
    }

    /// 只支持「简单开关」型游戏/低延迟模式的机型（场景组 0）。
    ///
    /// 带场景组的机型（`groupIndex > 0`）需要官方产品配置里的场景表才能渲染，
    /// 当前没有取证，所以不在 UI 里给一个猜出来的控件。
    pub fn supports_simple_game_switch(&self, game_group: Option<u8>) -> bool {
        self.is_support_game_mode && game_group == Some(0)
    }
}

/// `0x08` 回包：游戏/场景模式状态。
///
/// 字节顺序依据（关键，别写反）：
/// - `lib_base/parser/CommandParser.java:452-461` `parseGameState`：`0x08` 返回
///   `(payload[0], payload[1])`，`0x09` 只返回 `payload[0]`；
/// - `ComEqViewModel.java:47-57` 把这两个位置都当作「当前生效的场景档（SceneRR）」；
/// - `CommandParserHelper.java:15890-15901` `parseScene` 也用 `payload[0]` 标记
///   `FunBean.applied`（当前生效项）；
/// - `HomeGameModeProvider.java:84-101`：`groupIndex == 0` 是简单开关机型
///   （`rr == 1` 为开），`groupIndex > 0` 才走场景表。
///
/// 因此布局是 **`[sceneIndex, groupIndex, menu?]`**，不是 `[group, scene]`。
/// 现有测试与文档里一度写成后者，2026-10-27 对着上述四个出处纠正。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GameState {
    pub group: u8,
    pub scene: u8,
    pub menu: Option<u8>,
}

/// 解析 `0x08` 游戏/场景查询回包。
///
/// 真机（W820NB 双金标，2026-10-27 SPP 实测）回包就是 **1 字节**：
/// `BB 02 08 00 20 DE` → `[sceneIndex=0]`。简单开关机型不返回组号，
/// 官方 `parseGameState` 用 `getByteValue(payload, 1)` 读第二字节，缺省即 0。
/// 所以这里缺失组号按 0 处理；空载荷仍然返回 `None`，保留上一次已知值。
pub fn parse_game_state(p: &[u8]) -> Option<GameState> {
    let scene = *p.first()?;
    let group = p.get(1).copied().unwrap_or(0);
    Some(GameState {
        group,
        scene,
        menu: p.get(2).copied(),
    })
}

/// 解析 `0xC9` 设备名回包：整段载荷就是 UTF-8 名称。
///
/// 依据 `lib_base/parser/CommandParser.java:570-576`（`new String(payload, UTF_8)`）。
/// 设备可能用 `\0` 补齐，这里去掉尾部空字符；空名称视为「未读到」。
pub fn parse_name(p: &[u8]) -> Option<String> {
    let text = String::from_utf8(p.to_vec()).ok()?;
    let trimmed = text.trim_matches('\0').trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// 解析 `0xC6` 固件版本回包：每个字节是一个十进制段，用 `.` 连接。
///
/// 依据 `lib_base/parser/CommandParser.java:879-903`。
pub fn parse_firmware_version(p: &[u8]) -> Option<String> {
    if p.is_empty() {
        return None;
    }
    Some(
        p.iter()
            .map(|b| b.to_string())
            .collect::<Vec<_>>()
            .join("."),
    )
}

/// `0xCC`/`0xC1` 回包。(组号仅 v2 有效, 档位, 增益)
///
/// 依据 §1.1：v2 `[组, 档, 增益?]`；v1 `[档, 增益?]` 且组号来自 D8。
pub fn parse_anc(dialect: Dialect, p: &[u8], group_from_d8: u8) -> Option<(u8, u8, Option<u8>)> {
    match dialect {
        Dialect::V2 => {
            let group = *p.first()?;
            let level = *p.get(1)?;
            Some((group, level, p.get(2).copied()))
        }
        Dialect::V1 => {
            let level = *p.first()?;
            Some((group_from_d8, level, p.get(1).copied()))
        }
    }
}

/// `0xD5` 回包：`payload[0]` = 当前 EQ 档位索引。依据 §2.1。
pub fn parse_eq(p: &[u8]) -> Option<u8> {
    p.first().copied()
}

/// `0xD0` 回包：`payload[0]` = 电量百分比。依据 §3.1。
pub fn parse_battery_percent(p: &[u8]) -> Option<u8> {
    p.first().copied().filter(|v| *v <= 100)
}

/// `0xF2` 回包解析结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeviceState {
    /// 头戴式整机电量；TWS 时为充电盒电量。
    pub battery: u8,
    pub left: u8,
    pub right: u8,
    pub charging: bool,
    pub anc_available: bool,
}

/// 依据 §3.2：`payload[0] == 4` 是头戴式，否则按 TWS 字节布局。
pub fn parse_device_state(p: &[u8]) -> Option<DeviceState> {
    if p.len() < 3 {
        return None;
    }
    if p[0] == 4 {
        return Some(DeviceState {
            battery: p.get(3).copied().unwrap_or(0),
            left: 0,
            right: 0,
            charging: p.get(4).copied() == Some(1),
            anc_available: false,
        });
    }
    let side = p[0];
    let left = if side == 2 { 0 } else { p[1] };
    let right = if side == 1 { 0 } else { p[2] };
    let flags = p.get(4).copied().unwrap_or(0);
    Some(DeviceState {
        battery: p.get(3).copied().unwrap_or(0),
        left,
        right,
        charging: flags == 1 || (flags & 0x0F) == 1,
        anc_available: (flags >> 4) & 0xFF == 1,
    })
}

/// `0xD3` 回包：2 字节大端；`len <= 1` 视为 0。依据 §7.1。
pub fn parse_time_off_minutes(p: &[u8]) -> u16 {
    if p.len() <= 1 {
        return 0;
    }
    u16::from_be_bytes([p[0], p[1]])
}

/// 单字节 0/1 开关类回包（风噪、无输入自动关机等）。依据 §5.5 / §7.2。
pub fn parse_flag(p: &[u8]) -> bool {
    p.first().copied() == Some(1)
}

// ──────────────── 采样率 / 高清音频编码档位（需求 9） ────────────────
//
// 依据（APK 静态逆向）：
// - `config/ProtocolConfigurations.java:2819-2854` `getHighDefinitionAudioCodec(groupIndex)`：
//   组号 1..18，每组给出 LDAC 侧与 LHDC 侧各一张「字节值 → HDStateType」表，
//   某些组只有一侧（`HDStateConfigBean(list, null)` / `(null, list)`）。
// - `manager/CommandPayloadManager.java:3503-3564` `getHighDefinitionAudioCodecSet`：
//   设置载荷形状为 `[组号, LDAC值]`、`[组号, LHDC值]` 或 `[组号, LDAC值, LHDC值]`。
// - `bean/HDStateType.java`：`Off 0 / 48K 1 / 96K 2 / 192K 3 / 44.1Or48K 4 /
//   48KOr400Kpbs 5 / 96KOr500Kpbs 6 / 192KOr900Kpbs 7 / Unknown -1`。
// - `bean/LdacModeType.java`：`Off 0 / HighQuality 1 / HighestQuality 2 / Unknown -1`，
//   设置载荷 `[值]`（`CommandPayloadManager.java:1070`）。

/// 「字节值 → 采样率语义」的档位。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SampleRate {
    Off,
    K44_1Or48,
    K48,
    K96,
    K192,
    K48Or400Kbps,
    K96Or500Kbps,
    K192Or900Kbps,
}

impl SampleRate {
    pub fn label(self) -> &'static str {
        match self {
            SampleRate::Off => "关闭",
            SampleRate::K44_1Or48 => "44.1 / 48 kHz",
            SampleRate::K48 => "48 kHz",
            SampleRate::K96 => "96 kHz",
            SampleRate::K192 => "192 kHz",
            SampleRate::K48Or400Kbps => "48 kHz / 400 kbps",
            SampleRate::K96Or500Kbps => "96 kHz / 500 kbps",
            SampleRate::K192Or900Kbps => "192 kHz / 900 kbps",
        }
    }
}

/// 某个高清档位组具备哪一侧。依据 `getHighDefinitionAudioCodecSet` 的 18 个分支。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shape {
    Both,
    LdacOnly,
    LhdcOnly,
}

fn shape_of(group: u8) -> Option<Shape> {
    match group {
        1 | 2 | 3 | 5 | 6 | 11 => Some(Shape::Both),
        4 | 8 | 9 | 12 | 14 | 15 | 16 | 17 => Some(Shape::LdacOnly),
        7 | 10 | 13 | 18 => Some(Shape::LhdcOnly),
        _ => None,
    }
}

/// LDAC 侧档位表：所有带 LDAC 的组共用同一张。依据 `ProtocolConfigurations.java:2821`。
const LDAC_TABLE: &[(u8, SampleRate)] = &[
    (0, SampleRate::Off),
    (1, SampleRate::K44_1Or48),
    (2, SampleRate::K96),
];

/// LHDC 侧档位表 A：组 1/5/6/11 与「仅 LHDC」的组 7/10/13/18。依据 `:2822`。
const LHDC_TABLE_A: &[(u8, SampleRate)] = &[
    (0, SampleRate::Off),
    (1, SampleRate::K48),
    (2, SampleRate::K96),
    (3, SampleRate::K192),
];

/// LHDC 侧档位表 B：组 2（带码率）。依据 `:2823`。
const LHDC_TABLE_B: &[(u8, SampleRate)] = &[
    (0, SampleRate::Off),
    (1, SampleRate::K48Or400Kbps),
    (2, SampleRate::K96Or500Kbps),
    (3, SampleRate::K192Or900Kbps),
];

/// LHDC 侧档位表 C：组 3。依据 `:2824`。
const LHDC_TABLE_C: &[(u8, SampleRate)] = &[
    (0, SampleRate::Off),
    (1, SampleRate::K44_1Or48),
    (2, SampleRate::K96),
];

fn lhdc_table(group: u8) -> Option<&'static [(u8, SampleRate)]> {
    match group {
        1 | 5 | 6 | 7 | 10 | 11 | 13 | 18 => Some(LHDC_TABLE_A),
        2 => Some(LHDC_TABLE_B),
        3 => Some(LHDC_TABLE_C),
        _ => None,
    }
}

fn lookup(table: &[(u8, SampleRate)], value: u8) -> Option<SampleRate> {
    table.iter().find(|(v, _)| *v == value).map(|(_, rate)| *rate)
}

/// 高清档位查询 `0x91` 的应答。依据 `ProtocolConfigurations.java:2819` 与
/// `HighDefinitionAudioCodecQueryResponse`（含 `groupIndex` 与 `option` 两个字段）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HdCodec {
    /// 该设备的档位组号，回包自带，不需要从别处猜。
    pub group: u8,
    pub ldac: Option<SampleRate>,
    pub lhdc: Option<SampleRate>,
}

/// 解析 `0x91` 回包 `[组号, (LDAC值,)? (LHDC值,)?]`。
///
/// 载荷形状由组号决定，未知组号返回 `None`——不猜。
pub fn parse_hd_codec(p: &[u8]) -> Option<HdCodec> {
    let group = *p.first()?;
    let shape = shape_of(group)?;
    let (mut ldac, mut lhdc) = (None, None);
    match shape {
        Shape::Both => {
            ldac = lookup(LDAC_TABLE, *p.get(1)?);
            lhdc = lookup(lhdc_table(group)?, *p.get(2)?);
        }
        Shape::LdacOnly => ldac = lookup(LDAC_TABLE, *p.get(1)?),
        Shape::LhdcOnly => lhdc = lookup(lhdc_table(group)?, *p.get(1)?),
    }
    Some(HdCodec { group, ldac, lhdc })
}

/// LDAC 档位。依据 `bean/LdacModeType.java`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LdacMode {
    Off,
    HighQuality,
    HighestQuality,
}

impl LdacMode {
    pub fn value(self) -> u8 {
        match self {
            LdacMode::Off => 0,
            LdacMode::HighQuality => 1,
            LdacMode::HighestQuality => 2,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            LdacMode::Off => "关闭",
            LdacMode::HighQuality => "标准音质",
            LdacMode::HighestQuality => "最高音质",
        }
    }

    pub fn parse(value: u8) -> Option<Self> {
        match value {
            0 => Some(LdacMode::Off),
            1 => Some(LdacMode::HighQuality),
            2 => Some(LdacMode::HighestQuality),
            _ => None,
        }
    }
}

/// 解析 `0x48` 回包（1 字节档位）。
pub fn parse_ldac_mode(p: &[u8]) -> Option<LdacMode> {
    LdacMode::parse(*p.first()?)
}

/// 高清档位查询 `0x91`，载荷 `[]`。依据 `CommandPayloadManager.java:441`。
pub fn hd_codec_query() -> Command {
    Command::new(op::QUERY_HD_AUDIO_CODEC, [])
}

/// 高清档位设置 `0x92`，载荷按组号形状拼。依据 `CommandPayloadManager.java:3503-3564`。
///
/// 组号未知或传入该组不具备的一侧时返回 `None`（不发没把握的帧）。
pub fn hd_codec_set(group: u8, ldac: Option<u8>, lhdc: Option<u8>) -> Option<Command> {
    let shape = shape_of(group)?;
    let mut payload = vec![group];
    match shape {
        Shape::Both => payload.extend([ldac?, lhdc?]),
        Shape::LdacOnly => {
            if lhdc.is_some() {
                return None;
            }
            payload.push(ldac?);
        }
        Shape::LhdcOnly => {
            if ldac.is_some() {
                return None;
            }
            payload.push(lhdc?);
        }
    }
    Some(Command::new(op::SET_HD_AUDIO_CODEC, payload))
}

/// LDAC 档位查询 `0x48`，载荷 `[]`。
pub fn ldac_query() -> Command {
    Command::new(op::LDAC_STATE_QUERY, [])
}

/// LDAC 档位设置 `0x49`，载荷 `[值]`。依据 `CommandPayloadManager.java:1070`。
pub fn ldac_set(mode: LdacMode) -> Command {
    Command::new(op::LDAC_STATE_SET, [mode.value()])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queries_are_empty_payloads() {
        assert_eq!(anc_query().payload, Vec::<u8>::new());
        assert_eq!(capabilities_query().opcode, 0xD8);
        assert_eq!(battery_query().opcode, 0xD0);
    }

    #[test]
    fn capabilities_decode_nc_group_and_flags() {
        // 组号 3、TWS 位、EQ 组号 5、支持 LDAC(bit2 of [18]) + 入耳(bit2 of [17])
        let mut p = vec![0u8; 31];
        p[0] = 0x80 | 0x03; // isTws + ncGroupIndex=3
        p[1] = 0x01;
        p[2] = 0x01; // 名称查询
        p[3] = 0x02; // Bytes30Package
        p[4] = 0b0000_0011; // MAC + CMEI
        p[5] = 0x01;
        p[9] = 0x02;
        p[13] = 0x05;
        p[16] = 15; // 触控组号
        p[17] = 0b0100_1100; // gameMode + inEar + tapSensitive
        p[18] = 0b0001_0110; // windNoise + LHDC + LDAC
        p[20] = 0b1000_0000; // 双设备
        p[22] = 0b0000_0001; // 高清档位查询
        p[25] = 0b0000_0100; // 有线插拔状态
        p[30] = 0b1000_0000; // 场景模式需要手机杜比
        let c = Capabilities::parse(&p);
        assert!(c.is_tws);
        assert_eq!(c.nc_group_index, 3);
        assert_eq!(c.eq_group_index, 5);
        assert!(c.supports_anc());
        assert!(c.is_support_timer_shutdown);
        assert!(c.is_support_ldac);
        assert!(c.is_support_lhdc);
        assert!(c.is_support_hd_audio_codec);
        assert!(c.is_support_in_ear);
        assert!(c.is_support_tap_sensitive);
        assert!(c.is_support_get_name);
        assert!(c.is_support_get_mac);
        assert!(c.is_support_get_cmei);
        assert_eq!(c.rename_type, RenameType::Bytes30Package);
        assert_eq!(c.rename_type.name_limit(), 30);
        assert!(c.rename_type.requires_packet());
        assert!(c.rename_type.requires_reboot());
        assert_eq!(c.tap_group_index, 15);
        assert!(c.is_support_game_mode);
        assert!(c.is_support_wind_noise);
        assert!(c.is_support_one_to_two);
        assert!(c.is_support_headset_state);
        assert!(c.scene_mode_needs_phone_dolby);
        assert!(!c.is_support_shutdown);
    }

    #[test]
    fn capabilities_short_payload_does_not_claim_late_bits() {
        // 真机 0xD8 只有 21 字节时，byte25/byte30 都不存在：
        // 必须按 false 处理，不能把「没读到」当成「支持」。
        let p = [0x0D; 21];
        let c = Capabilities::parse(&p);
        assert!(!c.is_support_headset_state);
        assert!(!c.scene_mode_needs_phone_dolby);
        assert!(!c.is_support_hd_audio_codec, "21 字节回包没有 byte22");
    }

    #[test]
    fn rename_type_maps_limits_packet_and_reboot() {
        let cases = [
            (0, RenameType::Unsupported, 0, false, false),
            (1, RenameType::Bytes24Package, 24, true, true),
            (2, RenameType::Bytes30Package, 30, true, true),
            (3, RenameType::Bytes29Package, 29, true, true),
            (4, RenameType::Bytes35, 35, false, true),
            (5, RenameType::Bytes30, 30, false, true),
            (6, RenameType::Bytes24NoReboot, 24, false, false),
            (7, RenameType::Unknown, 0, false, false),
        ];
        for (raw, want, limit, packet, reboot) in cases {
            let t = RenameType::parse(raw);
            assert_eq!(t, want, "raw={raw}");
            assert_eq!(t.name_limit(), limit, "raw={raw}");
            assert_eq!(t.requires_packet(), packet, "raw={raw}");
            assert_eq!(t.requires_reboot(), reboot, "raw={raw}");
        }
        assert!(!RenameType::Unsupported.is_supported());
        assert!(RenameType::Bytes30.is_supported());
    }

    #[test]
    fn game_state_parses_scene_then_group() {
        // 简单开关机型真机回包只有 1 字节：`BB 02 08 00 ...` → [sceneIndex=0]，
        // 此时组号缺省为 0。
        let s = parse_game_state(&[0]).expect("1 字节也要能解析");
        assert_eq!((s.scene, s.group, s.menu), (0, 0, None));
        let s = parse_game_state(&[1]).expect("应解析");
        assert_eq!((s.scene, s.group, s.menu), (1, 0, None));
        // 带场景组与菜单：原样保留，不猜命令语义。
        let s = parse_game_state(&[2, 3, 7]).expect("应解析");
        assert_eq!((s.scene, s.group, s.menu), (2, 3, Some(7)));
        assert!(parse_game_state(&[]).is_none());
    }

    #[test]
    fn name_is_utf8_and_trailing_nuls_are_trimmed() {
        assert_eq!(parse_name(b"EDIFIER W820NB"), Some("EDIFIER W820NB".into()));
        assert_eq!(parse_name("漫步者".as_bytes()), Some("漫步者".into()));
        assert_eq!(parse_name(b"EDIF\0\0"), Some("EDIF".into()));
        assert_eq!(parse_name(b""), None);
        assert_eq!(parse_name(b"\0\0"), None);
        assert_eq!(parse_name(&[0xFF, 0xFE]), None, "非法 UTF-8 不猜");
        assert_eq!(name_set("AB").payload, b"AB".to_vec());
        assert_eq!(name_set("AB").opcode, crate::opcodes::NAME_SET);
    }

    #[test]
    fn firmware_version_joins_bytes_with_dots() {
        assert_eq!(parse_firmware_version(&[1, 2, 3]), Some("1.2.3".into()));
        assert_eq!(parse_firmware_version(&[10]), Some("10".into()));
        assert_eq!(parse_firmware_version(&[]), None);
    }

    #[test]
    fn wind_noise_set_is_single_byte_flag() {
        assert_eq!(wind_noise_query().opcode, crate::opcodes::WIND_NOISE_STATE_QUERY);
        assert_eq!(wind_noise_query().payload, Vec::<u8>::new());
        assert_eq!(wind_noise_set(true).payload, vec![1]);
        assert_eq!(wind_noise_set(false).payload, vec![0]);
    }

    #[test]
    fn simple_game_switch_requires_capability_and_group_zero() {
        let mut p = vec![0u8; 21];
        p[17] = 0b0100_0000;
        let c = Capabilities::parse(&p);
        assert!(c.supports_simple_game_switch(Some(0)));
        assert!(!c.supports_simple_game_switch(Some(3)), "场景组不猜语义");
        assert!(!c.supports_simple_game_switch(None), "状态未知时不给控件");
        let c2 = Capabilities::parse(&[0u8; 21]);
        assert!(!c2.supports_simple_game_switch(Some(0)));
    }

    #[test]
    fn capabilities_tolerate_short_payload() {
        let c = Capabilities::parse(&[0x02]);
        assert_eq!(c.nc_group_index, 2);
        assert_eq!(c.eq_group_index, 0);
        assert!(!c.is_tws);
    }

    #[test]
    fn anc_set_differs_between_dialects() {
        assert_eq!(anc_set(Dialect::V2, 3, 2, None).payload, vec![3, 2]);
        assert_eq!(anc_set(Dialect::V2, 3, 2, Some(5)).payload, vec![3, 2, 5]);
        // v1 不带组号
        assert_eq!(anc_set(Dialect::V1, 3, 2, None).payload, vec![2]);
        // progress = 0 不追加
        assert_eq!(anc_set(Dialect::V1, 3, 2, Some(0)).payload, vec![2]);
    }

    #[test]
    fn parse_anc_covers_both_layouts() {
        assert_eq!(parse_anc(Dialect::V2, &[3, 2, 7], 0), Some((3, 2, Some(7))));
        assert_eq!(parse_anc(Dialect::V1, &[2, 7], 3), Some((3, 2, Some(7))));
        assert_eq!(parse_anc(Dialect::V2, &[], 0), None);
    }

    #[test]
    fn battery_and_eq_parse() {
        assert_eq!(parse_battery_percent(&[86]), Some(86));
        assert_eq!(parse_battery_percent(&[0xFF]), None, "越界值不可当成电量");
        assert_eq!(parse_eq(&[2, 1, 2, 3, 4, 5]), Some(2));
    }

    #[test]
    fn headset_device_state_uses_byte3() {
        let s = parse_device_state(&[4, 0, 0, 77, 1]).unwrap();
        assert_eq!(s.battery, 77);
        assert!(s.charging);
    }

    #[test]
    fn tws_device_state_splits_left_right_box() {
        let s = parse_device_state(&[2, 90, 80, 50, 0x10]).unwrap();
        assert_eq!(s.left, 0, "payload[0]==2 表示左耳侧上报，左侧电量置 0");
        assert_eq!(s.right, 80);
        assert_eq!(s.battery, 50);
        assert!(s.anc_available);
    }

    #[test]
    fn device_state_needs_three_bytes() {
        assert!(parse_device_state(&[4, 0]).is_none());
    }

    #[test]
    fn timed_shutdown_is_big_endian_and_zero_when_short() {
        assert_eq!(time_off_set(90).payload, vec![0x00, 0x5A]);
        assert_eq!(time_off_set(300).payload, vec![0x01, 0x2C]);
        assert_eq!(parse_time_off_minutes(&[0x01, 0x2C]), 300);
        assert_eq!(parse_time_off_minutes(&[]), 0);
        assert_eq!(parse_time_off_minutes(&[7]), 0);
    }

    #[test]
    fn tap_set_appends_child_only_when_present() {
        assert_eq!(tap_set(0, &[1, 2], None).payload, vec![0, 1, 2]);
        assert_eq!(tap_set(0, &[1, 2], Some(9)).payload, vec![0, 1, 2, 9]);
    }

    #[test]
    fn one_to_two_optional_index() {
        assert_eq!(one_to_two_set(None, 1).payload, vec![1]);
        assert_eq!(one_to_two_set(Some(2), 1).payload, vec![2, 1]);
    }

    #[test]
    fn command_encodes_with_dialect_layout() {
        let v1 = anc_query().encode(Dialect::V1, 0);
        let v2 = anc_query().encode(Dialect::V2, 0);
        assert_eq!(v1[0], 0xAA);
        assert_eq!(v1[2], 0xCC);
        assert_eq!(v2[0], 0xAA);
        assert_eq!(v2.len(), v1.len() + 1, "v2 多一字节 appCode、校验少一字节");
    }

    /// **真机回包回归**：2026-10-22 本机 W820NB 双金标版（MAC CC14BC1E960E）实测，
    /// 由 `probe` 只读探针抓取（未发任何设置类命令）。CRC 能被 `Frame::decode` 校验通过，
    /// 说明这里的长度/V1 方言/校验三段假设被设备本身证过，而不只是对齐 Java 源码。
    fn real_rx(hex: &str) -> crate::frame::Frame {
        let bytes: Vec<u8> = hex
            .split_whitespace()
            .map(|t| u8::from_str_radix(t, 16).expect("十六进制"))
            .collect();
        let (frame, used) = crate::frame::decode(&bytes, Dialect::V1, 0).expect("真机帧应能解码");
        assert_eq!(used, bytes.len(), "整帧应被完整消费");
        frame
    }

    #[test]
    fn decodes_real_device_caps_frame() {
        // BB | len=0x16 | D8 | payload(21) | crc
        let f = real_rx("BB 16 D8 0D 01 01 02 01 01 01 01 00 02 01 01 00 01 00 00 0F 70 04 00 04 22 63");
        assert_eq!(f.opcode, crate::opcodes::DEVICE_FUNCTION_QUERY);
        assert_eq!(f.payload.len(), 21);
        let c = Capabilities::parse(&f.payload);
        assert!(!c.is_tws, "头戴式：bit7=0");
        assert_eq!(c.nc_group_index, 13, "字节 [0] 低 4 位 = ANC 组号");
        assert_eq!(c.eq_group_index, 1, "字节 [13] = EQ 组号");
        assert!(c.is_support_battery_display);
        assert!(c.is_support_get_version);
        assert!(c.is_support_timer_shutdown, "字节 [9]=2 → 支持定时关机");
        assert!(c.is_support_shutdown, "字节 [10] bit0=1 → 支持软关机");
        assert!(c.is_support_ldac, "字节 [18] bit2=1 → 支持 LDAC（与「设置里有 LDAC」一致）");
        assert!(!c.is_support_lhdc, "字节 [18] bit1=0 → 不支持 LHDC");
        assert!(!c.is_support_in_ear, "字节 [17] bit2=0");
        assert!(!c.is_support_tap_sensitive, "字节 [17] bit3=0");
        assert!(!c.is_support_input_source, "字节 [19] bit0=0");
        assert!(c.supports_anc());
        // 2026-10-27 按 APK 的 D8Bean 位表重新解码同一份真机回包：
        assert!(c.is_support_get_name, "字节 [2] bit0=1 → 支持 0xC9 名称查询");
        assert!(c.is_support_get_mac, "字节 [4] bit0=1 → 支持 0xC8");
        assert!(!c.is_support_get_cmei, "字节 [4] bit1=0");
        assert_eq!(c.rename_type, RenameType::Bytes30Package, "字节 [3]=2");
        assert_eq!(c.rename_type.name_limit(), 30);
        assert!(c.rename_type.requires_packet(), "官方按 20 字节分包写名称");
        assert!(c.rename_type.requires_reboot());
        assert_eq!(c.tap_group_index, 15, "字节 [16]=0x0F");
        assert!(
            c.is_support_game_mode,
            "字节 [17]=0x70 bit6=1 → 支持游戏/低延迟模式（旧版写死 false 是错的）"
        );
        assert!(!c.is_support_wind_noise, "字节 [18]=0x04 bit4=0");
        assert!(
            !c.is_support_hd_audio_codec,
            "21 字节回包没有 byte22 → 不支持 0x91；旧版却按 LDAC 位发它，超时会把链路判死"
        );
        assert!(
            !c.is_support_one_to_two,
            "字节 [20]=0x04 bit7=0 → 不支持双设备（UI 不应再展示无效开关）"
        );
        assert!(!c.is_support_headset_state, "21 字节回包没有 byte25");
        assert!(!c.scene_mode_needs_phone_dolby, "21 字节回包没有 byte30");
    }

    #[test]
    fn decodes_real_device_anc_frame() {
        // BB 03 CC 02 06 21 AB → payload = [0x02, 0x06]
        let f = real_rx("BB 03 CC 02 06 21 AB");
        assert_eq!(f.opcode, crate::opcodes::ANC_QUERY);
        assert_eq!(f.payload, vec![0x02, 0x06]);
        // V1 方言：payload[0]=档位、payload[1]=增益；组号来自 0xD8 的 13。
        let (group, level, progress) = parse_anc(Dialect::V1, &f.payload, 13).expect("应能解析");
        assert_eq!(group, 13);
        assert_eq!(level, 2, "实测档位 2（该组下语义仍需按组表查）");
        assert_eq!(progress, Some(6));
    }

    #[test]
    fn decodes_real_device_battery_frame() {
        // BB 02 D0 5D 22 03 → payload = [0x5D] = 93
        let f = real_rx("BB 02 D0 5D 22 03");
        assert_eq!(f.opcode, crate::opcodes::BATTERY_QUERY);
        assert_eq!(parse_battery_percent(&f.payload), Some(93));
    }

    #[test]
    fn parses_hd_codec_both_sides() {
        // 组 1：两侧都有 → [组号, LDAC值, LHDC值]
        let hd = parse_hd_codec(&[1, 1, 3]).expect("组 1 应可解析");
        assert_eq!(hd.group, 1);
        assert_eq!(hd.ldac, Some(SampleRate::K44_1Or48), "LDAC 表 1 → 44.1/48 kHz");
        assert_eq!(hd.lhdc, Some(SampleRate::K192), "组 1 的 LHDC 表 A 值 3 → 192 kHz");
        // 组 2 的 LHDC 侧换成带码率的表 B
        let hd = parse_hd_codec(&[2, 2, 1]).expect("组 2 应可解析");
        assert_eq!(hd.ldac, Some(SampleRate::K96));
        assert_eq!(hd.lhdc, Some(SampleRate::K48Or400Kbps));
        // 组 3 的 LHDC 侧是表 C（44.1/48、96）
        let hd = parse_hd_codec(&[3, 1, 2]).expect("组 3 应可解析");
        assert_eq!(hd.lhdc, Some(SampleRate::K96));
    }

    #[test]
    fn parses_hd_codec_single_side_groups() {
        // 组 4 只有 LDAC 侧
        let hd = parse_hd_codec(&[4, 2]).expect("组 4 应可解析");
        assert_eq!(hd.ldac, Some(SampleRate::K96));
        assert_eq!(hd.lhdc, None, "该组没有 LHDC 侧，不得凭空给出值");
        // 组 13 只有 LHDC 侧
        let hd = parse_hd_codec(&[13, 1]).expect("组 13 应可解析");
        assert_eq!(hd.ldac, None);
        assert_eq!(hd.lhdc, Some(SampleRate::K48));
    }

    #[test]
    fn unknown_hd_group_is_not_guessed() {
        assert!(parse_hd_codec(&[19, 1]).is_none(), "组号 19 不在 1..18，不猜");
        assert!(parse_hd_codec(&[]).is_none(), "空载荷无组号");
        assert!(parse_hd_codec(&[1, 1]).is_none(), "两侧组缺 LHDC 值时应判为残缺");
        assert!(parse_hd_codec(&[1, 1, 9]).is_some_and(|h| h.lhdc.is_none()), "越界档位值 → 该侧未知");
    }

    #[test]
    fn hd_codec_set_payload_follows_group_shape() {
        let c = hd_codec_set(1, Some(1), Some(2)).expect("组 1 两侧都有");
        assert_eq!(c.opcode, op::SET_HD_AUDIO_CODEC);
        assert_eq!(c.payload, vec![1, 1, 2]);
        // 单侧组：给错一侧要拒绝，而不是悄悄丢掉
        assert!(hd_codec_set(4, Some(1), Some(2)).is_none(), "组 4 只有 LDAC 侧");
        assert!(hd_codec_set(13, Some(1), None).is_none(), "组 13 只有 LHDC 侧");
        assert!(hd_codec_set(99, Some(1), Some(2)).is_none(), "未知组号不发帧");
        let c = hd_codec_set(13, None, Some(2)).expect("组 13 只给 LHDC");
        assert_eq!(c.payload, vec![13, 2]);
    }

    #[test]
    fn ldac_mode_query_and_set_are_wired() {
        assert_eq!(ldac_query().opcode, op::LDAC_STATE_QUERY);
        assert!(ldac_query().payload.is_empty());
        assert_eq!(ldac_set(LdacMode::HighestQuality).payload, vec![2]);
        assert_eq!(parse_ldac_mode(&[1]), Some(LdacMode::HighQuality));
        assert_eq!(parse_ldac_mode(&[0]), Some(LdacMode::Off));
        assert!(parse_ldac_mode(&[7]).is_none(), "越界值不猜");
        assert!(parse_ldac_mode(&[]).is_none());
    }

    #[test]
    fn hd_codec_query_has_no_payload() {
        let c = hd_codec_query();
        assert_eq!(c.opcode, op::QUERY_HD_AUDIO_CODEC);
        assert!(c.payload.is_empty(), "依据 CommandPayloadManager.java:441 查询无载荷");
    }

    // ───────────── 短包 / 越界 / 缺字段的边界（本轮补充） ─────────────

    #[test]
    fn capabilities_empty_payload_claims_nothing() {
        // 防住：收到一条空载荷的 0xD8 时不得 panic，更不得把「没收到」当成「支持」——
        // 那会让老型号界面凭空冒出 LDAC / 入耳检测开关，用户点了却发不出有效帧。
        let c = Capabilities::parse(&[]);
        assert_eq!(c.nc_group_index, 0);
        assert_eq!(c.eq_group_index, 0);
        assert!(!c.supports_anc());
        assert!(!c.is_tws);
        assert!(!c.is_peer);
        assert!(!c.is_r_channel);
        assert!(!c.is_support_battery_display);
        assert!(!c.is_support_get_version);
        assert!(!c.is_support_timer_shutdown);
        assert!(!c.is_support_shutdown);
        assert!(!c.is_support_ldac);
        assert!(!c.is_support_lhdc);
        assert!(!c.is_support_in_ear);
        assert!(!c.is_support_tap_sensitive);
        assert!(!c.is_support_input_source);
        assert!(c.raw.is_empty(), "原始载荷也要如实为空");
    }

    #[test]
    fn capabilities_truncated_real_payload_keeps_only_observed_bytes() {
        // 正向对照是本文件 decodes_real_device_caps_frame 的 21 字节真机载荷；这里把它截到
        // 13 字节，防住「短包时把未收到的 EQ 组号 / LDAC / LHDC / 入耳位读成 true」。
        let f = real_rx("BB 16 D8 0D 01 01 02 01 01 01 01 00 02 01 01 00 01 00 00 0F 70 04 00 04 22 63");
        assert_eq!(f.payload.len(), 21, "前置：真机回包 21 字节");
        let c = Capabilities::parse(&f.payload[..13]);
        assert_eq!(c.nc_group_index, 13, "字节 [0] 低 4 位仍在截断范围内");
        assert_eq!(c.eq_group_index, 0, "字节 [13] 未收到 → 组号必须回落到 0，不能沿用真机值 1");
        assert!(c.is_support_timer_shutdown, "字节 [9]=02 已收到");
        assert!(c.is_support_shutdown, "字节 [10]=01 已收到");
        assert!(!c.is_support_ldac, "字节 [18] 未收到 → 不得声称支持 LDAC");
        assert!(!c.is_support_lhdc, "字节 [18] 未收到 → 不得声称支持 LHDC");
        assert!(!c.is_support_in_ear, "字节 [17] 未收到 → 不得声称支持入耳检测");
    }

    #[test]
    fn battery_percent_accepts_bounds_and_rejects_over_100() {
        // 防住两种相反的错误：把 0/100 这种边界电量当成「没读到」（界面显示 --），
        // 以及把越界值当真实电量显示（0xD0 载荷按文档 §3.1 是百分比，合法域 0..=100）。
        assert_eq!(parse_battery_percent(&[0]), Some(0), "0% 是合法电量，不是缺失");
        assert_eq!(parse_battery_percent(&[100]), Some(100), "100% 是合法电量");
        assert_eq!(parse_battery_percent(&[101]), None, "101 越界 → 视为无效");
        assert_eq!(parse_battery_percent(&[0xFF]), None, "0xFF 越界 → 视为无效");
        assert_eq!(parse_battery_percent(&[]), None, "空载荷无电量");
    }

    #[test]
    fn time_off_is_big_endian_and_ignores_trailing_bytes() {
        // 防住：把 0xD3 的 2 字节当成小端解析（0x0001 读成 256），以及回包多带字节时误读。
        assert_eq!(parse_time_off_minutes(&[0x00, 0x01]), 1, "大端：低字节在后");
        assert_eq!(parse_time_off_minutes(&[0x01, 0x00]), 256);
        assert_eq!(parse_time_off_minutes(&[0xFF, 0xFF]), 65535, "满量程不得截断");
        assert_eq!(
            parse_time_off_minutes(&[0x01, 0x2C, 0x99]),
            300,
            "多出的字节不参与（文档 §7.1 只取前两字节）"
        );
    }

    #[test]
    fn parse_anc_missing_progress_or_level_is_none() {
        // 防住：设备没带增益时把「无增益」伪造成增益 0，以及 v2 少一字节时 panic 或猜个档位。
        assert_eq!(parse_anc(Dialect::V1, &[2], 13), Some((13, 2, None)), "V1 单字节只有档位");
        assert_eq!(parse_anc(Dialect::V2, &[3, 2], 0), Some((3, 2, None)), "V2 两字节无增益");
        assert_eq!(parse_anc(Dialect::V1, &[], 13), None, "V1 空载荷 → 不猜");
        assert_eq!(parse_anc(Dialect::V2, &[3], 0), None, "V2 缺档位字节 → 不猜");
    }
}
