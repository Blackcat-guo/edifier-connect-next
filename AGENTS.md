# AGENTS.md — EDIFIER Connect Next

> 面向**任何接手的开发者或自动化代理**。本文件只写已在仓库/本机核实过的事实；标「未验证」的不要当结论。
> 上游唯一依据：官方 App **EDIFIER Connect 8.5.3** 的 APK（sha256 `346270d7…5229`，295 MB）的静态逆向产物 + 本机真机实测。
> **本项目不参考任何其它既有实现**；协议结论一律回溯到 APK 反编译源码的文件名+方法名+行号，或本机实测日志。

## 0. 目标

用户 17 条需求（原文见 `../_re/reqs.txt`，状态表见 §6）。一句话：用 Rust 后端重写一套 **Windows + Android** 耳机控制客户端，优先适配 **W820NB 双金标版**，功能对齐「切模式 / 配对 / 设置 + 悬浮窗 / 迷你模式 / 全局快捷键 / 开机预设 / 定时关机 / 实时电量 / 采样率 / Windows 侧 LDAC 适配」。

## 1. 目录与真源

```
edifier-connect-next/
├── Cargo.toml              # workspace: core / probe / winble / app/src-tauri
├── .cargo/config.toml      # crates.io → rsproxy 镜像（本机直连被拦）
├── docs/                   # ★ 协议真源（逆向产物，本仓库自带）
│   ├── PROTOCOL_SOURCE_8.5.3.md      # 帧格式、CRC、加密、广播解析、appCode、opcode 全表与出处
│   ├── PROTOCOL_PAYLOADS_8.5.3.md    # 41 条命令的载荷/回包布局，每条带「文件名+方法名+行号」
│   └── CAPABILITY_MATRIX_8.5.3.md    # 产品库 72 字段、345 型号矩阵、0xD8 113 位能力位全表
├── core/                   # ★ 协议核心：零 GUI、零硬件，可独立测试
│   ├── src/frame.rs        # 帧编解码 + CRC（TX 0xAA / RX 0xBB,0xCC）+ 分片重组
│   ├── src/opcodes.rs      # 205 个操作码（由 APK CommandIndex.java 生成）
│   ├── src/commands.rs     # 命令载荷构造 + 回包解析（唯一真源）
│   ├── src/product.rs      # 产品库查询（345 型号 → GATT 三元组 / TWS / 能力）
│   ├── src/session.rs      # 会话：请求-应答配对、快照、能力位缓存
│   └── src/link.rs         # Link trait（传输抽象，便于 Mock 测试）
├── data/products.8.5.3.json   # 从 APK 解密的产品库（1.06 MB，345 条）
├── winble/                 # ★ Windows 传输层：WinRT RFCOMM（自定义 SPP）+ 设备枚举
│   └── src/{lib.rs,rfcomm.rs}
├── probe/                  # 只读真机探针（BLE 路径，历史保留）+ 一次一条命令的小工具
└── app/                    # Tauri 2 + Svelte 5 桌面端
    ├── src-tauri/src/{ble.rs,commands.rs,lib.rs,preset.rs,settings.rs,audio.rs,countdown.rs}
    └── src/{App.svelte,components/{MainView,FloatingView}.svelte,lib/{api.ts,types.ts}}
```

## 2. 构建与验证（本机实测基线，2026-10-22）

```powershell
cd D:\Users\Documents\Object\edifierConnect\edifier-connect-next
cargo test -p edifier-core              # 95 passed（2026-10-27 实测）
cargo test -p edifier-connect-next      # 46 passed, 1 ignored（ignore 的是真机取数；2026-12-21 实测，LDAC 测试随功能下线删除后从 51 降到 46）
cd app; pnpm run check                  # svelte-check: 0 errors, 0 warnings（--fail-on-warnings）
cd app; pnpm run build                  # vite 产物
cargo build -p edifier-connect-next     # target\debug\edifier-connect-next.exe
```

Android 侧（需要三个环境变量，缺一不可）：

```powershell
cd D:\Users\Documents\Object\edifierConnect\edifier-connect-next\app
$env:JAVA_HOME='D:\Tools\jdk17'; $env:ANDROID_HOME='D:\Tools\android-sdk'
pnpm tauri android build --apk --debug --target aarch64
# 产物：src-tauri\gen\android\app\build\outputs\apk\universal\debug\app-universal-debug.apk
```

### 2.1 Android 16（API 36）适配 —— 已实测

用户要求（2026-10-23）：「要求支持安卓16」。三处硬要求都做了，**都有实测证据**：

| 要求 | 做法 | 验证方式与结果 |
|---|---|---|
| **16 KB 页大小** | `app/src-tauri/build.rs` 对 `CARGO_CFG_TARGET_OS=android` 加 `cargo:rustc-link-arg=-Wl,-z,max-page-size=16384` | `llvm-readelf -lW` 读产物 `.so`：四个 LOAD 段的 Align 由 `0x1000`（4 KB）变为 **`0x4000`**（16 KB）；`zipalign -c -P 16 -v 4` → `Verification successful` |
| **targetSdk / compileSdk** | `gen/android/app/build.gradle.kts` 改 `compileSdk = 36` / `targetSdk = 36`（原为 37 预览版） | `aapt2 dump badging` → `compileSdkVersion='36' compileSdkVersionCodename='16'`、`targetSdkVersion:'36'` |
| **edge-to-edge 安全区** | `MainActivity` 已 `enableEdgeToEdge()`（Android 15+ 强制），所以 `app/src/app.css` 的 `#app` 加 `env(safe-area-inset-*)` 内边距 + `height: 100dvh`；`MainView`/`FloatingView` 的 `h-screen` 改 `h-full`（`h-screen`=100vh 会盖掉 safe-area 计算） | 编译通过 + `svelte-check` 0/0；真机未验（见 §8 第 7 条） |

补充事实（本机实测，别再查）：
- 本机 SDK 有 `platforms/android-35`、**`android-36`（= "Android SDK Platform 16"，ApiLevel 36）**、
  `android-37.0`（= "Android SDK Platform 17" 预览，ApiLevel 37.0）、build-tools `35.0.0` / `36.0.0`、
  NDK 只有 `27.0.12077973`。
- NDK r27 的链接器**默认仍是 4 KB 对齐**，不显式加 `-z max-page-size=16384` 就过不了 16 KB 检查。
- `POST_NOTIFICATIONS`（Android 13+）是运行时权限：原先只在 manifest 声明、没申请，
  结果是通知服务能起但通知不显示。已在 `BleBridge.notification` 里加
  `ensureNotificationPermission()`，缺权限时弹系统框并 reject（如实告诉用户「允许后再点一次」）。
- ⚠️ `gen/android/` 下的 gradle 文件是 tauri 生成物但**可改**：`tauri android init` 只在缺失时重生成，
  改过的 `compileSdk` 不会被覆盖（实测改了之后再 build 仍生效）。


- ⚠️ Android 目标上 `run_mobile_plugin` **必须显式给返回类型**（`::<()>`），否则触发
  `dependency_on_unit_never_type_fallback` 硬错误（`rust_2024_compatibility` 默认 deny）。
- ⚠️ 插件的 Android 侧类**不进 `mergeProjectDex`**，在 `classes5.dex`（`mergeLibDex`）里；
  核对产物要找对 dex，别在 project dex 里找然后误判「没编进去」。
- ⚠️ 查 APK 里的字符串用 .NET 的 `System.IO.Compression.ZipFile` 逐 entry 读（本机没有 python，
  `node` 的 zip 解析也会在 inflate 处炸）。

- **npm 在本机是坏的**（npm 11 + node 26 抛 `Class extends value undefined`），一律用 **pnpm 10**。
- debug 产物加载 `devUrl`（`http://localhost:1421`），调试前先 `pnpm --dir app dev`（端口 1421，strictPort）。
- 让运行中的窗口可被 REA/CDP 观察：启动前设 `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9333`，再 `Invoke-RestMethod http://127.0.0.1:9333/json/list` 取 target。
- 本模型**不能读图**：UI 验证走 CDP 取 `document.body.innerText` / DOM 断言，不用截图。
- 重新构建前先 `Stop-Process edifier-connect-next`，否则 `cargo build` 报 `拒绝访问 (os error 5)`（exe 被占用）。

## 3. 传输层：BLE 优先，经典 SPP 只是备用

**2026-10-23 更正**：早前「耳机被经典蓝牙占用后不广播 BLE，所以只能走 SPP」的结论**只对了一半**——它描述的是「耳机当前不可达」时的观察，不是物理限制。19:04 的实测证明了相反的事实：

| 观察 | 证据 |
|---|---|
| 插着 USB 线、经典链路 `fConnected=false`、RFCOMM 报 `0x8007277C`、COM5 超时——同一时刻 **BLE GATT 通** | `winble --bin blelink` 扫到 `CC:14:B0:1E:96:0E "EDIFIER BLE"`，写 `0xD8` 收到完整 22 字节回包 |
| 所以「有线时不能控制」是错的；EDC-Lite 当年也是走 BLE | 用户原话：「edc-lite项目可以实现，就是因为连接有线但是又用蓝牙连接了设备。」 |

现行为：`ble.rs::Engine::connect` **先 BLE（广播扫描 → GATT 建链 → 发 `0xC8` 让设备自报 MAC 核对身份）**，失败才退回经典 SPP。

| 关键常量 | 值 | 依据 |
|---|---|---|
| 自定义 SPP 服务 UUID | `00002ffe-0000-1000-8000-00805f9b34fb`（`winble --bin link` 枚举到的 `edf00000-edfe-dfed-fedf-edfedfedfedf` 是服务记录 id，不是 UUID） | 真机枚举 |
| GATT 服务/特征 UUID 规律 | `…-1a48-11e9-ab14-d663bd873d93`；服务 `48097901`、notify `48090001`、write `48090002` | 产品库 + 真机回包 |
| **广播地址 ≠ 经典 MAC** | 经典 `CC:14:BC:1E:96:0E`，广播 `CC:14:B0:1E:96:0E` | `blelink` 实测；所以身份靠 `0xC8` 自报，不靠地址 |
| 会话语义 | 经典 SPP：一个 RFCOMM 会话只回应第一条命令；BLE：可连续发 | 真机实测 |
| 回包窗口 | 统一 2500 ms（`0x49` 的 4500 ms 特例已随 LDAC 功能下线删除） | 真机实测 `0x49` 回包约 2–4 s，但应用已不再发它 |

帧：请求按 V1 线帧 `AA | len | opcode | payload | crc_hi | crc_lo`（CRC 种子 `0x2019`，含帧头与长度累加）；回包是 `BB` 头，必须**按 BB 头重算 CRC** 再交给 `FrameAssembler`（直接把 AA 改 BB 会全帧被丢）。

## 4. 已验证的真机事实（W820NB 双金标 `CC14BC1E960E`，2026-10-22）
| 事实 | 证据 |
|---|---|
| `0xD8` 回包 21 字节：`nc_group=13`、`eq_group=1`、`timer_shutdown=true`、`ldac=true`、`lhdc=false`、`in_ear=false` | `smoke` 输出 `[CAPS]` + UI「协议 v1 · ANC 组号 13」 |
| 电量走 `0xD0`，回 `payload[0]` | 真机回包值 76/75/78 % 随使用变化 |
| ANC 档位优先用 `0xC1` 的**设置回包**反推 | `C1:02` → `BB 03 C1 02 06 …`（档 2、增益 6） |
| **`0xCC` 在 BLE 通道下确实有回包**（旧结论「无回包」是 SPP 时代的观测，已作废） | `winble --bin blewrite -- C1:02 CC: C1:01` → `CC` 回 `BB 03 CC 02 06 21 AB` |
| `0x7F`（denoise_mode_query）/`0x83`（denoise_mode_set）本机**无回包** | `winble --bin one 7F` / `83` 静默；同一会话下 `C1:01` 立刻有回包 |
| LDAC：`0x49` 写生效，回包慢；`0x48`/`0x91` 本机**无回包** | 写 0 → 读回 `关闭`；写 2 → 读回 `最高音质` |
| 预设里的 LDAC 档位能在重连后自动恢复 | `set_preset{ldacMode:2}` → 手动改「关闭」→ 断开重连 → `ldac=最高音质` |
| 预设校验拒绝越界值 | `set_preset{ldacMode:3}` → `LDAC 档位必须是 0-2（…），收到 3` |

### 4.1 插拔线实测（2026-10-23 02:3x–03:0x，需求 3 的验收证据）

同一套代码、同一只耳机，用户手动拔/插 USB 线，`scripts/cdp-bt-stability.mjs` 每 2 s 采一次 `get_state`：

| 场景 | 结果（全部实测） |
|---|---|
| 插线（音频走 USB，端点 `48 kHz · 立体声 · 32 bit`） | 连接成功；`set_anc_level(1)` 真写进设备（快照 `anc` 2→1）；**60 s 掉链 0 次** |
| 拔线（音频走 A2DP，端点 `44.1 kHz · 立体声 · 16 bit`） | `wired` 正确变 `false`；写 ANC 生效；**60 s 掉链 0 次** |
| 插回（用户插线瞬间） | **掉链 0 次**，`wired` 变 `true`，格式自动切回 USB，控制不中断 |

