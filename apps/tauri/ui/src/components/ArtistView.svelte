<script module lang="ts">
  import type { ArtistDetails } from "../lib/types";

  const ARTIST_CACHE_MAX = 20;
  const artistCache = new Map<string, ArtistDetails>();

  function cacheArtist(id: string, data: ArtistDetails): void {
    if (artistCache.has(id)) artistCache.delete(id);
    artistCache.set(id, data);
    if (artistCache.size > ARTIST_CACHE_MAX) {
      const oldestKey = artistCache.keys().next().value;
      if (oldestKey !== undefined) artistCache.delete(oldestKey);
    }
  }
</script>

<script lang="ts">
  import { Heart, Play } from "lucide-svelte";
  import { api, isTauriRuntime } from "../lib/api";
  import { t } from "../lib/i18n.svelte";
  import { player } from "../lib/stores/player.svelte";
  import ArtistAllSongsPage from "./artist/ArtistAllSongsPage.svelte";
  import ArtistDiscography from "./artist/ArtistDiscography.svelte";
  import ArtistDiscographyPage from "./artist/ArtistDiscographyPage.svelte";
  import ArtistHero from "./artist/ArtistHero.svelte";
  import ArtistPopularTracks from "./artist/ArtistPopularTracks.svelte";
  import CoverImage from "./CoverImage.svelte";
  import OfflineState from "./OfflineState.svelte";

  let { artistId, artistName }: { artistId: string; artistName: string } = $props();

  let details = $state<ArtistDetails | null>(null);
  let loading = $state(false);
  let activeSubpage = $state<"main" | "songs" | "albums" | "singles">("main");
  let rootEl = $state<HTMLDivElement | null>(null);
  let loadedId: string | null = null;

  let savedByArtist = $derived.by(() => {
    const targetName = (details?.name ?? artistName).trim().toLowerCase();
    return player.favorites.filter(
      (tr) =>
        tr.artist_id === artistId ||
        (targetName.length > 0 && tr.artist.toLowerCase().includes(targetName)),
    );
  });

  let latestRelease = $derived(details?.albums?.[0] ?? details?.singles?.[0] ?? null);

  function scrollPaneTop(behavior: ScrollBehavior = "auto") {
    rootEl?.closest(".scroll-y")?.scrollTo({ top: 0, behavior });
  }

  $effect(() => {
    const id = artistId;
    const name = artistName;
    if (loadedId === id && (details !== null || loading)) return;
    loadedId = id;
    activeSubpage = "main";
    scrollPaneTop("auto");

    const cached = artistCache.get(id);
    if (cached) {
      details = cached;
      loading = false;
      return;
    }

    details = null;
    if (!isTauriRuntime()) return;
    loading = true;
    void api
      .getArtist(id, name)
      .then((res) => {
        cacheArtist(id, res);
        if (artistId === id) details = res;
      })
      .catch((err) => {
        if (artistId === id) loadedId = null;
        player.showToast(String(err));
      })
      .finally(() => {
        if (artistId === id) loading = false;
      });
  });

  function openAllSongs() {
    activeSubpage = "songs";
    scrollPaneTop("smooth");
  }

  function openDiscography(tab: "albums" | "singles") {
    activeSubpage = tab;
    scrollPaneTop("smooth");
  }

  function backToArtist() {
    activeSubpage = "main";
    scrollPaneTop("smooth");
  }
</script>

