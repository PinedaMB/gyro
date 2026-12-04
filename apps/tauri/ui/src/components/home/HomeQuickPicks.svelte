<script lang="ts">
  import { Play } from "lucide-svelte";
  import { t } from "../../lib/i18n.svelte";
  import { player } from "../../lib/stores/player.svelte";
  import type { Track } from "../../lib/types";
  import TrackRow from "../TrackRow.svelte";

  interface Props {
    tracks: Track[];
    title?: string;
    editorial?: boolean;
  }

  let { tracks, title, editorial = false }: Props = $props();
  let heading = $derived(title ?? t("home.quick_picks"));
  let visibleTracks = $derived(editorial ? tracks.slice(0, 4) : tracks);
</script>

{#if visibleTracks.length > 0}
  <section class="{editorial ? 'flex flex-col gap-3 w-full' : 'mt-6 md:mt-8 flex flex-col gap-3'}">
    <div class="flex items-center justify-between gap-3">
      <h2 class="section-title">{heading}</h2>
      <button
        type="button"
        class="inline-flex items-center gap-1.5 px-3.5 py-1.5 rounded-full text-[12px] font-semibold bg-[var(--surface)] hover:bg-[var(--surface-hover)] text-[var(--text)] transition-colors active:scale-95 shrink-0"
        onclick={() => player.replaceQueueAndPlay(tracks, 0, heading)}
      >
        <Play size={12} fill="currentColor" class="translate-x-[0.5px] text-[var(--accent-bright)]" />
        <span>{t("home.play_all")}</span>
      </button>
    </div>

    {#if editorial}
      <div
        class="flex-1 rounded-2xl bg-[var(--surface-panel)] p-2.5 flex flex-col justify-center gap-0.5"
        style="box-shadow: var(--card-shadow);"
      >
        {#each visibleTracks as track (track.id)}
          <TrackRow
            {track}
            variant="compact"
            showAlbum={false}
            onPlay={() => player.playSingleTrack(track, heading)}
          />
        {/each}
      </div>
    {:else}
      <div class="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-3 gap-2">
        {#each visibleTracks as track (track.id)}
          <TrackRow
            {track}
            variant="card"
            showAlbum={false}
            onPlay={() => player.playSingleTrack(track, heading)}
          />
        {/each}
      </div>
    {/if}
  </section>
{/if}