配套修掉的三件事（都有真机现象支撑）：
- **写 `0x49`（LDAC 档位）会让耳机重配音频链路 → BLE 立即断开**（`winble --bin order`：写完回包正常，之后每次写报 `0x800704C7` → `0x80000013`）。现在「任一写失败即判死链 + 每 4 s 自动重连」，实测 +6 s 自愈。
- **广播名随状态变**：插线 `EDIFIER BLE`，纯蓝牙 `edif` → 匹配前缀只认 `EDIF`，否则误报「没有设备」。
- **广播稀疏**：纯蓝牙时 3 s 窗口常扫不到（22 s 窗口 rssi −76 才见到一包）→ 连接时改一次长扫 18 s（拆多轮短扫没用：`BluetoothLEAdvertisementWatcher` 每次新建要预热 1–2 s）。

## 5. Windows 侧 LDAC 的硬事实（需求「windows 要适配使用 LDAC 音质」）

**本机实测**：Windows `26300.9711`；该耳机 A2DP 渲染端点绑定驱动 **`BthA2dpSrc`（`microsoft_bluetooth_a2dp_src.inf`）**；端点格式 **44.1 kHz · 立体声 · 16 bit**；`third_party_drivers=[]`。

结论（可复现）：**微软自带 A2DP 栈只支持 SBC/AAC，本机系统侧并没有走 LDAC** —— 即使耳机侧已设为「最高音质」。

- 检测手段（机器可读，不靠猜）：渲染端点 `Properties` 的 `{83da6326-97a6-4088-9453-a1923f573b29},3`（`DEVPKEY_Device_DriverInfPath`），值形如 `microsoft_bluetooth_a2dp_src.inf:00a2c5fc7d8ad5f7:BthA2dpSrc:10.0.26100.1:BTHENUM\{…}`；服务名以 `BthA2dp` 开头即「自带栈」。
- 应用能做的：① 把耳机侧档位写对并在重连后自动恢复；② 如实展示系统侧事实与不一致；③ 给出第三方 A2DP 驱动（如 Alternative A2DP Driver）路径与「装好后点重新检测」的回路；④ `open_sound_settings` 一键打开系统声音设置。
- 应用**做不到**：让 Windows 自带栈发 LDAC（无公开 API、无系统开关）。不要把 UI 文案写成「已启用 LDAC」。

## 5.1 升级渠道（需求 14 的落地形态）

用户明确要的是「**发布到 GitHub 就能推送到用户**」，不是自建服务器。因此 `app/src-tauri/src/update.rs` 同时认两种响应体：

| 形态 | 判定 | 版本来源 | sha256 来源 |
|---|---|---|---|
| GitHub Release API（`…/releases/latest`） | 响应里有 `tag_name` + `assets` | `tag_name` 去掉 `v` 前缀 | `assets[].digest` 的 `sha256:` 后半段 |
| 自建清单 `latest.json` | 其余情况 | `version` | `windows.sha256` |

- 平台资产挑选：Windows 取第一个后缀为 `.msi`/`.exe` 的资产；Android 取第一个 `.apk`。
- **GitHub 老资产没有 `digest` 字段** → 直接报「该资产没有 sha256 digest……请重新上传」，不盲装。这是刻意的：宁可让用户重发一次 Release，也不执行无法校验的二进制。
- 已运行时验证（`scripts/cdp-gh.mjs`，标本 `obsidianmd/obsidian-releases` 的 latest）：识别形态 ✔、剥 `v` ✔、`version=1.14.5` ✔、`sha256=4b95aa85…` ✔、UI 出现「发现新版本 1.14.5」+ 安装按钮 ✔。
- **未验证**：真下载自己仓库的包并安装（本机没有自有 Release）。私有仓库需要 token，当前不带鉴权。

## 5.3 Android 侧的采样率与编码（需求 10 的真源更正）

**`BluetoothA2dp` 没有公开的 `getCodecStatus()`** —— 这一点是对着 `android-36/android.jar` 的 `javap` 输出核对过的，不是记忆。所以 Android 上「此刻实际在用哪个编码」系统**不开放**，任何声称能读到当前编码的实现都是猜的。

公开 API 能给的是两件事：

| 信息 | API | 含义 |
|---|---|---|
| 协商出的可用编码集合 | `BluetoothA2dp.supportedCodecTypes`（每个 `BluetoothCodecType.codecName`） | 手机与这副耳机**共同支持**的编码，如 `SBC` / `AAC` / `LDAC` |
| 端点支持的采样率 | `AudioManager.getDevices(GET_DEVICES_OUTPUTS)` 里 A2DP 端点的 `SampleRates` | 蓝牙 A2DP 输出端点声明的采样率集合 |

因此 `get_codec_status` 命令（`app/src-tauri/src/commands.rs` + `BleBridge.kt` 的 `codecStatus`）返回：

- `available`：是否读到端点信息；
- `supportedCodecs`：上面那张表第 1 行；
- `sampleRates` / `sampleRateHz`：第 2 行（Hz 升序，取最大值为上限）；
- `endpoint`：A2DP 端点名；
- `note`：明确写「读不到当前实际编码」。

**不要**把 `supportedCodecs` 写成「当前编码」；那会让界面说谎。同理，协议侧的 `0x91`（HD 档）与 `0x48`（LDAC 档）本机 Windows 无回包（§8 第 1 条），在 Android 上也不应作为唯一来源。

## 5.4 关于 `checkUpdate()` 的一处诚实性修正

`App.svelte` 的 `checkUpdate()` 原来先看前端缓存的 `updateInfo.configured`，未配置就直接给「还没配置升级源」。当设置被别处写入（例如直接调 `set_settings`）时，界面会给出**假结论**。现在改为：先 `getUpdateInfo()` 刷新，再无条件问后端 `check_update`，返回 `null` 时才按 `configured` 区分「未配置」与「已是最新」。

## 5.5 桌面集成（托盘 / 迷你定位 / 窗口按钮 / 滚动条）

用户 2026-10-24 提的四条（m04846）：托盘、迷你模式要留边距、滚动条要跟主题、要有基本窗口按钮。

- **托盘**（`app/src-tauri/src/tray.rs`）：`TrayIconBuilder` + 降噪/音效两组带勾选档位子菜单 + 「游戏模式（低延迟）」勾选项；另有「迷你模式 / 显示主窗口 / 重新连接 / 退出」。勾选状态由 `tray::refresh()` 按当前快照刷新；`Cargo.toml` 需 `tauri` 的 `tray-icon` feature。**左键点托盘不弹菜单**（`show_menu_on_left_click(false)` + `on_tray_icon_event`）：左键回主窗，右键弹菜单。
- **迷你模式留白**：`commands.rs` 的 `FLOATING_GAP = 14.0`（逻辑像素），`place_floating()` 用 `monitor.work_area()` 拿**工作区**（自动排掉任务栏）再按物理坐标贴右下角。实测 2560×1440 @1.5 DPI：窗口 `336×159` 物理，`outer_position=(2210,1267)` → 右边距 14、下边距 14，都等于 14 逻辑像素。
- **窗口按钮**：`capabilities/default.json` 的默认集**不含** `start-dragging / minimize / maximize / unmaximize / toggle-maximize / close`，必须显式加（否则前端 `getCurrentWindow().minimize()` 抛 `EXC Uncaught`）。`getCurrentWindow` 来自 `@tauri-apps/api/window`，不是 `webviewWindow`。
- **关窗进托盘**：`lib.rs` 的 `on_window_event` 拦 `CloseRequested`（仅 `main`）→ `prevent_close()` + `hide()` + `emit("app-notice")`，前端弹提示条说明「还在托盘里跑」。
- **滚动条**：`app/src/app.css` 的 `::-webkit-scrollbar*` 从主题令牌派生颜色。**不要写 `scrollbar-color`/`scrollbar-width`**——Chromium 121+ 见到标准属性就整体忽略 `::-webkit-scrollbar` 系列，圆角与内缩会一起丢。

## 5.6 平台分离（Windows 版不打包 Android）

用户要求（m06166）：「安卓版本不要加入到windows版本中来」；最终交付分别出 Windows 单文件 exe 与 Android APK（m06187）。

- Rust 侧靠 `Cargo.toml` 的 `[target.'cfg(target_os = "android")'.dependencies]` 门控 `tauri-plugin-blebridge`，Windows 构建里根本不存在该 crate。
- 前端靠 `MainView.svelte` 的 `isDesktop` / `isAndroid`（`navigator.userAgent` 判 `Android`）：配对、常驻通知、系统编码状态在 Windows 隐藏；端点格式、窗口按钮、拖拽区在 Android 隐藏。
- **已验证**（`cargo tree` + `Select-String` 二进制）：Windows exe 里不含 `BleBridge` / `AncTileService` / `StatusNotificationService` / `com.edifier.ble` / `tauri_plugin_blebridge` 任何一个字符串。

## 5.7 主题与水印（需求 15 / 16）

- **主题三档**：`settings.rs` 的 `AppSettings.theme`（`dark` / `light` / `system`，默认 `dark`，`validate()` 只认这三个值）。前端 `app.css` 用 `:root[data-theme="light"]` 覆盖同一套令牌——**组件类里不许写死颜色**，否则换主题会漏项。
- **`system` 必须在前端解析成 light/dark 再写 `data-theme`**（`App.svelte::applyTheme`），不能只靠 CSS `prefers-color-scheme`：那样「手动选深色」会被系统浅色顶掉，三档语义丢失。同时监听 `matchMedia('(prefers-color-scheme: light)')` 的 change，否则停在 `system` 时改系统主题界面不跟。
- **水印**：`MainView.svelte` 末尾的 `#model-watermark`，显示条件 = `settings.watermark && snap.model`。三条硬约束：`pointer-events-none`（不挡点击）、`select-none`（不干扰复制）、`aria-hidden="true"`（读屏不念）。拿不到型号时不渲染，**不写「未知设备」**。
- 运行时验收 `scripts/cdp-theme.mjs`（13 项全过）。两个坑：① 量主题底色要读 `--bg-0` 令牌，`getComputedStyle(document.body).backgroundColor` 恒为 `rgba(0,0,0,0)`（body 透明）；② 不能假设启动时未连接（应用会自动重连上次设备），水印条件要按 `get_state().model` 动态判。

## 6. 需求状态表（用户原话 17 条）

> **编号口径**：用户原话见 §6.0；更细的逐条证据（实现位置 + 测试名 + 日志）见
> `docs/REQUIREMENTS_STATUS.md`。本节此前用的是「按实现模块归纳」的另一套 17 条编号，
> 与用户原话错位（2026-10-24 审计发现并改正）——**不要再按模块编号写需求号**。

| # | 需求（用户原话简写） | 状态 |
|---|---|---|
| 1 | 逆向获取协议和功能实现 | ✅ 三份协议文档（`docs/PROTOCOL_*.md`）+ `core` 实现；opcode 表 205 条自 `CommandIndex.java` 生成 |
| 2 | 重新开发 Windows 应用 + 安卓版 | 🟡 Windows **可运行并真机验证**（单文件 exe）；Android APK 已构建且完成 Android 16 适配（§2.1），本机 `adb devices` 为空 → **零运行时验收** |
| 3 | 有线连接时一样能控制耳机（可用蓝牙控制） | ✅ **真机端到端验收**：插线/拔线/插回三态控制全程在线、60 s 掉链 0 次（§4.1） |
| 4 | 优先适配 W820NB 双金标，基础功能齐全、正确运行 | ✅ 产品库 id=187；能力位驱动的功能开关按 `0xD8` 实测值渲染 |
| 5 | 再适配其它型号（TWS / 头戴等不同形态） | 🟡 产品库 345 型号、「支持的型号」可检索；**真机只验过 W820NB 双金标**，TWS 路径仅有单测 |
| 6 | 支持现有 + 后续固件的绝大部分功能（尤其 ANC、EQ） | 🟡 ANC/EQ/电量/LDAC/定时/风噪/省电/GATT 已封装并验证；但 `opcodes.rs` 205 条里实际封装 27 条（≈13%），游戏模式/触控/改名/OTA 只有构造器**无调用点** |
| 7 | 挂件功能（桌面悬浮窗） | ✅ 真机验证：右下角留白 14 px、`alwaysOnTop`、全局快捷键开关 |
| 8 | Windows 不专门适配蓝牙/WiFi，用系统自带 | ✅ 走 WinRT（`winble`），不自带蓝牙栈 |
| 9 | 显示当前采样率、LDAC 相关设置 | 🟡 **采样率已实现**（Windows 读渲染端点格式）；**LDAC 相关设置已按用户决定整体删除**——Windows 自带 A2DP 栈只支持 SBC/AAC，应用无法让系统侧走 LDAC，留着按钮只会骗人（详见 §14） |
| 10 | 安卓通知栏快捷开关：切降噪 + 显采样率 | 🟡 `StatusNotificationService.kt`（通知内三档降噪 + 电量 + 采样率）+ `AncTileService.kt`（磁贴）；dex/manifest 已核对，**未上真机** |
| 11 | 安卓实现官方 App 功能（我的设备/支持设备/配对弹窗/小组件） | 🟡 Windows 侧「我的设备」「支持的型号」CDP 验证通过；Android `bond()` 配对、`StatusWidget` 小组件、磁贴**仅编译** |
| 12 | UI 类似参考图，可加动漫元素 | ✅ 令牌 + 扫描线 + 自绘标题栏；视觉只能用 DOM/a11y 断言（无截图能力） |
| 13 | 支持现代蓝牙版本（5.4 / 6.0） | ✅ 不锁版本：Windows 走系统 RFCOMM/GATT，Android 走系统 BLE；未做 5.4/6.0 专属特性（如 LE Audio） |
| 14 | 检查更新，更新留个渠道 | 🟡 https 清单 + **GitHub Release 直读** + sha256 校验 + 启动安装器；安全闸门全部运行时验证，**顺利路径（真清单+真安装包）未验**（无自建更新服务器） |
| 15 | 深色模式、多语言 | ✅ **深色/浅色/跟随系统三档已实现并运行时验证**（`settings.theme` + `:root[data-theme]` 令牌 + 设置卡按钮，见 §5.7）。**多语言经用户 2026-10-24 明确：只需要中文**（m06477）→ 不构成缺口，界面与错误文案保持中文即可，不要再引 i18n 层 |
| 16 | 水印功能（型号显示在右下角） | ✅ **已实现并运行时验证**：`#model-watermark` 固定右下角、`pointer-events-none` + `select-none`、开关在设置卡（`settings.watermark`，默认开） |
| 17 | 后续计划：桌面歌词 | ❌ 未实现（无计划落点） |

