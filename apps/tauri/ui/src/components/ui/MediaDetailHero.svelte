<script lang="ts">
  import { ArrowLeft, ChevronRight, Play } from "lucide-svelte";
  import type { Snippet } from "svelte";
  import { t } from "../../lib/i18n.svelte";

  interface Props {
    title: string;
    eyebrow?: string | null;
    onEyebrowClick?: () => void;
    description?: string | null;
    badge: string;
    badgeTone?: "accent" | "neutral";
    metaText?: string | null;
    loadingMeta?: boolean;
    playLabel: string;
    playDisabled?: boolean;
    onBack: () => void;
    onPlay: () => void;
    topRight?: Snippet;
    artwork: Snippet;
    leftActions?: Snippet;
    rightActions?: Snippet;
    footer?: Snippet;
  }

  let {
    title,
    eyebrow = null,
    onEyebrowClick,
    description = null,
    badge,
    badgeTone = "accent",
    metaText = null,
    loadingMeta = false,
    playLabel,
    playDisabled = false,
    onBack,
    onPlay,
    topRight,
    artwork,
    leftActions,
    rightActions,
    footer,
  }: Props = $props();
</script>

<aside class="lg:sticky lg:top-8 flex flex-col items-center text-center gap-3 lg:gap-4">
  <div class="w-full flex items-center justify-between gap-2">
    <button
      type="button"
      class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full text-[12.5px] font-semibold text-[var(--text-muted)] hover:text-[var(--text)] bg-[var(--surface)] hover:bg-[var(--surface-hover)] transition-all active:scale-95"
      title={t("nav.back")}
      onclick={onBack}
    >
      <ArrowLeft size={15} />
      {t("nav.back")}
    </button>

    {#if topRight}
      {@render topRight()}
    {/if}
  </div>

  {#if eyebrow}
    {#if onEyebrowClick}
      <button
        type="button"
        class="inline-flex items-center gap-0.5 px-2.5 py-0.5 rounded-full text-[13px] font-semibold text-[var(--text)]/90 hover:text-[var(--accent-bright)] active:scale-95 transition-colors max-w-full"
        title={t("ctx.go_artist")}
        onclick={onEyebrowClick}
      >
        <span class="truncate">{eyebrow}</span>
        <ChevronRight size={14} class="shrink-0 opacity-60" />
      </button>
    {:else}
      <span class="text-[12.5px] sm:text-[13px] font-semibold text-[var(--text-muted)] truncate max-w-full">
        {eyebrow}
      </span>
    {/if}
  {/if}

  {@render artwork()}

  <div class="space-y-1 max-w-[300px]">
    <h1 class="text-[22px] sm:text-[25px] font-black tracking-[-0.025em] leading-tight">
      {title}
    </h1>
    {#if description}
      <p class="text-[12.5px] sm:text-[13px] text-[var(--text-muted)] leading-snug line-clamp-2">
        {description}
      </p>
    {/if}
    <div class="flex items-center justify-center gap-2 text-[12px] sm:text-[12.5px] font-medium text-[var(--text-muted)] pt-0.5">
      <span
        class="px-2 py-0.5 rounded-full text-[10px] sm:text-[10.5px] font-bold uppercase tracking-wider {badgeTone ==='accent'?'bg-[var(--accent-soft)] text-[var(--accent-bright)]':'bg-[var(--surface)] text-[var(--text)]/90'}"
      >
        {badge}
      </span>
      {#if loadingMeta}
        <span>·</span>
        <span class="inline-block h-3.5 w-20 rounded-md skeleton" aria-hidden="true"></span>
      {:else if metaText}
        <span>·</span>
        <span class="numeric">{metaText}</span>
      {/if}
    </div>
  </div>

  <div class="w-full grid grid-cols-[1fr_auto_1fr] items-center gap-3 sm:gap-4 pt-1">
    <div class="flex items-center justify-end gap-3 sm:gap-4">
      {#if leftActions}
        {@render leftActions()}
      {/if}
    </div>

    <button
      type="button"
      class="play-circle w-14 h-14 sm:w-[60px] sm:h-[60px] disabled:opacity-35 disabled:cursor-not-allowed"
      disabled={playDisabled}
      title={playLabel}
      aria-label={playLabel}
      onclick={onPlay}
    >
      <Play size={22} fill="currentColor" class="translate-x-[1.5px]" />
    </button>

    <div class="flex items-center justify-start gap-3 sm:gap-4">
      {#if rightActions}
        {@render rightActions()}
      {/if}
    </div>
  </div>

  {#if footer}
    {@render footer()}
  {/if}
</aside>
