<script lang="ts">
  import TrackRow from "../TrackRow.svelte";
  import { t } from "../../lib/i18n.svelte";
  import { player } from "../../lib/stores/player.svelte";
  import type { Track } from "../../lib/types";

  interface Props {
    artistName: string;
    tracks: Track[];
    onShowAll?: () => void;
  }

  let { artistName, tracks, onShowAll }: Props = $props();

  let visibleTracks = $derived(tracks.slice(0, 5));
</script>

{#if visibleTracks.length > 0}
  <section class="flex flex-col gap-3 w-full">
    <div class="flex items-center justify-between gap-2">
      <h2 class="section-title">
        {t("artist.popular")}
      </h2>
      {#if tracks.length > 5 && onShowAll}
        <button
          type="button"
          class="inline-flex items-center justify-center px-3.5 py-1.5 rounded-full text-[12px] font-semibold bg-[var(--surface)] hover:bg-[var(--surface-hover)] text-[var(--text)] transition-colors"
          onclick={onShowAll}
        >
          {t("artist.show_all", { count: tracks.length })}
        </button>
      {/if}
    </div>

    <div
      class="flex-1 rounded-2xl bg-[var(--surface-panel)] p-2.5 flex flex-col gap-0.5"
      style="box-shadow: var(--card-shadow);"
    >
      {#each visibleTracks as track, idx (track.id)}
        <TrackRow
          {track}
          number={idx + 1}
          onPlay={() => player.playSingleTrack(track, artistName)}
        />
      {/each}
    </div>
  </section>
{/if}
