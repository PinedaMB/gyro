<script lang="ts">
  import { t } from "../../lib/i18n.svelte";
  import { topPlayedTracks } from "../../lib/listeningStats";
  import { contextMenu } from "../../lib/stores/contextMenu.svelte";
  import { player } from "../../lib/stores/player.svelte";
  import Carousel from "../Carousel.svelte";
  import MediaCard from "../ui/MediaCard.svelte";

  let entries = $derived.by(() => {
    const top = topPlayedTracks(player.listeningStats, 12);
    const repeated = top.filter((entry) => entry.plays >= 2);
    return repeated.length >= 2 ? repeated : [];
  });
</script>

{#if entries.length > 0}
  <div class="mt-6">
    <Carousel title={t("home.on_repeat")} minCardWidth={164}>
      {#each entries as entry (entry.track.id)}
        {@const track = entry.track}
        {@const active = player.currentTrack?.id === track.id}
        <MediaCard
          variant="square"
          title={track.title}
          subtitle={track.artist}
          imageUrl={player.trackCoverUrl(track, false)}
          fallbackImageUrl={player.offlineCoverUrl(track.id)}
          {active}
          playing={active && player.isPlaying}
          showPlayButton={true}
          wrapTitleOnMobile={false}
          onclick={() => player.playSingleTrack(track, t("home.on_repeat"))}
          oncontextmenu={(e) => {
            contextMenu.openTrackMenu(e, track, {
              onPlay: () => player.playSingleTrack(track, t("home.on_repeat")),
            });
          }}
        />
      {/each}
    </Carousel>
  </div>
{/if}
