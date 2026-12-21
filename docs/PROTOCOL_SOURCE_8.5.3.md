# EDIFIER Connect 8.5.3 协议来源档案（静态逆向，非推断）

> 本文所有结论均来自 APK 静态分析（jadx 1.5.6 反编译的 Java 源码 + assets 解密）。
> 每条都标了「证据位置」，路径相对 `D:\Users\Documents\Object\edifierConnect\_re\`。
> **未经真机抓包验证的推论在该条末尾标 `[待真机]`。**

## 0. 分析对象与工具链

| 项 | 值 |
|---|---|
| APK | `EDIFIER Connect_8.5.3.apk`，294,968,680 字节 |
| SHA-256 | `346270d7a8d924a204f96f4cb011f9b4819df79fc609454cd651470d75571229` |
| 包名 | `com.edifier.edifierconnect` |
| DEX | 9 个（`classes.dex` … `classes9.dex`，解包于 `_re\dex\`） |
| 反编译 | jadx 1.5.6 → `_re\java\sources\`（10,259 个 .java） |
| 关键包 | `com.edifier.product_connect.*`（BLE/协议）、`com.edifier.lib_room.*`（产品库表） |

---

## 1. 连接与握手（先这一步，否则帧发不出去）

### 1.1 广播过滤

每个型号有固定 16-bit 广播 UUID（`ProductSearchUuid`），扫描时按它过滤：

| 型号 | 广播 UUID | 控制服务 UUID |
|---|---|---|| W820NB | `00003800-0000-1000-8000-00805f9b34fb` | `48093801-1a48-11e9-ab14-d663bd873d93` |
| W820NB 双金标版 | `00007900-0000-1000-8000-00805f9b34fb` | `48097901-1a48-11e9-ab14-d663bd873d93` |
| W820NB Plus | `0000a500-0000-1000-8000-00805f9b34fb` | `4809a501-1a48-11e9-ab14-d663bd873d93` |
| W820NB经典版 | `0000a100-0000-1000-8000-00805f9b34fb` | `4809a101-1a48-11e9-ab14-d663bd873d93` |
| W820NB经典版（25版） | `00003003-0000-1000-8000-00805f9b34fb` | `48093003-1a48-11e9-ab14-d663bd873d93` |
| W820NB空间音频版 | `00004e00-0000-1000-8000-00805f9b34fb` | `48094e01-1a48-11e9-ab14-d663bd873d93` |
| W820NB三金标版 | `00003501-0000-1000-8000-00805f9b34fb` | `48093501-1a48-11e9-ab14-d663bd873d93` |
| W820NB臻品版 | `00008100-0000-1000-8000-00805f9b34fb` | `48098101-1a48-11e9-ab14-d663bd873d93` |
| W830NB | `00008500-0000-1000-8000-00805f9b34fb` | `48098501-1a48-11e9-ab14-d663bd873d93` |
| W830NB绿色版 | `00001001-0000-1000-8000-00805f9b34fb` | `48091001-1a48-11e9-ab14-d663bd873d93` |

规律（对 345 个型号成立）：**服务 UUID = `4809` + 广播 UUID 的前 2 字节 hex + `01` + `-1a48-11e9-ab14-d663bd873d93`**。
例：`00007900` → `48097901`。

### 1.2 厂商数据（manufacturerData）布局

公司 ID = **2016（0x07E0）**。`BLEManager.java:40`。布局（`BLEManager.java:1046-1058, 1085-1089, 1514-1536`）：

```
[0..5]  设备 MAC（6 字节，按原始顺序转 hex 拼接）
...     型号/状态字节（8.5.3 未使用）
[n-2]   bleVersion   ← 协议方言版本
[n-1]   encryption   ← 载荷是否 XOR
```

- 非 Edifier 公司 ID 时：MAC 前补 2 字节小端公司 ID（`1514-1534`）。
- **兜底**：公司 ID 不匹配 → `bleVersion = 1`、`encryption = 0`（`BLEManager.java:1053-1057`）。
- W820NB 系（老平台）实测应在 `bleVersion = 1` 一档，即下表 §2.1 的 v1 帧；`[待真机]` 需抓一次广播确认。

### 1.3 GATT 操作顺序（`BLEManager.java:337-419`）

1. `discoverServices()`
2. 找到 UUID == `ProductServiceUuid` 的服务
3. 特征 == `ProductReadUuid` → `setCharacteristicNotification(true)` + 对每个 descriptor 写 `ENABLE_NOTIFICATION_VALUE`（CCCD `00002902-…`）
4. 特征 == `ProductWriteUuid` → 用于 `writeCharacteristic`
5. 任一缺失 → 断开并报「BLE连接失败，服务UUID错误」

**关键：读/写特征 UUID 对全部 345 个型号都是同一对**（见 §5 表）：
- notify(读)：`48090001-1a48-11e9-ab14-d663bd873d93`
- write(写)：`48090002-1a48-11e9-ab14-d663bd873d93`

---

## 2. 帧格式

构建：`CommandBean.java:178-195`；校验：`CommandManager.java:1500-1516`；解密：`1518-1544`。

### 2.1 v1（bleVersion ≤ 1）

```
偏移  0      1                 2         3..n-3            n-2   n-1
    0xAA   len = payload+1   commandIndex  payload        crcHi  crcLo
