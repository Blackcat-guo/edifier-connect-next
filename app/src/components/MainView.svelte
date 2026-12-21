<script lang="ts">
  import { onMount } from "svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import * as api from "../lib/api";
  import type { FoundDevice, MediaSessionInfo, Settings, StateDto, UpdateInfo } from "../lib/types";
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
    onseek,
    volume,
    onvolume,
    onmute,
    onsetanc,
    onseteq,
  onopensettings,
  onopenbluetooth,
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
    onfloatsize,
    launchAtStartup,
    onautostart,
    background,
    onimportbackground,
    onclearbackground,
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
    /// 跳转播放位置（毫秒），进度条拖动用。
    onseek: (positionMs: number) => void;
    /// 系统音量（WASAPI 默认渲染端点）；null = 还没读到。
    volume: import("../lib/types").VolumeInfo | null;
    /// 设系统音量（0.0 – 1.0）。
    onvolume: (level: number) => void;
    /// 静音开关。
    onmute: () => void;
    /// 切档；第二个参数只有「可调增益」档位才用得上（0..31），其它档位传 null。
    onsetanc: (level: number, progress: number | null) => void;
    /// 切窗口模式：mini 与主窗互斥，只显示一个。
    onwindowmode: (mode: "main" | "floating") => void;
    onfloatsize: (width: number, height: number) => void;
    /// 主窗背景图 data URL；null 表示不用背景图。
    background: string | null;
    /// 导入背景图：`which` 决定写主窗还是悬浮窗的字段，`path` 是用户选的本地文件。
    onimportbackground: (which: "main" | "floating", path: string) => void;
    /// 清掉某个窗口的背景图。
    onclearbackground: (which: "main" | "floating") => void;
    /// 开机自启的**真实**状态（读注册表，不信配置文件）。
    launchAtStartup: boolean;
    onautostart: (enabled: boolean) => void;
    onseteq: (level: number) => void;
  /// 打开系统声音设置（第三方 A2DP 驱动的核对入口）。
  onopensettings: () => void;
  onopenbluetooth: () => void;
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
          { level: 3, name: "环境声模式", adjustableGain: true },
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

  // 倒计时显示不能只等后端推送：后端只在有设备更新时发新快照，
  // 耳机安静的时候（没在播歌、没人按键）`countdownLabel` 会一直停在旧值。
  // 这里把「最近一次收到的剩余秒数」当锚点，本地每秒往后推算，只影响显示。
  let countdownAnchor = $state<{ base: number; at: number } | null>(null);
  $effect(() => {
    const s = snap.countdownSecs;
    countdownAnchor = s === null || s === undefined ? null : { base: s, at: Date.now() };
  });

  let clockTick = $state(0);
  $effect(() => {
    if (!countdownAnchor) return;
    const id = setInterval(() => (clockTick += 1), 1000);
    return () => clearInterval(id);
  });

  const countdownLeft = $derived.by(() => {
    void clockTick;
    if (!countdownAnchor) return null;
    const elapsed = Math.floor((Date.now() - countdownAnchor.at) / 1000);
    const left = Math.max(0, countdownAnchor.base - elapsed);
    const mm = String(Math.floor(left / 60)).padStart(2, "0");
    const ss = String(left % 60).padStart(2, "0");
    return `${mm}:${ss}`;
  });

  // 设置项直接读 props、改动即保存：设置页没有「取消」语义，改了就落盘更符合预期。
  const saveShortcut = (v: string) => onsavesettings({ floatingShortcut: v.trim() });
  const saveFeed = (v: string) => onsavesettings({ updateFeed: v.trim() });

  /// 进度条正在拖动时的临时位置（毫秒）；null = 没在拖，显示真实位置。
  let dragPos = $state<number | null>(null);

  /// 毫秒 → `m:ss`。
  const fmtMs = (ms: number) => {
    const total = Math.max(0, Math.round(ms / 1000));
    const m = Math.floor(total / 60);
    const s = total % 60;
    return `${m}:${String(s).padStart(2, "0")}`;
  };

  // ── 多快捷键（用户 2026-12-21 第 7 条）──────────────────────────────────────
  // 动作清单与后端 `settings::SHORTCUT_ACTIONS` 一一对应；两处不同步会被后端校验拒绝。
  const SHORTCUT_ACTIONS: Array<{ id: string; label: string }> = [
    { id: "toggle-floating", label: "显示/隐藏悬浮窗" },
    { id: "show-main", label: "显示主窗口" },
    { id: "reconnect", label: "重新连接耳机" },
    { id: "anc-1", label: "模式：标准" },
    { id: "anc-2", label: "模式：降噪" },
    { id: "anc-3", label: "模式：环境声" },
    { id: "eq-0", label: "音效：经典" },
    { id: "eq-1", label: "音效：流行" },
    { id: "eq-2", label: "音效：古典" },
    { id: "eq-3", label: "音效：摇滚" },
    { id: "game-mode", label: "游戏模式开关" },
    { id: "media-toggle", label: "播放/暂停" },
    { id: "media-next", label: "下一首" },
    { id: "media-prev", label: "上一首" },
    { id: "shutdown", label: "立即关机" },
    { id: "toggle-theme", label: "深色/浅色切换" },
  ];
  let newShortcutAction = $state("media-next");
  let newShortcutAccel = $state("");
  let bgPaths = $state<Record<string, string>>({ main: "", floating: "" });

  const actionLabel = (id: string) =>
    SHORTCUT_ACTIONS.find((a) => a.id === id)?.label ?? id;

  /// 已经绑过的动作不再出现在下拉里，避免「同一动作绑两次」被后端拒绝。
  const availableShortcutActions = $derived(
    SHORTCUT_ACTIONS.filter((a) => !settings.shortcuts.some((b) => b.action === a.id)),
  );

  function addShortcut() {
    const accel = newShortcutAccel.trim();
    if (!accel) return;
    const action = newShortcutAction;
    if (settings.shortcuts.some((b) => b.action === action)) return;
    onsavesettings({ shortcuts: [...settings.shortcuts, { action, accelerator: accel }] });
    newShortcutAccel = "";
  }

  function removeShortcut(index: number) {
    const next = settings.shortcuts.slice();
    next.splice(index, 1);
    onsavesettings({ shortcuts: next });
  }

  // ── 音乐播放器识别（第 8 轮，用户 2026-12-21）────────────────────────────────
  /// 当前通过 SMTC 检测到的播放器会话。
  let playerSessions = $state<MediaSessionInfo[]>([]);

  async function scanPlayers() {
    if (isAndroid) return;
    try {
      playerSessions = await api.listMediaSessions();
    } catch (e) {
      console.warn("枚举媒体会话失败", e);
      playerSessions = [];
    }
  }
  onMount(() => {
    void scanPlayers();
  });

  /// 下拉候选：检测到的播放器（按 AUMID 去重）+ 已保存但当前没运行的那个。
  const playerOptions = $derived.by(() => {
    const seen = new Set<string>();
    const out: Array<{ id: string; label: string }> = [];
    for (const s of playerSessions) {
      if (!s.sourceApp || seen.has(s.sourceApp)) continue;
      seen.add(s.sourceApp);
      out.push({ id: s.sourceApp, label: s.label });
    }
    if (settings.preferredPlayer && !seen.has(settings.preferredPlayer)) {
      out.push({ id: settings.preferredPlayer, label: `已指定：${settings.preferredPlayer}` });
    }
    return out;
  });
