//! 会话层：把链路、分帧、命令与设备快照拼在一起。
//!
//! 与运行时无关（不依赖 tokio/async），Windows 与 Android 共用同一份状态机：
//! 平台侧在线程/回调里 `push_rx` 字节并周期性调用 [`Session::pump`]，
//! UI 侧读 [`Session::snapshot`]。

use crate::commands::{
    self, parse_anc, parse_battery_percent, parse_device_state, parse_eq, parse_firmware_version,
    parse_game_state, parse_hd_codec, parse_ldac_mode, parse_name, parse_time_off_minutes,
    Capabilities, Command, DeviceState, GameState, HdCodec, LdacMode,
};
use crate::frame::{Dialect, Frame, FrameAssembler, FrameError};
use crate::link::{Link, LinkError};
use crate::opcodes as op;

/// 设备当前状态快照（UI 直接渲染这个）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Snapshot {
    pub capabilities: Option<Capabilities>,
    pub battery_percent: Option<u8>,
    /// 头戴式整机；TWS 时是充电盒。
    pub device_state: Option<DeviceState>,
    /// ANC 档位与该机型的 ANC 组号。
    pub anc_level: Option<u8>,
    pub anc_group: Option<u8>,
    pub anc_progress: Option<u8>,
    pub eq_level: Option<u8>,
    /// 游戏/低延迟是否开启。**只有简单开关机型（场景组 0）才有值**；
    /// 带场景组的机型为 `None`，由 [`Snapshot::game`] 保留原始组号/档位。
    pub game_on: Option<bool>,
    /// 游戏/场景模式原始状态（`0x08`/`0x09` 回包）。
    pub game: Option<GameState>,
    /// `0xC9` 回包里的设备名（UTF-8）。
    pub device_name: Option<String>,
    /// `0xC6` 回包里的固件版本（字节用点连接）。
    pub firmware_version: Option<String>,
    /// 定时关机剩余（单位未确证，见命令文档 §9）。
    pub time_off: Option<u16>,
    pub wind_noise_on: Option<bool>,
    pub in_ear_on: Option<bool>,
    pub one_to_two_on: Option<bool>,
    /// 高清音频档位（`0x91` 回包，含设备自报的组号与采样率语义）。依据命令文档 §5.3。
    pub hd_codec: Option<HdCodec>,
    /// LDAC 档位（`0x48` 回包）。
    pub ldac_mode: Option<LdacMode>,
    /// 最近一次收到但未识别的操作码（诊断用，不猜语义）。
    pub last_unknown_opcode: Option<u8>,
}

/// 由一帧应答产生的状态更新事件。
#[derive(Debug, Clone, PartialEq)]
pub enum Update {
    Capabilities,
    Battery,
    DeviceState,
    Anc,
    Eq,
    Game,
    TimeOff,
    Flag(u8, bool),
    /// 高清音频档位 / 采样率变化。
    HdCodec,
    /// LDAC 档位变化。
    LdacMode,
    /// 设备名（`0xC9`）变化。
    Name,
    /// 固件版本（`0xC6`）变化。
    Version,
    /// 收到无法识别/暂未支持解析的操作码。
    Unknown(u8),
}

/// 一次协议会话。
pub struct Session<L: Link> {
    link: L,
    dialect: Dialect,
    encryption: u8,
    assembler: FrameAssembler,
    snapshot: Snapshot,
    /// `0xCC` 查询的重试计数。
    ///
    /// 依据（2026-10-25 真机实测）：连上之后 `anc_level` 长期是 `None`，但
    /// `0xC1`（设置）的回包能拿到档位——说明设备不是不支持查询，而是**偶发不回**。
    /// 只发一次查询就会永远显示「未知」，所以给一个有上限的重试。
    anc_probe: u8,
    /// `0xD5` 查询的重试计数（同上，EQ 档位也会偶发无回包）。
    eq_probe: u8,
}

impl<L: Link> Session<L> {
    pub fn new(link: L, dialect: Dialect, encryption: u8) -> Self {
        Self {
            link,
            dialect,
            encryption,
            assembler: FrameAssembler::new(),
            snapshot: Snapshot::default(),
            anc_probe: 0,
            eq_probe: 0,
        }
    }

    pub fn snapshot(&self) -> &Snapshot {
        &self.snapshot
    }

    pub fn dialect(&self) -> Dialect {
        self.dialect
    }

    pub fn link_mut(&mut self) -> &mut L {
        &mut self.link
    }

    pub fn is_connected(&self) -> bool {
        self.link.is_connected()
    }

    /// 发出一帧命令。
    pub fn execute(&mut self, cmd: &Command) -> Result<(), LinkError> {
        let bytes = cmd.encode(self.dialect, self.encryption);
        self.link.send(&bytes)
    }

