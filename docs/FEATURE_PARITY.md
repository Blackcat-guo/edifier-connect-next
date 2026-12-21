# 功能对照表 — 官方 EDIFIER Connect 8.5.3 vs EDC-Connect-Next

> 目的：回答「官方 App 有什么 → 我们实现了什么 → 差在哪、为什么」。
> 官方侧证据一律来自反编译源码 `D:\Users\Documents\Object\edifierConnect\_re2\java\sources\com\edifier\`（下文简写为 `<RE>/`），
> 每条都给出 `文件:方法` 或 `文件:行号`，并在文末附录给出**可直接复跑的 grep 命令**。
> 我们的实现证据来自本仓库 `core/`、`app/src-tauri/`、`app/src/`、`app/src-tauri/plugins/android-ble/`。
> **诚实口径**：`已实现·已真机验证` 指有本机 W820NB 双金标（MAC `CC:14:BC:1E:96:0E`）实测记录（出处为 `AGENTS.md`），
> 其余只写了代码/只编译过的，一律标 `已实现·仅编译`。拿不到证据的一律写「未取证」「未确证」，不猜。

---

## 1. 官方 App 一级功能清单

推导路径：首页 = `edifierconnect/page/flower/function/twshome/HomeHeadphonesFragment.java`（`:359 loadHomeData` 一次性拉全部首页数据）；
设置页 = `edifierconnect/page/flower/function/settings/SettingsAc.java`，其条目枚举在 `SettingsKeyConstant.java:9-30`；
协议命令全集 = `lib_edifier_device/config/CommandIndex.java`（Kotlin 编译产物，字段与 getter 成对）。
设备能力门控的基类是 `edifierconnect/page/flower/base/BaseDeviceSDKAc.java:36`（`:82` 处拦截 `DeviceFunctionQueryRequest` 回包，即 `0xD8`）。

| # | 官方一级功能 | 官方实现位置（已 grep 验证） | 判定依据 |
|---|---|---|---|
| 1 | 连接管理（扫描 / 配对 / 断开 / 修复） | `page/porch/ConnectedRecordFragment.java:92`、`page/porch/DiscoveryFragment.java:85`；条目键 `SettingsKeyConstant.java:11`(`FUN_ITEM_BLUETOOTH_DISCONNECT`)、`:14`(`FUN_ITEM_BLUETOOTH_REPAIR`) | 首页两个入口 Fragment + 设置页两个条目 |
| 2 | 降噪（ANC 模式/档位） | `page/flower/function/ancmode/AncConfiguration.java:39` `getAnc(AncQueryResponse)`；弹层 `view/dialog/HomeAncModeDialog.java:54`（`:420 updateData`）；首页查询 `HomeHeadphonesFragment.java:396 queryAncMode` | 查询→组表→弹层三段齐全 |
| 3 | EQ（音效预设） | `page/flower/provider/HomeEqProvider.java:57` 类，`:183` 发 `EqSetRequest`；首页查询 `HomeHeadphonesFragment.java:424 queryEQ` | 有下发点（非只读） |
| 4 | 电量（整机 / TWS 三路） | `page/flower/function/twshome/HomeHeadphonesFragment.java:410 queryBattery`、`:460 queryTwsBattery`；渲染 `BatteryCompatView.java:216 singleHeadphoneBattery`、`:237 twsEarphoneBattery` | 查询 + 两种渲染 |
| 5 | 游戏模式 | `page/flower/provider/HomeGameModeProvider.java:35`；首页查询 `HomeHeadphonesFragment.java:428 queryGameMode` | 首页功能格 + 查询 |
| 6 | 触控映射（含灵敏度） | `page/flower/function/controlsettings/function/TapSensitivityProvider.java:35`；查询 `ControlSettingsFlowerAgainAc.java:408 queryTapSensitivity` | 控制设置页独立分组 |
| 7 | 入耳检测（佩戴检测） | `page/flower/function/controlsettings/function/EarDetectionProvider.java:41`，`:123 onItemClick`；查询入口 `ControlSettingsFlowerAgainAc.java`（Kotlin 元数据 `queryEarDetection`） | 控制设置页独立分组 |
| 8 | 双设备连接（多点） | `lib_edifier_device/config/CommandIndex.java:160` `MultipointConnectionStateSet`（`:158` Query） | **仅协议层取证成功**；UI 归属未取证（`edifierconnect` 内无 `MultipointConnectionState*Request` 引用） |
| 9 | LDAC / LHDC 开关 | `page/common/hdaudiocodec/HDAudioCodecAc.java:62` 类，`:269 getDataAndSend`；设置页入口 `SettingsAc.java:1303` | 独立 Activity，LDAC/LHDC 两套 adapter |
| 10 | 高清编码档 / 采样率 | `CommandIndex.java:122` `HighDefinitionAudioCodecSet`；首页查询 `HomeHeadphonesFragment.java:439 queryHDAudioCodec` | 与 9 同一协议族，首页另有一个查询 |
| 11 | 定时关机（AutoPowerOff） | `SettingsAc.java:1565 queryAutoPowerOff`、`:1764 updateAutoTimeShutdown`；字段 `mTimedIndex`（`:1767` 读 `getB9TimeOff()`） | 查询 + 写回 UI |
| 12 | 提示音（音量/语言/内置音） | `page/flower/function/controlsettings/function/SingleToneProvider.java:23` 类，`:53` 发 `PromptToneVolumeSetRequest`；`SettingsAc.java:1570 queryDevicePromptTone` | 下发点明确 |
| 13 | 固件升级（OTA） | `page/common/ota/OtaActivity.java:62`；设置页入口 `SettingsAc.java:1205`（`:1209` 启动） | 独立 OTA Activity |
| 14 | 设备改名 | `page/common/renameble/RenameBleAc.java:64`；设置页入口 `SettingsAc.java:698` | 独立改名页 |
| 15 | 我的设备（已配对设备列表） | `page/porch/MyDevicesActivity.java:91` | 独立 Activity |
| 16 | 多语言 | `lib_base/utils/LanguageUtil.java:19` 类，`:54 getLang`、`:101 localeLanguage` | 工具类 + 语言标签常量 |
| 17 | 深色模式 | **未取证** | 全树 grep 无 `setDefaultNightMode` / `MODE_NIGHT_FOLLOW_SYSTEM` / `UiModeManager` 命中；仅 `edifierconnect/R.java:865` 有一个 `isLightTheme` 主题属性（资源 ID，无 Java 消费点）。反编译产物不含 `res/`，无法确认是否有 `values-night` |
| 18 | 小组件 / 快捷开关 | `lib_common/app_widget_new/desktop/DesktopWidgetProvider.java:53` 类，`:412 onUpdate` | 标准 `AppWidgetProvider` 子类 |
| 19 | 桌面悬浮窗（系统级 overlay） | **官方无此功能** | 全树 grep `SYSTEM_ALERT_WINDOW` / `TYPE_APPLICATION_OVERLAY` 零命中；唯一命中「float」的是 `page/newskin/device/views/floatwindow/DeviceHomeSessionTimerFloatView.java`，从类名与同目录 `SessionTimerMode.java` 看是**页面内计时浮层**，不是桌面悬浮窗 |
| 20 | 设备能力位查询（功能门控） | `CommandIndex.java:76` `DeviceFunctionQuery`；消费基类 `page/flower/base/BaseDeviceSDKAc.java:36`（`:82` 拦截该回包） | 官方所有功能开关都由这一条回包驱动 |
| 21 | 恢复出厂 / 关机 / 查找耳机 / 排水 / 佩戴指南 等杂项 | `SettingsKeyConstant.java:9-30`（`FUN_ITEM_RESET` `:24`、`FUN_ITEM_SHUTDOWN` `:25`、`FUN_ITEM_FIND_HEADPHONES` `:17`、`FUN_ITEM_DRAINAGE` `:16`、`FUN_ITEM_WEARING_GUIDE` `:30`） | 设置页条目全集（21 个键） |

**结论**：官方一级功能 = 首页功能格（降噪 / EQ / 电量 / 游戏模式 / 场景模式）+ 控制设置页（触控 / 入耳 / 提示音）+ 设置页 21 条目 + 独立页（OTA / 改名 / 高清编码 / 我的设备）+ 桌面小组件。
官方**没有**桌面悬浮窗（第 19 项）。

---

## 2. 我们的状态

状态口径：
- `已实现·已真机验证`：有本机 W820NB 实测记录（`AGENTS.md` §4 / §4.1 / §6）。
- `已实现·仅编译`：代码在、能编译/能跑通单测，但没有真机闭环证据。
- `未实现`：协议构造或 UI 二者缺一，用户点不到。
- `主动不做+原因`：有明确理由（见 §3、§4）。

| 功能 | 官方实现位置 | 我们实现位置 | 状态 |
|---|---|---|---|
| 连接管理（扫描/连接/断开） | `ConnectedRecordFragment.java:92`、`DiscoveryFragment.java:85` | `app/src-tauri/src/commands.rs:147 scan_devices`、`:336 connect_device`、`:489 disconnect_device` | 已实现·已真机验证 |
| 连接状态与快照 | `HomeHeadphonesFragment.java:359 loadHomeData` | `core/src/session.rs:134`（组号自 `0xD8`）、`app/src-tauri/src/commands.rs:502 get_state`、`:529 refresh_state` | 已实现·已真机验证 |
| 降噪 | `AncConfiguration.java:39`、`HomeAncModeDialog.java:54`、`HomeHeadphonesFragment.java:396` | `core/src/commands.rs:117 anc_set`、`app/src-tauri/src/commands.rs:614 set_anc_level`、`app/src/components/MainView.svelte:361` | 已实现·已真机验证（`C1:02 → BB 03 C1 02 06`） |
| EQ 音效预设 | `HomeEqProvider.java:57`（`:183 setEQ`）、`HomeHeadphonesFragment.java:424` | `core/src/commands.rs:130 eq_set`、`app/src-tauri/src/commands.rs:628 set_eq_level`、`MainView.svelte:388` | 已实现·已真机验证 |
| 电量 | `HomeHeadphonesFragment.java:410`、`BatteryCompatView.java:216` | `core/src/commands.rs:52 battery_query`、`:273 parse_battery_percent`、`commands.rs:502 get_state`、`MainView.svelte:342` | 已实现·已真机验证（5 s 轮询） |
| 游戏模式 | `HomeGameModeProvider.java:35`、`HomeHeadphonesFragment.java:428` | `core/src/session.rs` 的 `capability_queries`/`GameState`；`app/src-tauri/src/commands.rs::set_game_mode`；`MainView.svelte#chk-game-mode` | **已实现·已真机验证**（2026-10-27）：`0xD8[17] bit6=1`；`0x08` 回 `BB 02 08 00`，`0x09` 开/关回 `BB 02 09 01/00`；CDP 脚本 `scripts/cdp-game-info.mjs` 13/13，通过 UI 点击完成开→关 |
| 触控映射 | `TapSensitivityProvider.java:35`、`ControlSettingsFlowerAgainAc.java:408` | `core/src/commands.rs:93 tap_query` / `:165 tap_set` | **未实现**：两个构造器全仓无调用点，无 IPC |
| 入耳检测 | `EarDetectionProvider.java:41` | `core/src/commands.rs in_ear_query` / `in_ear_set`；`commands.rs::set_in_ear`；`MainView.svelte` | 已实现·仅编译（本机 `0xD8[17] bit2=false`，已按能力位门控并给出原因；支持侧真机未验） |
| 双设备连接 | `CommandIndex.java:160`；`D8Bean.B20Bean.isSupportOnDragTwo` | `core/src/commands.rs one_to_two_query` / `one_to_two_set`；`commands.rs::set_one_to_two`；`MainView.svelte` | 已实现·仅编译（能力位 `0xD8[20] bit7` 已定位；本机 W820NB 为 **false**，UI 已标注不支持且不再发帧；支持侧真机未验） |
| LDAC 档位 | `HDAudioCodecAc.java:62`、`SettingsAc.java:1303` | `core/src/commands.rs:527 ldac_query` / `:532 ldac_set`、`commands.rs:551 set_ldac_mode`、`MainView.svelte:614` | 已实现·已真机验证（写 0 → 读回关闭；写 2 → 读回最高音质；跨重连恢复） |
| LHDC / 高清编码档 | `HDAudioCodecAc.java:269`、`CommandIndex.java:122` | `core/src/commands.rs hd_codec_query` / `hd_codec_set`、`commands.rs::set_hd_level` | 已实现·仅编译（本机 `lhdc=false`；**`0x91` 按 `D8[22] bit0` 门控，W820NB 没有该位、已不再发送**；`0x48` 2026-10-27 BLE 实测有回包「标准音质」） |
| 采样率 | `HomeHeadphonesFragment.java:439` | `app/src-tauri/src/commands.rs:224 get_codec_status`、`app/src-tauri/src/audio.rs:124 wired_usb` / `:167 current`、`MainView.svelte:546` | 已实现·已真机验证（取系统 A2DP/USB 端点，非协议值） |
| 定时关机 | `SettingsAc.java:1565`、`:1764` | `core/src/commands.rs:146 time_off_set` / `:154 time_off_cancel`、`commands.rs:638 set_time_off`、`:648 cancel_time_off`、`MainView.svelte:470` | 已实现·已真机验证（按能力位 `timer_shutdown` 门控；**单位未确证**） |
| 客户端倒计时关机 | 官方无对应（官方用设备侧 AutoPowerOff） | `app/src-tauri/src/timer.rs:26`、`commands.rs:878 set_countdown`、`:891 cancel_countdown`、`core/src/commands.rs:159 shutdown` | 已实现·仅编译（界面点击验收未做） |
| 提示音音量 | `SingleToneProvider.java:23`（`:53`）、`SettingsAc.java:1570` | **无**（`core/`、`app/src-tauri/` 内 grep `prompt` 零命中） | **未实现** |
| 固件升级（耳机 OTA） | `OtaActivity.java:62`、`SettingsAc.java:1205` | **无耳机 OTA**。`commands.rs:915 check_update` / `:927 install_update` 是**本应用自更新**，不是耳机固件 | **未实现**（性质不同，别混算） |
| 设备名 / 改名 | `RenameBleAc.java:64`、`SettingsAc.java:698` | 名称查询：`core/src/commands.rs name_query` → `Session.device_name` → `StateDto.deviceName` → `MainView`「设备信息」；固件版本同样接入（`0xC6`） | **只读已实现·已真机验证**（2026-10-27：名称 `EDIFIER W820NB 双金标版`、固件 `3.0.3`）。**改名写入未实现**：`0xCA` 载荷/回包已取证，但 W820NB 的类型是 `Bytes30Package`，要求整帧按 20 字节分包；传输层分包未实现/未验证，且改名会改广播名，不能盲发 |
| 我的设备 | `MyDevicesActivity.java:91` | `commands.rs:753 list_known_devices`、`:761 forget_device`、`MainView.svelte:265` | 已实现·已真机验证（CDP 验证） |
| 支持型号库 | `product_connect/product/ProductConstant.java:9+`（型号→GATT UUID 表） | `core/src/product.rs`、`data/products.8.5.3.json`（345 型号）、`commands.rs:786 list_supported_models` | 已实现·已真机验证（W820NB id=187） |
| 能力位门控 | `CommandIndex.java:76`、`BaseDeviceSDKAc.java:82` | `core/src/commands.rs:219 Capabilities::parse`、`:245 supports_anc`、`core/src/session.rs:137` | 已实现·已真机验证（`0xD8` 21 字节解读） |
| 多语言 | `LanguageUtil.java:19`（`:54 getLang`） | **无**（`app/src` 内 grep `i18n`/`locale` 零命中，文案全为中文硬编码） | **未实现** |
| 深色模式 | **未取证** | **无**（`app/src/app.css:5` 只有一套 `:root` 令牌） | **未实现**（官方侧是否有也未知，见 §3 优先级） |
| 桌面悬浮窗 | **官方无此功能** | `commands.rs::toggle_floating`、`app/src/components/FloatingView.svelte`（电量/ANC/EQ/采样率 + 媒体控制） | 已实现·已真机验证（比官方多做的项） |
| 系统媒体信息/控制（SMTC） | **官方无此功能** | `app/src-tauri/src/media.rs`、`get_media_info` / `media_control`、`MainView.svelte`「正在播放」、`FloatingView.svelte` 媒体行 | 已实现·本机验证（2026-10-27：PowerShell WinRT MediaPlayer 播放/暂停正路径 + UI 6/6）；真实播放器元数据未验；Android 不提供 |
| 小组件 / 快捷开关 | `DesktopWidgetProvider.java:53`（`:412 onUpdate`） | Windows：`app/src-tauri/src/tray.rs:40 build`、`:121 refresh`；Android：`plugins/android-ble/android/src/main/java/com/edifier/ble/StatusWidget.kt` + `AncTileService.kt` | Windows 已真机验证 / Android 仅编译（未上真机） |
| Android 常驻通知 | 官方无对应 | `plugins/android-ble/.../StatusNotificationService.kt` + `res/layout/notification_status.xml` | 已实现·仅编译（APK 已构建，`adb devices` 为空） |
| 开机预设 / 启动锁定 | 官方无对应 | `app/src-tauri/src/preset.rs`、`commands.rs:732 get_preset` / `:738 set_preset`、`MainView.svelte:403` | 已实现·已真机验证（LDAC 跨重连恢复） |
| 全局快捷键 | 官方无对应 | `app/src-tauri/src/tray.rs` + `App.svelte`（`Ctrl+Alt+E` 默认） | 已实现·仅编译（自定义组合未点按验证） |
| 本应用自更新 | 官方走应用商店/官网 | `app/src-tauri/src/update.rs`、`commands.rs:852/915/927` | 已实现·仅编译（安全闸门已验，顺利路径未验） |

