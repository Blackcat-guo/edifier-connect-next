# EDIFIER Connect 8.5.3 — 逐命令载荷字节布局（静态逆向）

> 本文只写**载荷 / 回包字节**。帧结构、GATT、产品库见 `docs/PROTOCOL_SOURCE_8.5.3.md`（不重复）。
> 源码根：`_re\java\sources\com\edifier\`。**所有条目都来自反编译代码**，查不到的写「未确证」，不编。
> 行号会随反编译版本漂移，定位以「文件 + 方法名/字段名」为准。

## 0. 取证方法与两条通用约定

- 发送侧统一落点：`product_connect\command\CommandManager.java`，每个方法 `return new CommandBean(<opcode>, <payload>, <埋点串>, <appCode>, <超时/重试>, null)`。
  **第 4 实参 = appCode**（`CommandBean(int, byte[], String, int)` 构造器体内 `this.appCode = i2;`，`CommandBean.java` 该 4 参构造器）。
- 回包侧统一用 `EDUtils.getByteValue(payload, n)` 取字节（**无符号**，等价 `payload[n] & 0xFF`）；双字节大端用 `EDUtils.byteBE2Int(hi, lo)`。

### 0.1 appCode 实测取值（修正既有文档的 `[待补全]`）

| 传值 | 出现处 | 说明 |
|---|---|---|
| `0` | 本文 §3 里的**全部**设备控制命令 | 字面赋值，构造器不做替换 |
| `237` | `queryLongSoundState()`（`CommandManager.java` L710，opcode=6） | `ECCommand.CommandAppCode.EC_CODE_ED` |
| `6` / `236` / `237` | 常量 `ECCommand.CommandAppCode`：`BOX_CODE=6`、`EC_CODE=236`、`EC_CODE_ED=237` | 充电盒/耳机/ED 通道 |

> **未确证**：构造器把 `appCode` 原样存字段，但 8.5.3 里设备命令普遍传 `0`。发送层是否在 v2 帧头把 `0` 回填成 `236`，需看 `CommandManager` 的写出路径（`sendCommand` / `addCRC` 之后），本轮未追到该分支。**写 Rust 时建议：先用 `0x00` 打真机，若设备无回包再试 `0xEC`。**
> 帧头字段次序（v2）：`AA | appCode | opcode | lenHi | lenLo | enc(payload) | crcLo`，与 `CommandBean.java` 4 参构造器一致；`enc` 仅在 `encryption==16` 时 XOR `0xA5`。

---

## 1. ANC（降噪）

### 1.1 ANC 查询 `anc_query` 0xCC(204)
- 发送：`queryDenioseStatus()` → **载荷 `[]`（空）**，appCode=0。
- 回包：`CommandParser.parseAnc(cmd, d8)`（`lib_base\parser\CommandParser.java`）
  - `bleVersion == 2`：`payload[0] = ancArrayIndex（组号）`、`payload[1] = ancIndex（档位）`、`payload[2] = ancProgress（增益/dB，可为缺）`
  - `bleVersion <= 1`：`[0] = 组号` 不来自回包，而取 `D8.getB0().getAncValue()`；`payload[0] = ancIndex`、`payload[1] = ancProgress`
- 证据：`CommandManager.queryDenioseStatus()` L526-527；`CommandParser.parseAnc` L295-314。

### 1.2 ANC 设置 `anc_set` 0xC1(193)
- 发送：`setANCCommand(ancIndex, ancValue, ancProgress, desc)`（L827+）
  - `bleVersion == 2`：`[0]=ancArrayIndex`、`[1]=ancIndex`，`ancProgress > 0` 时追加 `[2]=ancProgress`
  - `bleVersion <= 1`：`[0]=ancIndex`，`ancProgress > 0` 时追加 `[1]=ancProgress`
  - appCode=0
- 回包：与 1.1 同一解析器（`parseAnc` 同时接受 193/204）。
- **档位字节 = 该机型的 ANC 组表下标**，不是全局固定语义。组号来自 `D8` 应答 `payload[0] & 0x0F`（见 §4）；组号 → (下标, 模式名) 的完整 51 组表见 **附录 A**。
- 证据：`CommandManager.getANCCommand` L846-862 / `setANCCommand` L827；组表 `lib_edifier_device\config\ProtocolConfigurations.java` `getANC(int groupIndex)` L115 起。
- ⚠ 与 EDC-Lite 现有实现的差异（**不要直接沿用**）：本仓库 `protocol/medifier.rs` 按抓包发 `[0x01]=标准 [0x02]=降噪 [0x03]=环境声`；而 Connect 的组表里组 1 是 `1=降噪关 2=降噪 3=环境声`、组 6 是 `1=标准 2=深度降噪 3=舒适降噪 4=可调环境声`。**W820NB 双金标属于哪一组未确证**，需真机读 `D8 byte0`。`0xC1` 载荷语义随组号变化，是「同一字节在不同机型含义不同」的典型，实现里必须按组号查表。

---

## 2. EQ

### 2.1 EQ 查询 `eq_query` 0xD5(213)
- 发送：`getEqCommand()` → 载荷 `[]`，appCode=0。
- 回包：`CommandParser.parseEQ(cmd)`（L316-328）
  - `payload[0]` = 当前 EQ 档位索引
  - `payload.length == 6` → 附 6 字节校准数据；`length >= 7` → 7 字节校准数据（`models\EqCalibrationBean`）
- 证据：`CommandManager.getEqCommand()` L102-103；`CommandParser.parseEQ` L316-328。

### 2.2 EQ 设置 `eq_set` 0xC4(196)
- 发送：`setEq(int rr, EqCalibrationBean, desc)`
  - `[0] = rr`（档位索引）
  - `EqCalibrationBean != null` → 追加 `toCmdByteArray()`（6 字节：`[1]=? [2]=35 [3]=3 [4]=0 [5]=0` 为 MR3BT 兜底默认值，见 L112）；`null` 则只有 1 字节
  - appCode=0
- 回包：`0xC4` 无专用解析器，走 ACK + 随后的 `0xD5` 回读。
- 证据：`CommandManager.setEq` L106-118。

### 2.3 自定义 EQ（5 条）
| op | 名称 | 方法 | 载荷 |
|---|---|---|---|
| 0x43(67) | `custom_eq_query` | `getCustomEq()` L620-621 | `[]` |
| 0x44(68) | `custom_eq_set` | `setSingalEq(index, band, gain, qValue)` L120-121 | `[index, 0, bandHi, bandLo, gain, q]`（6 字节） |
| 0x44(68) | 同上（0x02 机型重载） | `setSingalEqOf0x02(index, band, gain)` L124-125 | `[index, bandHi, bandLo, gain]`（4 字节，**无前导 0、无 q**） |
| 0x45(69) | `custom_eq_reset` | `resetCustomEq()` L624-625 | `[]` |
| 0x46(70) | `custom_eq_switch` | `changeCustomEq(byte[] payloadData)` L633-635 | 调用方给定整段 |
| 0x47(71) | `custom_eq_name_set` | `saveEqName(byte[] nameData)` L628-630 | 调用方给定整段 |

- 回包：`CommandParser.parseCustomEq` L481 / `parseChangeCustomEq` L497（落到 `lib_room\table\CustomEqBean`）。
- 全部 appCode=0。
- 注：`setSingalEq` 与 `setSingalEqOf0x02` **同 opcode 不同布局**，靠机型分支选择（`setSingleCustomEq` L128 起做二次封装）。Rust 侧必须做成两套编码器，不能只有一套。

---

## 3. 电量与设备状态

### 3.1 电量查询 `battery_query` 0xD0(208)
- 发送：`queryElectricity()` → 载荷 `[]`，appCode=0。
- 回包：`CommandParserHelper.parseBattery(cmd)` → **`payload[0]` = 电量百分比**（单字节，无符号）。
- 证据：`CommandManager.queryElectricity()` L509-510；`lib_base\handler\CommandParserHelper.java` L9081-9087。

### 3.2 设备状态 `device_state_query` 0xF2(242)（TWS 分体电量 / 充电 / ANC 可用）
- 发送：`queryTwsState()` → 载荷 `[]`，appCode=0。
- 回包：`CommandParser.parseDeviceState` L190-228，`payload.length >= 3` 才有效：

  | 情形 | 字节 |
  |---|---|
  | 头戴（`payload[0] == 4`） | `[3]` = 电量、`[4] == 1` = 充电中 |
  | 分体（其他值） | `[0]`：`1`=右耳侧、`2`=左耳侧、其它=peer；`[1]`=左电量（`[0]==2` 时置 0）、`[2]`=右电量（`[0]==1` 时置 0）、`[3]`=充电盒电量、`[4]==1` 充电中、`([4]>>4)&0xFF == 1` = ANC 可用、`[5]` = edValue |

- `CommandParserHelper.parseTWSBattery`（L9089 起）另有低电标记：`payload.length >= 7` 时 `payload[6]` 的 bit0/bit1/bit2 = 左/右/盒 低电。
- 选哪个命令：`queryBatteryByProtocol(d8)`（L513-520）——`D8.getB29Bean().getIsSupportF2PowerQuery()` 或产品白名单命中则发 `0xD0`，否则发 `0xF2`。**W820NB 走哪条未确证**，建议两条都实现、按 D8 位选。
- 证据同上。

---

## 4. 设备功能位掩码 `device_function_query` 0xD8(216)

- 发送：`getSupportFunctionCommand()` → 载荷 `[]`，appCode=0。
- 回包：整段就是一张**能力位表**，按字节顺序逐位解析。最完整的一份实现是
  `lib_edifier_device\bean\DeviceFunctionQueryResponse.java` 构造函数（`public DeviceFunctionQueryResponse(byte[] bArr)`，L151 起），
  旧架构对应 `product_connect\command\bean\base\D8Bean.java`（字段名 `b1Bat` / `b9IsSupportTimeOff` / `B25Bean.isSupportHeadsetState` 等，布局一致，可用 `D8Bean` 字段名交叉核对）。
  **`payload.length` 每满足一个长度门槛才解析该字节**，短包必须按可用字节数截断使用。

| 字节 | 位 | 含义（字段名以 `DeviceFunctionQueryResponse` 为准） |
|---|---|---|
| `[0]` | bit7 | `isTws` |
| | bit6 | `isPeer` |
| | bit5 | `isRChannel` |
| | bit0-3 | `ncGroupIndex`；`isSupportNc = ncGroupIndex > 0`（v2 且 TWS 时额外要求 `ncGroupIndex>0 && !isTws`） |
| `[1]` | 整字节 | `batteryLevel` → `BatteryDisplayType`；`isSupportShowBattery = (ExactLevel 或 LevelHidden)` |
| `[2]` | bit0 | `isSupportGetBluetoothName` |
| `[3]` | 整字节 | `bluetoothRenameType` |
| `[4]` | bit0 / bit1 | `isSupportGetBluetoothMac` / `isSupportGetCMEI` |
| `[5]` | bit0 | `isSupportGetDeviceVersion` |
| `[6]` | bit0 | `isSupportDisconnectA2dp` |
| `[7]` | bit0 | `isSupportRepair` |
| `[8]` | bit0 | `isSupportAutoShutdownWithoutAudioInput` |
| `[9]` | 整字节 | `timerShutdownGroupIndex`；`isSupportTimerShutdown = >0` |
| `[10]` | bit0 | `isSupportShutdown`（软关机） |
| `[11]` | bit0 | `isSupportShowManual` |
| `[12]` | bit0..7 | `isSupportAndroidSppOta` / `AndroidBleOta` / `IosMfiOta` / `IosBleOta` / `ShareMe` / `TapReset` / `StepCount` / `VoiceCtrlSwitch` |
| `[13]` | 整字节 | `eqGroupIndex`（EQ 档位表组号，**与 ANC 组号不同源**） |
| `[14]` | 整字节 | `skin`（皮肤/主题编号） |
| `[15]` | bit0..3, bit7 | `isSupportOnShake` / `OffShake` / `CallShake` / `WxShake` / `isSupportShake` |
| `[16]` | 整字节 | `tap`（触控方案组号） |
| `[17]` | bit0..7 | `isSupportLedSettings` / `BeepSwitchSettings` / `InEarDetectionSettings` / `TapSensitiveSettings` / `BeepVolumeSettings` / `DeviceResetSettings` / `Scene` / `ShowBoxBattery` |
| `[18]` | bit0..7 | `isSupportWearingFitDetection` / `LHDC` / `LDAC` / `EarmuffsSwitch` / `AntiWindNoiseSettings` / `DeviceAirLeakDetection` / `ClearPairingRecord` / `LightColorSettings` |
| `[19]` | bit0..7 | `isSupportInputSourceSettings` / `VolumeSettings` / `SnapdragonSound` / `AmbientLightTimerOffSettings` / `isSupportMusicInfoCtrl`（**取反**：`((b>>4)&1)!=1`） / `PressSensation` / `TouchSensation` / `AmbientLight` |
| `[20]` | — | 自 `[20]` 起继续按 bit 展开（`[20]` 之后每个字节一组，文件共解析到 20 号字节后的多组能力位；逐位含义见该构造器后续分支） |

- 更高字节里的关键位（`D8Bean` 字段名可搜）：`B25Bean.isSupportHeadsetState`（有线检测 0xC0 是否可用）、`B29Bean.isSupportF2PowerQuery`（电量走 0xD0 还是 0xF2）、`isSupportHiResWired/HiResWireless`、`isSupportHDAudioCodec`、`isSupportGameMode`、`isSupportLDAC/LHDC/LHDC192`。
- 证据：`DeviceFunctionQueryResponse` 构造器 L151-…；`CommandManager.getSupportFunctionCommand()` L367-368；`D8Bean.java`（旧架构同名能力字段）。
- 注：`[0]` 的 `ncGroupIndex` 是**这份档案里唯一能确定 ANC 组号的来源**，新 App 连上后第一条该发的就是 `0xD8`。

---

## 5. 播放 / 音效 / 编码

### 5.1 游戏（低延迟）/ 场景模式
| op | 方法 | 载荷 |
|---|---|---|
| 0x08(8) `game_state_query` | `queryGameState` L700-706 | `[]`；若能力位 `D8[30] bit7`（`isSceneModeNeedPhoneDolby`）为真，则为 `[isDolbyAudioSupported]` |
| 0x09(9) `game_state_set` | `setSceneModeState(rr, menu, desc)` L728-734 | `[rr]`，`menu != null` 时追加 `[menu]` |
| 0x09(9) | `setSceneModeStateWithMenus(rr, byte[] menus, desc)` L744-751 | `[rr] + menus[]`（多菜单机型） |

**回包字节序（2026-10-27 真机 + 源码双向核对，不要写反）**：

| 回包 | 布局 | 依据 |
|---|---|---|
| `0x08` 查询 | `[sceneIndex, (groupIndex?), (menu?)]`；**简单开关机型只有 1 字节 `[sceneIndex]`**，组号缺省 0 | `lib_base/parser/CommandParser.java:452-461`（`0x08` 返回 `payload[0]/[1]`）；`ComEqViewModel.java:47-57` 与 `CommandParserHelper.java:15890-15901` 都把 `payload[0]` 当当前生效场景；`HomeGameModeProvider.java:84-101`（组 0 时 `scene==1` 为开） |
| `0x09` 设置 | `[sceneIndex]`（只有一个字节） | 同上 `parseGameState`：`0x09` 只取 `payload[0]` |

- **本机 W820NB 双金标实测**（MAC `CC:14:BC:1E:96:0E`）：
  - 查询：`AA 01 08 20 CC` → `BB 02 08 00 20 DE`（payload `[0x00]`，游戏模式关闭）；
  - 开：`AA 02 09 01 20 CF` → `BB 02 09 01 20 E0`；重连后查询读到 `[0x01]`（已开）；
  - 关：`AA 02 09 00 20 CE` → `BB 02 09 00 20 DF`；查询回到 `[0x00]`。
  - 切换游戏模式会让耳机短暂重配链路，紧接着的 1–2 条命令可能无回包；应用侧必须把「无回包」与「写失败」分开处理，并允许自动重连。
- 能力位：`D8[17] bit6`。lib SDK 的 `DeviceFunctionQueryResponse` 命名为 `isSupportScene`，
  `product_connect` 的 `D8Bean.B17Bean` 命名为 `isSupportGameMode` —— **是同一个位**。
  本机真机该位为 **1**（旧实现按「[20] 之后未取证」写死 false，是错的）。
- `ECCommand.GameIndex` 只是 `Game00..Game16` 的槽位号（`0..22`），**不含语义**；
  带场景组的机型（`groupIndex > 0`）需要官方产品配置 `SceneModeConfiguration` 的场景表，
  当前仓库未取证，因此只支持组 0 的简单开关，不猜场景档语义。appCode 均为 0。

### 5.2 LDAC / LHDC / HD 音频编解码
| op | 名称 | 方法 | 载荷 |
|---|---|---|---|
| 0x48(72) | `ldac_state_query` | `getLDAC()` L403-404 | `[]` |
| 0x49(73) | `ldac_state_set` | `setLDAC(value, desc)` L407-409 | `[value]` |
| 0x37(55) | `lhdc_state_query` | `getLHDC()` L412-413 | `[]` |
| 0x38(56) | `lhdc_sate_set` | `setLHDC(value, isDpp, desc)` L423-428 | `[value]`；`isDpp=true` 时 `[2, value]` |
| 0x91(145) | `query_hd_audio_codec` | `queryHDAudioCodecMode()` L794-795 | `[]` |
| 0x92(146) | `set_hd_audio_codec` | `setLDACAndLHDCState(index, value, value2, desc)` L805-811 | `[index, value]`，`value2 != null` 时追加 `[value2]` |
| 0x68(104) | `phone_audio_decoding_query` | `queryAudioDecoding()` L379-380 | `[]` → 回包 `[0]`（`parseAudioDecoding` L287-293） |

- 回包：
  - `parseLDAC`（L601-607）：`[0]` = 开关值
  - `parseLHDC`（L609-618）：`payload.length == 2` 取 `[1]`，否则取 `[0]`
  - `parseHDAudioCodec`（L593-599）：`HDAudioCodecBean([0], [1])`——**两个字节分别是「编解码档位」与「采样率/格式」**，具体枚举值未确证（见 §9）
- appCode 全部为 0。
- `ECCommand.HDIndex`（`HD01..HD12` = 1..18）同样是槽位号，非语义。

### 5.3 音频解码 / 采样率显示（用户需求「实时显示采样率」）
- **唯一候选只有 `0x68` 与 `0x91`**：`0x68` 回 1 字节（`parseAudioDecoding`），`0x91` 回 2 字节（`parseHDAudioCodec`）。
- 源码里**没有**"当前 A2DP 采样率 / 44.1k/48k/96k"这样的字段名可搜，协议层只报「解码格式档位」。播放采样率实际由系统 A2DP 链路决定，需要 Windows/Android 侧 A2DP 协商信息（Android `BluetoothA2dp` / Windows `IAudioSessionControl` 或注册表）兜底。
- **未确证**：`0x68`/`0x91` 的字节到「LDAC 990kbps / LHDC 900kbps / 96kHz」的映射表在源码中**未找到常量表**，需真机实测（切换编码后各抓一次回包）。

### 5.4 有线 / USB / 输入源
| op | 名称 | 方法 | 载荷 / 回包 |
|---|---|---|---|
| 0x61(97) | `input_source_query` | `queryInputSource()` L371-372 | `[]` |
| 0x62(98) | `input_source_set` | `setInputSource(index, value, desc)` L270-272 | `[index, value]`（`index` = 输入源组号，`value` = 源下标） |
| 0x65(101) | `usb_device_function_query` | `getUSBSupportFunctionCommand()` L363-364 | `[]`；回包 `CommandParser.parseUSBDeviceInfo` L54 起 |
| 0xC0(192) | `wired_headset_query` | `getHeadsetStateSafe(d8)` L1363-1368 | `[]` → 回包 `[0] == 1` 表示插线；**仅当 `D8.getB25Bean().getIsSupportHeadsetState()` 为真才允许发**，否则该方法返回 `null` |

- 结论：**有线插拔状态可查（0xC0），但控制通道本身没有走 USB**——`0x65` 只是查询 USB 侧支持的功能集合，没有任何「经 USB 发控制帧」的方法。与控制相关的 `usb*` 方法全部是能力查询，实测与 `docs/PROTOCOL_SOURCE_8.5.3.md` 的「有线仍走 BLE」一致。

### 5.5 风噪
| op | 方法 | 载荷 / 回包 |
|---|---|---|
| 0x5C(92) | `getWindNoise()` L355-356 | `[]` |
| 0x5D(93) | `setWindNoise(value)` L359-360 | `[value]`（0/1 开关） |

- 回包：`parseWindNoise`（L572-575）→ `payload[0] == 1`。

---

## 6. 触控 / 入耳 / 双设备

### 6.1 触控映射 `tap_query` 0xF0(240) / `tap_set` 0xF1(241)
- 查询：`getControlSettingCommand(combineIndex)` L383-384 → 载荷 `[combineIndex]`（组合键组号；为空组传 0）
- 设置：`setControlSettingCommand(combineIndex, byte[] parentValues, childValue, desc)` L394-401
  - `childValue != null` → `[combineIndex] + parentValues[] + [childValue]`
  - 否则 → `[combineIndex] + parentValues[]`
- 回包：`parseControlSetting`（L582-591）→ `[0]=combineIndex`、`[1]=value`、`[2]=childValue`（可缺，`getOrNull`）
- appCode：查询 0、设置 0（第 4 实参仍为 0，第 3 实参是埋点串）。
- 证据：`CommandManager` L383-401；`CommandParser.parseControlSetting` L582-591。

### 6.2 触控灵敏度 `tap_sensitivity_query` 0xFD(253) / `tap_sensitivity_set` 0xFE(254)
- 查询：`getTapSetting()` L275-276 → `[]`
- 设置：`setTapSetting(Integer index, int value, Integer byteSport, desc)` L289-295
  - `index != null` → `[index, value]`；`byteSport != null` → `[index, value, byteSport]`
  - `index == null` → `[value]`（老机型无组号）
- appCode=0。

### 6.3 入耳检测 `in_ear_detection_state_query` 0xFB(251) / `_set` 0xFC(252)
- 查询：`getWearDetection()` L298-299 → `[]`
- 设置：`setWearDetection(index, value, desc)` L302-304 → `[index, value]`（`index` = 检测项组号，`value` = 0/1）

### 6.4 双设备（一拖二）`one_to_two_query` 0x7C(124) / `_set` 0x7D(125)
- 查询：`getDoubleDevice()` L596-597 → `[]`
- 设置：`setDoubleDevice(Integer index, int value)` L600-606 → `[value]`；`index != null` 时 `[index, value]`

### 6.5 免摘对话（辅助）
- `smart_no_take_off_get` 0xE9(233) 查询 `[]`（`getSmartNoTakeOff`，与 `parseSmartNoTakeOff` L746 配对）
- `smart_no_take_off_set` 0xEA(234) 设置 → `[index, swValue, sensitiveValue]`（`setSmartNoTakeOff` L257-259）

---

## 7. 电源 / 定时

### 7.1 定时关机 `time_off_*`（用户需求「定时关机」）
| op | 名称 | 方法 | 载荷 / 回包 |
|---|---|---|---|
| 0xD1(209) | `time_off_set` | `setTimedShutdown(value)` L554-555 | `[ (value>>8)&0xFF, value&0xFF ]` —— **2 字节大端**，单位未确证（见 §9） |
| 0xD2(210) | `time_off_cancel` | `closeTimedShutdown()` L562-563 | `[]` |
| 0xD3(211) | `time_off_query` | `getTimedShutdown()` L546-547 | `[]` → 回包 `byteBE2Int([0],[1])`，`length<=1` 返回 0（`parseTimedShutdown` L708-717） |

- 能力位：`D8[9]` = `timerShutdownGroupIndex > 0` 才支持（§4）。appCode 全 0。

### 7.2 无音频输入自动关机 `auto_shutdown_without_audio_*`
| op | 名称 | 方法 | 载荷 |
|---|---|---|---|
| 0xD7(215) | `_query` | `getAutoShutdownNoInput()` L332-333 | `[]` |
| 0xD6(214) | `_set` | `setAutoShutdownNoInput(value, Integer boxFlag)` L343-344 | `[value]`；`boxFlag != null` → `[boxFlag, value]` |

- 回包：`parseAutoShutdownNoInput`（L719-722）→ `payload[0] == 1`。能力位 `D8[8] bit0`。

### 7.3 省电模式 `saving_mode_query` 0xB1(177) / `saving_mode_set` 0xB2(178)
- 查询：`getSavingModleState()` L550-551 → `[]`
- 设置：`CommandIndex.saving_mode_set`（178，`CommandManager` 无独立包装方法，调用方直接构造 `[value]`）
- **未确证**：`0xB2` 的载荷形态在 `CommandManager` 里没有封装方法，需到调用方（`edifierconnect\page\...`）确认是 `[value]` 还是 `[index, value]`。

### 7.4 软关机 `shutdown` 0xCE(206)
- 发送：`setShutDown()` L542-543 → 载荷 `[]`，appCode=0。
- 无回包字段解析，成功后连接会断。能力位 `D8[10] bit0`。

---

## 8. 设备信息（配对弹窗/设备详情用）

| op | 名称 | 方法 | 载荷 | 回包 |
|---|---|---|---|---|
| 0xC6(198) | `version_query` | `getVersionCommand()` L266-267 | `[]` | `lib_base/parser/CommandParser.java:879-903` `parseVersion`：每个字节是一个十进制段，用 `.` 连接（如 `3.0.3`） |
| 0xC8(200) | `mac_query` | `getBleAddressCommand()` L262-263 | `[]` | `parseMac` L99-119 |
| 0xC9(201) | `name_query` | `getDeviceNameCommand()` L221 | `[]` | 整段载荷即 UTF-8 名称（`CommandParser.java:570-576`）；设备可能用 `\0` 补齐，读取端应去掉尾部空字符 |
| 0xCA(202) | `name_set` | `CommandManager.setDeviceNameCommand(nameBytes, isPackage)`（product_connect `:1037-1044`） | 名称的 UTF-8 字节 | `payload[0] == 1` 表示成功（`RenameBleAc.java:185-187`） |
| 0x3A(58) | `cmei_query` | `queryCMEI()` L375-376 | `[]` | — |

**改名能力来自 `0xD8`，不是猜的**：

- `payload[3]` = `BluetoothRenameType`（`bean/enum/BluetoothRenameType.java:9-17`）：

  | 值 | 枚举 | 名称上限（UTF-8 字节） | 需 20 字节分包 | 需重启 |
  |---:|---|---:|:--:|:--:|
  | 0 | Unsupported | 0 | - | - |
  | 1 | Bytes24Package | 24 | 是 | 是 |
  | 2 | Bytes30Package | 30 | 是 | 是 |
  | 3 | Bytes29Package | 29 | 是 | 是 |
  | 4 | Bytes35 | 35 | 否 | 是 |
  | 5 | Bytes30 | 30 | 否 | 是 |
  | 6 | Bytes24NoReboot | 24 | 否 | 否 |

- 需要分包时，官方把**整帧**按 20 字节分多次写入（`BLEManager.sendData2Device` `:1456-1468` 的 `packageSize`、`SPPManager` `:285-329`）。
  本仓库当前只读名称；写入必须在传输层实现分包并经真机验证后才能开放。
- 本机 W820NB 双金标真机：`0xD8[2] bit0=1`（支持名称查询）、`0xD8[3]=2`（Bytes30Package）；
  `0xC9` 回 `EDIFIER W820NB 双金标版`，`0xC6` 回 `3.0.3`（2026-10-27 BLE 实测）。
- 改名有一个真实风险：广播名会变，而连接匹配依赖广播名/产品库特征；在完成「按产品 UUID 匹配 + 分包写入」验证前不要开放改名。

---

## 9. 未确证清单（写 Rust 前必须先真机补验）

1. **W820NB 双金标属于哪个 ANC 组**：需连上后发 `0xD8`，读 `payload[0] & 0x0F`，再查附录 A。这与 EDC-Lite 现用的 `[01/02/03]` 直接相关，**不确认就会发错档**。
2. **v2 帧头 appCode 是否真为 `0`**：构造器原样赋值，但发送路径未追完（§0.1）。
3. **定时关机的单位**：`0xD1` 载荷是 2 字节大端，源码没有单位常量；可能是分钟也可能是秒，需真机设 `0x0001` / `0x003C` 各试一次。
4. **`0x91`/`0x92` 的编解码 + 采样率枚举值**：`HDAudioCodecBean([0],[1])` 的取值含义在源码中无常量表。
   本机 W820NB 的 `0xD8` 只有 21 字节 → `byte22 bit0` 不存在，**不发** `0x91`（实测无回包，且超时曾让链路被误判为死链）。
5. **`0xB2` 省电模式载荷形态**：`CommandManager` 无封装，见 §7.3。
6. **EQ 档位索引 → 名称映射**：`ECCommand.EQIndex` 只是 `EQ01..EQ2B` 槽位号（1..43），没有名字；档位名来自产品配置（`eqGroupIndex` 指定的表），该表位置本轮未定位。EDC-Lite 现有 `0x00=标准 / 0x03=Rock` 来自 mEDIFIER 抓包，**不要当作 Connect 的语义**。
7. **`D8` 第 21 字节之后的能力位**：本机回包只有 21 字节；后续字节按 `DeviceFunctionQueryResponse` / `D8Bean` 的构造器逐段补。2026-10-27 已补到 byte30（见 §5.3.1），byte31 之后仍未有回包证据。
8. **`0x48` 的回包并非永久缺失**：2026-10-27 BLE 实测 W820NB 回 `BB 02 48 01 …`（LDAC 标准音质）；
   旧结论「本机无回包」至少是状态相关的（当时可能刚写完 `0x49` 或链路正在重配）。读取端仍必须容忍超时。
9. **游戏模式的组号**：简单开关机型 `0x08` 只回 1 字节 sceneIndex，组号缺省 0；
   带场景组机型的回包/场景表尚未真机取证（见 §5.1）。
10. **改名写入的 20 字节分包**：协议已取证，但传输层分包尚未实现/验证；当前只做只读名称查询。

---

## 附录 A：ANC 组表（`ProtocolConfigurations.getANC(groupIndex)`，51 组全量）

> 格式 `下标=名称/枚举`。`ancArrayIndex` = 组号（= `D8[0] & 0x0F`），`ancIndex` = 下表下标，`ancProgress` = 「可调增益」类模式才需要的增益字节。

| 组 | 内容 |
|---|---|
| 1 | 1=降噪关/NoiseCancellationOff 2=降噪/NoiseCancellation 3=环境声/AmbientSound |
| 2 | 1=环境声关/AmbientSoundOff 2=环境声/AmbientSound |
| 3 | 1=降噪关 2=降噪 3=可调增益环境声/AdjustableAmbientSound |
| 4 | 1=通透/Transparency 2=关闭/Close |
| 5 | 1=降噪关 2=深度降噪/NoiseCancellationHigh 3=舒适降噪/NoiseCancellationMedium 4=可调增益环境声 |
| 6 | 1=标准/Standard 2=深度降噪 3=舒适降噪 4=可调增益环境声 |
| 7 | 1=降噪关 2=降噪开/NoiseCancellationOn |
| 8 | 1=标准 2=深度降噪 3=舒适降噪 4=环境声 5=可调增益人声增强/AdjustableVoiceEnhancement 6=防风噪/WindReduction |
| 9 | 1=标准 2=降噪 |
| 10 | 1=标准 2=深度降噪 3=舒适降噪 4=环境声 5=防风噪 |
| 11 | 1=标准 2=舒适降噪 |
| 12 | 1=降噪关 2=降噪 3=可调增益环境声 |
| 13 | 1=标准 2=降噪 3=可调增益环境声 4=人声增强/VoiceEnhancement |
| 14 | 1=降噪关 2=可调增益人声增强 3=舒适降噪 4=深度降噪 5=自适应降噪/NoiseCancellationAdaptive |
| 15 | 1=深度降噪模式/NoiseCancellationHighMode 2=舒适降噪模式/…MediumMode 3=可调增益环境声 4=标准模式/StandardMode 5=防风噪模式/WindReductionMode |
| 16 | 1=深度 2=舒适 3=防风噪 4=可调增益环境声 5=降噪关 |
| 17 | 1=自适应降噪 2=可调增益环境声 3=降噪关 |
| 18 | 1=深度 2=舒适 3=可调增益环境声 4=降噪关 |
| 19 | 1=深度 2=舒适 3=轻度/NoiseCancellationLow 4=环境声 5=防风噪 6=降噪关 |
| 20 | 1=深度 2=宽频/NoiseCancellationBroad 3=可调增益环境声 4=降噪关 |
| 21 | 1=舒适降噪 2=可调增益环境声 3=防风噪 |
| 22 | 1=深度 2=宽频 3=防风噪 4=可调增益环境声 5=降噪关 |
| 23 | 1=降噪开 2=可调增益环境声 3=降噪关 |
| 24 | 1=降噪 2=可调增益环境声 3=防风噪 |
| 25 | 1=深度 2=舒适 3=自适应 4=防风噪 5=可调增益环境声 6=降噪关 |
| 26 | 1=深度 2=轻度 3=防风噪 4=可调增益环境声 5=降噪关 |
| 27 | 1=深度 2=舒适 3=宽频 4=防风噪 5=可调增益环境声 6=降噪关 |
| 28 | 1=降噪 2=可调增益环境声 3=降噪关 |
| 29 | 1=自适应 2=深度 3=舒适 4=环境声 5=防风噪 6=降噪关 |
| 31 | 1=深度 2=舒适 3=轻度 4=可调增益环境声 5=防风噪 6=降噪关 |
| 32 | 1=自适应 2=深度 3=舒适 4=环境声 5=防风噪 6=降噪关 |
| 33 | 1=轻降噪/NoiseCancellationLow 2=环境声 |
| 34 | 1=深度 2=舒适 3=防风噪 4=环境声 5=降噪关 |
| 35 | 1=降噪 2=环境声 |
| 36 | 1=自适应降噪 2=降噪 3=环境声 4=防风噪 5=降噪关 |
| 37 | 1=轻降噪 2=降噪关 |
| 38 | 1=降噪 2=降噪关 |
| 39 | 1=自适应降噪 2=降噪关 |
| 40 | 1=降噪开 2=环境声 3=降噪关 |
| 41 | 1=自适应降噪 2=舒适降噪 3=环境声 4=防风噪 5=降噪关 |
| 42 | 1=舒适降噪 2=降噪关 |
| 43 | 1=降噪 2=环境声 3=防风噪 4=降噪关 |
| 44 | 1=深度降噪 2=舒适降噪 3=防风噪 4=环境声 5=降噪关 |
| 45 | 1=深度降噪 2=舒适降噪 3=自适应降噪 4=环境声 5=降噪关 |
| 46 | 1=自适应降噪 2=深度降噪 3=舒适降噪 4=防风噪 5=环境声 6=降噪关 |
| 47 | 1=深度降噪 2=舒适降噪 3=防风噪 4=环境声 5=降噪关 |
| 48 | 1=自适应降噪 2=深度降噪 3=舒适降噪 4=防风噪 5=环境声 6=降噪关 |
| 49 | 1=降噪 2=自适应降噪 3=环境声 4=降噪关 |
| 50 | 1=降噪 2=自适应降噪 3=环境声 4=降噪关 |
| 51 | 1=深度降噪 2=舒适降噪 3=防风噪 4=环境声 5=降噪关 |

（组号 30 在源码 `getANC` 中无分支，命中即返回空表。）

## 附录 B：`AncEnum` 全量枚举（`lib_edifier_device\bean\config\AncEnum.java`）

`0`=降噪 NoiseCancellation，`1`=环境声 AmbientSound，`2`=环境声关 AmbientSoundOff，`3`=深度降噪，`4`=舒适降噪，`5`=标准 Standard，`6`=降噪关 NoiseCancellationOff，`7`=降噪开 NoiseCancellationOn，`8`=人声增强 VoiceEnhancement，`9`=防风噪 WindReduction，`10`=自适应降噪，`11`=轻度降噪，`12`=宽频 NoiseCancellationBroad，`13`=自适应通透 AdaptiveTransparency，`14`=平衡 Balance，`15`=背景声增强 BoostBg，`16`=可调增益环境声 AdjustableAmbientSound，`17`=通透 Transparency，`18`=关闭 Close，`19`=可调增益人声增强 AdjustableVoiceEnhancement，`20`=深度降噪模式，`21`=舒适降噪模式，`22`=标准模式，`23`=防风噪模式，`-1`=Unknown。

> **注意**：`AncEnum` 是**内部语义枚举**（用于配置表与 UI），**不是**发到线上的字节。线上字节是附录 A 的「组内下标」，两者不要混用。