<div bind:this={rootEl} class="w-full">
{#if player.isOffline}
  <div class="page-clamp">
    <OfflineState />
  </div>
{:else if activeSubpage === "songs" && details}
  <ArtistAllSongsPage
    artistName={details.name}
    tracks={details.tracks}
    onBack={backToArtist}
  />
{:else if (activeSubpage === "albums" || activeSubpage === "singles") && details}
  <ArtistDiscographyPage
    artistName={details.name}
    albums={details.albums}
    singles={details.singles ?? []}
    initialTab={activeSubpage}
    onBack={backToArtist}
  />
{:else}
  <div class="w-full pb-28">
    <ArtistHero {artistId} {artistName} {details} />

    <div class="w-full max-w-[1400px] mx-auto px-6 space-y-8">
      {#if savedByArtist.length > 0}
        <div
          class="flex items-center justify-between gap-4 px-4 py-3 rounded-2xl bg-[var(--surface-panel)]"
          style="box-shadow: var(--card-shadow);"
        >
          <div class="flex items-center gap-3 min-w-0">
            <span class="w-10 h-10 rounded-xl bg-[var(--coral)]/18 text-[var(--coral)] flex items-center justify-center shrink-0">
              <Heart size={18} fill="currentColor" />
            </span>
            <div class="min-w-0">
              <div class="text-2xs font-bold uppercase tracking-[0.07em] text-[var(--accent-bright)]">
                {t("artist.in_library")}
              </div>
              <div class="text-[14px] font-semibold truncate">
                {savedByArtist.length === 1
                  ? t("artist.in_library_one")
                  : t("artist.in_library_many", { count: savedByArtist.length })}
              </div>
            </div>
          </div>
          <button
            type="button"
            class="pill-btn primary shrink-0"
            onclick={() =>
              player.replaceQueueAndPlay(
                savedByArtist,
                0,
                `${details?.name ?? artistName} · ${t("collection.favorites")}`,
              )}
          >
            <Play size={14} fill="currentColor" />
            {t("artist.play")}
          </button>
        </div>
      {/if}
      {#if loading}
        <div class="space-y-6 animate-pulse pt-2" aria-busy="true">
          <div class="h-5 w-40 rounded bg-[var(--skeleton)]"></div>
          <div class="divide-y divide-[var(--border)]">
            {#each [0, 1, 2, 3, 4] as _}
              <div class="flex items-center gap-4 py-3">
                <div class="w-9 h-9 rounded-[6px] bg-[var(--skeleton)]"></div>
                <div class="flex-1 space-y-2">
                  <div class="h-3.5 w-48 rounded bg-[var(--skeleton)]"></div>
                  <div class="h-3 w-32 rounded bg-[var(--skeleton-soft)]"></div>
                </div>
                <div class="h-3 w-28 rounded bg-[var(--skeleton-soft)] hidden lg:block"></div>
                <div class="h-3 w-10 rounded bg-[var(--skeleton-soft)]"></div>
              </div>
            {/each}
          </div>
          <div class="pt-4 space-y-3">
            <div class="h-5 w-36 rounded bg-[var(--skeleton)]"></div>
            <div class="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-5 gap-3.5">
              {#each [0, 1, 2, 3, 4] as _}
                <div class="space-y-2.5">
                  <div class="aspect-square w-full rounded-xl bg-[var(--skeleton)]"></div>
                  <div class="h-3.5 w-4/5 rounded bg-[var(--skeleton)]"></div>
                  <div class="h-3 w-1/2 rounded bg-[var(--skeleton-soft)]"></div>
                </div>
              {/each}
            </div>
          </div>
        </div>
      {:else if details}
        {#if latestRelease}
          {@const isAlbumRelease = Boolean(details.albums?.[0])}
          <div class="grid grid-cols-1 lg:grid-cols-12 gap-6 xl:gap-7 items-stretch">
            <div class="lg:col-span-7 flex">
              <ArtistPopularTracks
                artistName={details.name}
                tracks={details.tracks}
                onShowAll={openAllSongs}
              />
            </div>

            <section class="lg:col-span-5 flex flex-col gap-3">
              <h2 class="section-title">{t("artist.latest_release")}</h2>
              <article
                class="flex-1 rounded-2xl bg-[var(--surface-panel)] p-6 flex flex-col justify-between gap-6"
                style="background: linear-gradient(150deg, rgba(var(--ambient-rgb), calc(var(--ambient-card-a) * 0.55)), var(--surface-panel) 62%); box-shadow: var(--card-shadow);"
              >
                <div class="flex items-center gap-5">
                  <button
                    type="button"
                    class="group shrink-0 rounded-2xl overflow-hidden shadow-md focus-visible:outline-2 focus-visible:outline-[var(--accent-bright)]"
                    onclick={() =>
                      latestRelease &&
                      player.openAlbum(latestRelease.id, latestRelease.title, latestRelease.cover_url)}
                  >
                    <CoverImage
                      class="w-32 h-32 xl:w-36 xl:h-36 rounded-2xl transition-transform duration-300 group-hover:scale-[1.03]"
                      src={latestRelease.cover_url}
                      alt={latestRelease.title}
                      targetPx={320}
                    />
                  </button>
                  <div class="min-w-0 flex-1 flex flex-col gap-1.5">
                    <span class="text-2xs font-bold uppercase tracking-[0.08em] text-[var(--accent-bright)] tabular-nums">
                      {isAlbumRelease ? t("album.badge_album") : t("artist.singles")}{latestRelease.year ? ` · ${latestRelease.year}` : ""}
                    </span>
                    <h3 class="text-[20px] xl:text-[22px] font-bold tracking-[-0.02em] leading-snug line-clamp-2 text-[var(--text)]">
                      {latestRelease.title}
                    </h3>
                    <p class="text-[13.5px] text-[var(--text-muted)] truncate">
                      {details.name}
                    </p>
                  </div>
                </div>

                <div class="flex items-center justify-between gap-3 pt-2 border-t border-[var(--border-hairline)]">
                  <span class="text-[12px] font-medium text-[var(--text-muted)]">
                    {latestRelease.year ?? details.name}
                  </span>
                  <button
                    type="button"
                    class="inline-flex items-center gap-2 px-5 py-2.5 rounded-full text-[13px] font-bold bg-[var(--accent)] hover:bg-[var(--accent-bright)] text-[var(--accent-ink,#ffffff)] transition-transform active:scale-95"
                    onclick={() =>
                      latestRelease &&
                      player.openAlbum(latestRelease.id, latestRelease.title, latestRelease.cover_url)}
                  >
                    <Play size={14} fill="currentColor" class="translate-x-[1px]" />
                    <span>{t("artist.play")}</span>
                  </button>
                </div>
              </article>
            </section>
          </div>
        {:else}
          <ArtistPopularTracks
            artistName={details.name}
            tracks={details.tracks}
            onShowAll={openAllSongs}
          />
        {/if}
        <ArtistDiscography {details} onOpenDiscography={openDiscography} />
      {/if}
    </div>
  </div>
{/if}
</div>
