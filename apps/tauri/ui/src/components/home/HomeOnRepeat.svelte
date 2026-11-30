<script lang="ts">
  import { Play, Repeat } from "lucide-svelte";
  import { t } from "../../lib/i18n.svelte";
  import { topPlayedTracks } from "../../lib/listeningStats";
  import { contextMenu } from "../../lib/stores/contextMenu.svelte";
  import { player } from "../../lib/stores/player.svelte";
  import Carousel from "../Carousel.svelte";
  import CoverImage from "../CoverImage.svelte";

  let entries = $derived.by(() => {
    const top = topPlayedTracks(player.listeningStats, 12);
    const repeated = top.filter((entry) => entry.plays >= 2);
    return repeated.length >= 2 ? repeated : [];
  });

  let tracks = $derived(entries.map((e) => e.track));
</script>

{#if entries.length > 0}
  <div class="mt-6">
    <Carousel title={t("home.on_repeat")} minCardWidth={164}>
      {#each entries as entry, i (entry.track.id)}
        {@const track = entry.track}
        {@const active = player.currentTrack?.id === track.id}
        <button
          type="button"
          class="group p-2 rounded-2xl hover:bg-[var(--surface-hover)] text-left flex flex-col gap-2 transition-colors"
          onclick={() => player.replaceQueueAndPlay(tracks, i, t("home.on_repeat"))}
          oncontextmenu={(e) => {
            contextMenu.openTrackMenu(e, track, {
              onPlay: () => player.replaceQueueAndPlay(tracks, i, t("home.on_repeat")),
            });
          }}
        >
          <div class="relative w-full aspect-square rounded-xl overflow-hidden shadow-[0_6px_18px_rgba(15,23,42,0.18)] border border-[var(--border)]">
            <CoverImage
              class="w-full h-full object-cover transition-transform duration-300 group-hover:scale-[1.04]"
              src={player.trackCoverUrl(track, false)}
              fallbackSrc={player.offlineCoverUrl(track.id)}
              alt={track.title}
            />
            <span class="absolute top-2 left-2 inline-flex items-center gap-1 px-2 py-0.5 rounded-full text-[10.5px] font-bold bg-black/65 backdrop-blur-sm text-white border border-white/15">
              <Repeat size={10} class="text-[var(--accent-bright)]" />
              {t("home.on_repeat_plays", { count: entry.plays })}
            </span>
            <span
              class="absolute bottom-2 right-2 w-9 h-9 rounded-full inline-flex items-center justify-center bg-[var(--accent)] text-white shadow-lg transition-all {active
                ? 'opacity-100 scale-100'
                : 'opacity-0 translate-y-1 group-hover:opacity-100 group-hover:translate-y-0'}"
            >
              <Play size={15} fill="currentColor" class="translate-x-[1px]" />
            </span>
          </div>

          <div class="px-0.5 space-y-0.5 w-full">
            <strong
              class="block w-full text-[13.5px] md:text-[14px] font-bold truncate {active
                ? 'text-[var(--accent-bright)]'
                : ''}"
            >
              {track.title}
            </strong>
            <span class="block text-[12px] md:text-[12.5px] text-[var(--text-muted)] truncate w-full">
              {track.artist}
            </span>
          </div>
        </button>
      {/each}
    </Carousel>
  </div>
{/if}