### 6.0 用户原话（照抄，作为编号基准）
1. 逆向获取其中的协议和功能实现。2. 重新开发一款 windows 应用程序以及安卓版软件。
3. 要求支持有线连接时一样能实现控制耳机，控制方式可以为蓝牙控制。4. 优先适配 W820NB 双金标版，软件的基础功能齐全，正确运行。
5. 然后适配其它型号，包括 tws 以及头戴式等不同形态的耳机。6. 要支持耳机现在已有以及后续新固件的绝大部分功能，尤其是 anc、eq 等。
7. 软件要实现挂件功能，例如桌面悬浮窗。8. windows 不需要专门适配蓝牙、wifi 等，使用系统自带的。
9. 要能够显示当前的采样率，ldac 的相关设置。10. 安卓版要在通知栏里加入快捷开关，可以切降噪模式，显示当前采样率，类似官方 app。
11. 安卓版要能实现官方 app 的功能，例如我的设备、支持设备、配对弹窗、小组件等。12. UI 要类似图 1，可以添加动漫元素，好看就行。
13. 支持现代的蓝牙版本，例如 5.4、6.0。14. 软件要加一个检查更新功能，更新留个渠道即可。
15. 深色模式，多语言。16. 水印功能，例如将耳机型号作为水印显示在右下角。17. 后续计划：桌面歌词。

## 7. 踩过的坑（省下重来的时间）

- **`snapshot()` 只反映 `pump()` 之后的状态**。连接后先读 `capabilities` 就是 `None`，会把「支持 LDAC」误判成不支持（现场日志：`[preset] 该机型未声明支持 LDAC，跳过预设档位 2`）。`connect_device` 现在先 `pump()` 再套预设。
- `flush` 必须全局串行（`FLUSH_GATE`），否则泵 tick 与命令层各开一个 RFCOMM 会话互相抢回包。
- `BB` 回包要按 BB 头**重算 CRC**；直接把 AA 首字节改 BB 会导致整帧被 `FrameAssembler` 丢弃（表现为「flush 成功但快照全空」）。
- MAC 从 `DEVPKEY` 的接口实例路径里解析时，要取**最后一段里的 12 位十六进制**（`…&0&CC14BC1E960E`），取第一段会拿到空值。
- svelte-check：变量名叫 `state` 会和 `$state` rune 冲突（`Cannot use 'state' as a store`），本仓库统一用 `snap`。
- `RegValue.bytes` 是 `Cow<[u8]>`；`Candidate.blob` 需要 `.to_vec()`。
- 函数参数上**不能写 `///` 文档注释**（只允许 `cfg`/`allow` 等内置属性），要写 `//`。
- 产品库里「纯 USB-C 有线型号」的 UUID 是**空串**而不是 null，`Product::gatt()` 必须过滤空串。
- 音效/ANC 预设要等 `0xD8` 回包拿到组号后才能发 `0xC1`，连接瞬间不要猜组号。
- **`DeviceInformation::GetDeviceSelector()`（LE 全量）只会列出「已配对」或「正在广播」的设备**：本机实测其它设备 602 条、LE 专项 0 条——所以「枚举到 0」不等于枚举坏了，是耳机没在广播。
- **不能靠 `BluetoothSetServiceState` 主动拉起经典链路**：本机实测 A2DP/AVRCP/HFP 返回 `87`(ERROR_INVALID_PARAMETER)、HSP 返回 `1060`(ERROR_SERVICE_DOES_NOT_EXIST)，`fConnected` 仍为 false。别在这条路上再花时间。
- **WinRT 的 `IAsyncOperation` 不是 `Send`**：不能直接在多线程运行时里 `.await`；统一走 `spawn_blocking` + 单线程运行时（`ble.rs::local_runtime`、`winble::request_isolated` 都是这个手法）。
- `BluetoothGetDeviceInfo` 的 `fConnected` 是判断「Windows 到底连没连上耳机」的唯一可靠来源（PnP 里那些 `BTHENUM\...` devnode 在断开后依然存在，不能当连接证据）。
- **音频端点拔线后不会从注册表消失**，只会改 `MMDevices\Audio\Render\{guid}` 的 `DeviceState`（1=ACTIVE 2=禁用 4=不存在 8=未插入）。只判断「键存在」会让「已插线」永远为真（现场：用户已拔线，界面仍显示已插线）。`audio::endpoint_active()` 只认 `1`，并有单测锁住 2/4/8。
- **任何一次写失败都必须判死链**。旧逻辑只匹配「连不上/拒绝/未成功」几种文案，而真实失败文案是 `HRESULT(0x80000013)`（该对象已关闭）——于是 `is_connected()` 恒真，界面「连着却点不动」，泵循环也不重连。
- **写失败后要一直重试重连，不能只试一次**：写完 `0x49` 后耳机短暂停广播，立刻重连会报「没有找到 SPP 服务」。冷却 4 s 的循环重试才自愈。
- **坏回包不能用 `None` 覆盖已知值**：`session.rs` 的 EQ 分支原来写 `= parse_eq(..)`，一条空载荷回包就把界面档位抹掉（插拔线后 EQ 变空白）。已有单测 `bad_eq_reply_keeps_last_known_level`。**电量分支有同一个毛病**（`= parse_battery_percent(..)`，`0xFF` 这种越界值会把已知电量抹成 `--`），2026-10-24 审计发现并改成 `if let Some(..)`，单测 `out_of_range_battery_reply_keeps_last_known_percent`。**新增任何解析分支都要问一句：解析失败时该保留旧值还是清空。**
- **不支持的能力必须拒绝发帧，不能静默成功**：`set_in_ear` 现在先看 `0xD8` 的 `in_ear` 位，false 就 `Err("该机型未声明支持入耳检测（0xD8 能力位 in_ear=false），未发送命令")`。本机 W820NB 双金标实测 `in_ear=false`，所以这条分支真会走到。反过来 **`one_to_two` 没有已取证的能力位，就不要假装门控**——照常下发，并在注释里写明「由设备自行决定」。
- **手工 `cargo build --release` 出来的 exe 会继续用 devUrl**（本机实测 CDP 里 URL 是 `http://localhost:1421/`），一旦没开 dev server 就白屏。原因：Tauri 靠 `custom-protocol` feature 切到内嵌资源，而 `tauri build` 才会自动加它。已在本仓库 `app/src-tauri/Cargo.toml` 加 `[features] default = ["custom-protocol"]`，所以现在 `cargo build --release` 也是内嵌资源（实测 URL 变 `http://tauri.localhost/`）。**交付前必查这一条**。
- **设置保存必须走字段补丁**：`onsavesettings(patch: Partial<Settings>)`，由 `App.svelte::saveSettings` 合并到最新状态再落盘。旧写法 `{...settings, x}` 用的是 MainView 拿到的**旧 prop**，用户连着改两项（先主题再水印）时第二次会把第一项写回旧值——真丢过设置，`scripts/cdp-theme.mjs` 的复原步骤先暴露了这个现象。- **托盘要 `tauri` 的 `tray-icon` feature**；`CheckMenuItem::with_id` 的勾选态要自己按快照刷（`tray::refresh()`），菜单不会自动跟随。

## 8. 未验证 / 不能吹的点

1. `0x91`（HD 编码档）与 `0x48`（LDAC 档）**应用层已不再自动查询**（2026-12-21 随 LDAC 功能下线删除，见 §14）。协议构造器仍在 `core/src/commands.rs`，`Snapshot` 字段与 `apply()` 分支也保留——若将来真要读，回包仍会被解析。历史观测：`0x91` 的能力位 `D8[22] bit0` 本机不存在；`0x48` 在 2026-10-27 BLE 实测有回包（`BB 02 48 01`，标准音质），但旧结论「无回包」至少是状态相关的，读取端必须容忍超时。
2. ANC 组 13 的**完整语义**未取证（只知道字节是组表下标）：UI 用「模式 1..5」+ 明示「组 13 语义以设备能力位为准」。
3. `0xD1` 定时关机的**单位**（分钟/半小时）未确证；当前按分钟。
4. `0xD8` 的 `[20]` 之后位域未取证 → 一律 `false`，不谎报能力。
5. ~~需求 3（插线仍可控）未验证~~ → **已实测通过**（§4.1）。仍缺一项：耳机**正在播放音乐**且插线时，切换 ANC/EQ 是否仍即时生效（本轮只验证了静置与写入，没在有音频流时压测）。
6. 升级渠道的**顺利路径**未验：没有真清单服务器与真 `.exe`/`.msi`，所以「下载成功 → sha256 匹配 → 启动安装器」这一段只有代码与单测，没有端到端证据。安全闸门（http 源、非 msi/exe 后缀、sha256 形状、证书文件解析）**已逐条运行时验证**（见 §4.2）。
7. Android 产物已构建（aarch64 APK，见 §2），但**没有任何真机/模拟器跑过**：`adb devices` 返回空。静态证据只到这些程度——合并清单含 `AncTileService` / `StatusNotificationService` / `StatusWidget` 三个组件与 `FOREGROUND_SERVICE*` / `POST_NOTIFICATIONS` 权限；`classes5.dex` 里含 `StatusNotificationService` / `AncTileService` / `SysAudio` / `AncFrames` 四个类；`res/layout/notification_status.xml` 已打包。**「通知长什么样、点按钮有没有反应」仍属未验证**。
   Android 16 适配的**静态侧已实测**（16 KB 页对齐、`targetSdk 36`、`zipalign -P 16` 通过，见 §2.1），但**真机上的 edge-to-edge 观感与通知栏布局仍未看过**。
8. 倒计时/悬浮窗的界面点击验收未做（dev server 需重启）。
9. 常驻通知的采样率显示的是**端点支持的采样率上限**（`SysAudio.maxSampleRate`），不是「此刻正在放的那一档」——Android 公开 API 不给后者，所以文案写「采样率」而不写「正在播放」。
10. 需求 15（主题）、16（水印）已于 2026-10-24 实现并运行时验证（§5.7）；**多语言按用户决定不做（只要中文）**。仍空着的是 **需求 17（桌面歌词）**——用户自己标为「后续计划」，且前置条件（Windows SMTC 读媒体信息 + 新置顶窗）还没铺。
11. **需求 6「绝大部分功能」在数量口径上仍没做到**：`core/src/commands.rs` + `app/src-tauri` 共出现 29 个不同 `op::` 常量，`opcodes.rs` 全表 205 条。2026-10-27 已把 `0x08/0x09`（游戏）、`0xC9`（名称）、`0xC6`（版本）接入 IPC/UI 并真机验证；`TAP_QUERY/TAP_SET`（0xF0/0xF1）与 `NAME_SET`（0xCA）仍只有构造器、无调用点；OTA 完全没落地。ANC/EQ/电量/LDAC/定时/游戏/名称/版本这几条有真机证据。
12. `set_in_ear` 的新门控只在本机 `in_ear=false` 的设备上走过「拒绝」分支；**「支持侧」走不到**（本机不支持），所以那条成功路径仍属未验证。
13. TWS 形态（左右耳 + 充电盒三路电量、`0xF2` 设备状态）只有 `core` 单测，**没有 TWS 真机**。
14. 重连后 `is_minimized` 仍报 `true`（`getCurrentWindow().unminimize()` 之后），不影响用户手动还原，但说明该状态位不可信——别拿它做逻辑判断。

## 9. 下一步