---

## 3. 差距与优先级

排序依据 = **用户在真机上多久会撞到它**。每项写清「要补什么 / 卡在哪」。

### P0 — 一眼可见的功能缺口（用户第一次用就会找）

1. **游戏模式（低延迟）—— 2026-10-27 已完成**
   - 已补：能力位 `D8[17] bit6` → `Session` 补查 `0x08` → `StateDto.gameOn/gameGroup` → `MainView` 开关 → `set_game_mode` 发 `0x09` → CDP 真机验收。
   - 证据：本机 W820NB `D8[17] bit6=1`；`0x08` 回 1 字节 sceneIndex；`0x09` 开/关回 `01/00`；`scripts/cdp-game-info.mjs` 13/13（含 UI 点击开、关）。
   - 剩余：带场景组的机型（`0x08` 回包 group>0）需要官方 `SceneModeConfiguration` 场景表，当前不提供切换。

2. **触控映射**
   - 要补：把 `core/src/commands.rs:93 tap_query` / `:165 tap_set` 接线到 IPC + 设置页。
   - 卡在哪：协议构造有、**回包布局未经真机验证**（我们从未发出过 `0xF0`）。官方走的是 `Control Settings` 页的分组模型（`TapSensitivityProvider.java:35`），属于「组合键 × 左右耳 × 子动作」的二维表，比单条命令复杂。建议先只做只读展示，能读到再谈写。

