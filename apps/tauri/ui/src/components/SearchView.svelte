<script lang="ts">
  import { ArrowLeft, ArrowUpLeft, Clock, Play, Search, X } from "lucide-svelte";
  import { onMount } from "svelte";
  import { api, isTauriRuntime } from "../lib/api";
  import { t } from "../lib/i18n.svelte";
  import { player } from "../lib/stores/player.svelte";
  import type { SearchSuggestions } from "../lib/types";
  import CoverImage from "./CoverImage.svelte";
  import OfflineState from "./OfflineState.svelte";
  import ExploreGenresGrid from "./explore/ExploreGenresGrid.svelte";
  import ExploreSearchResults from "./explore/ExploreSearchResults.svelte";
  import ExploreSkeleton from "./explore/ExploreSkeleton.svelte";

  const EMPTY_SUGGESTIONS: SearchSuggestions = { terms: [], tracks: [], artists: [], albums: [] };

  type FilterTab = "all" | "songs" | "albums" | "artists" | "playlists";

  let query = $state(player.searchQuery);
  let suggestions = $state<SearchSuggestions>(EMPTY_SUGGESTIONS);
  let resultsFilter = $state<FilterTab>("all");
  let hasRichEntities = $derived(
    suggestions.artists.length > 0 ||
      suggestions.tracks.length > 0 ||
      suggestions.albums.length > 0,
  );
  let editing = $state(!player.searchQuery);
  let inputEl = $state<HTMLInputElement | null>(null);
  let debounceTimer: number | undefined;
  let suggestionReq = 0;

  let showingResults = $derived(!editing && !player.searchLoading && Boolean(player.searchResults));
  let hasActiveSearch = $derived(showingResults || player.searchLoading || query.trim().length > 0);

  let mobileFilterTabs = $derived.by(() => {
    const res = player.searchResults;
    if (!res) return [];
    return [
      { id: "all" as FilterTab, label: t("explore.all"), count: 0 },
      { id: "songs" as FilterTab, label: t("explore.songs"), count: res.tracks.length },
      { id: "albums" as FilterTab, label: t("explore.albums"), count: res.albums.length },
      { id: "artists" as FilterTab, label: t("explore.artists"), count: res.artists.length },
      { id: "playlists" as FilterTab, label: t("explore.playlists"), count: res.playlists.length },
    ];
  });

  $effect(() => {
    const storeQ = player.searchQuery;
    if (storeQ !== query && document.activeElement !== inputEl) {
      query = storeQ;
    }
    if (!storeQ) {
      editing = true;
    } else if (player.searchResults || player.searchLoading) {
      if (document.activeElement !== inputEl) {
        editing = false;
      }
    }
  });

  onMount(() => {
    if (player.genres.length === 0 && !player.genresLoading && !player.isOffline) {
      void player.loadGenres();
    }
    return () => {
      window.clearTimeout(debounceTimer);
      suggestionReq++;
    };
  });

  function handleInput() {
    editing = true;
    const req = ++suggestionReq;
    window.clearTimeout(debounceTimer);
    const trimmed = query.trim();
    if (!trimmed) {
      suggestions = EMPTY_SUGGESTIONS;
      player.clearSearch(false);
      return;
    }
    debounceTimer = window.setTimeout(async () => {
      if (!isTauriRuntime() || player.isOffline) return;
      try {
        const res = await api.getSearchSuggestions(trimmed);
        if (req === suggestionReq && query.trim() === trimmed) {
          suggestions = res;
        }
      } catch {
      }
    }, 150);
  }

  function submit(term: string) {
    const clean = term.trim();
    if (!clean || player.isOffline) return;
    query = clean;
    editing = false;
    suggestions = EMPTY_SUGGESTIONS;
    inputEl?.blur();
    if (player.tryOpenYtmLink(clean)) return;
    void player.runSearch(clean);
  }

  function clearInput() {
    query = "";
    suggestions = EMPTY_SUGGESTIONS;
    editing = true;
    player.clearSearch(false);
    inputEl?.focus();
  }

  function splitHighlight(term: string): [string, string] {
    const typed = query.trim();
    if (typed && term.toLowerCase().startsWith(typed.toLowerCase())) {
      return [term.slice(0, typed.length), term.slice(typed.length)];
    }
    return ["", term];
  }
</script>

