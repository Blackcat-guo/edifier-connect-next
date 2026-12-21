<script lang="ts">
  import { onMount } from "svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import type { FoundDevice, Settings, StateDto, UpdateInfo } from "../lib/types";
  import type { Preset } from "../lib/api";

  let {
    snap,
    media,
    devices,
    myDevices,
    models,
    onsearchmodels,
    onforget,
    onpair,
    notice,
    scanning,
    busy,
    error,
    onscan,
    onconnect,
    ondisconnect,
    onmediacontrol,
    onsetanc,
    onseteq,
    onsetldac,
  onrefreshstack,
  onopensettings,
  onopenbluetooth,
  stack,
  codec,
    onsettimer,
  onsetcountdown,
  oncancelcountdown,
    oncanceltimer,
    ontoggleinear,
    ontoggleonetotwo,
    onsetgamemode,
    onsetwindnoise,
    onrefreshdeviceinfo,
    onshutdown,
    onrefresh,
    onfloating,
    preset,
    onsavepreset,
    settings,
    updateInfo,
    onsavesettings,
    available,
    updateMsg,
    updateBusy,
    oncheckupdate,
    oninstallupdate,
    onsetnotification,
    onwindowmode,
    launchAtStartup,
    onautostart,
  }: {
    snap: StateDto;
    /// 系统媒体会话（Windows SMTC）；没有会话时为 null。
    media: import("../lib/types").MediaInfo | null;
    devices: FoundDevice[];
    /// 「我的设备」（需求 11）：连上过并被记住的耳机。
    myDevices: import("../lib/types").KnownDevice[];
    /// 「支持的型号」检索结果（产品库）。
    models: import("../lib/types").ModelInfo[];
    onsearchmodels: (query: string) => void;
    onforget: (mac: string) => void;
  /// 发起系统配对（Android 走 createBond；Windows 只能引导到系统设置）。
  onpair: (mac: string) => void;
  /// 一次性提示（配对成功等），null 表示无。
  notice: string | null;
    scanning: boolean;
    busy: boolean;
    error: string | null;
    onscan: () => void;
    onconnect: (address: string, mac?: string | null) => void;
    ondisconnect: () => void;
    /// 系统媒体控制：toggle / play / pause / next / previous。
    onmediacontrol: (action: "toggle" | "play" | "pause" | "next" | "previous") => void;
    /// 切档；第二个参数只有「可调增益」档位才用得上（0..31），其它档位传 null。
    onsetanc: (level: number, progress: number | null) => void;
    /// 切窗口模式：mini 与主窗互斥，只显示一个。
    onwindowmode: (mode: "main" | "floating") => void;
    /// 开机自启的**真实**状态（读注册表，不信配置文件）。
    launchAtStartup: boolean;
    onautostart: (enabled: boolean) => void;
    onseteq: (level: number) => void;
    onsetldac: (mode: number) => void;
  /// 重新读 Windows 侧音频栈事实（装完第三方驱动后用它复核）。
  onrefreshstack: () => void;
  /// 打开系统声音设置（第三方 A2DP 驱动的核对入口）。
  onopensettings: () => void;
  onopenbluetooth: () => void;
  /// Windows 侧 LDAC 取证（可为 null：还没取到）。
  stack: import("../lib/types").LdacStack | null;
  /**
   * 系统侧 A2DP 能力（Android 真值 / Windows 恒 available=false）。
   * Android 上「采样率」以它为准：协议侧的 0x91/0x48 在部分固件不回包。
   */
  codec: import("../lib/types").CodecStatus | null;
    onsettimer: (minutes: number) => void;
  onsetcountdown: (minutes: number) => void;
  oncancelcountdown: () => void;
    oncanceltimer: () => void;
    ontoggleinear: (on: boolean) => void;
    ontoggleonetotwo: (on: boolean) => void;
    /// 游戏/低延迟模式（0xD8 byte17 bit6 门控；只支持场景组 0 的机型）。
    onsetgamemode: (on: boolean) => void;
    /// 风噪抑制（0xD8 byte18 bit4 门控）。
    onsetwindnoise: (on: boolean) => void;
    /// 重新查询设备名/固件版本/游戏模式等只读信息。
    onrefreshdeviceinfo: () => void;
    onshutdown: () => void;
    onrefresh: () => void;
    onfloating: () => void;
    preset: Preset;
    onsavepreset: (p: Preset) => void;
    settings: Settings;
    updateInfo: UpdateInfo | null;
    onsavesettings: (patch: Partial<Settings>) => void;
    /// 需求 14：检查更新的结果（null = 没有新版本或还没查）。
    available: import("../lib/types").AvailableUpdate | null;
    updateMsg: string | null;
    updateBusy: boolean;
    oncheckupdate: () => void;
    oninstallupdate: () => void;
    /// 需求 10：开/关常驻通知（安卓版）。
    onsetnotification: (enabled: boolean) => void;
  } = $props();

  // 「支持的型号」面板的开合与输入（纯本地 UI 状态）。
  let showModels = $state(false);
  let modelQuery = $state("");

  // ── 基本窗口功能（最小化 / 最大化 / 关闭）─────────────────────────────
  //
  // 主窗与悬浮窗都是 `decorations: false`（自绘标题栏），所以系统标题栏按钮不存在，
  // 这三个按钮就是用户唯一的窗口操作入口。权限在 capabilities/default.json 里显式开过：
  // core:window:allow-{minimize,toggle-maximize,close,start-dragging}——默认集里没有它们，
  // 不加会静默失败（点了没反应）。
  //
  // 安卓没有窗口装饰，也不该出现这三个按钮；用 UA 判断即可（Tauri WebView 的 UA 含 Android）。
  const isDesktop = !/Android/i.test(navigator.userAgent);
  // 安卓专属能力（常驻通知、配对弹窗、系统 A2DP 编码）不出现在 Windows 界面上，
  // Windows 专属能力（端点格式、托盘、全局快捷键）也不出现在安卓界面上。
  const isAndroid = !isDesktop;
  const appWindow = getCurrentWindow();
  let maximized = $state(false);

  const syncMaximized = async () => {
    if (!isDesktop) return;
    try {
      maximized = await appWindow.isMaximized();
    } catch {
      // 读不到就维持旧值：按钮图标错一下不影响操作，不值得弹错误横幅。
    }
  };

  onMount(() => {
    if (!isDesktop) return;
    void syncMaximized();
    let unlisten: (() => void) | undefined;
    // 用户双击标题栏 / 拖到屏幕边缘都会改变最大化状态，所以跟 resize 事件同步。
    void appWindow
      .onResized(() => void syncMaximized())
      .then((fn: () => void) => (unlisten = fn));
    return () => unlisten?.();
  });

  // 档位名与档位集合由后端按官方组表算好（core/src/tables.rs），前端不再硬编码。
  //
  // 为什么必须改：本机 W820NB 的 eq_group = 1，官方表给的四档是
  // 0=经典 / 1=流行 / 2=古典 / 3=摇滚——旧硬编码写成「标准/古典/流行/摇滚/自定义」，
  // 把流行与古典对调、还多出一个设备根本没有的「自定义」，用户看到的就是「音效预设不对」。
  // 增益档（环境声可调）才显示滑杆，范围 0..31，默认 16（官方 basedevice.ui 的 initialValue）。
  let ancGain = $state(16);
  const gainMode = $derived(
    snap.ancModes.find((m) => m.level === snap.ancLevel && m.adjustableGain) ?? null
  );

  const pct = (v: number | null) => (v === null ? "--" : `${v}%`);
  const dash = (v: string | null | undefined) => (v ? v : "—");

  // 预设卡在「未连接」时也要能选档，所以给一份回退表：W820NB 实测组 13 的前三档与 EQ 组 1 四档。
  const presetAncOptions = $derived(
    snap.ancModes.length
      ? snap.ancModes
      : [
          { level: 1, name: "标准", adjustableGain: false },
          { level: 2, name: "降噪", adjustableGain: false },
          { level: 3, name: "环境声", adjustableGain: true },
        ]
  );
  const presetEqOptions = $derived(
    snap.eqPresets.length
      ? snap.eqPresets
      : [
          { level: 0, name: "经典" },
          { level: 1, name: "流行" },
          { level: 2, name: "古典" },
          { level: 3, name: "摇滚" },
        ]
  );

  let timerInput = $state(30);
