// 把 MainView 的降噪/音效两块改成「按设备组表渲染」（用户 2026-10-24 第 2/5 条）。
// 用 indexOf 定位而不是正则：正则在多行 + 花括号上很容易漏（上一版就写错了）。
const fs = require("node:fs");
const path = "app/src/components/MainView.svelte";
let s = fs.readFileSync(path, "utf8");
const before = s;

const MARK = "{/each}";
const ancStart = s.indexOf("{#each ancLevels as lv (lv)}");
const ancEnd = ancStart < 0 ? -1 : s.indexOf(MARK, ancStart);
const eqStart = s.indexOf("{#each Object.entries(eqNames) as [k, name] (k)}");
const eqEnd = eqStart < 0 ? -1 : s.indexOf(MARK, eqStart);

if (ancStart < 0 || ancEnd < 0 || eqStart < 0 || eqEnd < 0 || ancStart > eqStart) {
  console.error(`未命中定位：ancStart=${ancStart} ancEnd=${ancEnd} eqStart=${eqStart} eqEnd=${eqEnd}`);
  process.exit(1);
}

const ancNew = `{#each snap.ancModes as mode (mode.level)}
            <button
              class="pill"
              class:active={snap.ancLevel === mode.level}
              disabled={busy || !snap.supportsAnc}
              onclick={() => onsetanc(mode.level, mode.adjustableGain ? ancGain : null)}
            >
              {mode.name}
            </button>
          ${MARK}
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
        {/if}`;

const eqNew = `{#each snap.eqPresets as p (p.level)}
            <button
              class="pill"
              class:active={snap.eqLevel === p.level}
              disabled={busy}
              onclick={() => onseteq(p.level)}
            >
              {p.name}
            </button>
          ${MARK}`;

// 从后往前替换，避免前面的替换让后面的偏移失效。
s = s.slice(0, eqStart) + eqNew + s.slice(eqEnd + MARK.length);
s = s.slice(0, ancStart) + ancNew + s.slice(ancEnd + MARK.length);

fs.writeFileSync(path, s);
console.log(`已替换 ANC + EQ，长度 ${before.length} → ${s.length}`);