1. ~~复现「插线 + 蓝牙控制」~~ → 已复现并通过（§4.1）。下一步是在**有音乐播放**时压测切模式，并补 `0x91` 在播放中的回包观察。
2. **补需求 15/16/17**（用户 17 条里唯一整体空着的三条）：深色模式切换 + 多语言（i18n 词表）、右下角型号水印、桌面歌词（沿用悬浮窗机制 + 媒体信息）。
3. **提高需求 6 的覆盖面**：`game_mode`（0x08/0x09）与 `name` 读取（0xC9）/固件版本（0xC6）已于 2026-10-27 接入并真机验证（§12）；仍剩 `tap`（0xF0/0xF1，回包布局未真机验证）、改名写入（0xCA，需 20 字节分包）、提示音/OTA（未取证或高风险）。
4. Windows：快捷键自定义的运行时点按验证；`0x91` 若在「正在播放音频」时有回包则补采样率真值。
5. Android：APK 构建链路已跑通（SDK `D:\Tools\android-sdk`，NDK `27.0.12077973`，JDK `D:\Tools\jdk17`），aarch64 APK 已产出（§2），**Android 16 适配已完成并静态实测**（§2.1）；**下一步需要一台安卓真机**（`adb devices` 为空）才能验收通知栏常驻通知 / 磁贴 / 小组件 / 权限弹窗 / 配对弹窗 / edge-to-edge 观感。
6. ~~升级渠道真正实现~~ → 已实现（`update.rs` + `core/version.rs`），安全闸门已验；**若要真发布**：准备一个 https 清单 + 真安装包与 sha256，再验一次顺利路径（`scripts/cdp-update.mjs` 可直接改用）。
7. 交接纪律：改接口先改 `app/src/lib/api.ts` 与 `types.ts`（唯一 IPC 出口），Rust 侧 `Result<T, String>` + 中文错误；改协议必须回到 `docs/PROTOCOL_*.md` 补依据。

## 10. 文档地图

| 文档 | 内容 |
|---|---|
| `docs/PROTOCOL_SOURCE_8.5.3.md` | 协议来源：包结构、帧格式、CRC 种子、广播解析、opcode 表出处 |
| `docs/PROTOCOL_PAYLOADS_8.5.3.md` | 41 条 opcode 的载荷/回包字节布局（每条带 APK 文件名+方法名+行号） |
| `docs/CAPABILITY_MATRIX_8.5.3.md` | 产品库 345 型号 × 72 字段的统计、W820NB 行、`0xD8` 113 位能力位全表 |
| `docs/FEATURE_PARITY.md` | 官方 App ↔ 本项目的功能对齐审计（P0/P1 缺口清单） |
| `docs/REQUIREMENTS_STATUS.md` | 用户 17 条需求的逐条状态 + 证据分级 + 未实现与卡点（**需求口径以它和 §6.0 为准**） |

## 11. 2026-10-25 本轮：用户 7 条反馈的处理状态与新增机制

用户原话见 `docs/REQUIREMENTS_STATUS.md` 引用的 m06497。逐条落点：

| # | 用户反馈 | 现状 | 证据/位置 |
|---|---|---|---|
| 1 | Windows 音效预设有问题；BLE 通道老是不可用 | 根因是**档位表被硬编码**（旧码把「自定义」当成第 5 档，而 W820NB 的 EQ 组 1 只有 经典/流行/古典/摇滚 四档）＋ BLE 只扫一轮 | `core/src/tables.rs`（官方 `ProtocolConfigurations.getEQ/getANC` 转录）；`app/src-tauri/src/ble.rs` 的 `Engine::connect` 两轮扫描（18 s + 8 s） |
| 2 | 没有开机与预设，只有三种模式 | 模式集改为**按组表生成**（组 13 = 标准/降噪/可调增益环境声/人声增强），预设支持 ANC 档位；开机自启走注册表 Run | `core/src/tables.rs`、`app/src-tauri/src/autostart.rs`、`preset.rs::want_anc` |
| 3 | 连上后没自动切标准模式 | 新增设置项 `autoStandardOnConnect`（默认开），连上后按组表默认档下发 | `commands.rs::connect_impl`、`settings.rs` |
| 4 | 迷你模式里不能切模式/音效 | 悬浮窗已加模式/音效切换（档位来自 `ancModes`/`eqPresets`）；**真机未验**（写这条时耳机不在广播） | `app/src/components/FloatingView.svelte` |
| 5 | 没有实时显示当前模式/音效名称 | `StateDto` 增加 `ancName`/`eqName`/`ancModes`/`eqPresets`，主窗与悬浮窗直接显示名称 | `commands.rs::to_dto` |
| 6 | 迷你窗与主窗应只显示一个、可互切、托盘可切 | `set_window_mode("main"|"floating")` 互斥；托盘勾选项 + 主窗「悬浮窗」按钮 + 悬浮窗「主窗」按钮 | `commands.rs::set_window_mode`、`tray.rs` |
| 7 | 思考添加实用功能 | 本轮加了两项：**单实例守卫**（第二个实例不抢独占通道，只请求已有实例亮主窗）与**托盘「重新连接」** | `lib.rs::single_instance_guard`、`commands.rs::reconnect_last` |

### 新增机制的两条纪律
1. **档位名称只能来自组表**：`edifier_core::tables::{anc_name, eq_name}`，组号来自 `0xD8` 的 `payload[0]&0x0F` 与 `payload[13]`。组号未知时 UI 显示「模式 N / 音效 N」并说明原因，**不许再硬编码中文档位名**。
2. **单实例是硬约束**：控制通道（BLE/SPP）独占，两个进程会互相挤掉，表现就是「BLE 老是不可用」。`instance.lock` 用标准库 `File::try_lock`，进程退出由系统回收，不留死锁。

### 本轮门禁（实测）
- `cargo test -p edifier-core` → **82 passed**（补发查询两条测试后）
- `cargo test -p edifier-connect-next` → **49 passed / 1 ignored**
- `pnpm run check` → **0 errors 0 warnings**
- `cargo build --release --manifest-path app/src-tauri/Cargo.toml` → 单文件 exe（`target/release/edifier-connect-next.exe`）
- 单实例实测：起第二个进程后进程数仍为 1，`focus.req` 被 pump 消费

### 2026-10-25 23:0x 补记：两个把自己坑了的问题

3. **构建产物必须先核对时间戳，否则「改了代码但调用没变」会骗你很久。**
   实测：`target/debug/edifier-connect-next.exe` 的时间戳停在 `2026-10-24 02:40`，而 `app/src-tauri/src/settings.rs` 里的
   `theme` / `watermark` / `autoStandardOnConnect` / `autoConnectLast` / `launchAtStartup` 五个字段是 10-24 05:12 之后才加的——
   **一直没进二进制**。表现是通过 CDP 调 `get_settings` 只回 3 个键，看起来像「保存丢字段」的后端 bug，实际是后端是旧的。
   根因：运行中的进程占着 exe（重建时 cargo 只能更新 `deps/` 下的副本），而 **`cargo test` 根本不重建 bin**。
   **纪律**：给用户验证前先看 `(Get-Item target\debug\edifier-connect-next.exe).LastWriteTime` 是否晚于最近一次源码改动；
   要重建先 `Stop-Process -Name edifier-connect-next,msedgewebview2`。**`cargo test` 不能替代 `cargo build -p edifier-connect-next`。**
   连带影响：此前若干次 CDP 验收可能跑在旧后端上，凡涉及「设置字段 / 档位表 / 自动标准 / 预设生效」的结论都要用新二进制重验。

4. **`0xCC` / `0xD5` 查询在真机上偶发无回包，只发一次就永远是「未知」。**
   `core/src/session.rs` 新增 `reprobe_missing_levels()`：`anc_level` / `eq_level` 为空时每跳补发一次查询，上限 8 次
   （≈2.4 s @300 ms 泵），拿到值立刻停手（避免把「一条命令一次会话」的通道喂成查询风暴）。
   锁定测试 `missing_levels_are_reprobed_then_capped_then_stopped`（会补发 / 有上限 / 拿到即停）。
   这是「连上后界面显示未知档位、音量锁不生效」的根因之一——设备不是不支持查询，是丢包。

## 12. 2026-10-27 本轮：游戏模式 / 设备信息 / 能力位纠正

### 12.1 完成内容

| # | 改动 | 位置 |
|---|---|---|
| 1 | **游戏模式真正可用**：能力位 `D8[17] bit6`、查询 `0x08`、设置 `0x09`、`StateDto.gameOn/gameGroup`、主窗开关 | `core/src/commands.rs`、`core/src/session.rs`、`app/src-tauri/src/commands.rs::set_game_mode`、`app/src/components/MainView.svelte#chk-game-mode` |
| 2 | **设备名/固件版本**：`0xC9`/`0xC6` 只读查询，按能力位补查，主窗「设备信息」卡 | `Session.device_name/firmware_version`、`StateDto.deviceName/firmwareVersion`、`refresh_device_info` |
| 3 | **能力位表纠正**：byte17 bit6 游戏位（旧版写死 false 是错的）、byte20 bit7 双设备、byte18 bit4 风噪、byte22 bit0 HD 档、byte2 bit0 名称、byte3 改名类型、byte16 触控组号、byte25 bit2 插线状态、byte30 bit7 杜比需求 | `core/src/commands.rs::Capabilities`；出处见 `docs/CAPABILITY_MATRIX_8.5.3.md` §5.3.1 |
| 4 | **双设备开关不再假装能用**：后端按 `D8[20] bit7` 拒绝发帧，前端标注「该机型未声明支持」 | `set_one_to_two`、`MainView.svelte` |
| 5 | **修掉「连上后补查不发」**：`connect_impl` 里的 `session_pump_first` 把首轮 `Capabilities` 更新消费掉了，后台泵看不到，导致 `0x91/0x48/0xC9/0xC6/0x08` 从未发出。现在连接成功后显式 `capability_queries()` 排队 | `connect_impl`（设备信息记录之前） |
| 6 | **`0x91` 不再按 LDAC 位发**：只认 `D8[22] bit0`（W820NB 回包 21 字节，没有这一位）；否则超时 | `Session::capability_queries` |
| 7 | **回包超时 ≠ 死链**：`flush` 只对写入失败判死链；`等回包超时`/`设备没有回应` 记录后继续发下一条 | `app/src-tauri/src/ble.rs::is_reply_timeout` |
| 8 | **游戏回包字节序纠正**：`0x08` 是 `[sceneIndex, (groupIndex?)]`，简单机型只有 1 字节；`0x09` 回 `[sceneIndex]`。旧实现按 `[group, scene]` 解析，永远读不到可用开关 | `parse_game_state`、`Session::apply` |

### 12.2 真机证据（W820NB 双金标 `CC:14:BC:1E:96:0E`）

1. **能力位**（`smoke`，BLE）：`game=true wind_noise=false one_to_two=false name=true version=true rename=Bytes30Package tap_group=15 headset_state=false scene_dolby=false`；`nc_group=13 / eq_group=1 / ldac=true / lhdc=false / in_ear=false`。
2. **名称/版本**：`[INFO] name=Some("EDIFIER W820NB 双金标版") firmware=Some("3.0.3")`。
3. **游戏状态**：`0x08` 回 `BB 02 08 00 20 DE`（payload 1 字节 `[0]`）；SPP 下开 `0x09:01` 回 `BB 02 09 01 20 E0`，关 `0x09:00` 回 `BB 02 09 00 20 DF`；重连后查询分别读到 `01/00`。
4. **UI 闭环**：`scripts/cdp-game-info.mjs` → **13/13 通过**；通过主窗 `#chk-game-mode` 点开→点关，`get_state` 回读 `gameOn=true/false` 一致，结束时设备已关闭。UI 同时显示设备名、固件版本，双设备开关为禁用并标注原因。
5. **链路稳定性**：`0x48`（LDAC 查询）2026-10-27 BLE 实测**有回包**（`BB 02 48 01`，标准音质）；`0x91` 因能力位不存在从不发送。切换游戏模式会让耳机短暂重配链路，紧接的 1–2 条命令可能无回包；现在「无回包」不再判死链。

### 12.3 门禁（本轮实测）

- `cargo test -p edifier-core` → **95 passed**
- `cargo test -p edifier-connect-next` → **51 passed / 1 ignored**（2026-10-27 第二轮：含媒体动作解析）
- `pnpm run check` → **0 errors 0 warnings**
- `pnpm run build` → 通过（dist 已更新）
- `cargo build -p edifier-connect-next` → 通过
- `node scripts/cdp-game-info.mjs` → **13/13**（真机 UI）

### 12.4 新增纪律

1. ~~**`0x91` 只能由 `D8[22] bit0` 触发**~~ → 2026-12-21 起应用层不再发 `0x91`（见 §14）。保留此条作为历史纪律：**发出去没人回时不能判死链**，这条至今有效。
2. **回包超时 ≠ 链路故障**。写失败（HRESULT/拒绝/未成功）才判死链；超时要继续发后续命令，否则查询队列会被一条慢命令堵死。
3. **连接首轮 `0xD8` 的补查必须在 `connect_impl` 显式排队**。后台泵只在 `updates.contains(Capabilities)` 时补查，而首轮更新已被 `session_pump_first` 消费。
4. **游戏回包是 `[sceneIndex, (groupIndex?)]`**，简单机型 1 字节；不要把第一批字节当组号。
5. **能力位同名不同叫法要写清**：`isSupportScene`（lib SDK）= `isSupportGameMode`（product_connect），同一字节同一 bit。
6. **改名写入前先做传输层 20 字节分包**：W820NB 的 `rename_type=2`（30 字节上限、需分包、需重启），广播名会变，不能未经真机验证就开放。

### 12.5 仍未做/未验

