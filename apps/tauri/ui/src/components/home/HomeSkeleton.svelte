<script lang="ts">
  import { t } from "../../lib/i18n.svelte";

  const shortcutWidths = [68, 54, 72, 60, 66, 52];
  const cardWidths = [
    [78, 52],
    [66, 44],
    [82, 58],
    [72, 48],
    [74, 50],
  ];
  const trackWidths = [
    [54, 34],
    [68, 42],
    [46, 30],
    [62, 38],
    [58, 36],
  ];
</script>

<div class="mt-6 space-y-8" aria-busy="true" aria-label={t("a11y.loading_home")}>
  <div class="grid grid-cols-2 lg:grid-cols-3 gap-2.5">
    {#each shortcutWidths as w, i (i)}
      <div class="h-14 rounded-2xl bg-[var(--surface-panel)] overflow-hidden flex items-center gap-3 pr-3">
        <div class="w-14 h-14 skeleton shrink-0"></div>
        <div class="h-3.5 rounded-md skeleton" style="width: {w}%;"></div>
      </div>
    {/each}
  </div>

  <div class="space-y-3.5">
    <div class="h-6 w-48 rounded-lg skeleton"></div>
    <div class="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-5 gap-3.5">
      {#each cardWidths as [tw, sw], i (i)}
        <div class="space-y-2.5">
          <div class="aspect-square w-full rounded-2xl skeleton"></div>
          <div class="space-y-1.5 px-0.5">
            <div class="h-3.5 rounded-md skeleton" style="width: {tw}%;"></div>
            <div class="h-3 rounded-md skeleton-soft" style="width: {sw}%;"></div>
          </div>
        </div>
      {/each}
    </div>
  </div>

  <div class="space-y-3.5">
    <div class="flex items-center justify-between gap-3">
      <div class="h-6 w-52 rounded-lg skeleton"></div>
      <div class="h-8 w-36 rounded-full skeleton-soft"></div>
    </div>
    <div class="rounded-2xl bg-[var(--surface-panel)] p-2 divide-y divide-[var(--border-hairline)]">
      {#each trackWidths as [tw, sw], i (i)}
        <div class="flex items-center gap-3 px-2.5 py-2.5">
          <div class="w-5 h-3.5 rounded skeleton-soft shrink-0"></div>
          <div class="w-11 h-11 rounded-[10px] skeleton shrink-0"></div>
          <div class="flex-1 min-w-0 space-y-2">
            <div class="h-3.5 rounded-md skeleton" style="width: {tw}%;"></div>
            <div class="h-3 rounded-md skeleton-soft" style="width: {sw}%;"></div>
          </div>
          <div class="h-3 w-10 rounded skeleton-soft shrink-0"></div>
        </div>
      {/each}
    </div>
  </div>
</div>
