# 需求验收表 —— 用户 17 条需求 × 实现位置 × 证据强度

> **⚠️ 本文件是 2026-10-24 的只读审计快照，下方状态表不代表当前代码。最新状态以 `AGENTS.md` §12–§13 为准。**
>
> **2026-10-27 更新摘要**（优先级高于下文旧结论）：
> - 需求 15（深色/浅色/跟随系统）与需求 16（右下角型号水印）已于 2026-10-24 实现并运行时验证；下方「未实现」是旧快照。
> - 需求 6：2026-10-27 新增**游戏模式**（`0x08/0x09`，能力位 `D8[17] bit6`）、**设备名**（`0xC9`）、**固件版本**（`0xC6`），并在 W820NB 真机 + UI 上完成 13/13 验收；双设备/入耳开关补齐能力位门控；`0x91` 不再按 LDAC 位误发。覆盖数量仍不是「绝大部分」（`tap`/改名写入/OTA 未落地）。
> - 需求 11 的配对/小组件、需求 10 的通知/磁贴仍缺 Android 真机；需求 17（桌面歌词）仍未实现。
> - 2026-10-27 附带实用功能：Windows 系统媒体信息/播放控制（SMTC，主窗 + 迷你窗）、托盘左键回主窗、托盘切游戏模式。媒体正路径本机验证；真实播放器元数据与托盘原生菜单点按未验。

> 审计对象：`D:\Users\Documents\Object\edifierConnect\edifier-connect-next`（EDIFIER Connect Next，Tauri 2 + Rust core + Svelte 5）
> 审计性质：**只读审计**。本次未修改任何代码或其它文档，只新增本文件。
> 审计时间：2026-10-24。
> 取证手段：`grep`/`glob` 定位 + `read` 带行号确认；`cargo test -p edifier-core -- --list` 与 `cargo test -p edifier-connect-next -- --list`（只列不跑，未改动任何东西）；仓库内既有运行时日志（`bt-stability.log`、`plug-back.log`、`app-err.log`）；`AGENTS.md` 已记录的既有真机事实（按任务要求直接引用、不重新论证）。
> 列口径：需求原文按用户原话逐条照抄，不改写语义；「状态」只在本文件定义的 5 档内取值。

---

## 1. 需求对照表

