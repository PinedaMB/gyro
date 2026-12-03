<script lang="ts">
  import { Play } from "lucide-svelte";
  import { t } from "../../lib/i18n.svelte";
  import { player } from "../../lib/stores/player.svelte";
  import type { Track } from "../../lib/types";
  import TrackRow from "../TrackRow.svelte";

  interface Props {
    tracks: Track[];
    title?: string;
  }

  let { tracks, title }: Props = $props();
  let heading = $derived(title ?? t("home.quick_picks"));
</script>

{#if tracks.length > 0}
  <section class="mt-5 md:mt-6 flex flex-col gap-3">
    <div class="flex items-center justify-between gap-3">
      <h2 class="section-title">{heading}</h2>
      <button
        type="button"
        class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full text-[12px] font-semibold bg-[var(--surface)] hover:bg-[var(--surface-hover)] border border-[var(--border)] text-[var(--text)] transition-colors active:scale-95 shrink-0"
        onclick={() => player.replaceQueueAndPlay(tracks, 0, heading)}
      >
        <Play size={12} fill="currentColor" class="translate-x-[0.5px] text-[var(--accent-bright)]" />
        <span>{t("home.play_all")}</span>
      </button>
    </div>

    <div class="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-3 gap-2">
      {#each tracks as track (track.id)}
        <TrackRow
          {track}
          variant="card"
          showAlbum={false}
          onPlay={() => player.playSingleTrack(track, heading)}
        />
      {/each}
    </div>
  </section>
{/if}
