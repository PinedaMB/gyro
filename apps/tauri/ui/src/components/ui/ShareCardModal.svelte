<script lang="ts" generics="AspectId extends string = string">
  import { Ban, Check, Copy, Download, Share2 } from "lucide-svelte";
  import type { Snippet } from "svelte";
  import { fade } from "svelte/transition";
  import { copyCardPng, saveCardPng, shareCardPng } from "../../lib/cardExport";
  import { CARD_MOODS, getCardMood, type CardMoodId } from "../../lib/cardMoods";
  import { t } from "../../lib/i18n.svelte";
  import {
    LYRICS_CARD_THEMES,
    coverSwatchGradient,
    type LyricsCardThemeId,
  } from "../../lib/lyricsCard";
  import ModalSheet from "../ModalSheet.svelte";

  interface Props {
    open: boolean;
    title: string;
    aspects: readonly { id: AspectId; label: string }[];
    aspect: AspectId;
    theme: LyricsCardThemeId;
    mood?: CardMoodId;
    canvasEl: HTMLCanvasElement | null;
    canvasClass?: string;
    coverThumbUrl?: string | null;
    ambientRgb: [number, number, number] | null;
    getFilename: () => string;
    getShareTitle: () => string;
    getShareText: () => string;
    savedMessage: string;
    copiedMessage: string;
    onClose: () => void;
    extraControls?: Snippet;
  }

  let {
    open,
    title,
    aspects,
    aspect = $bindable(),
    theme = $bindable(),
    mood = $bindable<CardMoodId>("none"),
    canvasEl = $bindable(null),
    canvasClass = "",
    coverThumbUrl = null,
    ambientRgb,
    getFilename,
    getShareTitle,
    getShareText,
    savedMessage,
    copiedMessage,
    onClose,
    extraControls,
  }: Props = $props();

  let busy = $state(false);
  let copied = $state(false);
  let saved = $state(false);
  let feedback = $state<{ text: string; kind: "ok" | "err" } | null>(null);
  let feedbackTimer: number | undefined;
  let savedTimer: number | undefined;
  let copiedTimer: number | undefined;

  $effect(() => () => {
    window.clearTimeout(feedbackTimer);
    window.clearTimeout(savedTimer);
    window.clearTimeout(copiedTimer);
  });

  function showModalFeedback(text: string, kind: "ok" | "err" = "ok") {
    feedback = { text, kind };
    window.clearTimeout(feedbackTimer);
    feedbackTimer = window.setTimeout(() => {
      feedback = null;
    }, 2600);
  }

  function markSaved() {
    saved = true;
    showModalFeedback(savedMessage);
    window.clearTimeout(savedTimer);
    savedTimer = window.setTimeout(() => (saved = false), 2000);
  }

  async function handleDownload() {
    if (!canvasEl || busy) return;
    busy = true;
    try {
      const res = await saveCardPng(canvasEl, getFilename());
      if (res.ok) {
        markSaved();
      } else {
        showModalFeedback(res.error || t("spin.copy_failed"), "err");
      }
    } catch {
      showModalFeedback(t("spin.copy_failed"), "err");
    } finally {
      busy = false;
    }
  }

  async function handleShare() {
    if (!canvasEl || busy) return;
    busy = true;
    try {
      const res = await shareCardPng(canvasEl, {
        filename: getFilename(),
        title: getShareTitle(),
        text: getShareText(),
      });
      if (res.savedFallback) {
        markSaved();
      } else if (!res.ok && !res.cancelled) {
        showModalFeedback(res.error || t("spin.copy_failed"), "err");
      }
    } catch {
      showModalFeedback(t("spin.copy_failed"), "err");
    } finally {
      busy = false;
    }
  }

  async function handleCopy() {
    if (!canvasEl || busy) return;
    busy = true;
    try {
      const res = await copyCardPng(canvasEl, getShareText());
      if (res.ok) {
        copied = true;
        showModalFeedback(copiedMessage);
        window.clearTimeout(copiedTimer);
        copiedTimer = window.setTimeout(() => (copied = false), 1800);
      } else {
        showModalFeedback(res.error || t("spin.copy_failed"), "err");
      }
    } catch {
      showModalFeedback(t("spin.copy_failed"), "err");
    } finally {
      busy = false;
    }
  }
</script>

