<script lang="ts">
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import type { StateDto } from "../lib/types";

  // 迷你窗有两种界面，可随时互切（顶部按钮 / Esc）：
  // - device：耳机状态（电量环 + 型号/模式/音效 + 档位）。
  // - music：音乐模式。播放时自动进入：右上角只有一个很小的圆环电量，
  //   中间是歌词（可上下翻页），底部是进度条、切歌、音量与律动条。
  let {
    snap,
    busy,
    media,
    lyric,
    lyrics,
    lyricIndex,
    playbackPos,
    musicModeAuto,
    visualEffects,
    volume,
    onseek,
    onvolume,
    onmute,
    background,
    backgroundDim,
    floatingWidth,
    floatingHeight,
    onsetanc,
    onseteq,
    onmediacontrol,
    onwindowmode,
    onfloatsize,
  }: {
    snap: StateDto;
    busy: boolean;
    /// 系统媒体会话（Windows SMTC）；Android 为 null。
    media: import("../lib/types").MediaInfo | null;
    /// 当前该显示的歌词行文本（设备模式里的单行歌词）；null = 不显示。
    lyric: string | null;
    /// 完整歌词（音乐模式翻页用）。
    lyrics: import("../lib/types").Lyrics;
    /// 当前行下标；-1 = 前奏或纯文本/无歌词。
    lyricIndex: number;
    /// 外推后的播放位置（毫秒）；null = 没有位置信息。
    playbackPos: number | null;
    /// 检测到播放时是否自动切到音乐模式（设置项）。
    musicModeAuto: boolean;
    /// 是否显示随音乐跳动的律动条（设置项）。
    visualEffects: boolean;
    /// 系统音量（默认渲染端点）；null = 还没读到。
    volume: import("../lib/types").VolumeInfo | null;
    /// 跳转播放位置（毫秒）。
    onseek: (positionMs: number) => void;
    /// 设系统音量（0.0 – 1.0）。
    onvolume: (level: number) => void;
    /// 静音开关。
    onmute: () => void;
    /// 背景图 data URL；null = 保持透明（默认）。
    background: string | null;
    /// 背景图之上的暗化强度（%）。
    backgroundDim: number;
    floatingWidth: number;
    floatingHeight: number;
    onsetanc: (level: number, progress: number | null) => void;
    onseteq: (level: number) => void;
    onmediacontrol: (action: "toggle" | "play" | "pause" | "next" | "previous") => void;
    onwindowmode: (mode: "main" | "floating") => void;
    /// 保留以兼容父组件传参；现在尺寸由用户拖边框调整，不再用预设档位。
    onfloatsize?: (width: number, height: number) => void;
  } = $props();

  const pct = (v: number | null) => (v === null ? "--" : `${v}%`);
  const isAndroid = /Android/i.test(navigator.userAgent);
  const clamp = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, v));
  const fmtTime = (ms: number | null) => {
    if (ms === null || ms === undefined || !Number.isFinite(ms)) return "--:--";
    const total = Math.max(0, Math.round(ms / 1000));
    return `${Math.floor(total / 60)}:${String(total % 60).padStart(2, "0")}`;
  };

  // 真实可视尺寸：用户拖动边框时由 resize 事件反映，布局下一帧就按新尺寸重排。
  let vw = $state(typeof window !== "undefined" ? window.innerWidth : 320);
  let vh = $state(typeof window !== "undefined" ? window.innerHeight : 184);
  $effect(() => {
    const onResize = () => {
      vw = window.innerWidth;
      vh = window.innerHeight;
    };
    window.addEventListener("resize", onResize);
    onResize();
    return () => window.removeEventListener("resize", onResize);
  });

  // 三档密度按实测高度分（用户 2026-12-21：窗可拖动到 300×188 – 560×420）。
  // 按钮比上一版明显加大（min 命中面积 24px 起），方便点击。
  const tier = $derived(vh >= 260 ? "l" : vh >= 205 ? "m" : "s");
  const D = $derived(
    tier === "l"
      ? { ring: 72, ringText: 17, model: 15, status: 12, pill: 13, padX: 18, padTop: 12, padBottom: 14, gap: 9, pillGap: 7, btn: 32, btnFont: 14, media: 13, foot: 12, pillPad: "6px 14px" }
      : tier === "m"
        ? { ring: 56, ringText: 14, model: 13, status: 11, pill: 12, padX: 14, padTop: 8, padBottom: 10, gap: 7, pillGap: 6, btn: 28, btnFont: 13, media: 12, foot: 11, pillPad: "5px 12px" }
        : { ring: 44, ringText: 12, model: 12, status: 10, pill: 11, padX: 12, padTop: 6, padBottom: 8, gap: 5, pillGap: 4, btn: 24, btnFont: 12, media: 11, foot: 10, pillPad: "4px 10px" },
  );
  const pillStyle = $derived(`padding: ${D.pillPad}; font-size: ${D.pill}px;`);

  // 音乐模式密度：歌词最大，其余紧凑但不小于可点的尺寸。
  const M = $derived(
    tier === "l"
      ? { lyric: 20, side: 14, trans: 12.5, padX: 18, padTop: 12, padBottom: 12, ring: 40, ringFont: 12, ctl: 34, ctlFont: 18, meta: 13, gap: 6 }
      : tier === "m"
        ? { lyric: 17, side: 12.5, trans: 11.5, padX: 14, padTop: 8, padBottom: 10, ring: 34, ringFont: 11, ctl: 30, ctlFont: 16, meta: 12, gap: 4 }
        : { lyric: 15, side: 11.5, trans: 10.5, padX: 12, padTop: 6, padBottom: 8, ring: 30, ringFont: 10, ctl: 26, ctlFont: 14, meta: 11, gap: 3 },
  );

  // ── 两个界面：自动 + 手动 ──────────────────────────────────────────────────
  const playing = $derived(!!(media?.available && media.playing));
  // 手动选择：null = 跟随自动（播放中→音乐，否则设备）。
  let manualView = $state<"device" | "music" | null>(null);
  const autoView = $derived(musicModeAuto && playing ? "music" : "device");
  const view = $derived(manualView ?? autoView);
  const musicMode = $derived(view === "music" && !!media?.available);
  // 播放状态一变就回到自动（例如暂停后手动回的设备界面，恢复播放时再次自动进入音乐）。
  // 初值在 $effect 里补：直接 `$state(playing)` 会被 Svelte 警告「只捕获初始值」。
  let lastPlaying = $state(false);
  $effect(() => {
    if (playing !== lastPlaying) {
      lastPlaying = playing;
      manualView = null;
    }
  });
  let hovered = $state(false);
  const toggleView = () => (manualView = view === "music" ? "device" : "music");
  const toDevice = () => (manualView = "device");

  // ── 歌词翻页 ────────────────────────────────────────────────────────────────
  // `pinned` 存「用户手动翻到的那一行」，null = 跟随播放。翻页后停手 8 秒自动回跟随。
  let pinned = $state<number | null>(null);
  let idleTimer: ReturnType<typeof setTimeout> | undefined;
  function clearPin() {
    pinned = null;
    if (idleTimer) clearTimeout(idleTimer);
  }
  const hasLines = $derived(lyrics.lines.length > 0);
  // 当前行下标：有时间轴时用播放位置算出来的；纯文本歌词没有"当前行"，从第一行起。
  const baseIndex = $derived(lyrics.synced ? Math.max(0, lyricIndex) : 0);
  const focusIndex = $derived(
    hasLines ? clamp(pinned ?? baseIndex, 0, lyrics.lines.length - 1) : 0,
  );
  function bumpPage(delta: number) {
    if (!hasLines) return;
    const cur = pinned ?? baseIndex;
    const next = clamp(cur + delta, 0, lyrics.lines.length - 1);
    if (next === baseIndex) {
      clearPin();
      return;
    }
    pinned = next;
    if (idleTimer) clearTimeout(idleTimer);
    idleTimer = setTimeout(() => {
      pinned = null;
    }, 8000);
  }
  // 换歌就把翻页状态清掉，并且回到自动视图——用户手动切到设备页只是「这一首想看看耳机」，
  // 换到下一首时按新歌重新判断（否则会一直卡在设备页，看起来像「音乐模式坏了」）。
  const trackKey = $derived(`${media?.title ?? ""}|${media?.artist ?? ""}|${media?.sourceApp ?? ""}`);
  let lastTrack = $state("");
  $effect(() => {
    const key = trackKey;
    if (key !== lastTrack) {
      const hadTrack = lastTrack !== "";
      lastTrack = key;
      clearPin();
      if (hadTrack) manualView = null;
    }
  });
  const shownLines = $derived.by(() => {
    if (!hasLines) return [] as Array<{ idx: number; text: string; role: "prev" | "cur" | "next" }>;
    const out: Array<{ idx: number; text: string; role: "prev" | "cur" | "next" }> = [];
    const n = lyrics.lines.length;
    if (focusIndex > 0) out.push({ idx: focusIndex - 1, text: lyrics.lines[focusIndex - 1].text, role: "prev" });
    out.push({ idx: focusIndex, text: lyrics.lines[focusIndex].text, role: "cur" });
    if (focusIndex < n - 1) out.push({ idx: focusIndex + 1, text: lyrics.lines[focusIndex + 1].text, role: "next" });
    return out;
  });
  const focusIsLive = $derived(pinned === null && lyrics.synced && lyricIndex >= 0);

  // ── 进度条拖动 ──────────────────────────────────────────────────────────────
  let dragPos = $state<number | null>(null);
  const duration = $derived(media?.durationMs ?? 0);
  const shownPos = $derived(dragPos ?? playbackPos ?? 0);
  const canSeek = $derived(!!duration && !isAndroid);
  function commitSeek(e: Event) {
    const v = Number((e.currentTarget as HTMLInputElement).value);
    dragPos = null;
    if (Number.isFinite(v)) onseek(v);
  }

  // ── 律动条（随音乐跳动）─────────────────────────────────────────────────────
  // 12 根柱子，高度基线各不相同，CSS 动画让它们错峰起伏；暂停/停止时播放状态为 false，
  // 动画停住（界面此时也回设备模式）。这是视觉律动，不是真实频谱分析。
  const VIZ = [38, 62, 46, 80, 54, 92, 58, 74, 44, 86, 50, 66, 36, 70, 48, 82];

  function onWheel(e: WheelEvent) {
    if (!hasLines) return;
    bumpPage(e.deltaY < 0 ? -1 : 1);
  }
  function onKey(e: KeyboardEvent) {
    if (!musicMode) return;
    if (e.key === "ArrowUp") {
      e.preventDefault();
      bumpPage(-1);
    } else if (e.key === "ArrowDown") {
      e.preventDefault();
      bumpPage(1);
    } else if (e.key === "Escape") {
      toDevice();
    }
  }

  const close = async () => {
    try {
      await getCurrentWindow().hide();
    } catch {
      onwindowmode("main");
    }
  };
  const toMain = () => onwindowmode("main");