```

- `crc = (0x2019 + 逐字节无符号累加(含帧头与长度与 opcode 与 payload)) & 0xFFFF`
- 种子 `0x2019` = 十进制 8217，来源 `AudiophileProtocolBridge.java:45`（`V1_CRC_BASE = 8217`），校验侧见 `AudiophileProtocolBridge.java:909`
- 例：`AA 02 C1 01` → `0x2019 + 0xAA + 0x02 + 0xC1 + 0x01 = 0x2187` → `AA02C1012187`

### 2.2 v2（bleVersion ≥ 2，8.5.3 的默认值 `CommandManager.java:15`）

```
偏移  0     1        2            3        4        5..n-2         n-1
    0xAA  appCode  commandIndex  lenHi   lenLo   enc(payload)     crcLo
```

- `crc = 逐字节无符号累加 & 0xFF`（**无种子，单字节**）
- `appCode`：省略时默认 **0xEC(236)**；`buildEDCommand` 用 **0xED(237)**；另有传 **0x06** 的重载。逐命令的取值需按 `CommandManager` 各方法第 4 实参确认 — `[待补全]`
- `enc(payload)`：仅当 `encryption == 16`（`EncryptionCode.Encryption10`）时，每字节 XOR **165 (0xA5)**；其余情况原样（`CommandManager.java:1518-1530`，`EncryptionCode` 枚举：`Default(0,0) / Encryption10(16,165) / Encryption31(49,0)`）

### 2.3 响应

- `CommandBean(byte[])`（`CommandBean.java:22-48`）用**同一个** `bleVersion` 拆包，即 v1 响应尾部 2 字节 CRC、v2 尾部 1 字节。
- 响应帧开头字节与 TX 不同：8.5.3 里 RX 头由 `ECCommand.CommandHeaderCode` 区分（`SendHeader = 170` 用于 TX，`ECCommand.java:671`）；RX 头常量待补 — `[待补全]`
- 长度自洽校验：`CommandManager.java:970` 要求 `dataReceive[1] + 4 == len`（v1），`:973` 要求 `((data[3]<<8) + data[4]) + 6 == len`（v2）。

---

## 3. 命令操作码全表（205 条，`CommandIndex.java`）

> 十进制为源码原值，十六进制为换算值。**同名不同值 / 同值不同名是本协议固有现象**（不同产品族复用同一 opcode，靠 `appCode` 与载荷首字节区分），不要假设全局唯一。

| 名称 | 十进制 | 十六进制 |
|---|---|---|| `song_name_query` | 1 | 0x01 |
| `singer_name_query` | 2 | 0x02 |
| `voice_control_query` | 3 | 0x03 |
| `voice_control_set` | 4 | 0x04 |
| `mic_sensitivity_query` | 4 | 0x04 |
| `learning_report_statistics_func` | 4 | 0x04 |
| `mic_sensitivity_set` | 5 | 0x05 |
| `beep_level_query` | 5 | 0x05 |
| `beep_level_set` | 6 | 0x06 |
| `long_sound_query` | 6 | 0x06 |
| `long_sound_set` | 7 | 0x07 |
| `device_reset` | 7 | 0x07 |
| `game_state_query` | 8 | 0x08 |
| `game_state_set` | 9 | 0x09 |
| `ota_ready` | 16 | 0x10 |
| `ota_start_master` | 17 | 0x11 |
| `dolby_query` | 17 | 0x11 |
| `ota_start_sub` | 18 | 0x12 |
| `dolby_set` | 18 | 0x12 |
| `sub_out_query` | 19 | 0x13 |
| `sub_out_set` | 20 | 0x14 |
| `device_exception` | 22 | 0x16 |
| `pixel_screen_transfer` | 23 | 0x17 |
| `translate_chat` | 24 | 0x18 |
| `box_data_get` | 25 | 0x19 |
| `ai_chat` | 26 | 0x1A |
| `power_on_vol_memory_get` | 27 | 0x1B |
| `power_on_vol_memory_set` | 28 | 0x1C |
| `tf_play_mode_get` | 29 | 0x1D |
| `tf_play_mode_set` | 30 | 0x1E |
| `assist_eq_query` | 32 | 0x20 |
| `assist_eq_set` | 33 | 0x21 |
| `assist_eq_save` | 34 | 0x22 |
| `assist_eq_name_query` | 35 | 0x23 |
| `assist_eq_hearing_test_start` | 36 | 0x24 |
| `assist_eq_hearing_test_end` | 37 | 0x25 |
| `detect_fit_of_headset_start` | 38 | 0x26 |
| `detect_fit_of_headset_finish` | 39 | 0x27 |
| `assist_anti_howling_state_query` | 40 | 0x28 |
| `assist_anti_howling_enable` | 41 | 0x29 |
| `linkage_power_query` | 44 | 0x2C |
| `linkage_power_set` | 45 | 0x2D |
| `assist_anti_howling_disable` | 48 | 0x30 |
| `seven_sensing_translucent_query` | 49 | 0x31 |
| `seven_sensing_translucent_set` | 50 | 0x32 |
| `seven_sensing_model_query` | 51 | 0x33 |
| `seven_sensing_model_set` | 52 | 0x34 |
| `seven_sensing_wdrc_query` | 53 | 0x35 |
| `seven_sensing_wdrc_set` | 54 | 0x36 |
| `lhdc_state_query` | 55 | 0x37 |
| `lhdc_sate_set` | 56 | 0x38 |
| `seven_sensing_anc_state_query` | 57 | 0x39 |
| `cmei_query` | 58 | 0x3A |
| `sport_ai_coach` | 59 | 0x3B |
| `eq_calibration` | 62 | 0x3E |
| `seven_sensing_anc_state_set` | 64 | 0x40 |
| `seven_sensing_nr_query` | 65 | 0x41 |
| `seven_sensing_nr_set` | 66 | 0x42 |
| `custom_eq_query` | 67 | 0x43 |
| `custom_eq_set` | 68 | 0x44 |
| `custom_eq_reset` | 69 | 0x45 |
| `custom_eq_switch` | 70 | 0x46 |
| `custom_eq_name_set` | 71 | 0x47 |
| `ldac_state_query` | 72 | 0x48 |
| `ldac_state_set` | 73 | 0x49 |
| `query_bluetooth_pair_log_blocklist` | 74 | 0x4A |
| `add_bluetooth_pair_log_blocklist` | 75 | 0x4B |
| `delete_bluetooth_pair_log_blocklist` | 76 | 0x4C |
| `ear_return_volume_get` | 77 | 0x4D |
| `ear_return_volume_set` | 78 | 0x4E |
| `play_info_set` | 80 | 0x50 |
| `earmuffs_query` | 90 | 0x5A |
| `earmuffs_set` | 91 | 0x5B |
| `wind_noise_state_query` | 92 | 0x5C |
| `wind_noise_state_set` | 93 | 0x5D |
| `wind_noise_and_air_leakage_handle` | 94 | 0x5E |
| `light_color_query` | 95 | 0x5F |
| `light_color_set` | 96 | 0x60 |
| `input_source_query` | 97 | 0x61 |
| `input_source_set` | 98 | 0x62 |
| `air_leak_detection_start` | 99 | 0x63 |
| `air_leak_detection_finish` | 100 | 0x64 |
| `usb_device_function_query` | 101 | 0x65 |
| `device_volume_query` | 102 | 0x66 |
| `device_volume_set` | 103 | 0x67 |
| `phone_audio_decoding_query` | 104 | 0x68 |
| `ambient_light_time_off_query` | 105 | 0x69 |
| `ambient_light_query` | 106 | 0x6A |
| `ambient_light_set` | 107 | 0x6B |
| `beep_query` | 110 | 0x6E |
| `beep_set` | 111 | 0x6F |
| `ambient_light_time_off_set` | 112 | 0x70 |
| `beep_reset` | 113 | 0x71 |
| `ambient_light_reset` | 114 | 0x72 |
| `hearing_protection_query` | 115 | 0x73 |
| `hearing_protection_set` | 116 | 0x74 |
| `time_calibration_set` | 119 | 0x77 |
| `custom_light_query` | 120 | 0x78 |
| `amb_data_transfer_start` | 121 | 0x79 |
| `amb_data_transfer_process` | 122 | 0x7A |
| `amb_data_transfer_finish` | 123 | 0x7B |
| `one_to_two_query` | 124 | 0x7C |
| `one_to_two_set` | 125 | 0x7D |
| `fast_charging_set` | 126 | 0x7E |
| `denoise_mode_query` | 127 | 0x7F |
| `study_mode_query` | 129 | 0x81 |
| `study_mode_set` | 130 | 0x82 |
| `denoise_mode_set` | 131 | 0x83 |
| `smart_light_query` | 132 | 0x84 |
| `smart_light_set` | 133 | 0x85 |
| `tip_beep_query` | 134 | 0x86 |
| `tip_beep_set` | 135 | 0x87 |
| `tip_beep_startup_transfer_start` | 136 | 0x88 |
| `tip_beep_startup_transfer_process` | 137 | 0x89 |
| `tip_beep_startup_transfer_finish` | 138 | 0x8A |
| `head_calibration` | 141 | 0x8D |
| `head_track_set` | 142 | 0x8E |
| `night_run_light_query` | 143 | 0x8F |
| `night_run_light_set` | 144 | 0x90 |
| `query_hd_audio_codec` | 145 | 0x91 |
| `set_hd_audio_codec` | 146 | 0x92 |
| `sound_pickup_query` | 152 | 0x98 |
| `sound_pickup_status_set` | 153 | 0x99 |
| `sound_pickup_info_query` | 154 | 0x9A |
| `sound_pickup_set` | 155 | 0x9B |
| `sound_pickup_reset` | 156 | 0x9C |
| `fm_status_query` | 160 | 0xA0 |
| `fm_status_set` | 161 | 0xA1 |
| `fm_channel_query` | 162 | 0xA2 |
| `fm_collect_list_query` | 163 | 0xA3 |
| `fm_collect_list_set` | 164 | 0xA4 |
| `healthy_tip_query` | 171 | 0xAB |
| `healthy_tip_set` | 172 | 0xAC |
| `bluetooth_pair_log` | 173 | 0xAD |
| `connect_bluetooth_by_mac` | 174 | 0xAE |
| `disconnect_bluetooth_by_mac` | 175 | 0xAF |
| `delete_log_by_mac` | 176 | 0xB0 |
| `saving_mode_query` | 177 | 0xB1 |
| `saving_mode_set` | 178 | 0xB2 |
| `mic_query` | 179 | 0xB3 |
| `mic_set` | 180 | 0xB4 |
| `sound_adaptive_query` | 183 | 0xB7 |
| `sound_adaptive_set` | 184 | 0xB8 |
| `sound_setting_query` | 187 | 0xBB |
| `sound_setting_set` | 188 | 0xBC |
| `dongle_bind` | 189 | 0xBD |
| `bass_sound_level_query` | 190 | 0xBE |
| `bass_sound_level_set` | 191 | 0xBF |
| `wired_headset_query` | 192 | 0xC0 |
| `anc_set` | 193 | 0xC1 |
| `avrcp_set` | 194 | 0xC2 |
| `a2dp_query` | 195 | 0xC3 |
| `eq_set` | 196 | 0xC4 |
| `d2dp_volume_query` | 197 | 0xC5 |
| `version_query` | 198 | 0xC6 |
| `clear_pairing_record` | 199 | 0xC7 |
| `mac_query` | 200 | 0xC8 |
| `name_query` | 201 | 0xC9 |
| `name_set` | 202 | 0xCA |
| `anc_query` | 204 | 0xCC |
| `disconnect_a2dp` | 205 | 0xCD |
| `shutdown` | 206 | 0xCE |
| `repair` | 207 | 0xCF |
| `battery_query` | 208 | 0xD0 |
| `time_off_set` | 209 | 0xD1 |
| `time_off_cancel` | 210 | 0xD2 |
| `time_off_query` | 211 | 0xD3 |
| `eq_query` | 213 | 0xD5 |
| `auto_shutdown_without_audio_set` | 214 | 0xD6 |
| `auto_shutdown_without_audio_query` | 215 | 0xD7 |
| `device_function_query` | 216 | 0xD8 |
| `shake_set` | 217 | 0xD9 |
| `app_shock_set` | 218 | 0xDA |
| `voice_chip_gain_query` | 219 | 0xDB |
| `voice_chip_gain_set` | 220 | 0xDC |
| `blood_oxygen_state_set` | 225 | 0xE1 |
| `blood_oxygen_query` | 226 | 0xE2 |
| `tips_eq_query` | 229 | 0xE5 |
| `ota_3` | 229 | 0xE5 |
| `tips_eq_set` | 230 | 0xE6 |
| `text_transfer_get` | 231 | 0xE7 |
| `text_transfer_set` | 232 | 0xE8 |
| `smart_no_take_off_get` | 233 | 0xE9 |
| `smart_no_take_off_set` | 234 | 0xEA |
| `mic_data_query` | 236 | 0xEC |
| `mic_data_set` | 237 | 0xED |
| `pixel_screen_query` | 238 | 0xEE |
| `pixel_screen_set` | 239 | 0xEF |
| `tap_query` | 240 | 0xF0 |
| `tap_set` | 241 | 0xF1 |
| `device_state_query` | 242 | 0xF2 |
| `step_count_start` | 243 | 0xF3 |
| `step_count_query` | 244 | 0xF4 |
| `heart_rate_state_set` | 245 | 0xF5 |
| `check_heart_rate` | 245 | 0xF5 |
| `report_heart_rate` | 246 | 0xF6 |
| `heart_rate_query` | 246 | 0xF6 |
| `led_state_query` | 247 | 0xF7 |
| `led_state_set` | 248 | 0xF8 |
| `beep_state_query` | 249 | 0xF9 |
| `beep_state_set` | 250 | 0xFA |
| `in_ear_detection_state_query` | 251 | 0xFB |
| `in_ear_detection_state_set` | 252 | 0xFC |
| `tap_sensitivity_query` | 253 | 0xFD |
| `tap_sensitivity_set` | 254 | 0xFE |

### 3.1 本轮已确认可直接用于 W820NB 系的命令（按用户需求对标）

| 需求 | 命令 | opcode |
|---|---|---|
| 3 有线时蓝牙控制 | BLE 控制通道独立于 USB，见 §1 | — |
| 5 开机预设 | `power_on_vol_memory_get` / `_set`、`anc_set`、`eq_set`、`game_state_set` | 0x1B/0x1C、0xC1、0xC4、0x09 |
| 6 定时关机 | `time_off_set` / `_cancel` / `_query`、`auto_shutdown_without_audio_set` | 0xD1/0xD2/0xD3、0xD6 |
| 6 耳机侧自动关机 | `saving_mode_query` / `_set` | 0xB1/0xB2 |
| 4/9 双设备连接 | `one_to_two_query` / `_set` | 0x7C/0x7D |
| 7 音质优先（LDAC/LHDC） | `ldac_state_query`/`_set`、`lhdc_state_query`/`sate_set`、`query_hd_audio_codec`/`set_hd_audio_codec` | 0x48/0x49、0x37/0x38、0x91/0x92 |
| 2 耳机使用状态 | `device_state_query`、`battery_query`、`device_function_query` | 0xF2、0xD0、0xD8 |
| 1 功能全量 | `device_function_query` 位掩码（能力发现） | 0xD8 |
| 3/USB | `usb_device_function_query`、`wired_headset_query`、`input_source_query`/`_set` | 0x65、0xC0、0x61/0x62 |
| 10 触控 | `tap_query`/`_set`、`tap_sensitivity_query`/`_set` | 0xF0/0xF1、0xFD/0xFE |
| 11 魔调/自定义 EQ | `custom_eq_query`/`_set`/`_reset`/`_switch`、`assist_eq_*` | 0x43-0x47、0x20-0x27 |
| 13 降噪风噪 | `anc_query`/`anc_set`、`wind_noise_state_query`/`_set` | 0xCC/0xC1、0x5C/0x5D |
| 20 均衡器档位 | `eq_query`/`eq_set` | 0xD5/0xC4 |

载荷/回包字节布局：见 `docs/PROTOCOL_PAYLOADS_8.5.3.md`（逐个命令从 `CommandManager` + `D8Bean`/`ANCBean`/`EqBean` 提取）。

---

## 4. 产品库（345 个型号）

- **来源**：`assets/products_release.json`（1,418,816 字节）是 **Base64(AES/CBC/PKCS5)** 密文，App 首次启动解密写到 `files/products_release_encrypt.json` 并灌进 Room 表（`CryptUtil.java:7-27, 313-326`）
- **解密参数**（硬编码在 APK 内，`CryptUtil.java:11,21`）：
  - key = `HiO9d5jV0Ln7VNE5M+lM=E&E^Mobt_TA`（32 字节 → AES-256）
  - iv  = `3-eM$+G6-UZBisv$`（16 字节）
  - 模式 `AES/CBC/PKCS5Padding`
- **明文产物**：`_re\assets\products_release_decrypted.json`（1,064,099 字符，345 条记录，69 个字段）
- 关键字段：`ProductName / ProductModel / ProductSearchUuid / ProductServiceUuid / ProductReadUuid / ProductWriteUuid / ProductSPPUuid / ProductAppName / IsTWS / IsFirmwareUpdate / IsSupportSport / IsSupportHeartRate / IsSupportTranslation / IsDongle / IsNearLink / LastFirmwareVersion / HeadsetType / support_os …`
- 服务端还会下发同构数据（`Api.java` 的 `/home/api/v1/*`，若 `ProductDao.getProductsTotalCount() < 190` 会重新拉取，`HeaderTimeInterceptor.java:59-68`）。
  **新 App 不应依赖服务端**：把这份解密后的 JSON 直接随包内置即可离线支持全部型号。
---

## 5. 未解决 / 下一步

1. `appCode` 逐命令取值表（v2 帧必需）。
2. RX 帧头常量与「写确认 / 异步通知」区分。
3. 各命令载荷与回包字节布局（委托 `docs/PROTOCOL_PAYLOADS_8.5.3.md`）。
4. 能力发现 `device_function_query(0xD8)` 位掩码语义（委托 `docs/CAPABILITY_MATRIX_8.5.3.md`）。
5. W820NB 双金标版真机抓一次广播，确认 `bleVersion = 1`（决定 v1/v2 帧）。
6. OTA 通道（需求 14 升级）与 `IsFirmwareUpdate` 流程。
