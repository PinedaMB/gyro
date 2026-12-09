<script lang="ts">
  import { BookmarkPlus, GripVertical, ListMusic } from "lucide-svelte";
  import { fade } from "svelte/transition";
  import { t } from "../../lib/i18n.svelte";
  import { device } from "../../lib/stores/device.svelte";
  import { player } from "../../lib/stores/player.svelte";
  import TrackRow from "../TrackRow.svelte";
  import ToggleSwitch from "../ui/ToggleSwitch.svelte";

  function saveQueueAsPlaylist() {
    if (player.queue.length === 0) return;
    const baseName = player.sourceName?.trim() || `${t("queue.title")} · ${new Date().toLocaleDateString()}`;
    player.createUserPlaylist(baseName, "", null, "list-music", [...player.queue]);
    player.showToast(t("queue.saved_as_playlist"));
  }

  let dragFrom = $state<number | null>(null);
  let dragOverIdx = $state<number | null>(null);

  let pointerDragFrom = $state<number | null>(null);
  let pointerDragOver = $state<number | null>(null);
  let pointerStartY = 0;
  let pointerOffsetY = $state(0);
  let rowEls = $state<Record<number, HTMLDivElement>>({});
  let cachedRowMidYs: number[] = [];

  function findRowIndexAtY(clientY: number): number | null {
    const count = cachedRowMidYs.length;
    if (count === 0) return null;
    let lo = 0;
    let hi = count - 1;
    while (lo < hi) {
      const mid = (lo + hi) >> 1;
      if (clientY < cachedRowMidYs[mid]) {
        hi = mid;
      } else {
        lo = mid + 1;
      }
    }
    return lo;
  }

  function startPointerDrag(e: PointerEvent, index: number) {
    e.preventDefault();
    e.stopPropagation();
    const target = e.currentTarget as HTMLElement;
    try {
      target.setPointerCapture(e.pointerId);
    } catch {
    }
    const count = player.queue.length;
    cachedRowMidYs = new Array<number>(count);
    let lastMid = 0;
    for (let idx = 0; idx < count; idx++) {
      const el = rowEls[idx];
      if (el) {
        const rect = el.getBoundingClientRect();
        lastMid = rect.top + rect.height / 2;
      }
      cachedRowMidYs[idx] = lastMid;
    }
    pointerDragFrom = index;
    pointerDragOver = index;
    pointerStartY = e.clientY;
    pointerOffsetY = 0;
  }

  function movePointerDrag(e: PointerEvent) {
    if (pointerDragFrom == null) return;
    e.preventDefault();
    pointerOffsetY = e.clientY - pointerStartY;
    const targetIdx = findRowIndexAtY(e.clientY);
    if (targetIdx != null) {
      pointerDragOver = targetIdx;
    }
  }

  function endPointerDrag(e: PointerEvent, commit: boolean) {
    if (pointerDragFrom == null) return;
    e.preventDefault();
    const from = pointerDragFrom;
    const to = pointerDragOver;
    pointerDragFrom = null;
    pointerDragOver = null;
    pointerOffsetY = 0;
    cachedRowMidYs = [];
    if (commit && to != null && from !== to) {
      player.moveQueueItem(from, to);
    }
  }
</script>