| # | 需求原文（简写） | 状态 | 实现位置（文件:行 / 命令名） | 证据（测试名 / 日志行 / CLI 输出摘要） | 备注 |
|---|---|---|---|---|---|
| 1 | 逆向获取其中的协议和功能实现 | **已实现·真机验证** | `docs/PROTOCOL_SOURCE_8.5.3.md:1`（帧格式/CRC/appCode/opcode 全表，`:104` 标注 205 条）、`docs/PROTOCOL_PAYLOADS_8.5.3.md`（41 条命令载荷布局）、`docs/CAPABILITY_MATRIX_8.5.3.md`（345 型号 × 0xD8 113 位）、`core/src/opcodes.rs:74`（`DISCONNECT_A2DP = 0xCD; // 205`，文件内 206 个 `pub const`）、`core/src/frame.rs`、`core/src/commands.rs` | 具名用例：`commands::tests::decodes_real_device_caps_frame`、`commands::tests::decodes_real_device_anc_frame`、`commands::tests::decodes_real_device_battery_frame`、`frame::tests::v1_checksum_matches_known_capture`、`frame::tests::v2_layout_and_single_byte_crc`、`frame::tests::v2_xor_applied_only_when_encryption_is_16`；真机交叉：`0xD8` 回包 `nc_group=13 / eq_group=1 / ldac=true / lhdc=false`（`AGENTS.md` §4） | 逆向产物只回溯到 APK 8.5.3 反编译源码（文件名+方法名+行号），不参考其它实现。协议正确性已被真机回包反向确认，故不降级为「仅单测」 |
| 2 | 重新开发一款 windows 应用程序以及安卓版软件 | **部分实现** | Windows：`app/src-tauri/tauri.conf.json:15`（`label: "main"`，960×720）、`app/src/App.svelte`、`app/src-tauri/src/lib.rs`；Android：`app/src-tauri/gen/android/app/build.gradle.kts:20`（`compileSdk = 36`）、`:25`（`minSdk = 24`）、`:26`（`targetSdk = 36`）、`app/src-tauri/gen/android/app/src/main/java/com/edifier/connectnext/MainActivity.kt:8`（`enableEdgeToEdge()`）、`app/src-tauri/build.rs:16`（`-Wl,-z,max-page-size=16384`） | Windows：`app-err.log:1` 实跑日志 `[tray] 已创建托盘图标（菜单：降噪模式 / 音效预设 / 迷你模式 / 显示主窗口 / 退出）`；Android：产物 `app/src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk` 存在 | 卡点不在代码而在硬件：`adb devices` 为空（`AGENTS.md` §8 第 7 条），Android 侧零运行时验收。Windows 侧已真机跑过，但两平台合起来只能算部分 |
| 3 | 要求支持有线连接时一样能实现控制耳机，控制方式可以为蓝牙控制 | **已实现·真机验证** | `winble/src/lib.rs:19`（经典 RFCOMM/自定义 SPP 传输层）、`app/src-tauri/src/ble.rs:1-10`（**先 BLE GATT，失败才回退 SPP**）、`app/src-tauri/src/ble.rs:303`（`0xC8` 自报 MAC 核对身份） | `bt-stability.log`（拔线态）：`conn=Y wired=N batt=95 anc=2 ... fmt=44.1 kHz · 立体声 · 16 bit`，`[t=16s] 写 ANC=1 → null`，`[t=20s] anc=1` 生效，`[summary] 60s 内掉链次数 = 0`；`plug-back.log`（插线态）：`conn=Y wired=Y batt=99`、`fmt=48 kHz · 立体声 · 32 bit`、写 ANC 生效、`[summary] 60s 内掉链次数 = 0` | ⚠ **发现一处 UI 与事实冲突**：`app/src/components/MainView.svelte:550/554-555` 仍写着「插线时会把音频切到 USB 并断开蓝牙，所以此时无法调降噪/音效」，与 `plug-back.log`（`wired=Y` 且 ANC 写入生效、0 掉链）直接矛盾。这是 2026-10-23 之前「USB 无控制通道 ⇒ 有线不可控」旧结论的残留文案，属需求 3 的诚实性缺陷 |
| 4 | 优先适配 W820NB 双金标版，软件的基础功能齐全，正确运行 | **已实现·真机验证** | `core/src/product.rs:171-172`（`const TARGET: &str = "W820NB 双金标版"`）、`core/src/product.rs:142`（`by_model`）、`:123`（`by_advertised_uuid`）、`core/src/product.rs:104`（`ProductDb::builtin`，`include_str!` 内嵌 `data/products.8.5.3.json`） | 具名用例：`product::tests::target_model_has_expected_gatt`、`product::tests::builtin_db_loads_every_record`、`product::tests::manufacturer_id_matches_apk_constant`；真机：`0xD8` 回包 `nc_group=13`、`0xD0` 电量 76/75/78%（`AGENTS.md` §4） | 查不到产品库即报错、不猜 UUID（`AGENTS.md` §6 第 4 行） |
| 5 | 然后适配其它型号，包括 tws 以及头戴式等不同形态的耳机 | **部分实现** | 产品库：`data/products.8.5.3.json`（1,064,099 B，345 型号）、`core/src/product.rs:104`；TWS 形态：`core/src/commands.rs:280-309`（`0xF2` 设备状态，`payload[0] == 4` 判头戴、否则按左右+盒布局）；UI：`app/src/components/MainView.svelte:319-325`（展示 `m.isTws ? " · TWS"`）、`app/src-tauri/src/commands.rs:786`（`list_supported_models`） | 具名用例：`product::tests::builtin_db_loads_every_record`、`product::tests::wired_only_models_have_no_gatt`、`commands::tests::tws_device_state_splits_left_right_box`、`commands::tests::headset_device_state_uses_byte3`、`session::tests::device_state_response_fills_tws_batteries`、`commands::tests::one_to_two_optional_index` | 只有 **W820NB 双金标**一只耳机做过真机；TWS（左右耳 + 充电盒）与其它头戴型号全部只有单测与产品库记录，没有任何一台真机。产品库「有记录」不等于「已适配」，故只能算部分 |
| 6 | 要支持耳机现在已有以及后续新固件的绝大部分功能，尤其是 anc、eq 等 | **部分实现** | ANC：`core/src/commands.rs:109-126`（`0xC1`，载荷随 v1/v2 与组号变化）；EQ：`core/src/commands.rs:129-131`（`0xC4`）；能力位门控：`core/src/commands.rs:192`（`Capabilities`）、`:223-236`（`bit(18,2)=LDAC`、`bit(18,1)=LHDC`、`bit(17,2)=入耳`、`bit(17,3)=触控灵敏度`）、`core/src/session.rs:229-233`（仅当能力位声明才发 `0x91/0x48`）；UI：`app/src/components/MainView.svelte:361-382`（降噪）、`:386-395`（音效） | 已封装的 opcode 实数：`grep -o "op::[A-Z0-9_]*" core/src/*.rs \| sort -u` → **27 条**；`core/src/opcodes.rs` 全表 **205 条**（`AGENTS.md` §1 第 24 行「205 个操作码」）⇒ 覆盖率约 **13%**。具名用例：`commands::tests::capabilities_decode_nc_group_and_flags`、`capabilities_tolerate_short_payload`、`parse_anc_covers_both_layouts`、`anc_set_differs_between_dialects`、`ldac_mode_query_and_set_are_wired`、`unknown_hd_group_is_not_guessed` | ANC/EQ 这两条重点**已实现且有真机**；「绝大部分功能」在数量口径上**没有做到**（27/205）。新固件靠 `0xD8` 能力位动态门控，机制正确但未取证的能力位一律 `false`（`AGENTS.md` §8 第 4 条） |
| 7 | 软件要实现挂件功能，例如桌面悬浮窗 | **已实现·仅编译或单测** | 窗口定义：`app/src-tauri/tauri.conf.json:28-38`（`label: "floating"`，320×150，`transparent: true` + `alwaysOnTop: true` + `decorations: false`，`url: index.html#/floating`）；显隐：`app/src-tauri/src/commands.rs:712`（`toggle_floating`）、`app/src-tauri/src/lib.rs:346`（命令注册）；快捷键：`app/src-tauri/src/lib.rs:41`（`register_floating_shortcut`，默认 `Ctrl+Alt+E`，见 `app/src/App.svelte:24`）；视图：`app/src/components/FloatingView.svelte` | 配置与命令链路可静态确认；`app-err.log:1` 证明托盘装配跑通（同一次装配里注册了浮动窗与快捷键）；**未找到**可见的点击/显隐验收日志 | `AGENTS.md` 自相矛盾：§6 第 8 行称「悬浮窗 + `Ctrl+Alt+E` 已运行验证」，而 §8 第 8 条称「倒计时/悬浮窗的界面点击验收未做」。按更保守的 §8 定级为「仅编译/单测」，不采信 §6 |
| 8 | windows 不需要专门适配蓝牙、wifi 等，使用系统自带的 | **已实现·真机验证** | `winble/src/lib.rs:19-21`（WinRT `windows::Devices::Bluetooth` 系列，经典 RFCOMM 走系统栈）、`:89-97`（`BluetoothLEDevice` / `DeviceInformation` / `TypedEventHandler`，均系统 API）；系统栈身份判定：`app/src-tauri/src/audio.rs:223-224`（读 `DEVPKEY_Device_DriverInfPath`）、`:484`（`ldac_stack`，`service.starts_with("btha2dp")` ⇒ 微软自带 A2DP 栈） | 具名用例：`audio::driver_binding_tests::inbox_stack_is_detected_on_this_machine`（本机实测命中自带栈）、`audio::driver_binding_tests::splits_inf_and_service_from_real_binding`、`audio::ldac_stack_tests::reads_a_plausible_windows_build`、`audio::ldac_stack_tests::stack_reports_build_and_keeps_endpoint_fields_consistent` | 全仓无自研蓝牙驱动、无 Wi-Fi 代码；能力边界也如实暴露——系统栈只支持 SBC/AAC，要 LDAC 必须装第三方 A2DP 驱动（`AGENTS.md` §5），应用不假装能开 |
| 9 | 要能够显示当前的采样率，ldac 的相关设置 | **已实现·真机验证** | 采样率：`app/src-tauri/src/audio.rs:54`（`parse_waveformatex`）、`:107`（`endpoint_active`，只认 `DeviceState == 1`）、`:124`（`wired_usb`）、`:167`（`current`）、`:192`（`find_best`）、`:59`（`describe`）；LDAC：`app/src-tauri/src/commands.rs`（`set_ldac_mode` / `set_hd_level` / `get_ldac_stack`）+ `app/src/lib/api.ts:23/25/79`；UI：`app/src/components/MainView.svelte:546-640`（「解码与采样率」区块）、`app/src/components/FloatingView.svelte:35`（悬浮窗内的采样率行） | `bt-stability.log` 全行 `fmt=44.1 kHz · 立体声 · 16 bit`；`plug-back.log` 全行 `fmt=48 kHz · 立体声 · 32 bit`（同一套代码在两态下取到不同端点，说明确实在读系统端点而非写死）；具名用例：`audio::tests::finds_real_endpoint_on_this_machine`、`audio::tests::parses_real_windows_blobs`、`audio::tests::scores_prefer_mac_then_a2dp`、`audio::wired_tests::only_active_state_counts_as_present`、`audio::wired_tests::usb_interface_is_recognized_as_wired` | LDAC **设置**侧有真机：写 `0x49` 生效、重连后自动恢复（`AGENTS.md` §4）。LDAC **查询**侧无真机：`0x48`/`0x91` 本机无回包，UI 显示「未读到」而不填推测值（`AGENTS.md` §8 第 1 条）——这是刻意的诚实降级，不是缺陷 |
| 10 | 安卓版要在通知栏里加入快捷开关，可以切降噪模式，显示当前采样率，类似官方 app | **已实现·仅编译或单测** | `app/src-tauri/plugins/android-ble/android/src/main/java/com/edifier/ble/StatusNotificationService.kt:26`（`Service`）、`:111-113`（三档 ANC 按钮 PendingIntent）、`:98`（`SysAudio.sampleRateLabel`）、`:157`（`quickWrite(AncFrames.frame(OP_ANC_SET, ...))`）；磁贴补充入口 `AncTileService.kt:15`（`TileService`）、`:23`（`onClick`）；布局 `res/layout/notification_status.xml:12`（标题）、`:35-60`（三个按钮 + 刷新）；采样率 `SysAudio.kt:23`（`maxSampleRate`）、`:39`（`sampleRateLabel`）；启停 `app/src-tauri/src/commands.rs:274`（`set_notification`）；UI 开关 `MainView.svelte:738` | 仅有静态证据：APK 已产出；`AndroidManifest.xml:12-14` 声明 `FOREGROUND_SERVICE` / `FOREGROUND_SERVICE_CONNECTED_DEVICE` / `POST_NOTIFICATIONS`，`:18-27` 声明磁贴服务、`:30-46` 声明通知服务与 widget receiver | 「通知长什么样、点按钮有没有反应」**完全未验**（`AGENTS.md` §8 第 7 条）。另有一处口径问题：显示的是端点**支持上限**而非「此刻正在用的那一档」，Android 公开 API 不给后者（`AGENTS.md` §8 第 9 条） |
| 11 | 安卓版要能实现官方 app 的功能，例如我的设备、支持设备、配对弹窗、小组件等 | **部分实现** | 我的设备：`app/src/components/MainView.svelte:265-291`（列表 + 一键重连/移除/配对按钮）、`app/src/lib/api.ts:101/105`（`list_known_devices` / `forget_device`）、`app/src-tauri/src/settings.rs`（known_devices 持久化）；支持设备：`MainView.svelte:269-270`（`btn-support-models`）、`:303-325`（检索产品库 345 条）、`api.ts:109`；配对：`BleBridge.kt:525`（`fun bond`）、`:561`（`registerReceiver(ACTION_BOND_STATE_CHANGED)`）、`:563`（`remote.createBond()`）、`api.ts:148`（`pairDevice`）；小组件：`StatusWidget.kt:22`（`AppWidgetProvider`）、`res/xml/widget_status_info.xml`、`res/layout/widget_status.xml` | 我的设备/支持设备的**存储与检索**有具名用例：`settings::tests::remember_moves_to_front_and_dedups_by_mac`、`settings::tests::forget_reports_whether_it_removed`、`settings::tests::known_devices_survive_old_settings_files`；配对与小组件**只有代码**（未上真机） | 「配对弹窗」不是自绘 UI，而是**系统配对对话框**：调 `createBond()` 后等广播、超时如实报错（`BleBridge.kt:521` 注释明说「不假装成功」）。若用户期望的是官方 App 那种自绘引导弹窗，则本项与该期望有偏差，需用户裁决 |
| 12 | UI 要类似图 1，可以添加动漫元素，好看就行 | **部分实现** | `app/src/app.css:3`（注释「动漫风格设计令牌：深紫夜空底 + 青/品红霓虹 + 樱花点缀」）、`:5-19`（`--bg-0 #0a0a1a`、`--accent #59f2ff`、`--accent-2 #ff5fc8`、`--sakura #ffb7d5` 等全部令牌）、`:51`（双层扫描线「营造动漫赛璐璐质感」）、`:76`（`glow-title` 三色渐变标题）、`:98`（渐变按钮）；标题 `MainView.svelte:185` | 全仓 CSS 令牌集中、无散落硬编码色值；**无任何视觉验收证据**：本模型不能读图（`AGENTS.md` §2），可用的只有 DOM/无障碍断言 | 只能证明「按动漫风格实现了一致的设计语言」，不能证明「像图 1」。让用户看着顺眼这件事，技术上无法自证 |
| 13 | 支持现代的蓝牙版本，例如 5.4、6.0 | **部分实现** | 桌面：`winble/src/lib.rs:19-21`（WinRT RFCOMM/GATT，API 层面不出现蓝牙版本号）、`app/src-tauri/src/ble.rs:1`（BLE GATT 首选）；Android：系统 GATT（`BleBridge.kt`）+ `app/src-tauri/build.rs:16`（16 KB 页）、`build.gradle.kts:20/26`（`compileSdk/targetSdk 36`） | `grep -rn -i "5\.4\|6\.0\|蓝牙版本\|bluetooth version" app/src app/src-tauri/src winble/src core/src` → **0 命中**，即代码不锁版本、不需要按版本分支 | 架构上「不锁版本」是对的，但「在 5.4/6.0 上真的工作」**无法验证**：本机没有 5.4/6.0 适配器，且链路能力由耳机固件决定。定级部分实现，不给「已支持」的口头承诺 |
| 14 | 软件要加一个检查更新功能，更新留个渠道即可 | **部分实现** | `app/src-tauri/src/update.rs:64`（`normalize_sha256`）、`:130`（`looks_like_github_release`）、`:163`（`parse_github_release`）、`:238`（两形态分派）；版本比较 `core/src/version.rs:12`（`parse`）、`:34`（`is_newer`）；前端 `app/src/App.svelte:222-233`（`checkUpdate`，先刷 `getUpdateInfo()` 再问后端，避免「未配置」假结论）、`app/src/lib/api.ts:117/124`（`check_update` / `install_update`）；验证脚本 `scripts/cdp-gh.mjs` | 具名用例 13 条全绿：`update::tests::github_release_is_recognized_and_converted`、`github_release_without_digest_is_rejected`、`http_urls_are_rejected`、`non_https_feed_is_rejected_before_any_network_call`、`installer_kind_only_accepts_msi_and_exe`、`sha256_must_be_64_hex_chars`、`bad_json_is_reported_not_swallowed`、`certutil_output_is_parsed_from_real_file` 等；`core` 侧 `version::tests` 5 条 | 安全闸门已运行时验证（拿 `obsidianmd/obsidian-releases` 标本跑通识别、剥 `v`、`version=1.14.5`、`sha256=4b95aa85…`）；**顺利路径未验**——没有自有 Release，真下载 + 真安装这一段只有代码与单测（`AGENTS.md` §8 第 6 条） |
| 15 | 深色模式，多语言 | **未实现** | 无实现点。现有 UI 只有**单一深色动漫主题**（`app/src/app.css:5-19` 令牌，无 `light`/`prefers-color-scheme`/主题切换入口）；无 i18n 层 | 负向取证（0 命中）：`grep -rn -c -E "i18n\|translations\|locale\|gettext\|\$t\(" app/src app/src-tauri/src core` → 全部为 `:0`；`grep -rn -i "light\|prefers-color-scheme" app/src/app.css` → 无主题切换 | 需求是两件事：①深色模式（现状「只有深色」不等于「支持深色模式」——没有浅色可切，也没有跟随系统的开关）；②多语言（中文硬编码在 `.svelte` 与 Rust 错误文案里，见 `AGENTS.md` §7.8「错误文案中文」）|
| 16 | 水印功能，例如将耳机型号作为水印显示在右下角 | **未实现** | 无实现点。`grep -rn -i "watermark\|水印" app/src app/src-tauri/src core` → **0 命中**；`MainView.svelte` 内无 `fixed` / `bottom-*` / `right-*` 定位的水印元素 | 负向取证同上；界面里确实会显示型号（`MainView.svelte:282` 我的设备列表、`FloatingView.svelte:30` 悬浮窗），但那是**功能文本**，不是固定在右下角的水印 | 实现成本极低（一个绝对定位 + 一圈 `opacity`），未做纯属没排期，不是技术障碍 |
| 17 | 后续计划：桌面歌词 | **未实现** | 无实现点。`grep -rn -c -E "lyric\|歌词\|media_session\|MediaSession" app/src app/src-tauri/src core` → **0 命中** | 负向取证同上 | 用户自己标注为「后续计划」，当前不构成交付缺口。技术前置条件也还没铺：无媒体会话/播放位置读取通道，需先接 Windows SMTC（`Windows.Media.Control`）或 UIA 读播放器状态 |