1. 改名写入 `0xCA`（协议已取证，缺 20 字节分包与改广播名后的重连策略）。
2. 触控映射 `0xF0/0xF1`（回包布局未真机验证；本机 tap 组 15 但灵敏度位为 0）。
3. 带场景组的机型（`0x08` 回包 group>0）需要官方 `SceneModeConfiguration` 场景表。
4. 风噪 `0x5C/0x5D`、入耳 `0xFB/0xFC`、双设备 `0x7C/0x7D` 的**支持侧**成功路径（本机都是 false，只走到拒绝分支）。
5. Android 真机、TWS 真机、耳机 OTA 仍未验收（同 §8）。
6. 游戏模式开/关时链路会短暂重配；`set_game_mode` 当前只发 `0x09` 并用回包更新状态，没有再补一次 `0x08`。真机复测 13/13 已覆盖，但若未来遇到回包丢失，仍以 `refresh_device_info` 兜底。

## 13. 2026-10-27 第二轮：系统媒体控制 + 托盘补齐

### 13.1 完成内容

| # | 功能 | 位置 |
|---|---|---|
| 1 | **Windows 系统媒体信息（SMTC）**：标题/歌手/专辑/来源/播放状态/可用控制 | `app/src-tauri/src/media.rs`、命令 `get_media_info` |
| 2 | **媒体控制**：播放/暂停/上一首/下一首（`TryPlay/Pause/SkipNext/SkipPrevious`） | `media_control`，动作只接受固定枚举 |
| 3 | **主窗「正在播放」卡**：与耳机连接状态无关，掉线时也能控制媒体 | `MainView.svelte` 顶部（`{#if media && media.available}`） |
| 4 | **悬浮窗媒体行**：⏮/⏯/⏭ + 标题/歌手；悬浮窗高度 150 → 184 | `FloatingView.svelte`、`tauri.conf.json` |
| 5 | **悬浮窗尺寸/关闭修正**：显示时显式 `set_size`（show 前后各一次），✕ 改为 `hide`（不再销毁 webview） | `commands.rs::set_floating_size/show_floating_only`、`FloatingView.svelte`、`capabilities/default.json` 加 `allow-hide` |
| 6 | **托盘左键回主窗、右键菜单** | `tray.rs`：`show_menu_on_left_click(false)` + `on_tray_icon_event` |
| 7 | **托盘「游戏模式（低延迟）」勾选项** | `tray.rs`，按 `D8[17] bit6` 启用/勾选，点击调用 `set_game_mode` |

### 13.2 验收证据

1. **媒体正路径**（本机无正式播放器，用 PowerShell WinRT `MediaPlayer` 循环播放 `C:\Windows\Media\Alarm01.wav`）：
   - `get_media_info` → `available=true, sourceApp="powershell.exe", playing=true, canPause=true`；
   - `media_control("pause")` → 再读 `playing=false, canPlay=true`；`media_control("play")` → `playing=true`。
   - 说明：PowerShell MediaPlayer 不提供 WAV 元数据，`title/artist` 为 null；**真实播放器（Spotify/Edge 等）的标题与封面未验**。
2. **UI**：`node scripts/cdp-media.mjs` → **6/6**；
   - 主窗出现「正在播放」卡（耳机掉线时也出现）；
   - 悬浮窗 `innerHeight=184`、`scrollHeight=184`，无纵向溢出；
   - 通过悬浮窗 `#btn-float-media-toggle` 点击暂停/播放，`get_media_info` 回读 `playing=false/true` 一致。
3. **悬浮窗尺寸/关闭**：首次显示 184；点 ✕ 后 target 仍在（hide）；再次「迷你模式」恢复 184。
4. **托盘**：启动日志 `[tray] 已创建托盘图标（菜单：降噪模式 / 音效预设 / 游戏模式 / 迷你模式 / 显示主窗口 / 重新连接 / 退出）`；**原生托盘菜单未做 UI 自动化点按**，左键回主窗与「游戏模式」菜单只能算「已接线、编译通过」，未点按验收。
5. **门禁**：`cargo test -p edifier-core` 95、`cargo test -p edifier-connect-next` **51 passed / 1 ignored**、`pnpm run check` 0/0、`pnpm run build` 通过、`cargo build` 通过。

### 13.3 新增纪律/坑

1. **同步 Tauri 命令里不要 `WebviewWindowBuilder::build`**：会阻塞主线程（实测页面挂起）。悬浮窗由启动配置创建；前端 ✕ 改成 `hide`，不要走「按需重建」。
2. **悬浮窗尺寸只改配置不够**：本机实测配置 184、隐藏时为 154；`show()` 前后各 `set_size` 一次才稳定在 184。
3. **媒体卡不要放在「已连接」分支**：媒体播放与耳机连接无关；放主内容顶部，掉线时仍可控制。
4. **SMTC 只在 Windows**；Android 返回 `available=false`，悬浮窗显示「媒体控制仅 Windows 可用」。
5. **媒体轮询 3 s**：每次读取都走一次 WinRT 会话查询；不要做成 300 ms 级轮询。
6. **播放器可以拒绝控制**：`Try*Async` 返回 false → 中文报错，不假装成功。按钮置灰依据 `canPlay/canPause/canNext/canPrev`。

### 13.4 仍未做/未验

1. **真实播放器的媒体元数据**（标题/歌手/专辑）与封面：只验过 PowerShell MediaPlayer（无元数据）。
2. **托盘原生菜单点按**：左键回主窗、游戏模式勾选项未做 UI 自动化；逻辑已有编译与启动日志。
3. **桌面歌词（需求 17）**：媒体信息已打通，但歌词来源（SMTC 时间轴 + LRC/平台接口）和置顶歌词窗仍未排期。
4. **Android 媒体控制**：没有对应系统 API 封装，当前隐藏/显示「仅 Windows 可用」。

## 14. 2026-12-21 本轮：LDAC 整体下线 + 性能重构（Windows-only）

用户原话（m01457/m01458）：「现在先做windows版本就行，我到时候会叫你做安卓app。1.UI改成苹果风格。2. 现在功能并不完善，有些并没有效果，且无法实现DLAC的话就删除掉相应的按钮以及文件。3.优化软件运行性能。」

### 14.1 LDAC 为什么整体删除（而不是修）

§5 已经实测过：本机 A2DP 渲染端点绑的是 `BthA2dpSrc`，微软自带栈只支持 SBC/AAC，**应用无法让系统侧走 LDAC**。旧实现里那些按钮能做的最多是「把耳机侧档位写进设备」（`0x49`），PC 侧输出依然是 SBC/AAC——留着按钮等于骗用户。因此按用户决定整体下线。

| 删掉的东西 | 位置 |
|---|---|
| LDAC 取证面板 / 按钮 / 预设档位选择器 | `MainView.svelte`、`App.svelte`、`api.ts`、`types.ts` |
| `LdacStack` 结构体、`ldac_stack()`、`parse_driver_binding()`、`windows_build()`、`third_party_bt_audio_drivers()`、`INBOX_DRIVERS` 及其测试 | `app/src-tauri/src/audio.rs`（581 → 423 行） |
| IPC 命令 `set_ldac_mode` / `set_hd_level` / `get_ldac_stack` | `app/src-tauri/src/commands.rs` + `lib.rs` 的 `generate_handler!` |
| `StateDto` 的 `supportsLdac` / `supportsLhdc` / `ldacMode` / `hdSampleRate` / `hdGroup` | `commands.rs::StateDto`、`types.ts` |
| `preset.ldacMode` 字段、`want_ldac()`、LDAC 范围校验 | `app/src-tauri/src/preset.rs` |
| 诊断用 CLI `app/src-tauri/src/bin/ldac.rs`（整文件删除） | 硬编码 MAC、会真的写设备，不该随仓库发 |
| `0x91`（HD 档）/ `0x48`（LDAC 档）的**自动补查** | `core/src/session.rs::capability_queries` |
| `0x49` 的 4500 ms 特例回包窗口 | `ble.rs` / `ble_android.rs`，统一回 `REPLY_WINDOW` = 2500 ms |

**保留**（有意为之，别当残留删）：`core/src/commands.rs` 里的 `LdacMode` / `parse_ldac_mode` / `ldac_query` / `ldac_set` / `HdCodec` / `parse_hd_codec` / `hd_codec_set` 与它们的单测；`Snapshot.ldac_mode` / `hd_codec` 字段与 `apply()` 分支。这些是**已取证的协议知识**，删掉等于丢证据；将来（比如做 Android 版，系统侧真能协商 LDAC）可以直接用。

### 14.2 性能改动（都是结构性问题，不是微优化）

| 问题 | 改法 |
|---|---|
| 后台泵**持会话锁做网络 I/O**：一条超时命令等满 2.5 s，期间 `get_state` 与所有按钮都排锁后面 | 拆出 `ble::send_pending(link, frames)`（纯 I/O，不需要 session）；泵与命令层都是「锁内取 `(link, frames)` → 松锁 I/O → 回包再抢锁 `push_rx`」 |
| 命令层改完档位要等下一个 300 ms 泵 tick 才真正发出去，界面 `sync()` 读到旧值 → 用户感觉「切模式慢」 | 新增 `commands::flush_now(&AppState) -> usize`：立即收发 + `pump()`。所有 setter 与 `refresh_device_info` 都改走它 |
| 命令层 `flush_now` 与泵的 `send_pending` 并发收发，回包无 opcode 关联会互相抢 | `ble.rs` 加 `static FLUSH_GATE: tokio::sync::Mutex<()>`，`send_pending` 全程串行 |
| `to_dto` 每次都两次枚举 `MMDevices\Audio\Render`（`current()` + 未缓存的 `wired_usb()`） | `audio.rs` 加 `all_endpoints()` + 2 s `OnceLock` 缓存；`wired_usb()` / `find_best()` 都基于它 |
| 每次 `state-changed` 都跑一遍 `get_ldac_stack()`，它枚举整个 `HKLM\SYSTEM\CurrentControlSet\Services` | 随 LDAC 下线一起删除（单次收益最大的项） |
| SMTC 每次读取都 `spawn_blocking` 新建 runtime + `CoInitializeEx`，前端每 3 s 轮询一次 | `media.rs` 加常驻 `smtc` 线程（`OnceLock<mpsc::Sender<Job>>`），runtime 与 COM 只初始化一次 |
| `list_supported_models` 每敲一个字都重新解析 1.06 MB JSON | `ProductDb::shared()`（`OnceLock`），`builtin()` 改为返回它 |
| `focus.req` 每 300 ms 走一次 `app_config_dir()` + `exists()` | 启动时算一次路径，每 4 拍（≈1.2 s）检查一次 |
| 正式版每条命令都逐字节 `format!`+`join` 拼 hex 日志 | `ble::trace_frames()` 读 `EDC_TRACE` 环境变量，默认关闭 |
| 前端三个 `onStateChanged` 监听各发一次 IPC；`sync()` 还置 `busy` 把按钮全禁用 | 合并为一个监听；`sync()` 走 `quietly()` 不置 `busy`；加 `syncInFlight/syncQueued` 合并突发 |
| 媒体轮询在窗口不可见时照跑 | `refreshMedia()` 按 `document.visibilityState` 门控 |

### 14.3 顺手修掉的功能缺陷

1. **倒计时显示会冻结**：原来只靠 `state-changed` 刷新，安静设备上标签几分钟不动。改为 `MainView.svelte` 本地 1 s 走秒（`countdownAnchor` + `clockTick` + `countdownLeft` 派生），后端值到了就重新锚定。
2. **断开后过期倒计时会误关机**：`disconnect_device` 不清 `countdown`，过期检查在 `if let Some(s)` 里静默失效，下次连上第一条 tick 就发 `0xCE`。现在断开时 `take()` 并 emit `countdown-cancelled`。
3. **`0xCE` 门控用错能力位**：改用 `is_support_shutdown`（`0xD8` 字节 10 bit0），不是 `supports_timer_shutdown`。`StateDto` 新增 `supportsShutdown` 单独暴露；主窗「耳机软关机」与「开始倒计时」都按它置灰并给出原因。
4. **定时关机没有能力门控**：`set_time_off` 现在先查 `is_support_timer_shutdown`，false 就拒绝发帧；发出后 `flush_now` 让界面立刻看到新值。
5. **预设里的音效档位绕过组表校验**：`connect_impl` 改为按 `eq_group_index` + `tables::eq_name()` 校验，查不到就跳过并记日志。
6. **开机自启状态会说谎**：`autostart::is_enabled()` 现在比对注册表里的 exe 路径与 `current_exe()`；`App.svelte` 挂载时补调 `launch_at_startup_state()`（原来恒显示关闭）。
7. **设置回滚不对称**：`set_settings` 里自启失败时，除回滚磁盘，还会把快捷键注册退回旧值，否则会出现「界面显示旧键、实际按新键才响应」。
8. **升级器两处安全/阻塞问题**：`curl` 加 `--proto-redir =https`（防 https→http 降级绕过 `require_https`）；`curl_get` / 下载 + sha256 全部包进 `tokio::task::spawn_blocking`，不再阻塞 async 执行器。

### 14.4 本轮门禁（实测）

