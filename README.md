# EDIFIER Connect Next

漫步者（EDIFIER）蓝牙耳机的第三方桌面控制端 —— **Rust 后端 + Tauri 2 + Svelte 5**，协议全部由官方 App **EDIFIER Connect 8.5.3** 的 APK 静态逆向得出，并在真机上逐条验证过（W820NB 双金标版）。

> 目标：去掉官方 App 的广告与冗余，只留能用的控制项；Windows 与 Android 共用同一套 Rust 协议核心。

## 现在能做什么（Windows）

- **连接**：优先 BLE GATT（广播扫描后直连，插着 USB 线也能控制），失败时回退漫步者自定义 SPP（RFCOMM）。单实例运行，掉链后自动重连。
- **降噪**：档位字节按该机型 `0xD8` 能力位给出的 ANC 组表解释（本机 W820NB：组 13）。
- **音效**：标准 / 古典 / 流行 / 摇滚（设备端档位）。
- **游戏模式（低延迟）**：按 `0xD8[17] bit6` 门控；本机 W820NB 已真机开/关验证。
- **设备信息**：设备名（`0xC9`）与固件版本（`0xC6`）只读展示；双设备/入耳等开关按能力位显示或明确禁用。
- **系统媒体控制（Windows）**：主窗与迷你窗显示当前播放的标题/歌手，支持播放、暂停、上一首、下一首（Windows SMTC）。
- **托盘**：左键直接回主窗，右键菜单切降噪/音效/游戏模式、迷你模式与重连。
- **电量**：5 秒轮询，头戴单值。
- **开机预设**：连上后自动套用 ANC 档位 / 音效档位 / **LDAC 档位**，可选「锁定降噪」（在耳机上切走会自动改回）。
- **定时关机 + 倒计时关机**：设备侧 `0xD1/0xD2/0xD3` + 客户端计时到点发软关机（`0xCE`）。
- **解码与采样率面板**：耳机侧 LDAC 档位、Windows 端点格式、系统 A2DP 驱动、第三方驱动检测，并给出「两侧是否一致」的判定。
- **悬浮窗 / 迷你模式 + 全局快捷键**（默认 `Ctrl+Alt+E`）。
- **现代界面**：Apple 风格卡片与圆环仪表，深色 / 浅色 / 跟随系统三档主题，右下角可选型号水印。

## Windows 上用 LDAC：先说结论

Windows 自带的蓝牙音频栈（`BthA2dpSrc` / `microsoft_bluetooth_a2dp_src.inf`）**只支持 SBC 与 AAC，不支持 LDAC**。应用会把耳机侧档位设成你要的那档，但系统侧是否真的走 LDAC 由 A2DP 驱动决定：

- 在本机实测（Windows `26300.9711`）端点仍是 **44.1 kHz / 16 bit / 立体声**，且未检测到第三方蓝牙音频驱动 ⇒ 系统侧没有走 LDAC。
- 想在 Windows 上真用 LDAC，需要装支持 LDAC 的第三方 A2DP 驱动（例如 Alternative A2DP Driver），然后在驱动里选 LDAC 并把采样率提到 ≥96 kHz；装好后回应用点「重新检测」。
- 界面里的「系统端点 / A2DP 驱动」两行就是给你核对这件事用的；`偏好设置 → 声音设置` 入口也在同一张卡里。

## 构建与运行

前置：Rust 1.94、Node 22+、pnpm 10+、Windows 10/11。依赖安装用 pnpm；Tauri 的 `beforeBuildCommand` 调用 `npm run build`（npm 只负责执行 Vite，不参与依赖安装）。

```powershell
cd edifier-connect-next
cd app; pnpm install; cd ..
cd app; pnpm tauri dev                   # 启动前端 dev server（端口 1421）与桌面应用
```

打包：`cd app; pnpm tauri build`。在 Windows 上产物为 `target/release/bundle/msi/*.msi`（内嵌前端资源，无需另开 dev server）。

Android 调试包（需 JDK 17、Android SDK Platform 36、Build-Tools 36.0.0、NDK 27.0.12077973 与 `aarch64-linux-android` Rust 目标）：

```powershell
cd app
pnpm tauri android build --apk --debug --target aarch64
# app/src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk
```

## 测试

```powershell
cargo test -p edifier-core               # 协议核心（95 项）
cargo test -p edifier-connect-next       # 应用层（51 项 + 1 项真机取数 #[ignore]）
cd app; pnpm run check                   # svelte-check（--fail-on-warnings，必须 0 errors 0 warnings）
cd app; pnpm run build                   # 前端产物
```

真机取数（需本机已配对耳机）：

```powershell
cargo test -p edifier-connect-next finds_real_endpoint -- --ignored --nocapture
cargo run -p edifier-connect-next --bin smoke    # 连真机跑一轮查询并打印状态
```

## 发布与升级（发到 GitHub 就能推送）

升级渠道已经做成「发布一次 Release 就够」，不需要自己搭更新服务器：

1. 在 GitHub 打一个 Release，**tag 用 `v0.2.0` 这种带 `v` 的写法也行**（应用会自己剥掉 `v`）。
2. 把安装包作为 Release 资产上传：Windows 用 `.msi` 或 `.exe`（打包产物在
   `app/src-tauri/target/release/bundle/`），Android 用 `.apk`。
