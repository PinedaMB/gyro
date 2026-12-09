<script lang="ts">
  import { ChevronLeft, ChevronRight } from "lucide-svelte";
  import { onDestroy } from "svelte";
  import { api, isTauriRuntime } from "../../lib/api";
  import { gradientForGenre, isMoodGenre } from "../../lib/genrePalette";
  import { t } from "../../lib/i18n.svelte";
  import { player } from "../../lib/stores/player.svelte";
  import type { Genre } from "../../lib/types";

  let { genres, showHeader = true }: { genres: Genre[]; showHeader?: boolean } = $props();

  const COVERS_CACHE_KEY = "gyro:genre-covers:v1";
  const COVERS_TTL_MS = 7 * 24 * 60 * 60 * 1000;
  const MAX_CONCURRENT = 2;

  type CoverCacheEntry = { covers: string[]; ts: number };
  type SectionKey = "moods" | "genres";

  function compactGenreThumb(url: string): string {
    if (!url.includes("googleusercontent.com") && !url.includes("ggpht.com")) return url;
    return url
      .replace(/=w\d+-h\d+[^&?]*$/, "=w160-h160-l80-rj")
      .replace(/=s\d+[^&?]*$/, "=s160-l80-rj");
  }

  function loadCoverCache(): Record<string, CoverCacheEntry> {
    if (typeof localStorage === "undefined") return {};
    try {
      const raw = localStorage.getItem(COVERS_CACHE_KEY);
      if (!raw) return {};
      const parsed = JSON.parse(raw) as Record<string, CoverCacheEntry>;
      const now = Date.now();
      const valid: Record<string, CoverCacheEntry> = {};
      for (const [id, entry] of Object.entries(parsed)) {
        if (entry && Array.isArray(entry.covers) && now - entry.ts < COVERS_TTL_MS) {
          valid[id] = entry;
        }
      }
      return valid;
    } catch {
      return {};
    }
  }

  let coverCache = loadCoverCache();
  let genreCovers = $state<Record<string, string[]>>(
    Object.fromEntries(Object.entries(coverCache).map(([k, v]) => [k, v.covers])),
  );

  const pendingQueue: string[] = [];
  const queuedOrActive = new Set<string>();
  let activeWorkers = 0;
  let saveTimer: number | null = null;
  let destroyed = false;

  function scheduleCacheSave() {
    if (saveTimer !== null || typeof localStorage === "undefined") return;
    saveTimer = window.setTimeout(() => {
      saveTimer = null;
      try {
        localStorage.setItem(COVERS_CACHE_KEY, JSON.stringify(coverCache));
      } catch {
      }
    }, 600);
  }

  function pumpCoverQueue() {
    if (destroyed || !isTauriRuntime() || player.isOffline) return;
    while (activeWorkers < MAX_CONCURRENT && pendingQueue.length > 0) {
      const id = pendingQueue.shift();
      if (!id || genreCovers[id]) continue;
      activeWorkers += 1;
      void api
        .getGenrePlaylists(id)
        .then(([, playlists]) => {
          if (destroyed) return;
          const urls: string[] = [];
          for (const pl of playlists) {
            if (pl.cover_url) {
              const small = compactGenreThumb(pl.cover_url);
              if (!urls.includes(small)) {
                urls.push(small);
                if (urls.length >= 2) break;
              }
            }
          }
          genreCovers[id] = urls;
          coverCache[id] = { covers: urls, ts: Date.now() };
          scheduleCacheSave();
        })
        .catch(() => {})
        .finally(() => {
          activeWorkers -= 1;
          queuedOrActive.delete(id);
          if (!destroyed && pendingQueue.length > 0) {
            window.setTimeout(pumpCoverQueue, 120);
          }
        });
    }
  }

  function enqueueCoverFetch(id: string) {
    if (destroyed || !isTauriRuntime() || player.isOffline) return;
    if (genreCovers[id] || queuedOrActive.has(id)) return;
    queuedOrActive.add(id);
    pendingQueue.push(id);
    pumpCoverQueue();
  }

  let observer: IntersectionObserver | null = null;

  function getObserver(): IntersectionObserver | null {
    if (typeof IntersectionObserver === "undefined") return null;
    if (!observer) {
      observer = new IntersectionObserver(
        (entries) => {
          for (const entry of entries) {
            if (!entry.isIntersecting) continue;
            const id = (entry.target as HTMLElement).dataset.genreId;
            if (id) enqueueCoverFetch(id);
            observer?.unobserve(entry.target);
          }
        },
        { rootMargin: "80px" },
      );
    }
    return observer;
  }

  function observeGenreCard(node: HTMLElement, id: string) {
    node.dataset.genreId = id;
    if (genreCovers[id]) return {};
    const io = getObserver();
    if (io) {
      io.observe(node);
    } else {
      enqueueCoverFetch(id);
    }
    return {
      destroy() {
        io?.unobserve(node);
      },
    };
  }

  let moodItems = $derived(genres.filter((g) => isMoodGenre(g.name)));
  let genreItems = $derived(genres.filter((g) => !isMoodGenre(g.name)));

  let sections = $derived.by(() => {
    if (moodItems.length > 0 && genreItems.length > 0) {
      return [
        { key: "moods" as SectionKey, title: t("explore.moods"), items: moodItems },
        { key: "genres" as SectionKey, title: t("explore.genres"), items: genreItems },
      ];
    }
    return [{ key: "genres" as SectionKey, title: t("explore.moods_genres"), items: genres }];
  });

  let expanded = $state<Record<SectionKey, boolean>>({ moods: false, genres: false });
  let scrollerEls = $state<Record<SectionKey, HTMLDivElement | null>>({ moods: null, genres: null });
  let canPrev = $state<Record<SectionKey, boolean>>({ moods: false, genres: false });
  let canNext = $state<Record<SectionKey, boolean>>({ moods: false, genres: false });
  let scrollRafs: Record<SectionKey, number | null> = { moods: null, genres: null };

  function syncScrollButtons(key: SectionKey) {
    const el = scrollerEls[key];
    if (!el) return;
    canPrev[key] = el.scrollLeft > 4;
    canNext[key] = el.scrollLeft + el.clientWidth < el.scrollWidth - 4;
  }

  function handleScroll(key: SectionKey) {
    if (scrollRafs[key] !== null) return;
    scrollRafs[key] = requestAnimationFrame(() => {
      scrollRafs[key] = null;
      syncScrollButtons(key);
    });
  }

  function scrollByPage(key: SectionKey, dir: -1 | 1) {
    const el = scrollerEls[key];
    if (!el) return;
    const step = Math.max(240, Math.round(el.clientWidth * 0.78));
    el.scrollBy({ left: dir * step, behavior: "smooth" });
  }

  function maskStyleFor(key: SectionKey): string {
    const prev = canPrev[key];
    const next = canNext[key];
    if (prev && next) {
      const grad = "linear-gradient(to right, transparent 0%, black 28px, black calc(100% - 28px), transparent 100%)";
      return `-webkit-mask-image: ${grad}; mask-image: ${grad};`;
    }
    if (next) {
      const grad = "linear-gradient(to right, black 0%, black calc(100% - 28px), transparent 100%)";
      return `-webkit-mask-image: ${grad}; mask-image: ${grad};`;
    }
    if (prev) {
      const grad = "linear-gradient(to right, transparent 0%, black 28px, black 100%)";
      return `-webkit-mask-image: ${grad}; mask-image: ${grad};`;
    }
    return "";
  }

  $effect(() => {
    void genres.length;
    const mExp = expanded.moods;
    const gExp = expanded.genres;
    requestAnimationFrame(() => {
      if (!mExp) syncScrollButtons("moods");
      if (!gExp) syncScrollButtons("genres");
    });
  });

  onDestroy(() => {
    destroyed = true;
    observer?.disconnect();
    observer = null;
    pendingQueue.length = 0;
    if (saveTimer !== null) {
      window.clearTimeout(saveTimer);
      saveTimer = null;
    }
    for (const key of ["moods", "genres"] as const) {
      if (scrollRafs[key] !== null) {
        cancelAnimationFrame(scrollRafs[key]!);
        scrollRafs[key] = null;
      }
    }
  });