---

## 2. 证据分级说明

本仓库里「实现了」和「验证过了」是两件不同的事。下面按可复核强度从高到低分级，本文件的状态列严格按此定级。

### 2.1 强证据（可以让状态升到「已实现·真机验证」）

| 类型 | 在本仓库中的具体形态 | 为什么算强 |
|---|---|---|
| **真机 CLI 输出** | `winble --bin link/blelink/order/soak/silence/one/unlink` 等 14 个探针 bin（`winble/src/bin/`）；`probe --bin live/adv/frames`；`app` 的 `smoke` / `ldac` bin（`app/src-tauri/src/bin/`） | 输出直接来自 W820NB 双金标实机回包，字节可对帧格式反查。这是唯一能证明「协议结论正确」的证据 |
| **本机运行时日志** | `bt-stability.log`（60 s 采样，逐秒 `conn/wired/batt/anc/fmt` + 汇总「掉链次数」）、`plug-back.log`（同结构，插线态）、`app-err.log`（启动装配）、`app-err8.log`（`HRESULT(0x80000013)` 断链现场） | 时间序列 + 汇总结论，可复查、可复算；比截图更难伪造 |
| **CDP 实测** | `scripts/cdp-bt-stability.mjs`（2 s 一次 `get_state`）、`cdp-wired-check.mjs`、`cdp-ldac-relink.mjs`、`cdp-gh.mjs`（升级识别）、`cdp-window.mjs`/`cdp-window2.mjs`（窗口）、`cdp-models*.mjs`（型号检索，11 个脚本） | 走的是**运行中的应用**真实 IPC，不是我读代码猜的 |
| **`cargo test` 具名用例且断言真机字节** | `commands::tests::decodes_real_device_caps_frame` / `decodes_real_device_anc_frame` / `decodes_real_device_battery_frame`、`frame::tests::v1_checksum_matches_known_capture`、`audio::tests::finds_real_endpoint_on_this_machine`、`audio::driver_binding_tests::inbox_stack_is_detected_on_this_machine` | 测试里内嵌的是**抓到的真机字节 / 本机注册表真值**，不是构造的理想数据。这类用例挂了就说明真机事实变了 |

