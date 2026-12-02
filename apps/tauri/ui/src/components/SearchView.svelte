<script lang="ts">
  import { ArrowLeft, ArrowUpLeft, Clock, Play, Search, X } from "lucide-svelte";
  import { onMount } from "svelte";
  import { api, isTauriRuntime } from "../lib/api";
  import { colorForGenre } from "../lib/genrePalette";
  import { t } from "../lib/i18n.svelte";
  import { player } from "../lib/stores/player.svelte";
  import type { Genre, SearchSuggestions } from "../lib/types";
  import CoverImage from "./CoverImage.svelte";
  import OfflineState from "./OfflineState.svelte";
  import ExploreSearchResults from "./explore/ExploreSearchResults.svelte";
  import ExploreSkeleton from "./explore/ExploreSkeleton.svelte";

  const EMPTY_SUGGESTIONS: SearchSuggestions = { terms: [], tracks: [], artists: [], albums: [] };

  function genreColor(g: Genre): string {
    return colorForGenre(g.name);
  }

  let query = $state(player.searchQuery);
  let suggestions = $state<SearchSuggestions>(EMPTY_SUGGESTIONS);
  let hasRichEntities = $derived(
    suggestions.artists.length > 0 ||
      suggestions.tracks.length > 0 ||
      suggestions.albums.length > 0,
  );
  let editing = $state(!player.searchQuery);
  let inputEl = $state<HTMLInputElement | null>(null);
  let debounceTimer: number | undefined;
  let suggestionReq = 0;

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
    if (!player.searchQuery && !player.isOffline) {
      requestAnimationFrame(() => inputEl?.focus());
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
        // Non-fatal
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
  <!-- Mobile dedicated YouTube Music-style search bar -->
  <div
    class="md:hidden sticky top-0 z-20 flex items-center gap-2 px-3 pt-[calc(0.5rem+var(--safe-top))] pb-2.5 bg-[var(--bg-elevated)] border-b border-[var(--border)]"
  >
    <button
      type="button"
      class="icon-btn shrink-0"
      title={t("nav.back")}
      aria-label={t("nav.back")}
      onclick={() => player.goBack()}
    >
      <ArrowLeft size={19} />
    </button>

    <div
      class="flex-1 min-w-0 flex items-center gap-2 h-10 px-3.5 rounded-full bg-[var(--surface)] border border-[var(--border)] focus-within:border-[var(--accent-border)] focus-within:bg-[var(--bg)] focus-within:ring-2 focus-within:ring-[var(--accent-soft)] transition-[transform,background-color,border-color,color,box-shadow]"
    >
      <Search size={15} class="text-[var(--text-muted)] shrink-0" aria-hidden="true" />
      <input
        bind:this={inputEl}
        type="text"
        disabled={player.isOffline}
        enterkeyhint="search"
        autocomplete="off"
        autocapitalize="off"
        spellcheck="false"
        class="w-full bg-transparent outline-none focus-visible:!outline-none text-[15px] placeholder:text-[var(--text-muted)] disabled:cursor-not-allowed"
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
  </div>

  <div class="page-clamp">
    {#if player.isOffline}
      <OfflineState />
    {:else if !editing && player.searchLoading}
      <ExploreSkeleton />
    {:else if !editing && player.searchResults}
      <ExploreSearchResults results={player.searchResults} />
    {:else if query.trim().length > 0}
      <!-- Live suggestions list (stays stable while typing; never flashes back to recents) -->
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
              <div class="my-2 mx-2.5 border-t border-[var(--border)]"></div>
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
                  class="w-10 h-10 !rounded-full shrink-0 border border-[var(--border)]"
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
                  class="track-cover !w-10 !h-10 !rounded-[8px] shrink-0"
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
                  class="track-cover !w-10 !h-10 !rounded-[8px] shrink-0"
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
          <!-- Recent searches (mixed queries, artists, tracks & albums) -->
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
                        class="w-10 h-10 !rounded-full shrink-0 border border-[var(--border)]"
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
                        class="track-cover !w-10 !h-10 !rounded-[8px] shrink-0"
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
                        class="track-cover !w-10 !h-10 !rounded-[8px] shrink-0"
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

        {#if player.genres.length > 0}
          <!-- Quick genre discovery grid so the search screen never feels empty -->
          <section class="space-y-2.5">
            <h2 class="text-[11.5px] font-bold uppercase tracking-[0.08em] text-[var(--text-muted)] px-1">
              {t("explore.moods_genres")}
            </h2>
            <div class="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-4 gap-2">
              {#each player.genres.slice(0, 12) as g (g.id)}
                {@const c = genreColor(g)}
                <button
                  type="button"
                  class="h-11 rounded-[9px] overflow-hidden bg-[var(--card-bg)] hover:bg-[var(--surface-hover)] border border-[var(--border)] hover:border-[var(--border-strong)] flex items-center text-left transition-[transform,background-color,border-color,color,box-shadow] duration-150 active:scale-[0.98]"
                  style="box-shadow: var(--card-shadow);"
                  onclick={() => submit(g.name)}
                >
                  <span class="w-[6px] self-stretch shrink-0" style="background: {c};"></span>
                  <span class="flex-1 px-3 text-[13px] font-semibold truncate">{g.name}</span>
                </button>
              {/each}
            </div>
          </section>
        {:else if player.recentSearches.length === 0}
          <div class="min-h-[42vh] flex flex-col items-center justify-center text-center gap-3 text-[var(--text-muted)]">
            <span class="w-14 h-14 rounded-2xl bg-[var(--surface)] border border-[var(--border)] inline-flex items-center justify-center">
              <Search size={24} />
            </span>
            <p class="text-[14px] max-w-xs">{t("header.search_placeholder")}</p>
          </div>
        {/if}
      </div>
    {/if}
  </div>
</div>
