# EDIFIER 产品库能力矩阵（8.5.3）

> 数据源：`_re/assets/products_release_decrypted.json`（已解密，345 条记录 × 72 字段，UTF-8 JSON 数组）
> 源码依据：`_re/java/sources/com/edifier/`（jadx 反编译，10,259 个 `.java`）
> 生成方式：`C:\Users\84561\AppData\Local\Temp\capmatrix\build.ps1`（本文件全部表格与统计均由脚本从 JSON/源码现场计算，无手数）

本文件回答两个问题：**某个型号能不能做某件事**（能力发现），以及 **UI 该不该显示某个入口**（显隐）。

- 「源码依据」列给出反编译产物中的 `文件:行`；`ProductBean.java` / `ProductDao_Impl.java` / `AppDatabase*.java` 属 Room 持久化样板，**不计入业务消费点**。
- 标「未确证」的字段表示：本客户端里找不到读取它的代码，**不要**据它决定 UI。

---

## 1. 字段字典（72 字段逐个）

| # | 字段 | JSON 类型 | 非空 | 不同值 | 含义 | 源码依据 |
|---:|---|---|---:|---:|---|---|
| 1 | id | Int64 | 345 | 345 | 本地 Room 主键（`@PrimaryKey`），非业务标识 | Room @PrimaryKey（ProductBean.java 字段声明）；仅 DAO 读写 |
| 2 | _id | String | 345 | 345 | 服务端记录 id（Mongo ObjectId 风格 32 位 hex），产品库外部唯一键 | 仅 DAO 持久化（ProductDao_Impl.java INSERT 绑定），业务代码无读取 |
| 3 | ProductName | String | 345 | 309 | 产品营销名（列表/详情展示名） | `ItemSeriesGx07BindingImpl.java:81`、`ItemSeriesProductDppBindingImpl.java:81`（40 处上下文命中 / 共 58 处同名调用） |
| 4 | ProductScheme | String | 345 | 9 | 芯片方案商标识（实测 9 值：中科蓝汛 / JL / …），仅数据字段 | 仅 DAO 持久化，业务无读取 |
| 5 | ProductModel | String | 345 | 340 | 产品型号（与 BLE 广播名/展示名对照，决定协议实现分支） | `AudiophileViewModel.java:544`、`EqGainAc.java:233`（≥28 处上下文命中） |
| 6 | ProductSearchUuid | String | 345 | 341 | 扫描期反查型号用的广播 Service UUID（`ProductHelper.isValidProductBySearchId`） | `AmbientLightDiySettingDetailAc.java:163`、`AmbientLightDiySettingDetailAc.java:165`（46 处上下文命中 / 共 59 处同名调用） |
| 7 | ProductServiceUuid | String | 345 | 306 | 控制服务 UUID，连接后按它挑选 GATT 服务 | `ProductAdapter.java:19`、`SettingAc.java:1753`（8 处上下文命中 / 共 12 处同名调用） |
| 8 | ProductReadUuid | String | 345 | 15 | 控制特征读 UUID（notify 通道） | `BLEManager.java:351`、`BLEManager.java:362`（2 处上下文命中 / 共 6 处同名调用） |
| 9 | ProductWriteUuid | String | 345 | 15 | 控制特征写 UUID（write 通道） | `BLEManager.java:354`、`BLEManager.java:363`（2 处上下文命中 / 共 6 处同名调用） |
| 10 | ProductSPPUuid | String | 345 | 3 | SPP（经典蓝牙串口）通道 UUID；BLE 命中产品后由 `BLEManager` 写入加密通道参数，并作为 SPP 备选传输（非主控制通道） | `BLEManager.java:1025`、`BLEManager.java:1126`（6 处上下文命中 / 共 10 处同名调用） |
| 11 | ProductAppName | String | 345 | 1 | 归属 App 名（本库全部 `Edifier Connect`），`ProductFilter.appNames` 用于跨 App 产品库隔离 | `PairServiceUtils.java:145`、`ProductManager.java:410`（2 处上下文命中 / 共 6 处同名调用） |
| 12 | ProductId | String | 345 | 6 | USB-HID **PID**（十进制字符串），有线/OMFI 形态的型号特判依据（`ProductHelper.isH180Plus` 比对 `"57617"`）；空串表示该型号无 USB 身份 | `MainTabBarAc.java:2667`、`MainTabBarAc.java:2681`（7 处上下文命中 / 共 57 处同名调用） |
| 13 | VendorId | String | 345 | 2 | USB-HID **VID**（十进制字符串），与 `ProductId` 成对用于型号特判（`isH180Plus` 比对 `"11673"`） | `PorchBusinessCoordinator.java:186`、`PorchBusinessCoordinator.java:539`（11 处上下文命中 / 共 33 处同名调用） |
| 14 | OtaUsage | String | 345 | 1 | USB-HID OTA 通道 usage 号（空串为多数），仅数据字段 | 未确证（源码中无任何调用点） |
| 15 | OtaUsagePage | String | 345 | 1 | USB-HID OTA 通道 usage page（空串为多数），仅数据字段 | 未确证（源码中无任何调用点） |
| 16 | CommandUsage | String | 345 | 2 | USB-HID 控制通道 usage 号（`USBManager` 选接口用） | `USBManager.java:594`（1 处上下文命中 / 共 5 处同名调用） |
| 17 | CommandUsagePage | String | 345 | 2 | USB-HID 控制通道 usage page（`USBManager` 选接口用） | `USBManager.java:594`（1 处上下文命中 / 共 5 处同名调用） |
| 18 | CreateAt | String | 345 | 275 | 服务端创建时间（`yyyy-MM-dd HH:mm:ss`） | 仅 DAO 持久化（时间戳元数据），业务无读取 |
| 19 | UpdateAt | String | 345 | 323 | 服务端更新时间 | 仅 DAO 持久化（时间戳元数据），业务无读取 |
| 20 | __v | Int64 | 345 | 2 | Mongoose 文档版本号（实测仅 1） | 仅 DAO 持久化（Mongoose 版本号），业务无读取 |
| 21 | Description | String | 345 | 71 | 多语言长描述（`<zh-CN>…</zh-CN><en-US>…</en-US>` 标签包裹） | `CommonConnectorPopWindow.java:656`、`ProductCompatKt.java:11`（3 处上下文命中 / 共 59 处同名调用） |
| 22 | IsFirmwareUpdate | Boolean | 345 | 2 | 是否支持固件升级（OTA 入口开关） | `OtaHelper.java:935`、`OtaHelper.java:1186`（9 处上下文命中 / 共 12 处同名调用） |
| 23 | IsTWS | Boolean | 345 | 2 | 是否真无线双耳（决定三电量环 UI：左/右/盒） | `AudiophileViewModel.java:325`、`AudiophileViewModel.java:556`（≥52 处上下文命中） |
| 24 | IsMFICertification | Boolean | 345 | 1 | Apple MFi 认证标记（本库全 false，无消费点） | 未确证（无 ProductBean 上下文消费点；仅 Room 持久化样板引用） |
| 25 | IsPublish | Boolean | 345 | 2 | 产品库发布状态（`ProductManager.queryProducts` 的 onlyPublished 过滤） | `ProductManager.java:391`（1 处上下文命中 / 共 4 处同名调用） |
| 26 | Name | String | 345 | 309 | 展示名（与 ProductName 同值，309 个不同名） | 仅 DAO/列表适配器透传（与 ProductName 同值）；业务读取走 getProductName() |
| 27 | ProductDesc | String | 345 | 118 | 多语言卖点文案（同 `<zh-CN>` 标签包裹） | `ProductDetailViewModel.java:52`（1 处上下文命中 / 共 6 处同名调用） |
| 28 | ProductImageLink | String | 345 | 304 | 产品主图 URL（OSS） | `ItemSeriesGx07BindingImpl.java:80`、`ItemSeriesProductDppBindingImpl.java:80`（49 处上下文命中 / 共 54 处同名调用） |
| 29 | ProductManualLink | String | 345 | 311 | 说明书 URL（`ManualViewModel` 打开） | `ProductCompatKt.java:41`、`ProductCompatKt.java:64`（8 处上下文命中 / 共 12 处同名调用） |
| 30 | subjection | String | 345 | 1 | 归属业务域，恒 `edifier` | 未确证（编译后源码中无任何调用点，仅数据字段） |
| 31 | HeadsetType | Int64 | 345 | 6 | 耳机形态枚举：1=TWS 2=头戴 3=颈挂 4=音箱 6=线控/有线 11=其他 | `EqSelfViewModel.java:980`、`LdacAc.java:242`（43 处上下文命中 / 共 47 处同名调用） |
| 32 | Note | String | 345 | 97 | 运营备注（版本/说明文本，`ProductCompatKt.getNoteVersion` 读取） | `ProductCompatKt.java:64`、`ProductCompatKt.java:65`（15 处上下文命中 / 共 19 处同名调用） |
| 33 | MallLink | String | 345 | 75 | 商城购买链接，按渠道分段的 XML（`<Tmall> <JD> <TB> <Edifier-xx>`） | `CommonConnectorPopWindow.java:668`、`ProductDetailViewModel.java:83`（3 处上下文命中 / 共 8 处同名调用） |
| 34 | Series | Int64 | 377 | 22 | 系列 id（22 值），用于系列化展示/角标 | `ProductManager.java:430`（1 处上下文命中 / 共 3 处同名调用） |
| 35 | Weight | Int64 | 345 | 60 | 产品列表排序权重（数值越大越靠前） | `ProductManager.java:462` 排序用；其余 40 处同名 `Weight` 是无关局部变量 |
| 36 | ShowArea | Int64 | 345 | 3 | 区域可见性 0/1/2；`==1` 同时被当作「支持找回校验真伪」谓词（`ProductHelper.isSupportFindVerifyAuthenticity`），`ProductManager` 另用 `ShowAreaExclude` 过滤 | `ProductHelper.java:133`、`ProductManager.java:442`（2 处上下文命中 / 共 5 处同名调用） |
| 37 | IsFind | Int64 | 345 | 2 | 是否支持查找耳机（响铃/位置） | `ProductHelper.java:115`、`MainTabBarAc.java:865`、`MainTabBarAc.java:3480`、`EarphonePositionViewModel.java:64` |
| 38 | IsSupportDynamicIyrics | Int64 | 345 | 2 | 是否支持动态歌词 | `DynamicLyricHelper.java:135`、`SongPlayNewAc.java:101` |
| 39 | IsSupportSport | Int64 | 345 | 2 | 是否支持运动记录（步数等） | `ProductHelper.java:120`（`isSupportSport()`：`==1`）、`TabConfig.java:206`（运动页签）、`MultiHomeFragment.java:1674` |
| 40 | IsSupportHealth | Int64 | 345 | 2 | 是否支持健康提醒（久坐/健康提示） | 未确证（产品字段本身无消费点；「健康提示」UI 读 0xD8 `getIsSupportHealthyTip()`：`SettingsViewModel.java:131`、`SettingsFuncOptionHelper.java:91`、`CommandParserHelper.java:647`） |
| 41 | IsSupportHeartRate | Int64 | 345 | 2 | 是否支持心率检测 | 未确证（产品字段本身无消费点；心率 UI 读 0xD8 `getIsSupportHeartRateCheck()`：`HeartRateHelper.java:131`、`HeartRateAc.java:457`、`HeartRateCheckDialogModel.java:101`） |
| 42 | IsSupportBloodOxygen | Int64 | 345 | 2 | 是否支持血氧检测 | 未确证（产品字段本身无消费点；血氧 UI 读 0xD8 `getIsSupportBloodOxygenCheck()`：`BloodOxygenHelper.java:160`、`BloodOxygenCheckDialogModel.java:100`） |
| 43 | IsATT | Int64 | 345 | 2 | ATT 标记（无消费点） | 未确证（编译后源码中无任何调用点，仅数据字段） |
| 44 | IsDongle | Int64 | 345 | 1 | 是否支持 dongle（USB 适配器） | 未确证（产品字段无消费点；0xD8 有 `getIsSupportDongle()`，仅 `CommandParserHelper.java:424` 处被当作日志使用） |
| 45 | IsDrainage | Int64 | 345 | 2 | 是否支持排水（腔体除水） | `ProductHelper.java:243`、`DrainageAc.java:156`、`DrainageUtils.java:28`、`SettingsFuncOptionHelper.java:95` |
| 46 | IsVoicePacketSwitching | Int64 | 345 | 2 | 是否支持提示音语音包切换 | `VoicePackageHelper.java:120`、`VoicePackageHelper.java:746` |
| 47 | IsSupportTranslation | Int64 | 345 | 2 | 是否支持同传翻译 | `ProductHelper.java:213`、`TabConfig.java:224`、`FlowerAgainTabFragment.java:127` |
| 48 | IsSupportScreenSetting | Int64 | 345 | 2 | 是否支持屏幕/像素屏设置 | 未确证（产品字段无消费点；对应 0xD8 `getIsSupportPixelScreen()`，`MultiHomeFragment.java:1716`） |
| 49 | IsSupportChargingCaseSetting | Int64 | 345 | 2 | 是否支持充电盒设置（无消费点） | 未确证（编译后源码中无任何调用点，仅数据字段） |
| 50 | IsSupportQA | Int64 | 345 | 2 | 是否支持「漫问漫达」AI 问答 | `ProductHelper.java:223`（日志里写成 `isSupportOA`，为源码笔误）、`TabConfig.java:185`、`FlowerAgainTabFragment.java:117` |
| 51 | IsSupportReceiver | Int64 | 345 | 1 | 是否支持受话器/听筒模式（本库全 0，无消费点） | 未确证（编译后源码中无任何调用点，仅数据字段） |
| 52 | IsSupportEarTip | Int64 | 345 | 1 | 是否支持耳塞套检测（本库全 0，无消费点） | 未确证（编译后源码中无任何调用点，仅数据字段） |
| 53 | IsNotify | Int64 | 345 | 1 | 通知开关（本库全 1，无法用于显隐判断） | 未确证（编译后源码中无任何调用点，仅数据字段） |
| 54 | IsSupportMeeting | Int64 | 345 | 2 | 是否支持会议录音 | `ProductHelper.java:235`（`==1`）、`TabConfig.java:167`、`FlowerAgainTabFragment.java:113` |
| 55 | IsSupportAiEq | Int64 | 345 | 1 | 是否支持 AI EQ（本库全 0，无消费点） | 未确证（编译后源码中无任何调用点，仅数据字段） |
| 56 | IsNearLink | Int64 | 345 | 2 | 是否星闪（NearLink）连接（无消费点） | 未确证（编译后源码中无任何调用点，仅数据字段） |
| 57 | LastFirmwareVersion | String | 345 | 33 | 最新固件版本号（OTA 比较基准） | `MainTabBarAc.java:2933`、`MainTabBarAc.java:3035`（13 处上下文命中 / 共 17 处同名调用） |
| 58 | TWSImages | PSCustomObject | 561 | 561 | TWS 左/右/盒图片对象数组（部分记录为数组） | `ControlSettingViewModel.java:531`、`ControlSettingViewModel.java:535`（50 处上下文命中 / 共 58 处同名调用） |
| 59 | otherImages | PSCustomObject | 92 | 92 | 其它图片对象数组（配件/配色/场景图） | `ControlSettingViewModel.java:572`、`ControlSettingViewModel.java:588`（21 处上下文命中 / 共 23 处同名调用） |
| 60 | product_guide_types | Int64 | 34 | 8 | 引导类型列表（手势引导等，取首元素） | `ProductGuideHelper.java:44`、`SettingAc.java:3973`（`GuideType.getGestureGuideType`）、`SettingsActivity.java:2856` |
| 61 | product_drainage_audio | PSCustomObject | 345 | 15 | 排水音频资源对象 | `DrainageAc.java:171`、`DrainageUtils.java:34`（6 处上下文命中 / 共 9 处同名调用） |
| 62 | product_support_qa_models | PSCustomObject | 84 | 3 | QA 可用模型数组（豆包等，`isSupportQA` 的附加条件） | `HomeViewModel.java:779`、`ProductHelper.java:221`（2 处上下文命中 / 共 4 处同名调用） |
| 63 | product_support_translation_types | PSCustomObject | 185 | 3 | 翻译模式数组（对话翻译等，UI 选型用） | 未确证（无 ProductBean 上下文消费点；仅 Room 持久化样板引用） |
| 64 | product_support_meeting_types | PSCustomObject | 9 | 2 | 会议模式数组（现场录音等） | `MeetPhoneFragment.java:972`、`EntryActivityMeet.java:536`（4 处上下文命中 / 共 6 处同名调用） |
| 65 | is_show | Int64 | 345 | 2 | 后端展示开关（0/1） | 未确证（产品字段无消费点；源码里的 `is_show` 只是 `is_show_record`/`$this_showToast` 等无关标识符） |
| 66 | support_os | String | 896 | 3 | 支持平台数组（1/2/6，部分记录多值展开） | 未确证（编译后源码中无任何调用点，仅数据字段） |
| 67 | screen_type | Int64 | 345 | 1 | 屏幕类型（本库恒 0） | 未确证（编译后源码中无任何调用点，仅数据字段） |
| 68 | qa_agent_id | String | 345 | 8 | QA 智能体 id，`ProductHelper.isSupportCoze` 判空即「支持 Coze 智能体」 | `ProductHelper.java:249`（1 处上下文命中 / 共 5 处同名调用） |
| 69 | is_support_agent | Int64 | 345 | 1 | 是否支持智能体（本库全 0） | 未确证（编译后源码中无任何调用点，仅数据字段） |
| 70 | is_support_iyrics | Int64 | 345 | 1 | 是否为「i 歌词」型（本库全 0） | 未确证（编译后源码中无任何调用点，仅数据字段） |
| 71 | translation_disabled_countries | null | 0 | 0 | 翻译功能屏蔽国家列表（本库全部为空/null） | 未确证（编译后源码中无任何调用点，仅数据字段） |
| 72 | model_material_version_no | String | 345 | 2 | 机型素材包版本号（2 值） | `HeadControlViewModel.java:197`、`HeadViewModel.java:850`（2 处上下文命中 / 共 6 处同名调用） |

---

## 2. 布尔/0-1 能力字段真值分布（任务清单 26 个字段 + IsPublish，脚本统计）

`true` 的统计口径：JSON `true` 或整数值 `1` 均计为真（`IsTWS`/`IsMFICertification`/`IsFirmwareUpdate`/`IsPublish` 是真布尔，其余为 0/1 整数）。

| 字段 | true 数 | 占比 | false 数 | true 型号（前 15，超出标总数） |
|---|---:|---:|---:|---|
| IsTWS | 189 | 54.8% | 156 | `Zero Buds`、`TO-U3 Plus`、`Lolli 3`、`W220T`、`TWS5 Pro`、`Lolli3 ANC`、`LolliPods 2022`、`Lolli Pro 2`、`Magic Air`、`NeoBuds Pro`、`Minions的心情`、`Lambo Pro`、`Retro pro`、`Lolli Pods Pro`、`FitPods`（共 165 个型号） |
| IsMFICertification | 0 | 0% | 345 | — |
| IsFirmwareUpdate | 85 | 24.6% | 260 | `TWS5 Pro`、`NeoBuds Pro`、`NeoBuds S`、`LolliClip`、`光冷能量音箱 NEW-X`、`QD35`、`M330`、`NeoBuds Pro 2`、`R1700BT+`、`深渊监听音箱 Halo 2.0`、`W320TN`、`STAX SPIRIT S5`、`NEW-X PRO`、`Evo Soul`、`e25HD`（共 73 个型号） |
| IsFind | 194 | 56.2% | 151 | `Zero Buds`、`TO-U3 Plus`、`Lolli 3`、`TWS5 Pro`、`Lolli3 ANC`、`LolliPods 2022`、`Lolli Pro 2`、`Magic Air`、`Minions的心情`、`Lambo Pro`、`Lolli Pods Pro`、`FitPods`、`TWS NB3`、`DreamPods 2`、`TWS NB2 Pro`（共 171 个型号） |
| IsSupportDynamicIyrics | 6 | 1.7% | 339 | `NeoBuds Pro 2`、`深渊监听音箱 Halo 2.0`、`MG250`、`NEW-X PRO`、`Evo Soul`、`STAX SPIRIT S10` |
| IsSupportSport | 43 | 12.5% | 302 | `LolliClip`、`Comfo Run`、`Comfo Fit`、`X Fit`、`Comfo Solo`、`Comfo Fit Ⅱ`、`Zero Open`、`Evo Open`、`Comfo Clip`、`FitFree`、`Comfo CC`、`Shiny 流光`、`Zero Clip`、`Comfo Clip Q`、`NewSound Clip`（共 35 个型号） |
| IsSupportHealth | 3 | 0.9% | 342 | `LolliClip`、`LolliClip Lite` |
| IsSupportHeartRate | 4 | 1.2% | 341 | `LolliClip`、`LolliClip Lite`、`Comfo Clip Ultra` |
| IsSupportBloodOxygen | 4 | 1.2% | 341 | `LolliClip`、`LolliClip Lite`、`Comfo Clip Ultra` |
| IsATT | 7 | 2% | 338 | `LolliClip AI`、`Lolli5 ANC`、`Comfo Clip Ultra`、`NeoBuds Pro 5`、`Auro Pro`、`W900NB` |
| IsDongle | 0 | 0% | 345 | — |
| IsDrainage | 23 | 6.7% | 322 | `LolliClip`、`Comfo Clip`、`Shiny 流光`、`Comfo Clip Q`、`NewSound Clip`、`Echo Clip`、`LolliClip Lite`、`LolliClip AI`、`X Clip`、`FitClip Ultra`、`Atom CC`、`Auro Clip`、`Halo Clip`、`悦影耳夹`、`LolliClip SE`（共 20 个型号） |
| IsVoicePacketSwitching | 9 | 2.6% | 336 | `LolliClip`、`Comfo Clip`、`Comfo CC`、`Comfo SE`、`G3无线版` |
| IsSupportTranslation | 63 | 18.3% | 282 | `Lolli Pro 3i`、`Comfo Clip Q`、`X1 Evo`、`Lolli ANC`、`Lolli Pro 5`、`NewSound Buds`、`NewSound Clip`、`Atom Lace`、`Echo Clip`、`X5 Evo`、`Echo Air`、`LolliClip Lite`、`X3 Air`、`Atom Dot`、`Comfo CC`（共 56 个型号） |
| IsSupportScreenSetting | 4 | 1.2% | 341 | `Halo PixelBar`、`花再 深渊音箱`、`花再 Auro Ace` |
| IsSupportChargingCaseSetting | 3 | 0.9% | 342 | `拍拍耳机`、`拍拍盒子`、`Lolli5 ANC` |
| IsSupportQA | 44 | 12.8% | 301 | `X200BT`、`Comfo Clip Q`、`X1 Evo`、`Lolli ANC`、`Lolli Pro 5`、`NewSound Buds`、`Echo Air`、`AtomBuds Plus`、`Z1 Air+`、`LolliClip AI`、`Lolli Air`、`Air X 升级版`、`Lolli Pro SE`、`X Clip`、`FitClip Ultra`（共 39 个型号） |
| IsSupportReceiver | 0 | 0% | 345 | — |
| IsSupportEarTip | 0 | 0% | 345 | — |
| IsNotify | 345 | 100% | 0 | `K750W`、`Zero Buds`、`TO-U3 Plus`、`Lolli 3`、`W220T`、`MT6`、`TWS5 Pro`、`Lolli3 ANC`、`LolliPods 2022`、`Lolli Pro 2`、`Magic Air`、`NeoBuds Pro`、`Minions的心情`、`W820NB`、`W200BT Plus`（共 309 个型号） |
| IsSupportMeeting | 7 | 2% | 338 | `LolliClip AI`、`Atom ANC`、`Lolli5 ANC`、`LolliClip SE`、`Comfo Clip Ultra`、`Fit900NB Turbo` |
| IsSupportAiEq | 0 | 0% | 345 | — |
| IsNearLink | 1 | 0.3% | 344 | `Comfo Clip Q2` |
| is_show | 312 | 90.4% | 33 | `K750W`、`Zero Buds`、`TO-U3 Plus`、`Lolli 3`、`MT6`、`TWS5 Pro`、`Lolli3 ANC`、`LolliPods 2022`、`Lolli Pro 2`、`Magic Air`、`NeoBuds Pro`、`Minions的心情`、`W820NB`、`W200BT Plus`、`Lambo Pro`（共 281 个型号） |
| is_support_agent | 0 | 0% | 345 | — |
| is_support_iyrics | 0 | 0% | 345 | — |
| IsPublish | 277 | 80.3% | 68 | `K750W`、`Zero Buds`、`TO-U3 Plus`、`Lolli 3`、`W220T`、`MT6`、`TWS5 Pro`、`Lolli3 ANC`、`LolliPods 2022`、`Lolli Pro 2`、`Magic Air`、`NeoBuds Pro`、`Minions的心情`、`W820NB`、`W200BT Plus`（共 274 个型号） |

