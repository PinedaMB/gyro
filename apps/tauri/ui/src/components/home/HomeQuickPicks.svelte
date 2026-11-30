<script lang="ts">
  import { Play } from "lucide-svelte";
  import { t } from "../../lib/i18n.svelte";
  import { contextMenu } from "../../lib/stores/contextMenu.svelte";
  import { player } from "../../lib/stores/player.svelte";
  import { formatDuration, type Track } from "../../lib/types";
  import CoverImage from "../CoverImage.svelte";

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
      {#each tracks as track, i (track.id)}
        {@const active = player.currentTrack?.id === track.id}
        <button
          type="button"
          class="group flex items-center gap-3 p-2 pr-3 rounded-xl border text-left transition-all duration-150 {active
            ? 'bg-[var(--accent-soft)]/80 border-[var(--accent-border)]/60'
            : 'bg-[var(--card-bg)]/65 hover:bg-[var(--surface-hover)] border-[var(--border)] hover:border-[var(--border-strong)]'}"
          onclick={() => player.replaceQueueAndPlay(tracks, i, heading)}
          oncontextmenu={(e) => {
            contextMenu.openTrackMenu(e, track, {
              onPlay: () => player.replaceQueueAndPlay(tracks, i, heading),
            });
          }}
        >
          <div class="relative shrink-0 rounded-lg overflow-hidden">
            <CoverImage
              class="track-cover !w-12 !h-12 !rounded-lg"
              src={player.trackCoverUrl(track, false)}
              fallbackSrc={player.offlineCoverUrl(track.id)}
              alt=""
            />
            <span
              class="absolute inset-0 bg-black/45 inline-flex items-center justify-center text-white transition-opacity {active
                ? 'opacity-100'
                : 'opacity-0 group-hover:opacity-100'}"
            >
              <Play size={16} fill="currentColor" class="translate-x-[1px]" />
            </span>
          </div>

          <div class="min-w-0 flex-1">
            <strong
              class="block text-[13.5px] font-bold truncate leading-snug {active
                ? 'text-[var(--accent-bright)]'
                : 'text-[var(--text)]'}"
            >
              {track.title}
            </strong>
            <span class="block text-[12px] text-[var(--text-muted)] truncate mt-0.5">
              {track.artist}
            </span>
          </div>

          {#if track.duration_secs}
            <span class="text-[11.5px] text-[var(--text-muted)] numeric shrink-0">
              {formatDuration(track.duration_secs)}
            </span>
          {/if}
        </button>
      {/each}
    </div>
  </section>
{/if}