- `cargo test -p edifier-core` → **95 passed, 0 failed**
- `cargo test -p edifier-connect-next` → **46 passed, 0 failed, 1 ignored**（比 §12.3 的 51 少，差额是随 LDAC 一起删掉的测试）
- `pnpm run check` → **0 errors, 0 warnings**
- `pnpm run build` → 119 modules，`dist/assets/index-gpXkFL1_.css` 22.29 kB、`index-h6FGmomc.js` 101.70 kB
- `cargo build -p edifier-connect-next` → 通过

### 14.5 本轮纪律

1. **改完 Rust 侧立刻核对行尾**：本仓库 `core.autocrlf=false` 且没有 `.gitattributes`，HEAD 里 `ble.rs`/`lib.rs`/`preset.rs` 是 CRLF，其余是 LF。用 PowerShell `WriteAllLines`/`Out-File` 改文件会一律写成 CRLF，diff 立刻膨胀成整文件重写（本轮 `commands.rs` 曾从 309 行变成 2807 行）。要保 LF 就用 `[System.IO.File]::WriteAllText($p, $t, (New-Object System.Text.UTF8Encoding($false)))`，并且先 `-replace "`r`n", "`n"`。
2. **`.NET` 的文件 API 不跟随 `cd`**：`[System.IO.File]::ReadAllText('AGENTS.md')` 会去进程工作目录找，必须传绝对路径。
3. **命令层写完立刻 `flush_now`**，不要依赖泵 tick：这是「切模式慢」的根因，也是界面显示旧值的根因。
4. **能力位没有的开关必须置灰 + 说明原因**，不要让用户点了没反应（本轮把定时关机、软关机、倒计时都按能力位置灰了）。
5. **删功能要删干净**：UI 按钮 → `api.ts` → IPC 命令 → `generate_handler!` → `StateDto` 字段 → 前端 `types.ts` → 后端实现 → 诊断 CLI，缺一处就会留下「按钮没了但命令还在」或「字段还在但没人填」。

### 14.6 本轮遗留（第 1–3 项已在 §15 完成）

1. ~~本机 MSI 尚未用本轮源码重建~~ → 已重建（§15.2）。
2. ~~CI 只构建 Windows 但尚未推送验证~~ → 已推送并全绿（§15.2）。
3. ~~真机复测~~ → 已用 CDP 脚本对真机验收（§15.2）。
4. 桌面歌词（需求 17）仍未做。

## 15. 2026-12-21 第二轮：用户 6 条反馈（UI/行为）

用户反馈（m02683）逐条落点与验收方式。**全部经 CDP 真机脚本验收**（W820NB 已连接，`scripts/cdp-round14.mjs` 26/26）。

| # | 反馈 | 改法 | 位置 |
|---|---|---|---|
| 1 | 「耳机软关机」按钮漂在卡片外 | 改为「立即关机」并入「倒计时关机」卡按钮组，删掉孤立的右对齐 `<div>` | `MainView.svelte`（`#btn-shutdown`） |
| 2 | 升级源要默认指向本仓库 | `DEFAULT_UPDATE_FEED` 常量 + `resolved_update_feed()`；**空串回落到默认**而不是「关闭更新」——旧存档里是 `""`，按「关闭」处理会让老用户静默失去更新提示 | `settings.rs`、`commands.rs::get_update_info/check_update` |
| 3 | 「可调增益环境声」名字怪 | 组 13 第 3 档显示名改「环境声模式」；**只改本机取证过的组 13**，其余组保持官方转录名 | `core/src/tables.rs` |
| 4 | 人声增强点了没反应 | 根因是预设 `lockAnc` 每 2 s 把档位改回；改为**锁定跟随应用内切档**（`set_anc_level` 成功后更新 `preset.anc_level` 并落盘），锁定只防耳机按键切走 | `commands.rs::set_anc_level` |
| 5 | 迷你窗要能改大小 | 三档预设 300×168 / 320×184 / 380×236，存 `settings.floating_width/height`；主窗设置卡与迷你窗 ⤢ 按钮都能切 | `settings.rs`、`commands.rs::set_floating_size`、`FloatingView.svelte` |
| 6 | 迷你窗布局 + 电量圆环 | 重写：电量环（conic-gradient，环径随窗高 46/54/64）+ 型号 + 降噪/音效名 + 媒体行 + 档位 pills；三档均无溢出 | `FloatingView.svelte` |

### 15.1 本轮纪律

1. **「点了没反应」先做阴性对照再改代码**：本轮先临时关掉 `lockAnc` 逐档验证，确认设备四档都正常、问题在预设锁定逻辑，才动 `set_anc_level`。没有这一步就会去改协议层。
2. **锁定类功能要区分「谁改的」**：耳机侧按键改 → 要纠正；应用内主动点 → 不该纠正，且应更新锁定目标。否则用户会认为按钮坏了。
3. **迷你窗尺寸不要靠拖边框**：`decorations:false` + `transparent:true` 的窗口边角很难命中，给预设档位按钮更可靠（`tauri.conf.json` 仍保持 `resizable:false`）。
4. **量迷你窗尺寸必须先切到 floating 模式**：隐藏态 `innerHeight` 读 154，显示后才是 184。脚本断言尺寸前先 `set_window_mode('floating')`。
5. **CDP 断言首跑可能早于页面 sync**：`shutdownBtnExists:false` / `ancButtons:null` 多为时序，重跑即通过；持续为 null 才是真缺陷。

### 15.2 本轮门禁（实测）

- `cargo test -p edifier-core` → **95 passed**
- `cargo test -p edifier-connect-next` → **48 passed, 1 ignored**
- `pnpm run check` → **0 errors, 0 warnings**
- `pnpm run build` → 119 modules，`index-bRNS8-d7.css` 24.17 kB、`index-DNUoacps.js` 104.70 kB
- `pnpm tauri build --ci` → MSI 4.41 MiB / exe 12.72 MiB（11:30）
- CDP：`cdp-round14.mjs` **26/26**、`cdp-theme.mjs` ALL PASS、`cdp-media.mjs` 6/6、`cdp-game-info.mjs` 13/13、`cdp-switch-latency.mjs` 177 ms
- CI run `50721688873`（commit `e186088`）→ **completed success**，产物 `edifier-connect-next-windows-x64` 4.33 MB

### 15.3 仍未做

1. 桌面歌词（需求 17）仍未做。
2. 升级渠道顺利路径（真清单 + 真安装包 → 下载 → sha256 → 启动安装器）未端到端验证。
3. 托盘原生菜单点按仍未做 UI 自动化。
4. Android 版按用户要求推迟（「我到时候会叫你做安卓app」）。

## 16. 2026-12-21 第三轮：用户 8 条反馈（迷你窗重排 / 不支持项移除 / 免安装单文件 / 新 logo）

| # | 反馈 | 改法 | 位置 |
|---|---|---|---|
| 1 | 迷你窗切换大小时布局与按键要实时重排 | 按 `window.innerWidth/innerHeight`（`$state` + `resize` 监听）派生 `tier`（`vh>=220` l / `>=175` m / 其余 s），三档密度表 `D` 同时驱动环径（68/50/38）、字号（16/13/11）、间距、pill 与按钮尺寸；根节点带 `data-tier`/`data-vh` | `FloatingView.svelte` |
| 2 | 不支持的功能直接移除 | 能力位 false 的功能不再渲染（不置灰）：降噪卡 `{#if snap.supportsAnc}`；游戏与风噪卡条件改 `supportsWindNoise \|\| (supportsGameMode && gameGroup===0)`；定时关机卡 `{#if snap.supportsTimerShutdown}`；倒计时/立即关机卡 `{#if snap.supportsShutdown}`；功能开关卡 `{#if snap.supportsInEar \|\| snap.supportsOneToTwo}`。W820NB 上「功能开关」整卡消失；FloatingView 的 ANC 档位组同样门控 | `MainView.svelte`、`FloatingView.svelte` |
| 3 | 只构建免安装单文件，不要安装程序 | `tauri.conf.json` bundle `active:false`、删 `targets:["msi"]`、icon 数组补 128@2x 与 256；`tauri build --ci` 只产 `target/release/edifier-connect-next.exe`（13,374,464 B），不再生成 MSI | `app/src-tauri/tauri.conf.json` |
| 4 | 构建时推送 GitHub 由 CI 构建 | build.yml 的 job/step 改名 executable，upload path 改 `target/release/edifier-connect-next.exe`（保留 artifact 名与 `if-no-files-found: error`） | `.github/workflows/build.yml` |
| 5 | 显示当前模式与音效、切换及时变 | hero 设备卡加 `#cur-anc` / `#cur-eq` meta-chip；FloatingView 加 `#float-cur-anc` / `#float-cur-eq`；实测点击→文本更新 176/183 ms。**用户纠正：文案写「模式」不写「降噪模式」**（「这应该是显示模式，不应该显示降噪」）——卡标题 `降噪模式`→`模式`、chip `降噪 · X`→`模式 · X`、迷你窗同样改 | `MainView.svelte`、`FloatingView.svelte` |
| 6 | 开机预设卡排布过于紧凑 | 单行 8 个 pill 拆成「降噪档位」「音效预设」两组两行（两组间分隔线、`flex-wrap gap-2`），锁定 checkbox 与说明保留 | `MainView.svelte` |
| 7 | 探索 LE Audio | **结论：该耳机不支持**。三层证据：产品库 W820NB 双金标（id 187）无任何 LE Audio/LC3 字段；官方 App 反编译源码 grep `LC3|LE Audio|LEAudio|isochronous` 无实现；`0xD8` 能力位表无 LE Audio 位（仅 `[22] bit0` HD 编码位且本机为 0）。Windows 侧走系统 A2DP（SBC/AAC） | 调研，无代码 |
| 8 | 换软件 logo | Pillow 8× 超采样（1024）生成：蓝紫对角渐变圆角方 + 白色耳机字形 + 耳罩 accent 圆点。重写 `app/src-tauri/icons/{32x32,128x128,128x128@2x,256x256}.png` 与 `icon.ico`（多尺寸）；新增 `app/public/logo.svg`、`index.html` 挂 favicon、MainView 标题栏加 `<img src="/logo.svg" class="h-7 w-7 rounded-[7px]">` | `app/src-tauri/icons/*`、`app/public/logo.svg`、`index.html`、`MainView.svelte` |

### 16.1 本轮门禁（实测）

- `cargo test -p edifier-core` → 95 passed
- `cargo test -p edifier-connect-next` → 48 passed, 1 ignored
- `pnpm --dir app run check` → 0 errors 0 warnings
- `pnpm --dir app tauri build --ci` → 只出 `target/release/edifier-connect-next.exe` 13,374,464 B（12:56:50）
- CDP：`scripts/cdp-round15.mjs` **26/26**（本轮新增）、`cdp-round14.mjs` **26/26**、`cdp-theme.mjs` ALL PASS、`cdp-media.mjs` 6/6、`cdp-game-info.mjs` 13/13、`cdp-switch-latency.mjs` 171 ms
- 真机：三档 tier s/m/l 对应 ring 38/50/68、font 11/13/16、overflow 0；`#cur-anc`/`#cur-eq` 点击更新 176/183 ms
- CI run 50733191587（commit 751adba）→ **completed success**，artifact edifier-connect-next-windows-x64 3,948,471 B（zip 内 target/release/edifier-connect-next.exe 13,378,560 B）

### 16.2 本轮纪律

1. **「不支持」= 不渲染**（用户 2026-12-21 第 2 条）：能力位为 false 的条目整行/整卡 `{#if}` 掉，不留置灰和说明文案；整卡空则整卡消失。此前「置灰+说明原因」的规则（§14.5-4）不再适用。
2. **布局 tier 用实测窗口尺寸，不用 settings prop**：`set_floating_size` 的 Promise 回来才更新 prop 会慢一拍；`window.innerWidth/Height` + resize 监听即时。
3. **真机刚切过 ANC 后的一小段时间里 EQ 写不进去**（设备侧行为）：`cdp-round15.mjs` 先测音效再测降噪；顺序反了会误报「点音效没反应」。
4. **改 UI 文案要同步测试脚本**：把「降噪模式」改「模式」时，`cdp-round14.mjs`/`cdp-round15.mjs` 里按文本找卡片的 `find(...includes('降噪模式'))` 要改成 `querySelector('h2').textContent.startsWith('模式')`；`cdp-game-info.mjs` 的「UI 标出双设备不支持」断言在移除后要改成「不再显示双设备连接」。
5. **本机有捆绑 Python（Pillow 12.3.0）**：`load_workspace_dependencies` 给的 `python.exe` 可用（PATH 上没有 `python`）；`pnpm` 在 `C:\Users\84561\AppData\Roaming\npm\pnpm.cmd`，要先加 PATH。

## 17. 2026-12-21 第四轮：组 13 只留三种模式 + 经典链路的 SPP 快路径

用户原话（m05778）：「1.我再说一遍没有人声增强模式，只有标准，降噪，环境声三种模式。2.有线连接的时候依然使用蓝牙对耳机进行操控这个好像已经实现了。」

### 17.1 组 13 只保留三档