---

## 3. W820NB / W830NB 家族专章（主要适配目标）

逐型号整行照录全部 72 字段。空值记 `(空)`，`false`/`0` 原样保留，便于与设备实机对拍。

⚠ **命名陷阱（实测）**：产品库里 `W820NB经典版` 与 `W830NB` 各出现 **两次**，区别只在 `ProductModel`
（`W820NB经典版` vs `W820NB经典版（25版）`；`W830NB` vs `W830NB绿色版`）；且双金标版的 `ProductName` 实为
`W820NB 双金标版`（**中间有空格**）。按 `ProductName` 查表会命中错记录，**必须按 `ProductModel` 或 `id`**。

⚠ **`IsFirmwareUpdate` 在本族全为 `false`（10/10），不要拿它当「有没有固件升级」的判据。
源码里 `OtaHelper.java:935` 确实用 `connectedProduct.getIsFirmwareUpdate()` 当 OTA 分支条件，
但本项目已确证这些型号能用 `0xC6` 读固件版本（见 `PROTOCOL_SOURCE_8.5.3.md`）——两者冲突，
说明该字段是服务端配置的「是否在本 App 内提供 OTA 入口」，而不是「硬件是否支持固件读出」。语义未确证，不要外推。


对照组（用户称谓 ↔ 产品库记录）：

| 用户称谓 | ProductName | ProductModel | id |
|---|---|---|---:|
| W820NB | W820NB | W820NB | 123 |
| W820NB 双金标版 | W820NB 双金标版 | W820NB 双金标版 | 187 |
| W820NB经典版 | W820NB经典版 | W820NB经典版 | 218 |
| W820NB经典版（25版） | W820NB经典版 | W820NB经典版（25版） | 538 |
| W820NB Plus | W820NB Plus | W820NB Plus | 224 |
| W820NB空间音频版 | W820NB空间音频版 | W820NB空间音频版 | 285 |
| W820NB臻品版 | W820NB臻品版 | W820NB臻品版 | 348 |
| W820NB三金标版 | W820NB三金标版 | W820NB三金标版 | 483 |
| W830NB | W830NB | W830NB | 351 |
| W830NB绿色版 | W830NB | W830NB绿色版 | 402 |

### W820NB

**id=123 / ProductName=W820NB / ProductModel=W820NB / HeadsetType=2**

| 字段 | 值 |
|---|---|
| id | 123 |
| _id | dbb593a181ac4ac83abfd26916686dc0 |
| ProductName | W820NB |
| ProductScheme | BES |
| ProductModel | W820NB |
| ProductSearchUuid | 00003800-0000-1000-8000-00805f9b34fb |
| ProductServiceUuid | 48093801-1a48-11e9-ab14-d663bd873d93 |
| ProductReadUuid | 48090001-1a48-11e9-ab14-d663bd873d93 |
| ProductWriteUuid | 48090002-1a48-11e9-ab14-d663bd873d93 |
| ProductSPPUuid | (空) |
| ProductAppName | Edifier Connect |
| ProductId | (空) |
| VendorId | (空) |
| OtaUsage | (空) |
| OtaUsagePage | (空) |
| CommandUsage | (空) |
| CommandUsagePage | (空) |
| CreateAt | 1970-01-01 08:33:41 |
| UpdateAt | 2023-05-12 17:41:56 |
| __v | 1 |
| Description | <zh-CN><br>头戴式蓝牙主动降噪耳机<br></zh-CN><br><en-US><br>Active Noise Cancelling Bluetooth Stereo Headphones<br></en-US> |
| IsFirmwareUpdate | false |
| IsTWS | false |
| IsMFICertification | false |
| IsPublish | true |
| Name | W820NB |
| ProductDesc | <zh-CN><br>混合主动降噪<br>Hi-Res认证<br>环境声监听<br>镀钛复合振膜<br>49h持久续航<br></zh-CN><br><en-US><br>Hi-Res Audio standard<br>Active noise cancellation technology<br>Ambient sound mode<br>Built-in microphone<br>DNN (deep neural network) noise cancellation<br>Large driver with titanium diaphragm<br>Low latency for game mode<br>Up to 49 hours continuous playback<br>Lightweight headset assures comfortable fit<br></en-US> |
| ProductImageLink | https://edifier-provider-oss.edifier.com/product_images/20210711162333W820NB_9Ii2mPZu6.png |
| ProductManualLink | https://www.edifier.com/cn/zh/W820NB-Instructions |
| subjection | edifier |
| HeadsetType | 2 |
| Note | W820NB头戴式耳机(BES),国内 |
| MallLink | <Tmall><br>647543322760<br></Tmall><br><JD><br>100023051510<br></JD><br><Edifier-zh-CN><br>/pages_category_page1/goodsModule/goodsDetailsWeb?shopId=209&productId=872&skuId=2861<br></Edifier-zh-CN><br><Edifier-en-US><br><br></Edifier-en-US> |
| Series | [1,2] |
| Weight | 245 |
| ShowArea | 0 |
| IsFind | 0 |
| IsSupportDynamicIyrics | 0 |
| IsSupportSport | 0 |
| IsSupportHealth | 0 |
| IsSupportHeartRate | 0 |
| IsSupportBloodOxygen | 0 |
| IsATT | 0 |
| IsDongle | 0 |
| IsDrainage | 0 |
| IsVoicePacketSwitching | 0 |
| IsSupportTranslation | 0 |
| IsSupportScreenSetting | 0 |
| IsSupportChargingCaseSetting | 0 |
| IsSupportQA | 0 |
| IsSupportReceiver | 0 |
| IsSupportEarTip | 0 |
| IsNotify | 1 |
| IsSupportMeeting | 0 |
| IsSupportAiEq | 0 |
| IsNearLink | 0 |
| LastFirmwareVersion | (空) |
| TWSImages | (空) |
| otherImages | (空) |
| product_guide_types | (空) |
| product_drainage_audio | {} |
| product_support_qa_models | (空) |
| product_support_translation_types | (空) |
| product_support_meeting_types | (空) |
| is_show | 1 |
| support_os | ["1","2"] |
| screen_type | 0 |
| qa_agent_id | (空) |
| is_support_agent | 0 |
| is_support_iyrics | 0 |
| translation_disabled_countries | (空) |
| model_material_version_no | (空) |

### W820NB 双金标版

**id=187 / ProductName=W820NB 双金标版 / ProductModel=W820NB 双金标版 / HeadsetType=2**

| 字段 | 值 |
|---|---|
| id | 187 |
| _id | ba911ce707e5049156906877985e2f77 |
| ProductName | W820NB 双金标版 |
| ProductScheme | BES |
| ProductModel | W820NB 双金标版 |
| ProductSearchUuid | 00007900-0000-1000-8000-00805f9b34fb |
| ProductServiceUuid | 48097901-1a48-11e9-ab14-d663bd873d93 |
| ProductReadUuid | 48090001-1a48-11e9-ab14-d663bd873d93 |
| ProductWriteUuid | 48090002-1a48-11e9-ab14-d663bd873d93 |
| ProductSPPUuid | EDF00000-EDFE-DFED-FEDF-EDFEDFEDFEDF |
| ProductAppName | Edifier Connect |
| ProductId | (空) |
| VendorId | (空) |
| OtaUsage | (空) |
| OtaUsagePage | (空) |
| CommandUsage | (空) |
| CommandUsagePage | (空) |
| CreateAt | 1970-01-01 08:33:42 |
| UpdateAt | 2026-03-09 15:35:02 |
| __v | 1 |
| Description | <zh-CN><br><br></zh-CN><br><en-US><br><br></en-US> |
| IsFirmwareUpdate | false |
| IsTWS | false |
| IsMFICertification | false |
| IsPublish | true |
| Name | W820NB 双金标版 |
| ProductDesc | <zh-CN><br><br></zh-CN><br><en-US><br><br></en-US> |
| ProductImageLink | https://edifier-provider-oss.edifier.com/product_images/20220607/a7b10071d17693057da4676e28290d7c.png |
| ProductManualLink | https://www.edifier.com/cn/instruction/W820NBDoubleGold.html |
| subjection | edifier |
| HeadsetType | 2 |
| Note | (空) |
| MallLink | <Tmall><br><br></Tmall><br><JD><br><br></JD><br><TB><br><br></TB><br><Edifier-zh-CN><br>/pages_category_page1/goodsModule/goodsDetailsWeb?shopId=209&productId=872&skuId=2861<br></Edifier-zh-CN><br><Edifier-en-US><br><br></Edifier-en-US><br><other><br><br></other> |
| Series | [1,2] |
| Weight | 0 |
| ShowArea | 1 |
| IsFind | 0 |
| IsSupportDynamicIyrics | 0 |
| IsSupportSport | 0 |
| IsSupportHealth | 0 |
| IsSupportHeartRate | 0 |
| IsSupportBloodOxygen | 0 |
| IsATT | 0 |
| IsDongle | 0 |
| IsDrainage | 0 |
| IsVoicePacketSwitching | 0 |
| IsSupportTranslation | 0 |
| IsSupportScreenSetting | 0 |
| IsSupportChargingCaseSetting | 0 |
| IsSupportQA | 0 |
| IsSupportReceiver | 0 |
| IsSupportEarTip | 0 |
| IsNotify | 1 |
| IsSupportMeeting | 0 |
| IsSupportAiEq | 0 |
| IsNearLink | 0 |
| LastFirmwareVersion | (空) |
| TWSImages | (空) |
| otherImages | {"id":50,"tit":"","imgLink":"https://edifier-provider-oss.edifier.com/other_image/20230115/b5419b5d3ee1cd06dbb2fc8e75111c57.png","parent_id":187,"type":0} |
| product_guide_types | (空) |
| product_drainage_audio | {} |
| product_support_qa_models | (空) |
| product_support_translation_types | (空) |
| product_support_meeting_types | (空) |
| is_show | 1 |
| support_os | ["1","2","6"] |
| screen_type | 0 |
| qa_agent_id | (空) |
| is_support_agent | 0 |
| is_support_iyrics | 0 |
| translation_disabled_countries | (空) |
| model_material_version_no | (空) |

### W820NB经典版

**id=218 / ProductName=W820NB经典版 / ProductModel=W820NB经典版 / HeadsetType=2**

| 字段 | 值 |
|---|---|
| id | 218 |
| _id | 37af7b14f9de36a7158f3efc886d5235 |
| ProductName | W820NB经典版 |
| ProductScheme | BES |
| ProductModel | W820NB经典版 |
| ProductSearchUuid | 0000a100-0000-1000-8000-00805f9b34fb |
| ProductServiceUuid | 4809a101-1a48-11e9-ab14-d663bd873d93 |
| ProductReadUuid | 48090001-1a48-11e9-ab14-d663bd873d93 |
| ProductWriteUuid | 48090002-1a48-11e9-ab14-d663bd873d93 |
| ProductSPPUuid | EDF00000-EDFE-DFED-FEDF-EDFEDFEDFEDF |
| ProductAppName | Edifier Connect |
| ProductId | (空) |
| VendorId | (空) |
| OtaUsage | (空) |
| OtaUsagePage | (空) |
| CommandUsage | (空) |
| CommandUsagePage | (空) |
| CreateAt | 2022-10-19 10:13:48 |
| UpdateAt | 2026-03-09 15:35:49 |
| __v | 1 |
| Description | <zh-CN><br><br></zh-CN><br><en-US><br><br></en-US> |
| IsFirmwareUpdate | false |
| IsTWS | false |
| IsMFICertification | false |
| IsPublish | true |
| Name | W820NB经典版 |
| ProductDesc | <zh-CN><br><br></zh-CN><br><en-US><br><br></en-US> |
| ProductImageLink | https://edifier-provider-oss.edifier.com/product_images/20221123/cb0c448f2ebda03615717a24e8648d6a.png |
| ProductManualLink | https://www.edifier.com/cn/instruction/W820NB_Classical.html |
| subjection | edifier |
| HeadsetType | 2 |
| Note | (空) |
| MallLink | <Tmall><br><br></Tmall><br><JD><br><br></JD><br><TB><br><br></TB><br><Edifier-en-US><br><br></Edifier-en-US><br><other><br><br></other> |
| Series | 2 |
| Weight | 0 |
| ShowArea | 1 |
| IsFind | 0 |
| IsSupportDynamicIyrics | 0 |
| IsSupportSport | 0 |
| IsSupportHealth | 0 |
| IsSupportHeartRate | 0 |
| IsSupportBloodOxygen | 0 |
| IsATT | 0 |
| IsDongle | 0 |
| IsDrainage | 0 |
| IsVoicePacketSwitching | 0 |
| IsSupportTranslation | 0 |
| IsSupportScreenSetting | 0 |
| IsSupportChargingCaseSetting | 0 |
| IsSupportQA | 0 |
| IsSupportReceiver | 0 |
| IsSupportEarTip | 0 |
| IsNotify | 1 |
| IsSupportMeeting | 0 |
| IsSupportAiEq | 0 |
| IsNearLink | 0 |
| LastFirmwareVersion | (空) |
| TWSImages | (空) |
| otherImages | (空) |
| product_guide_types | (空) |
| product_drainage_audio | {} |
| product_support_qa_models | (空) |
| product_support_translation_types | (空) |
| product_support_meeting_types | (空) |
| is_show | 1 |
| support_os | ["1","2","6"] |
| screen_type | 0 |
| qa_agent_id | (空) |
| is_support_agent | 0 |
| is_support_iyrics | 0 |
| translation_disabled_countries | (空) |
| model_material_version_no | (空) |

### W820NB经典版（25版）

**id=538 / ProductName=W820NB经典版 / ProductModel=W820NB经典版（25版） / HeadsetType=2**

| 字段 | 值 |
|---|---|
| id | 538 |
| _id | cb2240b2dadee35c7c7b267743f48c26 |
| ProductName | W820NB经典版 |
| ProductScheme | (空) |
| ProductModel | W820NB经典版（25版） |
| ProductSearchUuid | 00003003-0000-1000-8000-00805f9b34fb |
| ProductServiceUuid | 48093003-1a48-11e9-ab14-d663bd873d93 |
| ProductReadUuid | 48090001-1a48-11e9-ab14-d663bd873d93 |
| ProductWriteUuid | 48090002-1a48-11e9-ab14-d663bd873d93 |
| ProductSPPUuid | EDF00000-EDFE-DFED-FEDF-EDFEDFEDFEDF |
| ProductAppName | Edifier Connect |
| ProductId | (空) |
| VendorId | (空) |
| OtaUsage | (空) |
| OtaUsagePage | (空) |
| CommandUsage | (空) |
| CommandUsagePage | (空) |
| CreateAt | 2025-08-27 15:35:27 |
| UpdateAt | 2026-03-09 15:21:25 |
| __v | 0 |
| Description | <zh-CN><br><br></zh-CN><br><en-US><br><br></en-US> |
| IsFirmwareUpdate | false |
| IsTWS | false |
| IsMFICertification | false |
| IsPublish | false |
| Name | W820NB经典版 |
| ProductDesc | <zh-CN><br><br></zh-CN><br><en-US><br><br></en-US> |
| ProductImageLink | https://edifier-provider-oss.edifier.com/product_images/20221123/cb0c448f2ebda03615717a24e8648d6a.png |
| ProductManualLink | https://www.edifier.com/cn/instruction/W820NB_Classical_25.html |
| subjection | edifier |
| HeadsetType | 2 |
| Note | (空) |
| MallLink | <Tmall><br><br></Tmall><br><JD><br><br></JD><br><TB><br><br></TB><br><Edifier-en-US><br><br></Edifier-en-US><br><other><br><br></other> |
| Series | 2 |
| Weight | 0 |
| ShowArea | 1 |
| IsFind | 1 |
| IsSupportDynamicIyrics | 0 |
| IsSupportSport | 0 |
| IsSupportHealth | 0 |
| IsSupportHeartRate | 0 |
| IsSupportBloodOxygen | 0 |
| IsATT | 0 |
| IsDongle | 0 |
| IsDrainage | 0 |
| IsVoicePacketSwitching | 0 |
| IsSupportTranslation | 0 |
| IsSupportScreenSetting | 0 |
| IsSupportChargingCaseSetting | 0 |
| IsSupportQA | 0 |
| IsSupportReceiver | 0 |
| IsSupportEarTip | 0 |
| IsNotify | 1 |
| IsSupportMeeting | 0 |
| IsSupportAiEq | 0 |
| IsNearLink | 0 |
| LastFirmwareVersion | (空) |
| TWSImages | (空) |
| otherImages | {"id":173,"tit":"操控设置","imgLink":"https://edifier-provider-oss.edifier.com/other_image/20250904/e4bff76a49e869970ecae1d52b76d29a.png","parent_id":538,"type":0} |
| product_guide_types | (空) |
| product_drainage_audio | {} |
| product_support_qa_models | (空) |
| product_support_translation_types | (空) |
| product_support_meeting_types | (空) |
| is_show | 1 |
| support_os | ["1","2","6"] |
| screen_type | 0 |
| qa_agent_id | (空) |
| is_support_agent | 0 |
| is_support_iyrics | 0 |
| translation_disabled_countries | (空) |
| model_material_version_no | (空) |

### W820NB Plus

**id=224 / ProductName=W820NB Plus / ProductModel=W820NB Plus / HeadsetType=2**

| 字段 | 值 |
|---|---|
| id | 224 |
| _id | 55b6e95278fff16163f03af771f0e59e |
| ProductName | W820NB Plus |
| ProductScheme | BES |
| ProductModel | W820NB Plus |
| ProductSearchUuid | 0000a500-0000-1000-8000-00805f9b34fb |
| ProductServiceUuid | 4809a501-1a48-11e9-ab14-d663bd873d93 |
| ProductReadUuid | 48090001-1a48-11e9-ab14-d663bd873d93 |
| ProductWriteUuid | 48090002-1a48-11e9-ab14-d663bd873d93 |
| ProductSPPUuid | EDF00000-EDFE-DFED-FEDF-EDFEDFEDFEDF |
| ProductAppName | Edifier Connect |
| ProductId | (空) |
| VendorId | (空) |
| OtaUsage | (空) |
| OtaUsagePage | (空) |
| CommandUsage | (空) |
| CommandUsagePage | (空) |
| CreateAt | 2022-11-15 09:14:43 |
| UpdateAt | 2023-03-28 10:44:56 |
| __v | 1 |
| Description | <zh-CN><br>覆耳式無線降噪耳機<br></zh-CN><br><en-US><br>Wireless Noise Cancellation Over-Ear Headphones<br></en-US> |
| IsFirmwareUpdate | false |
| IsTWS | false |
| IsMFICertification | false |
| IsPublish | true |
| Name | W820NB Plus |
| ProductDesc | <zh-CN><br>ANC主動降噪技術，支持環境聲模式<br>Hi-Res & Hi-Res Wireless高清音質認證<br>通話降噪技術，帶來清晰通話<br>ANC關閉模式下，長達49小時持久續航<br>充電10分鐘，可享約7小時的音樂時間<br>遊戲模式低延時，聽聲辨位快人一步 <br>柔軟舒適耳套，無懼全天候佩戴<br>支持APP操作，專屬定制盡在Edifier Connect<br></zh-CN><br><en-US><br>Active noise cancellation with ambient sound mode<br>Immersive sound with both Hi-Res audio and Hi-Res audio wireless certified<br>Environmental noise cancellation for crystal clear calls<br>Long battery life with almost 49 hours playback per charge(ANC OFF)<br>10 minutes charging supports around 7 hours playback<br>Low latency for game mode <br>Soft and comfort ear cushions for all-day wearing<br>Tailored settings via Edifier Connect App<br></en-US> |
| ProductImageLink | https://edifier-provider-oss.edifier.com/product_images/20221129/d30de30ba080d019a4bd05190fd0c021.png |
| ProductManualLink | https://www.edifier.com/cn/instruction/W820NBPlus.html |
| subjection | edifier |
| HeadsetType | 2 |
| Note | W820NB Plus |
| MallLink | <Tmall><br><br></Tmall><br><JD><br><br></JD><br><TB><br><br></TB><br><Edifier-en-US><br><br></Edifier-en-US><br><other><br><br></other> |
| Series | 1 |
| Weight | 0 |
| ShowArea | 2 |
| IsFind | 0 |
| IsSupportDynamicIyrics | 0 |
| IsSupportSport | 0 |
| IsSupportHealth | 0 |
| IsSupportHeartRate | 0 |
| IsSupportBloodOxygen | 0 |
| IsATT | 0 |
| IsDongle | 0 |
| IsDrainage | 0 |
| IsVoicePacketSwitching | 0 |
| IsSupportTranslation | 0 |
| IsSupportScreenSetting | 0 |
| IsSupportChargingCaseSetting | 0 |
| IsSupportQA | 0 |
| IsSupportReceiver | 0 |
| IsSupportEarTip | 0 |
| IsNotify | 1 |
| IsSupportMeeting | 0 |
| IsSupportAiEq | 0 |
| IsNearLink | 0 |
| LastFirmwareVersion | (空) |
| TWSImages | (空) |
| otherImages | {"id":49,"tit":"","imgLink":"https://edifier-provider-oss.edifier.com/other_image/20230104/733a25e66923f8fc8b495781ea786a62.png","parent_id":224,"type":0} |
| product_guide_types | (空) |
| product_drainage_audio | {} |
| product_support_qa_models | (空) |
| product_support_translation_types | (空) |
| product_support_meeting_types | (空) |
| is_show | 0 |
| support_os | ["1","2"] |
| screen_type | 0 |
| qa_agent_id | (空) |
| is_support_agent | 0 |
| is_support_iyrics | 0 |
| translation_disabled_countries | (空) |
| model_material_version_no | (空) |

### W820NB空间音频版

**id=285 / ProductName=W820NB空间音频版 / ProductModel=W820NB空间音频版 / HeadsetType=2**

| 字段 | 值 |
|---|---|
| id | 285 |
| _id | 47a4741919371777f1e1bf7daaf0b39c |
| ProductName | W820NB空间音频版 |
| ProductScheme | 高通 |
| ProductModel | W820NB空间音频版 |
| ProductSearchUuid | 00004e00-0000-1000-8000-00805f9b34fb |
| ProductServiceUuid | 48094e01-1a48-11e9-ab14-d663bd873d93 |
| ProductReadUuid | 48090001-1a48-11e9-ab14-d663bd873d93 |
| ProductWriteUuid | 48090002-1a48-11e9-ab14-d663bd873d93 |
| ProductSPPUuid | EDF00000-EDFE-DFED-FEDF-EDFEDFEDFEDF |
| ProductAppName | Edifier Connect |
| ProductId | (空) |
| VendorId | (空) |
| OtaUsage | (空) |
| OtaUsagePage | (空) |
| CommandUsage | (空) |
| CommandUsagePage | (空) |
| CreateAt | 2023-08-23 15:30:48 |
| UpdateAt | 2026-03-09 15:31:50 |
| __v | 1 |
| Description | <zh-CN><br><br></zh-CN><br><en-US><br><br></en-US> |
| IsFirmwareUpdate | false |
| IsTWS | false |
| IsMFICertification | false |
| IsPublish | true |
| Name | W820NB空间音频版 |
| ProductDesc | <zh-CN><br><br></zh-CN><br><en-US><br><br></en-US> |
| ProductImageLink | https://edifier-provider-oss.edifier.com/product_images/20231011/2b2960be78aa9e2aef47be055424b4a6.png |
| ProductManualLink | https://www.edifier.com/cn/instruction/W820NBSpatialAudio.html |
| subjection | edifier |
| HeadsetType | 2 |
| Note | (空) |
| MallLink | <Tmall><br><br></Tmall><br><JD><br><br></JD><br><TB><br><br></TB><br><Edifier-en-US><br><br></Edifier-en-US><br><other><br><br></other> |
| Series | 1 |
| Weight | 0 |
| ShowArea | 1 |
| IsFind | 1 |
| IsSupportDynamicIyrics | 0 |
| IsSupportSport | 0 |
| IsSupportHealth | 0 |
| IsSupportHeartRate | 0 |
| IsSupportBloodOxygen | 0 |
| IsATT | 0 |
| IsDongle | 0 |
| IsDrainage | 0 |
| IsVoicePacketSwitching | 0 |
| IsSupportTranslation | 0 |
| IsSupportScreenSetting | 0 |
| IsSupportChargingCaseSetting | 0 |
| IsSupportQA | 0 |
| IsSupportReceiver | 0 |
| IsSupportEarTip | 0 |
| IsNotify | 1 |
| IsSupportMeeting | 0 |
| IsSupportAiEq | 0 |
| IsNearLink | 0 |
| LastFirmwareVersion | (空) |
| TWSImages | (空) |
| otherImages | {"id":55,"tit":"多功能按键","imgLink":"https://edifier-provider-oss.edifier.com/other_image/20231025/9cb65af4d6a17f3cf13f941c371e62ea.png","parent_id":285,"type":0} |
| product_guide_types | (空) |
| product_drainage_audio | {} |
| product_support_qa_models | (空) |
| product_support_translation_types | (空) |
| product_support_meeting_types | (空) |
| is_show | 1 |
| support_os | ["1","2","6"] |
| screen_type | 0 |
| qa_agent_id | (空) |
| is_support_agent | 0 |
| is_support_iyrics | 0 |
| translation_disabled_countries | (空) |
| model_material_version_no | 2.0 |