</script>

{#snippet genreCard(g: Genre, snap: boolean)}
  {@const [from, to] = gradientForGenre(g.name)}
  {@const covers = genreCovers[g.id] ?? []}
  {@const backCover = covers[1] ? compactGenreThumb(covers[1]) : covers[0] ? compactGenreThumb(covers[0]) : null}
  {@const frontCover = covers[0] ? compactGenreThumb(covers[0]) : null}
  <button
    type="button"
    use:observeGenreCard={g.id}
    class="group relative h-[76px] sm:h-[82px] rounded-2xl overflow-hidden flex items-center text-left ring-1 ring-white/10 transition-[transform,filter] duration-150 hover:brightness-110 active:scale-[0.985] {snap
      ? 'snap-start'
      : ''}"
    style="background: linear-gradient(120deg, {from} 0%, {to} 100%); box-shadow: var(--card-shadow);"
    onclick={() => void player.runSearch(g.name)}
  >
    <span class="relative z-10 flex-1 pl-4 pr-24 text-[14.5px] sm:text-[15.5px] font-bold tracking-[-0.01em] text-white leading-tight line-clamp-2 drop-shadow-[0_1px_2px_rgba(0,0,0,0.35)]">
      {g.name}
    </span>

    <div class="pointer-events-none absolute right-2.5 inset-y-0 w-[94px] flex items-center justify-end" aria-hidden="true">
      <div
        class="w-[50px] h-[50px] sm:w-[54px] sm:h-[54px] rounded-[10px] overflow-hidden bg-white/12 shadow-[0_6px_16px_rgba(0,0,0,0.45)] ring-1 ring-black/25 -rotate-[14deg] translate-x-4 translate-y-1 transition-transform duration-200 group-hover:-rotate-[18deg] group-hover:translate-x-3 shrink-0"
      >
        {#if backCover}
          <img
            src={backCover}
            alt=""
            loading="lazy"
            decoding="async"
            referrerpolicy="no-referrer"
            class="w-full h-full object-cover"
          />
        {/if}
      </div>
      <div
        class="w-[52px] h-[52px] sm:w-[56px] sm:h-[56px] rounded-[10px] overflow-hidden bg-white/16 shadow-[0_8px_20px_rgba(0,0,0,0.55)] ring-1 ring-black/25 -rotate-[4deg] translate-y-2.5 transition-transform duration-200 group-hover:rotate-[2deg] group-hover:scale-105 shrink-0"
      >
        {#if frontCover}
          <img
            src={frontCover}
            alt=""
            loading="lazy"
            decoding="async"
            referrerpolicy="no-referrer"
            class="w-full h-full object-cover"
          />
        {/if}
      </div>
    </div>
  </button>
{/snippet}

{#if showHeader}
  <h1 class="m-0 text-[28px] md:text-[32px] font-extrabold tracking-tight">{t("explore.title")}</h1>
  <p class="muted mt-1 text-[13.5px] md:text-[14px]">{t("explore.subtitle")}</p>
{/if}

{#if player.genresLoading && genres.length === 0}
  <section class="mt-6 space-y-3" aria-busy="true">
    <div class="h-6 w-44 rounded-lg skeleton"></div>
    <div class="grid grid-cols-2 md:grid-cols-3 lg:grid-cols-4 gap-3">
      {#each [0, 1, 2, 3, 4, 5, 6, 7] as i (i)}
        <div class="h-[76px] sm:h-[82px] rounded-2xl skeleton-soft"></div>
      {/each}
    </div>
  </section>
{:else if genres.length > 0}
  {#each sections as section (section.key)}
    <section class="mt-6 space-y-3">
      <div class="flex items-center justify-between gap-3">
        <h2 class="section-title">{section.title}</h2>
        <div class="flex items-center gap-1.5 shrink-0">
          <button
            type="button"
            class="pill-btn py-1 px-3 text-[12px]"
            aria-expanded={expanded[section.key]}
            onclick={() => (expanded[section.key] = !expanded[section.key])}
          >
            {expanded[section.key] ? t("artist.show_less") : t("artist.more")}
          </button>
          {#if !expanded[section.key]}
            <button
              type="button"
              class="w-8 h-8 rounded-full inline-flex items-center justify-center bg-[var(--surface)] hover:bg-[var(--surface-hover)] text-[var(--text)] transition-colors disabled:opacity-30"
              disabled={!canPrev[section.key]}
              title={t("carousel.prev")}
              aria-label={t("carousel.prev")}
              onclick={() => scrollByPage(section.key, -1)}
            >
              <ChevronLeft size={16} aria-hidden="true" />
            </button>
            <button
              type="button"
              class="w-8 h-8 rounded-full inline-flex items-center justify-center bg-[var(--surface)] hover:bg-[var(--surface-hover)] text-[var(--text)] transition-colors disabled:opacity-30"
              disabled={!canNext[section.key]}
              title={t("carousel.next")}
              aria-label={t("carousel.next")}
              onclick={() => scrollByPage(section.key, 1)}
            >
              <ChevronRight size={16} aria-hidden="true" />
            </button>
          {/if}
        </div>
      </div>

      {#if expanded[section.key]}
        <div class="grid grid-cols-2 md:grid-cols-3 lg:grid-cols-4 gap-3">
          {#each section.items as g (g.id)}
            {@render genreCard(g, false)}
          {/each}
        </div>
      {:else}
        <div
          bind:this={scrollerEls[section.key]}
          onscroll={() => handleScroll(section.key)}
          style={maskStyleFor(section.key)}
          class="genre-scroller grid grid-flow-col grid-rows-2 auto-cols-[minmax(210px,248px)] sm:auto-cols-[minmax(236px,270px)] gap-3 overflow-x-auto py-1 scroll-smooth snap-x snap-proximity"
        >
          {#each section.items as g (g.id)}
            {@render genreCard(g, true)}
          {/each}
        </div>
      {/if}
    </section>
  {/each}
{/if}

<style>
  .genre-scroller {
    scrollbar-width: none;
  }
  .genre-scroller::-webkit-scrollbar {
    display: none;
  }
</style>