本次实测的用例总量（只列不跑）：`cargo test -p edifier-core -- --list` → **60 tests, 0 benchmarks**；`cargo test -p edifier-connect-next -- --list` → **47 tests**（含 1 条真机取数 `#[ignore]`），另有 `ldac` / `smoke` 两个 bin 各 0 测试。

### 2.2 弱证据（最高只能定到「已实现·仅编译或单测」或「部分实现」）

| 类型 | 判定规则 | 本仓库中的例子 |
|---|---|---|
| **只有代码** | 能 `grep` 到实现，但没有一次运行记录 | `StatusNotificationService.kt` / `AncTileService.kt` / `StatusWidget.kt` 全套 Android 侧；`BleBridge.bond` 配对流程 |
| **只有"能编译"** | `cargo build` / `pnpm build` / `tauri android build` 过 = 语法与链接正确，**不等于功能正确** | Android APK 已产出（`app-universal-debug.apk`）；16 KB 页对齐静态核对过 —— 都是构建期证据 |
| **只有纯逻辑单测** | 用 Mock 或构造数据，不触碰真机 | `link::tests::mock_link_records_writes_and_drains_rx`、`session::tests::*`（MockLink）、`preset::tests::*`、`timer::tests::*`、`update::tests::*` 大部分 |
| **只有文档断言** | `AGENTS.md` / `docs/*.md` 里的说法，没有对应日志或测试 | 例：`AGENTS.md` §6 第 12 行「动漫风 UI ✅」—— 全仓没有一张经人眼确认的视觉证据 |
| **负向 grep（0 命中）** | 用来证明「未实现」是充分的（搜遍也没搜到），但**不能**证明「实现质量」 | 需求 15/16/17 的判定方式 |