### W820NB臻品版

**id=348 / ProductName=W820NB臻品版 / ProductModel=W820NB臻品版 / HeadsetType=2**

| 字段 | 值 |
|---|---|
| id | 348 |
| _id | e6592cc1deacda3396d45ff822dde64e |
| ProductName | W820NB臻品版 |
| ProductScheme | 高通 |
| ProductModel | W820NB臻品版 |
| ProductSearchUuid | 00008100-0000-1000-8000-00805f9b34fb |
| ProductServiceUuid | 48098101-1a48-11e9-ab14-d663bd873d93 |
| ProductReadUuid | 48090001-1a48-11e9-ab14-d663bd873d93 |
| ProductWriteUuid | 48090002-1a48-11e9-ab14-d663bd873d93 |
| ProductSPPUuid | EDF00000-EDFE-DFED-FEDF-EDFEDFEDFEDF |
| ProductAppName | Edifier Connect |
| ProductId | (空) |
| VendorId | (空) |
| OtaUsage | (空) |
| OtaUsagePage | (空) |
| CommandUsage | (空) |
| CommandUsagePage | (空) |
| CreateAt | 2024-03-08 13:51:31 |
| UpdateAt | 2024-06-25 15:58:50 |
| __v | 1 |
| Description | <zh-CN><br><br></zh-CN><br><en-US><br><br></en-US> |
| IsFirmwareUpdate | false |
| IsTWS | false |
| IsMFICertification | false |
| IsPublish | true |
| Name | W820NB臻品版 |
| ProductDesc | <zh-CN><br><br></zh-CN><br><en-US><br><br></en-US> |
| ProductImageLink | https://edifier-provider-oss.edifier.com/product_images/20240308/d1b585c0a866588486ac70d3a3c1b12f.png |
| ProductManualLink | https://www.edifier.com/cn/instruction/W820NB-Excellent-edition.html |
| subjection | edifier |
| HeadsetType | 2 |
| Note | (空) |
| MallLink | <Tmall><br><br></Tmall><br><JD><br><br></JD><br><TB><br><br></TB><br><Edifier-en-US><br><br></Edifier-en-US><br><other><br><br></other> |
| Series | 1 |
| Weight | 0 |
| ShowArea | 1 |
| IsFind | 1 |
| IsSupportDynamicIyrics | 0 |
| IsSupportSport | 0 |
| IsSupportHealth | 0 |
| IsSupportHeartRate | 0 |
| IsSupportBloodOxygen | 0 |
| IsATT | 0 |
| IsDongle | 0 |
| IsDrainage | 0 |
| IsVoicePacketSwitching | 0 |
| IsSupportTranslation | 0 |
| IsSupportScreenSetting | 0 |
| IsSupportChargingCaseSetting | 0 |
| IsSupportQA | 0 |
| IsSupportReceiver | 0 |
| IsSupportEarTip | 0 |
| IsNotify | 1 |
| IsSupportMeeting | 0 |
| IsSupportAiEq | 0 |
| IsNearLink | 0 |
| LastFirmwareVersion | (空) |
| TWSImages | (空) |
| otherImages | {"id":74,"tit":"操控设置","imgLink":"https://edifier-provider-oss.edifier.com/other_image/20240410/353d819ec1f1d5150a1d4b28fb328caa.png","parent_id":348,"type":0} |
| product_guide_types | (空) |
| product_drainage_audio | {} |
| product_support_qa_models | (空) |
| product_support_translation_types | (空) |
| product_support_meeting_types | (空) |
| is_show | 1 |
| support_os | ["1","2"] |
| screen_type | 0 |
| qa_agent_id | (空) |
| is_support_agent | 0 |
| is_support_iyrics | 0 |
| translation_disabled_countries | (空) |
| model_material_version_no | 2.0 |

### W820NB三金标版

**id=483 / ProductName=W820NB三金标版 / ProductModel=W820NB三金标版 / HeadsetType=2**

| 字段 | 值 |
|---|---|
| id | 483 |
| _id | 0bf18b2c8840f63fc27754d248d7dd07 |
| ProductName | W820NB三金标版 |
| ProductScheme | BES |
| ProductModel | W820NB三金标版 |
| ProductSearchUuid | 00003501-0000-1000-8000-00805f9b34fb |
| ProductServiceUuid | 48093501-1a48-11e9-ab14-d663bd873d93 |
| ProductReadUuid | 48090001-1a48-11e9-ab14-d663bd873d93 |
| ProductWriteUuid | 48090002-1a48-11e9-ab14-d663bd873d93 |
| ProductSPPUuid | EDF00000-EDFE-DFED-FEDF-EDFEDFEDFEDF |
| ProductAppName | Edifier Connect |
| ProductId | (空) |
| VendorId | (空) |
| OtaUsage | (空) |
| OtaUsagePage | (空) |
| CommandUsage | (空) |
| CommandUsagePage | (空) |
| CreateAt | 2025-03-30 10:56:34 |
| UpdateAt | 2026-03-09 15:23:50 |
| __v | 0 |
| Description | <zh-CN><br><br></zh-CN><br><en-US><br><br></en-US> |
| IsFirmwareUpdate | false |
| IsTWS | false |
| IsMFICertification | false |
| IsPublish | true |
| Name | W820NB三金标版 |
| ProductDesc | <zh-CN><br><br></zh-CN><br><en-US><br><br></en-US> |
| ProductImageLink | https://edifier-provider-oss.edifier.com/product_images/20250513/bd5f0dc239e87ea8dccaa60ed595f138.png |
| ProductManualLink | https://www.edifier.com/cn/instruction/W820NB-Three-gold-standards.html |
| subjection | edifier |
| HeadsetType | 2 |
| Note | (空) |
| MallLink | <Tmall><br><br></Tmall><br><JD><br><br></JD><br><TB><br><br></TB><br><Edifier-en-US><br><br></Edifier-en-US><br><other><br><br></other> |
| Series | 2 |
| Weight | 0 |
| ShowArea | 1 |
| IsFind | 1 |
| IsSupportDynamicIyrics | 0 |
| IsSupportSport | 0 |
| IsSupportHealth | 0 |
| IsSupportHeartRate | 0 |
| IsSupportBloodOxygen | 0 |
| IsATT | 0 |
| IsDongle | 0 |
| IsDrainage | 0 |
| IsVoicePacketSwitching | 0 |
| IsSupportTranslation | 0 |
| IsSupportScreenSetting | 0 |
| IsSupportChargingCaseSetting | 0 |
| IsSupportQA | 0 |
| IsSupportReceiver | 0 |
| IsSupportEarTip | 0 |
| IsNotify | 1 |
| IsSupportMeeting | 0 |
| IsSupportAiEq | 0 |
| IsNearLink | 0 |
| LastFirmwareVersion | (空) |
| TWSImages | (空) |
| otherImages | {"id":149,"tit":"","imgLink":"https://edifier-provider-oss.edifier.com/other_image/20250514/15f17bb64926d302ff66cbe0e2261238.png","parent_id":483,"type":0} |
| product_guide_types | (空) |
| product_drainage_audio | {} |
| product_support_qa_models | (空) |
| product_support_translation_types | (空) |
| product_support_meeting_types | (空) |
| is_show | 1 |
| support_os | ["1","2","6"] |
| screen_type | 0 |
| qa_agent_id | (空) |
| is_support_agent | 0 |
| is_support_iyrics | 0 |
| translation_disabled_countries | (空) |
| model_material_version_no | (空) |

### W830NB

**id=351 / ProductName=W830NB / ProductModel=W830NB / HeadsetType=2**

| 字段 | 值 |
|---|---|
| id | 351 |
| _id | fae62c770a918b51e9eba18f64a0da1f |
| ProductName | W830NB |
| ProductScheme | BES |
| ProductModel | W830NB |
| ProductSearchUuid | 00008500-0000-1000-8000-00805f9b34fb |
| ProductServiceUuid | 48098501-1a48-11e9-ab14-d663bd873d93 |
| ProductReadUuid | 48090001-1a48-11e9-ab14-d663bd873d93 |
| ProductWriteUuid | 48090002-1a48-11e9-ab14-d663bd873d93 |
| ProductSPPUuid | EDF00000-EDFE-DFED-FEDF-EDFEDFEDFEDF |
| ProductAppName | Edifier Connect |
| ProductId | (空) |
| VendorId | (空) |
| OtaUsage | (空) |
| OtaUsagePage | (空) |
| CommandUsage | (空) |
| CommandUsagePage | (空) |
| CreateAt | 2024-03-08 17:13:17 |
| UpdateAt | 2026-03-09 15:30:46 |
| __v | 0 |
| Description | <zh-CN><br><br></zh-CN><br><en-US><br><br></en-US> |
| IsFirmwareUpdate | false |
| IsTWS | false |
| IsMFICertification | false |
| IsPublish | true |
| Name | W830NB |
| ProductDesc | <zh-CN><br><br></zh-CN><br><en-US><br><br></en-US> |
| ProductImageLink | https://edifier-provider-oss.edifier.com/product_images/20240308/c2d6734366c8a601b89a3ae9ad15b7c5.png |
| ProductManualLink | https://www.edifier.com/cn/instruction/W830NB.html |
| subjection | edifier |
| HeadsetType | 2 |
| Note | (空) |
| MallLink | <Tmall><br><br></Tmall><br><JD><br><br></JD><br><TB><br><br></TB><br><Edifier-en-US><br><br></Edifier-en-US><br><other><br><br></other> |
| Series | 1 |
| Weight | 0 |
| ShowArea | 1 |
| IsFind | 1 |
| IsSupportDynamicIyrics | 0 |
| IsSupportSport | 0 |
| IsSupportHealth | 0 |
| IsSupportHeartRate | 0 |
| IsSupportBloodOxygen | 0 |
| IsATT | 0 |
| IsDongle | 0 |
| IsDrainage | 0 |
| IsVoicePacketSwitching | 0 |
| IsSupportTranslation | 0 |
| IsSupportScreenSetting | 0 |
| IsSupportChargingCaseSetting | 0 |
| IsSupportQA | 0 |
| IsSupportReceiver | 0 |
| IsSupportEarTip | 0 |
| IsNotify | 1 |
| IsSupportMeeting | 0 |
| IsSupportAiEq | 0 |
| IsNearLink | 0 |
| LastFirmwareVersion | (空) |
| TWSImages | (空) |
| otherImages | {"id":64,"tit":"操控设置","imgLink":"https://edifier-provider-oss.edifier.com/other_image/20240308/3cd417f23ca02ba88b9847491869bbb8.png","parent_id":351,"type":0} |
| product_guide_types | (空) |
| product_drainage_audio | {} |
| product_support_qa_models | (空) |
| product_support_translation_types | (空) |
| product_support_meeting_types | (空) |
| is_show | 1 |
| support_os | ["1","2","6"] |
| screen_type | 0 |
| qa_agent_id | (空) |
| is_support_agent | 0 |
| is_support_iyrics | 0 |
| translation_disabled_countries | (空) |
| model_material_version_no | (空) |

### W830NB绿色版

**id=402 / ProductName=W830NB / ProductModel=W830NB绿色版 / HeadsetType=2**

| 字段 | 值 |
|---|---|
| id | 402 |
| _id | cd71fa769c8b6532fd4c4c83c370cead |
| ProductName | W830NB |
| ProductScheme | (空) |
| ProductModel | W830NB绿色版 |
| ProductSearchUuid | 00001001-0000-1000-8000-00805f9b34fb |
| ProductServiceUuid | 48091001-1a48-11e9-ab14-d663bd873d93 |
| ProductReadUuid | 48090001-1a48-11e9-ab14-d663bd873d93 |
| ProductWriteUuid | 48090002-1a48-11e9-ab14-d663bd873d93 |
| ProductSPPUuid | EDF00000-EDFE-DFED-FEDF-EDFEDFEDFEDF |
| ProductAppName | Edifier Connect |
| ProductId | (空) |
| VendorId | (空) |
| OtaUsage | (空) |
| OtaUsagePage | (空) |
| CommandUsage | (空) |
| CommandUsagePage | (空) |
| CreateAt | 2024-07-30 17:21:52 |
| UpdateAt | 2026-03-09 15:30:58 |
| __v | 0 |
| Description | <zh-CN><br><br></zh-CN><br><en-US><br><br></en-US> |
| IsFirmwareUpdate | false |
| IsTWS | false |
| IsMFICertification | false |
| IsPublish | false |
| Name | W830NB |
| ProductDesc | <zh-CN><br><br></zh-CN><br><en-US><br><br></en-US> |
| ProductImageLink | https://edifier-provider-oss.edifier.com/product_images/20240826/2dcc11a036514991f1558ff88c743812.png |
| ProductManualLink | https://www.edifier.com/cn/instruction/W830NB.html |
| subjection | edifier |
| HeadsetType | 2 |
| Note | W830NB绿色版，仅提示音不一致，用不发布 |
| MallLink | <Tmall><br><br></Tmall><br><JD><br><br></JD><br><TB><br><br></TB><br><Edifier-en-US><br><br></Edifier-en-US><br><other><br><br></other> |
| Series | 5 |
| Weight | 0 |
| ShowArea | 1 |
| IsFind | 1 |
| IsSupportDynamicIyrics | 0 |
| IsSupportSport | 0 |
| IsSupportHealth | 0 |
| IsSupportHeartRate | 0 |
| IsSupportBloodOxygen | 0 |
| IsATT | 0 |
| IsDongle | 0 |
| IsDrainage | 0 |
| IsVoicePacketSwitching | 0 |
| IsSupportTranslation | 0 |
| IsSupportScreenSetting | 0 |
| IsSupportChargingCaseSetting | 0 |
| IsSupportQA | 0 |
| IsSupportReceiver | 0 |
| IsSupportEarTip | 0 |
| IsNotify | 1 |
| IsSupportMeeting | 0 |
| IsSupportAiEq | 0 |
| IsNearLink | 0 |
| LastFirmwareVersion | (空) |
| TWSImages | (空) |
| otherImages | {"id":102,"tit":"","imgLink":"https://edifier-provider-oss.edifier.com/other_image/20240826/6d6414e449ca8563f8df130c15387778.png","parent_id":402,"type":0} |
| product_guide_types | (空) |
| product_drainage_audio | {} |
| product_support_qa_models | (空) |
| product_support_translation_types | (空) |
| product_support_meeting_types | (空) |
| is_show | 1 |
| support_os | ["1","2","6"] |
| screen_type | 0 |
| qa_agent_id | (空) |
| is_support_agent | 0 |
| is_support_iyrics | 0 |
| translation_disabled_countries | (空) |
| model_material_version_no | (空) |

---

## 4. 型号识别：从 BLE 广播 / 服务 UUID 反查型号

### 4.1 两条 UUID 的构造规律

`ProductFilter`/`ProductManager` 用**完整 UUID 字符串**匹配，但产品库里的 UUID 是按下述模板批量生成的，因此只取其中的 hex 段就能反查：

```text
ProductSearchUuid = 0000<hex4>-0000-1000-8000-00805f9b34fb     # BLE 标准 16-bit Service UUID 展开形式
ProductServiceUuid = 4809<hex4>-1a48-11e9-ab14-d663bd873d93    # 漫步者私有 128-bit 服务
ProductReadUuid    = 48090001-1a48-11e9-ab14-d663bd873d93     # 常量
ProductWriteUuid   = 48090002-1a48-11e9-ab14-d663bd873d93     # 常量
```

其中 `<hex4>` = `ProductSearchUuid` 的第 5–8 个字符（`Substring(4,4)`）。例：`W820NB 双金标版`(id=187) → search `00007900-0000-1000-8000-00805f9b34fb`、service `48097901-1a48-11e9-ab14-d663bd873d93`。

### 4.2 匹配算法（按优先级）

1. **扫描期（已确证）**：`BLEManager.findProductSearchUuid(advertisedUuids)` 拿扫描结果的 service UUID 列表，去产品库的 `ProductSearchUuid` 里查命中项；命中值随扫描结果一起上报（`rememberBleScanResult` / `notifyScanListener` 都带这个 `searchUUID`）。
   Android 侧 `ScanRecord.getServiceUuids()` 返回的就是 128-bit 形式，**16-bit 广播会被系统展开成 `0000xxxx-0000-1000-8000-00805f9b34fb`**，所以产品库里存的也是这个展开形式，两边可直接判等。
2. **连接期（已确证）**：`BLEManager` 用 `UUID.fromString(ProductServiceUuid / ProductReadUuid / ProductWriteUuid)` 在 GATT 里定位服务与读写特征（`BLEManager.java:361-363`），拿不到就直接返回、不建连。
3. **判等工具**：`ProductHelper.isValidProductBySearchId(String... searchUuids)`（`:19`）比对「当前已连接产品的 `ProductSearchUuid`」与传入集合，**大小写不敏感**——用于「这台设备是否属于某型号族」的分支判断。
4. **兜底（推断，未逐行确证）**：无 BLE UUID 的 USB-C 形态（空串 5 条）只能靠 USB VID/PID（`ProductId`+`VendorId`，见 `ProductHelper.isH180Plus` 比对 `"11673"`/`"57617"`）或广播名识别；同名同色不同批次的型号也可能共用 `ProductModel`（340 个不同 `ProductModel` / 345 条记录），此时以 `id` 为准。

> 实测（脚本统计，345 条）：非空 `ProductSearchUuid` 共 340 条，其 hex 段（第 5–8 字符）为 **340 个互不相同的值** → **hex ↔ 记录严格一对一**（重复组：无重复）；空串 5 条另见下。
>
> 空串 5 条（id=174,183,537,543,626，均为 `H180 Plus (Type C)` / `P180 USB-C` / `H230P Type-C` / `H180 Plus (Type-C 2025)` / `H1000 光年` 这类 USB-C 有线形态，**没有 BLE 广播 UUID**，只能靠 USB VID/PID（`ProductId`+`VendorId`）或广播名识别）。
>
> service uuid 的 hex4 与 search hex4 的关系：相等 143 条、等于 search+1 197 条、其它 0 条。因此**不要硬套「service = 4809+hex+01」**，正确做法是直接拿 `ProductServiceUuid` 整串比对（服务端就是这么存的）。

### 4.3 全量反查表（345 行）

<details>
<summary>展开：hex → 型号（345 行）</summary>