</script>

<svelte:window onkeydown={onKey} />

<div
  class="floating-root flex h-full flex-col"
  class:music-root={musicMode}
  role="region"
  aria-label="迷你窗"
  data-mode={musicMode ? "music" : "device"}
  data-tier={tier}
  data-vh={vh}
  data-bg={background ? "1" : undefined}
  style="gap:{musicMode ? 0 : D.gap}px; padding:{musicMode ? `${M.padTop}px ${M.padX}px ${M.padBottom}px` : `${D.padTop}px ${D.padX}px ${D.padBottom}px`};{background
    ? ` background-image: url(${background}); background-size: cover; background-position: center;`
    : ''}"
  onmouseenter={() => (hovered = true)}
  onmouseleave={() => (hovered = false)}
>
  {#if background}
    <div
      class="pointer-events-none absolute inset-0 rounded-[inherit]"
      style="background: rgba(0,0,0,{backgroundDim / 100});"
      aria-hidden="true"
    ></div>
  {/if}

  {#if musicMode}
    <!-- ───────────── 音乐模式（播放时自动进入，也可手动切换） ───────────── -->
    <div class="relative z-10 flex h-full flex-col">
      <!-- 律动条：最底层，低透明度，不挡点击 -->
      {#if visualEffects}
        <div id="music-viz" class="music-viz pointer-events-none absolute inset-x-0 bottom-0 flex items-end justify-center" aria-hidden="true">
          {#each VIZ as h, i (i)}
            <span
              class="viz-bar"
              style="height:{h}px; animation-delay:-{(i * 0.137).toFixed(3)}s; animation-duration:{(0.62 + (i % 5) * 0.11).toFixed(2)}s"
            ></span>
          {/each}
        </div>
      {/if}

      <!-- 顶栏：左侧「设备」切换按钮（常显），右侧只有一个小圆环电量 -->
      <div class="relative flex shrink-0 items-center justify-between">
        <div class="flex items-center" style="gap:4px" data-tauri-drag-region>
          <button
            id="btn-music-to-device"
            class="pill"
            style="padding:2px 8px; font-size:{M.trans}px"
            title="切回耳机控制界面（Esc）"
            aria-label="切回耳机控制界面"
            onclick={toDevice}>← 设备</button
          >
        </div>
        <!-- 右上角：只有一个很小的圆环电量 -->
        <div
          id="music-battery"
          class="grid shrink-0 place-items-center rounded-full"
          title={snap.connected
            ? `电量 ${pct(snap.batteryPercent)}${snap.charging ? "（充电中）" : ""}`
            : "耳机未连接"}
          aria-label="电量"
          style="width:{M.ring}px; height:{M.ring}px; background: conic-gradient(var(--accent) {snap.connected
            ? (snap.batteryPercent ?? 0)
            : 0}%, var(--range-track) 0);"
        >
          <div
            class="grid place-items-center rounded-full bg-[var(--bg-1)]"
            style="width:{M.ring - 5}px; height:{M.ring - 5}px;"
          >
            <span
              class="num font-semibold leading-none tracking-[-0.02em]"
              class:text-[var(--accent)]={snap.charging}
              style="font-size:{M.ringFont}px"
            >
              {snap.connected ? (snap.batteryPercent ?? "--") : "--"}
            </span>
          </div>
        </div>
      </div>

      <!-- 歌词区：焦点行高亮，上下各露一行；滚轮 / ↑↓ / 右侧 ▲▼ 都能翻 -->
      <div
        id="music-lyrics"
        class="relative flex min-h-0 flex-1 flex-col items-center justify-center"
        role="group"
        aria-label="歌词"
        onwheel={onWheel}
        style="gap:{M.gap}px"
      >
        {#if hasLines}
          {#each shownLines as line (line.idx)}
            {#if line.role === "cur"}
              <div
                id="float-lyric"
                class="music-line music-line-cur w-full truncate text-center font-semibold tracking-[-0.01em]"
                class:text-[var(--accent)]={focusIsLive}
                style="font-size:{M.lyric}px; line-height:1.25; padding:0 22px"
                title={line.text}
              >
                {line.text}
              </div>
            {:else}
              <div
                class="music-line w-full truncate text-center text-[var(--text-dim)]"
                style="font-size:{M.side}px; line-height:1.2; opacity:{line.role === "prev" ? 0.75 : 0.9}; padding:0 22px"
                title={line.text}
              >
                {line.text}
              </div>
            {/if}
          {/each}

          <!-- 上下翻页：右侧一列按钮（▲ 上一句 / ▼ 下一句） -->
          <div class="absolute right-0 top-1/2 flex -translate-y-1/2 flex-col" style="gap:3px">
            <button
              id="btn-lyric-prev"
              class="pill"
              style="padding:2px 6px; font-size:{Math.max(10, M.trans - 0.5)}px"
              title="上一句（↑ / 滚轮上）"
              aria-label="上一句歌词"
              disabled={focusIndex <= 0}
              onclick={() => bumpPage(-1)}>▲</button
            >
            <button
              id="btn-lyric-next"
              class="pill"
              style="padding:2px 6px; font-size:{Math.max(10, M.trans - 0.5)}px"
              title="下一句（↓ / 滚轮下）"
              aria-label="下一句歌词"
              disabled={focusIndex >= lyrics.lines.length - 1}
              onclick={() => bumpPage(1)}>▼</button
            >
          </div>
        {:else}
          <!-- 没有歌词：显示歌名歌手，不假装有词 -->
          <div id="music-no-lyric" class="w-full text-center">
            <div
              class="truncate font-semibold tracking-[-0.01em]"
              style="font-size:{M.lyric - 1}px; line-height:1.3"
              title={media?.title ?? ""}
            >
              {media?.title ?? "未知标题"}
            </div>
            <div
              class="mt-0.5 truncate text-[var(--text-dim)]"
              style="font-size:{M.side}px"
              title={media?.artist ?? ""}
            >
              {media?.artist ?? (media?.sourceApp ?? "")}
            </div>
            <div class="mt-0.5 text-[var(--text-dim)]" style="font-size:{M.trans}px; opacity:0.8">
              未找到歌词{lyrics.source === "none" || !lyrics.source ? "" : ""}
            </div>
          </div>
        {/if}
      </div>

      <!-- 翻页提示：只有离开"当前行"时才出现 -->
      {#if hasLines && pinned !== null}
        <div class="relative flex shrink-0 items-center justify-center" style="margin:{M.gap}px 0 2px">
          <button
            id="btn-lyric-back"
            class="pill text-[var(--accent)]"
            style="padding:2px 10px; font-size:{M.trans}px"
            title="回到正在播放的这一句"
            onclick={() => clearPin()}
          >
            回到当前 · {focusIndex + 1}/{lyrics.lines.length}
          </button>
        </div>
      {/if}

      <!-- 进度条（可拖动跳转）+ 时间 -->
      <div class="relative flex shrink-0 items-center" style="gap:6px; margin-top:{M.gap + 1}px">
        <span id="music-time-cur" class="num" style="font-size:{M.trans}px; opacity:0.85">{fmtTime(shownPos)}</span>
        <input
          id="music-progress"
          type="range"
          class="vol-slider flex-1"
          min="0"
          max={duration || 0}
          step="1000"
          value={Math.round(shownPos)}
          disabled={!canSeek}
          aria-label="播放进度"
          oninput={(e) => (dragPos = Number(e.currentTarget.value))}
          onchange={commitSeek}
        />
        <span id="music-time-total" class="num" style="font-size:{M.trans}px; opacity:0.85">{fmtTime(duration || null)}</span>
      </div>

      <!-- 切歌 / 播放暂停 / 下一首（按钮放大，好点） -->
      <div class="relative flex shrink-0 items-center justify-center" style="gap:{Math.max(6, M.gap + 3)}px; margin-top:{M.gap}px">
        <button
          id="btn-float-media-prev"
          class="pill"
          style="padding:2px 10px; font-size:{M.ctlFont}px"
          title="上一首"
          aria-label="上一首"
          disabled={!media?.available || !media.canPrev}
          onclick={() => onmediacontrol("previous")}>⏮</button
        >
        <button
          id="btn-float-media-toggle"
          class="pill"
          style="padding:2px 12px; font-size:{M.ctlFont}px"
          title={media?.playing ? "暂停" : "播放"}
          aria-label={media?.playing ? "暂停" : "播放"}
          disabled={!media?.available || (!media.canPlay && !media.canPause)}
          onclick={() => onmediacontrol("toggle")}>{media?.playing ? "⏸" : "▶"}</button
        >
        <button
          id="btn-float-media-next"
          class="pill"
          style="padding:2px 10px; font-size:{M.ctlFont}px"
          title="下一首"
          aria-label="下一首"
          disabled={!media?.available || !media.canNext}
          onclick={() => onmediacontrol("next")}>⏭</button
        >
      </div>

      <!-- 歌名歌手 -->
      <div
        id="music-track"
        class="relative shrink-0 truncate text-center text-[var(--text-dim)]"
        style="font-size:{M.meta}px; margin-top:{Math.max(2, M.gap - 1)}px"
        title={media ? `${media.title ?? ""}${media.artist ? " · " + media.artist : ""}` : ""}
      >
        {media?.title ?? "未知标题"}{media?.artist ? ` · ${media.artist}` : ""}
      </div>

      <!-- 音量（系统输出音量）：按钮 + 滑块 -->
      <div class="relative flex shrink-0 items-center" style="gap:6px; margin-top:{M.gap}px">
        <button
          id="btn-float-mute"
          class="pill"
          style="padding:1px 8px; font-size:{M.trans + 1}px"
          title={volume?.muted ? "取消静音" : "静音"}
          aria-label={volume?.muted ? "取消静音" : "静音"}
          onclick={onmute}>{volume?.muted ? "🔇" : "🔊"}</button
        >
        <input
          id="music-volume"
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
        <span id="music-volume-value" class="num" style="font-size:{M.trans}px; opacity:0.85">
          {volume ? Math.round(volume.level * 100) : "--"}%
        </span>
      </div>
    </div>
  {:else}
    <!-- ───────────── 设备模式 ───────────── -->
    <div class="drag-bar flex items-center justify-between gap-2" data-tauri-drag-region>
      <span
        class="glow-title font-semibold tracking-[-0.01em]"
        style="font-size:{D.model}px"
        data-tauri-drag-region>EDIFIER</span
      >
      <span class="flex items-center" style="gap:{Math.max(3, D.pillGap - 1)}px">
        {#if media?.available}
          <button
            id="btn-music-view"
            class="winbtn"
            style="height:{D.btn}px; min-width:{D.btn}px; padding:0 6px; font-size:{D.btnFont - 1}px"
            title="切到音乐/歌词界面"
            aria-label="切到音乐/歌词界面"
            onclick={() => (manualView = "music")}>♪</button
          >
        {/if}
        <button
          id="btn-to-main"
          class="winbtn"
          style="height:{D.btn}px; width:{D.btn}px; font-size:{D.btnFont}px"
          title="回到主窗口"
          aria-label="回到主窗口"
          onclick={toMain}>▢</button
        >
        <button
          class="winbtn winbtn-close"
          style="height:{D.btn}px; width:{D.btn}px; font-size:{D.btnFont}px"
          title="关闭迷你窗口"
          aria-label="关闭迷你窗口"
          onclick={close}>✕</button
        >
      </span>
    </div>

    <!-- 电量环 + 型号/状态 -->
    <div class="flex items-center" style="gap:{D.gap + 2}px">
      <div
        class="grid shrink-0 place-items-center rounded-full"
        style="width:{D.ring}px; height:{D.ring}px; background: conic-gradient(var(--accent) {snap.connected
          ? (snap.batteryPercent ?? 0)
          : 0}%, var(--range-track) 0);"
        aria-label="电量"
      >
        <div
          class="grid place-items-center rounded-full bg-[var(--bg-1)]"
          style="width:{D.ring - 8}px; height:{D.ring - 8}px;"
        >
          <div class="text-center leading-none">
            <div class="num font-semibold tracking-[-0.02em]" style="font-size:{D.ringText}px">
              {snap.connected ? pct(snap.batteryPercent) : "--"}
            </div>
            {#if snap.charging}
              <div class="mt-0.5 text-[var(--accent)]" style="font-size:{Math.max(9, D.status - 2)}px">充电</div>
            {/if}
          </div>
        </div>
      </div>
      <div class="min-w-0 flex-1">
        <div class="truncate font-semibold tracking-[-0.01em]" style="font-size:{D.model}px">
          {snap.connected ? (snap.model ?? "已连接") : "未连接耳机"}
        </div>
        <div class="mt-0.5 truncate text-[var(--text-dim)]" style="font-size:{D.status}px">
          {#if snap.connected}
            <span id="float-cur-anc">模式 {snap.ancName ?? "—"}</span>
            <span class="mx-1">·</span>
            <span id="float-cur-eq">音效 {snap.eqName ?? "—"}</span>
          {:else}
            切到主窗口连接
          {/if}
        </div>
      </div>
    </div>

    <!-- 设备模式里的单行歌词（暂停时音乐模式已退出，这里还能看到当前句） -->
    {#if lyric && !musicMode}
      <div
        id="float-lyric"
        class="truncate text-center font-medium tracking-[-0.01em]"
        style="font-size:{D.pill + 1}px; color: var(--accent);"
        title={lyric}
      >
        {lyric}
      </div>
    {/if}

    <!-- 系统媒体控制（按钮放大） -->
    <div class="flex items-center" style="gap:{Math.max(3, D.pillGap)}px" aria-label="媒体播放控制">
      <button
        id="btn-float-media-prev"
        class="pill"
        style="padding:2px 8px; font-size:{D.media + 1}px"
        title="上一首"
        aria-label="上一首"
        disabled={busy || !media?.available || !media.canPrev}
        onclick={() => onmediacontrol("previous")}>⏮</button
      >
      <button
        id="btn-float-media-toggle"
        class="pill"
        style="padding:2px 8px; font-size:{D.media + 1}px"
        title={media?.playing ? "暂停" : "播放"}
        aria-label={media?.playing ? "暂停" : "播放"}
        disabled={busy || !media?.available || (!media.canPlay && !media.canPause)}
        onclick={() => onmediacontrol("toggle")}>{media?.playing ? "⏸" : "▶"}</button
      >
      <button
        id="btn-float-media-next"
        class="pill"
        style="padding:2px 8px; font-size:{D.media + 1}px"
        title="下一首"
        aria-label="下一首"
        disabled={busy || !media?.available || !media.canNext}
        onclick={() => onmediacontrol("next")}>⏭</button
      >
      <span class="min-w-0 flex-1 truncate" style="font-size:{D.media}px" title={media?.title ?? ""}>
        {#if media && media.available}
          {media.title ?? "未知标题"}{media.artist ? ` · ${media.artist}` : ""}
        {:else if isAndroid}
          媒体控制仅 Windows 可用
        {:else}
          未检测到播放中的媒体
        {/if}
      </span>
    </div>

    {#if snap.connected}
      {#if snap.supportsAnc}
        <div class="flex flex-wrap" style="gap:{D.pillGap}px" role="group" aria-label="模式">
          {#each snap.ancModes as mode (mode.level)}
            <button
              class="pill"
              style={pillStyle}
              class:active={snap.ancLevel === mode.level}
              disabled={busy}
              onclick={() => onsetanc(mode.level, mode.adjustableGain ? 16 : null)}
              >{mode.name}</button
            >
          {/each}
        </div>
      {/if}
      <div class="flex flex-wrap" style="gap:{D.pillGap}px" role="group" aria-label="音效预设">
        {#each snap.eqPresets as p (p.level)}
          <button
            class="pill"
            style={pillStyle}
            class:active={snap.eqLevel === p.level}
            disabled={busy}
            onclick={() => onseteq(p.level)}>{p.name}</button
          >
        {/each}
      </div>
      <div class="mt-auto flex items-center justify-between text-[var(--text-dim)]" style="font-size:{D.foot}px">
        <span class="truncate" title={snap.audioDevice ?? ""}>
          {snap.wiredUsb ? "USB 音频" : "蓝牙音频"}
        </span>
        <span class="num" title="采样率来自系统音频端点">{snap.audioFormat ?? "—"}</span>
      </div>
    {:else}
      <p class="text-[11px] text-[var(--text-dim)]">未连接耳机。切到主窗口连接后再用迷你模式。</p>
      <button class="btn w-fit px-2 py-0.5 text-[11px]" onclick={toMain}>去主窗口连接</button>
    {/if}
  {/if}
</div>
