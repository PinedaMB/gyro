<script lang="ts">
  import { ArrowLeft, ArrowRight, Play, SearchX } from "lucide-svelte";
  import { t } from "../../lib/i18n.svelte";
  import { player } from "../../lib/stores/player.svelte";
  import { formatSubscribers, type SearchResults } from "../../lib/types";
  import Carousel from "../Carousel.svelte";
  import CoverImage from "../CoverImage.svelte";
  import TrackRow from "../TrackRow.svelte";
  import MediaCard from "../ui/MediaCard.svelte";

  type FilterTab = "all" | "songs" | "albums" | "artists" | "playlists";

  let {
    results,
    filter = $bindable<FilterTab>("all"),
    hideMobileFilterBar = false,
  }: {
    results: SearchResults;
    filter?: FilterTab;
    hideMobileFilterBar?: boolean;
  } = $props();
  let filterBarEl = $state<HTMLDivElement | null>(null);
  let lastResults: SearchResults | null = null;

  $effect(() => {
    if (results !== lastResults) {
      lastResults = results;
      filter = "all";
      filterBarEl?.closest(".scroll-y")?.scrollTo({ top: 0 });
    }
  });

  let topArtist = $derived(results.artists[0] ?? null);
  let topFourSongs = $derived(results.tracks.slice(0, 4));
  let hideDuplicateArtists = $derived(
    filter === "all" && Boolean(topArtist) && results.artists.length === 1,
  );
  let totalCount = $derived(
    results.tracks.length +
      results.albums.length +
      results.artists.length +
      results.playlists.length,
  );
  let activeCount = $derived.by(() => {
    if (filter === "songs") return results.tracks.length;
    if (filter === "albums") return results.albums.length;
    if (filter === "artists") return results.artists.length;
    if (filter === "playlists") return results.playlists.length;
    return totalCount;
  });
  let activeCategoryLabel = $derived.by(() => {
    if (filter === "songs") return t("explore.songs");
    if (filter === "albums") return t("explore.albums");
    if (filter === "artists") return t("explore.artists");
    if (filter === "playlists") return t("explore.playlists");
    return t("explore.all");
  });
</script>