3. **提示音音量**
   - 要补：`core` 里加 `prompt_tone_volume_query/set`，IPC 暴露，设置页加滑块。
   - 卡在哪：**协议未取证**——官方用的是 `PromptToneVolumeSetRequest`（`SingleToneProvider.java:53`），我们的 `docs/PROTOCOL_PAYLOADS_8.5.3.md` 尚未覆盖该条。**不要在没取证前凭猜写载荷**。

4. **设备改名**
   - 要补：`core/src/commands.rs:77 name_query` 已有读，缺写；再补 IPC + 输入框。
   - 卡在哪：写命令的操作码与载荷**未取证**（官方走 `RenameBleAc.java:64`，其内部用哪条 `CommandRequest` 尚未定位到）。另有一个真实风险：改名会改广播名，而我们的连接逻辑按 `EDIF` 前缀匹配广播（`AGENTS.md` §4.1），改名后可能连不上自己。

### P1 — 有代码但没闭环（当前是「写了，没验证」）

5. **入耳检测 / 双设备连接：能力位门控 —— 2026-10-27 已补齐**
   - `set_in_ear` 按 `D8[17] bit2` 门控；`set_one_to_two` 按 `D8[20] bit7` 门控；UI 禁用并写明「该机型未声明支持」。
   - 本机 W820NB：`in_ear=false`、`one_to_two=false`，两条「拒绝发帧」分支都已走到；支持侧真机仍未验。

