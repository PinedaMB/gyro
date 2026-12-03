<script module lang="ts">
  export interface SelectOption {
    value: string;
    label: string;
  }
</script>

<script lang="ts" generics="T extends SelectOption = SelectOption">
  import { Check, ChevronDown } from "lucide-svelte";
  import type { Snippet } from "svelte";
  import { cubicOut } from "svelte/easing";
  import { fly } from "svelte/transition";

  interface Props {
    value: string;
    options: T[];
    onChange: (value: string) => void;
    ariaLabel?: string;
    variant?: "pill" | "field";
    align?: "right" | "left" | "stretch";
    class?: string;
    leading?: Snippet;
    triggerContent?: Snippet<[T]>;
    optionContent?: Snippet<[T, boolean]>;
  }

  let {
    value,
    options,
    onChange,
    ariaLabel = "Select option",
    variant = "pill",
    align,
    class: className = "",
    leading,
    triggerContent,
    optionContent,
  }: Props = $props();

  let open = $state(false);
  let openUpward = $state(false);
  let activeIdx = $state(0);
  let rootEl = $state<HTMLDivElement | null>(null);
  let triggerEl = $state<HTMLButtonElement | null>(null);
  let optionEls = $state<Record<number, HTMLButtonElement>>({});
  const listboxId = $props.id();

  let effectiveAlign = $derived(align ?? (variant === "field" ? "stretch" : "right"));
  let selectedIndex = $derived(Math.max(0, options.findIndex((o) => o.value === value)));
  let selectedOption = $derived(options.find((o) => o.value === value) ?? options[0]);
  let selectedLabel = $derived(selectedOption?.label ?? "");

  function openMenu(focusIndex = selectedIndex) {
    if (triggerEl && typeof window !== "undefined") {
      const rect = triggerEl.getBoundingClientRect();
      const spaceBelow = window.innerHeight - rect.bottom;
      openUpward = spaceBelow < 260 && rect.top > spaceBelow;
    } else {
      openUpward = false;
    }
    open = true;
    activeIdx = Math.max(0, Math.min(options.length - 1, focusIndex));
    queueMicrotask(() => {
      optionEls[activeIdx]?.focus();
    });
  }

  function closeMenu(returnFocus = false) {
    open = false;
    if (returnFocus) {
      triggerEl?.focus();
    }
  }

  function select(opt: T) {
    closeMenu(true);
    if (opt.value !== value) {
      onChange(opt.value);
    }
  }

  function handleTriggerKeydown(e: KeyboardEvent) {
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      if (!open) {
        openMenu(selectedIndex);
      }
    }
  }

  function handleListKeydown(e: KeyboardEvent) {
    if (!open || options.length === 0) return;
    if (e.key === "Escape") {
      e.preventDefault();
      closeMenu(true);
    } else if (e.key === "ArrowDown") {
      e.preventDefault();
      activeIdx = (activeIdx + 1) % options.length;
      optionEls[activeIdx]?.focus();
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      activeIdx = (activeIdx - 1 + options.length) % options.length;
      optionEls[activeIdx]?.focus();
    } else if (e.key === "Home") {
      e.preventDefault();
      activeIdx = 0;
      optionEls[activeIdx]?.focus();
    } else if (e.key === "End") {
      e.preventDefault();
      activeIdx = options.length - 1;
      optionEls[activeIdx]?.focus();
    } else if (e.key === "Tab") {
      closeMenu(false);
    }
  }

  function handleWindowClick(e: MouseEvent) {
    if (open && rootEl && !rootEl.contains(e.target as Node)) {
      closeMenu(false);
    }
  }
</script>

<svelte:window onclick={handleWindowClick} />

<div
  bind:this={rootEl}
  class="relative {variant === 'field' ? 'block w-full' : 'inline-block'} {className}"
>
  <button
    bind:this={triggerEl}
    type="button"
    class={variant === "field"
      ? `w-full flex items-center justify-between gap-2.5 px-3 py-2 rounded-xl bg-[var(--bg)]/65 hover:bg-[var(--surface-hover)] border transition-colors text-left ${
          open ? "border-[var(--accent-border)]" : "border-[var(--border)] hover:border-[var(--border-strong)]"
        }`
      : `inline-flex items-center gap-2 h-8.5 px-3 rounded-full text-[12.5px] font-semibold bg-[var(--surface)] hover:bg-[var(--surface-hover)] border transition-colors active:scale-[0.98] ${
          open
            ? "border-[var(--accent-border)] text-[var(--text)]"
            : "border-[var(--border)] hover:border-[var(--border-strong)] text-[var(--text)]"
        }`}
    aria-haspopup="listbox"
    aria-expanded={open}
    aria-controls={open ? listboxId : undefined}
    aria-label={ariaLabel}
    onclick={() => (open ? closeMenu(false) : openMenu())}
    onkeydown={handleTriggerKeydown}
  >
    {#if triggerContent && selectedOption}
      {@render triggerContent(selectedOption)}
    {:else}
      {#if leading}
        <span class="text-[var(--text-muted)] inline-flex items-center shrink-0">
          {@render leading()}
        </span>
      {/if}
      <span class="truncate {variant === 'field' ? 'flex-1 text-[13px]' : 'max-w-[130px]'}">
        {selectedLabel}
      </span>
    {/if}
    <ChevronDown
      size={variant === "field" ? 15 : 14}
      class="text-[var(--text-muted)] shrink-0 transition-transform duration-150 {open
        ? 'rotate-180'
        : ''}"
    />
  </button>

  {#if open}
    <div
      id={listboxId}
      transition:fly={{ y: openUpward ? 6 : -6, duration: 150, easing: cubicOut }}
      role="listbox"
      aria-label={ariaLabel}
      tabindex="-1"
      class="absolute z-50 max-h-72 overflow-y-auto scroll-y bg-[var(--bg-elevated)] border border-[var(--border-strong)] [box-shadow:var(--shadow-popover)] p-1.5 {effectiveAlign ===
      'stretch'
        ? 'left-0 right-0 rounded-xl space-y-0.5'
        : effectiveAlign === 'left'
          ? 'left-0 w-48 rounded-2xl'
          : 'right-0 w-48 rounded-2xl'} {openUpward
        ? 'bottom-[calc(100%+6px)]'
        : 'top-[calc(100%+6px)]'}"
      onkeydown={handleListKeydown}
    >
      {#each options as opt, i (opt.value)}
        {@const active = opt.value === value}
        <button
          id={`${listboxId}-opt-${i}`}
          bind:this={optionEls[i]}
          type="button"
          role="option"
          aria-selected={active}
          tabindex={i === activeIdx ? 0 : -1}
          class="w-full flex items-center justify-between gap-2 text-left transition-colors {variant ===
          'field'
            ? 'px-2.5 py-2 rounded-lg text-[12.5px]'
            : 'px-3 py-2 rounded-xl text-[13px]'} {active
            ? 'bg-[var(--accent-soft)] text-[var(--accent-bright)] font-semibold'
            : 'text-[var(--text)] hover:bg-[var(--surface-hover)]'}"
          onfocus={() => (activeIdx = i)}
          onclick={() => select(opt)}
        >
          {#if optionContent}
            {@render optionContent(opt, active)}
          {:else}
            <span class="truncate">{opt.label}</span>
          {/if}
          {#if active}
            <Check size={14} class="text-[var(--accent-bright)] shrink-0" />
          {/if}
        </button>
      {/each}
    </div>
  {/if}
</div>