- `core/src/tables.rs` 组 13 从四档改为三档：`1 标准 / 2 降噪 / 3 环境声模式`，删掉 `anc(4, "人声增强")`。
- 依据是**用户对真机模式集的确认**（耳机自身的模式循环里没有第 4 档）。协议层 level 4 确实能被写入（此前阴性对照验证过），但那一档不是用户可见模式，继续在 UI 里展示等于编了个不存在的模式。`docs/PROTOCOL_*.md` 是 APK 官方组表的转录，保持原样不改（那是取证材料，不是本设备的模式集声明）。
- 同步：`tables.rs` 测试 `w820nb_anc_group_13_matches_official_table` 断言 `anc_name(13,4)==None`；`MainView.svelte` 未连接时的预设回退表第 3 档改「环境声模式」；`cdp-round14.mjs` 的「手动切档不被锁定改回」改为通用逻辑（任选一个与当前不同的档位，不再依赖某一档名）；`cdp-round15.mjs` 预设卡按钮数断言 8 → 7。

### 17.2 快速连接：经典链路已连接时直连 SPP

用户问「有没有可以快速连接的方法？」（m05711）。原来 `Engine::connect` 一律先 BLE 两轮扫描（18 s + 8 s + 1.2 s 间隔）再退 SPP，最坏要 27 s 才开始试经典链路；而 Windows 已经用经典蓝牙在放音乐时 BLE 广播常常稀疏甚至扫不到，用户看到的就是「连不上/很慢」。

现在开头加一条快路径：`winble::rfcomm::classic_connected(mac) == Some(true)` 时**先**走 `connect_spp`（RFCOMM 建链 + 一条 `0xD8` 验证，通常 1–3 s），失败再回落到原来的 BLE 扫描顺序。插 USB 线时 `fConnected=false`，仍走 BLE 优先，不会破坏「有线时用 BLE 控制」。

实测：启动到 `get_state.connected=true` **4.2 s**（同一台机器、同一只耳机，改前 45 s 预算耗尽仍失败）。

### 17.3 有线时用蓝牙控制

需求 3 已于 2026-10-23 端到端验收（插线/拔线/插回三态控制在线、60 s 掉链 0 次，§4.1），无需新开发；本次用户也确认「好像已经实现了」。

### 17.4 本轮门禁（实测）

- `cargo test -p edifier-core` → **95 passed**
- `cargo test -p edifier-connect-next` → **48 passed, 1 ignored**
- `pnpm run check` → **0 errors, 0 warnings**
- `pnpm --dir app tauri build --ci` → 单文件 exe **13,374,464 B**（13:41:35）
- CDP：`cdp-round15.mjs` **26/26**、`cdp-round14.mjs` **26/26**、`cdp-theme.mjs` ALL PASS、`cdp-media.mjs` **6/6**、`cdp-game-info.mjs` **13/13**、`cdp-switch-latency.mjs` 359 ms（含设备回包）
- 真机 `get_state.ancModes` = `["标准","降噪","环境声模式"]`，`supportsShutdown=true`

### 18. 2026-12-21 第 7 轮：电量充电 / 悬浮窗歌词 / DIY 外观 / 多快捷键 / 空闲回收 / 托盘去空白

用户原话（本轮）：1.插线后电量显示有问题。2.要求显示充电效果。4.充电到100%弹出提示。5.悬浮窗显示歌词，要求能够充当歌词显示，且背景默认透明。6.要求能Diy主题，以及软件和悬浮窗背景。7.多一些快捷键选项，要求能够指定一些功能并设置其快捷键。8.注意性能占用方面，要求能设置在没有显示主窗口以及悬浮窗只有一个托盘在的时候能够设置时间回收页面资源，只保留其功能运行，但是在打开的时候又需要能快速打开。9.托盘菜单中的子菜单不要显示空白选项，只显示有的。

#### 18.1 做了什么

| 条 | 改动 | 位置 |
|---|---|---|
| 1/2/4 | `StateDto.charging` 改为「设备自报 或 插着 USB 线」；新增 `chargingByCable` 标出这是推断值（本机 `0xF2` 无回包，拿不到设备自报充电位）。主窗电量环下 `#charge-state` 显示「充电中 / 已充满 / 电量」。`AppState.charge_alert_armed` 上膛标记 → 跨到 100% 时后端 `emit("charge-full")` → 前端 notice「耳机电量已充满 100%」；设置 `chargeAlert` 默认开 | `commands.rs::to_dto`、`lib.rs` 泵循环、`MainView.svelte` |
| 5 | 新模块 `lyrics.rs`：本地 .lrc 解析（[offset:] 偏移 / 增强型 `<mm:ss.xx>` 逐字标签 / `[mm:ss:xx]` 三段按秒:小数秒 / 纯文本标 synced=false）；`get_lyrics` 按标题或「标题 - 歌手」找文件；`media.rs` 加 `position_ms/duration_ms/captured_at_ms`；前端 1 s `tick` 外推位置 + 二分找当前行 → 悬浮窗 `#float-lyric`；`settings.lyricsDir` | `lyrics.rs`（13 单测）、`media.rs`、`App.svelte`、`FloatingView.svelte` |
| 6 | `settings.accent` / `mainBackground` / `floatingBackground` / `backgroundDim`；`import_background`（复制进配置目录 backgrounds/，内容哈希命名，20 MB 上限，扩展名白名单）/ `read_background`（data URL，防路径穿越）；前端 `$effect` 自动 apply（强调色写 --accent 三个令牌）；`FloatingView` 的 `data-bg` 关掉玻璃底 | `settings.rs`、`commands.rs`、`App.svelte`、`app.css` |
| 7 | `settings.shortcuts: Vec<ShortcutBinding>` + `SHORTCUT_ACTIONS` 16 个动作；校验：未知动作 / 重复动作 / 重复键 / 与悬浮窗主键冲突都拒绝；`lib.rs::register_shortcuts` 全量注销再逐条注册 + `run_shortcut_action` 分发；`set_settings` 的 shortcut_changed 覆盖 shortcuts 并带回滚；主窗设置卡 `#sel-shortcut-action` / `#inp-shortcut-accel` / `#btn-add-shortcut` | `settings.rs`、`lib.rs`、`MainView.svelte` |
| 8 | 新模块 `reclaim.rs`：`note_visibility` / `should_reclaim` / `reclaim`（`win.destroy()` 销毁 webview）/ `ensure_window`（`run_on_main_thread` + channel **同步**等主线程按 `from_config` 重建）；泵每 4 拍**主动查** `is_visible()`（`hide()` 不发 WindowEvent，靠事件记时会永远不开始）；`show_main_only` / `show_floating_only` 先 `ensure_window`；`settings.idleReclaimMinutes`（默认 0=关，上限 1440） | `reclaim.rs`、`lib.rs`、`commands.rs` |
| 9 | `tray.rs::refresh` 按 `anc_modes(g)` / `eq_presets(g)` **重建子菜单项**（Tauri 2.12 的 CheckMenuItem 没有 `set_visible`，只能 `remove`/`append`，集合不变时不动菜单避免闪烁）；组号未知时挂一条禁用的「连接耳机后可用」占位；`game-mode` 能力位 false 时 `menu.remove` 整项摘掉 | `tray.rs` |

另修：`set_settings` 成功后 `emit("settings-changed", settings)`，另一个窗口的 settings 跟着更新（否则主窗改歌词目录/背景图，悬浮窗不生效 —— CDP 测试暴露）。

#### 18.2 GitHub 调研（用户要求「先去 GitHub 找类似功能已经实现了的，借鉴方法，Rust 为主，注意性能」）

- `oneincase/media-bridge`（Rust，Windows GSMTC / macOS MediaRemote / Linux MPRIS 系统媒体中间件）—— 最值得借鉴：
  - **位置外推**：轮询只给锚点（`position_ms + updated_at_ms`），消费端 `position_at(now)` 自己算 → 不必为进度把轮询调密。→ 我们加了 `captured_at_ms`，前端 `playbackPos = positionMs + (Date.now() - capturedAtMs)`，1 s tick 重算（SMTC 仍 3 s 轮询）。
  - **LRC 细节**：`[offset:±ms]`；增强型 `<mm:ss.xx>` 逐字标签剥离（`a < b > c` 不能误剥）；`[mm:ss:xx]` 三段按 `mm:ss:frac` 不是 `hh:mm:ss`；小数秒按位数换算（1位×100/2位×10/3位原值）；无时间戳的纯文本歌词单独标 `synced=false`；`[Chorus]` 分段不当元数据。→ 都抄进 `lyrics.rs`。
  - **只缓存命中的歌词查询，不缓存未命中**：用户可能播放中途才补 .lrc。→ 前端 `refreshLyrics` 命中才锁 key。
  - 事件只报变化、空闲降频（无媒体 2 s）→ 我们已有 visibility 门控 + 3 s。
- `tranxuanthang/lrcget`（Rust/Tauri LRC 工具）：小数秒按位数、一行多时间标签 → 与上面一致，已吸收。
- `WXRIW/Lyricify-App`（C#，桌面歌词最流行）只看了定位，未抄代码（非 Rust）。
- 结论：不引新依赖（避免拉 `regex` 等），只用 std；`lyrics.rs` 解析零依赖，单测 13 个。
- 未做：在线歌词（LRCLIB）——要发歌名给第三方，本轮不做。

#### 18.3 本轮门禁（实测）

- `cargo test -p edifier-core` → 95 passed
- `cargo test -p edifier-connect-next` → **63 passed, 1 ignored**（新增 15 个：settings 3 + lyrics 13(含旧) ...）
- `pnpm --dir app run check` → 0 errors 0 warnings
- `pnpm --dir app tauri build --ci` → 单文件 exe 13,580,800 B（16:11）
- CDP：`cdp-round16.mjs` **26/26**（新功能）、`cdp-round16b.mjs` **10/10**（歌词+外推）、`cdp-round16c.mjs` **4/4**（真实回收:60 s 到点 targets=0 → 第二实例 focus.req → 1 s 内重建 targets=2）
- 回归：`cdp-round14.mjs` 26/26、`cdp-round15.mjs` 26/26、`cdp-theme.mjs` ALL PASS、`cdp-media.mjs` 6/6、`cdp-game-info.mjs` 13/13、`cdp-switch-latency.mjs` 406 ms
- 歌词端到端：Chrome 播 6 s wav（页面 title=LyricTestSong）→ SMTC title 可读 → .lrc 命中 → 悬浮窗 8 s 内看到 3 句轮换（外推生效）

#### 18.4 本轮坑

- Tauri 2.12 的 `CheckMenuItem` **没有** `set_visible` → 只能从 `Submenu` / `Menu` 上 `remove`/`append` 子菜单项。
- `WindowEvent` 没有「隐藏」事件：`hide()` 之后 `on_window_event` 不会触发 → 空闲计时必须由泵主动查 `is_visible()`。
- `run_on_main_thread` 是异步投递：`ensure_window` 必须用 channel 等主线程建成再返回，否则调用方当次 `get_webview_window` 拿到 None。
- CDP `Runtime.evaluate` 的 rejected Promise 只会给 `exceptionDetails`（没有 `.value`）；测试要在页面里 `.then(()=>'ok').catch(e=>'ERR:'+e)` 折成字符串。
- `$effect` 里 applyAccent 才能覆盖「直接调 set_settings 改 accent」的路径（只放 saveSettings 不够）。
- 改设置后要 `emit("settings-changed")`：两个窗口各有自己一份 `settings` 前端状态。
- 快捷键动作 label 不要写已删的旧文案（此前把「耳机软关机」写进快捷键 label，被 cdp-round14 的「旧文案已消失」断言抓住）→ 改「立即关机」。
- Chrome 是唯一可用的 SMTC 播放源（无播放器时）：`chrome.exe --user-data-dir=%TEMP%\chrome-smtc-test --autoplay-policy=no-user-gesture-required file:///.../play.html`（页面 `<title>` 就是 SMTC 标题；`durationMs` 来自 audio 元素）。

## 19. 2026-12-21 第 8 轮：迷你窗音乐模式 + 歌词翻页 + 播放器识别

用户原话：「1.我要的是能够在迷你窗上显示歌词，可以让迷你窗有一个上下翻页的功能，检测到音乐播放的时候，就自动切换到专门播放音乐的界面，只在右上角显示小圆圈电量，然后下面显示歌词和切换歌曲。2.要能识别或者指定音乐播放器，用于监控歌曲歌词。3.思考并添加更过相关实用功能。」补充：「指定播放器是识别当前正在使用的音乐播放器，然后监控，并且以预设能识别主流播放器。」

### 19.1 做了什么