### 2.3 本次审计刻意不采信的两处

1. **`AGENTS.md` §6 的 17 行状态表不能直接当验收结论用**——它的编号与用户原话的 17 条**不是同一组需求**（详见 §5 附录），例如其第 5 行写「开机预设 + 锁定切换」、第 15 行写「Rust 后端」，而用户第 5 条是「适配其它型号」、第 15 条是「深色模式，多语言」。本文件的 17 条以用户原话为准。
2. **同一份 `AGENTS.md` 内部冲突时取保守值**：§6 说悬浮窗「已运行验证」、§8 说「界面点击验收未做」，本文件按 §8 定级。

---

## 3. 未实现与不可行（逐条卡点）

### 3.1 真正未实现（3 条，全部是"没排期"，不是"做不到"）

| # | 需求 | 卡点性质 | 具体卡在哪 | 解除条件 |
|---|---|---|---|---|
| 15 | 深色模式，多语言 | **时间 / 未排期** | ① 深色模式：现在只有一套深色令牌（`app.css:5-19`），没有第二套浅色令牌、没有 `prefers-color-scheme` 监听、没有切换 UI，也没有持久化字段（`settings.rs` 的 `Settings` 里无 `theme` 键）。② 多语言：中文硬编码进 `.svelte` 文案与 Rust `Result<T, String>` 错误串（`AGENTS.md` §7.8 是硬约定），抽取 i18n 会同时动前端 2 个大组件 + 后端全部命令错误文案，属于跨层改造 | 引入 `theme: "dark" \| "light" \| "system"` 设置项 + 一套浅色令牌（1 天量）；i18n 需先定方案（前端 key 表 + 后端错误码化），改造面覆盖 `MainView.svelte`、`App.svelte`、`commands.rs` |
| 16 | 水印（型号显示在右下角） | **时间 / 未排期** | 纯 UI，无技术障碍。只缺一个固定定位元素 + `snap.model`（字段已存在，`FloatingView.svelte:30` 已在用） | 一句话需求确认：水印要不要可关闭、是否区分 Windows/Android |
| 17 | 后续计划：桌面歌词 | **平台依赖 + 时间**（用户已标注为后续计划，当前不算欠账） | 两处缺失：① 无歌词来源——未接 Windows SMTC（`Windows.Media.Control` 可读当前媒体与播放位置），也未读 LRC 文件；② 无渲染载体——现有 `floating` 窗口是固定 320×150 的状态卡（`tauri.conf.json:30-31`），要显示歌词得新增/改造一个置顶透明窗 | 需要用户决策歌词来源（系统媒体信息 / 本地 LRC / 音乐平台接口），再排期 |

