<script lang="ts">
  import type { Snippet } from "svelte";

  interface Props {
    title: string;
    subtitle?: string;
    subtitleNumeric?: boolean;
    titleFor?: string;
    icon?: Snippet;
    iconTone?: "accent" | "muted";
    stackOnMobile?: boolean;
    dense?: boolean;
    class?: string;
    control?: Snippet;
    extra?: Snippet;
  }

  let {
    title,
    subtitle,
    subtitleNumeric = false,
    titleFor,
    icon,
    iconTone = "accent",
    stackOnMobile = false,
    dense = false,
    class: className = "",
    control,
    extra,
  }: Props = $props();
</script>

{#snippet topContent()}
  <div
    class={stackOnMobile
      ? "flex flex-col sm:flex-row sm:items-center justify-between gap-3"
      : "flex items-center justify-between gap-3 sm:gap-4"}
  >
    <div class="flex items-center gap-3 min-w-0 flex-1">
      {#if icon}
        <span
          class="{dense
            ? 'w-8 h-8'
            : 'w-9 h-9'} rounded-xl bg-[var(--bg)]/60 border border-[var(--border)] inline-flex items-center justify-center shrink-0 {iconTone ===
          'muted'
            ? 'text-[var(--text-muted)]'
            : 'text-[var(--accent-bright)]'}"
          aria-hidden="true"
        >
          {@render icon()}
        </span>
      {/if}
      <div class="min-w-0 flex-1">
        {#if titleFor}
          <label
            for={titleFor}
            class="block font-semibold leading-snug cursor-pointer {dense
              ? 'text-[13.5px]'
              : 'text-[14px]'}"
          >
            {title}
          </label>
        {:else}
          <div class="font-semibold leading-snug {dense ? 'text-[13.5px]' : 'text-[14px]'}">
            {title}
          </div>
        {/if}
        {#if subtitle}
          <div
            class="text-[12px] text-[var(--text-muted)] leading-snug {subtitleNumeric
              ? 'numeric'
              : ''}"
          >
            {subtitle}
          </div>
        {/if}
      </div>
    </div>
    {#if control}
      <div class="shrink-0 {stackOnMobile ? 'flex sm:justify-end w-full sm:w-auto' : ''}">
        {@render control()}
      </div>
    {/if}
  </div>
{/snippet}

<div
  class="{dense
    ? 'p-3.5'
    : 'p-3.5 sm:p-4'} transition-colors hover:bg-[var(--surface-hover)]/35 {className}"
>
  {#if extra}
    <div class="space-y-3">
      {@render topContent()}
      {@render extra()}
    </div>
  {:else}
    {@render topContent()}
  {/if}
</div>
