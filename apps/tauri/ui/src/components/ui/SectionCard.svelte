<script lang="ts">
  import type { Snippet } from "svelte";

  interface Props {
    title: string;
    icon?: Snippet;
    overflowHidden?: boolean;
    class?: string;
    cardClass?: string;
    rootEl?: HTMLElement | null;
    children: Snippet;
  }

  let {
    title,
    icon,
    overflowHidden = true,
    class: className = "",
    cardClass = "",
    rootEl = $bindable(null),
    children,
  }: Props = $props();
</script>

<section bind:this={rootEl} class="space-y-2.5 {className}">
  <h2
    class="text-[11px] font-bold uppercase tracking-[0.09em] text-[var(--text-muted)] flex items-center gap-1.5 px-1"
  >
    {#if icon}
      <span class="text-[var(--accent-bright)] inline-flex items-center shrink-0" aria-hidden="true">
        {@render icon()}
      </span>
    {/if}
    <span>{title}</span>
  </h2>
  <div
    class="rounded-2xl bg-[var(--surface)] border border-[var(--border)] divide-y divide-[var(--border)] {overflowHidden
      ? 'overflow-hidden'
      : ''} {cardClass}"
    style="box-shadow: var(--card-shadow);"
  >
    {@render children()}
  </div>
</section>
