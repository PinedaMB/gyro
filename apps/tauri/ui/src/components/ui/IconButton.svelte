<script lang="ts">
  import type { Snippet } from "svelte";
  import type { HTMLButtonAttributes } from "svelte/elements";

  interface Props extends HTMLButtonAttributes {
    variant?: "ghost" | "surface" | "overlay" | "accent" | "danger";
    size?: "xs" | "sm" | "md" | "lg";
    active?: boolean;
    favorite?: boolean;
    class?: string;
    children: Snippet;
  }

  let {
    variant = "ghost",
    size = "md",
    active = false,
    favorite = false,
    type = "button",
    class: className = "",
    children,
    ...rest
  }: Props = $props();

  const sizeClass = $derived(
    size === "xs"
      ? "w-7 h-7"
      : size === "sm"
        ? "w-8 h-8"
        : size === "lg"
          ? "w-10 h-10"
          : "w-9 h-9",
  );

  const variantClass = $derived(
    variant === "surface"
      ? "bg-[var(--surface)] border border-[var(--border)] text-[var(--text)] hover:bg-[var(--surface-hover)]"
      : variant === "overlay"
        ? "bg-black/45 backdrop-blur-md border border-white/15 text-white hover:bg-black/65"
        : variant === "accent"
          ? "bg-[var(--accent)] text-[var(--accent-ink,#ffffff)] hover:bg-[var(--accent-bright)]"
          : variant === "danger"
            ? "hover:bg-red-500/15 hover:text-red-400"
            : "hover:bg-[var(--surface-hover)]",
  );

  const stateClass = $derived(
    [
      active ? "text-[var(--accent-bright)] bg-[var(--accent-soft)]" : "",
      favorite ? "text-[var(--coral)]" : "",
    ]
      .filter(Boolean)
      .join(" "),
  );
</script>

<button
  {...rest}
  {type}
  class="inline-flex items-center justify-center shrink-0 rounded-full transition-all duration-150 active:scale-95 {sizeClass} {variantClass} {stateClass} {className}"
>
  {@render children()}
</button>
