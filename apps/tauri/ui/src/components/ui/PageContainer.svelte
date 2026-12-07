<script lang="ts">
  import type { Snippet } from "svelte";
  import type { HTMLAttributes } from "svelte/elements";

  interface Props extends HTMLAttributes<HTMLDivElement> {
    size?: "narrow" | "default" | "wide";
    padding?: "standard" | "detail";
    bottomSpace?: "default" | "tall" | "detail";
    class?: string;
    children: Snippet;
  }

  let {
    size = "wide",
    padding = "standard",
    bottomSpace = "default",
    class: className = "",
    children,
    ...rest
  }: Props = $props();

  const sizeClass = $derived(
    size === "narrow"
      ? "max-w-[960px]"
      : size === "default"
        ? "max-w-[1280px]"
        : "max-w-[1400px]",
  );

  const paddingClass = $derived(
    padding === "detail"
      ? "px-4 sm:px-8 pt-[calc(0.75rem+var(--safe-top))] sm:pt-5"
      : "px-3.5 pt-3.5 md:px-7 md:pt-5",
  );

  const bottomClass = $derived(
    bottomSpace === "detail"
      ? "pb-36 md:pb-28"
      : bottomSpace === "tall"
        ? "pb-24 md:pb-28"
        : "pb-6 md:pb-[124px]",
  );
</script>

<div
  {...rest}
  class="w-full mx-auto {paddingClass} {sizeClass} {bottomClass} {className}"
>
  {@render children()}
</div>