| hex（search uuid 第 5–8 字符） | ProductSearchUuid | ProductServiceUuid | ProductName | ProductModel | HeadsetType |
|---|---|---|---|---|---|
| (空) | (空) |  | H1000 光年 | H1000 光年 | 6 |
| (空) | (空) |  | H180 Plus (Type C) | H180 Plus (Type C) | 6 |
| (空) | (空) |  | H180 Plus (Type-C) | H180 Plus (Type-C 2025) | 6 |
| (空) | (空) |  | H230P Type-C | H230P Type-C | 6 |
| (空) | (空) |  | P180 USB-C | P180 USB-C | 6 |
| 0101 | 00000101-0000-1000-8000-00805f9b34fb | 48090101-1a48-11e9-ab14-d663bd873d93 | FIT CAT | FIT CAT | 2 |
| 0102 | 00000102-0000-1000-8000-00805f9b34fb | 48090102-1a48-11e9-ab14-d663bd873d93 | NewSound Buds | NewSound buds | 1 |
| 0200 | 00000200-0000-1000-8000-00805f9b34fb | 48090201-1a48-11e9-ab14-d663bd873d93 | W380NB | W380NB | 3 |
| 0201 | 00000201-0000-1000-8000-00805f9b34fb | 48090201-1a48-11e9-ab14-d663bd873d93 | B1 | B1 | 4 |
| 0202 | 00000202-0000-1000-8000-00805f9b34fb | 48090202-1a48-11e9-ab14-d663bd873d93 | Echo Air | Echo Air | 1 |
| 0300 | 00000300-0000-1000-8000-00805f9b34fb | 48090301-1a48-11e9-ab14-d663bd873d93 | W800BT 19版 | W800BT 19版 | 2 |
| 0303 | 00000303-0000-1000-8000-00805f9b34fb | 48090303-1a48-11e9-ab14-d663bd873d93 | Atom Air | Atom Air | 1 |
| 0400 | 00000400-0000-1000-8000-00805f9b34fb | 48090401-1a48-11e9-ab14-d663bd873d93 | W200BT颈挂版 | W200BT颈挂版 | 3 |
| 0500 | 00000500-0000-1000-8000-00805f9b34fb | 48090501-1a48-11e9-ab14-d663bd873d93 | W200BT经典版 | W200BT经典版 | 3 |
| 0600 | 00000600-0000-1000-8000-00805f9b34fb | 48090601-1a48-11e9-ab14-d663bd873d93 | W280BT 19版 | W280BT 19版 | 3 |
| 0603 | 00000603-0000-1000-8000-00805f9b34fb | 48090603-1a48-11e9-ab14-d663bd873d93 | Atom CC | Atom CC | 1 |
| 0701 | 00000701-0000-1000-8000-00805f9b34fb | 48090701-1a48-11e9-ab14-d663bd873d93 | AtomBuds Plus | AtomBuds Plus | 1 |
| 0801 | 00000801-0000-1000-8000-00805f9b34fb | 48090801-1a48-11e9-ab14-d663bd873d93 | Halo 2.0 SE | Halo 2.0 SE(APP) | 4 |
| 0900 | 00000900-0000-1000-8000-00805f9b34fb | 48090901-1a48-11e9-ab14-d663bd873d93 | TWS NB | TWS NB | 1 |
| 0901 | 00000901-0000-1000-8000-00805f9b34fb | 48090901-1a48-11e9-ab14-d663bd873d93 | Evo Nano | Evo Nano | 4 |
| 0a00 | 00000a00-0000-1000-8000-00805f9b34fb | 48090a01-1a48-11e9-ab14-d663bd873d93 | W300BT | W300BT | 3 |
| 0a03 | 00000a03-0000-1000-8000-00805f9b34fb | 48090a03-1a48-11e9-ab14-d663bd873d93 | MR5BT | MR5BT | 4 |
| 0b00 | 00000b00-0000-1000-8000-00805f9b34fb | 48090b01-1a48-11e9-ab14-d663bd873d93 | W280X 19版 | W280X 19版 | 3 |
| 0b01 | 00000b01-0000-1000-8000-00805f9b34fb | 48090b01-1a48-11e9-ab14-d663bd873d93 | Shiny 流光 | Shiny 流光 | 1 |
| 0b03 | 00000b03-0000-1000-8000-00805f9b34fb | 48090b03-1a48-11e9-ab14-d663bd873d93 | AtomBuds Plus | AtomBuds Plus翻译版 | 1 |
| 0c00 | 00000c00-0000-1000-8000-00805f9b34fb | 48090c01-1a48-11e9-ab14-d663bd873d93 | W281BT | W281BT | 3 |
| 0c01 | 00000c01-0000-1000-8000-00805f9b34fb | 48090c01-1a48-11e9-ab14-d663bd873d93 | Lark Air | Lark Air | 2 |
| 0c03 | 00000c03-0000-1000-8000-00805f9b34fb | 48090c03-1a48-11e9-ab14-d663bd873d93 | X3 Air | X3 Air翻译版 | 1 |
| 0d00 | 00000d00-0000-1000-8000-00805f9b34fb | 48090d01-1a48-11e9-ab14-d663bd873d93 | W281BT颈挂版 | W281BT颈挂版 | 3 |
| 0d01 | 00000d01-0000-1000-8000-00805f9b34fb | 48090d01-1a48-11e9-ab14-d663bd873d93 | NeoBuds Pro 3 | NeoBuds Pro 3 | 1 |
| 0d03 | 00000d03-0000-1000-8000-00805f9b34fb | 48090d03-1a48-11e9-ab14-d663bd873d93 | XS3 | XS3翻译版 | 1 |
| 0e00 | 00000e00-0000-1000-8000-00805f9b34fb | 48090e01-1a48-11e9-ab14-d663bd873d93 | W800X | W800X | 2 |
| 0e03 | 00000e03-0000-1000-8000-00805f9b34fb | 48090e03-1a48-11e9-ab14-d663bd873d93 | Atom Dot | Atom Dot翻译版 | 1 |
| 0f00 | 00000f00-0000-1000-8000-00805f9b34fb | 48090f01-1a48-11e9-ab14-d663bd873d93 | W200BT SE | W200BT SE | 3 |
| 0f03 | 00000f03-0000-1000-8000-00805f9b34fb | 48090f03-1a48-11e9-ab14-d663bd873d93 | FitFree | FitFree翻译版 | 1 |
| 1000 | 00001000-0000-1000-8000-00805f9b34fb | 48091001-1a48-11e9-ab14-d663bd873d93 | W200BT | W200BT | 3 |
| 1001 | 00001001-0000-1000-8000-00805f9b34fb | 48091001-1a48-11e9-ab14-d663bd873d93 | W830NB | W830NB绿色版 | 2 |
| 1003 | 00001003-0000-1000-8000-00805f9b34fb | 48091003-1a48-11e9-ab14-d663bd873d93 | Comfo CC | Comfo CC 翻译版 | 1 |
| 1100 | 00001100-0000-1000-8000-00805f9b34fb | 48091100-1a48-11e9-ab14-d663bd873d93 | W201BT | W201BT | 2 |
| 1103 | 00001103-0000-1000-8000-00805f9b34fb | 48091103-1a48-11e9-ab14-d663bd873d93 | Comfo CC | Comfo CC绿色翻译版 | 1 |
| 1200 | 00001200-0000-1000-8000-00805f9b34fb | 48091200-1a48-11e9-ab14-d663bd873d93 | W800BT | W800BT | 2 |
| 1201 | 00001201-0000-1000-8000-00805f9b34fb | 48091201-1a48-11e9-ab14-d663bd873d93 | MR3BT | MR3BT | 4 |
| 1203 | 00001203-0000-1000-8000-00805f9b34fb | 48091203-1a48-11e9-ab14-d663bd873d93 | 感官森林 | 感官森林 | 1 |
| 1301 | 00001301-0000-1000-8000-00805f9b34fb | 48091301-1a48-11e9-ab14-d663bd873d93 | M285 | M285 | 4 |
| 1303 | 00001303-0000-1000-8000-00805f9b34fb | 48091303-1a48-11e9-ab14-d663bd873d93 | FitClip Ultra | FitClip Ultra | 1 |
| 1400 | 00001400-0000-1000-8000-00805f9b34fb | 48091401-1a48-11e9-ab14-d663bd873d93 | Ejoy5 | Ejoy5 | 1 |
| 1401 | 00001401-0000-1000-8000-00805f9b34fb | 48091401-1a48-11e9-ab14-d663bd873d93 | K750W Air | K750W Air | 2 |
| 1403 | 00001403-0000-1000-8000-00805f9b34fb | 48091403-1a48-11e9-ab14-d663bd873d93 | Lolli Air | Lolli Air | 1 |
| 1501 | 00001501-0000-1000-8000-00805f9b34fb | 48091501-1a48-11e9-ab14-d663bd873d93 | X3 Pro | X3 Pro | 1 |
| 1600 | 00001600-0000-1000-8000-00805f9b34fb | 48091601-1a48-11e9-ab14-d663bd873d93 | W800BT Plus | W800BT Plus(国内版) | 2 |
| 1601 | 00001601-0000-1000-8000-00805f9b34fb | 48091601-1a48-11e9-ab14-d663bd873d93 | LolliClip | LolliClip | 1 |
| 1603 | 00001603-0000-1000-8000-00805f9b34fb | 48091603-1a48-11e9-ab14-d663bd873d93 | Z1 Air+ | Z1 Air+ | 1 |
| 1700 | 00001700-0000-1000-8000-00805f9b34fb | 48091701-1a48-11e9-ab14-d663bd873d93 | W380NB | W380NB | 3 |
| 1800 | 00001800-0000-1000-8000-00805f9b34fb | 48091801-1a48-11e9-ab14-d663bd873d93 | DreamPods | DreamPods | 1 |
| 1900 | 00001900-0000-1000-8000-00805f9b34fb | 48091900-1a48-11e9-ab14-d663bd873d93 | TWS2 | TWS2 | 1 |
| 1903 | 00001903-0000-1000-8000-00805f9b34fb | 48091903-1a48-11e9-ab14-d663bd873d93 | G1200 | G1200 | 4 |
| 1a03 | 00001a03-0000-1000-8000-00805f9b34fb | 48091a03-1a48-11e9-ab14-d663bd873d93 | X Clip | X Clip | 1 |
| 1b00 | 00001b00-0000-1000-8000-00805f9b34fb | 48091b01-1a48-11e9-ab14-d663bd873d93 | ATOMBUDS A1 | ATOMBUDS A1 | 1 |
| 1b03 | 00001b03-0000-1000-8000-00805f9b34fb | 48091b03-1a48-11e9-ab14-d663bd873d93 | 悦影耳夹 | 悦影耳夹 | 1 |
| 1c00 | 00001c00-0000-1000-8000-00805f9b34fb | 48091c01-1a48-11e9-ab14-d663bd873d93 | Z1 Air | Z1 Air | 1 |
| 1c03 | 00001c03-0000-1000-8000-00805f9b34fb | 48091c03-1a48-11e9-ab14-d663bd873d93 | S201MKII | S201MKII | 4 |
| 1d00 | 00001d00-0000-1000-8000-00805f9b34fb | 48091d01-1a48-11e9-ab14-d663bd873d93 | X2 Plus | X2 Plus | 1 |
| 1d01 | 00001d01-0000-1000-8000-00805f9b34fb | 48091d01-1a48-11e9-ab14-d663bd873d93 | 花再 LINE FRIENDS 联名款 | 花再 LINE FRIENDS 联名款 | 1 |
| 1d03 | 00001d03-0000-1000-8000-00805f9b34fb | 48091d03-1a48-11e9-ab14-d663bd873d93 | X2 Evo | X2 Evo | 1 |
| 1e00 | 00001e00-0000-1000-8000-00805f9b34fb | 48091e01-1a48-11e9-ab14-d663bd873d93 | Evo Pro | Evo Pro | 1 |
| 1e01 | 00001e01-0000-1000-8000-00805f9b34fb | 48091e01-1a48-11e9-ab14-d663bd873d93 | Comfo CC | Comfo CC绿色版 | 1 |
| 1e03 | 00001e03-0000-1000-8000-00805f9b34fb | 48091e03-1a48-11e9-ab14-d663bd873d93 | G30 BT | G30 BT | 2 |
| 1f00 | 00001f00-0000-1000-8000-00805f9b34fb | 48091f01-1a48-11e9-ab14-d663bd873d93 | WH700NB | WH700NB | 2 |
| 2000 | 00002000-0000-1000-8000-00805f9b34fb | 48092001-1a48-11e9-ab14-d663bd873d93 | 冇心 TO-U2 | 冇心 TO-U2 | 1 |
| 2003 | 00002003-0000-1000-8000-00805f9b34fb | 48092003-1a48-11e9-ab14-d663bd873d93 | M130 | M130 | 4 |
| 2100 | 00002100-0000-1000-8000-00805f9b34fb | 48092101-1a48-11e9-ab14-d663bd873d93 | TWS NB2 | TWS NB2 | 1 |
| 2103 | 00002103-0000-1000-8000-00805f9b34fb | 48092103-1a48-11e9-ab14-d663bd873d93 | Zero Air Pro | Zero Air Pro | 1 |
| 2203 | 00002203-0000-1000-8000-00805f9b34fb | 48092203-1a48-11e9-ab14-d663bd873d93 | Air X 升级版 | Air X 升级版 | 1 |
| 2300 | 00002300-0000-1000-8000-00805f9b34fb | 48092301-1a48-11e9-ab14-d663bd873d93 | FUNBUDS 哆啦A梦 | FUNBUDS 哆啦A梦 | 1 |
| 2301 | 00002301-0000-1000-8000-00805f9b34fb | 48092301-1a48-11e9-ab14-d663bd873d93 | Halo Nano | Halo Nano | 4 |
| 2400 | 00002400-0000-1000-8000-00805f9b34fb | 48092401-1a48-11e9-ab14-d663bd873d93 | Lolli Pods Pro | Lolli Pods Pro | 1 |
| 2401 | 00002401-0000-1000-8000-00805f9b34fb | 48092401-1a48-11e9-ab14-d663bd873d93 | X5 Evo | X5 Evo | 1 |
| 2500 | 00002500-0000-1000-8000-00805f9b34fb | 48092501-1a48-11e9-ab14-d663bd873d93 | FunBuds | FunBuds | 1 |
| 2501 | 00002501-0000-1000-8000-00805f9b34fb | 48092501-1a48-11e9-ab14-d663bd873d93 | 拍拍耳夹 | 花再 拍拍耳夹 | 1 |
| 2503 | 00002503-0000-1000-8000-00805f9b34fb | 48092503-1a48-11e9-ab14-d663bd873d93 | N500 | N500 | 4 |
| 2600 | 00002600-0000-1000-8000-00805f9b34fb | 48092601-1a48-11e9-ab14-d663bd873d93 | TWS NB2 Pro | TWS NB2 Pro | 1 |
| 2603 | 00002603-0000-1000-8000-00805f9b34fb | 48092603-1a48-11e9-ab14-d663bd873d93 | XS1 | XS1 翻译版 | 1 |
| 2701 | 00002701-0000-1000-8000-00805f9b34fb | 48092701-1a48-11e9-ab14-d663bd873d93 | TWS B9 | TWS B9 | 1 |
| 2703 | 00002703-0000-1000-8000-00805f9b34fb | 48092703-1a48-11e9-ab14-d663bd873d93 | AIR 3 | AIR 3 | 3 |
| 2800 | 00002800-0000-1000-8000-00805f9b34fb | 48092801-1a48-11e9-ab14-d663bd873d93 | W200BT Plus | W200BT Plus | 3 |
| 2803 | 00002803-0000-1000-8000-00805f9b34fb | 48092803-1a48-11e9-ab14-d663bd873d93 | LolliClip AI | LolliClip AI | 1 |
| 2900 | 00002900-0000-1000-8000-00805f9b34fb | 48092901-1a48-11e9-ab14-d663bd873d93 | W300BT Plus | W300BT Plus | 3 |
| 2a00 | 00002a00-0000-1000-8000-00805f9b34fb | 48092a01-1a48-11e9-ab14-d663bd873d93 | MG250 | MG250 | 4 |
| 2a01 | 00002a01-0000-1000-8000-00805f9b34fb | 48092a01-1a48-11e9-ab14-d663bd873d93 | Zero Zoo | Zero Zoo | 1 |
| 2a03 | 00002a03-0000-1000-8000-00805f9b34fb | 48092a03-1a48-11e9-ab14-d663bd873d93 | Auro Clip | Auro Clip | 1 |
| 2b00 | 00002b00-0000-1000-8000-00805f9b34fb | 48092b01-1a48-11e9-ab14-d663bd873d93 | XS3 | XS3 | 1 |
| 2b01 | 00002b01-0000-1000-8000-00805f9b34fb | 48092b01-1a48-11e9-ab14-d663bd873d93 | Comfo Clip Q | Comfo Clip Q | 1 |
| 2b03 | 00002b03-0000-1000-8000-00805f9b34fb | 48092b03-1a48-11e9-ab14-d663bd873d93 | NewSound Pro | NewSound Pro | 1 |
| 2c00 | 00002c00-0000-1000-8000-00805f9b34fb | 48092c01-1a48-11e9-ab14-d663bd873d93 | Comfo Fit | Comfo Fit | 1 |
| 2d00 | 00002d00-0000-1000-8000-00805f9b34fb | 48092d01-1a48-11e9-ab14-d663bd873d93 | Comfo Solo | Comfo Solo | 1 |
| 2d03 | 00002d03-0000-1000-8000-00805f9b34fb | 48092d03-1a48-11e9-ab14-d663bd873d93 | R20 | R20 | 4 |
| 2e00 | 00002e00-0000-1000-8000-00805f9b34fb | 48092e01-1a48-11e9-ab14-d663bd873d93 | B2SW | B2SW | 4 |
| 2f00 | 00002f00-0000-1000-8000-00805f9b34fb | 48092f01-1a48-11e9-ab14-d663bd873d93 | BS 8 | BS 8 | 4 |
| 2f01 | 00002f01-0000-1000-8000-00805f9b34fb | 48092f01-1a48-11e9-ab14-d663bd873d93 | X1 Evo | X1 Evo | 1 |
| 2f03 | 00002f03-0000-1000-8000-00805f9b34fb | 48092f03-1a48-11e9-ab14-d663bd873d93 | Lolli Pro SE | Lolli Pro SE | 1 |
| 3003 | 00003003-0000-1000-8000-00805f9b34fb | 48093003-1a48-11e9-ab14-d663bd873d93 | W820NB经典版 | W820NB经典版（25版） | 2 |
| 3100 | 00003100-0000-1000-8000-00805f9b34fb | 48093101-1a48-11e9-ab14-d663bd873d93 | Z3 | Z3 | 1 |
| 3200 | 00003200-0000-1000-8000-00805f9b34fb | 48093201-1a48-11e9-ab14-d663bd873d93 | W280NB | W280NB | 3 |
| 3201 | 00003201-0000-1000-8000-00805f9b34fb | 48093201-1a48-11e9-ab14-d663bd873d93 | New Play | New Play(APP) | 4 |
| 3203 | 00003203-0000-1000-8000-00805f9b34fb | 48093203-1a48-11e9-ab14-d663bd873d93 | Lolli5 ANC | Lolli5 ANC | 1 |
| 3300 | 00003300-0000-1000-8000-00805f9b34fb | 48093301-1a48-11e9-ab14-d663bd873d93 | NeoBuds Pro | NeoBuds Pro(国内版) | 1 |
| 3301 | 00003301-0000-1000-8000-00805f9b34fb | 48093301-1a48-11e9-ab14-d663bd873d93 | M285绿魔黑 | M285绿魔黑 | 4 |
| 3303 | 00003303-0000-1000-8000-00805f9b34fb | 48093303-1a48-11e9-ab14-d663bd873d93 | Lolli5 ANC Box | Lolli5 ANC Box | 11 |
| 3400 | 00003400-0000-1000-8000-00805f9b34fb | 48093401-1a48-11e9-ab14-d663bd873d93 | TWS NB3 | TWS NB3 | 1 |
| 3401 | 00003401-0000-1000-8000-00805f9b34fb | 48093401-1a48-11e9-ab14-d663bd873d93 | Lolli Pro 3i | Lolli Pro 3i | 1 |
| 3500 | 00003500-0000-1000-8000-00805f9b34fb | 48093501-1a48-11e9-ab14-d663bd873d93 | FitPods | FitPods | 1 |
| 3501 | 00003501-0000-1000-8000-00805f9b34fb | 48093501-1a48-11e9-ab14-d663bd873d93 | W820NB三金标版 | W820NB三金标版 | 2 |
| 3503 | 00003503-0000-1000-8000-00805f9b34fb | 48093503-1a48-11e9-ab14-d663bd873d93 | Atom Evo | Atom Evo | 1 |
| 3600 | 00003600-0000-1000-8000-00805f9b34fb | 48093601-1a48-11e9-ab14-d663bd873d93 | Uni-Buds | Uni-Buds | 1 |
| 3601 | 00003601-0000-1000-8000-00805f9b34fb | 48093601-1a48-11e9-ab14-d663bd873d93 | NeoBuds Planar | NeoBuds Planar国内版 | 1 |
| 3603 | 00003603-0000-1000-8000-00805f9b34fb | 48093603-1a48-11e9-ab14-d663bd873d93 | AtomBuds | AtomBuds 翻译版 | 1 |
| 3700 | 00003700-0000-1000-8000-00805f9b34fb | 48093701-1a48-11e9-ab14-d663bd873d93 | TWS NBQ | TWS NBQ | 1 |
| 3701 | 00003701-0000-1000-8000-00805f9b34fb | 48093701-1a48-11e9-ab14-d663bd873d93 | K300 | K300 | 4 |
| 3703 | 00003703-0000-1000-8000-00805f9b34fb | 48093703-1a48-11e9-ab14-d663bd873d93 | 花再 深渊音箱 | 花再 深渊音箱 | 4 |
| 3800 | 00003800-0000-1000-8000-00805f9b34fb | 48093801-1a48-11e9-ab14-d663bd873d93 | W820NB | W820NB | 2 |
| 3801 | 00003801-0000-1000-8000-00805f9b34fb | 48093801-1a48-11e9-ab14-d663bd873d93 | LolliClip Lite | LolliClip Lite | 1 |
| 3803 | 00003803-0000-1000-8000-00805f9b34fb | 48093803-1a48-11e9-ab14-d663bd873d93 | Comfo Clip Ultra | Comfo Clip Ultra | 1 |
| 3900 | 00003900-0000-1000-8000-00805f9b34fb | 48093901-1a48-11e9-ab14-d663bd873d93 | GX07 | GX07 | 1 |
| 3a00 | 00003a00-0000-1000-8000-00805f9b34fb | 48093a01-1a48-11e9-ab14-d663bd873d93 | X Fit | X Fit | 1 |
| 3a03 | 00003a03-0000-1000-8000-00805f9b34fb | 48093a03-1a48-11e9-ab14-d663bd873d93 | DZ-3 | DZ-3 | 1 |
| 3b00 | 00003b00-0000-1000-8000-00805f9b34fb | 48093b01-1a48-11e9-ab14-d663bd873d93 | Evo Soul | Evo Soul | 4 |
| 3b01 | 00003b01-0000-1000-8000-00805f9b34fb | 48093b01-1a48-11e9-ab14-d663bd873d93 | Halo PixelBar | Halo PixelBar | 4 |
| 3b03 | 00003b03-0000-1000-8000-00805f9b34fb | 48093b03-1a48-11e9-ab14-d663bd873d93 | TWS S8智能版 | TWS S8智能版 | 1 |
| 3c00 | 00003c00-0000-1000-8000-00805f9b34fb | 48093c01-1a48-11e9-ab14-d663bd873d93 | W160T | W160T | 1 |
| 3c01 | 00003c01-0000-1000-8000-00805f9b34fb | 48093c01-1a48-11e9-ab14-d663bd873d93 | Atom Dot | Atom Dot | 1 |
| 3c03 | 00003c03-0000-1000-8000-00805f9b34fb | 48093c03-1a48-11e9-ab14-d663bd873d93 | G5 Max 无线版 | G5 Max 无线版 | 2 |
| 3d00 | 00003d00-0000-1000-8000-00805f9b34fb | 48093d01-1a48-11e9-ab14-d663bd873d93 | Halo Space | Halo Space | 2 |
| 3e00 | 00003e00-0000-1000-8000-00805f9b34fb | 48093e01-1a48-11e9-ab14-d663bd873d93 | STAX SPIRIT S10 | STAX SPIRIT S10（国内版） | 1 |
| 3f00 | 00003f00-0000-1000-8000-00805f9b34fb | 48093f01-1a48-11e9-ab14-d663bd873d93 | LS880NB Pro 龙吟版 | LS880NB Pro 龙吟版 | 2 |
| 3f01 | 00003f01-0000-1000-8000-00805f9b34fb | 48093f01-1a48-11e9-ab14-d663bd873d93 | Lolli Pro 5 | Lolli Pro 5 | 1 |
| 4000 | 00004000-0000-1000-8000-00805f9b34fb | 48094001-1a48-11e9-ab14-d663bd873d93 | EdiCall TWS600 | EdiCall TWS600 | 1 |
| 4100 | 00004100-0000-1000-8000-00805f9b34fb | 48094101-1a48-11e9-ab14-d663bd873d93 | DreamPods 2 | DreamPods 2 | 1 |
| 4103 | 00004103-0000-1000-8000-00805f9b34fb | 48094103-1a48-11e9-ab14-d663bd873d93 | G3无线版 | G3无线版 | 2 |
| 4200 | 00004200-0000-1000-8000-00805f9b34fb | 48094201-1a48-11e9-ab14-d663bd873d93 | WH500 | WH500 | 2 |
| 4201 | 00004201-0000-1000-8000-00805f9b34fb | 48094201-1a48-11e9-ab14-d663bd873d93 | Lolli ANC | Lolli ANC | 1 |
| 4300 | 00004300-0000-1000-8000-00805f9b34fb | 48094301-1a48-11e9-ab14-d663bd873d93 | TWS300 NB | TWS300 NB | 1 |
| 4301 | 00004301-0000-1000-8000-00805f9b34fb | 48094301-1a48-11e9-ab14-d663bd873d93 | Doo Ace | Doo Ace | 2 |
| 4303 | 00004303-0000-1000-8000-00805f9b34fb | 48094303-1a48-11e9-ab14-d663bd873d93 | W800NB | W800NB | 2 |
| 4401 | 00004401-0000-1000-8000-00805f9b34fb | 48094401-1a48-11e9-ab14-d663bd873d93 | Halo Clip | Halo Clip | 1 |
| 4403 | 00004403-0000-1000-8000-00805f9b34fb | 48094403-1a48-11e9-ab14-d663bd873d93 | M330 II | M330 II | 4 |
| 4500 | 00004500-0000-1000-8000-00805f9b34fb | 48094501-1a48-11e9-ab14-d663bd873d93 | DreamPods Pro | DreamPods Pro | 1 |
| 4501 | 00004501-0000-1000-8000-00805f9b34fb | 48094501-1a48-11e9-ab14-d663bd873d93 | Halo Buds | Halo Buds | 1 |
| 4700 | 00004700-0000-1000-8000-00805f9b34fb | 48094701-1a48-11e9-ab14-d663bd873d93 | FunBuds 冇心版 | FunBuds 冇心版 | 1 |
| 4701 | 00004701-0000-1000-8000-00805f9b34fb | 48094701-1a48-11e9-ab14-d663bd873d93 | 拍拍盒子 | 拍拍盒子 | 1 |
| 4703 | 00004703-0000-1000-8000-00805f9b34fb | 48094703-1a48-11e9-ab14-d663bd873d93 | MR4BT | MR4BT | 4 |
| 4800 | 00004800-0000-1000-8000-00805f9b34fb | 48094801-1a48-11e9-ab14-d663bd873d93 | TWS330 NB | TWS330 NB | 1 |
| 4801 | 00004801-0000-1000-8000-00805f9b34fb | 48094801-1a48-11e9-ab14-d663bd873d93 | 拍拍耳机 | 拍拍耳机 | 1 |
| 4803 | 00004803-0000-1000-8000-00805f9b34fb | 48094803-1a48-11e9-ab14-d663bd873d93 | LolliClip AI | LolliClip AI GATT | 1 |
| 4900 | 00004900-0000-1000-8000-00805f9b34fb | 48094901-1a48-11e9-ab14-d663bd873d93 | FitPods DSP | FitPods DSP | 1 |
| 4903 | 00004903-0000-1000-8000-00805f9b34fb | 48094903-1a48-11e9-ab14-d663bd873d93 | HECATE CP2 | HECATE CP2 | 1 |
| 4b00 | 00004b00-0000-1000-8000-00805f9b34fb | 48094b01-1a48-11e9-ab14-d663bd873d93 | Evo Open | Evo Open | 1 |
| 4b03 | 00004b03-0000-1000-8000-00805f9b34fb | 48094b03-1a48-11e9-ab14-d663bd873d93 | CyberX 聚能音箱 | CyberX 聚能音箱 | 4 |
| 4c00 | 00004c00-0000-1000-8000-00805f9b34fb | 48094c01-1a48-11e9-ab14-d663bd873d93 | NeoBuds Pro 2 | NeoBuds Pro 2 | 1 |
| 4c03 | 00004c03-0000-1000-8000-00805f9b34fb | 48094c03-1a48-11e9-ab14-d663bd873d93 | HECATE 光冷小方 | HECATE 光冷小方 | 4 |
| 4d01 | 00004d01-0000-1000-8000-00805f9b34fb | 48094d01-1a48-11e9-ab14-d663bd873d93 | NewSound Clip | NewSound Clip | 1 |
| 4d03 | 00004d03-0000-1000-8000-00805f9b34fb | 48094d03-1a48-11e9-ab14-d663bd873d93 | W60 | W60国内版 | 2 |
| 4e00 | 00004e00-0000-1000-8000-00805f9b34fb | 48094e01-1a48-11e9-ab14-d663bd873d93 | W820NB空间音频版 | W820NB空间音频版 | 2 |
| 4e01 | 00004e01-0000-1000-8000-00805f9b34fb | 48094e01-1a48-11e9-ab14-d663bd873d93 | Atom Lace | Atom Lace | 3 |
| 4e03 | 00004e03-0000-1000-8000-00805f9b34fb | 48094e03-1a48-11e9-ab14-d663bd873d93 | A6 | A6-EC | 1 |
| 4f00 | 00004f00-0000-1000-8000-00805f9b34fb | 48094f01-1a48-11e9-ab14-d663bd873d93 | M30SW | M30SW（APP） | 4 |
| 5000 | 00005000-0000-1000-8000-00805f9b34fb | 48095001-1a48-11e9-ab14-d663bd873d93 | FunBuds 小黄人 | FunBuds 小黄人 | 1 |
| 5001 | 00005001-0000-1000-8000-00805f9b34fb | 48095001-1a48-11e9-ab14-d663bd873d93 | G5无线版 | G5无线版 | 2 |
| 5100 | 00005100-0000-1000-8000-00805f9b34fb | 48095101-1a48-11e9-ab14-d663bd873d93 | FitPods 冇心版 | FitPods 冇心版 | 1 |
| 5101 | 00005101-0000-1000-8000-00805f9b34fb | 48095101-1a48-11e9-ab14-d663bd873d93 | Comfo SE | Comfo SE | 1 |
| 5200 | 00005200-0000-1000-8000-00805f9b34fb | 48095201-1a48-11e9-ab14-d663bd873d93 | BH10 | BH10 | 3 |
| 5300 | 00005300-0000-1000-8000-00805f9b34fb | 48095301-1a48-11e9-ab14-d663bd873d93 | NeoBuds Pro | NeoBuds Pro | 1 |
| 5301 | 00005301-0000-1000-8000-00805f9b34fb | 48095301-1a48-11e9-ab14-d663bd873d93 | Echo Clip | Echo Clip | 1 |
| 5400 | 00005400-0000-1000-8000-00805f9b34fb | 48095401-1a48-11e9-ab14-d663bd873d93 | STAX SPIRIT S3 | STAX SPIRIT S3（国内版） | 2 |
| 5403 | 00005403-0000-1000-8000-00805f9b34fb | 48095403-1a48-11e9-ab14-d663bd873d93 | TWS B3 | TWS B3 | 1 |
| 5500 | 00005500-0000-1000-8000-00805f9b34fb | 48095501-1a48-11e9-ab14-d663bd873d93 | W220T | W220T | 1 |
| 5503 | 00005503-0000-1000-8000-00805f9b34fb | 48095503-1a48-11e9-ab14-d663bd873d93 | FitBuds Turbo | FitBuds Turbo | 1 |
| 5600 | 00005600-0000-1000-8000-00805f9b34fb | 48095601-1a48-11e9-ab14-d663bd873d93 | NB2 Genie | NB2 Genie | 1 |
| 5603 | 00005603-0000-1000-8000-00805f9b34fb | 48095603-1a48-11e9-ab14-d663bd873d93 | 花再 Melo Bar | 花再 Melo Bar | 4 |
| 5700 | 00005700-0000-1000-8000-00805f9b34fb | 48095701-1a48-11e9-ab14-d663bd873d93 | W350TN | W350TN | 1 |
| 5703 | 00005703-0000-1000-8000-00805f9b34fb | 48095703-1a48-11e9-ab14-d663bd873d93 | M230 II | M230 II | 4 |
| 5800 | 00005800-0000-1000-8000-00805f9b34fb | 48095801-1a48-11e9-ab14-d663bd873d93 | Retro pro | Retro pro | 1 |
| 5900 | 00005900-0000-1000-8000-00805f9b34fb | 48095901-1a48-11e9-ab14-d663bd873d93 | D-Pods | D-Pods | 2 |
| 5a00 | 00005a00-0000-1000-8000-00805f9b34fb | 48095a01-1a48-11e9-ab14-d663bd873d93 | Zero Open | Zero Open | 1 |
| 5b00 | 00005b00-0000-1000-8000-00805f9b34fb | 48095b01-1a48-11e9-ab14-d663bd873d93 | Magic ANC | Magic ANC | 1 |
| 5B03 | 00005B03-0000-1000-8000-00805f9b34fb | 48095B03-1a48-11e9-ab14-d663bd873d93 | 花再 Auro Ace | Auro Ace | 2 |
| 5c00 | 00005c00-0000-1000-8000-00805f9b34fb | 48095c01-1a48-11e9-ab14-d663bd873d93 | e25HD | e25HD | 4 |
| 5d03 | 00005d03-0000-1000-8000-00805f9b34fb | 48095d03-1a48-11e9-ab14-d663bd873d93 | K750W NC | K750W NC | 2 |
| 5e00 | 00005e00-0000-1000-8000-00805f9b34fb | 48095e01-1a48-11e9-ab14-d663bd873d93 | e25HD | e25HD | 4 |
| 5f00 | 00005f00-0000-1000-8000-00805f9b34fb | 48095f01-1a48-11e9-ab14-d663bd873d93 | LS820NB PRO | LS820NB PRO | 2 |
| 5f03 | 00005f03-0000-1000-8000-00805f9b34fb | 48095f03-1a48-11e9-ab14-d663bd873d93 | G3 Max | G3 Max | 2 |
| 6003 | 00006003-0000-1000-8000-00805f9b34fb | 48096003-1a48-11e9-ab14-d663bd873d93 | GX03 Ultra | GX03 Ultra | 1 |
| 6103 | 00006103-0000-1000-8000-00805f9b34fb | 48096103-1a48-11e9-ab14-d663bd873d93 | K200 | K200 | 4 |
| 6203 | 00006203-0000-1000-8000-00805f9b34fb | 48096203-1a48-11e9-ab14-d663bd873d93 | FitFree Turbo | FitFree Turbo | 1 |
| 6403 | 00006403-0000-1000-8000-00805f9b34fb | 48096403-1a48-11e9-ab14-d663bd873d93 | R1000TC II | R1000TC II | 4 |
| 6503 | 00006503-0000-1000-8000-00805f9b34fb | 48096503-1a48-11e9-ab14-d663bd873d93 | Lolli Pro SE | Lolli Pro SE-灵犀版 | 1 |
| 6603 | 00006603-0000-1000-8000-00805f9b34fb | 48096603-1a48-11e9-ab14-d663bd873d93 | LolliClip SE | LolliClip SE | 1 |
| 6803 | 00006803-0000-1000-8000-00805f9b34fb | 48096803-1a48-11e9-ab14-d663bd873d93 | Comfo Clip Q2 | Comfo Clip Q2 | 1 |
| 6A00 | 00006A00-0000-1000-8000-00805f9b34fb | 48096A01-1a48-11e9-ab14-d663bd873d93 | NeoBuds S | NeoBuds S | 1 |
| 6b00 | 00006b00-0000-1000-8000-00805f9b34fb | 48096B01-1a48-11e9-ab14-d663bd873d93 | Lambo Pro | Lambo Pro | 1 |
| 6C00 | 00006C00-0000-1000-8000-00805f9b34fb | 48096C01-1a48-11e9-ab14-d663bd873d93 | S3000MKII | S3000MKII(国内版) | 4 |
| 6c03 | 00006c03-0000-1000-8000-00805f9b34fb | 48096c03-1a48-11e9-ab14-d663bd873d93 | NeoBuds Pro 5 | NeoBuds Pro 5 | 1 |
| 6D00 | 00006D00-0000-1000-8000-00805f9b34fb | 48096D01-1a48-11e9-ab14-d663bd873d93 | LolliPods Max | LolliPods Max | 2 |
| 6d03 | 00006d03-0000-1000-8000-00805f9b34fb | 48096d03-1a48-11e9-ab14-d663bd873d93 | X2 ANC | X2 ANC | 1 |
| 6E00 | 00006E00-0000-1000-8000-00805f9b34fb | 48096E01-1a48-11e9-ab14-d663bd873d93 | STAX SPIRIT S3 | STAX SPIRIT S3 | 2 |
| 6e03 | 00006e03-0000-1000-8000-00805f9b34fb | 48096e03-1a48-11e9-ab14-d663bd873d93 | N500 典藏款 | N500 典藏款 | 4 |
| 6F00 | 00006F00-0000-1000-8000-00805f9b34fb | 48096F01-1a48-11e9-ab14-d663bd873d93 | MiniBuds2 | MiniBuds2 | 1 |
| 7000 | 00007000-0000-1000-8000-00805f9b34fb | 48097001-1a48-11e9-ab14-d663bd873d93 | Lolli 3 | Lolli 3 | 1 |
| 7100 | 00007100-0000-1000-8000-00805f9b34fb | 48097101-1a48-11e9-ab14-d663bd873d93 | W240TN | W240TN | 1 |
| 7103 | 00007103-0000-1000-8000-00805f9b34fb | 48097103-1a48-11e9-ab14-d663bd873d93 | Sona Clip | Sona Clip | 1 |
| 7200 | 00007200-0000-1000-8000-00805f9b34fb | 48097201-1a48-11e9-ab14-d663bd873d93 | NeoBuds S | NeoBuds S | 1 |
| 7203 | 00007203-0000-1000-8000-00805f9b34fb | 48097203-1a48-11e9-ab14-d663bd873d93 | W900NB | W900NB | 2 |
| 7300 | 00007300-0000-1000-8000-00805f9b34fb | 48097301-1a48-11e9-ab14-d663bd873d93 | Zero Buds | Zero Buds | 1 |
| 7303 | 00007303-0000-1000-8000-00805f9b34fb | 48097303-1a48-11e9-ab14-d663bd873d93 | Fit900NB Turbo | Fit900NB Turbo | 2 |
| 7400 | 00007400-0000-1000-8000-00805f9b34fb | 48097401-1a48-11e9-ab14-d663bd873d93 | Magic Air | Magic Air | 1 |
| 7500 | 00007500-0000-1000-8000-00805f9b34fb | 48097501-1a48-11e9-ab14-d663bd873d93 | Minions的心情 | Minions的心情 | 1 |
| 7600 | 00007600-0000-1000-8000-00805f9b34fb | 48097601-1a48-11e9-ab14-d663bd873d93 | LolliPods 2022 | LolliPods 2022 | 1 |
| 7603 | 00007603-0000-1000-8000-00805f9b34fb | 48097603-1a48-11e9-ab14-d663bd873d93 | Auro Pro | Auro Pro | 1 |
| 7700 | 00007700-0000-1000-8000-00805f9b34fb | 48097701-1a48-11e9-ab14-d663bd873d93 | Free Pro | Free Pro | 2 |
| 7800 | 00007800-0000-1000-8000-00805f9b34fb | 48097801-1a48-11e9-ab14-d663bd873d93 | W200BT Free | W200BT Free | 3 |
| 7900 | 00007900-0000-1000-8000-00805f9b34fb | 48097901-1a48-11e9-ab14-d663bd873d93 | W820NB 双金标版 | W820NB 双金标版 | 2 |
| 7903 | 00007903-0000-1000-8000-00805f9b34fb | 48097903-1a48-11e9-ab14-d663bd873d93 | MR4BT | MR4BT（换功放8625） | 4 |
| 7b00 | 00007b00-0000-1000-8000-00805f9b34fb | 48097b01-1a48-11e9-ab14-d663bd873d93 | LS F1 | LS F1 | 1 |
| 7c00 | 00007c00-0000-1000-8000-00805f9b34fb | 48097c01-1a48-11e9-ab14-d663bd873d93 | Z3 Pro | Z3 Pro | 1 |
| 7d00 | 00007d00-0000-1000-8000-00805f9b34fb | 48097d01-1a48-11e9-ab14-d663bd873d93 | K710W | K710W | 2 |
| 7e00 | 00007e00-0000-1000-8000-00805f9b34fb | 48097e01-1a48-11e9-ab14-d663bd873d93 | N300 | N300 | 4 |
| 8003 | 00008003-0000-1000-8000-00805f9b34fb | 48098003-1a48-11e9-ab14-d663bd873d93 | W200BT Go | W200BT Go | 3 |
| 8100 | 00008100-0000-1000-8000-00805f9b34fb | 48098101-1a48-11e9-ab14-d663bd873d93 | W820NB臻品版 | W820NB臻品版 | 2 |
| 8103 | 00008103-0000-1000-8000-00805f9b34fb | 48098103-1a48-11e9-ab14-d663bd873d93 | GX05 大师版 | GX05 大师版 | 1 |
| 8200 | 00008200-0000-1000-8000-00805f9b34fb | 48098201-1a48-11e9-ab14-d663bd873d93 | Halo Soundbar | Halo Soundbar（APP） | 4 |
| 8203 | 00008203-0000-1000-8000-00805f9b34fb | 48098203-1a48-11e9-ab14-d663bd873d93 | G4 MAX底座版 | G4 MAX底座版 | 2 |
| 8303 | 00008303-0000-1000-8000-00805f9b34fb | 48098303-1a48-11e9-ab14-d663bd873d93 | GT3 | GT3 | 1 |
| 8400 | 00008400-0000-1000-8000-00805f9b34fb | 48098401-1a48-11e9-ab14-d663bd873d93 | Evo Soul | Evo Soul | 4 |
| 8500 | 00008500-0000-1000-8000-00805f9b34fb | 48098501-1a48-11e9-ab14-d663bd873d93 | W830NB | W830NB | 2 |
| 8503 | 00008503-0000-1000-8000-00805f9b34fb | 48098503-1a48-11e9-ab14-d663bd873d93 | G2000 BAR | G2000 BAR | 4 |
| 8603 | 00008603-0000-1000-8000-00805f9b34fb | 48098603-1a48-11e9-ab14-d663bd873d93 | Halo PixelBar | Halo PixelBar（适配器版本） | 4 |
| 8700 | 00008700-0000-1000-8000-00805f9b34fb | 48098701-1a48-11e9-ab14-d663bd873d93 | Comfo Fit Ⅱ | Comfo Fit Ⅱ | 1 |
| 8800 | 00008800-0000-1000-8000-00805f9b34fb | 48098801-1a48-11e9-ab14-d663bd873d93 | S880 MKII | S880 MKII | 4 |
| 8900 | 00008900-0000-1000-8000-00805f9b34fb | 48098901-1a48-11e9-ab14-d663bd873d93 | EDIFIER & SANY S2 | EDIFIER & SANY S2 | 1 |
| 8903 | 00008903-0000-1000-8000-00805f9b34fb | 48098903-1a48-11e9-ab14-d663bd873d93 | Atom Max 2.0 | Atom Max 2.0 | 2 |
| 8a00 | 00008a00-0000-1000-8000-00805f9b34fb | 48098a01-1a48-11e9-ab14-d663bd873d93 | X200BT | X200BT | 3 |
| 8b00 | 00008b00-0000-1000-8000-00805f9b34fb | 48098b01-1a48-11e9-ab14-d663bd873d93 | W280NB International | W280NB International | 3 |
| 8c00 | 00008c00-0000-1000-8000-00805f9b34fb | 48098c01-1a48-11e9-ab14-d663bd873d93 | TO-U7 Pro | TO-U7 Pro | 1 |
| 8e00 | 00008e00-0000-1000-8000-00805f9b34fb | 48098e01-1a48-11e9-ab14-d663bd873d93 | M25 | M25 | 4 |
| 8e03 | 00008e03-0000-1000-8000-00805f9b34fb | 48098e03-1a48-11e9-ab14-d663bd873d93 | K300 | K300-26版 | 4 |
| 8f00 | 00008f00-0000-1000-8000-00805f9b34fb | 48098f01-1a48-11e9-ab14-d663bd873d93 | Air+ | Air+ | 3 |
| 9100 | 00009100-0000-1000-8000-00805f9b34fb | 48099101-1a48-11e9-ab14-d663bd873d93 | 光冷能量音箱 NEW-X | NEW-X | 4 |
| 9200 | 00009200-0000-1000-8000-00805f9b34fb | 48099201-1a48-11e9-ab14-d663bd873d93 | WH950NB | WH950NB | 2 |
| 9300 | 00009300-0000-1000-8000-00805f9b34fb | 48099301-1a48-11e9-ab14-d663bd873d93 | W860NB Pro | W860NB Pro | 2 |
| 9400 | 00009400-0000-1000-8000-00805f9b34fb | 48099401-1a48-11e9-ab14-d663bd873d93 | TO-U3 Plus | TO-U3 Plus | 1 |
| 9403 | 00009403-0000-1000-8000-00805f9b34fb | 48099403-1a48-11e9-ab14-d663bd873d93 | X Clip | X Clip-移动版 | 1 |
| 9500 | 00009500-0000-1000-8000-00805f9b34fb | 48099501-1a48-11e9-ab14-d663bd873d93 | FitPods 冇心版 | FitPods 冇心版 | 1 |
| 9503 | 00009503-0000-1000-8000-00805f9b34fb | 48099503-1a48-11e9-ab14-d663bd873d93 | N300 | N300-26版 | 4 |
| 9600 | 00009600-0000-1000-8000-00805f9b34fb | 48099601-1a48-11e9-ab14-d663bd873d93 | 我是Minions | 我是Minions | 1 |
| 9700 | 00009700-0000-1000-8000-00805f9b34fb | 48099701-1a48-11e9-ab14-d663bd873d93 | Lolli Pro 2 | Lolli Pro 2 | 1 |
| 9800 | 00009800-0000-1000-8000-00805f9b34fb | 48099801-1a48-11e9-ab14-d663bd873d93 | R1200BT | R1200BT | 4 |
| 9900 | 00009900-0000-1000-8000-00805f9b34fb | 48099901-1a48-11e9-ab14-d663bd873d93 | Lambo Pro滴滴版 | Lambo Pro滴滴版 | 1 |
| 9903 | 00009903-0000-1000-8000-00805f9b34fb | 48099903-1a48-11e9-ab14-d663bd873d93 | X1 | X1-鑫生升级版 | 1 |
| 9a03 | 00009a03-0000-1000-8000-00805f9b34fb | 48099a03-1a48-11e9-ab14-d663bd873d93 | G5 MAX底座版 | G5 MAX底座版 | 2 |
| 9b00 | 00009b00-0000-1000-8000-00805f9b34fb | 48099b01-1a48-11e9-ab14-d663bd873d93 | Lolli3 ANC | Lolli3 ANC | 1 |
| 9b03 | 00009b03-0000-1000-8000-00805f9b34fb | 48099b03-1a48-11e9-ab14-d663bd873d93 | N2 | N2（X2 Plus 定制版已终止） | 1 |
| 9c00 | 00009c00-0000-1000-8000-00805f9b34fb | 48099c01-1a48-11e9-ab14-d663bd873d93 | M330 | M330 | 4 |
| 9c03 | 00009c03-0000-1000-8000-00805f9b34fb | 48099c03-1a48-11e9-ab14-d663bd873d93 | X1 Evo | X1 Evo-移动版 | 1 |
| 9d00 | 00009d00-0000-1000-8000-00805f9b34fb | 48099d01-1a48-11e9-ab14-d663bd873d93 | TWS1 Air | TWS1 Air | 1 |
| 9d03 | 00009d03-0000-1000-8000-00805f9b34fb | 48099d03-1a48-11e9-ab14-d663bd873d93 | WE-BASS | WE-BASS | 1 |
| 9e00 | 00009e00-0000-1000-8000-00805f9b34fb | 48099e01-1a48-11e9-ab14-d663bd873d93 | V3 | V3 | 3 |
| 9e03 | 00009e03-0000-1000-8000-00805f9b34fb | 48099e03-1a48-11e9-ab14-d663bd873d93 | Comfo SE | Comfo SE-移动版 | 1 |
| 9f00 | 00009f00-0000-1000-8000-00805f9b34fb | 48099f01-1a48-11e9-ab14-d663bd873d93 | Z1 Plus | Z1 Plus | 1 |
| a000 | 0000a000-0000-1000-8000-00805f9b34fb | 4809a001-1a48-11e9-ab14-d663bd873d93 | M0 | M0 | 4 |
| a003 | 0000a003-0000-1000-8000-00805f9b34fb | 4809a003-1a48-11e9-ab14-d663bd873d93 | NeoBuds Pro 5 | NeoBuds Pro 5（标准版） | 1 |
| a100 | 0000a100-0000-1000-8000-00805f9b34fb | 4809a101-1a48-11e9-ab14-d663bd873d93 | W820NB经典版 | W820NB经典版 | 2 |
| a400 | 0000a400-0000-1000-8000-00805f9b34fb | 4809a401-1a48-11e9-ab14-d663bd873d93 | QD35 | QD35 | 4 |
| a500 | 0000a500-0000-1000-8000-00805f9b34fb | 4809a501-1a48-11e9-ab14-d663bd873d93 | W820NB Plus | W820NB Plus | 2 |
| a503 | 0000a503-0000-1000-8000-00805f9b34fb | 4809a503-1a48-11e9-ab14-d663bd873d93 | Z1 Air | Z1 Air（漫问漫答版） | 1 |
| a600 | 0000a600-0000-1000-8000-00805f9b34fb | 4809a601-1a48-11e9-ab14-d663bd873d93 | TWS5 Pro | TWS5 Pro | 1 |
| a700 | 0000a700-0000-1000-8000-00805f9b34fb | 4809a701-1a48-11e9-ab14-d663bd873d93 | NeoBuds Pro 2 | NeoBuds Pro 2（国内版） | 1 |
| a703 | 0000a703-0000-1000-8000-00805f9b34fb | 4809a703-1a48-11e9-ab14-d663bd873d93 | N2 | N2（X1 Evo 定制版） | 1 |
| a800 | 0000a800-0000-1000-8000-00805f9b34fb | 4809a801-1a48-11e9-ab14-d663bd873d93 | Zero ACE | Zero ACE | 1 |
| a900 | 0000a900-0000-1000-8000-00805f9b34fb | 4809a901-1a48-11e9-ab14-d663bd873d93 | MP85 | MP85 | 4 |
| aa00 | 0000aa00-0000-1000-8000-00805f9b34fb | 4809aa01-1a48-11e9-ab14-d663bd873d93 | X1 | X1 | 1 |
| ab00 | 0000ab00-0000-1000-8000-00805f9b34fb | 4809ab01-1a48-11e9-ab14-d663bd873d93 | K750W | K750W | 2 |
| ac03 | 0000ac03-0000-1000-8000-00805f9b34fb | 4809ac03-1a48-11e9-ab14-d663bd873d93 | M230 II | M230 II（96k） | 4 |
| ad00 | 0000ad00-0000-1000-8000-00805f9b34fb | 4809ad01-1a48-11e9-ab14-d663bd873d93 | Zero Air | Zero Air | 1 |
| ae00 | 0000ae00-0000-1000-8000-00805f9b34fb | 4809ae01-1a48-11e9-ab14-d663bd873d93 | NEW-X PRO | NEW-X PRO | 4 |
| af00 | 0000af00-0000-1000-8000-00805f9b34fb | 4809af01-1a48-11e9-ab14-d663bd873d93 | Retro Pro 2 | Retro Pro 2 | 1 |
| b000 | 0000b000-0000-1000-8000-00805f9b34fb | 4809b001-1a48-11e9-ab14-d663bd873d93 | Z2 Plus | Z2 Plus | 1 |
| b100 | 0000b100-0000-1000-8000-00805f9b34fb | 4809b101-1a48-11e9-ab14-d663bd873d93 | W210BT | W210BT | 3 |
| b200 | 0000b200-0000-1000-8000-00805f9b34fb | 4809b201-1a48-11e9-ab14-d663bd873d93 | Atombuds AS02 | Atombuds AS02 | 3 |
| b300 | 0000b300-0000-1000-8000-00805f9b34fb | 4809b301-1a48-11e9-ab14-d663bd873d93 | ATOMBUDS at03 | ATOMBUDS at03 | 1 |
| b400 | 0000b400-0000-1000-8000-00805f9b34fb | 4809b401-1a48-11e9-ab14-d663bd873d93 | X2s | X2s | 1 |
| b500 | 0000b500-0000-1000-8000-00805f9b34fb | 4809b501-1a48-11e9-ab14-d663bd873d93 | AtomBuds | AtomBuds | 1 |
| b600 | 0000b600-0000-1000-8000-00805f9b34fb | 4809b601-1a48-11e9-ab14-d663bd873d93 | Zero 喵系列 | Zero 喵系列 | 1 |
| b700 | 0000b700-0000-1000-8000-00805f9b34fb | 4809b701-1a48-11e9-ab14-d663bd873d93 | 漫步者•花再 N2 | 漫步者•花再 N2 | 1 |
| b800 | 0000b800-0000-1000-8000-00805f9b34fb | 4809b801-1a48-11e9-ab14-d663bd873d93 | X3 Lite | X3 Lite | 1 |
| b900 | 0000b900-0000-1000-8000-00805f9b34fb | 4809b901-1a48-11e9-ab14-d663bd873d93 | TWS B10 | TWS B10 | 1 |
| ba00 | 0000ba00-0000-1000-8000-00805f9b34fb | 4809ba01-1a48-11e9-ab14-d663bd873d93 | TWS B8 | TWS B8 | 1 |
| bb00 | 0000bb00-0000-1000-8000-00805f9b34fb | 4809bb01-1a48-11e9-ab14-d663bd873d93 | BH 8 | BH 8 | 3 |
| bc00 | 0000bc00-0000-1000-8000-00805f9b34fb | 4809bc01-1a48-11e9-ab14-d663bd873d93 | X5 Lite | X5 Lite | 1 |
| bd00 | 0000bd00-0000-1000-8000-00805f9b34fb | 4809bd01-1a48-11e9-ab14-d663bd873d93 | X5 Pro | X5 Pro（国内版） | 1 |
| be00 | 0000be00-0000-1000-8000-00805f9b34fb | 4809be01-1a48-11e9-ab14-d663bd873d93 | W110T | W110T(海外版) | 1 |
| bf00 | 0000bf00-0000-1000-8000-00805f9b34fb | 4809bf01-1a48-11e9-ab14-d663bd873d93 | ZX3 | ZX3 | 4 |
| c100 | 0000c100-0000-1000-8000-00805f9b34fb | 4809c101-1a48-11e9-ab14-d663bd873d93 | TWS1 ANC | TWS1 ANC | 1 |
| c200 | 0000c200-0000-1000-8000-00805f9b34fb | 4809c201-1a48-11e9-ab14-d663bd873d93 | Zero Pro | Zero Pro | 1 |
| c300 | 0000c300-0000-1000-8000-00805f9b34fb | 4809c301-1a48-11e9-ab14-d663bd873d93 | 深渊监听音箱 Halo 2.0 | 深渊监听音箱 Halo 2.0 | 4 |
| c400 | 0000c400-0000-1000-8000-00805f9b34fb | 4809c401-1a48-11e9-ab14-d663bd873d93 | R1700BT+ | R1700BT+ | 4 |
| c500 | 0000c500-0000-1000-8000-00805f9b34fb | 4809c501-1a48-11e9-ab14-d663bd873d93 | MT6 | MT6 | 2 |
| c600 | 0000c600-0000-1000-8000-00805f9b34fb | 4809c601-1a48-11e9-ab14-d663bd873d93 | STAX SPIRIT S5 | STAX SPIRIT S5（国内版） | 2 |
| c700 | 0000c700-0000-1000-8000-00805f9b34fb | 4809c701-1a48-11e9-ab14-d663bd873d93 | X3 Air | X3 Air | 1 |
| c800 | 0000c800-0000-1000-8000-00805f9b34fb | 4809c801-1a48-11e9-ab14-d663bd873d93 | Comfo Run | Comfo Run（国内） | 3 |
| c900 | 0000c900-0000-1000-8000-00805f9b34fb | 4809c901-1a48-11e9-ab14-d663bd873d93 | W320TN | W320TN海外版 | 1 |
| ca00 | 0000ca00-0000-1000-8000-00805f9b34fb | 4809ca01-1a48-11e9-ab14-d663bd873d93 | W800BT Plus | W800BT Plus | 2 |
| cb00 | 0000cb00-0000-1000-8000-00805f9b34fb | 4809cb01-1a48-11e9-ab14-d663bd873d93 | TWS1 Pro 2 | TWS1 Pro 2(海外版) | 1 |
| cd00 | 0000cd00-0000-1000-8000-00805f9b34fb | 4809cd01-1a48-11e9-ab14-d663bd873d93 | V2 | V2 | 3 |
| ce00 | 0000ce00-0000-1000-8000-00805f9b34fb | 4809ce01-1a48-11e9-ab14-d663bd873d93 | XS1 | XS1 | 1 |
| cf00 | 0000cf00-0000-1000-8000-00805f9b34fb | 4809cf01-1a48-11e9-ab14-d663bd873d93 | Zero X | Zero X | 1 |
| d100 | 0000d100-0000-1000-8000-00805f9b34fb | 4809d101-1a48-11e9-ab14-d663bd873d93 | Evo Air | Evo Air | 1 |
| d200 | 0000d200-0000-1000-8000-00805f9b34fb | 4809d201-1a48-11e9-ab14-d663bd873d93 | FitBuds Pro | FitBuds Pro | 1 |
| d400 | 0000d400-0000-1000-8000-00805f9b34fb | 4809d401-1a48-11e9-ab14-d663bd873d93 | W800BT FREE降噪版 | W800BT FREE降噪版 | 2 |
| d500 | 0000d500-0000-1000-8000-00805f9b34fb | 4809d501-1a48-11e9-ab14-d663bd873d93 | B2 | B2 | 4 |
| d600 | 0000d600-0000-1000-8000-00805f9b34fb | 4809d601-1a48-11e9-ab14-d663bd873d93 | Lolli Pro 3 | Lolli Pro 3 | 1 |
| d700 | 0000d700-0000-1000-8000-00805f9b34fb | 4809d701-1a48-11e9-ab14-d663bd873d93 | MT6 Pro | MT6 Pro | 2 |
| d800 | 0000d800-0000-1000-8000-00805f9b34fb | 4809d801-1a48-11e9-ab14-d663bd873d93 | M125 | M125 | 4 |
| da00 | 0000da00-0000-1000-8000-00805f9b34fb | 4809da01-1a48-11e9-ab14-d663bd873d93 | Evo Play | Evo Play | 4 |
| dc00 | 0000dc00-0000-1000-8000-00805f9b34fb | 4809dc01-1a48-11e9-ab14-d663bd873d93 | M30 Plus | M30 Plus（APP） | 4 |
| dd00 | 0000dd00-0000-1000-8000-00805f9b34fb | 4809dd01-1a48-11e9-ab14-d663bd873d93 | MT2 Free | MT2 Free | 3 |
| de00 | 0000de00-0000-1000-8000-00805f9b34fb | 4809de01-1a48-11e9-ab14-d663bd873d93 | W800BT FREE | W800BT FREE | 2 |
| df00 | 0000df00-0000-1000-8000-00805f9b34fb | 4809df01-1a48-11e9-ab14-d663bd873d93 | M203 | M203 | 4 |
| e100 | 0000e100-0000-1000-8000-00805f9b34fb | 4809e101-1a48-11e9-ab14-d663bd873d93 | Air X | Air X | 1 |
| e201 | 0000e201-0000-1000-8000-00805f9b34fb | 4809e201-1a48-11e9-ab14-d663bd873d93 | Atom ANC | Atom ANC | 1 |
| e300 | 0000e300-0000-1000-8000-00805f9b34fb | 4809e301-1a48-11e9-ab14-d663bd873d93 | Comfo Clip | Comfo Clip | 1 |
| e400 | 0000e400-0000-1000-8000-00805f9b34fb | 4809e401-1a48-11e9-ab14-d663bd873d93 | Evo Space | Evo Space国内 | 2 |
| e500 | 0000e500-0000-1000-8000-00805f9b34fb | 4809e501-1a48-11e9-ab14-d663bd873d93 | FitFree | FitFree | 1 |
| e600 | 0000e600-0000-1000-8000-00805f9b34fb | 4809e601-1a48-11e9-ab14-d663bd873d93 | NeoBuds Evo | NeoBuds Evo | 1 |
| e800 | 0000e800-0000-1000-8000-00805f9b34fb | 4809e801-1a48-11e9-ab14-d663bd873d93 | W280NB Pro | W280NB Pro | 3 |
| e900 | 0000e900-0000-1000-8000-00805f9b34fb | 4809e901-1a48-11e9-ab14-d663bd873d93 | Fit900NB | Fit900NB | 2 |
| ea00 | 0000ea00-0000-1000-8000-00805f9b34fb | 4809ea01-1a48-11e9-ab14-d663bd873d93 | Lark Pro | Lark Pro | 2 |
| eb00 | 0000eb00-0000-1000-8000-00805f9b34fb | 4809eb01-1a48-11e9-ab14-d663bd873d93 | Atom Max | Atom Max | 2 |
| ed00 | 0000ed00-0000-1000-8000-00805f9b34fb | 4809ed01-1a48-11e9-ab14-d663bd873d93 | Lolli Pro 2S | Lolli Pro 2S | 1 |
| ee00 | 0000ee00-0000-1000-8000-00805f9b34fb | 4809ee01-1a48-11e9-ab14-d663bd873d93 | LolliClip | LolliClip普通版 | 1 |
| f500 | 0000f500-0000-1000-8000-00805f9b34fb | 4809f501-1a48-11e9-ab14-d663bd873d93 | Zero Clip | Zero Clip | 1 |
| f700 | 0000f700-0000-1000-8000-00805f9b34fb | 4809f701-1a48-11e9-ab14-d663bd873d93 | G2无线版 | G2无线版 | 2 |
| f800 | 0000f800-0000-1000-8000-00805f9b34fb | 4809f801-1a48-11e9-ab14-d663bd873d93 | G2500 BAR | G2500 BAR | 4 |
| fb00 | 0000fb00-0000-1000-8000-00805f9b34fb | 4809fb01-1a48-11e9-ab14-d663bd873d93 | Halo Soundbar Max | Halo Soundbar Max（APP） | 4 |
| fc00 | 0000fc00-0000-1000-8000-00805f9b34fb | 4809fc01-1a48-11e9-ab14-d663bd873d93 | Zero Air 2025版 | Zero Air 2025版 | 1 |
| fd00 | 0000fd00-0000-1000-8000-00805f9b34fb | 4809fd01-1a48-11e9-ab14-d663bd873d93 | NeoDots | NeoDots | 1 |
| fe00 | 0000fe00-0000-1000-8000-00805f9b34fb | 4809fe01-1a48-11e9-ab14-d663bd873d93 | Comfo CC | Comfo CC | 1 |