<div bind:this={filterBarEl} class="{hideMobileFilterBar ? 'hidden md:flex' : 'flex'} flex-wrap items-center gap-2 mb-6">
  <button
    type="button"
    class="hidden md:inline-flex items-center gap-1.5 px-3.5 py-1.5 rounded-full text-[13px] font-semibold bg-[var(--surface)] text-[var(--text)] hover:bg-[var(--surface-hover)] transition-colors active:scale-95"
    onclick={() => player.goBack()}
    title={t("nav.back")}
  >
    <ArrowLeft size={14} aria-hidden="true" />
    <span>{t("nav.back")}</span>
  </button>
  {#each [
    { id: "all", label: t("explore.all"), count: 0 },
    { id: "songs", label: t("explore.songs"), count: results.tracks.length },
    { id: "albums", label: t("explore.albums"), count: results.albums.length },
    { id: "artists", label: t("explore.artists"), count: results.artists.length },
    { id: "playlists", label: t("explore.playlists"), count: results.playlists.length },
  ] as tab (tab.id)}
    <button
      type="button"
      aria-pressed={filter === tab.id}
      class="px-4 py-1.5 rounded-full text-[13px] font-semibold tabular-nums transition-colors active:scale-95 {filter === tab.id ?'bg-[var(--text)] text-[var(--bg)]':'bg-[var(--surface)] text-[var(--text)] hover:bg-[var(--surface-hover)]'}"
      onclick={() => (filter = tab.id as FilterTab)}
    >
      {tab.label}{#if tab.count}&nbsp;· {tab.count}{/if}
    </button>
  {/each}
</div>

{#if activeCount === 0}
  <div
    role="status"
    class="min-h-[46vh] flex flex-col items-center justify-center text-center gap-3.5 py-12 px-6"
  >
    <span
      class="w-14 h-14 rounded-2xl bg-[var(--surface)] text-[var(--text-muted)] inline-flex items-center justify-center"
      aria-hidden="true"
    >
      <SearchX size={24} />
    </span>
    <div class="space-y-1.5 max-w-sm">
      <h2 class="m-0 text-[18px] font-extrabold tracking-tight text-[var(--text)]">
        {totalCount === 0
          ? t("explore.no_results_title")
          : t("explore.no_results_tab_title", { category: activeCategoryLabel })}
      </h2>
      <p class="m-0 text-[13.5px] text-[var(--text-muted)] leading-relaxed break-words">
        {#if totalCount === 0}
          {player.searchQuery.trim()
            ? t("explore.no_results_desc", { query: player.searchQuery.trim() })
            : t("explore.no_results_desc_generic")}
        {:else}
          {t("explore.no_results_tab_desc")}
        {/if}
      </p>
    </div>
    {#if totalCount === 0}
      <button
        type="button"
        class="pill-btn mt-1 px-4 py-2 text-[13px]"
        onclick={() => player.clearSearch()}
      >
        {t("header.clear_search")}
      </button>
    {:else}
      <button
        type="button"
        class="pill-btn primary mt-1 px-4 py-2 text-[13px]"
        onclick={() => (filter = "all")}
      >
        {t("explore.all")}
      </button>
    {/if}
  </div>
{/if}

{#if filter === "all" && (topArtist || topFourSongs.length > 0)}
  <div class="grid grid-cols-1 lg:grid-cols-12 gap-6 items-stretch mb-8">
    {#if topArtist}
      <section class="{topFourSongs.length > 0 ?'lg:col-span-5':'lg:col-span-12'} min-w-0 flex flex-col gap-3">
        <h2 class="section-title">{t("explore.top_result")}</h2>
        <div
          class="flex-1 p-5 rounded-2xl bg-[var(--surface-panel)] hover:bg-[var(--surface-hover)] flex flex-col justify-between gap-5 cursor-pointer transition-colors"
          style="background: linear-gradient(150deg, rgba(var(--ambient-rgb), calc(var(--ambient-card-a) * 0.55)), var(--surface-panel) 62%); box-shadow: var(--card-shadow);"
          role="button"
          tabindex="0"
          onclick={() => {
            player.recordRecentSearch({ kind: "artist", key: `ar:${topArtist.id}`, artist: topArtist });
            player.openArtist(topArtist.id, topArtist.name);
          }}
          onkeydown={(e) => {
            if (e.target !== e.currentTarget) return;
            if (e.key === "Enter") {
              player.recordRecentSearch({ kind: "artist", key: `ar:${topArtist.id}`, artist: topArtist });
              player.openArtist(topArtist.id, topArtist.name);
            } else if (e.key === " ") e.preventDefault();
          }}
          onkeyup={(e) => {
            if (e.target === e.currentTarget && e.key === " ") {
              player.recordRecentSearch({ kind: "artist", key: `ar:${topArtist.id}`, artist: topArtist });
              player.openArtist(topArtist.id, topArtist.name);
            }
          }}
        >
          <div class="flex items-center gap-4">
            <CoverImage
              class="w-20 h-20 rounded-full shrink-0 shadow-sm"
              src={topArtist.avatar_url}
              alt={topArtist.name}
              fallbackIcon="👤"
            />
            <div class="min-w-0 flex-1 flex flex-col gap-1">
              <span class="text-2xs font-bold uppercase tracking-[0.09em] text-[var(--accent-bright)]">
                {t("explore.artist_pill")}
              </span>
              <h3 class="m-0 text-[22px] font-bold tracking-[-0.02em] leading-tight truncate text-[var(--text)]">
                {topArtist.name}
              </h3>
              {#if topArtist.subscriber_count}
                <p class="m-0 text-[13.5px] text-[var(--text-muted)] tabular-nums truncate">
                  {formatSubscribers(topArtist.subscriber_count)}
                </p>
              {/if}
            </div>
          </div>

          <div class="flex items-center justify-between gap-3 pt-1">
            <span class="px-3 py-1 rounded-full text-[11.5px] font-semibold bg-[var(--surface)] text-[var(--text-muted)]">
              {player.qualityLabel}
            </span>
            <button
              type="button"
              class="w-11 h-11 rounded-full inline-flex items-center justify-center bg-[var(--accent)] hover:bg-[var(--accent-bright)] text-[var(--accent-ink,#ffffff)] shadow-sm transition-transform hover:scale-105 active:scale-95 shrink-0"
              title={t("home.play")}
              aria-label={`${t("home.play")} ${topArtist.name}`}
              onclick={(e) => {
                e.stopPropagation();
                if (topFourSongs[0]) {
                  player.replaceQueueAndPlay([topFourSongs[0]], 0, `Search: ${player.searchQuery}`);
                }
              }}
            >
              <Play size={18} fill="currentColor" class="translate-x-[1px]" aria-hidden="true" />
            </button>
          </div>
        </div>
      </section>
    {/if}

    {#if topFourSongs.length > 0}
      <section class="{topArtist ?'lg:col-span-7':'lg:col-span-12'} min-w-0 flex flex-col gap-3">
        <div class="flex items-baseline justify-between gap-2">
          <h2 class="section-title">{t("explore.songs")}</h2>
          {#if results.tracks.length > 4}
            <button
              type="button"
              class="inline-flex items-center gap-1 text-[13px] font-semibold text-[var(--accent-bright)] hover:underline transition-colors"
              onclick={() => (filter = "songs")}
            >
              <span>{t("home.see_all")}</span>
              <ArrowRight size={14} aria-hidden="true" />
            </button>
          {/if}
        </div>
        <div
          class="flex-1 rounded-2xl bg-[var(--surface-panel)] p-2.5 flex flex-col justify-center gap-0.5"
          style="box-shadow: var(--card-shadow);"
        >
          {#each topFourSongs as track (track.id)}
            <TrackRow
              {track}
              variant="compact"
              onPlay={() => {
                player.recordRecentSearch({ kind: "track", key: `tr:${track.id}`, track });
                player.replaceQueueAndPlay([track], 0, `Search: ${player.searchQuery}`);
              }}
            />
          {/each}
        </div>
      </section>
    {/if}
  </div>
{/if}

{#if (filter === "all" || filter === "artists") && results.artists.length > 0 && !hideDuplicateArtists}
  <div class="mt-6">
    <Carousel title={t("explore.artists")} minCardWidth={154}>
      {#each results.artists as artist (artist.id)}
        <MediaCard
          variant="circle"
          title={artist.name}
          subtitle={artist.subscriber_count ? formatSubscribers(artist.subscriber_count) : null}
          imageUrl={artist.avatar_url}
          onclick={() => {
            player.recordRecentSearch({ kind: "artist", key: `ar:${artist.id}`, artist });
            player.openArtist(artist.id, artist.name);
          }}
        />
      {/each}
    </Carousel>
  </div>
{/if}

{#if (filter === "all" || filter === "albums") && results.albums.length > 0}
  <div class="mt-6">
    <Carousel title={t("explore.albums")}>
      {#each results.albums as album (album.id)}
        <MediaCard
          variant="square"
          title={album.title}
          subtitle={album.artist}
          imageUrl={album.cover_url}
          wrapTitleOnMobile={false}
          onclick={() => {
            player.recordRecentSearch({ kind: "album", key: `al:${album.id}`, album });
            player.openAlbum(album.id, album.title, album.cover_url);
          }}
        />
      {/each}
    </Carousel>
  </div>
{/if}

{#if (filter === "all" || filter === "playlists") && results.playlists.length > 0}
  <div class="mt-6">
    <Carousel title={t("explore.playlists")}>
      {#each results.playlists as pl (pl.id)}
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
  </div>
{/if}

{#if filter === "songs" && results.tracks.length > 0}
  <section class="mt-6 flex flex-col gap-3">
    <h2 class="section-title">{t("explore.songs")}</h2>
    <div
      class="rounded-2xl bg-[var(--surface-panel)] p-2.5 flex flex-col gap-0.5"
      style="box-shadow: var(--card-shadow);"
    >
      {#each results.tracks as track (track.id)}
        <TrackRow
          {track}
          onPlay={() => {
            player.recordRecentSearch({ kind: "track", key: `tr:${track.id}`, track });
            player.replaceQueueAndPlay([track], 0, `Search: ${player.searchQuery}`);
          }}
        />
      {/each}
    </div>
  </section>
{/if}
