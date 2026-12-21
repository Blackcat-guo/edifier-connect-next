<script lang="ts">
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import type { StateDto } from "../lib/types";

  // 迷你模式要能直接切档（用户 2026-10-24 第 4 条），不再是只读面板；
  // 悬浮窗与主窗互斥，所以这里给一个「主窗口」按钮（同一条 set_window_mode 命令）。
  let {
    snap,
    busy,
    media,
    onsetanc,
    onseteq,
    onmediacontrol,
    onwindowmode,
  }: {
    snap: StateDto;
    busy: boolean;
    /// 系统媒体会话（Windows SMTC）；Android 为 null。
    media: import("../lib/types").MediaInfo | null;
    onsetanc: (level: number, progress: number | null) => void;
    onseteq: (level: number) => void;
    onmediacontrol: (action: "toggle" | "play" | "pause" | "next" | "previous") => void;
    onwindowmode: (mode: "main" | "floating") => void;
  } = $props();

  const pct = (v: number | null) => (v === null ? "--" : `${v}%`);
  const isAndroid = /Android/i.test(navigator.userAgent);
  // 悬浮窗无边框，没有系统关闭按钮；给它一个自己的入口。
  // 用 hide 而不是 close：close 会销毁 webview，旧版之后再也打不开迷你窗。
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

<div class="floating-root flex h-full flex-col gap-2 px-3.5 pb-3 pt-2.5">
  <div class="drag-bar flex items-center justify-between gap-2" data-tauri-drag-region>
    <span class="glow-title text-[12px] font-semibold tracking-[-0.01em]" data-tauri-drag-region>EDIFIER</span>
    <span class="num text-[13px] font-semibold tracking-[-0.01em]" data-tauri-drag-region>
      {snap.connected ? pct(snap.batteryPercent) : "未连接"}
    </span>
    <span class="flex items-center gap-1">
      <button
        id="btn-to-main"
        class="winbtn !h-[18px] !w-[18px] text-[10px]"
        title="回到主窗口"
        aria-label="回到主窗口"
        onclick={toMain}>▢</button
      >
      <button
        class="winbtn winbtn-close !h-[18px] !w-[18px]"
        title="关闭迷你窗口"
        aria-label="关闭迷你窗口"
        onclick={close}>✕</button
      >
    </span>
  </div>

  <!-- 系统媒体（Windows SMTC）：迷你窗口里直接放上一首/播放/下一首 -->
  <div class="flex items-center gap-1 text-[10px] text-[var(--text-dim)]" aria-label="媒体播放控制">
    <button
      id="btn-float-media-prev"
      class="pill !px-1.5 !py-0 text-[10px]"
      title="上一首"
      aria-label="上一首"
      disabled={busy || !media?.available || !media.canPrev}
      onclick={() => onmediacontrol("previous")}>⏮</button
    >
    <button
      id="btn-float-media-toggle"
      class="pill !px-1.5 !py-0 text-[10px]"
      title={media?.playing ? "暂停" : "播放"}
      aria-label={media?.playing ? "暂停" : "播放"}
      disabled={busy || !media?.available || (!media.canPlay && !media.canPause)}
      onclick={() => onmediacontrol("toggle")}>{media?.playing ? "⏸" : "▶"}</button
    >
    <button
      id="btn-float-media-next"
      class="pill !px-1.5 !py-0 text-[10px]"
      title="下一首"
      aria-label="下一首"
      disabled={busy || !media?.available || !media.canNext}
      onclick={() => onmediacontrol("next")}>⏭</button
    >
    <span class="min-w-0 flex-1 truncate" title={media?.title ?? ""}>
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
    <div class="flex flex-wrap gap-1" role="group" aria-label="降噪模式">
      {#each snap.ancModes as mode (mode.level)}
        <button
          class="pill !px-2 !py-0.5 text-[11px]"
          class:active={snap.ancLevel === mode.level}
          disabled={busy || !snap.supportsAnc}
          onclick={() => onsetanc(mode.level, null)}>{mode.name}</button
        >
      {/each}
    </div>
    <div class="flex flex-wrap gap-1" role="group" aria-label="音效预设">
      {#each snap.eqPresets as p (p.level)}
        <button
          class="pill !px-2 !py-0.5 text-[11px]"
          class:active={snap.eqLevel === p.level}
          disabled={busy}
          onclick={() => onseteq(p.level)}>{p.name}</button
        >
      {/each}
    </div>
    <div class="flex items-center justify-between text-[10px] text-[var(--text-dim)]">
      <span>降噪 {snap.ancName ?? "—"} · 音效 {snap.eqName ?? "—"}</span>
      <span title="采样率来自系统音频端点">{snap.audioFormat ?? "—"}</span>
    </div>
  {:else}
    <p class="text-[11px] text-[var(--text-dim)]">未连接耳机。切到主窗口连接后再用迷你模式。</p>
    <button class="btn w-fit px-2 py-0.5 text-[11px]" onclick={toMain}>去主窗口连接</button>
  {/if}
</div>