<ModalSheet {open} {title} label={title} closeLabel={t("spin.close")} maxWidth={820} {onClose}>
  <div class="p-4 sm:p-5 md:p-6 flex flex-col md:grid md:grid-cols-[minmax(0,1fr)_272px] gap-4 md:gap-6 md:items-stretch">
    <!-- Live high-DPI canvas preview -->
    <div class="flex items-center justify-center rounded-2xl bg-[var(--bg)]/50 border border-[var(--border)]/70 p-3 sm:p-4 md:p-5 min-h-[260px]">
      <canvas
        bind:this={canvasEl}
        class="rounded-2xl [box-shadow:var(--shadow-hero)] {canvasClass}"
      ></canvas>
    </div>

    <!-- Controls & Action buttons -->
    <div class="flex flex-col justify-between gap-4 min-w-0">
      <!-- Theme, aspect & optional extra controls -->
      <div class="space-y-3.5">
        <div class="flex items-center justify-between gap-3 flex-wrap md:flex-col md:items-stretch md:gap-3.5">
          <div class="flex items-center gap-2 flex-wrap" role="radiogroup" aria-label={t("lyrics.card_theme")}>
            {#each LYRICS_CARD_THEMES as item}
              <button
                type="button"
                role="radio"
                aria-checked={theme === item.id}
                aria-label={item.id}
                class="relative w-7 h-7 md:w-8 md:h-8 rounded-full border-2 overflow-hidden transition-transform active:scale-90 {theme === item.id
                  ? 'border-[var(--accent-bright)] scale-110 shadow-md'
                  : 'border-[var(--border-strong)] opacity-80 hover:opacity-100'}"
                style="background: {item.id === 'cover' ? coverSwatchGradient(ambientRgb) : item.swatch};"
                onclick={() => (theme = item.id)}
              >
                {#if item.id === "blur" && coverThumbUrl}
                  <img
                    src={coverThumbUrl}
                    alt=""
                    class="w-full h-full object-cover scale-125 blur-[2px]"
                  />
                {/if}
              </button>
            {/each}
          </div>

          <div class="inline-flex md:grid md:grid-flow-col md:auto-cols-fr items-center rounded-full p-0.5 bg-[var(--surface)] border border-[var(--border)] text-[12px] font-bold">
            {#each aspects as item (item.id)}
              <button
                type="button"
                aria-pressed={aspect === item.id}
                class="px-2.5 py-1 md:py-1.5 rounded-full transition-colors text-center {aspect === item.id
                  ? 'bg-[var(--accent)] text-[var(--accent-ink,#ffffff)]'
                  : 'text-[var(--text-muted)] hover:text-[var(--text)]'}"
                onclick={() => (aspect = item.id)}
              >
                {item.label}
              </button>
            {/each}
          </div>
        </div>

        <!-- Mood selector -->
        <div class="space-y-1.5">
          <div class="flex items-center justify-between gap-2 text-[11px] font-bold uppercase tracking-[0.08em] text-[var(--text-muted)]">
            <span>{t("lyrics.card_mood")}</span>
            {#if mood !== "none"}
              <span class="normal-case tracking-normal font-semibold text-[var(--accent-bright)]">
                {t(getCardMood(mood).labelKey)}
              </span>
            {/if}
          </div>
          <div
            class="flex items-center gap-1.5 flex-wrap md:grid md:grid-cols-5"
            role="radiogroup"
            aria-label={t("lyrics.card_mood")}
          >
            {#each CARD_MOODS as item (item.id)}
              {@const label = t(item.labelKey)}
              <button
                type="button"
                role="radio"
                aria-checked={mood === item.id}
                aria-label={label}
                title={label}
                class="w-10 h-10 md:w-auto rounded-xl border inline-flex items-center justify-center transition-[transform,border-color,background-color] active:scale-90 {mood === item.id
                  ? 'bg-[var(--accent-soft)] border-[var(--accent-bright)] shadow-sm scale-[1.03]'
                  : 'bg-[var(--surface)] border-[var(--border)] hover:border-[var(--border-strong)] hover:bg-[var(--surface-hover)]'}"
                onclick={() => (mood = item.id)}
              >
                {#if item.asset}
                  <img
                    src={item.asset}
                    alt=""
                    loading="lazy"
                    decoding="async"
                    class="w-6 h-6 object-contain pointer-events-none select-none"
                  />
                {:else}
                  <Ban size={15} class="text-[var(--text-muted)]" />
                {/if}
              </button>
            {/each}
          </div>
        </div>

        {#if extraControls}
          {@render extraControls()}
        {/if}
      </div>

      <div class="space-y-2.5">
        {#if feedback}
          <div
            transition:fade={{ duration: 140 }}
            role="status"
            aria-live="polite"
            class="flex items-center justify-center gap-1.5 px-3 py-1.5 rounded-xl text-[12px] font-semibold border {feedback.kind === 'err'
              ? 'bg-[var(--danger)]/12 border-[var(--danger)]/30 text-[var(--danger-text)]'
              : 'bg-[var(--accent-soft)] border-[var(--accent-border)] text-[var(--accent-bright)]'}"
          >
            {#if feedback.kind === "ok"}
              <Check size={13} />
            {/if}
            <span>{feedback.text}</span>
          </div>
        {/if}

        <!-- Action buttons -->
        <div class="flex items-center gap-2 md:flex-col md:items-stretch">
          <button
            type="button"
            class="pill-btn primary flex-1 md:flex-none md:w-full justify-center !py-2.5"
            disabled={busy}
            onclick={() => void handleShare()}
          >
            <Share2 size={14} />
            {t("spin.share")}
          </button>
          <div class="flex items-center gap-2">
            <button
              type="button"
              class="pill-btn justify-center !px-3.5 !py-2.5 md:flex-1"
              disabled={busy}
              title={t("lyrics.card_save")}
              aria-label={t("lyrics.card_save")}
              onclick={() => void handleDownload()}
            >
              {#if saved}
                <Check size={14} class="text-[var(--accent-bright)]" />
              {:else}
                <Download size={14} />
              {/if}
              PNG
            </button>
            <button
              type="button"
              class="pill-btn justify-center !w-10 !h-10 !p-0 md:!w-auto md:!h-auto md:!px-3.5 md:!py-2.5 md:flex-1 shrink-0"
              disabled={busy}
              title={t("spin.copy")}
              aria-label={t("spin.copy")}
              onclick={() => void handleCopy()}
            >
              {#if copied}
                <Check size={14} class="text-[var(--accent-bright)]" />
              {:else}
                <Copy size={14} />
              {/if}
              <span class="hidden md:inline">{t("spin.copy")}</span>
            </button>
          </div>
        </div>
      </div>
    </div>
  </div>
</ModalSheet>