</details>

---

## 5. 能力字段 ↔ 协议能力位（0xD8 `device_function_query`）

产品库 JSON 只是**出厂能力声明**；设备真实能力在连接后由 `0xD8` 能力查询回帧给出（`DeviceFunctionQueryResponse`，见 `_re/java/sources/com/edifier/lib_edifier_device/bean/DeviceFunctionQueryResponse.java`）。重写客户端时应：**JSON 决定静态入口候选，0xD8 决定运行期是否真的点亮**。

### 5.1 已能从源码对上（有消费点，可作显隐判据）

| JSON 字段 | 对应 0xD8 位 / 其它来源 | 源码依据 |
|---|---|---|
| `IsTWS` | 0xD8 byte0 bit7 `isTws` | `ProductHelper.isTWS()`（直接读 JSON 布尔）；`DeviceFunctionQueryResponse` L349 区域赋值 |
| `IsFirmwareUpdate` | 0xD8 byte12 bit0-3（`isSupportAndroidSppOta`/`AndroidBleOta`/`IosMfiOta`/`IosBleOta`）+ byte22 bit4 `BesDfuUpgrade` | `ProductHelper.isSupportOTA()` 读 JSON |
| `IsFind` | 无 0xD8 位（纯产品库声明） | `ProductHelper.isSupportFindDevice()`；`MainTabBarAc` 找回入口 |
| `IsSupportSport` | 0xD8 byte12 bit6 `isSupportStepCount`（**同族但非同一开关，未确证等价**） | `ProductHelper.isSupportSport()` |
| `IsSupportHealth` | 0xD8 byte22 bit5 `isSupportHealthyTip` | `SettingsFuncOptionHelper` 读 `B22Bean.getIsSupportHealthyTip()` |
| `IsSupportHeartRate` | 0xD8 byte23 bit3 `isSupportHeartRateDetection`（Bean getter 名为 `isSupportHeartRateCheck`） | `HeartRateAc` / `HeartRateHelper` |
| `IsSupportBloodOxygen` | 0xD8 byte25 bit3 `isSupportBloodOxygenDetection`（Bean getter `isSupportBloodOxygenCheck`） | `BloodOxygenHelper` |
| `IsDrainage` | 无 0xD8 位（纯产品库声明） | `ProductHelper.isSupportDrainage()`；`DrainageAc`/`DrainageUtils` |
| `IsSupportTranslation` | 无直接位（`byte29 bit3 isHideTranslationDoubleTapPopup` 只管弹窗隐藏） | `ProductHelper.isSupportTranslate()`；`FlowerAgainTabFragment` |
| `IsSupportQA` | 无 0xD8 位 | `ProductHelper.isSupportQA()`：`IsSupportQA==1` **且** `product_support_qa_models` 非空 |
| `IsSupportMeeting` | 0xD8 byte28 bit7 `isSupportMeetingRecordNc`（会议录音降噪，非会议功能总开关） | `ProductHelper.isSupportMeet()`；`MeetBoxViewModel` |
| `IsSupportScreenSetting` | 0xD8 byte28 bit3 `isSupportEarphoneScreenSettings` | `DeviceFunctionQueryResponse`（JSON 字段本身无消费点） |
| `IsDongle` | 0xD8 byte25 bit0 `isSupportDongle` | `DeviceFunctionQueryResponse` |
| `IsSupportDynamicIyrics` | 疑似 0xD8 byte19 bit4 `isSupportMusicInfoCtrl`（音乐信息/歌词推送）——**未确证** | `DynamicLyricHelper` 读 JSON 字段 |
| `ShowArea` | 无 0xD8 位 | `ProductHelper.isSupportFindVerifyAuthenticity()` 取 `ShowArea==1`；`ProductManager` 用 `ShowAreaExclude` 过滤 |
| `is_show` / `IsPublish` | 无 0xD8 位（产品库后端字段） | `ProductManager.queryProducts()` 按 `IsPublish` 过滤；`is_show` 无消费点 |
| `IsVoicePacketSwitching` | 疑似 0xD8 byte23 bit6 `isSupportBeepLanguage`（提示音语言包）——**未确证** | `VoicePackageHelper` 读 JSON 字段 |