6. **耳机固件 OTA**
   - 要补：整条 OTA 流水线（查询版本 → 拉固件包 → 分片传输 → 校验 → 重启）。
   - 卡在哪：协议**完全未取证**。官方 `OtaActivity.java` 有 834 行，含专门的传输/重连控制（`:553 queryDeviceFunctionAfterOtaReconnectIfNeeded`、`:577 releaseOtaReconnectControl`），说明 OTA 期间链路会断并需要重连编排。这是**本项目最大的一块未落地功能**，也是最危险的一块（刷坏固件不可逆），建议排在最后并单独做风险评审。
   - 注意：`commands.rs:915 check_update` 是**本应用**升级，不能算作耳机 OTA。

7. **Android 侧全部功能（通知 / 磁贴 / 小组件 / 采样率）**
   - 现状：四个 Kotlin 类都在（`StatusNotificationService.kt`、`AncTileService.kt`、`StatusWidget.kt`、`SysAudio.kt`），APK 已构建、dex 已核对。
   - 卡在哪：**缺 Android 真机**（`AGENTS.md` §8 第 7 条：`adb devices` 为空）。不缺代码、不缺权限声明，缺的是一台能插线的手机。

### P2 — 体验补齐

8. **多语言**
   - 要补：抽文案 + i18n 框架。当前 `app/src` 内零 i18n 痕迹，全部中文硬编码。
   - 卡在哪：不缺协议，缺的是工程量。若目标用户只有中文，**可以主动不做**（见 §4）。