3. 在应用「设置 → 升级源地址」里填：

   ```
   https://api.github.com/repos/<你的账号>/<仓库>/releases/latest
   ```

4. 点「检查更新」：应用读 `tag_name` / `body` / `assets[].browser_download_url` /
   `assets[].digest`，和当前版本比较；有新版本才显示「下载并安装」。安装前会下载并用
   `certutil` 算 sha256 和 digest 比对，不一致就删掉文件、拒绝执行。

几个必须知道的限制（都是刻意设计，不是没做）：

- **只认 https**。`http://` 的升级源与下载地址都会被直接拒绝。
- **没有 sha256 就不装**。GitHub 只对**较新上传**的资产提供 `digest: sha256:…`；老资产没有这个字段，
  应用会明确报「该资产没有 sha256 digest」而不是盲装 —— 重新上传一次资产即可。
- **只认 `.msi` / `.exe`**，其它后缀一律拒绝，避免把任意文件当安装器执行。
- **私有仓库不支持**：GitHub API 需要 token，当前实现不带鉴权（会返回 404）。
  想用自建渠道就托管一份 `latest.json`：`{version, notes, windows:{url, sha256}, android:{url, sha256}}`。
- Android 端的应用内「下载安装」不做：走系统应用商店/官方安装器，避免自签 APK 的静默升级。

## GitHub Actions 云端构建

[`.github/workflows/build.yml`](.github/workflows/build.yml) 在每次推送到 `main`、提交 Pull Request、手动触发（Actions → Build → Run workflow）以及推送 `v*` 标签时运行：

| Job | 运行环境 | 内容 | 可下载产物 |
|---|---|---|---|
| `check` | Ubuntu | 冻结锁文件安装前端依赖、`svelte-check`（警告即失败）、Vite 构建、协议核心 `cargo test` | — |
| `windows` | Windows x64 | 应用层 `cargo test`、Tauri Release 构建、MSI 打包 | Actions Run 页面的 `edifier-connect-next-windows-x64`（未签名 MSI） |
| `android` | Ubuntu + JDK 17 + Android SDK 36 + NDK 27.0.12077973 | 交叉编译 Rust 动态库并打包 ARM64 调试 APK | `edifier-connect-next-android-arm64-debug`（debug 签名 APK） |

说明：

- 仓库里的 `.cargo/config.toml` 指向 rsproxy 镜像，方便国内本地开发；CI 在 runner 上删除该文件，直接使用 crates.io。
- 产物保存在对应 Actions Run 的 **Artifacts** 区域，保留 30 天。它们是构建快照，不会自动创建 GitHub Release；发布更新时仍需把安装包上传到 Release（见下一节）。
- Windows MSI 与 Android 调试 APK 均未签名用于公开发布；正式分发需自行配置 Windows 代码签名证书与 Android 发布密钥（不要提交仓库）。

## 仓库结构

| 目录 | 内容 |
|---|---|
| `core/` | 协议核心：帧/CRC、205 个操作码、命令构造与解析、产品库、会话状态。零 GUI 零硬件，可单测 |
| `winble/` | Windows 传输：WinRT RFCOMM（自定义 SPP）+ 设备枚举 |
| `app/` | Tauri 2 + Svelte 5 桌面端（`src-tauri` 是 Rust 侧，`src` 是前端） |
| `data/` | 从 APK 解密出的产品库（345 型号） |
| `docs/` | 协议真源文档（帧格式/载荷/能力位矩阵，均带 APK 出处） |
| `probe/` | 只读真机探针工具（历史 BLE 路径保留） |

## 已知不足

- **Android 端已构建出 APK，但没有任何真机/模拟器跑过**（本机 `adb devices` 为空）：通知栏降噪开关、桌面小组件、权限弹窗只有静态证据。
- `0x91`（HD 档查询）按 `0xD8[22] bit0` 门控；本机 W820NB 没有这一位，因此从不发送，界面显示「未读到」。`0x48`（LDAC 查询）在 2026-10-27 的 BLE 实测有回包，但仍按「可能超时」处理。
- ANC 组 13 的完整语义未取证，界面用档位序号并明确说明。
- 定时关机设备侧单位未确证；当前按分钟。
- 升级渠道：https 清单拉取 + 下载 + sha256 校验 + 启动安装器都已实现，**安全闸门逐条验证过**；但本机没有升级服务器，所以「顺利安装一次」这条路径没有端到端证据。另外 Windows 端只认 `.msi`/`.exe`，重装时会走系统安装器（会弹 UAC）。
- 系统媒体控制只在 Windows 上提供；**真实播放器（Spotify/Edge 等）的标题/歌手元数据尚未真实验证**，目前只用 PowerShell WinRT MediaPlayer 验证了播放/暂停与状态回读。托盘原生菜单（左键回主窗、游戏模式勾选）未做自动化点按验收。

更细的接手信息（构建基线、真机证据、踩坑清单、需求状态表）见 [AGENTS.md](AGENTS.md)。