</script>

<div class="flex h-full flex-col">
  <!-- data-tauri-drag-region：Tauri 2 用这个属性判定可拖动标题栏。
       老写法 -webkit-app-region: drag 在 WebView2 里不生效，所以必须两个都留。 -->
  <header
    class="drag-bar flex items-center justify-between border-b border-[var(--line)] px-5 py-3"
    data-tauri-drag-region
  >
    <div class="flex items-center gap-3" data-tauri-drag-region>
      <img
        src="/logo.svg"
        alt=""
        aria-hidden="true"
        class="h-7 w-7 shrink-0 rounded-[7px]"
        data-tauri-drag-region
      />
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

        <!-- 进度条（可拖动跳转） -->
        <div class="mt-3 flex items-center gap-2">
          <span class="num w-10 text-[11px] text-[var(--text-dim)]">{fmtMs(dragPos ?? media.positionMs ?? 0)}</span>
          <input
            id="main-media-progress"
            type="range"
            class="vol-slider flex-1"
            min="0"
            max={media.durationMs ?? 0}
            step="1000"
            value={dragPos ?? media.positionMs ?? 0}
            disabled={!media.durationMs}
            aria-label="播放进度"
            oninput={(e) => (dragPos = Number(e.currentTarget.value))}
            onchange={(e) => {
              const v = Number(e.currentTarget.value);
              dragPos = null;
              onseek(v);
            }}
          />
          <span class="num w-10 text-right text-[11px] text-[var(--text-dim)]">{fmtMs(media.durationMs ?? 0)}</span>
        </div>

        <!-- 系统音量（WASAPI 默认渲染端点）：SMTC 没有播放器级音量，改的是耳机听到的响度 -->
        <div class="mt-2 flex items-center gap-2">
          <button
            id="btn-main-mute"
            class="pill"
            title={volume?.muted ? "取消静音" : "静音"}
            aria-label={volume?.muted ? "取消静音" : "静音"}
            onclick={onmute}>{volume?.muted ? "🔇" : "🔊"}</button
          >
          <input
            id="main-volume"
            type="range"
            class="vol-slider flex-1"
            min="0"
            max="100"
            step="1"
            value={Math.round((volume?.level ?? 0) * 100)}
            disabled={!volume}
            aria-label="系统音量"
            onchange={(e) => onvolume(Number(e.currentTarget.value) / 100)}
          />
          <span id="main-volume-value" class="num w-10 text-right text-[11px] text-[var(--text-dim)]">
            {volume ? Math.round(volume.level * 100) : "--"}%
          </span>
        </div>
        <p class="hidden-noise mt-2">来自 Windows 系统媒体会话；播放器不支持的控制会置灰。音量是系统输出音量（默认设备：{volume?.device ?? "未知"}）。</p>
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
        <!-- 赛博朋克电量：霓虹描边 + 刻度环 + 扫描线 + 旋转虚线（用户 2026-12-21：原来的太丑） -->
        <div
          class="cyber-batt"
          id="cyber-battery"
          role="img"
          aria-label={`电量 ${snap.connected ? pct(snap.batteryPercent) : "未连接"}`}
          style="--pct:{snap.connected ? (snap.batteryPercent ?? 0) : 0}%"
        >
          <span class="cyber-batt__ticks" aria-hidden="true"></span>
          <span class="cyber-batt__sparks" aria-hidden="true"></span>
          <span class="cyber-batt__ring" aria-hidden="true"></span>
          <div class="cyber-batt__core">
            <div class="text-center">
              <div class="cyber-batt__num text-2xl">{snap.connected ? pct(snap.batteryPercent) : "--"}</div>
              <!-- 充电状态：插线时显示「充电中」，并区分是设备自报还是按插线推断。 -->
              <div
                id="charge-state"
                class="cyber-batt__label"
                title={snap.chargingByCable
                  ? "按「插着 USB 线」判断（本机设备状态命令 0xF2 无回包，读不到设备自报的充电位）"
                  : "来自设备自报的充电状态"}
              >
                {#if snap.charging && snap.batteryPercent === 100}
                  已充满
                {:else if snap.charging}
                  充电中
                {:else}
                  电量
                {/if}
              </div>
            </div>
          </div>
        </div>
        <div class="min-w-0 flex-1">
          <div class="truncate text-lg font-semibold tracking-[-0.02em] sm:text-xl">{dash(snap.model)}</div>
          <div class="mt-1.5 text-[11px] text-[var(--text-dim)]">
            {snap.dialectV2 ? "协议 v2（appCode 分帧）" : "协议 v1"} · ANC 组号 {snap.ancGroup ?? "未知"}
          </div>
          <!-- 当前模式/音效常显（用户 2026-12-21 第 5 条）：切档后 snap 立刻更新，这里跟着变。 -->
          <div class="mt-2 flex flex-wrap items-center gap-2">
            <span id="cur-anc" class="meta-chip">模式 · {snap.ancName ?? "—"}</span>
            <span id="cur-eq" class="meta-chip">音效 · {snap.eqName ?? "—"}</span>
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

      <!-- 降噪（能力位 supportsAnc 为 false 时整卡不出现：用户 2026-12-21 第 2 条「不支持的功能直接移除」） -->
      {#if snap.supportsAnc}
        <section class="card mb-4 px-5 py-4 sm:px-6 sm:py-5">
        <div class="mb-2 flex items-center justify-between">
          <h2 class="section-title text-[15px] font-semibold tracking-[-0.01em]">
            模式
            <span class="ml-2 text-[11px] font-normal text-[var(--text-dim)]">
              当前：{snap.ancName ?? (snap.ancLevel === null ? "未知" : "档位 " + snap.ancLevel)}
            </span>
          </h2>
        </div>
        <div class="flex flex-wrap gap-2">
          {#each snap.ancModes as mode (mode.level)}
            <button
              class="pill"
              class:active={snap.ancLevel === mode.level}
              disabled={busy}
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
      {/if}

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
      {#if snap.supportsWindNoise || (snap.supportsGameMode && snap.gameGroup === 0)}
        <section class="card mb-4 px-5 py-4 sm:px-6 sm:py-5">
          <h2 class="section-title mb-3 text-[15px] font-semibold tracking-[-0.01em]">游戏与风噪</h2>
          <div class="flex flex-col gap-2">
            {#if snap.supportsGameMode && snap.gameGroup === 0}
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

      <!-- 开机预设（需求 5）。用户 2026-12-21 第 6 条：原来降噪 + 音效 8 个 pill 挤在一行，
           现在拆成「降噪档位」「音效预设」两组、各占一行，间距放宽。 -->
      <section class="card mb-4 px-5 py-4 sm:px-6 sm:py-5">
        <div class="mb-3 flex items-center justify-between">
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
        <div class="flex flex-col gap-3">
          <div>
            <div class="mb-1.5 text-[12px] text-[var(--text-dim)]">降噪档位</div>
            <div class="flex flex-wrap gap-2">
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
            </div>
          </div>
          <div class="border-t border-[var(--line)]"></div>
          <div>
            <div class="mb-1.5 text-[12px] text-[var(--text-dim)]">音效预设</div>
            <div class="flex flex-wrap gap-2">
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
          </div>
          <div class="border-t border-[var(--line)]"></div>
        </div>
        <label class="mt-3 flex items-center gap-2 text-[12px]">
          <input
            type="checkbox"
            checked={preset.lockAnc}
            disabled={!preset.enabled || preset.ancLevel === null}
            onchange={(e) => onsavepreset({ ...preset, lockAnc: e.currentTarget.checked })}
          />
          锁定降噪档位（在耳机上切走会自动改回）
        </label>
        <p class="hidden-noise mt-2">
          连接后自动套用；降噪档位语义随机型 ANC 组表变化，这里用档位序号。
          锁定只针对「在耳机上按键切走」：你在本应用里点其它档位时，锁定目标会跟着改成那一档。
        </p>
      </section>

      <!-- 定时关机（能力位 timer_shutdown=false → 整卡不出现：用户 2026-12-21 第 2 条） -->
      {#if snap.supportsTimerShutdown}
        <section class="card mb-4 px-5 py-4 sm:px-6 sm:py-5">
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
          <button class="btn" onclick={() => onsettimer(timerInput)} disabled={busy}>
            设置
          </button>
          <button
            class="btn"
            onclick={oncanceltimer}
            disabled={busy || snap.timeOffMinutes === null}
          >
            取消
          </button>
        </div>
        </section>
      {/if}

      <!-- 倒计时关机（软件实现）：本机计时，到点发 0xCE；能力位 supportsShutdown=false → 整卡不出现 -->
      {#if snap.supportsShutdown}
        <section class="card mb-4 px-5 py-4 sm:px-6 sm:py-5">
        <div class="mb-2 flex items-center justify-between">
          <h2 class="section-title text-[15px] font-semibold tracking-[-0.01em]">倒计时关机</h2>
          <span class="text-[12px] text-[var(--text-dim)]">
            {countdownLeft === null ? "未在计时" : `剩余 ${countdownLeft}`}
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
          <!-- 立即关机（0xCE）。用户 2026-12-21 第 1 条：原来它单独漂在「解码与采样率」卡
               外面、右侧贴边，看起来像卡片的孤儿按钮。它是关机动作，和倒计时关机同属一组，
               所以挪进这张卡；用 btn-danger 与其它按钮区分开。 -->
          <button
            id="btn-shutdown"
            class="btn btn-danger"
            onclick={onshutdown}
            disabled={busy || !snap.connected}
            title="向耳机发送 0xCE 立即关机"
          >
            立即关机
          </button>
        </div>
        <p class="hidden-noise mt-2">
          由本机计时，到点发软关机命令（0xCE）。设备自带的定时关单位未确证，所以这条走客户端实现。
        </p>
        </section>
      {/if}

      <!-- 开关（能力位为 false 的功能整项不显示：用户 2026-12-21 第 2 条「不支持的功能直接移除」） -->
      {#if snap.supportsInEar || snap.supportsOneToTwo}
        <section class="card mb-4 px-5 py-4 sm:px-6 sm:py-5">
          <h2 class="section-title mb-3 text-[15px] font-semibold tracking-[-0.01em]">功能开关</h2>
          <div class="flex flex-col gap-2">
            {#if snap.supportsInEar}
              <label class="settings-row flex min-h-9 items-center justify-between gap-4 text-[13px]">
                <span>入耳检测</span>
                <input
                  type="checkbox"
                  checked={snap.inEarOn ?? false}
                  disabled={busy}
                  onchange={(e) => ontoggleinear(e.currentTarget.checked)}
                />
              </label>
            {/if}
            {#if snap.supportsOneToTwo}
              <label class="settings-row flex min-h-9 items-center justify-between gap-4 text-[13px]">
                <span>双设备连接</span>
                <input
                  type="checkbox"
                  checked={snap.oneToTwoOn ?? false}
                  disabled={busy}
                  onchange={(e) => ontoggleonetotwo(e.currentTarget.checked)}
                />
              </label>
            {/if}
          </div>
        </section>
      {/if}

      <!-- 解码与采样率：只报系统音频端点的事实。
           协议侧 0x91/0x48 已不再查询（Windows 无法改变系统编码，读了也没有消费方），
           所以这里不出现「耳机自报档位」。 -->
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
        <div class="grid grid-cols-2 gap-3">
          <div class="info-tile">
            <div class="text-[11px] text-[var(--text-dim)]">
              {#if isAndroid}
                系统 A2DP 端点（Android）
              {:else}
                Windows 音频端点
              {/if}
            </div>
            <div class="mt-1 truncate text-sm">
              {#if isAndroid}
                {codec?.endpoint || "未读到端点名"}
              {:else}
                {snap.audioDevice ?? "未读到端点名"}
              {/if}
            </div>
            {#if isAndroid && codec && codec.sampleRates.length > 0}
              <div class="text-[11px] text-[var(--text-dim)]">
                支持 {codec.sampleRates.map((r) => `${r / 1000} kHz`).join(" / ")}
              </div>
            {/if}
          </div>
          <div class="info-tile">
            <div class="text-[11px] text-[var(--text-dim)]">采样率 / 格式</div>
            <div class="num mt-1 text-sm font-semibold">
              {snap.sampleRateHz !== null ? `${snap.sampleRateHz / 1000} kHz` : "未读到"}
            </div>
            <div class="truncate text-[11px] text-[var(--text-dim)]">{snap.audioFormat ?? "—"}</div>
          </div>
        </div>
        <!-- 系统 A2DP 编码清单是 Android 专属（读 BluetoothCodecStatus）；
             Windows 不公开这套 API，所以整块都不在 Windows 上出现。 -->
        {#if isAndroid && codec?.available}
          <div class="mt-3 rounded-xl border border-[var(--line)] bg-[var(--fill)] px-3 py-2">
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
        <div class="mt-3 flex flex-wrap gap-2">
          <button class="pill" onclick={onopensettings}>打开声音设置</button>
          <button class="pill" onclick={onopenbluetooth}>打开蓝牙设置</button>
        </div>
        <p class="hidden-noise mt-2">
          这里显示的是系统音频端点的实际格式（读不到就写「未读到」，不猜）。
          Windows 自带的蓝牙音频栈只走 SBC / AAC，具体用哪个编码由系统驱动决定，应用无法更改；
          耳机侧的高清档位不会改变系统侧的传输编码。
        </p>
      </section>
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

      <div class="mb-3 text-[13px] text-[var(--text-dim)]">
        迷你窗大小
        <p class="mt-1 text-[12px] leading-relaxed text-[var(--text-dim)]">
          现在可以直接拖动迷你窗的边框调整大小（最小 300×168，最大 560×420）。当前：
          <span id="floating-size-now" class="num">{settings.floatingWidth}×{settings.floatingHeight}</span>。
          拖出来的尺寸会记住，下次打开还是这个大小；布局会跟着尺寸实时重排。
        </p>
      </div>

      <!-- 多快捷键（用户 2026-12-21 第 7 条）：可给任意支持的动作绑一个键。 -->
      <div class="mb-3 text-[13px] text-[var(--text-dim)]">
        功能快捷键
        <div class="mt-1 flex flex-col gap-2">
          {#if settings.shortcuts.length === 0}
            <p class="text-[11px] text-[var(--text-dim)]">
              还没有绑定。选一个动作、填一个快捷键（例如 Ctrl+Alt+D），点「添加」。
            </p>
          {:else}
            {#each settings.shortcuts as b, i (b.action)}
              <div class="flex items-center justify-between gap-2 rounded-lg border border-[var(--line)] px-2 py-1">
                <span class="text-[12px] text-[var(--text)]">{actionLabel(b.action)}</span>
                <span class="num text-[12px]">{b.accelerator}</span>
                <button
                  class="pill !px-2 !py-0.5 text-[11px]"
                  onclick={() => removeShortcut(i)}>移除</button
                >
              </div>
            {/each}
          {/if}
          <div class="flex flex-wrap items-center gap-2">
            <select
              id="sel-shortcut-action"
              class="rounded-lg border border-[var(--line)] bg-[var(--bg-input)] px-2 py-1 text-[12px] text-[var(--text)]"
              bind:value={newShortcutAction}
            >
              {#each availableShortcutActions as a (a.id)}
                <option value={a.id}>{a.label}</option>
              {/each}
            </select>
            <input
              id="inp-shortcut-accel"
              class="w-40 rounded-lg border border-[var(--line)] bg-transparent px-2 py-1 text-[12px]"
              placeholder="Ctrl+Alt+D"
              bind:value={newShortcutAccel}
            />
            <button id="btn-add-shortcut" class="btn px-3 py-1 text-[12px]" onclick={addShortcut}>
              添加
            </button>
          </div>
          <p class="text-[11px] text-[var(--text-dim)]">
            快捷键由系统全局注册；与其它程序冲突时会报错并保持原设置。
            「显示/隐藏悬浮窗」用上面那个主键。
          </p>
        </div>
      </div>

      <!-- DIY 外观（用户 2026-12-21 第 6 条）：强调色 + 两个窗口各自的背景图。 -->
      <div class="mb-3 text-[13px] text-[var(--text-dim)]">
        DIY 外观
        <div class="mt-1 flex flex-wrap items-center gap-2">
          <label class="flex items-center gap-2 text-[12px]">
            强调色
            <input
              id="inp-accent"
              type="color"
              class="h-7 w-10 rounded border border-[var(--line)] bg-transparent"
              value={settings.accent || "#0a84ff"}
              onchange={(e) => onsavesettings({ accent: e.currentTarget.value })}
            />
          </label>
          <button class="pill text-[12px]" onclick={() => onsavesettings({ accent: "" })}>
            恢复默认配色
          </button>
        </div>
        <div class="mt-2 flex flex-col gap-2">
          {#each [{ key: "main", label: "主窗背景" }, { key: "floating", label: "悬浮窗背景" }] as const as row (row.key)}
            <div class="flex flex-wrap items-center gap-2 text-[12px]">
              <span class="w-20">{row.label}</span>
              <input
                id={`inp-bg-${row.key}`}
                class="w-56 rounded-lg border border-[var(--line)] bg-transparent px-2 py-1 text-[12px]"
                placeholder="图片路径，例如 D:\\Pictures\\bg.png"
                bind:value={bgPaths[row.key]}
              />
              <button
                class="pill text-[12px]"
                onclick={() => onimportbackground(row.key, bgPaths[row.key])}
              >
                导入
              </button>
              {#if (row.key === "main" ? settings.mainBackground : settings.floatingBackground)}
                <span class="text-[11px] text-[var(--ok)]">已启用</span>
                <button class="pill text-[12px]" onclick={() => onclearbackground(row.key)}>
                  移除
                </button>
              {:else}
                <span class="text-[11px] text-[var(--text-dim)]">
                  {row.key === "floating" ? "未设置（保持透明）" : "未设置"}
                </span>
              {/if}
            </div>
          {/each}
          <label class="flex items-center gap-2 text-[12px]">
            背景暗化
            <input
              id="inp-bg-dim"
              type="range"
              min="0"
              max="90"
              step="5"
              value={settings.backgroundDim}
              class="w-40 accent-[var(--accent)]"
              onchange={(e) => onsavesettings({ backgroundDim: Number(e.currentTarget.value) })}
            />
            <span class="num w-8 text-right text-[11px]">{settings.backgroundDim}%</span>
          </label>
        </div>
        <p class="mt-1 text-[11px] text-[var(--text-dim)]">
          图片会被复制进应用配置目录，原文件移动或删除都不影响。支持 png/jpg/webp/bmp，20 MB 以内。
        </p>
      </div>

      <!-- 播放器识别与歌词微调（第 8 轮，用户 2026-12-21）。 -->
      <div class="mb-3 text-[13px] text-[var(--text-dim)]">
        音乐播放器与歌词
        <div class="mt-1 flex flex-wrap items-center gap-2 text-[12px]">
          <select
            id="sel-preferred-player"
            class="rounded-lg border border-[var(--line)] bg-[var(--bg-input)] px-2 py-1 text-[12px] text-[var(--text)]"
            value={settings.preferredPlayer}
            onchange={(e) => onsavesettings({ preferredPlayer: e.currentTarget.value })}
          >
            <option value="">自动（跟随系统当前播放）</option>
            {#each playerOptions as p (p.id)}
              <option value={p.id}>{p.label}</option>
            {/each}
          </select>
          <button id="btn-scan-players" class="pill text-[12px]" onclick={scanPlayers}>
            重新检测
          </button>
        </div>
        <p id="player-detected" class="mt-1 text-[11px] text-[var(--text-dim)]">
          {#if playerSessions.length === 0}
            当前没有检测到任何音乐播放器（打开播放器并播放后再说）。
          {:else}
            检测到：{playerSessions
              .map((s) => `${s.label}${s.playing ? "（正在播放）" : ""}`)
              .join("、")}
          {/if}
        </p>
        <div class="mt-2 flex flex-wrap items-center gap-2 text-[12px]">
          <span>歌词偏移</span>
          <button
            id="btn-lyric-offset-minus"
            class="pill text-[12px]"
            title="歌词比声音早出现时点这个（整体推迟 0.5 秒）"
            onclick={() => onsavesettings({ lyricOffsetMs: settings.lyricOffsetMs + 500 })}>−0.5s</button
          >
          <span id="lyric-offset-value" class="num w-16 text-right">
            {settings.lyricOffsetMs > 0 ? "+" : ""}{settings.lyricOffsetMs} ms
          </span>
          <button
            id="btn-lyric-offset-plus"
            class="pill text-[12px]"
            title="歌词比声音晚出现时点这个（整体提前 0.5 秒）"
            onclick={() => onsavesettings({ lyricOffsetMs: settings.lyricOffsetMs - 500 })}>+0.5s</button
          >
          <button
            id="btn-lyric-offset-reset"
            class="pill text-[12px]"
            onclick={() => onsavesettings({ lyricOffsetMs: 0 })}>归零</button
          >
        </div>
        <label class="mt-2 flex items-center gap-2 text-[12px]">
          <input
            id="chk-music-mode"
            type="checkbox"
            checked={settings.musicModeAuto}
            onchange={(e) => onsavesettings({ musicModeAuto: e.currentTarget.checked })}
          />
          播放音乐时迷你窗自动切到歌词界面
        </label>
        <label class="mt-2 flex items-center gap-2 text-[12px]">
          <input
            id="chk-online-lyrics"
            type="checkbox"
            checked={settings.onlineLyrics}
            onchange={(e) => onsavesettings({ onlineLyrics: e.currentTarget.checked })}
          />
          本地没有歌词时联网取词（只发送歌名与歌手；取到后会缓存到本地）
        </label>
        <label class="mt-2 flex items-center gap-2 text-[12px]">
          <input
            id="chk-visual-effects"
            type="checkbox"
            checked={settings.visualEffects}
            onchange={(e) => onsavesettings({ visualEffects: e.currentTarget.checked })}
          />
          迷你窗音乐界面显示随音乐跳动的律动条
        </label>
      </div>

      <!-- 歌词与资源回收（用户 2026-12-21 第 5、8 条）。 -->
      <div class="mb-3 text-[13px] text-[var(--text-dim)]">
        歌词与资源占用
        <label class="mt-1 block text-[12px]">
          歌词目录（放 .lrc 文件，按歌名匹配；留空关闭歌词）
          <input
            id="inp-lyrics-dir"
            class="field mt-1 w-full"
            value={settings.lyricsDir}
            onchange={(e) => onsavesettings({ lyricsDir: e.currentTarget.value.trim() })}
            placeholder="D:\\Lyrics"
          />
        </label>
        <label class="mt-2 block text-[12px]">
          主窗与悬浮窗都隐藏后，多少分钟回收页面资源（0 = 不回收）
          <input
            id="inp-idle-reclaim"
            type="number"
            min="0"
            max="1440"
            class="field mt-1 w-24"
            value={settings.idleReclaimMinutes}
            onchange={(e) =>
              onsavesettings({ idleReclaimMinutes: Number(e.currentTarget.value) || 0 })}
          />
        </label>
        <p class="mt-1 text-[11px] text-[var(--text-dim)]">
          回收只是销毁两个窗口的页面进程，托盘、耳机连接与后台刷新照常工作；再打开窗口时会自动重建。
        </p>
        <label class="mt-2 flex items-center gap-2 text-[12px]">
          <input
            id="chk-charge-alert"
            type="checkbox"
            checked={settings.chargeAlert}
            onchange={(e) => onsavesettings({ chargeAlert: e.currentTarget.checked })}
          />
          电量充到 100% 时提示
        </label>
      </div>

      <label class="mb-3 block text-[13px] text-[var(--text-dim)]">
        升级源地址（默认本仓库的 GitHub Release；留空同样回落到默认）
        <input
          class="field mt-1 w-full"
          value={settings.updateFeed}
          onchange={(e) => saveFeed(e.currentTarget.value)}
          placeholder="https://api.github.com/repos/<你>/<仓库>/releases/latest"
        />
      </label>
      <p class="mb-3 -mt-2 text-[11px] text-[var(--text-dim)]">
        实际使用：<span class="select-all">{updateInfo?.feedUrl || "（读取中）"}</span>
      </p>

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
          升级源：{updateInfo.feedUrl}
        {:else}
          升级源为空：填了 https 地址并保存后才能检查更新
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








