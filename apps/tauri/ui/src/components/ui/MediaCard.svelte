<script lang="ts">
  import { Film, Pause, Play } from "lucide-svelte";
  import CoverImage from "../CoverImage.svelte";
  import EqBars from "./EqBars.svelte";

  interface Props {
    variant?: "square" | "circle" | "video";
    title: string;
    subtitle?: string | number | null;
    imageUrl?: string | null;
    fallbackImageUrl?: string | null;
    fallbackIcon?: string;
    badge?: string | null;
    durationLabel?: string | null;
    active?: boolean;
    playing?: boolean;
    showPlayButton?: boolean;
    wrapTitleOnMobile?: boolean;
    class?: string;
    onclick: (e: MouseEvent) => void;
    oncontextmenu?: (e: MouseEvent) => void;
  }

  let {
    variant = "square",
    title,
    subtitle = null,
    imageUrl = null,
    fallbackImageUrl = null,
    fallbackIcon,
    badge = null,
    durationLabel = null,
    active = false,
    playing = false,
    showPlayButton = false,
    wrapTitleOnMobile = variant === "square",
    class: className = "",
    onclick,
    oncontextmenu,
  }: Props = $props();

  let effectiveFallbackIcon = $derived(fallbackIcon ?? (variant === "circle" ? "👤" : "♪"));
</script>

<button
  type="button"
  class={variant === "circle"
    ? `group p-2.5 rounded-2xl hover:bg-[var(--surface-hover)] flex flex-col items-center text-center gap-2 transition-colors active:scale-[0.985] ${className}`
    : `group p-2 rounded-2xl hover:bg-[var(--surface-hover)] text-left flex flex-col gap-2 transition-colors active:scale-[0.985] ${className}`}
  {onclick}
  {oncontextmenu}
>
  {#if variant === "circle"}
    <div
      class="relative w-full aspect-square rounded-full overflow-hidden border border-[var(--border)] [box-shadow:var(--shadow-card)]"
    >
      <CoverImage
        class="w-full h-full transition-transform duration-300 group-hover:scale-[1.04]"
        src={imageUrl}
        fallbackSrc={fallbackImageUrl}
        alt=""
        fallbackIcon={effectiveFallbackIcon}
        targetPx={256}
      />
    </div>
    <strong class="w-full text-[13.5px] font-bold truncate {active ? 'text-[var(--accent-bright)]' : ''}">
      {title}
    </strong>
    {#if subtitle}
      <span class="text-[11.5px] text-[var(--text-muted)] truncate w-full -mt-1">
        {subtitle}
      </span>
    {/if}
  {:else if variant === "video"}
    <div
      class="relative w-full aspect-video rounded-xl overflow-hidden bg-black/40 border border-[var(--border)] [box-shadow:var(--shadow-card)]"
    >
      <CoverImage
        class="w-full h-full object-cover transition-transform duration-300 group-hover:scale-[1.03]"
        src={imageUrl}
        fallbackSrc={fallbackImageUrl}
        alt=""
        targetPx={544}
      />
      <div
        aria-hidden="true"
        class="absolute inset-0 bg-black/35 opacity-0 group-hover:opacity-100 group-focus-visible:opacity-100 transition-opacity flex items-center justify-center"
      >
        <span
          class="w-11 h-11 rounded-full bg-[var(--accent)] text-[var(--accent-ink,#ffffff)] flex items-center justify-center shadow-lg"
        >
          <Play size={18} fill="currentColor" class="translate-x-[1px]" />
        </span>
      </div>
      {#if badge}
        <span
          class="absolute top-2 left-2 inline-flex items-center gap-1 px-2 py-0.5 rounded-md text-[10px] font-extrabold uppercase tracking-wider bg-black/75 text-[var(--gold-bright)] border border-white/10"
        >
          <Film size={10} aria-hidden="true" />
          {badge}
        </span>
      {/if}
      {#if durationLabel}
        <span
          class="absolute bottom-2 right-2 px-1.5 py-0.5 rounded-md text-[10.5px] font-bold bg-black/75 text-white numeric"
        >
          {durationLabel}
        </span>
      {/if}
    </div>
    <div class="px-0.5 space-y-0.5 min-w-0 w-full">
      <strong
        class="block w-full text-[13.5px] md:text-[14px] font-bold {wrapTitleOnMobile
          ? 'max-md:line-clamp-2 max-md:leading-snug max-md:whitespace-normal md:truncate'
          : 'truncate'} {active ? 'text-[var(--accent-bright)]' : ''}"
      >
        {title}
      </strong>
      {#if subtitle}
        <span class="block text-[12px] md:text-[12.5px] text-[var(--text-muted)] truncate w-full">
          {subtitle}
        </span>
      {/if}
    </div>
  {:else}
    <div
      class="relative w-full aspect-square rounded-xl overflow-hidden border border-[var(--border)] [box-shadow:var(--shadow-card)]"
    >
      <CoverImage
        class="w-full h-full object-cover transition-transform duration-300 group-hover:scale-[1.03]"
        src={imageUrl}
        fallbackSrc={fallbackImageUrl}
        alt=""
        fallbackIcon={effectiveFallbackIcon}
        targetPx={256}
      />
      {#if badge}
        <span
          class="absolute top-2 left-2 px-2 py-0.5 rounded-md text-[10.5px] font-bold bg-black/70 text-white numeric"
        >
          {badge}
        </span>
      {/if}
      {#if showPlayButton}
        <span
          aria-hidden="true"
          class="absolute bottom-2 right-2 w-9 h-9 rounded-full inline-flex items-center justify-center bg-[var(--accent)] text-[var(--accent-ink,#ffffff)] shadow-lg transition-[transform,opacity] {active
            ? 'opacity-100 scale-100'
            : 'opacity-0 translate-y-1 group-hover:opacity-100 group-hover:translate-y-0 group-focus-visible:opacity-100 group-focus-visible:translate-y-0'}"
        >
          {#if active && playing}
            <EqBars size="sm" />
          {:else if active}
            <Pause size={15} fill="currentColor" />
          {:else}
            <Play size={15} fill="currentColor" class="translate-x-[1px]" />
          {/if}
        </span>
      {/if}
    </div>
    <div class="px-0.5 space-y-0.5 min-w-0 w-full">
      <strong
        class="block w-full text-[13.5px] md:text-[14px] font-bold {wrapTitleOnMobile
          ? 'max-md:line-clamp-2 max-md:leading-snug max-md:whitespace-normal md:truncate'
          : 'truncate'} {active ? 'text-[var(--accent-bright)]' : ''}"
      >
        {title}
      </strong>
      {#if subtitle}
        <span class="block text-[12px] md:text-[12.5px] text-[var(--text-muted)] truncate w-full">
          {subtitle}
        </span>
      {/if}
    </div>
  {/if}
</button>
