<script lang="ts">
  import {
    Compass,
    Download,
    Dumbbell,
    Loader2,
    Moon,
    RefreshCw,
    Sparkles,
    Target,
    WifiOff,
    Zap,
  } from "lucide-svelte";
  import { api, isTauriRuntime } from "../lib/api";
  import { t } from "../lib/i18n.svelte";
  import { topPlayedTracks } from "../lib/listeningStats";
  import { player } from "../lib/stores/player.svelte";
  import type { RelatedFeed, Track } from "../lib/types";
  import Carousel from "./Carousel.svelte";
  import CoverImage from "./CoverImage.svelte";
  import OfflineState from "./OfflineState.svelte";
  import TrackRow from "./TrackRow.svelte";
  import HomeContinueCard from "./home/HomeContinueCard.svelte";
  import HomeFeaturedHero from "./home/HomeFeaturedHero.svelte";
  import HomeOnRepeat from "./home/HomeOnRepeat.svelte";
  import HomePersonalMixes from "./home/HomePersonalMixes.svelte";
  import HomeQuickPicks from "./home/HomeQuickPicks.svelte";
  import HomeShortcuts from "./home/HomeShortcuts.svelte";
  import HomeSkeleton from "./home/HomeSkeleton.svelte";
  import HomeTrendingCharts from "./home/HomeTrendingCharts.svelte";

  type HomeFilter = "all" | "downloaded";
  type MoodId = "energy" | "relax" | "focus" | "workout";

  const MOOD_CHIPS = [
    {
      id: "energy" as MoodId,
      labelKey: "home.chip_energy" as const,
      query: "energize upbeat hits mix",
      genreMatch: ["energ", "feel good", "party", "upbeat"],
      icon: Zap,
    },
    {
      id: "relax" as MoodId,
      labelKey: "home.chip_relax" as const,
      query: "chill relax acoustic music",
      genreMatch: ["chill", "relax", "sleep", "calm"],
      icon: Moon,
    },
    {
      id: "focus" as MoodId,
      labelKey: "home.chip_focus" as const,
      query: "focus instrumental study music",
      genreMatch: ["focus", "study", "concentr"],
      icon: Target,
    },
    {
      id: "workout" as MoodId,
      labelKey: "home.chip_workout" as const,
      query: "workout gym motivation music",
      genreMatch: ["workout", "gym", "fitness", "entrena"],
      icon: Dumbbell,
    },
  ] as const;

  let activeFilter = $state<HomeFilter>("all");
  let loadingMoodId = $state<MoodId | null>(null);
  let seedOffset = $state(0);
  let chipsEl = $state<HTMLDivElement | null>(null);

  $effect(() => {
    const scroller = chipsEl;
    if (!scroller || typeof window === "undefined") return;
    if (typeof CSS !== "undefined" && CSS.supports("animation-timeline", "scroll()")) return;
    const first = scroller.firstElementChild;
    const last = scroller.lastElementChild;
    if (!first || !last || typeof IntersectionObserver === "undefined") return;
    const observer = new IntersectionObserver(
      (entries) => {
        for (const { target, intersectionRatio } of entries) {
          if (target === first) scroller.classList.toggle("more-start", intersectionRatio < 1);
          if (target === last) scroller.classList.toggle("more-end", intersectionRatio < 1);
        }
      },
      { root: scroller, threshold: 1, rootMargin: "1px" },
    );
    observer.observe(first);
    observer.observe(last);
    return () => observer.disconnect();
  });

  let greeting = $derived.by(() => {
    const h = new Date().getHours();
    if (h >= 5 && h < 12) return t("home.morning");
    if (h >= 12 && h < 19) return t("home.afternoon");
    return t("home.evening");
  });

  // Collect all unique downloaded tracks across library + recents for offline & Downloaded chip
  let downloadedTracks = $derived.by<Track[]>(() => {
    const seen = new Set<string>();
    const out: Track[] = [];
    const pushIfDownloaded = (tr: Track) => {
      if (seen.has(tr.id) || !player.isTrackDownloaded(tr.id)) return;
      seen.add(tr.id);
      out.push(tr);
    };
    for (const tr of player.favorites) pushIfDownloaded(tr);
    for (const pl of player.userPlaylists) {
      for (const tr of pl.tracks) pushIfDownloaded(tr);
    }
    for (const tr of player.recentTracks) pushIfDownloaded(tr);
    return out;
  });

  // Mirror HomeShortcuts track selection so Quick Picks never duplicates those same songs
  let shortcutTrackIds = $derived.by<Set<string>>(() => {
    let usedSlots = (player.favorites.length > 0 ? 1 : 0) + player.sortedUserPlaylists.length;
    const ids = new Set<string>();
    for (const tr of player.recentTracks) {
      if (usedSlots >= 6) break;
      if (ids.has(tr.id)) continue;
      ids.add(tr.id);
      usedSlots += 1;
    }
    return ids;
  });

  let hasPersonalLibrary = $derived(
    player.recentTracks.length > 0 ||
      player.favorites.length > 0 ||
      player.userPlaylists.length > 0 ||
      player.followedArtists.length > 0,
  );

  // Build varied recommendation seeds from top played + favorites + recent tracks
  let seedCandidates = $derived.by<Track[]>(() => {
    const seen = new Set<string>();
    const out: Track[] = [];
    const add = (tr: Track) => {
      if (seen.has(tr.id)) return;
      seen.add(tr.id);
      out.push(tr);
    };
    for (const stat of topPlayedTracks(player.listeningStats, 4)) add(stat.track);
    for (const tr of player.favorites.slice(0, 4)) add(tr);
    for (const tr of player.recentTracks.slice(0, 4)) add(tr);
    return out;
  });

  let seedTrack = $derived(
    seedCandidates.length > 0 ? seedCandidates[seedOffset % seedCandidates.length] : null,
  );
  let relatedFeed = $state<RelatedFeed | null>(null);
  let relatedSeedId = $state<string | null>(null);
  let relatedLoading = $state(false);

  $effect(() => {
    const seed = seedTrack;
    if (!seed || player.isOffline || !isTauriRuntime()) {
      relatedLoading = false;
      return;
    }
    if (relatedSeedId === seed.id && relatedFeed) return;
    relatedSeedId = seed.id;
    relatedLoading = true;
    void api
      .getRelatedForTrack(seed.id)
      .then((feed) => {
        if (relatedSeedId === seed.id) {
          relatedFeed = feed;
        }
      })
      .catch(() => {
        // Non-fatal: personalized sections remain hidden if unavailable
      })
      .finally(() => {
        if (relatedSeedId === seed.id) {
          relatedLoading = false;
        }
      });
  });

  // Deduplicated Quick Picks: non-shortcut recent tracks, topped up with favorites & related tracks
  let quickPickTracks = $derived.by<Track[]>(() => {
    const seen = new Set<string>(shortcutTrackIds);
    const out: Track[] = [];
    const add = (tr: Track) => {
      if (out.length >= 9 || seen.has(tr.id)) return;
      seen.add(tr.id);
      out.push(tr);
    };
    for (const tr of player.recentTracks) add(tr);
    for (const tr of player.favorites) add(tr);
    if (relatedFeed) {
      for (const tr of relatedFeed.tracks) add(tr);
    }
    // If the user has very few total tracks and everything was in shortcuts, still show up to 6
    if (out.length === 0 && player.recentTracks.length > 0) {
      return player.recentTracks.slice(0, 6);
    }
    return out;
  });

  let featuredAlbum = $derived(player.homeFeed?.new_albums[0] ?? null);
  let newReleases = $derived(player.homeFeed?.new_albums.slice(0, 12) ?? []);

  async function launchMoodRadio(mood: (typeof MOOD_CHIPS)[number]) {
    if (!isTauriRuntime() || player.isOffline || loadingMoodId) return;
    loadingMoodId = mood.id;
    const label = t(mood.labelKey);
    try {
      // 1. Prefer an official matching mood/genre station playlist when available
      const matchedGenre = player.genres.find((g) => {
        const lower = g.name.toLowerCase();
        return mood.genreMatch.some((kw) => lower.includes(kw));
      });
      if (matchedGenre) {
        const [, playlists] = await api.getGenrePlaylists(matchedGenre.id);
        const firstPl = playlists[0];
        if (firstPl) {
          const [, plTracks] = await api.getPlaylistTracks(firstPl.id);
          if (plTracks.length > 0) {
            player.replaceQueueAndPlay(plTracks, 0, label);
            player.showToast(t("home.mood_radio_started", { mood: label }));
            return;
          }
        }
      }

      // 2. Fallback: search seed track and expand via YouTube Music radio
      const res = await api.searchAll(mood.query);
      const seed = res.tracks[0];
      if (seed) {
        const radio = await api.getRadioTracks(seed.id);
        const list = [seed, ...radio.filter((tr) => tr.id !== seed.id)];
        player.replaceQueueAndPlay(list, 0, label);
        player.showToast(t("home.mood_radio_started", { mood: label }));
      }
    } catch (err) {
      player.showToast(String(err));
    } finally {
      loadingMoodId = null;
    }
  }