<div in:fade={{ duration: 180 }} class="flex flex-col gap-3 pt-1">
  <div class="flex items-center justify-between gap-2">
    <h3 class="text-[14px] font-bold">
      {t("queue.title")} <span class="text-[var(--text-muted)] font-medium">· {player.queue.length}</span>
    </h3>
    <div class="flex items-center gap-1.5">
      {#if player.queue.length > 0}
        <button
          type="button"
          class="inline-flex items-center gap-1 px-2.5 py-1 rounded-full text-[11.5px] font-semibold bg-[var(--surface)] hover:bg-[var(--surface-hover)] text-[var(--text-muted)] hover:text-[var(--text)] transition-colors"
          title={t("queue.save_as_playlist")}
          onclick={saveQueueAsPlaylist}
        >
          <BookmarkPlus size={13} />
          <span>{t("queue.save_short")}</span>
        </button>
      {/if}
      {#if player.queue.length > 1 && !player.isSpinGuest}
        <button
          type="button"
          class="px-2.5 py-1 rounded-full text-[11.5px] font-semibold bg-[var(--surface)] hover:bg-red-500/20 hover:text-red-400 transition-colors"
          onclick={() => player.clearQueue()}
        >
          {t("queue.clear")}
        </button>
      {/if}
    </div>
  </div>

  {#if player.queue.length === 0}
    <div class="flex flex-col items-center justify-center text-center gap-2 py-10 text-[var(--text-muted)]">
      <ListMusic size={26} class="opacity-40" />
      <p class="text-[13px]">{t("queue.empty")}</p>
    </div>
  {:else}
    <div class="track-list" role="list">
      {#each player.queue as track, i (track.id + ":" + i)}
        {@const isCurrent = player.currentIndex === i}
        {@const canReorder = !player.spinControlsLocked && !(player.isSpinGuest && i === 0)}
        {@const addedByName = player.spinTrackAddedBy[track.id]}
        {@const isPointerDragging = pointerDragFrom === i}
        {@const activeDropTarget =
          canReorder &&
          ((dragOverIdx === i && dragFrom !== i) ||
            (pointerDragOver === i && pointerDragFrom != null && pointerDragFrom !== i))}
        <div
          bind:this={rowEls[i]}
          class="relative rounded-xl transition-shadow {activeDropTarget ?'outline -outline-offset-1 outline-[var(--accent-bright)]':''} {isPointerDragging ?'z-20 shadow-lg bg-[var(--bg-elevated)] opacity-95':''}"
          style={isPointerDragging ? `transform: translateY(${pointerOffsetY}px);` : undefined}
          role="listitem"
          draggable={!device.isTouch && canReorder}
          oncontextmenu={(e) => {
            if (pointerDragFrom != null) {
              e.preventDefault();
              e.stopPropagation();
            }
          }}
          ondragstart={() => {
            if (canReorder) dragFrom = i;
          }}
          ondragover={(e) => {
            if (!canReorder) return;
            e.preventDefault();
            dragOverIdx = i;
          }}
          ondragleave={() => {
            if (dragOverIdx === i) dragOverIdx = null;
          }}
          ondrop={() => {
            if (canReorder && dragFrom != null) player.moveQueueItem(dragFrom, i);
            dragFrom = null;
            dragOverIdx = null;
          }}
          ondragend={() => {
            dragFrom = null;
            dragOverIdx = null;
          }}
        >
          <TrackRow
            {track}
            variant="compact"
            showAlbum={false}
            showFavorite={false}
            active={isCurrent}
            metaBadge={addedByName ? t("spin.added_by", { name: addedByName }) : null}
            onPlay={() => player.selectQueueIndex(i)}
            onRemove={player.isSpinGuest ? undefined : () => player.removeQueueIndex(i)}
            removeLabel={t("queue.remove")}
          >
            {#snippet leading()}
              {#if canReorder}
                <span
                  role="presentation"
                  data-drag-handle
                  class="inline-flex items-center justify-center p-1.5 -ml-1.5 rounded-md cursor-grab active:cursor-grabbing text-[var(--text-muted)] opacity-55 md:opacity-35 group-hover:opacity-90 touch-none select-none shrink-0"
                  style="touch-action: none;"
                  onpointerdown={(e) => startPointerDrag(e, i)}
                  onpointermove={movePointerDrag}
                  onpointerup={(e) => endPointerDrag(e, true)}
                  onpointercancel={(e) => endPointerDrag(e, false)}
                  onclick={(e) => e.stopPropagation()}
                  oncontextmenu={(e) => {
                    e.preventDefault();
                    e.stopPropagation();
                  }}
                >
                  <GripVertical size={15} aria-hidden="true" />
                </span>
              {/if}
            {/snippet}
          </TrackRow>
        </div>
      {/each}
    </div>
  {/if}

  {#if !player.isSpinGuest || player.suggestedTracks.length > 0}
    {@const atQueueEnd = player.currentIndex == null || player.currentIndex >= player.queue.length - 1}
    <div class="pt-3.5 mt-1 border-t border-[var(--border-hairline)] space-y-2.5">
      <div class="flex items-center justify-between gap-3 px-0.5">
        <div class="min-w-0">
          <h4 class="text-[11.5px] font-bold uppercase tracking-wider text-[var(--text-muted)]">
            {player.suggestedTracks.length > 0 ? t("queue.suggestions") : t("queue.autoplay")}
          </h4>
          {#if !player.isSpinGuest}
            <label for="queue-autoplay-switch" class="block text-[11.5px] text-[var(--text-muted)]/75 leading-snug cursor-pointer truncate">
              {t("queue.autoplay")}
            </label>
          {/if}
        </div>
        {#if !player.isSpinGuest}
          <ToggleSwitch
            id="queue-autoplay-switch"
            checked={player.autoplayRelated}
            ariaLabel={t("queue.autoplay")}
            onchange={(next) => player.setAutoplay(next)}
          />
        {/if}
      </div>

      {#if player.suggestedTracks.length > 0}
        <div class="track-list">
          {#each player.suggestedTracks as track, idx (track.id)}
            <TrackRow
              {track}
              variant="compact"
              showAlbum={false}
              showFavorite={false}
              metaBadge={idx === 0 && player.autoplayRelated && !player.isSpinGuest && atQueueEnd
                ? t("queue.up_next_auto")
                : null}
              onAddToQueue={() => player.enqueueSuggestedTrack(track)}
              onPlay={() => player.playSingleTrack(track, t("queue.suggestions"))}
            />
          {/each}
        </div>
      {/if}
    </div>
  {/if}
</div>