9. **深色模式**
   - 要补：`app/src/app.css:5` 的 `:root` 令牌再来一套 `[data-theme="light"]`。
   - 卡在哪：**官方是否有也没有证据**（§1 第 17 项标未取证）。在没有「官方有」的证据前，这一项不应被写成「我们落后于官方」。

10. **游戏模式之外的「场景模式」**
    - 官方有 `HomeSceneModeDialog` / `SceneQueryResponse`（`HomeHeadphonesFragment.java:505 updateView(SceneQueryResponse)`）。我们完全没有。是否值得做取决于该机型是否有场景表——**未确证**。

---

## 4. 不可实现清单

以下不是「我们偷懒」，而是有明确边界。**只引用仓库已记录的结论，不在这里重新下判断。**

1. **Windows 自带蓝牙栈发不出 LDAC**
   - 出处：`AGENTS.md` §5「Windows 侧 LDAC 的硬事实」——「**应用做不到**：让 Windows 自带栈发 LDAC（无公开 API、无系统开关）。不要把 UI 文案写成『已启用 LDAC』。」
   - 影响：我们只能写好耳机侧档位（`commands.rs:551`）+ 如实展示系统侧事实（`MainView.svelte:648`、`:661`），并把第三方驱动路径给用户。
   - 我们的现状符合该约束：文案是「只能说『不矛盾』，不能说『已确认在走 LDAC』」（`MainView.svelte:654`）。