// 倒计时输入的默认值：30 分钟，与「定时关机」卡片一致。
let countdownInput = $state(30);

  // 设置项直接读 props、改动即保存：设置页没有「取消」语义，改了就落盘更符合预期。
  const saveShortcut = (v: string) => onsavesettings({ floatingShortcut: v.trim() });
  const saveFeed = (v: string) => onsavesettings({ updateFeed: v.trim() });
</script>

<div class="flex h-full flex-col">
  <!-- data-tauri-drag-region：Tauri 2 用这个属性判定可拖动标题栏。
       老写法 -webkit-app-region: drag 在 WebView2 里不生效，所以必须两个都留。 -->
  <header
    class="drag-bar flex items-center justify-between border-b border-[var(--line)] px-5 py-3"
    data-tauri-drag-region
  >
    <div class="flex items-baseline gap-3" data-tauri-drag-region>
      <span class="glow-title toolbar-title" data-tauri-drag-region>EDIFIER Connect</span>
      <span class="text-[11px] text-[var(--text-dim)]" data-tauri-drag-region>Next · 0.1.0</span>
    </div>
    <div class="no-drag flex items-center gap-2">
      <button class="btn" onclick={onfloating} disabled={busy || !snap.connected}>悬浮窗</button>
      <button class="btn" onclick={onrefresh} disabled={busy || !snap.connected}>刷新</button>
      <button class="btn" onclick={ondisconnect} disabled={busy || !snap.connected}>断开</button>
      {#if isDesktop}
        <span class="ml-1 flex items-center gap-1">
          <button class="winbtn" title="最小化" aria-label="最小化" onclick={() => void appWindow.minimize()}>
            ─
          </button>
          <button
            class="winbtn"
            title={maximized ? "还原" : "最大化"}
            aria-label={maximized ? "还原" : "最大化"}
            onclick={() => void appWindow.toggleMaximize().then(syncMaximized)}
          >
            {maximized ? "❐" : "▢"}
          </button>
          <button
            class="winbtn winbtn-close"
            title="关闭"
            aria-label="关闭"
            onclick={() => void appWindow.close()}
          >
            ✕
          </button>
        </span>
      {/if}
    </div>
  </header>

  <main class="flex-1 overflow-y-auto">
    <div class="mx-auto w-full max-w-[760px] px-5 py-5 sm:px-6">
    {#if notice}
      <div class="card mb-4 border-[var(--line)] px-4 py-3 text-[13px]">{notice}</div>
    {/if}
    {#if error}
      <div class="card mb-4 border-[var(--err)] px-4 py-3 text-[13px] text-[var(--err)]">{error}</div>
    {/if}

    <!-- 正在播放（Windows 系统媒体会话 SMTC）：与耳机连接状态无关 -->
    {#if media && media.available}
      <section class="card mb-4 px-5 py-4 sm:px-6 sm:py-5">
        <div class="mb-2 flex items-center justify-between gap-3">
          <h2 class="section-title text-[15px] font-semibold tracking-[-0.01em]">正在播放</h2>
          <span class="truncate text-[11px] text-[var(--text-dim)]" title={media.sourceApp ?? ""}>
            {media.sourceApp ?? "系统媒体"}
          </span>
        </div>
        <div class="truncate text-[13px] font-semibold" title={media.title ?? ""}>
          {media.title ?? "未知标题"}
        </div>
        <div class="truncate text-[11px] text-[var(--text-dim)]">
          {media.artist ?? "未知歌手"}{media.album ? ` · ${media.album}` : ""}
        </div>
        <div class="mt-3 flex flex-wrap gap-2">
          <button
            id="btn-media-prev"
            class="pill"
            disabled={busy || !media.canPrev}
            onclick={() => onmediacontrol("previous")}>上一首</button
          >
          <button
            id="btn-media-toggle"
            class="pill"
            disabled={busy || (!media.canPlay && !media.canPause)}
            onclick={() => onmediacontrol("toggle")}>{media.playing ? "暂停" : "播放"}</button
          >
          <button
            id="btn-media-next"
            class="pill"
            disabled={busy || !media.canNext}
            onclick={() => onmediacontrol("next")}>下一首</button
          >
        </div>
        <p class="hidden-noise mt-2">来自 Windows 系统媒体会话；播放器不支持的控制会置灰。</p>
      </section>
    {/if}

    {#if !snap.connected}
      <section class="card mb-4 px-5 py-4 sm:px-6 sm:py-5">
        <div class="mb-3 flex items-center justify-between">
          <h2 class="section-title text-[15px] font-semibold tracking-[-0.01em]">搜索耳机</h2>
          <div class="flex gap-2">
            <button class="pill" onclick={onopenbluetooth}>打开蓝牙设置</button>
            <button id="btn-scan" class="btn btn-primary" onclick={onscan} disabled={scanning}>
              {scanning ? "搜索中…" : "开始搜索"}
            </button>
          </div>
        </div>
        {#if snap.wiredUsb}
          <p class="mb-3 text-[12px] leading-relaxed text-[var(--warn)]">
            已插线（USB 音频 {snap.wiredAudioFormat ?? "格式未读到"}）。本机实测该状态下耳机常会把蓝牙链路让给有线音频，
            搜索可能一个也扫不到；拔掉数据线，或先在 Windows 蓝牙设置里把耳机连上，再点「开始搜索」。
          </p>
        {/if}
        {#if devices.length === 0}
          <p class="hidden-noise">
            {scanning ? "正在监听蓝牙广播…" : "没有发现设备。请确认耳机已开机、未连接其它主机，然后重新搜索。"}
          </p>
        {:else}
          <ul class="flex flex-col gap-2">
            {#each devices as d (d.address)}
              <li class="flex items-center justify-between rounded-xl border border-[var(--line)] px-3 py-2">
                <div>
                  <div class="text-[13px]">{d.name || "(未命名设备)"}</div>
                  <div class="text-[11px] text-[var(--text-dim)]">
                    {d.address} · {d.mac ?? "无 MAC"} · {d.dialectV2 ? "协议 v2" : "协议 v1"}
                    {d.known ? "" : " · 产品库未收录"}
                  </div>
                </div>
                <button id="btn-connect" class="btn btn-primary" onclick={() => onconnect(d.address, d.mac)} disabled={busy}>连接</button>
              </li>
            {/each}
          </ul>
        {/if}
      </section>

      <!-- 我的设备（需求 11）：连上过并被记住的耳机，可一键重连或移除 -->
      <section class="card mb-4 px-5 py-4 sm:px-6 sm:py-5">
        <div class="mb-3 flex items-center justify-between">
          <h2 class="section-title text-[15px] font-semibold tracking-[-0.01em]">我的设备</h2>
          <button id="btn-support-models" class="pill" onclick={() => (showModels = !showModels)}>
            {showModels ? "收起支持型号" : "查看支持的型号"}
          </button>
        </div>
        {#if myDevices.length === 0}
          <p class="hidden-noise">还没有连接过任何耳机。首次连接成功后会自动记在这里。</p>
        {:else}
          <ul class="flex flex-col gap-2">
            {#each myDevices as d (d.mac)}
              <li class="flex items-center justify-between rounded-xl border border-[var(--line)] px-3 py-2">
                <div>
                  <div class="text-[13px]">{d.model || d.name}</div>
                  <div class="text-[11px] text-[var(--text-dim)]">
                    {d.mac}{d.model && d.name && d.name !== d.model ? ` · ${d.name}` : ""}
                  </div>
                </div>
                <div class="flex gap-2">
                  <button class="btn btn-primary" onclick={() => onconnect(d.mac, d.mac)} disabled={busy}>连接</button>
                  <!-- 配对是安卓专属能力：Android 要靠 createBond 建立 BLE 绑定；
                       Windows 侧配对由系统蓝牙设置负责（我们的 link_state 会给引导），
                       所以这里不在 Windows 上显示，避免「点了没用」。 -->
                  {#if isAndroid}
                    <button class="pill" onclick={() => onpair(d.mac)}>配对</button>
                  {/if}
                  <button class="pill" onclick={() => onforget(d.mac)}>忘记</button>
                </div>
              </li>
            {/each}
          </ul>
        {/if}

        {#if showModels}
          <div class="mt-4 border-t border-[var(--line)] pt-3">
            <input
              id="inp-model-query"
              class="w-full rounded-lg border border-[var(--line)] bg-transparent px-3 py-1.5 text-[12px] outline-none"
              placeholder="输入型号关键字，例如 W820NB / NeoBuds"
              value={modelQuery}
              oninput={(e) => {
                // 不用 bind:value：它和 oninput 谁先跑没有保证，先跑就会拿到旧值（实测丢字）。
                modelQuery = e.currentTarget.value;
                onsearchmodels(modelQuery);
              }}
            />
            {#if models.length === 0}
              <p class="hidden-noise mt-2">
                {modelQuery ? "产品库里没有匹配的型号。" : "输入关键字检索产品库（345 条）。"}
              </p>
            {:else}
              <ul class="mt-2 flex max-h-64 flex-col gap-1 overflow-auto pr-1">
                {#each models as m, i (i)}
                  <li class="flex items-center justify-between rounded-lg px-2 py-1 text-[12px] hover:bg-white/5">
                    <span>{m.name}</span>
                    <span class="text-[11px] text-[var(--text-dim)]">
                      {m.model}{m.isTws ? " · TWS" : ""}{m.hasGatt ? "" : " · 无 GATT"}
                    </span>
                  </li>
                {/each}
              </ul>
            {/if}
          </div>
        {/if}
      </section>
    {:else}
      <!-- 顶部：型号 + 电量环 -->
      <section class="card hero-card mb-5 flex items-center gap-5 px-5 py-5 sm:gap-7 sm:px-7 sm:py-6">
        <div
          class="grid h-28 w-28 shrink-0 place-items-center rounded-full"
          style="background: conic-gradient(var(--accent) {snap.batteryPercent ?? 0}%, var(--range-track) 0);"
        >
          <div class="grid h-[100px] w-[100px] place-items-center rounded-full bg-[var(--bg-card)]">
            <div class="text-center">
              <div class="num text-2xl font-semibold tracking-[-0.03em]">{pct(snap.batteryPercent)}</div>
              <div class="mt-0.5 text-[11px] text-[var(--text-dim)]">{snap.charging ? "充电中" : "电量"}</div>
            </div>
          </div>
        </div>
        <div class="min-w-0 flex-1">
          <div class="truncate text-lg font-semibold tracking-[-0.02em] sm:text-xl">{dash(snap.model)}</div>
          <div class="mt-1.5 text-[11px] text-[var(--text-dim)]">
            {snap.dialectV2 ? "协议 v2（appCode 分帧）" : "协议 v1"} · ANC 组号 {snap.ancGroup ?? "未知"}
          </div>
          {#if snap.twsLeft !== null || snap.twsRight !== null || snap.boxBattery !== null}
            <div class="mt-3 flex flex-wrap gap-2 text-[11px] text-[var(--text-dim)]">
              <span class="meta-chip">左 {pct(snap.twsLeft)}</span>
              <span class="meta-chip">右 {pct(snap.twsRight)}</span>
              <span class="meta-chip">盒 {pct(snap.boxBattery)}</span>
            </div>
          {/if}
        </div>
      </section>

      <!-- 降噪 -->
      <section class="card mb-4 px-5 py-4 sm:px-6 sm:py-5">
        <div class="mb-2 flex items-center justify-between">
          <h2 class="section-title text-[15px] font-semibold tracking-[-0.01em]">
            降噪模式
            <span class="ml-2 text-[11px] font-normal text-[var(--text-dim)]">
              当前：{snap.ancName ?? (snap.ancLevel === null ? "未知" : "档位 " + snap.ancLevel)}
            </span>
          </h2>
          {#if !snap.supportsAnc}
            <span class="text-[11px] text-[var(--warn)]">该型号未报告支持降噪</span>
          {/if}
        </div>
        <div class="flex flex-wrap gap-2">
          {#each snap.ancModes as mode (mode.level)}
            <button
              class="pill"
              class:active={snap.ancLevel === mode.level}
              disabled={busy || !snap.supportsAnc}
              onclick={() => onsetanc(mode.level, mode.adjustableGain ? ancGain : null)}
            >
              {mode.name}
            </button>
          {/each}
        </div>
        {#if gainMode && snap.ancLevel === gainMode.level}
          <div class="mt-3 flex items-center gap-3">
            <span class="text-[11px] text-[var(--text-dim)]">{gainMode.name}增益</span>
            <input
              class="grow accent-[var(--accent)]"
              type="range"
              min="0"
              max="31"
              step="1"
              value={ancGain}
              disabled={busy}
              oninput={(e) => (ancGain = Number(e.currentTarget.value))}
              onchange={() => onsetanc(gainMode.level, ancGain)}
            />
            <span class="num w-6 text-right text-[11px]">{ancGain}</span>
          </div>
        {/if}
        <p class="hidden-noise mt-2">
          档位名取自官方组表（组 {snap.ancGroup ?? "?"}），只列出该组真实支持的档位。
        </p>
      </section>

      <!-- 音效 -->
      <section class="card mb-4 px-5 py-4 sm:px-6 sm:py-5">
        <h2 class="section-title mb-3 text-[15px] font-semibold tracking-[-0.01em]">
          音效预设
          <span class="ml-2 text-[11px] font-normal text-[var(--text-dim)]">
            当前：{snap.eqName ?? (snap.eqLevel === null ? "未知" : "档位 " + snap.eqLevel)}
          </span>
        </h2>
        <div class="flex flex-wrap gap-2">
          {#each snap.eqPresets as p (p.level)}
            <button
              class="pill"
              class:active={snap.eqLevel === p.level}
              disabled={busy}
              onclick={() => onseteq(p.level)}
            >
              {p.name}
            </button>
          {/each}
        </div>
      </section>

      <!-- 游戏/低延迟 + 风噪（只在设备自报的能力位为真时出现） -->
      {#if snap.supportsGameMode || snap.supportsWindNoise}
        <section class="card mb-4 px-5 py-4 sm:px-6 sm:py-5">
          <h2 class="section-title mb-3 text-[15px] font-semibold tracking-[-0.01em]">游戏与风噪</h2>
          <div class="flex flex-col gap-2">
            {#if snap.supportsGameMode}
              {#if snap.gameGroup === null}
                <div class="flex items-center justify-between text-[13px]">
                  <span>游戏模式（低延迟）</span>
                  <span class="text-[11px] text-[var(--text-dim)]">正在读取设备状态…</span>
                </div>
              {:else if snap.gameGroup !== 0}
                <div class="text-[12px] leading-relaxed text-[var(--text-dim)]">
                  游戏模式：该机型使用场景模式组 {snap.gameGroup}，当前版本还没有这张场景表，未提供切换。
                </div>
              {:else}
                <label class="settings-row flex min-h-9 items-center justify-between gap-4 text-[13px]">
                  <span>游戏模式（低延迟）</span>
                  <input
                    id="chk-game-mode"
                    type="checkbox"
                    checked={snap.gameOn ?? false}
                    disabled={busy || snap.gameOn === null}
                    onchange={(e) => onsetgamemode(e.currentTarget.checked)}
                  />
                </label>
              {/if}
            {/if}
            {#if snap.supportsWindNoise}
              <label class="settings-row flex min-h-9 items-center justify-between gap-4 text-[13px]">
                <span>风噪抑制</span>
                <input
                  id="chk-wind-noise"
                  type="checkbox"
                  checked={snap.windNoiseOn ?? false}
                  disabled={busy}
                  onchange={(e) => onsetwindnoise(e.currentTarget.checked)}
                />
              </label>
            {/if}
          </div>
          <p class="hidden-noise mt-2">
            开关是否出现由设备自报的 0xD8 能力位决定；不支持时不发送任何命令。
          </p>
        </section>
      {/if}

      <!-- 设备信息：只读，来自 0xC9 / 0xC6 回包 -->
      <section class="card mb-4 px-5 py-4 sm:px-6 sm:py-5">
        <div class="mb-2 flex items-center justify-between">
          <h2 class="section-title text-[15px] font-semibold tracking-[-0.01em]">设备信息</h2>
          <button id="btn-refresh-device-info" class="pill" onclick={onrefreshdeviceinfo} disabled={busy}>
            刷新
          </button>
        </div>
        <div class="grid grid-cols-2 gap-3 text-[13px]">
          <div class="info-tile">
            <div class="text-[11px] text-[var(--text-dim)]">设备名（0xC9）</div>
            <div class="mt-1 truncate">{snap.deviceName ?? "未读到"}</div>
          </div>
          <div class="info-tile">
            <div class="text-[11px] text-[var(--text-dim)]">固件版本（0xC6）</div>
            <div class="num mt-1">{snap.firmwareVersion ?? "未读到"}</div>
          </div>
        </div>
      </section>

      <!-- 开机预设（需求 5） -->
      <section class="card mb-4 px-5 py-4 sm:px-6 sm:py-5">
        <div class="mb-2 flex items-center justify-between">
          <h2 class="section-title text-[15px] font-semibold tracking-[-0.01em]">开机预设</h2>
          <label class="flex items-center gap-2 text-[12px] text-[var(--text-dim)]">
            <input
              type="checkbox"
              checked={preset.enabled}
              onchange={(e) => onsavepreset({ ...preset, enabled: e.currentTarget.checked })}
            />
            启用
          </label>
        </div>
        <div class="flex flex-wrap items-center gap-2">
          <span class="text-[12px] text-[var(--text-dim)]">降噪</span>
          {#each presetAncOptions as mode (mode.level)}
            <button
              class="pill"
              class:active={preset.ancLevel === mode.level}
              disabled={!preset.enabled}
              onclick={() => onsavepreset({ ...preset, ancLevel: mode.level })}
            >
              {mode.name}
            </button>
          {/each}
          <span class="text-[12px] text-[var(--text-dim)]">音效</span>
          {#each presetEqOptions as p (p.level)}
            <button
              class="pill"
              class:active={preset.eqLevel === p.level}
              disabled={!preset.enabled}
              onclick={() => onsavepreset({ ...preset, eqLevel: p.level })}
            >
              {p.name}
            </button>
          {/each}
        </div>
        <label class="mt-3 flex items-center gap-2 text-[12px]">
          <input
            type="checkbox"
            checked={preset.lockAnc}
            disabled={!preset.enabled || preset.ancLevel === null}
            onchange={(e) => onsavepreset({ ...preset, lockAnc: e.currentTarget.checked })}
          />
        <div class="mt-3">
          <div class="label text-[11px] text-[var(--text-dim)]">LDAC 档位（连上后自动套用）</div>
          <div class="mt-1 flex flex-wrap gap-2">
            {#each [{ v: null, t: "不改变" }, { v: 2, t: "最高音质" }, { v: 1, t: "标准音质" }, { v: 0, t: "关闭" }] as opt (String(opt.v))}
              <button
                class="pill"
                class:active={preset.ldacMode === opt.v}
                disabled={!preset.enabled}
                onclick={() => onsavepreset({ ...preset, ldacMode: opt.v })}
              >{opt.t}</button>
            {/each}
          </div>
          <p class="mt-1 text-[11px] text-[var(--text-dim)]">
            只改耳机侧档位。Windows 侧能不能真走 LDAC 由系统 A2DP 驱动决定，见下方「解码与采样率」。
          </p>
        </div>
          锁定降噪档位（在耳机上切走会自动改回）
        </label>
        <p class="hidden-noise mt-2">
          连接后自动套用；降噪档位语义随机型 ANC 组表变化，这里用档位序号。
        </p>
      </section>

      <!-- 定时关机 -->      <section class="card mb-4 px-5 py-4 sm:px-6 sm:py-5">
        <div class="mb-2 flex items-center justify-between">
          <h2 class="section-title text-[15px] font-semibold tracking-[-0.01em]">定时关机</h2>
          <span class="text-[12px] text-[var(--text-dim)]">
            当前：{snap.timeOffMinutes === null ? "未设置" : `${snap.timeOffMinutes} 分钟`}
          </span>
        </div>
        <div class="flex flex-wrap items-center gap-2">
          <input
            class="no-drag w-24 rounded-lg border border-[var(--line)] bg-transparent px-3 py-1.5 text-[13px]"
            type="number"
            min="1"
            max="1440"
            bind:value={timerInput}
            aria-label="定时关机分钟数"
          />
          <button class="btn" onclick={() => onsettimer(timerInput)} disabled={busy}>设置</button>
          <button class="btn" onclick={oncanceltimer} disabled={busy || snap.timeOffMinutes === null}>取消</button>
          {#if !snap.supportsTimerShutdown}
            <span class="text-[11px] text-[var(--warn)]">该型号未报告支持定时关机</span>
          {/if}
        </div>
      </section>

      <!-- 倒计时关机（软件实现）：本机计时，到点发 0xCE -->
      <section class="card mb-4 px-5 py-4 sm:px-6 sm:py-5">
        <div class="mb-2 flex items-center justify-between">
          <h2 class="section-title text-[15px] font-semibold tracking-[-0.01em]">倒计时关机</h2>
          <span class="text-[12px] text-[var(--text-dim)]">
            {snap.countdownLabel === null ? "未在计时" : `剩余 ${snap.countdownLabel}`}
          </span>
        </div>
        <div class="flex flex-wrap items-center gap-2">
          <input
            class="no-drag w-24 rounded-lg border border-[var(--line)] bg-transparent px-3 py-1.5 text-[13px]"
            type="number"
            min="1"
            max="720"
            bind:value={countdownInput}
            aria-label="倒计时分钟数"
          />
          <button id="btn-countdown" class="btn" onclick={() => onsetcountdown(countdownInput)} disabled={busy || !snap.connected}>
            开始倒计时
          </button>
          <button class="btn" onclick={oncancelcountdown} disabled={busy || snap.countdownSecs === null}>取消</button>
        </div>
        <p class="hidden-noise mt-2">
          由本机计时，到点发软关机命令（0xCE）。设备自带的定时关单位未确证，所以这条走客户端实现。
        </p>
      </section>

      <!-- 开关 -->
      <section class="card mb-4 px-5 py-4 sm:px-6 sm:py-5">
        <h2 class="section-title mb-3 text-[15px] font-semibold tracking-[-0.01em]">功能开关</h2>
        <div class="flex flex-col gap-2">
          <label class="settings-row flex min-h-9 items-center justify-between gap-4 text-[13px]">
            <span>
              入耳检测
              {#if !snap.supportsInEar}
                <!-- 灰掉必须给理由：否则用户会以为是自己点不动，而不是设备不支持。 -->
                <span class="ml-1 text-[11px] text-[var(--text-dim)]">（该机型未声明支持）</span>
              {/if}
            </span>
            <input
              type="checkbox"
              checked={snap.inEarOn ?? false}
              disabled={busy || !snap.supportsInEar}
              onchange={(e) => ontoggleinear(e.currentTarget.checked)}
            />
          </label>
          <label class="settings-row flex min-h-9 items-center justify-between gap-4 text-[13px]">
            <span>
              双设备连接
              {#if !snap.supportsOneToTwo}
                <!-- 能力位 0xD8[20] bit7 为 false：本机 W820NB 就是这种，
                     旧版仍给出开关，按下去设备根本不响应。 -->
                <span class="ml-1 text-[11px] text-[var(--text-dim)]">（该机型未声明支持）</span>
              {/if}
            </span>
            <input
              type="checkbox"
              checked={snap.oneToTwoOn ?? false}
              disabled={busy || !snap.supportsOneToTwo}
              onchange={(e) => ontoggleonetotwo(e.currentTarget.checked)}
            />
          </label>
        </div>
      </section>

      <!-- 解码器与采样率（协议侧 0x91/0x48 + Windows 端点交叉核对） -->
      <section class="card mb-4 px-5 py-4 sm:px-6 sm:py-5">
        <h2 class="section-title mb-3 text-[15px] font-semibold tracking-[-0.01em]">解码与采样率</h2>
        {#if snap.wiredUsb}
          <!-- 需求 3：插线可观测。2026-10-23 真机验收：插线时控制通道（自定义 SPP/BLE）
               依然在线，ANC/EQ 写入生效、60 s 掉链 0 次，所以这里**只报事实**，
               不再传播「插线就控不了」这个已被推翻的说法。 -->
          <div class="mb-2 rounded-lg border border-[var(--line)] px-3 py-2 text-[12px]">
            <span class="font-semibold">已插线（USB 音频 {snap.wiredAudioFormat ?? "格式未读到"}）</span>
            <div class="mt-1 text-[var(--text-dim)]">
              音频走 USB 端点，控制仍走蓝牙（已实测可用）。若这时连不上，通常是耳机没在广播或刚切过编码，
              重新搜索一次即可。
            </div>
          </div>
        {/if}
        <div class="flex gap-3 text-[12px] text-[var(--text-dim)]">
          <span class:!text-[var(--ok)]={snap.supportsLdac}>LDAC {snap.supportsLdac ? "支持" : "不支持"}</span>
          <span class:!text-[var(--ok)]={snap.supportsLhdc}>LHDC {snap.supportsLhdc ? "支持" : "不支持"}</span>
          {#if snap.hdGroup !== null}
            <span>档位组 {snap.hdGroup}</span>
          {/if}
        </div>
        <div class="mt-3 grid grid-cols-2 gap-3">
          <div class="rounded-lg border border-[var(--line)] px-3 py-2">
            <div class="text-[11px] text-[var(--text-dim)]">耳机自报档位（0x91）</div>
            <div class="num mt-1 text-sm font-bold">{snap.hdSampleRate ?? "未读到"}</div>
          </div>
          <div class="rounded-lg border border-[var(--line)] px-3 py-2">
            <div class="text-[11px] text-[var(--text-dim)]">
              {#if isAndroid}
                系统 A2DP 端点（Android）
              {:else}
                Windows 端点格式
              {/if}
            </div>
            <div class="mt-1 text-sm">
              {#if isAndroid}
                {codec?.endpoint || "未读到端点名"}
              {:else}
                {snap.audioFormat ?? "未读到"}
              {/if}
            </div>
            {#if isAndroid && codec && codec.sampleRates.length > 0}
              <div class="text-[11px] text-[var(--text-dim)]">
                支持 {codec.sampleRates.map((r) => `${r / 1000} kHz`).join(" / ")}
              </div>
            {:else if snap.sampleRateHz !== null}
              <div class="text-[11px] text-[var(--text-dim)]">{snap.sampleRateHz} Hz</div>
            {/if}
          </div>
        </div>
        <!-- 系统 A2DP 编码清单是 Android 专属（读 BluetoothCodecStatus）；
             Windows 不公开这套 API，所以整块都不在 Windows 上出现。 -->
        {#if isAndroid && codec?.available}
          <div class="mt-3 rounded-lg border border-[var(--line)] px-3 py-2">
            <div class="text-[11px] text-[var(--text-dim)]">系统协商出的可用编码</div>
            <div class="mt-1 text-sm">
              {codec.supportedCodecs.length > 0 ? codec.supportedCodecs.join(" · ") : "系统未报告"}
            </div>
            {#if codec.connectedDevices.length > 0}
              <div class="text-[11px] text-[var(--text-dim)]">
                已连接：{codec.connectedDevices.join("、")}
              </div>
            {/if}
            <p class="mt-1 text-[11px] text-[var(--text-dim)]">{codec.note}</p>
          </div>
        {/if}
        {#if snap.supportsLdac}
          <div class="mt-3">
            <div class="text-[11px] text-[var(--text-dim)]">
              LDAC 档位{snap.ldacMode ? `（当前：${snap.ldacMode}）` : ""}
            </div>
            <div class="mt-1 flex gap-2">
              {#each [{ v: 1, t: "标准音质" }, { v: 2, t: "最高音质" }, { v: 0, t: "关闭" }] as opt (opt.v)}
                <button class="pill" disabled={busy} onclick={() => onsetldac(opt.v)}>{opt.t}</button>
              {/each}
            </div>
            <div class="mt-3 rounded-lg border border-[var(--line)] px-3 py-2">
              <div class="text-[11px] text-[var(--text-dim)]">Windows 侧（决定实际传输编码）</div>
              <ul class="mt-1 list-inside list-disc text-[12px]">
                <li>系统版本：{stack?.windowsBuild ?? "未读到"}</li>
                <li>
                  A2DP 驱动：{stack?.endpointDriverService ?? "未读到"}
                  {#if stack?.endpointDriverInf}<span class="text-[var(--text-dim)]">（{stack.endpointDriverInf}）</span>{/if}
                </li>
                <li>
                  第三方蓝牙音频驱动：
                  {#if stack && stack.thirdPartyDrivers.length > 0}
                    {stack.thirdPartyDrivers.join("、")}
                  {:else}
                    未检测到
                  {/if}
                </li>
                <li>A2DP 端点格式：{stack?.endpointFormat ?? snap.audioFormat ?? "未读到"}</li>
              </ul>
              <div class="mt-2 flex gap-2">
                <button class="pill" onclick={onrefreshstack}>重新检测</button>
                <button class="pill" onclick={onopensettings}>打开声音设置</button>
                <button class="pill" onclick={onopenbluetooth}>打开蓝牙设置</button>
              </div>
              {#if snap.supportsLdac && snap.ldacMode && snap.ldacMode !== "关闭"}
                {#if snap.sampleRateHz !== null && snap.sampleRateHz < 96000}
                  <p class="mt-2 text-[12px] text-[var(--warn)]">
                    耳机侧已设为「{snap.ldacMode}」，但系统端点只有 {snap.sampleRateHz} Hz。
                    这通常意味着系统侧仍在走 SBC / AAC（Windows 自带栈不支持 LDAC），
                    耳机的高清档位此时没有实际生效。
                  </p>
                {:else if snap.sampleRateHz !== null}
                  <p class="mt-2 text-[12px] text-[var(--ok)]">
                    系统端点 ≥96 kHz，与高清编码相符。这是**推断**：Windows 不公开实际协商的编解码器，
                    只能说「不矛盾」，不能说「已确认在走 LDAC」。
                  </p>
                {/if}
              {/if}
              {#if stack?.inboxA2dpStack}
                <p class="mt-2 text-[12px] text-[var(--warn)]">
                  系统当前在用微软自带蓝牙音频栈（{stack.endpointDriverService}），它只支持 SBC / AAC，
                  <strong>不支持 LDAC</strong>。要在这台 Windows 上真正走 LDAC，必须装支持 LDAC 的第三方
                  A2DP 驱动（例如 Alternative A2DP Driver），然后在驱动里把编码选成 LDAC 并确认采样率 ≥96 kHz。
                  装好后点下面的「重新检测」，这里会变成第三方驱动名。
                </p>
              {/if}
              {#if !stack || stack.thirdPartyDrivers.length === 0}
                <p class="hidden-noise mt-2">
                  Windows 自带的蓝牙音频栈只走 SBC / AAC；要在 Windows 上真正用 LDAC，需要装支持 LDAC 的
                  第三方 A2DP 驱动（例如 Alternative A2DP Driver）。上面这组按钮改的是**耳机侧**档位，
                  系统侧编码由驱动决定，所以两者都要对得上才算「在用 LDAC」。
                </p>
              {/if}
            </div>
          </div>
        {/if}
        <p class="hidden-noise mt-2">
          「耳机自报档位」来自蓝牙协议 0x91（组表见
          ProtocolConfigurations.getHighDefinitionAudioCodec），是设备支持的编码/采样率档；
          右边那条来自 Windows 音频端点{#if snap.audioDevice}（{snap.audioDevice}）{/if}，
          是系统侧格式。两者不一致属正常，不要互相覆盖。
        </p>
      </section>

      <div class="flex justify-end">
        <button class="btn" style="border-color: var(--err); color: var(--err);" onclick={onshutdown} disabled={busy}>
          耳机软关机
        </button>
      </div>
    {/if}

    <!-- 设置（需求 8 快捷键 / 需求 14 升级渠道）：未连接时也可改 -->
    <section class="card mb-4 px-5 py-4 sm:px-6 sm:py-5">
      <h2 class="section-title mb-3 text-[15px] font-semibold tracking-[-0.01em]">设置</h2>

      <label class="mb-3 block text-[13px] text-[var(--text-dim)]">
        悬浮窗全局快捷键
        <input
          class="field mt-1 w-full"
          value={settings.floatingShortcut}
          onchange={(e) => saveShortcut(e.currentTarget.value)}
          placeholder="Ctrl+Alt+E"
        />
      </label>

      <label class="mb-3 block text-[13px] text-[var(--text-dim)]">
        升级源地址（GitHub Release 或自建清单，留空表示未配置）
        <input
          class="field mt-1 w-full"
          value={settings.updateFeed}
          onchange={(e) => saveFeed(e.currentTarget.value)}
          placeholder="https://api.github.com/repos/<你>/<仓库>/releases/latest"
        />
      </label>

      <!-- 需求 15：主题（深色/浅色/跟随系统）。三档都存后端，重启后保持。 -->
      <div class="mb-3 text-[12px] text-[var(--text-dim)]">
        主题
        <div class="mt-1 flex gap-2">
          {#each [{ id: "dark", label: "深色" }, { id: "light", label: "浅色" }, { id: "system", label: "跟随系统" }] as opt (opt.id)}
            <button
              id={`btn-theme-${opt.id}`}
              class="btn px-3 py-1 text-[12px]"
              class:active={settings.theme === opt.id}
              onclick={() => onsavesettings({ theme: opt.id as Settings["theme"] })}
            >
              {opt.label}
            </button>
          {/each}
        </div>
      </div>

      <!-- 需求 16：右下角型号水印开关。默认开（需求本身就是「要有水印」）。 -->
      <label class="settings-row mb-3 flex items-center justify-between gap-4 text-[13px] text-[var(--text-dim)]">
        <span>
          右下角型号水印
          {#if !snap.model}
            <span class="ml-1 text-[11px]">（未连接时无水印可显示）</span>
          {/if}
        </span>
        <input
          id="chk-watermark"
          type="checkbox"
          checked={settings.watermark}
          onchange={(e) => onsavesettings({ watermark: e.currentTarget.checked })}
        />
      </label>

      <!-- 开机自启与连接策略：都存后端 settings；Windows 的自启写 HKCU\...\Run（值名 EDC-Next）。 -->
      <label class="settings-row mb-3 flex items-center justify-between gap-4 text-[13px] text-[var(--text-dim)]">
        <span>
          开机自启动
          <span class="ml-1 text-[11px]">{isDesktop ? "（写注册表 Run 项）" : "（安卓不支持）"}</span>
        </span>
        <input
          id="chk-autostart"
          type="checkbox"
          checked={launchAtStartup}
          onchange={(e) => onautostart(e.currentTarget.checked)}
        />
      </label>
      <label class="settings-row mb-3 flex items-center justify-between gap-4 text-[13px] text-[var(--text-dim)]">
        <span>
          启动时自动连接上次的耳机
          {#if !settings.knownDevices.length}
            <span class="ml-1 text-[11px]">（还没有连过的耳机）</span>
          {/if}
        </span>
        <input
          id="chk-auto-connect"
          type="checkbox"
          checked={settings.autoConnectLast}
          onchange={(e) => onsavesettings({ autoConnectLast: e.currentTarget.checked })}
        />
      </label>
      <label class="settings-row mb-3 flex items-center justify-between gap-4 text-[13px] text-[var(--text-dim)]">
        <span>
          连接后自动切「标准」模式
          <span class="ml-1 text-[11px]">（关掉则保持耳机原本的档位）</span>
        </span>
        <input
          id="chk-auto-standard"
          type="checkbox"
          checked={settings.autoStandardOnConnect}
          onchange={(e) => onsavesettings({ autoStandardOnConnect: e.currentTarget.checked })}
        />
      </label>

      <p class="mb-2 text-[11px] text-[var(--text-dim)]">
        当前版本 {updateInfo?.currentVersion ?? "—"} ·
        {#if updateInfo?.configured}
          升级源已配置（{updateInfo.feedUrl}）
        {:else}
          升级源未配置：填了 https 地址并保存后才能检查更新
        {/if}
      </p>

      <p class="mb-2 text-[11px] text-[var(--text-dim)]">
        发布方式二选一：① GitHub 发 Release，把上面的地址换成
        <code class="text-[var(--accent)]">https://api.github.com/repos/&lt;owner&gt;/&lt;repo&gt;/releases/latest</code>
        （资产里要有 .exe/.msi，且 GitHub 给出 sha256 digest）；② 自己托管一份
        <code class="text-[var(--accent)]">latest.json</code>，字段 version、notes、windows（含
        url 与 sha256）。
        只接受 https，缺 sha256 一律拒绝安装。
      </p>

      <!-- 需求 10：常驻通知是安卓专属能力；Windows 版不出现这块（用户要求两版别混）。 -->
      {#if isAndroid}
        <div class="mb-3 rounded-lg border border-[var(--line)] px-3 py-2">
          <div class="text-[12px] text-[var(--text-dim)]">常驻通知（安卓版）</div>
          <p class="mt-1 text-[11px] text-[var(--text-dim)]">
            开启后，通知栏里可以直接切降噪档位，并显示耳机采样率。
          </p>
          <div class="mt-2 flex gap-2">
            <button id="btn-notif-on" class="pill" onclick={() => onsetnotification(true)} disabled={busy}>
              开启通知
            </button>
            <button id="btn-notif-off" class="pill" onclick={() => onsetnotification(false)} disabled={busy}>
              关闭通知
            </button>
          </div>
        </div>
      {/if}

      <div class="flex flex-wrap items-center gap-2">
        <button
          id="btn-check-update"
          class="pill"
          onclick={oncheckupdate}
          disabled={updateBusy}>检查更新</button
        >
        {#if available}
          <button
            id="btn-install-update"
            class="pill"
            onclick={oninstallupdate}
            disabled={updateBusy}>下载并安装 {available.version}</button
          >
        {/if}
      </div>

      {#if available?.notes}
        <p class="mt-2 whitespace-pre-wrap text-[11px] text-[var(--text-dim)]">{available.notes}</p>
      {/if}
      {#if updateMsg}
        <p id="update-msg" class="mt-2 text-[11px] text-[var(--accent)]">{updateMsg}</p>
      {/if}
      <p class="mt-2 text-[11px] text-[var(--text-dim)]">
        安装包只从 https 下载，并且必须与清单里的 sha256 一致才会启动安装；校验不通过会删掉文件。
      </p>
    </section>
    </div>
  </main>

  <!-- 需求 16：耳机型号水印，固定右下角。
       三条硬性约束，改动时别破：①`pointer-events-none`——水印不能挡住下面任何可点元素；
       ②`select-none`——不能干扰复制正文；③只在拿到型号时显示，未连接不占位也不显示
       「未知设备」这种噪音。 -->
  {#if settings.watermark && snap.model}
    <div
      id="model-watermark"
      class="pointer-events-none fixed bottom-2 right-3 select-none text-right text-[11px] leading-tight opacity-15"
      aria-hidden="true"
      title="耳机型号水印（可在设置里关闭）"
    >
      {snap.model}
      {#if snap.connected}
        <div class="text-[10px]">EDIFIER Connect Next</div>
      {/if}
    </div>
  {/if}
</div>








