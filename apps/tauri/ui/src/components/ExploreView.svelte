<script lang="ts">
  import { Globe, RefreshCw } from "lucide-svelte";
  import { onMount } from "svelte";
  import { t } from "../lib/i18n.svelte";
  import { player } from "../lib/stores/player.svelte";
  import { formatSubscribers } from "../lib/types";
  import Carousel from "./Carousel.svelte";
  import OfflineState from "./OfflineState.svelte";
  import SelectDropdown from "./SelectDropdown.svelte";
  import MediaCard from "./ui/MediaCard.svelte";
  import ExploreGenresGrid from "./explore/ExploreGenresGrid.svelte";
  import HomeFeaturedHero from "./home/HomeFeaturedHero.svelte";
  import HomeSkeleton from "./home/HomeSkeleton.svelte";
  import HomeStationsGrid from "./home/HomeStationsGrid.svelte";
  import HomeTrendingCharts from "./home/HomeTrendingCharts.svelte";

  const POPULAR_COUNTRIES: { code: string; label: string }[] = [
    { code: "", label: "Global" },
    { code: "MX", label: "México" },
    { code: "US", label: "United States" },
    { code: "ES", label: "España" },
    { code: "AR", label: "Argentina" },
    { code: "CO", label: "Colombia" },
    { code: "CL", label: "Chile" },
    { code: "PE", label: "Perú" },
    { code: "BR", label: "Brasil" },
    { code: "GB", label: "UK" },
    { code: "FR", label: "France" },
    { code: "DE", label: "Deutschland" },
    { code: "JP", label: "Japan" },
    { code: "KR", label: "Korea" },
  ];

  let countryOptions = $derived(
    POPULAR_COUNTRIES.map((c) => ({
      value: c.code,
      label: c.code === "" ? t("home.country_global") : c.label,
    })),
  );
  let countryChanged = $derived(
    (player.chartCountry ?? null) !== (player.homeFeed?.country ?? null),
  );

  let featuredAlbum = $derived(player.homeFeed?.new_albums[0] ?? null);
  let releaseAlbums = $derived(
    player.homeFeed
      ? player.homeFeed.new_albums.slice(player.homeFeed.new_albums.length > 1 ? 1 : 0, 16)
      : [],
  );
  let topArtists = $derived(player.homeFeed?.top_artists ?? []);
  let stations = $derived(player.genres.slice(0, 6));

  onMount(() => {
    if (player.genres.length === 0 && !player.genresLoading && !player.isOffline) {
      void player.loadGenres();
    }
  });
</script>

<div class="page-clamp">
  {#if player.isOffline}
    <OfflineState />
  {:else}
    <div class="flex items-center justify-between gap-2 mb-4">
      <div>
        <h1 class="text-[28px] md:text-[32px] font-extrabold tracking-[-0.025em] leading-tight">
          {t("explore.title")}
        </h1>
        <p class="text-[13.5px] md:text-[14px] text-[var(--text-muted)] mt-0.5">
          {t("explore.subtitle")}
        </p>
      </div>
      <div class="flex items-center gap-1.5 shrink-0">
        <SelectDropdown
          value={player.chartCountry ?? ""}
          options={countryOptions}
          ariaLabel={t("home.country_global")}
          onChange={(val) => player.setChartCountry(val || null)}
        >
          {#snippet leading()}
            <Globe size={14} />
          {/snippet}
        </SelectDropdown>
        <button
          type="button"
          class="icon-btn relative"
          class:active={countryChanged}
          title={t("home.reload")}
          aria-label={t("home.reload")}
          onclick={() => {
            void player.loadHome(true);
            void player.loadGenres(true);
          }}
        >
          <RefreshCw size={16} class={player.homeLoading ? "animate-spin" : ""} />
          {#if countryChanged && !player.homeLoading}
            <span class="w-2 h-2 rounded-full bg-[var(--accent-bright)] absolute top-1 right-1"></span>
          {/if}
        </button>
      </div>
    </div>

    {#if player.homeLoading && !player.homeFeed}
      <HomeSkeleton />
    {/if}

    {#if featuredAlbum}
      <HomeFeaturedHero album={featuredAlbum} />
    {/if}

    {#if releaseAlbums.length > 0}
      <div class="mt-6">
        <Carousel title={t("home.new_releases")} id="new-releases">
          {#each releaseAlbums as album (album.id)}
            <MediaCard
              variant="square"
              title={album.title}
              subtitle={album.artist}
              imageUrl={album.cover_url}
              badge={album.year ? String(album.year) : null}
              onclick={() => player.openAlbum(album.id, album.title, album.cover_url)}
            />
          {/each}
        </Carousel>
      </div>
    {/if}

    <HomeTrendingCharts />

    {#if topArtists.length > 0}
      <div class="mt-6">
        <Carousel title={t("home.top_artists")} id="top-artists">
          {#each topArtists as artist (artist.id)}
            <MediaCard
              variant="circle"
              title={artist.name}
              subtitle={artist.subscriber_count ? formatSubscribers(artist.subscriber_count) : null}
              imageUrl={artist.avatar_url}
              onclick={() => player.openArtist(artist.id, artist.name)}
            />
          {/each}
        </Carousel>
      </div>
    {/if}

    <HomeStationsGrid {stations} />

    <ExploreGenresGrid genres={player.genres} showHeader={false} />
  {/if}
</div>
