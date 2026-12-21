<script lang="ts">
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import type { StateDto } from "../lib/types";

  // 迷你模式要能直接切档（用户 2026-10-24 第 4 条），不再是只读面板；
  // 悬浮窗与主窗互斥，所以这里给一个「主窗口」按钮（同一条 set_window_mode 命令）。
  let {
    snap,
    busy,
    media,
    lyric,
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
    /// 当前该显示的歌词行（由 App.svelte 按 SMTC 播放位置算好）；null = 不显示。
    lyric: string | null;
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
  // 320 宽下原来的固定字号太挤（用户 2026-12-21 第 1 条），这一版让每个档位都留出呼吸感。
  const tier = $derived(vh >= 220 ? "l" : vh >= 175 ? "m" : "s");
  const D = $derived(
    tier === "l"
      ? { ring: 68, ringText: 16, model: 14, status: 11, pill: 12, padX: 16, padTop: 10, padBottom: 12, gap: 8, pillGap: 6, btn: 22, btnFont: 12, media: 11, foot: 11, pillPad: "4px 10px" }
      : tier === "m"
        ? { ring: 50, ringText: 13, model: 12, status: 10, pill: 11, padX: 12, padTop: 6, padBottom: 8, gap: 6, pillGap: 4, btn: 18, btnFont: 10, media: 10, foot: 10, pillPad: "2px 8px" }
        : { ring: 38, ringText: 11, model: 11, status: 10, pill: 10, padX: 10, padTop: 4, padBottom: 6, gap: 4, pillGap: 3, btn: 16, btnFont: 9, media: 10, foot: 10, pillPad: "1px 6px" },
  );
  const pillStyle = $derived(`padding: ${D.pillPad}; font-size: ${D.pill}px;`);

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

<div
  class="floating-root flex h-full flex-col"
  data-tier={tier}
  data-vh={vh}
  data-bg={background ? "1" : undefined}
  style="gap:{D.gap}px; padding:{D.padTop}px {D.padX}px {D.padBottom}px;{background
    ? ` background-image: url(${background}); background-size: cover; background-position: center;`
    : ''}"
>
  <!-- 背景图之上的暗化层：保证文字在任意照片上都读得清。没有背景图时不渲染。 -->
  {#if background}
    <div
      class="pointer-events-none absolute inset-0 rounded-[inherit]"
      style="background: rgba(0,0,0,{backgroundDim / 100});"
      aria-hidden="true"
    ></div>
  {/if}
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

  <!-- 电量环 + 型号/状态（用户 2026-12-21 第 6 条：要用圆环显示电量） -->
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

  <!-- 歌词（用户 2026-12-21 第 5 条）：显示当前这一句，随播放位置走。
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
</div>