<div class="w-full min-h-full flex flex-col">
  <div
    class="md:hidden pointer-events-none sticky top-0 z-20 px-3.5 pt-[calc(0.625rem+var(--safe-top))] pb-2.5"
  >
    <div
      aria-hidden="true"
      class="pointer-events-none absolute inset-x-0 top-0 -bottom-5 -z-10"
      style="background: linear-gradient(to bottom, var(--bg) 0%, color-mix(in srgb, var(--bg) 86%, transparent) 66%, transparent 100%); backdrop-filter: blur(12px); -webkit-backdrop-filter: blur(12px); -webkit-mask-image: linear-gradient(to bottom, #000 0%, #000 72%, transparent 100%); mask-image: linear-gradient(to bottom, #000 0%, #000 72%, transparent 100%);"
    ></div>

    <div
      class="pointer-events-auto w-full flex items-center gap-2 h-11 px-3.5 rounded-full bg-[var(--bg-elevated)]/88 backdrop-blur-md ring-1 ring-[var(--border-strong)]/45 shadow-card focus-within:ring-[var(--accent-border)] focus-within:bg-[var(--bg-elevated)] transition-[background-color,box-shadow]"
    >
      {#if hasActiveSearch}
        <button
          type="button"
          class="w-7 h-7 -ml-1 rounded-full inline-flex items-center justify-center text-[var(--text)] hover:bg-[var(--surface-hover)] active:scale-95 shrink-0 transition-colors"
          title={t("nav.back")}
          aria-label={t("nav.back")}
          onmousedown={(e) => e.preventDefault()}
          onclick={() => {
            clearInput();
            inputEl?.blur();
          }}
        >
          <ArrowLeft size={17} />
        </button>
      {:else}
        <Search size={16} class="text-[var(--text-muted)] shrink-0" aria-hidden="true" />
      {/if}
      <input
        bind:this={inputEl}
        type="text"
        disabled={player.isOffline}
        enterkeyhint="search"
        autocomplete="off"
        autocapitalize="off"
        spellcheck="false"
        class="w-full bg-transparent outline-none focus-visible:outline-none text-[15px] placeholder:text-[var(--text-muted)] disabled:cursor-not-allowed"
        bind:value={query}
        placeholder={player.isOffline ? t("network.search_disabled") : t("header.search_placeholder")}
        aria-label={t("header.search_placeholder")}
        onfocus={() => (editing = true)}
        oninput={handleInput}
        onkeydown={(e) => {
          if (e.key === "Enter") submit(query);
          else if (e.key === "Escape") inputEl?.blur();
        }}
      />
      {#if query.length > 0 && !player.isOffline}
        <button
          type="button"
          class="w-7 h-7 rounded-full inline-flex items-center justify-center text-[var(--text-muted)] hover:text-[var(--text)] hover:bg-[var(--surface-hover)] shrink-0"
          title={t("header.clear_search")}
          aria-label={t("header.clear_search")}
          onmousedown={(e) => e.preventDefault()}
          onclick={clearInput}
        >
          <X size={14} />
        </button>
      {/if}
    </div>

    {#if showingResults && mobileFilterTabs.length > 0}
      <div class="pointer-events-auto search-pills-scroller flex items-center gap-1.5 overflow-x-auto pt-2.5 -mx-3.5 px-3.5">
        {#each mobileFilterTabs as tab (tab.id)}
          <button
            type="button"
            aria-pressed={resultsFilter === tab.id}
            class="shrink-0 px-3.5 py-1.5 rounded-full text-[12.5px] font-semibold tabular-nums transition-colors active:scale-95 {resultsFilter === tab.id
              ? 'bg-[var(--text)] text-[var(--bg)] shadow-sm'
              : 'bg-[var(--bg-elevated)]/85 backdrop-blur-md text-[var(--text)] ring-1 ring-[var(--border-strong)]/40 hover:bg-[var(--surface-hover)]'}"
            onclick={() => (resultsFilter = tab.id)}
          >
            {tab.label}{#if tab.count}&nbsp;· {tab.count}{/if}
          </button>
        {/each}
      </div>
    {/if}
  </div>

  <div class="page-clamp">
    {#if player.isOffline}
      <OfflineState />
    {:else if !editing && player.searchLoading}
      <ExploreSkeleton />
    {:else if !editing && player.searchResults}
      <ExploreSearchResults
        results={player.searchResults}
        bind:filter={resultsFilter}
        hideMobileFilterBar={true}
      />
    {:else if query.trim().length > 0}
      <section class="space-y-1.5">
        <h2 class="text-[11.5px] font-bold uppercase tracking-[0.08em] text-[var(--text-muted)] px-1">
          {t("header.suggestions")}
        </h2>
        <div class="flex flex-col -mx-1.5">
          {#if suggestions.terms.length > 0}
            {#each suggestions.terms as term (term)}
              {@const [prefix, rest] = splitHighlight(term)}
              <div class="flex items-center gap-0.5 rounded-xl hover:bg-[var(--surface-hover)] transition-colors">
                <button
                  type="button"
                  class="flex-1 min-w-0 flex items-center gap-3 px-2.5 py-2.5 text-left text-[14.5px]"
                  onclick={() => submit(term)}
                >
                  <Search size={16} class="text-[var(--text-muted)] shrink-0" aria-hidden="true" />
                  <span class="truncate">
                    {#if prefix}
                      <span class="text-[var(--text-muted)]">{prefix}</span><strong class="font-semibold text-[var(--text)]">{rest}</strong>
                    {:else}
                      <span class="font-medium text-[var(--text)]">{term}</span>
                    {/if}
                  </span>
                </button>
                <button
                  type="button"
                  class="w-9 h-9 inline-flex items-center justify-center rounded-full text-[var(--text-muted)] hover:text-[var(--text)] hover:bg-[var(--surface)] shrink-0"
                  title={term}
                  aria-label={term}
                  onclick={() => {
                    query = term;
                    handleInput();
                    inputEl?.focus();
                  }}
                >
                  <ArrowUpLeft size={16} />
                </button>
              </div>
            {/each}
          {:else if !hasRichEntities}
            <button
              type="button"
              class="flex items-center gap-3 px-2.5 py-2.5 rounded-xl text-left text-[14.5px] hover:bg-[var(--surface-hover)] transition-colors"
              onclick={() => submit(query)}
            >
              <Search size={16} class="text-[var(--text-muted)] shrink-0" aria-hidden="true" />
              <span class="truncate font-medium text-[var(--text)]">{query.trim()}</span>
            </button>
          {/if}

          {#if hasRichEntities}
            {#if suggestions.terms.length > 0}
              <div class="my-2 mx-2.5 border-t border-[var(--border-hairline)]"></div>
            {/if}

            {#each suggestions.artists as artist (artist.id)}
              <button
                type="button"
                class="flex items-center gap-3 px-2.5 py-2 rounded-xl hover:bg-[var(--surface-hover)] text-left transition-colors"
                onclick={() => {
                  inputEl?.blur();
                  player.recordRecentSearch({ kind: "artist", key: `ar:${artist.id}`, artist });
                  player.openArtist(artist.id, artist.name);
                }}
              >
                <CoverImage
                  class="w-10 h-10 rounded-full shrink-0"
                  src={artist.avatar_url}
                  alt={artist.name}
                  fallbackIcon="👤"
                />
                <div class="min-w-0 flex-1">
                  <div class="text-[14px] font-bold truncate">{artist.name}</div>
                  <div class="text-[12px] text-[var(--text-muted)]">{t("explore.artist_pill")}</div>
                </div>
              </button>
            {/each}

            {#each suggestions.tracks as track (track.id)}
              <button
                type="button"
                class="flex items-center gap-3 px-2.5 py-2 rounded-xl hover:bg-[var(--surface-hover)] text-left transition-colors"
                onclick={() => {
                  inputEl?.blur();
                  player.recordRecentSearch({ kind: "track", key: `tr:${track.id}`, track });
                  player.replaceQueueAndPlay([track], 0, track.title);
                }}
              >
                <CoverImage
                  class="track-cover w-10 h-10 rounded-[8px] shrink-0"
                  src={track.cover_url}
                  alt=""
                />
                <div class="min-w-0 flex-1">
                  <div class="text-[14px] font-bold truncate">{track.title}</div>
                  <div class="text-[12px] text-[var(--text-muted)] truncate">{track.artist}</div>
                </div>
                <Play size={15} fill="currentColor" class="text-[var(--accent-bright)] shrink-0 mr-1" />
              </button>
            {/each}

            {#each suggestions.albums as album (album.id)}
              <button
                type="button"
                class="flex items-center gap-3 px-2.5 py-2 rounded-xl hover:bg-[var(--surface-hover)] text-left transition-colors"
                onclick={() => {
                  inputEl?.blur();
                  player.recordRecentSearch({ kind: "album", key: `al:${album.id}`, album });
                  player.openAlbum(album.id, album.title, album.cover_url);
                }}
              >
                <CoverImage
                  class="track-cover w-10 h-10 rounded-[8px] shrink-0"
                  src={album.cover_url}
                  alt=""
                />
                <div class="min-w-0 flex-1">
                  <div class="text-[14px] font-bold truncate">{album.title}</div>
                  <div class="text-[12px] text-[var(--text-muted)] truncate">
                    {t("album.badge_album")}{album.artist ? ` · ${album.artist}` : ""}
                  </div>
                </div>
              </button>
            {/each}
          {/if}
        </div>
      </section>
    {:else}
      <div class="space-y-6">
        {#if player.recentSearches.length > 0}
          <section class="space-y-1.5">
            <div class="flex items-center justify-between px-1">
              <h2 class="text-[11.5px] font-bold uppercase tracking-[0.08em] text-[var(--text-muted)]">
                {t("header.recent_searches")}
              </h2>
              <button
                type="button"
                class="text-[12.5px] font-semibold text-[var(--accent-bright)] hover:underline"
                onclick={() => player.clearSearchHistory()}
              >
                {t("header.clear")}
              </button>
            </div>
            <div class="flex flex-col -mx-1.5">
              {#each player.recentSearches as entry (entry.key)}
                <div class="flex items-center gap-0.5 rounded-xl hover:bg-[var(--surface-hover)] transition-colors">
                  {#if entry.kind === "query"}
                    <button
                      type="button"
                      class="flex-1 min-w-0 flex items-center gap-3 px-2.5 py-2.5 text-left text-[14.5px] font-medium"
                      onclick={() => submit(entry.term)}
                    >
                      <Clock size={16} class="text-[var(--text-muted)] shrink-0" aria-hidden="true" />
                      <span class="truncate">{entry.term}</span>
                    </button>
                    <button
                      type="button"
                      class="w-9 h-9 inline-flex items-center justify-center rounded-full text-[var(--text-muted)] hover:text-[var(--text)] hover:bg-[var(--surface)] shrink-0"
                      title={entry.term}
                      aria-label={entry.term}
                      onclick={() => {
                        query = entry.term;
                        handleInput();
                        inputEl?.focus();
                      }}
                    >
                      <ArrowUpLeft size={16} />
                    </button>
                  {:else if entry.kind === "artist"}
                    <button
                      type="button"
                      class="flex-1 min-w-0 flex items-center gap-3 px-2.5 py-2 text-left"
                      onclick={() => {
                        player.recordRecentSearch(entry);
                        player.openArtist(entry.artist.id, entry.artist.name);
                      }}
                    >
                      <CoverImage
                        class="w-10 h-10 rounded-full shrink-0"
                        src={entry.artist.avatar_url}
                        alt={entry.artist.name}
                        fallbackIcon="👤"
                      />
                      <div class="min-w-0 flex-1">
                        <div class="text-[14px] font-bold truncate">{entry.artist.name}</div>
                        <div class="text-[12px] text-[var(--text-muted)]">{t("explore.artist_pill")}</div>
                      </div>
                    </button>
                  {:else if entry.kind === "track"}
                    <button
                      type="button"
                      class="flex-1 min-w-0 flex items-center gap-3 px-2.5 py-2 text-left"
                      onclick={() => {
                        player.recordRecentSearch(entry);
                        player.replaceQueueAndPlay([entry.track], 0, entry.track.title);
                      }}
                    >
                      <CoverImage
                        class="track-cover w-10 h-10 rounded-[8px] shrink-0"
                        src={entry.track.cover_url}
                        alt=""
                      />
                      <div class="min-w-0 flex-1">
                        <div class="text-[14px] font-bold truncate">{entry.track.title}</div>
                        <div class="text-[12px] text-[var(--text-muted)] truncate">{entry.track.artist}</div>
                      </div>
                    </button>
                  {:else}
                    <button
                      type="button"
                      class="flex-1 min-w-0 flex items-center gap-3 px-2.5 py-2 text-left"
                      onclick={() => {
                        player.recordRecentSearch(entry);
                        player.openAlbum(entry.album.id, entry.album.title, entry.album.cover_url);
                      }}
                    >
                      <CoverImage
                        class="track-cover w-10 h-10 rounded-[8px] shrink-0"
                        src={entry.album.cover_url}
                        alt=""
                      />
                      <div class="min-w-0 flex-1">
                        <div class="text-[14px] font-bold truncate">{entry.album.title}</div>
                        <div class="text-[12px] text-[var(--text-muted)] truncate">
                          {t("album.badge_album")}{entry.album.artist ? ` · ${entry.album.artist}` : ""}
                        </div>
                      </div>
                    </button>
                  {/if}
                  <button
                    type="button"
                    class="w-9 h-9 inline-flex items-center justify-center rounded-full text-[var(--text-muted)] hover:text-[var(--text)] hover:bg-[var(--surface)] shrink-0"
                    title={t("queue.remove")}
                    aria-label={t("queue.remove")}
                    onclick={() => player.removeRecentSearch(entry.key)}
                  >
                    <X size={15} />
                  </button>
                </div>
              {/each}
            </div>
          </section>
        {/if}

        {#if player.genres.length > 0 || player.genresLoading}
          <ExploreGenresGrid genres={player.genres} showHeader={false} />
        {:else if player.recentSearches.length === 0}
          <div class="min-h-[42vh] flex flex-col items-center justify-center text-center gap-3 text-[var(--text-muted)]">
            <span class="w-14 h-14 rounded-2xl bg-[var(--surface)] inline-flex items-center justify-center">
              <Search size={24} />
            </span>
            <p class="text-[14px] max-w-xs">{t("header.search_placeholder")}</p>
          </div>
        {/if}
      </div>
    {/if}
  </div>
</div>

<style>
  .search-pills-scroller {
    scrollbar-width: none;
  }
  .search-pills-scroller::-webkit-scrollbar {
    display: none;
  }
</style>
