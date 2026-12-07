<script lang="ts">
  import type { Snippet } from "svelte";
  import type { HTMLButtonAttributes } from "svelte/elements";

  interface Props extends HTMLButtonAttributes {
    variant?: "surface" | "primary" | "accent" | "danger" | "ghost";
    size?: "xs" | "sm" | "md" | "lg";
    class?: string;
    children: Snippet;
  }

  let {
    variant = "surface",
    size = "md",
    type = "button",
    class: className = "",
    children,
    ...rest
  }: Props = $props();

  const sizeClass = $derived(
    size === "xs"
      ? "px-3 py-1 text-xs"
      : size === "sm"
        ? "px-3.5 py-1.5 text-xs"
        : size === "lg"
          ? "px-5 py-2.5 text-sm"
          : "px-4 py-2 text-[13px]",
  );

  const variantClass = $derived(
    variant === "primary"
      ? "bg-[var(--accent)] border border-transparent text-[var(--accent-ink,#ffffff)] hover:bg-[var(--accent-bright)]"
      : variant === "accent"
        ? "bg-[var(--accent-soft)] border border-[var(--accent-border)] text-[var(--accent-bright)] hover:bg-[var(--accent)] hover:text-[var(--accent-ink,#ffffff)]"
        : variant === "danger"
          ? "bg-[var(--surface)] border border-[var(--border)] text-[var(--text)] hover:bg-red-500/15 hover:border-red-500/35 hover:text-red-400"
          : variant === "ghost"
            ? "bg-transparent border border-transparent text-[var(--text-muted)] hover:bg-[var(--surface-hover)] hover:text-[var(--text)]"
            : "bg-[var(--surface)] border border-[var(--border)] text-[var(--text)] hover:bg-[var(--accent-soft)] hover:border-[var(--accent-border)] hover:text-[var(--accent-bright)]",
  );
</script>

<button
  {...rest}
  {type}
  class="inline-flex items-center justify-center gap-1.5 rounded-full font-semibold whitespace-nowrap shrink-0 transition-colors duration-150 active:scale-95 {sizeClass} {variantClass} {className}"
>
  {@render children()}
</button>