    /// 把平台层收到的一段字节交给分帧器。
    pub fn push_rx(&mut self, chunk: &[u8]) {
        self.assembler.push(chunk);
    }

    /// 从链路里尽量多地取字节、解帧、更新快照，返回本次发生的更新。
    ///
    /// 校验失败等错误不会让整个会话失效：坏帧已由分帧器丢弃，继续往下走。
    pub fn pump(&mut self) -> Vec<Update> {
        while let Some(chunk) = self.link.incoming() {
            self.assembler.push(&chunk);
        }
        let mut updates = Vec::new();
        loop {
            match self.assembler.try_next(self.dialect, self.encryption) {
                Ok(Some(frame)) => {
                    if let Some(update) = self.apply(frame) {
                        updates.push(update);
                    }
                }
                Ok(None) => break,
                Err(FrameError::ChecksumMismatch { .. }) => continue, // 坏帧已丢弃，继续 drain
                Err(_) => break,
            }
        }
        self.reprobe_missing_levels();
        updates
    }

    /// 档位未知时补发查询（有上限，别把链路喂成查询风暴）。
    ///
    /// 上限取 8：泵每 300 ms 一跳，8 次≈2.4 s，够覆盖设备偶发丢一两条回包的情况；
    /// 到上限仍拿不到就不发了——持续发只会白占「一条命令一次会话」的通道，
    /// 界面继续显示「未知」并给出原因，比无限重试诚实。
    fn reprobe_missing_levels(&mut self) {
        const PROBE_MAX: u8 = 8;
        if self.snapshot.anc_level.is_none() && self.anc_probe < PROBE_MAX {
            self.anc_probe = self.anc_probe.saturating_add(1);
            let _ = self.execute(&commands::anc_query());
        }
        if self.snapshot.eq_level.is_none() && self.eq_probe < PROBE_MAX {
            self.eq_probe = self.eq_probe.saturating_add(1);
            let _ = self.execute(&commands::eq_query());
        }
    }