2. **Android 读不到「此刻实际在用哪个编码」**
   - 出处：`AGENTS.md` §5.3「`BluetoothA2dp` 没有公开的 `getCodecStatus()`……任何声称能读到当前编码的实现都是猜的。」
   - 影响：`get_codec_status`（`commands.rs:224`）只返回 `supportedCodecs` / `sampleRates`，并在 `note` 里明说读不到当前编码。

3. **写 LDAC 档位会让耳机重配音频链路 → BLE 立即断开**
   - 出处：`AGENTS.md` §4.1「**写 `0x49`（LDAC 档位）会让耳机重配音频链路 → BLE 立即断开**……现在『任一写失败即判死链 + 每 4 s 自动重连』，实测 +6 s 自愈。」
   - 影响：不是缺陷、是设备行为。不能靠「写失败就重试同一条指令」解决，必须走死链判定 + 冷却重连。这是「任何一次写失败都必须判死链」（§7「踩过的坑」）的直接来源。

4. **耳机 USB-C 口没有控制通道**
   - 出处：`AGENTS.md` §4.1 与 `docs/usb-hid-feasibility.md` 的校准记录——控制通道始终是 BLE，插着 USB 线时依然存在；USB 侧只承担音频（`audio.rs:124 wired_usb` 用来识别「音频走 USB」这一事实，不用来发控制帧）。
   - 注意：**「有线时不能控制」是错的**（`AGENTS.md` §3 明确更正）。所以这条不可实现项是「USB 不能作为控制通道」，不是「有线时不能控制」。