### 3.2 不可行（0 条）

本次审计未发现**技术上不可行**的需求。但有 3 条存在「**能力上限**」，已在表中按「部分实现」处理，避免被误读成"没做完"：

| 需求 | 能力上限是什么 | 依据 |
|---|---|---|
| 9 / 13（LDAC 与蓝牙版本） | 微软自带 A2DP 栈只支持 SBC/AAC，**应用无法让系统栈发 LDAC**（无公开 API、无系统开关）；蓝牙版本由适配器+耳机固件决定，应用侧无控制点 | `AGENTS.md` §5；`audio.rs:484` 的 `inbox_a2dp_stack` 判定 |
| 10（Android 采样率） | `BluetoothA2dp` **没有**公开 `getCodecStatus()`（对着 `android-36/android.jar` 的 `javap` 核对过），读不到「此刻实际编码」，只能给端点支持上限 | `AGENTS.md` §5.3；`SysAudio.kt:23` |
| 6（覆盖绝大部分功能） | `0x91`/`0x48` 本机无回包 ⇒ 部分字段永远拿不到真值；`0xD8` `[20]` 之后位域未取证 ⇒ 一律按 `false`，不能谎报 | `AGENTS.md` §8 第 1、4 条 |

### 3.3 平台限制（单独列出，容易被当成"没做"）

| 项 | 限制 | 现状处理 |
|---|---|---|
| Android 全链路 | 本机 `adb devices` 为空 ⇒ 需求 10 / 11 的一条都上不了真机 | 代码全实现、APK 已产出，状态严格停在「仅编译或单测」 |
| 需求 3 在有音频流时压测 | 只验证了静置与写入两种状态，没在"正在播放音乐 + 插线"下压测切 ANC/EQ | `AGENTS.md` §8 第 5 条自认；本次审计沿用其保守结论，不升级需求 3 的覆盖面 |
| 需求 11「配对弹窗」语义 | 现实现是**系统**配对对话框，不是官方 App 那种自绘引导弹窗 | 需用户裁决是否接受系统原生流程 |

