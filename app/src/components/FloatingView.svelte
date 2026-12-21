<script lang="ts">
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import type { StateDto } from "../lib/types";

  // 迷你窗有两种界面（第 8 轮，用户 2026-12-21）：
  // - device：耳机状态（电量环 + 型号/模式/音效 + 档位）。没有音乐播放时用这个。
  // - music：音乐模式。检测到音乐正在播放时自动切入：右上角只有一个很小的圆环电量，
  //   中间是歌词（可上下翻页），底部是上一首/播放暂停/下一首。
  let {
    snap,
    busy,
    media,
    lyric,
    lyrics,
    lyricIndex,
    playbackPos,
    musicModeAuto,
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
    onfloatsize: (width: number, height: number) => void;
  } = $props();

  const pct = (v: number | null) => (v === null ? "--" : `${v}%`);
  const isAndroid = /Android/i.test(navigator.userAgent);
  const clamp = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, v));

  // 三档预设尺寸：紧凑 / 标准 / 宽松。
  // 只提供几档而不是自由拖拽，是因为悬浮窗没有边框，拖拽边角在透明窗口上很难命中。
  const SIZES = [
    { key: "s", label: "紧凑", w: 300, h: 168 },
    { key: "m", label: "标准", w: 320, h: 184 },
    { key: "l", label: "宽松", w: 380, h: 236 },
  ] as const;
  const sizeIndex = $derived(
    Math.max(
      0,
      SIZES.findIndex((s) => s.w === floatingWidth && s.h === floatingHeight),
    ),
  );
  const nextSize = () => {
    const n = SIZES[(sizeIndex + 1) % SIZES.length];
    onfloatsize(n.w, n.h);
  };

  // 真实可视尺寸：窗口 set_size 之后立刻由 resize 事件反映，布局下一帧就按新尺寸重排。
  // 不读 settings 里的目标值——它要等 set_floating_size 的 Promise 回来才变，会慢一拍。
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

  // 三档密度完全由实测高度决定（168 / 184 / 236）：字号、环径、间距、按钮尺寸一起变。
  const tier = $derived(vh >= 220 ? "l" : vh >= 175 ? "m" : "s");
  const D = $derived(
    tier === "l"
      ? { ring: 68, ringText: 16, model: 14, status: 11, pill: 12, padX: 16, padTop: 10, padBottom: 12, gap: 8, pillGap: 6, btn: 22, btnFont: 12, media: 11, foot: 11, pillPad: "4px 10px" }
      : tier === "m"
        ? { ring: 50, ringText: 13, model: 12, status: 10, pill: 11, padX: 12, padTop: 6, padBottom: 8, gap: 6, pillGap: 4, btn: 18, btnFont: 10, media: 10, foot: 10, pillPad: "2px 8px" }
        : { ring: 38, ringText: 11, model: 11, status: 10, pill: 10, padX: 10, padTop: 4, padBottom: 6, gap: 4, pillGap: 3, btn: 16, btnFont: 9, media: 10, foot: 10, pillPad: "1px 6px" },
  );
  const pillStyle = $derived(`padding: ${D.pillPad}; font-size: ${D.pill}px;`);

  // 音乐模式的密度：歌词是主角，字号随窗高走，但不跟着"档位"放大到撑破 168 的小窗。
  const M = $derived(
    tier === "l"
      ? { lyric: 17, side: 12.5, trans: 11, padX: 16, padTop: 8, padBottom: 10, ring: 30, ringFont: 9.5, ctl: 22, ctlFont: 13, meta: 12, gap: 4 }
      : tier === "m"
        ? { lyric: 15, side: 11, trans: 10, padX: 12, padTop: 6, padBottom: 8, ring: 26, ringFont: 8.5, ctl: 20, ctlFont: 12, meta: 11, gap: 3 }
        : { lyric: 14, side: 10.5, trans: 9.5, padX: 10, padTop: 4, padBottom: 6, ring: 22, ringFont: 8, ctl: 18, ctlFont: 11, meta: 10, gap: 2 },
  );

  // ── 音乐模式 ────────────────────────────────────────────────────────────────
  // 判定：SMTC 有活动会话且正在播放。暂停后回设备界面（用户随时可以切回来）。
  const playing = $derived(!!(media?.available && media.playing));
  // 用户手动按了「回到设备」：在本次播放结束/暂停前，不再自动切回音乐模式。
  let manualDevice = $state(false);
  const musicMode = $derived(musicModeAuto && playing && !manualDevice);
  // 悬停才显示窗口按钮（右上角平时只有电量小圆环）。
  let hovered = $state(false);
  $effect(() => {
    if (!playing) manualDevice = false;
  });

  // 歌词翻页：像翻书一样把焦点从当前行往上/往下挪。`pinned` 存「用户手动翻到的那一行」，
  // null = 跟随播放（自动回到当前行）。翻页后停手 8 秒自动回到跟随状态。
  let pinned = $state<number | null>(null);
  let idleTimer: ReturnType<typeof setTimeout> | undefined;
  function clearPin() {
    pinned = null;
    if (idleTimer) clearTimeout(idleTimer);
  }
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
  // 换歌就把翻页状态清掉。
  const trackKey = $derived(`${media?.title ?? ""}|${media?.artist ?? ""}|${media?.sourceApp ?? ""}`);
  $effect(() => {
    void trackKey;
    clearPin();
  });

  const hasLines = $derived(lyrics.lines.length > 0);
  // 当前行下标：有时间轴时用播放位置算出来的；纯文本歌词没有"当前行"，从第一行起。
  const baseIndex = $derived(lyrics.synced ? Math.max(0, lyricIndex) : 0);
  const focusIndex = $derived(
    hasLines ? clamp(pinned ?? baseIndex, 0, lyrics.lines.length - 1) : 0,
  );
  // 中间三行：上 / 当前(焦点) / 下。
  const shownLines = $derived.by(() => {
    if (!hasLines) return [] as Array<{ idx: number; text: string; role: "prev" | "cur" | "next" }>;
    const out: Array<{ idx: number; text: string; role: "prev" | "cur" | "next" }> = [];
    const n = lyrics.lines.length;
    if (focusIndex > 0) out.push({ idx: focusIndex - 1, text: lyrics.lines[focusIndex - 1].text, role: "prev" });
    out.push({ idx: focusIndex, text: lyrics.lines[focusIndex].text, role: "cur" });
    if (focusIndex < n - 1) out.push({ idx: focusIndex + 1, text: lyrics.lines[focusIndex + 1].text, role: "next" });
    return out;
  });
  // 焦点那行是不是"跟随播放中的当前句"（用于高亮）。
  const focusIsLive = $derived(pinned === null && lyrics.synced && lyricIndex >= 0);

  const progress = $derived.by(() => {
    if (!media?.durationMs || playbackPos === null) return null;
    return clamp(playbackPos / media.durationMs, 0, 1);
  });

  function onWheel(e: WheelEvent) {
    if (!hasLines) return;
    // 往上滚 = 看前面的句子（offset 减），往下滚 = 看后面的句子。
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
      manualDevice = true;
    }
  }

  const close = async () => {
    try {
      await getCurrentWindow().hide();
    } catch {
      // 隐藏失败时至少把主窗还回来，别让用户对着空桌面。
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
  <!-- 背景图之上的暗化层：保证文字在任意照片上都读得清。没有背景图时不渲染。 -->
  {#if background}
    <div
      class="pointer-events-none absolute inset-0 rounded-[inherit]"
      style="background: rgba(0,0,0,{backgroundDim / 100});"
      aria-hidden="true"
    ></div>
  {/if}

  {#if musicMode}
    <!-- ───────────── 音乐模式（检测到播放时自动进入） ───────────── -->
    <div class="relative z-10 flex h-full flex-col">
      <!-- 顶栏：左侧窗口按钮平时隐藏（悬停才出现），右侧只有一个小圆环电量 -->
      <div class="flex shrink-0 items-center justify-between">
        <div
          class="flex items-center transition-opacity duration-150"
          style="gap:4px; opacity:{hovered ? 1 : 0}"
          data-tauri-drag-region
        >
          <button
            id="btn-music-to-device"
            class="winbtn"
            style="height:{M.ctl}px; min-width:{M.ctl}px; padding:0 4px; font-size:{M.ctlFont - 1}px"
            title="回到耳机控制界面（Esc）"
            aria-label="回到耳机控制界面"
            onclick={() => (manualDevice = true)}>设备</button
          >
          <button
            id="btn-float-size"
            class="winbtn"
            style="height:{M.ctl}px; width:{M.ctl}px; font-size:{M.ctlFont - 1}px"
            title={`切换迷你窗大小（当前：${SIZES[sizeIndex].label}）`}
            aria-label="切换迷你窗大小"
            onclick={nextSize}>⤢</button
          >
          <button
            id="btn-to-main"
            class="winbtn"
            style="height:{M.ctl}px; width:{M.ctl}px; font-size:{M.ctlFont - 1}px"
            title="回到主窗口"
            aria-label="回到主窗口"
            onclick={toMain}>▢</button
          >
          <button
            class="winbtn winbtn-close"
            style="height:{M.ctl}px; width:{M.ctl}px; font-size:{M.ctlFont - 1}px"
            title="关闭迷你窗口"
            aria-label="关闭迷你窗口"
            onclick={close}>✕</button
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
              <!-- 焦点行：给 #float-lyric，兼容设备模式下"当前歌词行"的语义 -->
              <div
                id="float-lyric"
                class="music-line music-line-cur w-full truncate text-center font-semibold tracking-[-0.01em]"
                class:text-[var(--accent)]={focusIsLive}
                style="font-size:{M.lyric}px; line-height:1.25; padding:0 18px"
                title={line.text}
              >
                {line.text}
              </div>
            {:else}
              <div
                class="music-line w-full truncate text-center text-[var(--text-dim)]"
                style="font-size:{M.side}px; line-height:1.2; opacity:{line.role === "prev" ? 0.75 : 0.9}; padding:0 18px"
                title={line.text}
              >
                {line.text}
              </div>
            {/if}
          {/each}

          <!-- 上下翻页：右侧一列小按钮（▲ 上一句 / ▼ 下一句） -->
          <div class="absolute right-0 top-1/2 flex -translate-y-1/2 flex-col" style="gap:2px">
            <button
              id="btn-lyric-prev"
              class="pill"
              style="padding:0 4px; font-size:{Math.max(8, M.trans - 1)}px"
              title="上一句（↑ / 滚轮上）"
              aria-label="上一句歌词"
              disabled={focusIndex <= 0}
              onclick={() => bumpPage(-1)}>▲</button
            >
            <button
              id="btn-lyric-next"
              class="pill"
              style="padding:0 4px; font-size:{Math.max(8, M.trans - 1)}px"
              title="下一句（↓ / 滚轮下）"
              aria-label="下一句歌词"
              disabled={focusIndex >= lyrics.lines.length - 1}
              onclick={() => bumpPage(1)}>▼</button
            >
          </div>
        {:else}
          <!-- 没有歌词（没配目录 / 没找到文件 / 纯文本以外的空文件）：显示歌名歌手，不假装有词 -->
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
          </div>
        {/if}
      </div>

      <!-- 翻页提示：只有离开"当前行"时才出现 -->
      {#if hasLines && pinned !== null}
        <div class="flex shrink-0 items-center justify-center" style="margin:{M.gap}px 0 2px">
          <button
            id="btn-lyric-back"
            class="pill text-[var(--accent)]"
            style="padding:1px 8px; font-size:{M.trans}px"
            title="回到正在播放的这一句"
            onclick={clearPin}
          >
            回到当前 · {focusIndex + 1}/{lyrics.lines.length}
          </button>
        </div>
      {/if}

      <!-- 底部：上一首 / 播放暂停 / 下一首 + 歌名歌手 + 细进度条 -->
      <div class="shrink-0" style="margin-top:{M.gap + 1}px">
        <div class="flex items-center" style="gap:{Math.max(3, M.gap + 2)}px">
          <button
            id="btn-float-media-prev"
            class="pill"
            style="padding:0 6px; font-size:{M.ctlFont}px"
            title="上一首"
            aria-label="上一首"
            disabled={!media?.available || !media.canPrev}
            onclick={() => onmediacontrol("previous")}>⏮</button
          >
          <button
            id="btn-float-media-toggle"
            class="pill"
            style="padding:0 6px; font-size:{M.ctlFont}px"
            title={media?.playing ? "暂停" : "播放"}
            aria-label={media?.playing ? "暂停" : "播放"}
            disabled={!media?.available || (!media.canPlay && !media.canPause)}
            onclick={() => onmediacontrol("toggle")}>{media?.playing ? "⏸" : "▶"}</button
          >
          <button
            id="btn-float-media-next"
            class="pill"
            style="padding:0 6px; font-size:{M.ctlFont}px"
            title="下一首"
            aria-label="下一首"
            disabled={!media?.available || !media.canNext}
            onclick={() => onmediacontrol("next")}>⏭</button
          >
          <span
            id="music-track"
            class="min-w-0 flex-1 truncate text-[var(--text-dim)]"
            style="font-size:{M.meta}px"
            title={media ? `${media.title ?? ""}${media.artist ? " · " + media.artist : ""}` : ""}
          >
            {media?.title ?? "未知标题"}{media?.artist ? ` · ${media.artist}` : ""}
          </span>
        </div>
        <!-- 细进度条：有位置信息才显示，不占位 -->
        {#if progress !== null}
          <div class="mt-1 h-[3px] w-full overflow-hidden rounded-full bg-[var(--range-track)]" aria-hidden="true">
            <div
              id="music-progress"
              class="h-full rounded-full bg-[var(--accent)]"
              style="width:{Math.round(progress * 100)}%"
            ></div>
          </div>
        {/if}
      </div>
    </div>
  {:else}
    <!-- ───────────── 设备模式（原界面） ───────────── -->
    <div class="drag-bar flex items-center justify-between gap-2" data-tauri-drag-region>
      <span
        class="glow-title font-semibold tracking-[-0.01em]"
        style="font-size:{D.model}px"
        data-tauri-drag-region>EDIFIER</span
      >
      <span class="flex items-center" style="gap:{Math.max(2, D.pillGap - 1)}px">
        <button
          id="btn-float-size"
          class="winbtn"
          style="height:{D.btn}px; width:{D.btn}px; font-size:{D.btnFont}px"
          title={`切换迷你窗大小（当前：${SIZES[sizeIndex].label}）`}
          aria-label="切换迷你窗大小"
          onclick={nextSize}>⤢</button
        >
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
          style="width:{D.ring - (tier === 's' ? 8 : 10)}px; height:{D.ring - (tier === 's' ? 8 : 10)}px;"
        >
          <div class="text-center leading-none">
            <div class="num font-semibold tracking-[-0.02em]" style="font-size:{D.ringText}px">
              {snap.connected ? pct(snap.batteryPercent) : "--"}
            </div>
            {#if snap.charging}
              <div class="mt-0.5 text-[var(--accent)]" style="font-size:{Math.max(8, D.status - 2)}px">充电</div>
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

    <!-- 歌词单行（用户 2026-12-21 第 5 条）：显示当前这一句，随播放位置走。
         没有歌词时不占位——迷你窗高度本来就紧。 -->
    {#if lyric}
      <div
        id="float-lyric"
        class="truncate text-center font-medium tracking-[-0.01em]"
        style="font-size:{D.pill + 1}px; color: var(--accent);"
        title={lyric}
      >
        {lyric}
      </div>
    {/if}

    <!-- 系统媒体（Windows SMTC）：迷你窗口里直接放上一首/播放/下一首 -->
    <div class="flex items-center" style="gap:{Math.max(2, D.pillGap - 1)}px" aria-label="媒体播放控制">
      <button
        id="btn-float-media-prev"
        class="pill"
        style="padding:0 5px; font-size:{D.media}px"
        title="上一首"
        aria-label="上一首"
        disabled={busy || !media?.available || !media.canPrev}
        onclick={() => onmediacontrol("previous")}>⏮</button
      >
      <button
        id="btn-float-media-toggle"
        class="pill"
        style="padding:0 5px; font-size:{D.media}px"
        title={media?.playing ? "暂停" : "播放"}
        aria-label={media?.playing ? "暂停" : "播放"}
        disabled={busy || !media?.available || (!media.canPlay && !media.canPause)}
        onclick={() => onmediacontrol("toggle")}>{media?.playing ? "⏸" : "▶"}</button
      >
      <button
        id="btn-float-media-next"
        class="pill"
        style="padding:0 5px; font-size:{D.media}px"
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