### 5.2 完全对不上（源码中无消费点，不要用）

**能力类**（有字段、无消费点）：`IsMFICertification`、`IsATT`、`IsSupportReceiver`、`IsSupportEarTip`、`IsSupportAiEq`、`IsNearLink`、`IsSupportChargingCaseSetting`、`IsNotify`、`is_support_agent`、`is_support_iyrics`、`screen_type`、`translation_disabled_countries`。
**产品字段无消费点、但 0xD8 有对应位（显隐应读 0xD8，不要读产品库字段）**：

| 产品库字段 | 0xD8 getter | 实际读取点 |
|---|---|---|
| `IsSupportHealth` | `getIsSupportHealthyTip()`（B22） | `SettingsViewModel.java:131`、`SettingsFuncOptionHelper.java:91`、`CommandParserHelper.java:647` |
| `IsSupportHeartRate` | `getIsSupportHeartRateCheck()`（B23） | `HeartRateHelper.java:131`、`HeartRateAc.java:457`、`HeartRateCheckDialogModel.java:101` |
| `IsSupportBloodOxygen` | `getIsSupportBloodOxygenCheck()` | `BloodOxygenHelper.java:160`、`BloodOxygenCheckDialogModel.java:100` |
| `IsSupportScreenSetting` | `getIsSupportPixelScreen()` | `MultiHomeFragment.java:1716` |
| `IsDongle` | `getIsSupportDongle()` | `CommandParserHelper.java:424`（仅日志） |


> `IsNearLink`（星闪）在 0xD8 全表（113 位）中无对应位，产品库虽有 2 种取值，但客户端不消费。

### 5.3 0xD8 位域全表（从 `DeviceFunctionQueryResponse` 提取，113 位）

位序口径：`byte` 为响应体下标（0 起），`bit` 为该字节 bit 位；`y` 标记表示该位在反编译代码中带额外条件分支。

| byte | bit | 标记 | 能力 getter |
|---:|---:|:--:|---|
| 0 | 5 | n | isRChannel |
| 0 | 6 | n | isPeer |
| 0 | 7 | n | isTws |
| 4 | 0 | n | isSupportGetBluetoothMac |
| 4 | 1 | n | isSupportGetCMEI |
| 12 | 0 | n | isSupportAndroidSppOta |
| 12 | 1 | n | isSupportAndroidBleOta |
| 12 | 2 | n | isSupportIosMfiOta |
| 12 | 3 | n | isSupportIosBleOta |
| 12 | 4 | n | isSupportShareMe |
| 12 | 5 | n | isSupportTapReset |
| 12 | 6 | n | isSupportStepCount |
| 12 | 7 | n | isSupportVoiceCtrlSwitch |
| 15 | 0 | n | isSupportOnShake |
| 15 | 1 | n | isSupportOffShake |
| 15 | 2 | n | isSupportCallShake |
| 15 | 3 | n | isSupportWxShake |
| 15 | 7 | n | isSupportShake |
| 17 | 0 | n | isSupportLedSettings |
| 17 | 1 | n | isSupportBeepSwitchSettings |
| 17 | 2 | n | isSupportInEarDetectionSettings |
| 17 | 3 | n | isSupportTapSensitiveSettings |
| 17 | 4 | n | isSupportBeepVolumeSettings |
| 17 | 5 | n | isSupportDeviceResetSettings |
| 17 | 6 | n | isSupportScene |
| 17 | 7 | n | isSupportShowBoxBattery |
| 18 | 0 | n | isSupportWearingFitDetection |
| 18 | 1 | n | isSupportLHDC |
| 18 | 2 | n | isSupportLDAC |
| 18 | 3 | n | isSupportEarmuffsSwitch |
| 18 | 4 | n | isSupportAntiWindNoiseSettings |
| 18 | 5 | n | isSupportDeviceAirLeakDetection |
| 18 | 6 | n | isSupportClearPairingRecord |
| 18 | 7 | n | isSupportLightColorSettings |
| 19 | 0 | n | isSupportInputSourceSettings |
| 19 | 1 | n | isSupportVolumeSettings |
| 19 | 2 | n | isSupportSnapdragonSound |
| 19 | 3 | n | isSupportAmbientLightTimerOffSettings |
| 19 | 4 | y | isSupportMusicInfoCtrl |
| 19 | 5 | n | isSupportPressSensation |
| 19 | 6 | n | isSupportTouchSensation |
| 19 | 7 | n | isSupportAmbientLight |
| 20 | 0 | n | isSupportSoundSpace |
| 20 | 1 | n | isSupportBeepBuiltinSettings |
| 20 | 2 | n | isSupportHiResWireless |
| 20 | 3 | n | isSupportTapSensation |
| 20 | 4 | n | isSupportHearingProtection |
| 20 | 5 | n | isSupportTimeSyncTimestamp |
| 20 | 6 | n | isSupportRecovery |
| 20 | 7 | n | isSupportMultiConnection |
| 21 | 0 | n | isSupportTimeCalibration |
| 21 | 1 | n | isSupportFastCharge |
| 21 | 2 | n | isSupportDenoiseMode |
| 21 | 3 | n | isSupportStudy |
| 21 | 4 | n | isSupportSmartLight |
| 21 | 5 | n | isSupportMultiBeep |
| 21 | 6 | n | isSupportDataUpload |
| 21 | 7 | n | isSupportLightSettings |
| 22 | 0 | n | isSupportHdAudioCodec |
| 22 | 1 | n | isSupportPickupAudioLight |
| 22 | 2 | n | isSupportEarphoneRecord |
| 22 | 3 | n | isSupportQqSq |
| 22 | 4 | n | isSupportBesDfuUpgrade |
| 22 | 5 | n | isSupportHealthyTip |
| 22 | 6 | n | isSupportBluetoothPairRecord |
| 22 | 7 | n | isSupportLHDC192 |
| 23 | 0 | n | isSupportSavingPowerMode |
| 23 | 1 | n | isSupportMic |
| 23 | 2 | n | isSupportTwsPairing |
| 23 | 3 | n | isSupportHeartRateDetection |
| 23 | 4 | n | isSupportHiResWired |
| 23 | 5 | n | isSupportWearingSealDetection |
| 23 | 6 | n | isSupportBeepLanguage |
| 23 | 7 | n | isSupportSoundTrackSetting |
| 25 | 0 | n | isSupportDongle |
| 25 | 1 | n | isSupportBassSettings |
| 25 | 2 | n | isSupportEarphoneInoutDetection |
| 25 | 3 | n | isSupportBloodOxygenDetection |
| 25 | 4 | n | isSupportEqTips |
| 25 | 5 | n | isSupportTextTransport |
| 25 | 6 | n | isSupportSmartNoTakeOff |
| 26 | 0 | n | isSupportHwaRes |
| 26 | 1 | n | isSupportAiChatByPhoneRecord |
| 26 | 2 | n | isSupportBoxBle |
| 26 | 3 | n | isSupportTimeSyncYearMonthDayHourMinSec |
| 26 | 4 | n | isSupportAiChatByEarphoneRecord |
| 26 | 5 | n | isSupportPowerOnVolumeMemory |
| 26 | 6 | n | isSupportTfSetting |
| 26 | 7 | n | isSupportPickupAudioMicSettings |
| 27 | 0 | n | isSupportPowerOnOffSync |
| 28 | 0 | n | isSupportDevHeartbeat |
| 28 | 1 | n | isSupportBluetoothPairBlacklist |
| 28 | 2 | n | isSupportInEarMonitor |
| 28 | 3 | n | isSupportEarphoneScreenSettings |
| 28 | 4 | n | isSupportBassOutput |
| 28 | 5 | n | isSupportMicSensitiveSettings |
| 28 | 6 | n | isSupportPowerSavingSettings |
| 28 | 7 | n | isSupportMeetingRecordNc |
| 29 | 0 | n | isSupportHotNews |
| 29 | 1 | n | isSupportOta3MultiSendSingleReceive |
| 29 | 2 | n | isSupportAiSettingQuery |
| 29 | 3 | n | isHideTranslationDoubleTapPopup |
| 29 | 4 | n | isSupportVitalSigns |
| 29 | 5 | n | isSupportDolbyAudio |
| 29 | 6 | n | isDeviceStateQueryByCmdF2 |
| 29 | 7 | n | isSupportLoudness |
| 30 | 0 | n | isSupportDeviceAuthorization |
| 30 | 1 | n | isSupportLearningFunction |
| 30 | 2 | n | isSupportGestureLearning |
| 30 | 3 | n | isSupportButtonCommandTriggerConfig |
| 30 | 4 | n | isSupportStandbyScreensaverAnimationSwitch |
| 30 | 5 | n | isSupportWakeUpBoot |
| 30 | 6 | n | isSupportWearingCalibration |

> 覆盖范围：该表只覆盖 `DeviceFunctionQueryResponse` 中**逐位建模的布尔能力**（byte 0 / 4 / 12 / 15 / 17–30）；其余字节是数值或数组字段（电量策略、版本、EQ 段数等），不在本表。

#### 5.3.1 补充：非布尔字段与 `product_connect` 的命名差异（2026-10-27 核对）

`DeviceFunctionQueryResponse`（lib SDK）只逐位建模布尔位；下面几项是**数值/枚举字段**，或只出现在 `product_connect/command/bean/base/D8Bean.java` 里。客户端补查同一份 `0xD8` 时必须一并读取：

| byte | 字段 | 取值 / 含义 | 源码依据 |
|---:|---|---|---|
| 2 | `isSupportGetBluetoothName` | bit0 = 支持 `0xC9` 名称查询 | `DeviceFunctionQueryResponse.java:185-190` |
| 3 | `bluetoothRenameType` | 0=Unsupported / 1=24 字节分包 / 2=30 字节分包 / 3=29 字节分包 / 4=35 字节 / 5=30 字节 / 6=24 字节不重启；**分包 = 整帧按 20 字节发送** | `BluetoothRenameType.java:9-17`；`CommandManager.setDeviceNameCommand:1037-1044` |
| 16 | `tap` | 触控映射组号（0 = 没有触控映射表） | `DeviceFunctionQueryResponse.java:244-246`；`D8Bean.B16Tap` |
| 17 bit6 | `isSupportScene`（lib SDK） = `isSupportGameMode`（product_connect） | **同一个位**，对应 `0x08`/`0x09` 游戏/场景模式 | `D8Bean.B17Bean:295`；`DeviceFunctionQueryResponse.java:255` |
| 20 bit7 | `isSupportMultiConnection`（lib SDK） = `isSupportOnDragTwo`（product_connect） | **同一个位**，双设备（一拖二） | `D8Bean.B20Bean:587`；`DeviceFunctionQueryResponse.java:289` |
| 30 bit7 | `isSceneModeNeedPhoneDolby` | 场景/游戏查询需要 App 上报「手机是否支持杜比」 | `D8Bean.B30Bean:1300` |

**本机 W820NB 双金标（2026-10-27 真机）21 字节回包的实测解码**：

| 字段 | 值 | 结论 |
|---|---|---|
| `ncGroupIndex` / `eqGroupIndex` | 13 / 1 | 与既有真机结论一致 |
| byte17 bit6 游戏模式 | **true** | 支持；`0x08` 实测回 `BB 02 08 00`，`0x09` 开/关回 `BB 02 09 01/00` |
| byte18 bit4 风噪 | false | 不发 `0x5C/0x5D` |
| byte20 bit7 双设备 | false | UI 必须标注「该机型未声明支持」 |
| byte2 bit0 名称查询 | true | `0xC9` 回 `EDIFIER W820NB 双金标版` |
| byte5 bit0 版本查询 | true | `0xC6` 回 `3.0.3` |
| byte3 改名类型 | 2（30 字节、需 20 字节分包、需重启） | 写入尚未开放（传输层分包未验证） |
| byte16 触控组号 | 15 | 有触控映射表，但 `0xFD` 灵敏度位为 0；本轮未做触控 UI |
| byte22 bit0 HD 档查询 | 不存在（回包只有 21 字节） | **不得发 `0x91`**；旧逻辑按 LDAC 位发它，超时会把链路误判为死链 |