</script>

<div class="page-clamp">
  {#if player.isOffline && downloadedTracks.length === 0}
    <OfflineState />
  {:else}
    <div class="flex items-center justify-between gap-2 mb-4">
      <div>
        <h1 class="text-[28px] md:text-[32px] font-extrabold tracking-[-0.025em] leading-tight">
          {greeting}
        </h1>
        <p class="text-[13.5px] md:text-[14px] text-[var(--text-muted)] mt-0.5">
          {t("home.subtitle")}
        </p>
      </div>
      {#if !player.isOffline}
        <button
          type="button"
          class="hidden md:inline-flex pill-btn shrink-0"
          onclick={() => {
            player.clearSearch();
            player.navigateTab("explore");
          }}
        >
          <Compass size={15} aria-hidden="true" />
          <span>{t("home.discover_more")}</span>
        </button>
      {/if}
    </div>

    {#if player.isOffline}
      <!-- Offline-capable Home when user has downloaded tracks -->
      <div
        role="status"
        class="mb-4 flex items-center gap-2.5 px-3.5 py-2.5 rounded-xl bg-[var(--danger)]/10 border border-[var(--danger)]/25 text-[13px] font-semibold text-[var(--text)]"
      >
        <WifiOff size={15} class="text-[var(--danger)] shrink-0" aria-hidden="true" />
        <span>{t("home.offline_banner")}</span>
      </div>

      <HomeContinueCard />

      <HomeQuickPicks tracks={downloadedTracks} title={t("home.downloaded_ready")} />
    {:else}
      <!-- Mood & intent filter chips -->
      <div
        bind:this={chipsEl}
        class="home-chips-scroll flex items-center gap-2 overflow-x-auto pb-0.5 mb-4 md:mb-5 -mx-4 px-4 md:mx-0 md:px-0"
      >
        <button
          type="button"
          aria-pressed={activeFilter === "all"}
          class="home-chip shrink-0 inline-flex items-center gap-1.5 px-3.5 py-1.5 rounded-full text-[13px] font-semibold border transition-colors active:scale-95 {activeFilter === 'all'
            ? 'bg-[var(--accent-soft)] border-[var(--accent-border)] text-[var(--accent-bright)]'
            : 'bg-[var(--surface)] border-[var(--border)] text-[var(--text)] hover:bg-[var(--surface-hover)]'}"
          onclick={() => (activeFilter = "all")}
        >
          <Sparkles size={13} aria-hidden="true" />
          {t("home.chip_all")}
        </button>

        {#if downloadedTracks.length > 0}
          <button
            type="button"
            aria-pressed={activeFilter === "downloaded"}
            class="home-chip shrink-0 inline-flex items-center gap-1.5 px-3.5 py-1.5 rounded-full text-[13px] font-semibold border transition-colors active:scale-95 {activeFilter === 'downloaded'
              ? 'bg-[var(--accent-soft)] border-[var(--accent-border)] text-[var(--accent-bright)]'
              : 'bg-[var(--surface)] border-[var(--border)] text-[var(--text)] hover:bg-[var(--surface-hover)]'}"
            onclick={() =>
              (activeFilter = activeFilter === "downloaded" ? "all" : "downloaded")}
          >
            <Download size={13} aria-hidden="true" />
            {t("home.chip_downloaded")}
            <span class="text-[11px] opacity-75 numeric">· {downloadedTracks.length}</span>
          </button>
        {/if}

        {#each MOOD_CHIPS as mood (mood.id)}
          {@const Icon = mood.icon}
          {@const busy = loadingMoodId === mood.id}
          <button
            type="button"
            aria-disabled={loadingMoodId !== null}
            aria-busy={busy}
            class="home-chip shrink-0 inline-flex items-center gap-1.5 px-3.5 py-1.5 rounded-full text-[13px] font-semibold border bg-[var(--surface)] border-[var(--border)] text-[var(--text)] hover:bg-[var(--surface-hover)] hover:border-[var(--border-strong)] transition-colors active:scale-95 aria-disabled:opacity-60"
            onclick={() => void launchMoodRadio(mood)}
          >
            {#if busy}
              <Loader2 size={13} class="animate-spin text-[var(--accent-bright)]" aria-hidden="true" />
            {:else}
              <Icon size={13} class="text-[var(--accent-bright)]" aria-hidden="true" />
            {/if}
            {t(mood.labelKey)}
          </button>
        {/each}
      </div>

      {#if activeFilter === "downloaded"}
        <HomeContinueCard />
        {#if downloadedTracks.length > 0}
          <HomeQuickPicks tracks={downloadedTracks} title={t("home.downloaded_ready")} />
        {:else}
          <p class="py-12 text-center text-[14px] text-[var(--text-muted)]">
            {t("home.no_downloaded")}
          </p>
        {/if}
      {:else if hasPersonalLibrary}
        <HomeContinueCard />

        <HomeShortcuts />

        <HomeQuickPicks tracks={quickPickTracks} />

        <HomePersonalMixes />

        <HomeOnRepeat />

        {#if seedTrack && relatedLoading && !relatedFeed}
          <section class="mt-6 space-y-3 animate-pulse" aria-busy="true">
            <div class="h-5 w-56 rounded-md bg-[var(--skeleton)]"></div>
            <div class="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-5 gap-3">
              {#each [0, 1, 2, 3, 4] as k (k)}
                <div class="space-y-2 p-2">
                  <div class="aspect-square rounded-xl bg-[var(--skeleton)]"></div>
                  <div class="h-3.5 w-4/5 rounded bg-[var(--skeleton)]"></div>
                  <div class="h-3 w-3/5 rounded bg-[var(--skeleton)]"></div>
                </div>
              {/each}
            </div>
          </section>
        {:else if seedTrack && relatedFeed}
          {#if relatedFeed.albums.length > 0}
            <div class="mt-6">
              {#if seedCandidates.length > 1}
                <div class="flex justify-end mb-1">
                  <button
                    type="button"
                    class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full text-[11.5px] font-semibold text-[var(--text-muted)] hover:text-[var(--text)] hover:bg-[var(--surface-hover)] transition-colors"
                    onclick={() => (seedOffset = (seedOffset + 1) % seedCandidates.length)}
                  >
                    <RefreshCw size={12} class={relatedLoading ? "animate-spin" : ""} aria-hidden="true" />
                    {t("home.shuffle_seed")}
                  </button>
                </div>
              {/if}
              <Carousel title={t("home.because_you_listened", { title: seedTrack.title })}>
                {#each relatedFeed.albums.slice(0, 12) as album (album.id)}
                  <button
                    type="button"
                    class="group p-2 rounded-2xl hover:bg-[var(--surface-hover)] text-left flex flex-col gap-2 transition-colors"
                    onclick={() => player.openAlbum(album.id, album.title, album.cover_url)}
                  >
                    <div class="relative w-full rounded-xl overflow-clip shadow-[0_6px_18px_rgba(15,23,42,0.18)] border border-[var(--border)]">
                      <CoverImage
                        class="media-cover !rounded-none transition-transform duration-300 group-hover:scale-[1.03]"
                        src={album.cover_url}
                        alt=""
                      />
                    </div>
                    <div class="px-0.5 space-y-0.5 w-full">
                      <strong class="block w-full text-[14px] md:text-[14.5px] font-bold max-md:line-clamp-2 max-md:leading-snug max-md:whitespace-normal md:truncate">
                        {album.title}
                      </strong>
                      <span class="block text-[12.5px] md:text-[13px] text-[var(--text-muted)] truncate w-full">
                        {album.artist}
                      </span>
                    </div>
                  </button>
                {/each}
              </Carousel>
            </div>
          {:else if relatedFeed.tracks.length > 0}
            <section class="mt-6 flex flex-col gap-3">
              <div class="flex items-center justify-between gap-2">
                <h2 class="section-title">
                  {t("home.because_you_listened", { title: seedTrack.title })}
                </h2>
                {#if seedCandidates.length > 1}
                  <button
                    type="button"
                    class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full text-[11.5px] font-semibold text-[var(--text-muted)] hover:text-[var(--text)] hover:bg-[var(--surface-hover)] transition-colors shrink-0"
                    onclick={() => (seedOffset = (seedOffset + 1) % seedCandidates.length)}
                  >
                    <RefreshCw size={12} class={relatedLoading ? "animate-spin" : ""} aria-hidden="true" />
                    {t("home.shuffle_seed")}
                  </button>
                {/if}
              </div>
              <div class="track-list">
                {#each relatedFeed.tracks.slice(0, 6) as track, i (track.id + ":" + i)}
                  <TrackRow
                    {track}
                    onPlay={() =>
                      player.replaceQueueAndPlay(
                        relatedFeed?.tracks ?? [],
                        i,
                        t("related.tracks"),
                      )}
                  />
                {/each}
              </div>
            </section>
          {/if}

          {#if relatedFeed.artists.length > 0}
            <div class="home-below-fold mt-6">
              <Carousel title={t("related.artists")} minCardWidth={148}>
                {#each relatedFeed.artists.slice(0, 10) as artist (artist.id)}
                  <button
                    type="button"
                    class="group p-2.5 rounded-2xl hover:bg-[var(--surface-hover)] flex flex-col items-center text-center gap-2 transition-colors"
                    onclick={() => player.openArtist(artist.id, artist.name)}
                  >
                    <div class="w-full aspect-square rounded-full overflow-clip shadow-[0_6px_18px_rgba(15,23,42,0.18)] border border-[var(--border)]">
                      <CoverImage
                        class="w-full h-full transition-transform duration-300 group-hover:scale-[1.04]"
                        src={artist.avatar_url}
                        alt=""
                        fallbackIcon="👤"
                      />
                    </div>
                    <strong class="w-full text-[13.5px] font-bold truncate">{artist.name}</strong>
                  </button>
                {/each}
              </Carousel>
            </div>
          {/if}
        {/if}

        {#if player.followedArtists.length > 0}
          <div class="home-below-fold mt-6">
            <Carousel title={t("collection.followed_artists")} minCardWidth={148}>
              {#each player.followedArtists as artist (artist.id)}
                <button
                  type="button"
                  class="group p-2.5 rounded-2xl hover:bg-[var(--surface-hover)] flex flex-col items-center text-center gap-2 transition-colors"
                  onclick={() => player.openArtist(artist.id, artist.name)}
                >
                  <div class="w-full aspect-square rounded-full overflow-clip shadow-[0_6px_18px_rgba(15,23,42,0.18)] border border-[var(--border)]">
                    <CoverImage
                      class="w-full h-full transition-transform duration-300 group-hover:scale-[1.04]"
                      src={artist.avatar_url}
                      alt=""
                      fallbackIcon="👤"
                    />
                  </div>
                  <strong class="w-full text-[13.5px] font-bold truncate">{artist.name}</strong>
                </button>
              {/each}
            </Carousel>
          </div>
        {/if}

        <!-- Fresh discovery for returning users too -->
        {#if newReleases.length > 0}
          <div class="home-below-fold mt-6">
            <Carousel title={t("home.new_releases")}>
              {#each newReleases as album (album.id)}
                <button
                  type="button"
                  class="group p-2 rounded-2xl hover:bg-[var(--surface-hover)] text-left flex flex-col gap-2 transition-colors"
                  onclick={() => player.openAlbum(album.id, album.title, album.cover_url)}
                >
                  <div class="relative w-full rounded-xl overflow-clip shadow-[0_6px_18px_rgba(15,23,42,0.18)] border border-[var(--border)]">
                    <CoverImage
                      class="media-cover !rounded-none transition-transform duration-300 group-hover:scale-[1.03]"
                      src={album.cover_url}
                      alt=""
                    />
                  </div>
                  <div class="px-0.5 space-y-0.5 w-full">
                    <strong class="block w-full text-[14px] md:text-[14.5px] font-bold max-md:line-clamp-2 max-md:leading-snug max-md:whitespace-normal md:truncate">
                      {album.title}
                    </strong>
                    <span class="block text-[12.5px] md:text-[13px] text-[var(--text-muted)] truncate w-full">
                      {album.artist}
                    </span>
                  </div>
                </button>
              {/each}
            </Carousel>
          </div>
        {/if}
      {:else}
        <!-- First-time user fallback before any local listening history exists -->
        {#if player.homeLoading && !player.homeFeed}
          <HomeSkeleton />
        {/if}

        {#if featuredAlbum}
          <HomeFeaturedHero album={featuredAlbum} />
        {/if}

        <HomeTrendingCharts />
      {/if}
    {/if}
  {/if}
</div>

<style>
  @property --home-chip-fade-start {
    syntax: "<length>";
    inherits: false;
    initial-value: 0px;
  }

  @property --home-chip-fade-end {
    syntax: "<length>";
    inherits: false;
    initial-value: 0px;
  }

  .home-chips-scroll {
    --fade-size: 2.25rem;
    --fade-dir: right;
    --fade-start-pos: 0;
    --fade-end-pos: 100%;
    scrollbar-width: none;
    -ms-overflow-style: none;
    overscroll-behavior-x: contain;
    scroll-padding-inline: var(--fade-size);
    mask:
      linear-gradient(black, black) no-clip subtract,
      linear-gradient(to var(--fade-dir), black, transparent) var(--fade-start-pos) 0 /
        var(--home-chip-fade-start) 100% no-repeat no-clip,
      linear-gradient(to var(--fade-dir), transparent, black) var(--fade-end-pos) 0 /
        var(--home-chip-fade-end) 100% no-repeat no-clip;
    transition:
      --home-chip-fade-start 200ms ease,
      --home-chip-fade-end 200ms ease;
  }

  .home-chips-scroll:dir(rtl) {
    --fade-dir: left;
    --fade-start-pos: 100%;
    --fade-end-pos: 0;
  }

  .home-chips-scroll:global(.more-start) {
    --home-chip-fade-start: var(--fade-size);
  }

  .home-chips-scroll:global(.more-end) {
    --home-chip-fade-end: var(--fade-size);
  }

  @supports (animation-timeline: scroll()) {
    .home-chips-scroll {
      transition: none;
      animation:
        home-chip-fade-start linear both,
        home-chip-fade-end linear both;
      animation-timeline: scroll(self inline);
      animation-range:
        0 var(--fade-size),
        calc(100% - var(--fade-size)) 100%;
    }
  }

  @keyframes home-chip-fade-start {
    to {
      --home-chip-fade-start: var(--fade-size);
    }
  }

  @keyframes home-chip-fade-end {
    from {
      --home-chip-fade-end: var(--fade-size);
    }
  }

  .home-chips-scroll::-webkit-scrollbar {
    display: none;
  }

  @media (pointer: coarse) {
    .home-chip {
      min-block-size: 2.375rem;
    }
  }

  .home-below-fold {
    content-visibility: auto;
    contain-intrinsic-block-size: auto 18rem;
  }
</style>