| 项 | 做法 | 位置 |
|---|---|---|
| 音乐模式自动切换 | `FloatingView` 增加 `data-mode="music|device"`。`music = musicModeAuto && media.available && media.playing && !manualDevice`。暂停/无媒体 → 自动回设备界面并把「手动回设备」标记复位 | `FloatingView.svelte` |
| 音乐模式界面 | 顶栏右侧只有一个很小的圆环电量（`#music-battery`，22/26/30 px 随窗高）；中间歌词（上一句淡 / 当前句高亮 / 下一句）；底部 `⏮ ⏸ ⏭`（沿用 `#btn-float-media-*` 三个 id）+ 歌名 + 细进度条 `#music-progress`；窗口按钮改为悬停才显示（`hovered`），按 `设备`（`#btn-music-to-device`）或 Esc 手动回设备界面 | `FloatingView.svelte` |
| 歌词上下翻页 | `pinned: number|null` 存「手动翻到的那一行」：翻页时 `focus = clamp((pinned ?? baseIndex) + delta, 0, n-1)`，翻回当前句自动解除 pin。入口三处：右侧 `#btn-lyric-prev/#btn-lyric-next`（▲▼）、键盘 ↑↓、滚轮。离开当前句时出现 `#btn-lyric-back`「回到当前 · i/n」；停手 8 s 自动回到跟随；换歌清 pin | `FloatingView.svelte` |
| 播放器识别 | `media::list_sessions(preferred)` 枚举 `GetSessions()`（返回 AUMID/标题/歌手/playing/isCurrent/preferred），按「播放中 → 当前会话 → 指定」排序；`player_label()` 内置 23 条主线播放器关键词表（Spotify/QQ音乐/网易云/酷狗/酷我/Apple Music/iTunes/foobar2000/MusicBee/媒体播放器/AIMP/PotPlayer/咪咕/Winamp/MediaMonkey/Strawberry/洛雪/YesPlayMusic/Chrome/Edge/Firefox），认不出原样返回（长 AUMID 截断） | `media.rs`、命令 `list_media_sessions` |
| 指定播放器 | `settings.preferredPlayer`（AUMID，仅允许字母数字 `. _ - !`）；`pick_session(preferred)`：指定且该会话在 → 用它，否则回落 `GetCurrentSession()`（指定了一个没开的播放器不能变成「永远没媒体」）。`snapshot/control/get_lyrics` 都走同一套选择，**看到谁就控制谁** | `media.rs`、`settings.rs`、`commands.rs` |
| 实用功能 | 歌词整体偏移微调 `settings.lyricOffsetMs`（−0.5s / +0.5s / 归零，界线 ±30 s，叠加在 LRC `[offset:]` 上）；无歌词时显示歌名+歌手（`#music-no-lyric`）而不是假装有词；进度条；`musicModeAuto` 可关（关掉就永远停在设备界面） | `App.svelte`、`MainView.svelte`、`FloatingView.svelte` |
| 设置界面 | 主窗设置卡新增「音乐播放器与歌词」：`#sel-preferred-player`（自动 + 检测到的播放器）、`#btn-scan-players`、`#player-detected` 文案、`#btn-lyric-offset-minus/plus/reset`、`#lyric-offset-value`、`#chk-music-mode` | `MainView.svelte` |

另修：`set_settings` 的 `settings-changed` 广播到达后立刻 `refreshLyrics()`（原来要等下一次 3 s 轮询，表现是「清空歌词目录后悬浮窗还挂着旧歌词」——CDP 抓到）。

### 19.2 本轮门禁（实测）

- `cargo test -p edifier-core` → 95 passed
- `cargo test -p edifier-connect-next` → **65 passed, 1 ignored**（新增 `player_label_recognizes_mainstream_players`、settings `player_and_lyric_offset_fields_are_validated` 与旧存档默认值断言）
- `pnpm --dir app run check` → 0 errors 0 warnings
- `pnpm --dir app tauri build --ci` → 单文件 exe 13,776,896 B（17:49:56）
- **`cdp-round17.mjs` → 32/32**：自动进音乐模式 / 小圆环位置尺寸 / 三行歌词 / ▲▼ 翻页 / ↑↓ / 滚轮 / 回到当前 / 设备按钮 / 暂停退出+恢复进入 / 无歌词降级 / 关自动模式 / 播放器识别与指定+不存在回落 / 偏移按钮
- 回归（停掉 Chrome 让媒体为空，即设备模式）：`cdp-round14.mjs` 26/26、`cdp-round15.mjs` 26/26、`cdp-round16.mjs` 26/26、`cdp-theme.mjs` ALL PASS、`cdp-game-info.mjs` 13/13、`cdp-round16b.mjs`（播放中、音乐模式）10/10

### 19.3 本轮坑

- **播放器名识别别写死到「某软件.exe」**：SMTC 的 AUMID 五花八门（`SpotifyAB.SpotifyMusic_...!Spotify`、`cloudmusic.exe`、`Chrome.xxxx...`），只能按子串认；认不出要原样显示，不能编名字。
- **「指定播放器」必须有回落**：否则用户指定过某个播放器后又换成另一个，界面永远显示没媒体。
- **Tauri async 命令带 `State<'_, T>` 参数时必须返回 `Result<_, _>`**（`AsyncCommandMustReturnResult`），`get_media_info` / `list_media_sessions` 都改成了 `Result`。
- **`hide()` 不触发窗口事件**（§18）之外，本轮再确认：`Windows` 的 `WindowEvent` 里没有「可见性变化」，空闲回收只能轮询 `is_visible()`。
- **Chrome 当 SMTC 测试源要加参数**：无头/后台窗口会被 Chrome 的 occlusion 节流导致音频 `readyState=0` 不播放。可用：`chrome.exe --user-data-dir=%TEMP%\chrome-smtc-test5 --no-first-run --no-default-browser-check --autoplay-policy=no-user-gesture-required --disable-features=CalculateNativeWinOcclusion --disable-background-timer-throttling --disable-renderer-backgrounding file:///.../play.html`，并用 `WScript.Shell.AppActivate(pid)` 把窗口提到前台。页面 `<title>` 就是 SMTC 标题，`<audio src="song.wav" autoplay loop>`（用 `C:\Windows\Media\Alarm01.wav` 更稳，自己合成的 wav 在某些时候 `readyState=0`）。
- **音乐模式会让「设备模式」的旧 CDP 断言全部失效**（迷你窗里没有档位 pill 了）：跑 round14/15 之前先停掉播放源，或接受旧的迷你窗断言不适用。
- `svelte-check` 的 `a11y_no_static_element_interactions`：根节点挂 `onmouseenter/onmouseleave` 要有 role，给 `.floating-root` 加了 `role="region" aria-label="迷你窗"`。

## 20. 2026-12-21 第 9 轮：在线歌词 / 进度条 / 音量 / 律动 / 可拖拽迷你窗 / 贴边吸附 / 赛博电量

用户原话（三轮追加）：「1.加上贴边吸附。2.按钮需要弄得相对悬浮窗大一点，太小的话不好点击。3.悬浮窗大小改成可以拉动大小，不要切换尺寸大小了，可以限制最小值，以及最大值。」「两个页面的切换也需要有啊」「再加点随音乐跳动的特效，以及音量调节，歌曲进度条，最主要要显示歌词啊，喂。没有歌词看个寂寞啊」「主页面电量显示换一个特效，这个太丑了。将电量显示改成赛博朋克风格」。另指出本机**装了真实播放器**（Folia、波点音乐），不是「没有音乐客户端」。

### 20.1 做了什么

| 项 | 做法 | 位置 |
|---|---|---|
| **在线歌词（最关键）** | 四级回退：本地目录 → 缓存 → 网易云（搜索+歌词）→ LRCLIB。命中落盘 `<配置>/lyrics/<歌手> - <歌名>.lrc`。只发送歌名与歌手；设置项 `onlineLyrics` 可关。全程 `curl.exe`（不引 TLS 依赖），`spawn_blocking` 不阻塞执行器。`Lyrics.source` 明确标注 `local/cache/online/none` | `lyrics_online.rs`（新增）、`commands.rs::get_lyrics` |
| 播放器预设表 | `player_label` 扩到 26 条，**含本机实测的两个**：`top.izuna.foliamajor` → Folia（MSIX 包身份 AUMID）、`bodian` → 波点音乐（`D:\Software\bodian\bodian_pc.exe`，cn.wenyu.bodian） | `media.rs` |
| 系统音量 | WASAPI 默认渲染端点的 `IAudioEndpointVolume`（SMTC 没有音量接口）。`get_volume/set_volume/set_volume_muted`，常驻线程只初始化一次 COM。界面标注「系统音量」不写「播放器音量」 | `volume.rs`（新增） |
| 进度条拖动 | `media_seek` → `TryChangePlaybackPositionAsync`（单位 100 ns）。主窗与迷你窗都有可拖 range，失败回读真实位置 | `media.rs`、两处 View |
| 律动特效 | 16 根柱子 `viz-bounce` 动画，错峰 delay/duration，`animation-play-state` 跟随 `data-mode=music`。**是视觉律动不是频谱分析**，注释写清 | `FloatingView.svelte`、`app.css` |
| 迷你窗可拖拽 | `resizable:true` + `minWidth 300 / minHeight 188 / maxWidth 560 / maxHeight 420`；`floating.rs::apply_limits` 运行时再确认一次；`Resized` 事件把尺寸记进 settings（只写盘于真变化） | `tauri.conf.json`、`floating.rs`（新增） |
| 贴边吸附 | `Moved` 事件里判「任一边距工作区边 < 12 逻辑像素」就贴过去；用**窗口所在显示器**的工作区（多屏正确）；吸附后坐标为 0 距离，不会自激 | `floating.rs::snap_to_edge` |
| 两页切换 | 迷你窗 `data-mode="music|device"`。自动（播放→音乐）+ 手动（`#btn-music-to-device` / `#btn-music-view` / Esc）。**播放状态变化与换歌都把手动选择重置为自动** | `FloatingView.svelte` |
| 按钮放大 | 切歌按钮 25→30px 高（l 档 34）、`winbtn` 24→32、pill 内边距加大；音乐页「← 设备」常显 | 同上 |
| 赛博朋克电量 | `#cyber-battery`：霓虹 drop-shadow + 刻度环（repeating-conic-gradient）+ 内圈扫描线动画 + 旋转虚线环；百分比带发光文字 | `MainView.svelte`、`app.css` |

### 20.2 在线歌词的关键坑（都用实测定位）

1. **时长过滤会杀死一切**：原实现「时长差 > 20 s 就排除候选」，而播放器/网页经常报一个很短的时长（测试音频 5.5 s vs 真实 200 s），结果永远取不到词。修法：**只有 ≥30 s 才认为时长可信**，不可信时不做时长筛选（网易云与 LRCLIB 两处都改）。
2. **`Lyrics::default()` 的 `source` 必须是 `none` 而不是空串**：空串让界面分不清「没查」与「查了没有」。
3. 网易云接口需要 `User-Agent`，否则返回空；`curl -s -L --proto =https` 够用。
4. 匹配策略：歌手名必须出现在候选歌手列表里（否则宁可不给），歌名全等优先、包含次之。同名不同曲配错词比没有更糟。

### 20.3 本轮门禁（实测）

- `cargo test -p edifier-core` → 95 passed
- `cargo test -p edifier-connect-next` → **70 passed, 2 ignored**（新增在线歌词 6 项 + `live_netease_fetch_returns_synced_lyrics`（ignored，手动 `--ignored` 跑，实测取到 33 句）+ 播放器名 2 项）
- `pnpm --dir app run check` → 0 errors 0 warnings
- `pnpm --dir app tauri build --ci` → 单文件 exe（19:1x 构建）
- **`cdp-round18.mjs` 32/32**（新功能）：赛博电量组件/发光/刻度环/文字、系统音量读写与静音、主窗进度条拖动、迷你窗 resizable + 上下限、拖到 520×380 后 tier=l 不溢出、按钮 ≥24px、两页互切（按钮/Esc）、律动条 16 根 running、迷你窗进度条跳转、最小 300×188 不溢出
- **贴边吸附单独实测**：移到右边距 5 px → 1 s 后 `rightGap: 0`（`scripts` 里那条用 `plugin:window|set_position` 需 `{value:{Physical:{x,y}}}` 参数形状，写错会 SKIP）
- 回归：`cdp-round14` 26/26、`cdp-round15` 26/26、`cdp-round16` 26/26、`cdp-round17` 32/32、`cdp-theme` ALL PASS、`cdp-media` 6/6、`cdp-game-info` 14/14
- **在线歌词端到端**：Chrome 页面 title=`rainbow2` → `get_lyrics` 返回 `source: "online"`、48 句带时间轴

### 20.4 本轮纪律

1. **尺寸上下限只有一处真源**：`settings.rs` 的 `FLOATING_*_RANGE`，`tauri.conf.json` 与 `floating.rs` 都引用它。改了默认高度（184→196）必须同时改三处，否则 `validate()` 直接失败（本轮就是这样被单测抓住的）。
2. **Tauri `WindowEvent` 里 `Resized`/`Moved` 的载荷是 `tauri::Window`，不是 `WebviewWindow`**：`snap_to_edge` 的签名要按前者。
3. **`try_lock` 的 guard 会延长借用**：`if let Ok(g) = arc.try_lock()` 写在函数末尾会触发 E0597，要用 `match ... {};` 加显式分号让它提前析构。
4. **`$state` 里存「上一次的值」不能写 `$state(playing)`**（Svelte 会警告只捕获初始值），初值给常量、在 `$effect` 里补。
5. **手动视图要能被状态变化重置**：用户手动切到设备页后，换歌或暂停→播放都应回到自动判断，否则看起来像「音乐模式坏了」。但**手动停在设备页时不该被自动拽回**——这两件事要分开。
6. **测试断言别写「等于最初捕获的值」**：歌词随播放前进，`↑` 回到的是当前句而不是历史某句。断言应写成「相对上一次往回走了」。
7. **回归脚本要跟着需求改**：用户明确「不要切换尺寸」后，旧的「三档尺寸按钮」断言必须改成「可拖拽 + 有上下限」，否则脚本会一直报假红。