    /// 根据协议解析一帧；不认识的只记诊断字段，绝不猜语义。
    fn apply(&mut self, frame: Frame) -> Option<Update> {
        // 组号只有拿到能力位之后才可能知道；v1 的 ANC 应答不带组号。
        let group = self.snapshot.capabilities.as_ref().map(|c| c.nc_group_index).unwrap_or(0);
        match frame.opcode {
            op::DEVICE_FUNCTION_QUERY => {
                self.snapshot.capabilities = Some(Capabilities::parse(&frame.payload));
                self.snapshot.anc_group = self.snapshot.capabilities.as_ref().map(|c| c.nc_group_index);
                Some(Update::Capabilities)
            }
            op::BATTERY_QUERY => {
                // 与 EQ 分支同一条规矩：只在解析出值时才覆盖。
                //
                // 越界回包（例如 `[0xFF]`，CRC 合法但数值不可能）会被 `parse_battery_percent`
                // 判成 None；无条件赋值就会把界面上已显示的「83%」抹成「--」，
                // 而设备其实没变。已知值比「未知」有用，宁可保留。
                if let Some(pct) = parse_battery_percent(&frame.payload) {
                    self.snapshot.battery_percent = Some(pct);
                }
                Some(Update::Battery)
            }
            op::DEVICE_STATE_QUERY => {
                self.snapshot.device_state = parse_device_state(&frame.payload);
                Some(Update::DeviceState)
            }
            op::ANC_QUERY | op::ANC_SET => {
                if let Some((g, level, progress)) = parse_anc(self.dialect, &frame.payload, group) {
                    self.snapshot.anc_group = Some(g);
                    self.snapshot.anc_level = Some(level);
                    self.snapshot.anc_progress = progress;
                    return Some(Update::Anc);
                }
                None
            }
            op::EQ_QUERY | op::EQ_SET => {
                // 只在解析出值时才覆盖。
                //
                // 写 `= parse_eq(..)` 会把「解析不出来」直接写成 `None`，等于用一条坏回包
                // 把界面上已经显示的档位抹掉（2026-10-23 实测：插拔线后 UI 的 EQ 从
                // 「流行」变成空白，而设备其实没变）。已知值比「未知」有用，宁可保留。
                if let Some(level) = parse_eq(&frame.payload) {
                    self.snapshot.eq_level = Some(level);
                }
                Some(Update::Eq)
            }
            op::GAME_STATE_QUERY => {
                // 回包是 `[sceneIndex, groupIndex, menu?]`（见 `parse_game_state` 的出处）：
                // 简单开关机型的 group=0，此时 scene==1 才是「开」；
                // 带场景组的机型（group>0）语义未取证，game_on 保持 None，
                // 原始值放 game 里供诊断/后续接场景表。
                if let Some(game) = parse_game_state(&frame.payload) {
                    // 1 字节回包 = 简单开关机型（组号缺省 0）。但如果上一轮已经读到
                    // 场景组（>0），这一条更像是被截断的回包：不降级、不猜，保留旧值。
                    if frame.payload.len() == 1
                        && self.snapshot.game.as_ref().is_some_and(|g| g.group > 0)
                    {
                        return None;
                    }
                    self.snapshot.game = Some(game);
                    self.snapshot.game_on = if game.group == 0 {
                        Some(game.scene == 1)
                    } else {
                        None
                    };
                    return Some(Update::Game);
                }
                None
            }
            op::GAME_STATE_SET => {
                // 0x09 的回包只有 `[sceneIndex]`（官方 `parseGameState` 对 0x09 只取 [0]）。
                // 组号沿用上次查询结果；没查过就不猜，等一次 0x08 刷新。
                let scene = *frame.payload.first()?;
                let previous = self.snapshot.game?;
                self.snapshot.game = Some(GameState {
                    group: previous.group,
                    scene,
                    menu: previous.menu,
                });
                self.snapshot.game_on = if previous.group == 0 {
                    Some(scene == 1)
                } else {
                    None
                };
                Some(Update::Game)
            }
            op::TIME_OFF_QUERY | op::TIME_OFF_SET => {
                self.snapshot.time_off = Some(parse_time_off_minutes(&frame.payload));
                Some(Update::TimeOff)
            }
            op::WIND_NOISE_STATE_QUERY | op::WIND_NOISE_STATE_SET => {
                // 空载荷的 ack 不能把已知「开」覆盖成「关」。
                let on = *frame.payload.first()? == 1;
                self.snapshot.wind_noise_on = Some(on);
                Some(Update::Flag(op::WIND_NOISE_STATE_QUERY, on))
            }
            op::IN_EAR_DETECTION_STATE_QUERY | op::IN_EAR_DETECTION_STATE_SET => {
                let on = *frame.payload.first()? == 1;
                self.snapshot.in_ear_on = Some(on);
                Some(Update::Flag(op::IN_EAR_DETECTION_STATE_QUERY, on))
            }
            op::ONE_TO_TWO_QUERY | op::ONE_TO_TWO_SET => {
                let on = *frame.payload.first()? == 1;
                self.snapshot.one_to_two_on = Some(on);
                Some(Update::Flag(op::ONE_TO_TWO_QUERY, on))
            }
            op::NAME_QUERY => {
                if let Some(name) = parse_name(&frame.payload) {
                    self.snapshot.device_name = Some(name);
                }
                Some(Update::Name)
            }
            op::VERSION_QUERY => {
                if let Some(version) = parse_firmware_version(&frame.payload) {
                    self.snapshot.firmware_version = Some(version);
                }
                Some(Update::Version)
            }
            op::QUERY_HD_AUDIO_CODEC | op::SET_HD_AUDIO_CODEC => {
                if let Some(hd) = parse_hd_codec(&frame.payload) {
                    self.snapshot.hd_codec = Some(hd);
                    return Some(Update::HdCodec);
                }
                None
            }
            op::LDAC_STATE_QUERY | op::LDAC_STATE_SET => {
                self.snapshot.ldac_mode = parse_ldac_mode(&frame.payload);
                Some(Update::LdacMode)
            }
            other => {
                self.snapshot.last_unknown_opcode = Some(other);
                Some(Update::Unknown(other))
            }
        }
    }

    /// 连上设备后的首轮查询：先能力位，再电量与 ANC。
    /// 顺序有依据：ANC 档位字节的含义依赖能力位里的组号（命令文档 §1.2/§4）。
    pub fn initial_queries(&mut self) -> Result<(), LinkError> {
        self.execute(&commands::capabilities_query())?;
        self.execute(&commands::anc_query())?;
        self.execute(&commands::battery_query())?;
        self.execute(&commands::eq_query())?;
        Ok(())
    }