### 3.4 附带发现的仓库缺陷（不属于 17 条，但影响验收可信度）

1. **`MainView.svelte:550/554-555` 文案与真机事实相反**（详见需求 3 备注）。它把「USB 口没有控制通道」错误推演成「所以此时无法调降噪/音效」，而 `plug-back.log` 证明插线时 BLE 控制在线且写入生效。用户会因此以为插线就不能调，属诚实性缺陷（违反 `AGENTS.md` §7.12「静默 no-op 是缺陷」的同类问题）。
2. **`AGENTS.md` §6 的 17 条编号与用户原话错位**（详见 §5），且 §6 与 §8 对悬浮窗的结论互相矛盾。这两处会让后续接手的模型得出错误的验收结论。
3. **仓库根目录散落过程性日志**（`app-err*.log` 8 份、`app-out*.log` 8 份、`bt-stability.log`、`plug-back.log`、`vite-*.log`）。它们是本轮审计最有价值的证据源，但同时是未纳入版本管理的临时产物，且 `build-widget.log` 在本次审计期间被删除过——证据没有稳定存放点。

---

## 4. 下一步建议

### 4.1 能立刻做（不需要硬件、不需要用户决策）

| # | 动作 | 目标需求 | 验收方式 |
|---|---|---|---|
| 1 | 改掉 `MainView.svelte:550/554-555` 的过期文案，改成「插线时音频走 USB，蓝牙控制仍在；拔线自动切回」 | 3（诚实性） | 改后 `grep -n "无法调降噪" app/src/components/MainView.svelte` → 0 命中；插线态用 `scripts/cdp-wired-check.mjs` 复跑一次 |
| 2 | 纠正 `AGENTS.md` §6 的 17 条编号，使其与用户原话一一对应；消解 §6 与 §8 关于悬浮窗的矛盾 | 全部（文档可信度） | 逐条比对 §6 与本文件 §1 |
| 3 | 实现需求 16 水印（型号固定右下角，可开关） | 16 | `pnpm run check` 0/0 + CDP 取 `document.body.innerText` 断言型号出现 |
| 4 | 补悬浮窗显隐的 CDP 验收脚本（`toggle_floating` 往返 + 窗口 `isVisible` 断言），把需求 7 从「仅编译」升到「真机验证」 | 7 | 脚本输出 `visible=true → false → true` 三段 |
| 5 | 把 `bt-stability.log` / `plug-back.log` 固化为可复跑的验收脚本产物（含时间戳与 `get_state` 快照），别让证据躺在临时文件里 | 3 / 9 | 脚本可重复产出同名日志 |
| 6 | 需求 15 的「深色模式」先做：加 `theme` 设置项 + 浅色令牌 + 切换入口（多语言留到有方案再说） | 15（部分） | `settings::tests` 加一条 roundtrip 用例；CDP 断言切换后 `body` 背景变化 |

### 4.2 需要真机（一台 Android 设备是当前最大的单点阻塞）

| # | 动作 | 目标需求 | 前置 |
|---|---|---|---|
| 1 | 插上任意 Android 手机（`adb devices` 非空），装 `app-universal-debug.apk`，验：常驻通知是否出现、三档 ANC 按钮是否真改设备、采样率行是否有值、磁贴是否可添加 | 10 | 安卓真机 |
| 2 | 同一台机上验：我的设备列表、支持型号检索、`createBond` 系统配对弹窗、桌面小组件增删与刷新 | 11 | 同上 |
| 3 | 验 edge-to-edge 观感（`MainActivity.kt:8` + `app.css` 的 `env(safe-area-inset-*)`）在 Android 16 上是否真的不被状态栏压住 | 2 / 13 | 同上，且系统 ≥ Android 15 |
| 4 | 补需求 3 的缺口：**正在播放音乐 + 插线**时切 ANC/EQ 是否即时生效，并顺带观察 `0x91` 在播放中是否有回包（若有，采样率可不再只靠系统端点兜底） | 3 / 6 / 9 | W820NB + 一台能播音频的 Windows |
| 5 | 有第二只耳机（TWS 或其它头戴）时，验 TWS 左右耳+盒电量布局与产品库三元组是否真能用 | 5 | 第二只耳机 |

### 4.3 需要用户决策

| # | 决策点 | 为什么必须你定 | 影响的需求 |
|---|---|---|---|
| 1 | 「配对弹窗」= 系统原生配对对话框够不够？ | 现实现调 `createBond()` 让系统弹框（`BleBridge.kt:525`）。若要官方 App 那种自绘引导页，是另一份工作量 | 11 |
| 2 | 桌面歌词的**歌词来源**：系统媒体信息（SMTC）/ 本地 LRC / 音乐平台接口？ | 三者工程量与法律风险完全不同；不定来源无法排期 | 17 |
| 3 | 多语言的**语言集**：只有中英，还是要跟官方 App 一样多？ | 决定是硬编码双语还是抽 i18n 框架，改造面差一个量级 | 15 |
| 4 | 水印是「所有界面常显」还是「仅悬浮窗」？可否关闭？ | 影响放在 `App.svelte` 全局层还是各视图内 | 16 |
| 5 | 需求 6「绝大部分功能」的验收口径：按 **opcode 覆盖率**（现 27/205）还是按**实际可操作功能数**（ANC/EQ/LDAC/入耳/定时/双设备/关机等约 20 项）？ | 两种口径的结论差很远；按 opcode 算现在只是部分实现，按功能算接近齐 | 6 |
| 6 | 需求 13：是否接受「架构不锁蓝牙版本」作为交付口径，而不要求 5.4/6.0 实机验证？ | 本机无 5.4/6.0 适配器；不接受就只能等硬件 | 13 |