5. **`0x91`（HD 编码档）与 `0x48`（LDAC 查询）在本机没有回包**
   - 出处：`AGENTS.md` §8 第 1 条：「`0x91`……与 `0x48`……**本机没有回包** → UI 的『耳机自报档位』显示『未读到』；不要把它填成推测值。」
   - 影响：我们的「当前 LDAC 档位」只能来自 `0x49` 写的回包或本地缓存，不能声称是设备自报。

6. **`0xD8` 第 20 字节之后的位域未取证**
   - 出处：`AGENTS.md` §8 第 4 条：「`0xD8` 的 `[20]` 之后位域未取证 → 一律 `false`，不谎报能力。」
   - 影响：`core/src/commands.rs:240` 一带的 `false` 默认值是**刻意的**，不是漏写。任何「把未知位当 true 让 UI 更丰富」的改动都是回退。

7. **`0xD1` 定时关机的单位未确证**
   - 出处：`AGENTS.md` §8 第 3 条：「`0xD1` 定时关机的**单位**（分钟/半小时）未确证；当前按分钟。」
   - 影响：`commands.rs:638 set_time_off` 的注释写死了这条；UI 文案不能写「精确到分钟」。

---

## 附录 A：取证与复核方法

官方侧（在 `_re2/java/sources/com/edifier/` 下执行）：

```bash
# 首页批量查询全部功能
grep -n "queryAncMode\|queryBattery\|queryEQ\|queryGameMode\|queryHDAudioCodec\|queryPromptToneVolume" \
  edifierconnect/page/flower/function/twshome/HomeHeadphonesFragment.java

# 设置页条目全集（21 个键，行号 = 声明行）
grep -n "public static final int FUN_" \
  edifierconnect/page/flower/function/settings/SettingsKeyConstant.java

# 官方协议命令全集（Kotlin 编译产物，字段声明带行号）
grep -n "private static final int \(AncQuery\|EqQuery\|BatteryQuery\|LdacStateSet\|LhdcStateSet\|InEarDetectionSet\|MultipointConnectionStateSet\|AutoPowerOffSet\|TapSet\|PromptToneVolumeSet\|HighDefinitionAudioCodecSet\|DeviceFunctionQuery\)" \
  lib_edifier_device/config/CommandIndex.java

# 判定「官方无桌面悬浮窗」：期望 0 命中
grep -rl "SYSTEM_ALERT_WINDOW\|TYPE_APPLICATION_OVERLAY" --include=*.java .
```

我方（在仓库根执行）：

```bash
grep -n "pub fn \|pub async fn " core/src/commands.rs
grep -n "tauri::command\]" -A2 app/src-tauri/src/commands.rs | grep "pub fn\|pub async fn"
grep -n "降噪\|音效预设\|入耳检测\|双设备连接\|解码与采样率" app/src/components/MainView.svelte
```

## 附录 B：本次未取证项汇总

| 项 | 为什么未取证 |
|---|---|
| 官方「双设备连接」的 UI 归属 | `edifierconnect` 内无 `MultipointConnectionState*Request` 引用，只找到协议层（`CommandIndex.java:160`） |
| 官方「深色模式」是否存在 | 反编译产物只有 `sources/`，没有 `res/`，无法确认 `values-night`；Java 侧无夜间模式 API 调用 |
| 「设备改名」用的操作码与载荷 | 只定位到 `RenameBleAc.java:64` 入口，未追到内部 `CommandRequest.*` 调用点 |
| 「提示音音量」的协议载荷 | 只定位到官方调用点（`SingleToneProvider.java:53`），我们的协议文档尚未覆盖 |
| W820NB 双金标是否支持游戏模式 | `0xD8` 解析出 `is_support_game_mode=false`，但没有官方文档/抓包交叉印证 |
| W820NB 是否支持双设备连接 | `0xD8` 中该位未定位 |
| 触控映射（`0xF0`）的回包布局 | 我们从未真机发出过该命令 |
| 官方 OTA 的完整协议 | `OtaActivity.java` 834 行，本轮未展开逆向 |
