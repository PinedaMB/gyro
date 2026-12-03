<script lang="ts">
  import {
    RICHSYNC_LEAD_SECS,
    computeFeatheredSweepGradient,
    computeLetterFrameInto,
    getWordPhase,
    groupKaraokeWords,
    hasJoiningScript,
    type LetterFrame,
    type WordPhase,
  } from "../../lib/karaokeAnim";
  import type { LyricWord, SyncedLyricLine } from "../../lib/types";

  interface Props {
    line: SyncedLyricLine;
    active: boolean;
    playing: boolean;
    offsetSecs: number;
    reducedMotion: boolean;
    docHidden: boolean;
    getExactPos: () => number;
    variant?: "sidebar" | "party";
    showRomanization?: boolean;
    showTranslation?: boolean;
    translatedText?: string | null;
  }

  let {
    line,
    active,
    playing,
    offsetSecs,
    reducedMotion,
    docHidden,
    getExactPos,
    variant = "sidebar",
    showRomanization = false,
    showTranslation = false,
    translatedText = null,
  }: Props = $props();

  let mainContainer = $state<HTMLSpanElement | null>(null);
  let bgContainer = $state<HTMLSpanElement | null>(null);

  let isParty = $derived(variant === "party");
  let resolvedTranslation = $derived(translatedText || line.translation || null);

  type EntryLastPhase = WordPhase | "";
  type KaraokeEntry =
    | {
        kind: "letters";
        word: LyricWord;
        els: HTMLSpanElement[];
        charStart: number;
        wordCharCount: number;
        lastPhase: EntryLastPhase;
      }
    | {
        kind: "join";
        word: LyricWord;
        el: HTMLSpanElement;
        lastPhase: EntryLastPhase;
      };

  function collectEntries(
    container: HTMLSpanElement | null,
    words: LyricWord[] | undefined,
  ): KaraokeEntry[] {
    if (!container || !words || words.length === 0) return [];
    const spanMap = new Map<string, HTMLSpanElement[]>();
    const nodes = container.querySelectorAll<HTMLSpanElement>("[data-k-key]");
    for (const node of nodes) {
      const key = node.dataset.kKey;
      if (!key) continue;
      const list = spanMap.get(key);
      if (list) list.push(node);
      else spanMap.set(key, [node]);
    }

    const clusters = groupKaraokeWords(words);
    const out: KaraokeEntry[] = [];
    for (let cIdx = 0; cIdx < clusters.length; cIdx++) {
      const cluster = clusters[cIdx];
      if (cluster.kind === "space") continue;
      for (let sIdx = 0; sIdx < cluster.segments.length; sIdx++) {
        const seg = cluster.segments[sIdx];
        const els = spanMap.get(`${cIdx}:${sIdx}`);
        if (!els || els.length === 0) continue;
        if (hasJoiningScript(seg.text)) {
          out.push({ kind: "join", word: seg.word, el: els[0], lastPhase: "" });
        } else {
          out.push({
            kind: "letters",
            word: seg.word,
            els,
            charStart: seg.charStart,
            wordCharCount: seg.wordCharCount,
            lastPhase: "",
          });
        }
      }
    }
    return out;
  }

  $effect(() => {
    if (!active) return;
    const isPlaying = playing;
    const offset = offsetSecs;
    const reduce = reducedMotion;
    const hidden = docHidden;
    const mEl = mainContainer;
    const bEl = bgContainer;

    const entries = [
      ...collectEntries(mEl, line.words),
      ...collectEntries(bEl, line.bg_words),
    ];
    if (entries.length === 0) return;

    const frameBuf: LetterFrame = { lit: 0, liftEm: 0, scale: 1, glow: 0 };

    const paint = (tSecs: number) => {
      for (let i = 0; i < entries.length; i++) {
        const entry = entries[i];
        const phase = getWordPhase(entry.word, tSecs);

        if (entry.kind === "letters") {
          if (phase === "pending") {
            if (entry.lastPhase !== "pending") {
              for (let j = 0; j < entry.els.length; j++) {
                const el = entry.els[j];
                el.style.opacity = "0.34";
                el.style.transform = "";
              }
              entry.lastPhase = "pending";
            }
          } else if (phase === "settled") {
            if (entry.lastPhase !== "settled") {
              for (let j = 0; j < entry.els.length; j++) {
                const el = entry.els[j];
                el.style.opacity = "1";
                el.style.transform = "";
              }
              entry.lastPhase = "settled";
            }
          } else {
            const els = entry.els;
            const n = els.length;
            for (let j = 0; j < n; j++) {
              computeLetterFrameInto(
                entry.word,
                entry.charStart + j,
                entry.wordCharCount,
                tSecs,
                reduce,
                frameBuf,
              );
              const el = els[j];
              el.style.opacity = (0.34 + 0.66 * frameBuf.lit).toFixed(3);
              const hasLift = Math.abs(frameBuf.liftEm) > 0.002;
              const hasScale = Math.abs(frameBuf.scale - 1) > 0.002;
              if (hasLift || hasScale) {
                el.style.transform = `translate3d(0,${frameBuf.liftEm.toFixed(3)}em,0) scale(${frameBuf.scale.toFixed(3)})`;
              } else if (el.style.transform) {
                el.style.transform = "";
              }
            }
            entry.lastPhase = "active";
          }
        } else {
          const el = entry.el;
          if (phase === "pending") {
            if (entry.lastPhase !== "pending") {
              el.className = "karaoke-word-pending";
              el.style.backgroundImage = "";
              entry.lastPhase = "pending";
            }
          } else if (phase === "settled") {
            if (entry.lastPhase !== "settled") {
              el.className = "karaoke-word-sung";
              el.style.backgroundImage = "";
              entry.lastPhase = "settled";
            }
          } else {
            if (entry.lastPhase !== "active") {
              el.className = "karaoke-word-active";
              entry.lastPhase = "active";
            }
            el.style.backgroundImage = computeFeatheredSweepGradient(entry.word, tSecs);
          }
        }
      }
    };

    paint(getExactPos() + offset + RICHSYNC_LEAD_SECS);
    if (!isPlaying || hidden) return;

    let rafId = 0;
    const tick = () => {
      paint(getExactPos() + offset + RICHSYNC_LEAD_SECS);
      rafId = requestAnimationFrame(tick);
    };
    rafId = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(rafId);
  });