---

## 5. 附录 A：抽查记录（实现位置可 grep 复核）

下表 8 条为本次自查，命令均可原样复跑（工作目录 = 仓库根）。

| 需求 | 命令 | 命中（文件:行 + 片段） |
|---|---|---|
| 3 | `grep -n "先 BLE\|SPP" app/src-tauri/src/ble.rs` | `app/src-tauri/src/ble.rs:10` `所以 [`Engine::connect`] 先 BLE、失败再 SPP。` |
| 4 | `grep -n "TARGET" core/src/product.rs` | `core/src/product.rs:172` `const TARGET: &str = "W820NB 双金标版";` |
| 5 | `grep -n "isTws" app/src/components/MainView.svelte` | `app/src/components/MainView.svelte:323` `{m.model}{m.isTws ? " · TWS" : ""}{m.hasGatt ? "" : " · 无 GATT"}` |
| 6 | `grep -n "is_support_ldac" core/src/commands.rs` | `core/src/commands.rs:232` `is_support_ldac: bit(18, 2),` |
| 7 | `grep -n "\"floating\"\|alwaysOnTop" app/src-tauri/tauri.conf.json` | `app/src-tauri/tauri.conf.json:28` `"label": "floating",` / `:34` `"alwaysOnTop": true,` |
| 9 | `grep -n "采样率" app/src/components/FloatingView.svelte` | `app/src/components/FloatingView.svelte:35` `采样率 {snap.audioFormat ?? "未知"}` |
| 10 | `grep -n "notif_action_1" app/src-tauri/plugins/android-ble/android/src/main/res/layout/notification_status.xml` | `res/layout/notification_status.xml:36` `android:id="@+id/notif_action_1"` |
| 14 | `grep -n "looks_like_github_release" app/src-tauri/src/update.rs` | `app/src-tauri/src/update.rs:130` `fn looks_like_github_release(body: &str) -> bool {` |
| 15/16/17 | `grep -rn -c -E "i18n\|watermark\|水印\|lyric\|歌词" app/src app/src-tauri/src core` | **全部 `:0`**（未实现的负向证据） |

## 6. 附录 B：与 `AGENTS.md` §6 的编号差异（重要）

`AGENTS.md` §6 有一张 17 行状态表，但**它的编号与用户原话不是同一组需求**。对照如下（左=用户原话，右=§6 实际写的）：

| 用户原话 | `AGENTS.md` §6 写的 | 是否一致 |
|---|---|---|
| 5「适配其它型号（TWS/头戴）」 | 「开机预设 + 锁定切换（ANC/EQ/LDAC）」 | ❌ 错位 |
| 6「支持现有及后续固件绝大部分功能」 | 「定时关机」 | ❌ 错位 |
| 7「挂件 / 桌面悬浮窗」 | 「实时电量」 | ❌ 错位 |
| 8「Windows 用系统自带蓝牙」 | 「迷你模式 + 全局快捷键」 | ❌ 错位 |
| 9「采样率 + LDAC 设置」 | 「悬浮窗显示电量 + 采样率；Windows 适配 LDAC」 | 🟡 部分重叠 |
| 11「Android 官方 App 功能」 | 「去广告 + 精简；Android 增…」 | 🟡 部分重叠 |
| 15「深色模式，多语言」 | 「Rust 后端」 | ❌ 错位 |
| 16「水印」 | 「预留控制其它耳机接口」 | ❌ 错位 |
| 17「桌面歌词」 | 「实用功能」 | ❌ 错位 |

**结论**：`AGENTS.md` §6 实际描述的是另一组任务分解，不能作为这 17 条需求的验收依据。本文件的 §1 已按用户原话重建对应关系。建议按 §4.1 第 2 项修正该表。

## 7. 统计

| 状态 | 条数 | 需求号 |
|---|---|---|
| 已实现·真机验证 | **5** | 1、3、4、8、9 |
| 已实现·仅编译或单测 | **2** | 7、10 |
| 部分实现 | **7** | 2、5、6、11、12、13、14 |
| 未实现 | **3** | 15、16、17 |
| 不可行 | **0** | — |
| **合计** | **17** | — |

一句话结论：**协议逆向与「有线时蓝牙可控」这两件最难、最不可替代的事已经真机跑通（需求 1/3/4/8/9）；缺口集中在 Android 运行时验收（无设备）、功能覆盖率（27/205 opcode）、以及三条纯排期项（深色模式/多语言、水印、桌面歌词）。**