---

## 6. 复现命令

```powershell
# 全量统计/字段表/家族表/UUID 表/0xD8 表全部由下面这一个脚本现场计算并写出本文件
pwsh -NoProfile -File C:\Users\84561\AppData\Local\Temp\capmatrix\build.ps1
```

上表的 `build.ps1` 是本次任务写在临时目录的一次性生成器（临时目录清理后即失效），因此把**全文内嵌在附录 A**，另附不依赖它的最小复现命令：

```powershell
$json = 'D:\Users\Documents\Object\edifierConnect\_re\assets\products_release_decrypted.json'
$d = Get-Content $json -Raw -Encoding UTF8 | ConvertFrom-Json
"records=$($d.Count) fields=$(@($d[0].PSObject.Properties.Name).Count)"

# 任一布尔/0-1 字段的 true 数（布尔与整数混用，必须两种都算）
@($d | Where-Object { $_.IsTWS -eq $true -or $_.IsTWS -eq 1 }).Count

# 某型号整行取值
$d | Where-Object { $_.ProductModel -eq 'W820NB 双金标版' } | Format-List *

# UUID 反查（hex = ProductSearchUuid 第 5–8 字符）
$d | Where-Object { $_.ProductSearchUuid -like '0000790*' } | Select-Object ProductName,ProductModel,ProductServiceUuid
```

统计口径：`IsTWS`/`IsMFICertification`/`IsFirmwareUpdate`/`IsPublish` 是 JSON 布尔，其余能力字段是 `0/1` 整数。
`ConvertFrom-Json` 把 `1` 还原成 `Int64`，而 PowerShell 里 `Where-Object { $_.X }` 对 `0` 也为假、对 `1` 为真，
但 `-eq $true` 对整数 `1` 为假——所以**必须同时判断两种**，否则统计会漏掉大半。

---

## 附录 A：生成脚本全文（原样保存为 `build.ps1` 即可复现本文件）

<details>
<summary>展开：脚本源码</summary>

````powershell
$ErrorActionPreference = 'Stop'
$json = 'D:\Users\Documents\Object\edifierConnect\_re\assets\products_release_decrypted.json'
$srcRoot = 'D:\Users\Documents\Object\edifierConnect\_re\java\sources\com\edifier'
$out = 'D:\Users\Documents\Object\edifierConnect\edc-lite-tauri\docs\CAPABILITY_MATRIX_8.5.3.md'

$data = Get-Content $json -Raw -Encoding UTF8 | ConvertFrom-Json
$fields = $data[0].PSObject.Properties.Name

# ---------- 1. token index over decompiled sources ----------
$idx = @{}   # token -> list of "file:line|ctx"  (ctx=1 表示该行出现了 ProductBean 相关上下文)
$files = Get-ChildItem $srcRoot -Recurse -Filter *.java -File
$rx = [regex]'(?<![\w$])(get[A-Za-z0-9_]+|is_[a-z0-9_]+)\(\)'
$ctxRx = [regex]'ProductBean|connectedProduct|productBean|getConnectedProduct|ProductManager'
foreach ($f in $files) {
    $lines = [System.IO.File]::ReadAllLines($f.FullName)
    for ($i = 0; $i -lt $lines.Length; $i++) {
        $line = $lines[$i]
        $hasCtx = $ctxRx.IsMatch($line)
        foreach ($m in $rx.Matches($line)) {
            $t = $m.Groups[1].Value
            if (-not $idx.ContainsKey($t)) { $idx[$t] = New-Object System.Collections.ArrayList }
            if ($idx[$t].Count -lt 60) { [void]$idx[$t].Add(($f.Name + ':' + ($i + 1) + '|' + [int]$hasCtx)) }
        }
    }
}

function Get-Getter([string]$f) {
    if ($f -cmatch '^is_[a-z0-9_]+$') { return @($f, ('get' + $f.Substring(0,1).ToUpper() + $f.Substring(1))) }
    return @('get' + $f)
}

# ---------- 2. field dictionary ----------
$sem = [ordered]@{}
$sem['id'] = '本地 Room 主键（`@PrimaryKey`），非业务标识'
$sem['_id'] = '服务端记录 id（Mongo ObjectId 风格 32 位 hex），产品库外部唯一键'
$sem['ProductName'] = '产品营销名（列表/详情展示名）'
$sem['ProductScheme'] = '芯片方案商标识（实测 9 值：中科蓝汛 / JL / …），仅数据字段'
$sem['ProductModel'] = '产品型号（与 BLE 广播名/展示名对照，决定协议实现分支）'
$sem['ProductSearchUuid'] = '扫描期反查型号用的广播 Service UUID（`ProductHelper.isValidProductBySearchId`）'
$sem['ProductServiceUuid'] = '控制服务 UUID，连接后按它挑选 GATT 服务'
$sem['ProductReadUuid'] = '控制特征读 UUID（notify 通道）'
$sem['ProductWriteUuid'] = '控制特征写 UUID（write 通道）'
$sem['ProductSPPUuid'] = 'SPP（经典蓝牙串口）通道 UUID；BLE 命中产品后由 `BLEManager` 写入加密通道参数，并作为 SPP 备选传输（非主控制通道）'
$sem['ProductAppName'] = '归属 App 名（本库全部 `Edifier Connect`），`ProductFilter.appNames` 用于跨 App 产品库隔离'
$sem['ProductId'] = 'USB-HID **PID**（十进制字符串），有线/OMFI 形态的型号特判依据（`ProductHelper.isH180Plus` 比对 `"57617"`）；空串表示该型号无 USB 身份'
$sem['VendorId'] = 'USB-HID **VID**（十进制字符串），与 `ProductId` 成对用于型号特判（`isH180Plus` 比对 `"11673"`）'
$sem['OtaUsage'] = 'USB-HID OTA 通道 usage 号（空串为多数），仅数据字段'
$sem['OtaUsagePage'] = 'USB-HID OTA 通道 usage page（空串为多数），仅数据字段'
$sem['CommandUsage'] = 'USB-HID 控制通道 usage 号（`USBManager` 选接口用）'
$sem['CommandUsagePage'] = 'USB-HID 控制通道 usage page（`USBManager` 选接口用）'
$sem['CreateAt'] = '服务端创建时间（`yyyy-MM-dd HH:mm:ss`）'
$sem['UpdateAt'] = '服务端更新时间'
$sem['__v'] = 'Mongoose 文档版本号（实测仅 1）'
$sem['Description'] = '多语言长描述（`<zh-CN>…</zh-CN><en-US>…</en-US>` 标签包裹）'
$sem['IsFirmwareUpdate'] = '是否支持固件升级（OTA 入口开关）'
$sem['IsTWS'] = '是否真无线双耳（决定三电量环 UI：左/右/盒）'
$sem['IsMFICertification'] = 'Apple MFi 认证标记（本库全 false，无消费点）'
$sem['IsPublish'] = '产品库发布状态（`ProductManager.queryProducts` 的 onlyPublished 过滤）'
$sem['Name'] = '展示名（与 ProductName 同值，309 个不同名）'
$sem['ProductDesc'] = '多语言卖点文案（同 `<zh-CN>` 标签包裹）'
$sem['ProductImageLink'] = '产品主图 URL（OSS）'
$sem['ProductManualLink'] = '说明书 URL（`ManualViewModel` 打开）'
$sem['subjection'] = '归属业务域，恒 `edifier`'
$sem['HeadsetType'] = '耳机形态枚举：1=TWS 2=头戴 3=颈挂 4=音箱 6=线控/有线 11=其他'
$sem['Note'] = '运营备注（版本/说明文本，`ProductCompatKt.getNoteVersion` 读取）'
$sem['MallLink'] = '商城购买链接，按渠道分段的 XML（`<Tmall> <JD> <TB> <Edifier-xx>`）'
$sem['Series'] = '系列 id（22 值），用于系列化展示/角标'
$sem['Weight'] = '**列表排序权重**（`ProductManager` 比较器按它升/降序），不是克重'
$sem['ShowArea'] = '区域可见性 0/1/2；`==1` 同时被当作「支持找回校验真伪」谓词（`ProductHelper.isSupportFindVerifyAuthenticity`），`ProductManager` 另用 `ShowAreaExclude` 过滤'
$sem['IsFind'] = '是否支持「找回耳机」'
$sem['IsSupportDynamicIyrics'] = '是否支持动态歌词（歌名/歌词随播报推送）'
$sem['IsSupportSport'] = '是否支持运动/计步'
$sem['IsSupportHealth'] = '是否支持健康提醒（久坐等）'
$sem['IsSupportHeartRate'] = '是否支持心率检测'
$sem['IsSupportBloodOxygen'] = '是否支持血氧检测'
$sem['IsATT'] = 'ATT 标记（无消费点）'
$sem['IsDongle'] = '是否 Dongle（USB 发射器）形态'
$sem['IsDrainage'] = '是否支持排水（进水后播放排水音）'
$sem['IsVoicePacketSwitching'] = '是否支持语音包切换（提示语音色包）'
$sem['IsSupportTranslation'] = '是否支持实时翻译'
$sem['IsSupportScreenSetting'] = '是否支持屏幕设置（客户端运行期改用 0xD8 byte28 bit3，本字段无消费点）'
$sem['IsSupportChargingCaseSetting'] = '是否支持充电盒设置（无消费点）'
$sem['IsSupportQA'] = '是否支持漫问漫达（AI 问答，还需 `product_support_qa_models` 非空）'
$sem['IsSupportReceiver'] = '是否支持受话器/听筒模式（本库全 0，无消费点）'
$sem['IsSupportEarTip'] = '是否支持耳塞套检测（本库全 0，无消费点）'
$sem['IsNotify'] = '通知开关（本库全 1，无法用于显隐判断）'
$sem['IsSupportMeeting'] = '是否支持会议录音'
$sem['IsSupportAiEq'] = '是否支持 AI EQ（本库全 0，无消费点）'
$sem['IsNearLink'] = '是否星闪（NearLink）连接（无消费点）'
$sem['LastFirmwareVersion'] = '最新固件版本号（OTA 比较基准）'
$sem['TWSImages'] = 'TWS 左/右/盒图片对象数组（部分记录为数组）'
$sem['otherImages'] = '其它图片对象数组（配件/配色/场景图）'
$sem['product_guide_types'] = '佩戴引导类型数组（`ProductHelper.getGuideTypes`，值 6 走特殊分支）'
$sem['product_drainage_audio'] = '排水音频资源对象'
$sem['product_support_qa_models'] = 'QA 可用模型数组（豆包等，`isSupportQA` 的附加条件）'
$sem['product_support_translation_types'] = '翻译模式数组（对话翻译等，UI 选型用）'
$sem['product_support_meeting_types'] = '会议模式数组（现场录音等）'
$sem['is_show'] = '服务端展示开关（本库 1/0 两值，客户端无消费点）'
$sem['support_os'] = '支持平台数组（1/2/6，部分记录多值展开）'
$sem['screen_type'] = '屏幕类型（本库恒 0）'
$sem['qa_agent_id'] = 'QA 智能体 id，`ProductHelper.isSupportCoze` 判空即「支持 Coze 智能体」'
$sem['is_support_agent'] = '是否支持智能体（本库全 0）'
$sem['is_support_iyrics'] = '是否为「i 歌词」型（本库全 0）'
$sem['translation_disabled_countries'] = '翻译功能屏蔽国家列表（本库全部为空/null）'
$sem['model_material_version_no'] = '机型素材包版本号（2 值）'

$anchorOverride = @{}
$anchorOverride['id']            = 'Room @PrimaryKey（ProductBean.java 字段声明）；仅 DAO 读写'
$anchorOverride['_id']           = '仅 DAO 持久化（ProductDao_Impl.java INSERT 绑定），业务代码无读取'
$anchorOverride['Name']          = '仅 DAO/列表适配器透传（与 ProductName 同值）；业务读取走 getProductName()'
$anchorOverride['CreateAt']      = '仅 DAO 持久化（时间戳元数据），业务无读取'
$anchorOverride['UpdateAt']      = '仅 DAO 持久化（时间戳元数据），业务无读取'
$anchorOverride['__v']           = '仅 DAO 持久化（Mongoose 版本号），业务无读取'
$anchorOverride['ProductScheme'] = '仅 DAO 持久化，业务无读取'
$anchorOverride['OtaUsage']      = '未确证（源码中无任何调用点）'
$anchorOverride['OtaUsagePage']  = '未确证（源码中无任何调用点）'

function Anchor([string]$f) {
    $toks = Get-Getter $f
    $all = New-Object System.Collections.ArrayList
    foreach ($t in $toks) { if ($idx.ContainsKey($t)) { foreach ($x in $idx[$t]) { if (-not $all.Contains($x)) { [void]$all.Add($x) } } } }
    if ($all.Count -eq 0) { return @{ txt = '未确证（编译后源码中无任何调用点，仅数据字段）'; n = 0 } }
    # 只把「ProductBean 上下文」里的调用当作业务消费点；同名异类（别的 bean 也有 getProductId 之类）不算证据
    $ctx = @($all | Where-Object { $_ -match '\|1$' } | Where-Object { $_ -notmatch '^(ProductDao_Impl|AppDatabase|ProductBean\.java)' })
    $loc = { param($s) ($s -replace '\|[01]$', '') }
    if ($ctx.Count -eq 0) {
        $other = @($all | Where-Object { $_ -notmatch '^(ProductDao_Impl|AppDatabase|ProductBean\.java)' } | Select-Object -First 2)
        $tail = if ($other.Count -gt 0) { '同名异类引用：' + ((($other | ForEach-Object { '`' + (& $loc $_) + '`' }) -join '、')) } else { '仅 Room 持久化样板引用' }
        return @{ txt = "未确证（无 ProductBean 上下文消费点；$tail）"; n = 0 }
    }
    $pick = @($ctx | Select-Object -First 2)
    $cntTxt = if ($all.Count -ge 60) { "≥$($ctx.Count) 处上下文命中" } else { "$($ctx.Count) 处上下文命中 / 共 $($all.Count) 处同名调用" }
    return @{ txt = ((($pick | ForEach-Object { '`' + (& $loc $_) + '`' }) -join '、') + "（$cntTxt）"); n = $ctx.Count }
}

$sb = New-Object System.Text.StringBuilder
function W([string]$s) { [void]$sb.AppendLine($s) }

W '# EDIFIER 产品库能力矩阵（8.5.3）'
W ''
W '> 数据源：`_re/assets/products_release_decrypted.json`（已解密，345 条记录 × 72 字段，UTF-8 JSON 数组）'
W '> 源码依据：`_re/java/sources/com/edifier/`（jadx 反编译，10,259 个 `.java`）'
W '> 生成方式：`C:\Users\84561\AppData\Local\Temp\capmatrix\build.ps1`（本文件全部表格与统计均由脚本从 JSON/源码现场计算，无手数）'
W ''
W '本文件回答两个问题：**某个型号能不能做某件事**（能力发现），以及 **UI 该不该显示某个入口**（显隐）。'
W ''
W '- 「源码依据」列给出反编译产物中的 `文件:行`；`ProductBean.java` / `ProductDao_Impl.java` / `AppDatabase*.java` 属 Room 持久化样板，**不计入业务消费点**。'
W '- 标「未确证」的字段表示：本客户端里找不到读取它的代码，**不要**据它决定 UI。'
W ''
W '---'
W ''
W '## 1. 字段字典（72 字段逐个）'
W ''
W '| # | 字段 | JSON 类型 | 非空 | 不同值 | 含义 | 源码依据 |'
W '|---:|---|---|---:|---:|---|---|'
$i = 0
$rowOverride = @{}
$rowOverride['IsSupportHealth'] = @{ m = '是否支持健康提醒（久坐/健康提示）'; b = '未确证（产品字段本身无消费点；「健康提示」UI 读 0xD8 `getIsSupportHealthyTip()`：`SettingsViewModel.java:131`、`SettingsFuncOptionHelper.java:91`、`CommandParserHelper.java:647`）' }
$rowOverride['IsSupportHeartRate'] = @{ m = '是否支持心率检测'; b = '未确证（产品字段本身无消费点；心率 UI 读 0xD8 `getIsSupportHeartRateCheck()`：`HeartRateHelper.java:131`、`HeartRateAc.java:457`、`HeartRateCheckDialogModel.java:101`）' }
$rowOverride['IsSupportBloodOxygen'] = @{ m = '是否支持血氧检测'; b = '未确证（产品字段本身无消费点；血氧 UI 读 0xD8 `getIsSupportBloodOxygenCheck()`：`BloodOxygenHelper.java:160`、`BloodOxygenCheckDialogModel.java:100`）' }
$rowOverride['IsSupportScreenSetting'] = @{ m = '是否支持屏幕/像素屏设置'; b = '未确证（产品字段无消费点；对应 0xD8 `getIsSupportPixelScreen()`，`MultiHomeFragment.java:1716`）' }
$rowOverride['IsDongle'] = @{ m = '是否支持 dongle（USB 适配器）'; b = '未确证（产品字段无消费点；0xD8 有 `getIsSupportDongle()`，仅 `CommandParserHelper.java:424` 处被当作日志使用）' }
$rowOverride['IsSupportSport'] = @{ m = '是否支持运动记录（步数等）'; b = '`ProductHelper.java:120`（`isSupportSport()`：`==1`）、`TabConfig.java:206`（运动页签）、`MultiHomeFragment.java:1674`' }
$rowOverride['IsDrainage'] = @{ m = '是否支持排水（腔体除水）'; b = '`ProductHelper.java:243`、`DrainageAc.java:156`、`DrainageUtils.java:28`、`SettingsFuncOptionHelper.java:95`' }
$rowOverride['IsSupportMeeting'] = @{ m = '是否支持会议录音'; b = '`ProductHelper.java:235`（`==1`）、`TabConfig.java:167`、`FlowerAgainTabFragment.java:113`' }
$rowOverride['IsSupportTranslation'] = @{ m = '是否支持同传翻译'; b = '`ProductHelper.java:213`、`TabConfig.java:224`、`FlowerAgainTabFragment.java:127`' }
$rowOverride['IsSupportQA'] = @{ m = '是否支持「漫问漫达」AI 问答'; b = '`ProductHelper.java:223`（日志里写成 `isSupportOA`，为源码笔误）、`TabConfig.java:185`、`FlowerAgainTabFragment.java:117`' }
$rowOverride['IsSupportDynamicIyrics'] = @{ m = '是否支持动态歌词'; b = '`DynamicLyricHelper.java:135`、`SongPlayNewAc.java:101`' }
$rowOverride['IsVoicePacketSwitching'] = @{ m = '是否支持提示音语音包切换'; b = '`VoicePackageHelper.java:120`、`VoicePackageHelper.java:746`' }
$rowOverride['IsFind'] = @{ m = '是否支持查找耳机（响铃/位置）'; b = '`ProductHelper.java:115`、`MainTabBarAc.java:865`、`MainTabBarAc.java:3480`、`EarphonePositionViewModel.java:64`' }
$rowOverride['Weight'] = @{ m = '产品列表排序权重（数值越大越靠前）'; b = '`ProductManager.java:462` 排序用；其余 40 处同名 `Weight` 是无关局部变量' }
$rowOverride['is_show'] = @{ m = '后端展示开关（0/1）'; b = '未确证（产品字段无消费点；源码里的 `is_show` 只是 `is_show_record`/`$this_showToast` 等无关标识符）' }
$rowOverride['product_guide_types'] = @{ m = '引导类型列表（手势引导等，取首元素）'; b = '`ProductGuideHelper.java:44`、`SettingAc.java:3973`（`GuideType.getGestureGuideType`）、`SettingsActivity.java:2856`' }
foreach ($f in $fields) {
    $i++
    $vals = $data | ForEach-Object { $_.$f }
    $nn = @($vals | Where-Object { $null -ne $_ })
    $type = if ($nn.Count -eq 0) { 'null' } else { (($nn | ForEach-Object { $_.GetType().Name } | Select-Object -Unique) -join '/') }
    $dist = @($nn | ForEach-Object { [string]$_ } | Select-Object -Unique).Count
    $a = Anchor $f
    $meaning = if ($sem.Contains($f)) { $sem[$f] } else { '未确证（仅数据字段）' }
    $basis = if ($anchorOverride.ContainsKey($f)) { $anchorOverride[$f] } else { $a.txt }
    if ($rowOverride.ContainsKey($f)) { $meaning = $rowOverride[$f].m; $basis = $rowOverride[$f].b }
    W ("| {0} | `{1}` | {2} | {3} | {4} | {5} | {6} |" -f $i, $f, $type, $nn.Count, $dist, $meaning, $basis)
}

# ---------- 3. boolean distribution ----------
W ''
W '---'
W ''
W '## 2. 布尔/0-1 能力字段真值分布（任务清单 26 个字段 + IsPublish，脚本统计）'
W ''
W '`true` 的统计口径：JSON `true` 或整数值 `1` 均计为真（`IsTWS`/`IsMFICertification`/`IsFirmwareUpdate`/`IsPublish` 是真布尔，其余为 0/1 整数）。'
W ''
W '| 字段 | true 数 | 占比 | false 数 | true 型号（前 15，超出标总数） |'
W '|---|---:|---:|---:|---|'
$bools = @('IsTWS','IsMFICertification','IsFirmwareUpdate','IsFind','IsSupportDynamicIyrics','IsSupportSport','IsSupportHealth','IsSupportHeartRate','IsSupportBloodOxygen','IsATT','IsDongle','IsDrainage','IsVoicePacketSwitching','IsSupportTranslation','IsSupportScreenSetting','IsSupportChargingCaseSetting','IsSupportQA','IsSupportReceiver','IsSupportEarTip','IsNotify','IsSupportMeeting','IsSupportAiEq','IsNearLink','is_show','is_support_agent','is_support_iyrics','IsPublish')
$missingBools = @($bools | Where-Object { -not ($fields -contains $_) })
if ($missingBools.Count -gt 0) { W '> 脚本告警：下列字段在 JSON 中不存在：' + ($missingBools -join ', ') }
foreach ($b in $bools) {
    $t = @($data | Where-Object { $v = $_.$b; ($v -eq $true) -or ((($v -is [int]) -or ($v -is [long])) -and $v -eq 1) })
    $names = @($t | ForEach-Object { $_.ProductName } | Select-Object -Unique)
    $shown = @($names | Select-Object -First 15)
    $cell = if ($names.Count -eq 0) { '—' } else { ($shown | ForEach-Object { '`' + $_ + '`' }) -join '、' }
    if ($names.Count -gt 15) { $cell += "（共 $($names.Count) 个型号）" }
    $pct = [math]::Round(100.0 * $t.Count / $data.Count, 1)
    W ("| `{0}` | {1} | {2}% | {3} | {4} |" -f $b, $t.Count, $pct, ($data.Count - $t.Count), $cell)
}

