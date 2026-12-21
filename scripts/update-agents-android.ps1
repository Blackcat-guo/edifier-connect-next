$ErrorActionPreference = 'Stop'
$p = 'AGENTS.md'
$text = Get-Content $p -Raw -Encoding UTF8

$old10 = "| 10 | Android 通知栏 / 采样率 | ❌ 未开始 |"
$new10 = "| 10 | Android 通知栏 / 采样率 | 🟡 通知栏降噪开关已实现（`AncTileService.kt` + `AncFrames.kt`，合并清单与 dex 已核对），**未上真机**；采样率在 Android 侧仍取不到（`0x91` 无回包） |"
if (-not $text.Contains($old10)) { throw '需求10 行未找到' }
$text = $text.Replace($old10, $new10)

$old11 = "| 11 | 去广告 + 精简；Android 增「我的设备/支持的设备/配对弹窗/小组件」 | 🟡 Windows 侧已精简；Android 侧未做 |"
$new11 = "| 11 | 去广告 + 精简；Android 增「我的设备/支持的设备/配对弹窗/小组件」 | 🟡 Windows 侧「我的设备」+「支持的型号」已实现并 CDP 验证；Android 桌面小组件已实现（`StatusWidget.kt`，dex 已核对），**未上真机**；配对弹窗走系统授权框（`BleBridge` 首次调用时弹） |"
if (-not $text.Contains($old11)) { throw '需求11 行未找到' }
$text = $text.Replace($old11, $new11)

$old8 = "7. Android 产物尚未构建。"
$new8 = "7. Android 产物已构建（universal APK 237 MB），但**没有任何真机/模拟器跑过**：`adb devices` 返回空，通知栏开关与小组件只有静态证据（合并清单含 `AncTileService`/`StatusWidget`，`classes5.dex` 含四个类，`res/layout/widget_status.xml` 已打包）。"
if (-not $text.Contains($old8)) { throw '未验证第7项未找到' }
$text = $text.Replace($old8, $new8)

$oldNext = "2. Android：``pnpm tauri android init``（SDK ``D:\Tools\android-sdk``，NDK ``27.0.12077973``，JDK ``D:\Tools\jdk17``），复用 ``core``；再补通知栏切模式、我的设备、配对弹窗、小组件。"
$newNext = "2. Android：APK 构建链路已跑通（SDK ``D:\Tools\android-sdk``，NDK ``27.0.12077973``，JDK ``D:\Tools\jdk17``）；**下一步需要一台安卓真机**（``adb devices`` 为空）才能验收通知栏开关/小组件/权限弹窗。"
if (-not $text.Contains($oldNext)) { throw '下一步 Android 行未找到' }
$text = $text.Replace($oldNext, $newNext)

Set-Content -Path $p -Value $text -NoNewline -Encoding UTF8
'AGENTS.md 已更新'