<script lang="ts">
  import { t } from "../../lib/i18n.svelte";

  const pillWidths = [64, 92, 96, 86, 98];
  const songWidths = [
    [62, 42],
    [48, 34],
    [70, 46],
    [54, 38],
  ];
  const cardWidths = [
    [78, 52],
    [64, 46],
    [82, 54],
    [70, 48],
    [74, 44],
  ];
</script>

<div class="space-y-7" aria-busy="true" aria-label={t("a11y.searching")}>
  <div class="flex items-center gap-2 overflow-hidden">
    {#each pillWidths as w, i (i)}
      <div class="h-8 rounded-full skeleton shrink-0" style="width: {w}px;"></div>
    {/each}
  </div>

  <div class="grid grid-cols-1 md:grid-cols-[minmax(240px,300px)_minmax(0,1fr)] gap-5">
    <div class="space-y-3">
      <div class="h-4 w-24 rounded-md skeleton"></div>
      <div class="rounded-2xl p-5 bg-[var(--surface-panel)] space-y-4">
        <div class="w-20 h-20 rounded-full skeleton"></div>
        <div class="space-y-2">
          <div class="h-6 w-40 rounded-lg skeleton"></div>
          <div class="h-3.5 w-24 rounded-md skeleton-soft"></div>
        </div>
        <div class="flex items-center justify-between pt-2">
          <div class="h-6 w-24 rounded-full skeleton-soft"></div>
          <div class="w-11 h-11 rounded-full skeleton"></div>
        </div>
      </div>
    </div>

    <div class="space-y-3">
      <div class="h-4 w-24 rounded-md skeleton"></div>
      <div class="rounded-2xl bg-[var(--surface-panel)] p-1.5 divide-y divide-[var(--border-hairline)]">
        {#each songWidths as [tw, sw], i (i)}
          <div class="flex items-center gap-3 px-2.5 py-2.5">
            <div class="w-11 h-11 rounded-[10px] skeleton shrink-0"></div>
            <div class="flex-1 min-w-0 space-y-2">
              <div class="h-3.5 rounded-md skeleton" style="width: {tw}%;"></div>
              <div class="h-3 rounded-md skeleton-soft" style="width: {sw}%;"></div>
            </div>
            <div class="h-3 w-9 rounded skeleton-soft shrink-0"></div>
          </div>
        {/each}
      </div>
    </div>
  </div>

  <div class="space-y-3.5">
    <div class="h-5 w-32 rounded-lg skeleton"></div>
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
</div>