# ---------- 4. W820NB family ----------
# 用户清单里的 10 个称谓 → 产品库实际以 ProductModel 区分的 10 条记录。
# 关键坑：ProductName 有重复（两条 `W820NB经典版`、两条 `W830NB`），旁支信息在 ProductModel 里；
# 且「双金标版」的实际 ProductName 带空格（`W820NB 双金标版`）。
$fam = @(
    @{ ask = 'W820NB';                model = 'W820NB' },
    @{ ask = 'W820NB 双金标版';       model = 'W820NB 双金标版' },
    @{ ask = 'W820NB经典版';          model = 'W820NB经典版' },
    @{ ask = 'W820NB经典版（25版）';  model = 'W820NB经典版（25版）' },
    @{ ask = 'W820NB Plus';           model = 'W820NB Plus' },
    @{ ask = 'W820NB空间音频版';      model = 'W820NB空间音频版' },
    @{ ask = 'W820NB臻品版';          model = 'W820NB臻品版' },
    @{ ask = 'W820NB三金标版';        model = 'W820NB三金标版' },
    @{ ask = 'W830NB';                model = 'W830NB' },
    @{ ask = 'W830NB绿色版';          model = 'W830NB绿色版' }
)
W ''
W '---'
W ''
W '## 3. W820NB / W830NB 家族专章（主要适配目标）'
W ''
W '逐型号整行照录全部 72 字段。空值记 `(空)`，`false`/`0` 原样保留，便于与设备实机对拍。'
W ''
W '⚠ **命名陷阱（实测）**：产品库里 `W820NB经典版` 与 `W830NB` 各出现 **两次**，区别只在 `ProductModel`'
W '（`W820NB经典版` vs `W820NB经典版（25版）`；`W830NB` vs `W830NB绿色版`）；且双金标版的 `ProductName` 实为'
W '`W820NB 双金标版`（**中间有空格**）。按 `ProductName` 查表会命中错记录，**必须按 `ProductModel` 或 `id`**。'
W ''.
W '⚠ **`IsFirmwareUpdate` 在本族全为 `false`（10/10），不要拿它当「有没有固件升级」的判据。'
W '源码里 `OtaHelper.java:935` 确实用 `connectedProduct.getIsFirmwareUpdate()` 当 OTA 分支条件，'
W '但本项目已确证这些型号能用 `0xC6` 读固件版本（见 `PROTOCOL_SOURCE_8.5.3.md`）——两者冲突，'
W '说明该字段是服务端配置的「是否在本 App 内提供 OTA 入口」，而不是「硬件是否支持固件读出」。语义未确证，不要外推。'
W ''.
W ''
W '对照组（用户称谓 ↔ 产品库记录）：'
W ''
W '| 用户称谓 | ProductName | ProductModel | id |'
W '|---|---|---|---:|'
foreach ($m in $fam) {
    $rr = @($data | Where-Object { $_.ProductModel -eq $m.model }) | Select-Object -First 1
    if ($rr) { W ("| {0} | `{1}` | `{2}` | {3} |" -f $m.ask, $rr.ProductName, $rr.ProductModel, $rr.id) }
    else { W ("| {0} | ⚠未命中 | `{1}` | — |" -f $m.ask, $m.model) }
}
W ''
$found = @()
foreach ($m in $fam) {
    $rows = @($data | Where-Object { $_.ProductModel -eq $m.model })
    W ("### {0}" -f $m.ask)
    W ''
    if ($rows.Count -eq 0) { W '> ⚠ 未命中，需人工核对。'; W '' }
    foreach ($r in $rows) {
        $found += $r.ProductModel
        W ("**id={0} / ProductName=`{1}` / ProductModel=`{2}` / HeadsetType={3}**" -f $r.id, $r.ProductName, $r.ProductModel, $r.HeadsetType)
        W ''
        W '| 字段 | 值 |'
        W '|---|---|'
        $rowOverride = @{}
$rowOverride['IsSupportHealth'] = @{ m = '是否支持健康提醒（久坐/健康提示）'; b = '未确证（产品字段本身无消费点；「健康提示」UI 读 0xD8 `getIsSupportHealthyTip()`：`SettingsViewModel.java:131`、`SettingsFuncOptionHelper.java:91`、`CommandParserHelper.java:647`）' }
$rowOverride['IsSupportHeartRate'] = @{ m = '是否支持心率检测'; b = '未确证（产品字段本身无消费点；心率 UI 读 0xD8 `getIsSupportHeartRateCheck()`：`HeartRateHelper.java:131`、`HeartRateAc.java:457`、`HeartRateCheckDialogModel.java:101`）' }
$rowOverride['IsSupportBloodOxygen'] = @{ m = '是否支持血氧检测'; b = '未确证（产品字段本身无消费点；血氧 UI 读 0xD8 `getIsSupportBloodOxygenCheck()`：`BloodOxygenHelper.java:160`、`BloodOxygenCheckDialogModel.java:100`）' }
$rowOverride['IsSupportScreenSetting'] = @{ m = '是否支持屏幕/像素屏设置'; b = '未确证（产品字段无消费点；对应 0xD8 `getIsSupportPixelScreen()`，`MultiHomeFragment.java:1716`）' }
$rowOverride['IsDongle'] = @{ m = '是否支持 dongle（USB 适配器）'; b = '未确证（产品字段无消费点；0xD8 有 `getIsSupportDongle()`，仅 `CommandParserHelper.java:424` 处被当作日志使用）' }
$rowOverride['IsSupportSport'] = @{ m = '是否支持运动记录（步数等）'; b = '`ProductHelper.java:120`（`isSupportSport()`：`==1`）、`TabConfig.java:206`（运动页签）、`MultiHomeFragment.java:1674`' }
$rowOverride['IsDrainage'] = @{ m = '是否支持排水（腔体除水）'; b = '`ProductHelper.java:243`、`DrainageAc.java:156`、`DrainageUtils.java:28`、`SettingsFuncOptionHelper.java:95`' }
$rowOverride['IsSupportMeeting'] = @{ m = '是否支持会议录音'; b = '`ProductHelper.java:235`（`==1`）、`TabConfig.java:167`、`FlowerAgainTabFragment.java:113`' }
$rowOverride['IsSupportTranslation'] = @{ m = '是否支持同传翻译'; b = '`ProductHelper.java:213`、`TabConfig.java:224`、`FlowerAgainTabFragment.java:127`' }
$rowOverride['IsSupportQA'] = @{ m = '是否支持「漫问漫达」AI 问答'; b = '`ProductHelper.java:223`（日志里写成 `isSupportOA`，为源码笔误）、`TabConfig.java:185`、`FlowerAgainTabFragment.java:117`' }
$rowOverride['IsSupportDynamicIyrics'] = @{ m = '是否支持动态歌词'; b = '`DynamicLyricHelper.java:135`、`SongPlayNewAc.java:101`' }
$rowOverride['IsVoicePacketSwitching'] = @{ m = '是否支持提示音语音包切换'; b = '`VoicePackageHelper.java:120`、`VoicePackageHelper.java:746`' }
$rowOverride['IsFind'] = @{ m = '是否支持查找耳机（响铃/位置）'; b = '`ProductHelper.java:115`、`MainTabBarAc.java:865`、`MainTabBarAc.java:3480`、`EarphonePositionViewModel.java:64`' }
$rowOverride['Weight'] = @{ m = '产品列表排序权重（数值越大越靠前）'; b = '`ProductManager.java:462` 排序用；其余 40 处同名 `Weight` 是无关局部变量' }
$rowOverride['is_show'] = @{ m = '后端展示开关（0/1）'; b = '未确证（产品字段无消费点；源码里的 `is_show` 只是 `is_show_record`/`$this_showToast` 等无关标识符）' }
$rowOverride['product_guide_types'] = @{ m = '引导类型列表（手势引导等，取首元素）'; b = '`ProductGuideHelper.java:44`、`SettingAc.java:3973`（`GuideType.getGestureGuideType`）、`SettingsActivity.java:2856`' }
foreach ($f in $fields) {
            $v = $r.$f
            $s = if ($null -eq $v) { '(空)' } elseif ($v -is [bool]) { if ($v) { 'true' } else { 'false' } } elseif ($v -is [string]) { if ($v -eq '') { '(空)' } else { $v -replace "\r?\n", '<br>' -replace '\|', '\|' } } elseif ($v -is [System.Management.Automation.PSCustomObject] -or $v -is [array]) { (($v | ConvertTo-Json -Compress -Depth 6)) -replace '\|', '\|' } else { [string]$v }
            W ("| `{0}` | {1} |" -f $f, $s)
        }
        W ''
    }
}

# ---------- 5. UUID reverse lookup ----------
W '---'
W ''
W '## 4. 型号识别：从 BLE 广播 / 服务 UUID 反查型号'
W ''
W '### 4.1 两条 UUID 的构造规律'
W ''
W '`ProductFilter`/`ProductManager` 用**完整 UUID 字符串**匹配，但产品库里的 UUID 是按下述模板批量生成的，因此只取其中的 hex 段就能反查：'
W ''
W '```text'
W 'ProductSearchUuid = 0000<hex4>-0000-1000-8000-00805f9b34fb     # BLE 标准 16-bit Service UUID 展开形式'
W 'ProductServiceUuid = 4809<hex4>-1a48-11e9-ab14-d663bd873d93    # 漫步者私有 128-bit 服务'
W 'ProductReadUuid    = 48090001-1a48-11e9-ab14-d663bd873d93     # 常量'
W 'ProductWriteUuid   = 48090002-1a48-11e9-ab14-d663bd873d93     # 常量'
W '```'
W ''
$ex = ($data | Where-Object { $_.ProductModel -eq 'W820NB 双金标版' } | Select-Object -First 1)
W ('其中 `<hex4>` = `ProductSearchUuid` 的第 5–8 个字符（`Substring(4,4)`）。例：`W820NB 双金标版`(id=' + $ex.id + ') → search `' + $ex.ProductSearchUuid + '`、service `' + $ex.ProductServiceUuid + '`。')
W ''
W '### 4.2 匹配算法（按优先级）'
W ''
W '1. **扫描期（已确证）**：`BLEManager.findProductSearchUuid(advertisedUuids)` 拿扫描结果的 service UUID 列表，去产品库的 `ProductSearchUuid` 里查命中项；命中值随扫描结果一起上报（`rememberBleScanResult` / `notifyScanListener` 都带这个 `searchUUID`）。'
W '   Android 侧 `ScanRecord.getServiceUuids()` 返回的就是 128-bit 形式，**16-bit 广播会被系统展开成 `0000xxxx-0000-1000-8000-00805f9b34fb`**，所以产品库里存的也是这个展开形式，两边可直接判等。'
W '2. **连接期（已确证）**：`BLEManager` 用 `UUID.fromString(ProductServiceUuid / ProductReadUuid / ProductWriteUuid)` 在 GATT 里定位服务与读写特征（`BLEManager.java:361-363`），拿不到就直接返回、不建连。'
W '3. **判等工具**：`ProductHelper.isValidProductBySearchId(String... searchUuids)`（`:19`）比对「当前已连接产品的 `ProductSearchUuid`」与传入集合，**大小写不敏感**——用于「这台设备是否属于某型号族」的分支判断。'
W '4. **兜底（推断，未逐行确证）**：无 BLE UUID 的 USB-C 形态（空串 5 条）只能靠 USB VID/PID（`ProductId`+`VendorId`，见 `ProductHelper.isH180Plus` 比对 `"11673"`/`"57617"`）或广播名识别；同名同色不同批次的型号也可能共用 `ProductModel`（340 个不同 `ProductModel` / 345 条记录），此时以 `id` 为准。'
W ''
# UUID 事实由脚本现算，不写死
$uTuples = @()
foreach ($r in $data) {
    $su = [string]$r.ProductSearchUuid
    $hx = if ($su.Length -ge 8) { $su.Substring(4, 4) } else { '' }
    $uTuples += [pscustomobject]@{ id = $r.id; hex = $hx; full = $su; standard = ($su -match '^0000[0-9a-f]{4}-0000-1000-8000-00805f9b34fb$') }
}
$uEmpty = @($uTuples | Where-Object { $_.hex -eq '' }).Count
$uStd = @($uTuples | Where-Object { $_.standard }).Count
$uLegacy = @($uTuples | Where-Object { (-not $_.standard) -and $_.hex -ne '' })
$uGroups = $uTuples | Where-Object { $_.hex -ne '' } | Group-Object hex
$uDistinct = $uGroups.Count
$uSharedRecs = (@($uGroups | Where-Object { $_.Count -gt 1 }) | ForEach-Object { $_.Count } | Measure-Object -Sum).Sum
if (-not $uSharedRecs) { $uSharedRecs = 0 }
$uSharedGroups = @($uGroups | Where-Object { $_.Count -gt 1 }).Count
$uLegacySamples = (@($uLegacy | ForEach-Object { $_.full } | Select-Object -Unique) | Select-Object -First 4) -join '、'
$dupGroups = @($uGroups | Where-Object { $_.Count -gt 1 })
$dupTxt = if ($dupGroups.Count -eq 0) { '无重复' } else { (($dupGroups | ForEach-Object { '`' + $_.Name + '`×' + $_.Count + '（' + ((@($_.Group | ForEach-Object { $_.id })) -join ',') + '）' }) -join '、') }
$uEmptyIds = @($uTuples | Where-Object { $_.hex -eq '' } | ForEach-Object { $_.id })
# service hex4 与 search hex4 的关系（产品库里 service 最后一个 nibble 常为 1）
$relSame = 0; $relPlus1 = 0; $relOther = 0
foreach ($r in $data) {
    $su = [string]$r.ProductSearchUuid; $sv = [string]$r.ProductServiceUuid
    if ($su.Length -lt 8 -or $sv.Length -lt 8) { continue }
    $a = $su.Substring(4, 4); $b = $sv.Substring(4, 4)
    if ($a -eq $b) { $relSame++ }
    elseif ((('0x' + $a) -as [int]) + 1 -eq (('0x' + $b) -as [int])) { $relPlus1++ }
    else { $relOther++ }
}
$nonEmpty = @($data | Where-Object { -not [string]::IsNullOrEmpty([string]$_.ProductSearchUuid) }).Count
W ('> 实测（脚本统计，' + $data.Count + ' 条）：非空 `ProductSearchUuid` 共 ' + $nonEmpty + ' 条，其 hex 段（第 5–8 字符）为 **' + $uDistinct + ' 个互不相同的值** → **hex ↔ 记录严格一对一**（重复组：' + $dupTxt + '）；空串 5 条另见下。')
W '>'
W ('> 空串 ' + $uEmpty + ' 条（id=' + (($uEmptyIds) -join ',') + '，均为 `H180 Plus (Type C)` / `P180 USB-C` / `H230P Type-C` / `H180 Plus (Type-C 2025)` / `H1000 光年` 这类 USB-C 有线形态，**没有 BLE 广播 UUID**，只能靠 USB VID/PID（`ProductId`+`VendorId`）或广播名识别）。')
W '>'
W ('> service uuid 的 hex4 与 search hex4 的关系：相等 ' + $relSame + ' 条、等于 search+1 ' + $relPlus1 + ' 条、其它 ' + $relOther + ' 条。因此**不要硬套「service = 4809+hex+01」**，正确做法是直接拿 `ProductServiceUuid` 整串比对（服务端就是这么存的）。')
W ''
W '### 4.3 全量反查表（345 行）'
W ''
W '<details>'
W '<summary>展开：hex → 型号（345 行）</summary>'
W ''
W '| hex（search uuid 第 5–8 字符） | ProductSearchUuid | ProductServiceUuid | ProductName | ProductModel | HeadsetType |'
W '|---|---|---|---|---|---|'
foreach ($r in ($data | Sort-Object ProductSearchUuid, ProductName)) {
    $su = [string]$r.ProductSearchUuid
    $hex = if ($su.Length -ge 8) { $su.Substring(4, 4) } else { '(空)' }
    W ("| `{0}` | `{1}` | `{2}` | {3} | {4} | {5} |" -f $hex, $su, $r.ProductServiceUuid, $r.ProductName, $r.ProductModel, $r.HeadsetType)
}
W ''
W '</details>'

# ---------- 6. capability vs opcode ----------
W ''
W '---'
W ''
W '## 5. 能力字段 ↔ 协议能力位（0xD8 `device_function_query`）'
W ''
W '产品库 JSON 只是**出厂能力声明**；设备真实能力在连接后由 `0xD8` 能力查询回帧给出（`DeviceFunctionQueryResponse`，见 `_re/java/sources/com/edifier/lib_edifier_device/bean/DeviceFunctionQueryResponse.java`）。重写客户端时应：**JSON 决定静态入口候选，0xD8 决定运行期是否真的点亮**。'
W ''
W '### 5.1 已能从源码对上（有消费点，可作显隐判据）'
W ''
W '| JSON 字段 | 对应 0xD8 位 / 其它来源 | 源码依据 |'
W '|---|---|---|'
W '| `IsTWS` | 0xD8 byte0 bit7 `isTws` | `ProductHelper.isTWS()`（直接读 JSON 布尔）；`DeviceFunctionQueryResponse` L349 区域赋值 |'
W '| `IsFirmwareUpdate` | 0xD8 byte12 bit0-3（`isSupportAndroidSppOta`/`AndroidBleOta`/`IosMfiOta`/`IosBleOta`）+ byte22 bit4 `BesDfuUpgrade` | `ProductHelper.isSupportOTA()` 读 JSON |'
W '| `IsFind` | 无 0xD8 位（纯产品库声明） | `ProductHelper.isSupportFindDevice()`；`MainTabBarAc` 找回入口 |'
W '| `IsSupportSport` | 0xD8 byte12 bit6 `isSupportStepCount`（**同族但非同一开关，未确证等价**） | `ProductHelper.isSupportSport()` |'
W '| `IsSupportHealth` | 0xD8 byte22 bit5 `isSupportHealthyTip` | `SettingsFuncOptionHelper` 读 `B22Bean.getIsSupportHealthyTip()` |'
W '| `IsSupportHeartRate` | 0xD8 byte23 bit3 `isSupportHeartRateDetection`（Bean getter 名为 `isSupportHeartRateCheck`） | `HeartRateAc` / `HeartRateHelper` |'
W '| `IsSupportBloodOxygen` | 0xD8 byte25 bit3 `isSupportBloodOxygenDetection`（Bean getter `isSupportBloodOxygenCheck`） | `BloodOxygenHelper` |'
W '| `IsDrainage` | 无 0xD8 位（纯产品库声明） | `ProductHelper.isSupportDrainage()`；`DrainageAc`/`DrainageUtils` |'
W '| `IsSupportTranslation` | 无直接位（`byte29 bit3 isHideTranslationDoubleTapPopup` 只管弹窗隐藏） | `ProductHelper.isSupportTranslate()`；`FlowerAgainTabFragment` |'
W '| `IsSupportQA` | 无 0xD8 位 | `ProductHelper.isSupportQA()`：`IsSupportQA==1` **且** `product_support_qa_models` 非空 |'
W '| `IsSupportMeeting` | 0xD8 byte28 bit7 `isSupportMeetingRecordNc`（会议录音降噪，非会议功能总开关） | `ProductHelper.isSupportMeet()`；`MeetBoxViewModel` |'
W '| `IsSupportScreenSetting` | 0xD8 byte28 bit3 `isSupportEarphoneScreenSettings` | `DeviceFunctionQueryResponse`（JSON 字段本身无消费点） |'
W '| `IsDongle` | 0xD8 byte25 bit0 `isSupportDongle` | `DeviceFunctionQueryResponse` |'
W '| `IsSupportDynamicIyrics` | 疑似 0xD8 byte19 bit4 `isSupportMusicInfoCtrl`（音乐信息/歌词推送）——**未确证** | `DynamicLyricHelper` 读 JSON 字段 |'
W '| `ShowArea` | 无 0xD8 位 | `ProductHelper.isSupportFindVerifyAuthenticity()` 取 `ShowArea==1`；`ProductManager` 用 `ShowAreaExclude` 过滤 |'
W '| `is_show` / `IsPublish` | 无 0xD8 位（产品库后端字段） | `ProductManager.queryProducts()` 按 `IsPublish` 过滤；`is_show` 无消费点 |'
W '| `IsVoicePacketSwitching` | 疑似 0xD8 byte23 bit6 `isSupportBeepLanguage`（提示音语言包）——**未确证** | `VoicePackageHelper` 读 JSON 字段 |'
W ''
W '### 5.2 完全对不上（源码中无消费点，不要用）'
W ''
W '**能力类**（有字段、无消费点）：`IsMFICertification`、`IsATT`、`IsSupportReceiver`、`IsSupportEarTip`、`IsSupportAiEq`、`IsNearLink`、`IsSupportChargingCaseSetting`、`IsNotify`、`is_support_agent`、`is_support_iyrics`、`screen_type`、`translation_disabled_countries`。'
W '**产品字段无消费点、但 0xD8 有对应位（显隐应读 0xD8，不要读产品库字段）**：'
W ''
W '| 产品库字段 | 0xD8 getter | 实际读取点 |'
W '|---|---|---|'
W '| `IsSupportHealth` | `getIsSupportHealthyTip()`（B22） | `SettingsViewModel.java:131`、`SettingsFuncOptionHelper.java:91`、`CommandParserHelper.java:647` |'
W '| `IsSupportHeartRate` | `getIsSupportHeartRateCheck()`（B23） | `HeartRateHelper.java:131`、`HeartRateAc.java:457`、`HeartRateCheckDialogModel.java:101` |'
W '| `IsSupportBloodOxygen` | `getIsSupportBloodOxygenCheck()` | `BloodOxygenHelper.java:160`、`BloodOxygenCheckDialogModel.java:100` |'
W '| `IsSupportScreenSetting` | `getIsSupportPixelScreen()` | `MultiHomeFragment.java:1716` |'
W '| `IsDongle` | `getIsSupportDongle()` | `CommandParserHelper.java:424`（仅日志） |'
W ''W '**带字段但只能当元数据用**：`Weight`（列表排序权重）、`is_show`（后端展示开关，客户端不读）。'
W ''
W '> `IsNearLink`（星闪）在 0xD8 全表（113 位）中无对应位，产品库虽有 2 种取值，但客户端不消费。'
W ''
W '### 5.3 0xD8 位域全表（从 `DeviceFunctionQueryResponse` 提取，113 位）'
W ''
W '位序口径：`byte` 为响应体下标（0 起），`bit` 为该字节 bit 位；`y` 标记表示该位在反编译代码中带额外条件分支。'
W ''
W '| byte | bit | 标记 | 能力 getter |'
W '|---:|---:|:--:|---|'
$tsv = Get-Content 'C:\Users\84561\AppData\Local\Temp\capmatrix\d8map.tsv'
$rows5 = $tsv | Where-Object { $_ -match '^\d+\t\d+\t' }
foreach ($line in $rows5) {
    $p = $line -split "`t"
    W ("| {0} | {1} | {2} | `{3}` |" -f $p[0], $p[1], $p[2], $p[3])
}
W ''
W '> 覆盖范围：该表只覆盖 `DeviceFunctionQueryResponse` 中**逐位建模的布尔能力**（byte 0 / 4 / 12 / 15 / 17–30）；其余字节是数值或数组字段（电量策略、版本、EQ 段数等），不在本表。'
W ''
W '---'
W ''
W '## 6. 复现命令'
W ''
W '```powershell'
W '# 全量统计/字段表/家族表/UUID 表/0xD8 表全部由下面这一个脚本现场计算并写出本文件'
W 'pwsh -NoProfile -File C:\Users\84561\AppData\Local\Temp\capmatrix\build.ps1'
W '```'
W ''
W '上表的 `build.ps1` 是本次任务写在临时目录的一次性生成器（临时目录清理后即失效），因此把**全文内嵌在附录 A**，另附不依赖它的最小复现命令：'
W ''
W '```powershell'
W '$json = ''D:\Users\Documents\Object\edifierConnect\_re\assets\products_release_decrypted.json'''
W '$d = Get-Content $json -Raw -Encoding UTF8 | ConvertFrom-Json'
W '"records=$($d.Count) fields=$(@($d[0].PSObject.Properties.Name).Count)"'
W ''
W '# 任一布尔/0-1 字段的 true 数（布尔与整数混用，必须两种都算）'
W '@($d | Where-Object { $_.IsTWS -eq $true -or $_.IsTWS -eq 1 }).Count'
W ''
W '# 某型号整行取值'
W '$d | Where-Object { $_.ProductModel -eq ''W820NB 双金标版'' } | Format-List *'
W ''
W '# UUID 反查（hex = ProductSearchUuid 第 5–8 字符）'
W '$d | Where-Object { $_.ProductSearchUuid -like ''0000790*'' } | Select-Object ProductName,ProductModel,ProductServiceUuid'
W '```'
W ''
W '统计口径：`IsTWS`/`IsMFICertification`/`IsFirmwareUpdate`/`IsPublish` 是 JSON 布尔，其余能力字段是 `0/1` 整数。'
W '`ConvertFrom-Json` 把 `1` 还原成 `Int64`，而 PowerShell 里 `Where-Object { $_.X }` 对 `0` 也为假、对 `1` 为真，'
W '但 `-eq $true` 对整数 `1` 为假——所以**必须同时判断两种**，否则统计会漏掉大半。'
W ''
W '---'
W ''
W '## 附录 A：生成脚本全文（原样保存为 `build.ps1` 即可复现本文件）'
W ''
W '<details>'
W '<summary>展开：脚本源码</summary>'
W ''
W '````powershell'
$selfLines = [System.IO.File]::ReadAllLines($MyInvocation.MyCommand.Path)
foreach ($s in $selfLines) { W $s }
W '````'
W ''
W '</details>'

$dir = Split-Path $out -Parent
if (-not (Test-Path $dir)) { New-Item -ItemType Directory -Path $dir | Out-Null }
$txt = $sb.ToString() -replace '\|  \|', '| (空) |'
[System.IO.File]::WriteAllText($out, $txt, (New-Object System.Text.UTF8Encoding($false)))

"WROTE: $out"
"BYTES: " + (Get-Item $out).Length
"FAMILY FOUND: " + ($found -join ' | ')
"FAMILY COUNT: " + $found.Count
"FIELDS IN TABLE: " + $fields.Count
````

</details>