</script>

{#snippet renderWords(words: LyricWord[])}
  {#each groupKaraokeWords(words) as cluster, cIdx}{#if cluster.kind === "space"}{cluster.text}{:else}<span class={cluster.nowrap ? "karaoke-word-nowrap" : "karaoke-word-group"}>{#each cluster.segments as seg, sIdx}{#if hasJoiningScript(seg.text)}<span
          class="karaoke-word-pending"
          data-k-key={`${cIdx}:${sIdx}`}
        >{seg.text}</span>{:else}{#each seg.chars as ch, offset (offset)}<span
          class="karaoke-letter"
          data-k-key={`${cIdx}:${sIdx}`}
        >{ch}</span>{/each}{/if}{/each}</span>{/if}{/each}
{/snippet}

{#if active && line.words && line.words.length > 0}
  <span bind:this={mainContainer}>
    {@render renderWords(line.words)}
  </span>
{:else}
  {line.text}
{/if}
{#if line.bg_text}
  <span class="{isParty ? 'party-bg-subline mt-1' : 'sb-bg-subline mt-0.5'} block">
    {#if active && line.bg_words && line.bg_words.length > 0}
      <span bind:this={bgContainer}>
        {@render renderWords(line.bg_words)}
      </span>
    {:else}
      {line.bg_text}
    {/if}
  </span>
{/if}
{#if showRomanization && line.romanized}
  <span
    class="block font-medium leading-snug text-[var(--text-muted)] {isParty
      ? 'text-[14px] lg:text-[17px] mt-1'
      : 'text-[12px] mt-0.5'}"
  >
    {line.romanized}
  </span>
{/if}
{#if showTranslation && resolvedTranslation}
  <span
    class="block font-medium leading-snug text-[var(--accent-bright)]/85 {isParty
      ? 'text-[15px] lg:text-[18px] mt-1'
      : 'text-[12.5px] mt-0.5'}"
  >
    {resolvedTranslation}
  </span>
{/if}
