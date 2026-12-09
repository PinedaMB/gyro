<script lang="ts">
  import { Clock, Search, X } from "lucide-svelte";
  import TrackRow from "../TrackRow.svelte";
  import { t } from "../../lib/i18n.svelte";
  import { player } from "../../lib/stores/player.svelte";
  import type { Track } from "../../lib/types";

  interface Props {
    title: string;
    isPlaylist?: boolean;
    tracks: Track[];
    loading: boolean;
  }

  let { title, isPlaylist = false, tracks, loading }: Props = $props();
  let filterText = $state("");

  let filteredEntries = $derived.by(() => {
    const q = filterText.trim().toLowerCase();
    const out: { track: Track; originalIndex: number }[] = [];
    for (let i = 0; i < tracks.length; i++) {
      const tr = tracks[i];
      if (
        q &&
        !tr.title.toLowerCase().includes(q) &&
        !tr.artist.toLowerCase().includes(q) &&
        !(tr.album && tr.album.toLowerCase().includes(q))
      ) {
        continue;
      }
      out.push({ track: tr, originalIndex: i });
    }
    return out;
  });

  let trackCountLabel = $derived(
    filterText.trim()
      ? `${filteredEntries.length} / ${tracks.length}`
      : tracks.length === 1
        ? t("collection.song_one")
        : t("collection.song_many", { count: tracks.length }),
  );
</script>

<section class="min-w-0 flex flex-col gap-3">
  {#if loading}
    <div class="rounded-2xl bg-[var(--surface-panel)] p-2 divide-y divide-[var(--border-hairline)]" aria-busy="true">
      {#each [48, 64, 40, 56, 70, 46, 60, 52] as w, i (i)}
        <div class="flex items-center gap-4 py-3.5 px-3">
          <div class="w-6 h-3.5 rounded skeleton-soft shrink-0"></div>
          <div class="flex-1 min-w-0 space-y-2">
            <div class="h-3.5 rounded-md skeleton" style="width: {w}%;"></div>
            <div class="h-3 w-28 rounded-md skeleton-soft"></div>
          </div>
          <div class="h-3 w-10 rounded skeleton-soft shrink-0"></div>
        </div>
      {/each}
    </div>
  {:else if tracks.length > 0}
    {#if tracks.length > 6}
      <div class="flex items-center justify-between gap-3">
        <span class="text-xs font-semibold uppercase tracking-[0.08em] text-[var(--text-muted)] px-1 numeric">
          {trackCountLabel}
        </span>
        <div
          class="flex items-center gap-2 w-full sm:w-[260px] h-9 px-3.5 rounded-full bg-[var(--surface)] border border-transparent focus-within:border-[var(--accent-border)] focus-within:bg-[var(--surface-hover)] transition-colors"
        >
          <Search size={13} class="text-[var(--text-muted)] shrink-0" />
          <input
            type="text"
            bind:value={filterText}
            placeholder={t("filter.placeholder")}
            class="w-full bg-transparent outline-none focus-visible:outline-none text-[12.5px] placeholder:text-[var(--text-muted)]"
          />
          {#if filterText}
            <button
              type="button"
              class="text-[var(--text-muted)] hover:text-[var(--text)]"
              aria-label={t("header.clear")}
              onclick={() => (filterText = "")}
            >
              <X size={13} />
            </button>
          {/if}
        </div>
      </div>
    {/if}

    {#if filteredEntries.length === 0}
      <p class="text-[13px] text-[var(--text-muted)] py-10 text-center">{t("filter.no_matches")}</p>
    {:else}
      <div class="rounded-2xl bg-[var(--surface-panel)] shadow-card p-2 sm:p-2.5 flex flex-col gap-0.5">
        <div
          class="hidden md:flex items-center gap-3 px-3 pb-2 mb-1 border-b border-[var(--border-hairline)] text-2xs font-bold uppercase tracking-[0.08em] text-[var(--text-muted)]"
          aria-hidden="true"
        >
          <span class="w-6 text-center shrink-0">#</span>
          <span class="flex-1 min-w-0 pl-1">{t("collection.sort_title")}</span>
          <span class="pr-2 shrink-0 inline-flex items-center">
            <Clock size={13} />
          </span>
        </div>

        <div class="track-list">
          {#each filteredEntries as { track, originalIndex } (track.id + ":" + originalIndex)}
            <TrackRow
              {track}
              number={originalIndex + 1}
              showAlbum={isPlaylist}
              onPlay={() => player.replaceQueueAndPlay(tracks, originalIndex, title)}
            />
          {/each}
        </div>
      </div>
    {/if}
  {:else}
    <p class="text-[var(--text-muted)] py-10 text-center">{t("album.no_tracks")}</p>
  {/if}
</section>