    /// 拿到能力位之后再补发的查询。
    ///
    /// 依据：EDC 只在设备声明支持时才会去查高清档位/LDAC
    /// （能力位 `0xD8` 字节 `[18]` bit2=LDAC、bit1=LHDC，见命令文档 §4）。
    /// 不支持就**不发**——避免给老型号塞它不认识的命令。
    pub fn capability_queries(&mut self) -> Result<(), LinkError> {
        let Some(caps) = self.snapshot.capabilities.clone() else {
            return Ok(());
        };
        // 顺序有讲究：先发**确认会回包**的状态查询，把设备名/版本/游戏状态尽快拿回来；
        // 已知在某些固件上不回包的 `0x48`（本机 W820NB 就是）放到最后，
        // 避免它把后面的查询堵住（flush 是逐条等回包的）。
        if caps.is_support_get_name {
            self.execute(&commands::name_query())?;
        }
        if caps.is_support_get_version {
            self.execute(&commands::version_query())?;
        }
        // 游戏/低延迟：byte17 bit6。场景组语义未取证的机型也只做只读查询，
        // UI 是否给开关由 `supports_simple_game_switch` 决定。
        if caps.is_support_game_mode {
            // `payload[30] bit7` 表示该机型需要 App 上报「手机是否支持杜比」。
            // Windows 侧没有可靠的杜比查询，如实按「不支持」上报 0，而不是编一个 1。
            self.execute(&commands::game_query(caps.scene_mode_needs_phone_dolby))?;
        }
        // 这几项状态原本只有解析、没有查询，界面因此永远显示「关」。
        // 现在按能力位补查，开关才能反映设备真实状态。
        if caps.is_support_wind_noise {
            self.execute(&commands::wind_noise_query())?;
        }
        if caps.is_support_in_ear {
            self.execute(&commands::in_ear_query())?;
        }
        if caps.is_support_one_to_two {
            self.execute(&commands::one_to_two_query())?;
        }
        // 高清档位 0x91 只认 `payload[22] bit0`（B22 isSupportHdAudioCodec），
        // **不要**用 LDAC/LHDC 能力位代替：本机 W820NB 支持 LDAC 但 21 字节回包
        // 根本没有 byte22，发 0x91 必然无人应答（真机 2026-10-27 实测）。
        if caps.is_support_hd_audio_codec {
            self.execute(&commands::hd_codec_query())?;
        }
        if caps.is_support_ldac {
            self.execute(&commands::ldac_query())?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::link::MockLink;

    /// 用本 crate 自己的编码器造一帧「设备应答」，再验证解析路径。
    fn response_v1(opcode: u8, payload: &[u8]) -> Vec<u8> {
        // 设备应答头是 0xBB，用 encode 生成后改首字节（校验和随头字节变化需重算）。
        let mut body = vec![0xBBu8, payload.len() as u8 + 1, opcode];
        body.extend_from_slice(payload);
        let csum = crate::frame::v1_checksum(&body);
        body.push((csum >> 8) as u8);
        body.push((csum & 0xFF) as u8);
        body
    }

    fn session_with(link: MockLink) -> Session<MockLink> {
        Session::new(link, Dialect::V1, 0)
    }

    #[test]
    fn initial_queries_send_capabilities_first() {
        let mut s = session_with(MockLink::new(true));
        s.initial_queries().unwrap();
        let sent = &s.link_mut().written;
        assert_eq!(sent.len(), 4);
        // v1 帧：AA LEN CMD payload CRC_HI CRC_LO
        assert_eq!(sent[0][2], op::DEVICE_FUNCTION_QUERY, "第一条必须是 0xD8");
        assert_eq!(sent[1][2], op::ANC_QUERY);
        assert_eq!(sent[2][2], op::BATTERY_QUERY);
        assert_eq!(sent[3][2], op::EQ_QUERY);
    }

    #[test]
    fn battery_response_updates_snapshot() {
        let mut link = MockLink::new(true);
        link.push_rx(response_v1(op::BATTERY_QUERY, &[86]));
        let mut s = session_with(link);
        let updates = s.pump();
        assert_eq!(updates, vec![Update::Battery]);
        assert_eq!(s.snapshot().battery_percent, Some(86));
    }

    #[test]
    fn bad_eq_reply_keeps_last_known_level() {
        // 一条解析不出档位的 EQ 回包（空载荷）不应该把已显示的档位抹成 None。
        // 实测来源：2026-10-23 插拔 USB 线后界面 EQ 空白，而设备档位没变。
        let mut link = MockLink::new(true);
        link.push_rx(response_v1(op::EQ_QUERY, &[2]));
        link.push_rx(response_v1(op::EQ_QUERY, &[]));
        let mut s = session_with(link);
        s.pump();
        assert_eq!(s.snapshot().eq_level, Some(2));
        s.pump();
        assert_eq!(
            s.snapshot().eq_level,
            Some(2),
            "坏回包不能用 None 覆盖已知档位"
        );
    }

    #[test]
    fn capabilities_then_anc_uses_group_from_capabilities() {
        let mut caps = vec![0u8; 21];
        caps[0] = 0x80 | 0x03; // isTws + ncGroupIndex = 3
        let mut link = MockLink::new(true);
        link.push_rx(response_v1(op::DEVICE_FUNCTION_QUERY, &caps));
        // v1 ANC 应答只有 [档位, 增益]，组号应来自能力位
        link.push_rx(response_v1(op::ANC_QUERY, &[2, 5]));
        let mut s = session_with(link);
        let updates = s.pump();
        assert_eq!(updates, vec![Update::Capabilities, Update::Anc]);
        let snap = s.snapshot();
        assert_eq!(snap.anc_group, Some(3));
        assert_eq!(snap.anc_level, Some(2));
        assert_eq!(snap.anc_progress, Some(5));
    }

    #[test]
    fn split_chunks_are_reassembled() {
        let full = response_v1(op::BATTERY_QUERY, &[42]);
        let (a, b) = full.split_at(3);
        let mut link = MockLink::new(true);
        link.push_rx(a.to_vec());
        link.push_rx(b.to_vec());
        let mut s = session_with(link);
        assert_eq!(s.pump(), vec![Update::Battery]);
        assert_eq!(s.snapshot().battery_percent, Some(42));
    }

    #[test]
    fn unknown_opcode_is_recorded_not_guessed() {
        let mut link = MockLink::new(true);
        link.push_rx(response_v1(0x5A, &[1, 2, 3]));
        let mut s = session_with(link);
        assert_eq!(s.pump(), vec![Update::Unknown(0x5A)]);
        assert_eq!(s.snapshot().last_unknown_opcode, Some(0x5A));
        assert_eq!(s.snapshot().battery_percent, None);
    }

    #[test]
    fn write_fails_loudly_when_disconnected() {
        let mut s = session_with(MockLink::new(false));
        assert_eq!(s.initial_queries(), Err(LinkError::Disconnected));
    }

    #[test]
    fn device_state_response_fills_tws_batteries() {
        let mut link = MockLink::new(true);
        link.push_rx(response_v1(op::DEVICE_STATE_QUERY, &[2, 90, 80, 50, 0x10]));
        let mut s = session_with(link);
        s.pump();
        let st = s.snapshot().device_state.expect("应解析出设备状态");
        assert_eq!(st.right, 80);
        assert_eq!(st.battery, 50);
    }

    #[test]
    fn hd_codec_queries_are_gated_by_capabilities() {
        // 能力位字节 [18] 两位都为 0 → 一条高清查询都不该发
        let mut caps = vec![0u8; 31];
        caps[0] = 0x0D; // 头戴式、ANC 组 13
        let mut link = MockLink::new(true);
        link.push_rx(response_v1(op::DEVICE_FUNCTION_QUERY, &caps));
        let mut s = session_with(link);
        s.pump();
        s.capability_queries().unwrap();
        // 注意：pump() 会补发 0xCC/0xD5（档位未知时的重试），所以这里断言的是
        // 「没有高清档位查询」，不是「一帧都没写」。
        let sent: Vec<u8> = s.link_mut().written.iter().map(|f| f[2]).collect();
        assert!(
            !sent.contains(&op::QUERY_HD_AUDIO_CODEC) && !sent.contains(&op::LDAC_STATE_QUERY),
            "设备未声明 HD/LDAC 时不得发 0x91/0x48（实际 {sent:?}）"
        );

        // 只声明 LDAC（[18] bit2）→ 只发 0x48；0x91 需要 [22] bit0，不能拿 LDAC 位代替。
        // 真机 W820NB 就是「支持 LDAC 但不支持 0x91」，旧逻辑会发 0x91 并因无回包判死链路。
        let mut caps = vec![0u8; 31];
        caps[0] = 0x0D;
        caps[18] = 0b0000_0100;
        let mut link = MockLink::new(true);
        link.push_rx(response_v1(op::DEVICE_FUNCTION_QUERY, &caps));
        let mut s = session_with(link);
        s.pump();
        s.capability_queries().unwrap();
        let sent: Vec<u8> = s.link_mut().written.iter().map(|f| f[2]).collect();
        assert!(
            !sent.contains(&op::QUERY_HD_AUDIO_CODEC),
            "只有 LDAC 位、没有 HD 位时不得发 0x91（实际 {sent:?}）"
        );
        assert!(
            sent.contains(&op::LDAC_STATE_QUERY),
            "设备声明 LDAC 后应补发 0x48（实际 {sent:?}）"
        );

        // 再声明 [22] bit0 → 0x91 才允许发。
        caps[22] = 0b0000_0001;
        let mut link = MockLink::new(true);
        link.push_rx(response_v1(op::DEVICE_FUNCTION_QUERY, &caps));
        let mut s = session_with(link);
        s.pump();
        s.capability_queries().unwrap();
        let sent: Vec<u8> = s.link_mut().written.iter().map(|f| f[2]).collect();
        assert!(
            sent.contains(&op::QUERY_HD_AUDIO_CODEC),
            "设备声明 B22 isSupportHdAudioCodec 后才发 0x91（实际 {sent:?}）"
        );
    }

    #[test]
    fn missing_levels_are_reprobed_then_capped_then_stopped() {
        // 真机实测（2026-10-25）：0xCC/0xD5 会偶发不回包，档位就一直是 None。
        // 这里锁定三件事：会补发、有上限、拿到值后停手。
        let mut link = MockLink::new(true);
        let mut s = session_with(link);
        for _ in 0..3 {
            s.pump();
        }
        let anc_sent = s
            .link_mut()
            .written
            .iter()
            .filter(|f| f[2] == op::ANC_QUERY)
            .count();
        assert!(anc_sent >= 3, "档位未知时应每跳补发查询，实际 {anc_sent}");

        // 继续空转很久：不能变成查询风暴。
        for _ in 0..50 {
            s.pump();
        }
        let anc_total = s
            .link_mut()
            .written
            .iter()
            .filter(|f| f[2] == op::ANC_QUERY)
            .count();
        assert!(anc_total <= 8, "补发必须有上限（8 次），实际 {anc_total}");

        // 收到回包后不再补发。
        let mut link2 = MockLink::new(true);
        link2.push_rx(response_v1(op::ANC_QUERY, &[1]));
        link2.push_rx(response_v1(op::EQ_QUERY, &[2]));
        let mut s2 = session_with(link2);
        s2.pump();
        let before = s2.link_mut().written.len();
        for _ in 0..5 {
            s2.pump();
        }
        let after = s2.link_mut().written.len();
        assert_eq!(before, after, "档位已知后不得再补发查询");
        assert_eq!(s2.snapshot().anc_level, Some(1));
        assert_eq!(s2.snapshot().eq_level, Some(2));
    }

    #[test]
    fn hd_codec_and_ldac_responses_update_snapshot() {
        let mut link = MockLink::new(true);
        // 组 13（仅 LHDC 侧），档位 1 → 48 kHz
        link.push_rx(response_v1(op::QUERY_HD_AUDIO_CODEC, &[13, 1]));
        link.push_rx(response_v1(op::LDAC_STATE_QUERY, &[2]));
        let mut s = session_with(link);
        let updates = s.pump();
        assert_eq!(updates, vec![Update::HdCodec, Update::LdacMode]);
        let snap = s.snapshot();
        let hd = snap.hd_codec.expect("应解析出高清档位");
        assert_eq!(hd.group, 13);
        assert_eq!(hd.lhdc, Some(crate::commands::SampleRate::K48));
        assert_eq!(snap.ldac_mode, Some(LdacMode::HighestQuality));
    }

    #[test]
    fn name_and_version_replies_fill_device_info() {
        let mut link = MockLink::new(true);
        link.push_rx(response_v1(op::NAME_QUERY, "EDIFIER W820NB".as_bytes()));
        link.push_rx(response_v1(op::VERSION_QUERY, &[1, 3, 9]));
        let mut s = session_with(link);
        let updates = s.pump();
        assert_eq!(updates, vec![Update::Name, Update::Version]);
        assert_eq!(
            s.snapshot().device_name.as_deref(),
            Some("EDIFIER W820NB")
        );
        assert_eq!(s.snapshot().firmware_version.as_deref(), Some("1.3.9"));

        // 空名称回包不得把已知名称抹掉。
        s.link_mut().push_rx(response_v1(op::NAME_QUERY, &[]));
        let _ = s.pump();
        assert_eq!(
            s.snapshot().device_name.as_deref(),
            Some("EDIFIER W820NB"),
            "空名称不得覆盖已知值"
        );
    }

    #[test]
    fn game_state_uses_scene_byte_for_simple_switch() {
        // 真机回包（2026-10-27 SPP）：`BB 02 08 00 20 DE` → payload 只有 1 字节。
        // 旧实现要求 2 字节且把第一字节当组号，结果游戏状态永远解析不出来。
        let mut link = MockLink::new(true);
        link.push_rx(response_v1(op::GAME_STATE_QUERY, &[1]));
        let mut s = session_with(link);
        assert_eq!(s.pump(), vec![Update::Game]);
        assert_eq!(s.snapshot().game_on, Some(true));
        assert_eq!(s.snapshot().game.map(|g| g.scene), Some(1));
        assert_eq!(s.snapshot().game.map(|g| g.group), Some(0));

        // 0x09 回包也只有 sceneIndex 一个字节。
        s.link_mut()
            .push_rx(response_v1(op::GAME_STATE_SET, &[0]));
        assert_eq!(s.pump(), vec![Update::Game]);
        assert_eq!(s.snapshot().game_on, Some(false));
    }

    #[test]
    fn game_state_scene_group_does_not_invent_on_off() {
        // 带场景组的机型语义未取证：保留 group/scene/menu，但不给一个猜的 on/off。
        let mut link = MockLink::new(true);
        link.push_rx(response_v1(op::GAME_STATE_QUERY, &[2, 3, 7]));
        let mut s = session_with(link);
        s.pump();
        assert_eq!(s.snapshot().game_on, None);
        let game = s.snapshot().game.expect("应保留原始状态");
        assert_eq!((game.group, game.scene, game.menu), (3, 2, Some(7)));

        // 坏回包（只有 1 字节）不得清掉已知状态。
        s.link_mut()
            .push_rx(response_v1(op::GAME_STATE_QUERY, &[3]));
        let _ = s.pump();
        assert_eq!(s.snapshot().game.map(|g| g.scene), Some(2));
    }

    #[test]
    fn capability_queries_fetch_new_state_only_when_supported() {
        // W820NB 真机能力位：名称/版本/游戏模式支持；
        // 风噪/入耳/双设备不支持（见 commands::tests::decodes_real_device_caps_frame）。
        let mut caps = vec![0u8; 21];
        caps[0] = 0x0D;
        caps[2] = 0x01;
        caps[5] = 0x01;
        caps[17] = 0x40;
        let mut link = MockLink::new(true);
        link.push_rx(response_v1(op::DEVICE_FUNCTION_QUERY, &caps));
        let mut s = session_with(link);
        s.pump();
        s.capability_queries().unwrap();
        let sent: Vec<u8> = s.link_mut().written.iter().map(|f| f[2]).collect();
        for wanted in [op::NAME_QUERY, op::VERSION_QUERY, op::GAME_STATE_QUERY] {
            assert!(sent.contains(&wanted), "应补查 0x{wanted:02X}，实际 {sent:?}");
        }
        for banned in [
            op::WIND_NOISE_STATE_QUERY,
            op::IN_EAR_DETECTION_STATE_QUERY,
            op::ONE_TO_TWO_QUERY,
        ] {
            assert!(
                !sent.contains(&banned),
                "能力位为 0 时不得补查 0x{banned:02X}（实际 {sent:?}）"
            );
        }
    }

    #[test]
    fn capability_queries_include_wind_ear_and_dual_when_supported() {
        let mut caps = vec![0u8; 21];
        caps[0] = 0x0D;
        caps[17] = 0b0000_0100; // inEar
        caps[18] = 0b0001_0000; // windNoise
        caps[20] = 0b1000_0000; // oneToTwo
        let mut link = MockLink::new(true);
        link.push_rx(response_v1(op::DEVICE_FUNCTION_QUERY, &caps));
        let mut s = session_with(link);
        s.pump();
        s.capability_queries().unwrap();
        let sent: Vec<u8> = s.link_mut().written.iter().map(|f| f[2]).collect();
        for wanted in [
            op::WIND_NOISE_STATE_QUERY,
            op::IN_EAR_DETECTION_STATE_QUERY,
            op::ONE_TO_TWO_QUERY,
        ] {
            assert!(sent.contains(&wanted), "应补查 0x{wanted:02X}（实际 {sent:?}）");
        }
        assert!(
            !sent.contains(&op::GAME_STATE_QUERY),
            "能力位未声明游戏模式时不得发 0x08"
        );
    }

    #[test]
    fn flag_set_acks_update_state_and_empty_ack_keeps_it() {
        let mut link = MockLink::new(true);
        link.push_rx(response_v1(op::WIND_NOISE_STATE_QUERY, &[1]));
        link.push_rx(response_v1(op::IN_EAR_DETECTION_STATE_QUERY, &[1]));
        link.push_rx(response_v1(op::ONE_TO_TWO_QUERY, &[1]));
        let mut s = session_with(link);
        s.pump();
        assert_eq!(s.snapshot().wind_noise_on, Some(true));
        assert_eq!(s.snapshot().in_ear_on, Some(true));
        assert_eq!(s.snapshot().one_to_two_on, Some(true));

        // 空 ack 不得把三项已知「开」覆盖成「关」。
        s.link_mut()
            .push_rx(response_v1(op::WIND_NOISE_STATE_SET, &[]));
        s.link_mut()
            .push_rx(response_v1(op::IN_EAR_DETECTION_STATE_SET, &[]));
        s.link_mut()
            .push_rx(response_v1(op::ONE_TO_TWO_SET, &[]));
        let _ = s.pump();
        assert_eq!(s.snapshot().wind_noise_on, Some(true));
        assert_eq!(s.snapshot().in_ear_on, Some(true));
        assert_eq!(s.snapshot().one_to_two_on, Some(true));
    }

    // ───────────── 坏回包不得覆盖已知值（本轮补充：电量 / ANC 维度） ─────────────

    /// 把一帧的校验尾字节改坏，模拟传输中翻位的应答。
    fn corrupt_checksum(mut frame: Vec<u8>) -> Vec<u8> {
        let last = frame.len() - 1;
        frame[last] ^= 0xFF;
        frame
    }

    #[test]
    fn corrupt_battery_reply_keeps_last_known_percent() {
        // 防住：一条校验坏掉的 0xD0 回包把界面已显示的电量抹成「--」——这是
        // bad_eq_reply_keeps_last_known_level 的电量维度：坏帧应被分帧器整条丢弃，
        // 已知值必须保留，且后续好帧仍能恢复更新。
        let mut link = MockLink::new(true);
        link.push_rx(response_v1(op::BATTERY_QUERY, &[86]));
        let mut s = session_with(link);
        assert_eq!(s.pump(), vec![Update::Battery]);
        assert_eq!(s.snapshot().battery_percent, Some(86));

        s.link_mut()
            .push_rx(corrupt_checksum(response_v1(op::BATTERY_QUERY, &[5])));
        assert!(s.pump().is_empty(), "校验失败的回包不得产生任何更新");
        assert_eq!(
            s.snapshot().battery_percent,
            Some(86),
            "坏回包不得覆盖已知电量"
        );

        // 会话没被坏帧打死：随后一条好帧仍要生效。
        s.link_mut().push_rx(response_v1(op::BATTERY_QUERY, &[90]));
        assert_eq!(s.pump(), vec![Update::Battery]);
        assert_eq!(s.snapshot().battery_percent, Some(90));
    }

    #[test]
    fn out_of_range_battery_reply_keeps_last_known_percent() {
        // 防住：CRC 合法但数值越界的 0xD0 回包（如 0xFF）把已显示电量抹成「--」。
        // 上一版这里是无条件赋值 `= parse_battery_percent(..)`，越界解析成 None 就把
        // 已知值一起清掉；EQ 分支早已改成「解析出来才覆盖」，电量分支漏了同一条规矩。
        let mut link = MockLink::new(true);
        link.push_rx(response_v1(op::BATTERY_QUERY, &[83]));
        let mut s = session_with(link);
        assert_eq!(s.pump(), vec![Update::Battery]);
        assert_eq!(s.snapshot().battery_percent, Some(83));

        // 0xFF = 255%，超过 100 不可能，解析层判 None；会话不得用它覆盖 83。
        s.link_mut().push_rx(response_v1(op::BATTERY_QUERY, &[0xFF]));
        let _ = s.pump();
        assert_eq!(
            s.snapshot().battery_percent,
            Some(83),
            "越界电量回包不得覆盖已知电量"
        );
    }

    #[test]
    fn corrupt_anc_reply_keeps_last_known_level_and_progress() {
        // 防住：插拔/干扰后一条坏 ANC 回包把界面的档位与增益清空——用户会以为降噪
        // 被关了，而不是「这条回包丢了」。
        let mut caps = vec![0u8; 21];
        caps[0] = 0x0D; // 头戴式、ANC 组 13（与真机 0xD8 回包同值）
        let mut link = MockLink::new(true);
        link.push_rx(response_v1(op::DEVICE_FUNCTION_QUERY, &caps));
        link.push_rx(response_v1(op::ANC_QUERY, &[2, 6])); // 真机回包 BB03CC0206
        let mut s = session_with(link);
        assert_eq!(s.pump(), vec![Update::Capabilities, Update::Anc]);
        assert_eq!(s.snapshot().anc_level, Some(2));
        assert_eq!(s.snapshot().anc_progress, Some(6));

        s.link_mut()
            .push_rx(corrupt_checksum(response_v1(op::ANC_QUERY, &[1, 0])));
        assert!(s.pump().is_empty(), "校验失败的回包不得产生任何更新");
        let snap = s.snapshot();
        assert_eq!(snap.anc_level, Some(2), "坏回包不得覆盖已知档位");
        assert_eq!(snap.anc_progress, Some(6), "增益同样要保留");
    }

    #[test]
    fn truncated_reply_keeps_last_known_battery() {
        // 防住：长度不足的半截回包被当成完整回包解析（payload 为空 → 电量变 None），
        // 以及半截帧让整个会话抛错停摆。
        let mut link = MockLink::new(true);
        link.push_rx(response_v1(op::BATTERY_QUERY, &[86]));
        let mut s = session_with(link);
        assert_eq!(s.pump(), vec![Update::Battery]);

        let full = response_v1(op::BATTERY_QUERY, &[77]);
        let (head, _missing_tail) = full.split_at(full.len() - 1);
        s.link_mut().push_rx(head.to_vec());
        assert!(s.pump().is_empty(), "长度不足时不应产出帧");
        assert_eq!(
            s.snapshot().battery_percent,
            Some(86),
            "已知电量必须保持（不能因为半截帧变成 None）"
        );
    }
}


