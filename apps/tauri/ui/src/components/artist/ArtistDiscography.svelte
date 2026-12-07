<script lang="ts">
  import { t } from "../../lib/i18n.svelte";
  import { player } from "../../lib/stores/player.svelte";
  import { formatDuration, formatSubscribers, type ArtistDetails } from "../../lib/types";
  import Carousel from "../Carousel.svelte";
  import MediaCard from "../ui/MediaCard.svelte";

  let {
    details,
    onOpenDiscography,
  }: {
    details: ArtistDetails;
    onOpenDiscography?: (tab: "albums" | "singles") => void;
  } = $props();

  const PREVIEW_LIMIT = 10;

  let singles = $derived(details.singles ?? []);
  let videos = $derived(details.videos ?? []);
  let previewAlbums = $derived(details.albums.slice(0, PREVIEW_LIMIT));
  let previewSingles = $derived(singles.slice(0, PREVIEW_LIMIT));
</script>

{#if details.albums.length > 0}
  <Carousel title={t("artist.albums")}>
    {#snippet headerAction()}
      {#if onOpenDiscography && (details.albums.length > 6 || singles.length > 6)}
        <button
          type="button"
          class="pill-btn text-[12px] py-1 px-3"
          onclick={() => onOpenDiscography("albums")}
        >
          {t("artist.show_all", { count: details.albums.length })}
        </button>
      {/if}
    {/snippet}
    {#each previewAlbums as album (album.id)}
      <MediaCard
        variant="square"
        title={album.title}
        subtitle={album.year ?? album.artist}
        imageUrl={album.cover_url}
        wrapTitleOnMobile={false}
        onclick={() => player.openAlbum(album.id, album.title, album.cover_url)}
      />
    {/each}
  </Carousel>
{/if}

{#if singles.length > 0}
  <Carousel title={t("artist.singles")}>
    {#snippet headerAction()}
      {#if onOpenDiscography && singles.length > 6}
        <button
          type="button"
          class="pill-btn text-[12px] py-1 px-3"
          onclick={() => onOpenDiscography("singles")}
        >
          {t("artist.show_all", { count: singles.length })}
        </button>
      {/if}
    {/snippet}
    {#each previewSingles as single (single.id)}
      <MediaCard
        variant="square"
        title={single.title}
        subtitle={single.year ?? single.artist}
        imageUrl={single.cover_url}
        wrapTitleOnMobile={false}
        onclick={() => player.openAlbum(single.id, single.title, single.cover_url)}
      />
    {/each}
  </Carousel>
{/if}

{#if videos.length > 0}
  <Carousel title={t("artist.videos")} minCardWidth={240}>
    {#each videos as video (video.id)}
      <MediaCard
        variant="video"
        title={video.title}
        subtitle={video.artist}
        imageUrl={video.cover_large_url ?? video.cover_url}
        badge="VIDEO"
        durationLabel={video.duration_secs ? formatDuration(video.duration_secs) : null}
        wrapTitleOnMobile={false}
        onclick={() => {
          player.playSingleTrack(video, `${details.name} · ${t("artist.videos")}`);
        }}
      />
    {/each}
  </Carousel>
{/if}

{#if details.playlists.length > 0}
  <Carousel title={t("artist.playlists")}>
    {#each details.playlists as pl (pl.id)}
      <MediaCard
        variant="square"
        title={pl.name}
        subtitle={pl.subtitle}
        imageUrl={pl.cover_url}
        wrapTitleOnMobile={false}
        onclick={() => player.openAlbum(pl.id, pl.name, pl.cover_url, true)}
      />
    {/each}
  </Carousel>
{/if}

{#if details.similar_artists.length > 0}
  <Carousel title={t("artist.similar")} minCardWidth={154}>
    {#each details.similar_artists as sim (sim.id)}
      <MediaCard
        variant="circle"
        title={sim.name}
        subtitle={sim.subscriber_count ? formatSubscribers(sim.subscriber_count) : null}
        imageUrl={sim.avatar_url}
        onclick={() => player.openArtist(sim.id, sim.name)}
      />
    {/each}
  </Carousel>
{/if}
