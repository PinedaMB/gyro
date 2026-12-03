<script lang="ts">
  import { ChevronDown, ChevronRight, ListMusic, MessageSquareQuote, Music, Sparkles } from "lucide-svelte";
  import { onDestroy } from "svelte";
  import { t } from "../lib/i18n.svelte";
  import { player } from "../lib/stores/player.svelte";
  import AnimatedCover from "./AnimatedCover.svelte";
  import SidebarPlayerControls from "./sidebar/SidebarPlayerControls.svelte";

  // Kept at SidebarPlayer level so switching tabs never cancels an active sleep timer
  let sleepRemainingSecs = $state<number | null>(null);
  let sleepInterval: number | undefined;
  let tallCoverReady = $state(false);

  let showTallBackdrop = $derived(
    player.sidebarTab === "player" &&
      !player.videoMode &&
      Boolean(player.animatedCoverTallUrl),
  );

  // Swipe-down to dismiss player sheet on mobile/compact viewports
  let scrollPaneEl = $state<HTMLDivElement | null>(null);
  let swipeDownY = $state(0);
  let swipeTracking = false;
  let swipeStartX = 0;
  let swipeStartY = 0;
  let swipeStartAt = 0;

  function hasScrolledAncestor(target: HTMLElement | null): boolean {
    let el: HTMLElement | null = target;
    while (el && el !== scrollPaneEl) {
      if (el.scrollTop > 2) return true;
      el = el.parentElement;
    }
    return Boolean(scrollPaneEl && scrollPaneEl.scrollTop > 2);
  }

  function handleTouchStart(e: TouchEvent) {
    if (window.innerWidth >= 1024 || e.touches.length !== 1) return;
    const target = e.target as HTMLElement | null;
    if (target?.closest("input[type='range'], canvas, [data-drag-handle]")) return;
    // Allow pull-down from top bar anytime; on lyrics tab only from top bar so scrolling lyrics never dismisses the sheet
    const inHeader = Boolean(target?.closest("[data-player-header]"));
    if (!inHeader && (player.sidebarTab === "lyrics" || hasScrolledAncestor(target))) return;
    const touch = e.touches[0];
    swipeTracking = true;
    swipeStartX = touch.clientX;
    swipeStartY = touch.clientY;
    swipeStartAt = performance.now();
    swipeDownY = 0;
  }

  function handleTouchMove(e: TouchEvent) {
    if (!swipeTracking || e.touches.length !== 1) return;
    const touch = e.touches[0];
    const dx = touch.clientX - swipeStartX;
    const dy = touch.clientY - swipeStartY;
    if (swipeDownY === 0) {
      if (dy < 8) {
        if (Math.abs(dx) > 12 || dy < -8) swipeTracking = false;
        return;
      }
      if (Math.abs(dx) * 1.25 > dy) {
        swipeTracking = false;
        return;
      }
    }
    swipeDownY = Math.max(0, Math.min(260, dy));
  }

  function handleTouchEnd() {
    if (!swipeTracking) return;
    const dy = swipeDownY;
    const elapsed = Math.max(1, performance.now() - swipeStartAt);
    const velocity = dy / elapsed;
    swipeTracking = false;
    swipeDownY = 0;
    if (dy > 90 || (dy > 48 && velocity > 0.45)) {
      player.closePlayerSheet();
    }
  }

  function setSleepTimer(minutes: number | null) {
    window.clearInterval(sleepInterval);
    sleepInterval = undefined;
    if (!minutes) {
      sleepRemainingSecs = null;
      return;
    }
    sleepRemainingSecs = minutes * 60;
    player.showToast(t("toast.sleep_set", { minutes }));
    sleepInterval = window.setInterval(() => {
      if (sleepRemainingSecs == null) return;
      sleepRemainingSecs -= 1;
      if (sleepRemainingSecs <= 0) {
        window.clearInterval(sleepInterval);
        sleepInterval = undefined;
        sleepRemainingSecs = null;
        if (player.isPlaying) void player.togglePlay();
        player.showToast(t("toast.sleep_ended"));
      }
    }, 1000);
  }

  onDestroy(() => {
    window.clearInterval(sleepInterval);
  });
</script>

<aside
  class="w-full md:w-[388px] lg:w-[360px] xl:w-[388px] shrink-0 h-full flex flex-col border-l max-md:border-l-0 border-[var(--border)] bg-[var(--bg-sidebar)] overflow-hidden relative select-none"
  style="contain: layout paint; background-image: linear-gradient(180deg, rgba(var(--ambient-rgb), 0.22) 0%, rgba(var(--ambient-rgb), 0.08) 52%, transparent 100%);{swipeDownY > 0
    ? ` transform: translateY(${swipeDownY}px); transition: none;`
    : ' transition: transform 180ms cubic-bezier(0.22, 1, 0.36, 1);'}"
  ontouchstart={handleTouchStart}
  ontouchmove={handleTouchMove}
  ontouchend={handleTouchEnd}
  ontouchcancel={handleTouchEnd}
>
  {#if showTallBackdrop}
    <div
      class="pointer-events-none absolute inset-x-0 top-0 h-[72%] z-0 overflow-hidden"
      style="transform: translateZ(0);"
    >
      <div
        class="w-full h-full"
        style="-webkit-mask-image: linear-gradient(180deg, #000 0%, #000 48%, rgba(0,0,0,0.72) 68%, rgba(0,0,0,0.24) 86%, transparent 100%);
               mask-image: linear-gradient(180deg, #000 0%, #000 48%, rgba(0,0,0,0.72) 68%, rgba(0,0,0,0.24) 86%, transparent 100%);"
      >
        <AnimatedCover
          showStaticFallback={false}
          videoUrl={player.animatedCoverTallUrl}
          playing={player.isPlaying && !player.partyMode}
          onReadyChange={(r) => (tallCoverReady = r)}
          class="w-full h-full"
        />
      </div>
      <div
        class="absolute inset-0 transition-opacity duration-500 {tallCoverReady
          ? 'opacity-100'
          : 'opacity-0'}"
        style="background: linear-gradient(180deg, rgba(12, 12, 15, 0.34) 0%, rgba(12, 12, 15, 0.08) 20%, transparent 45%, rgba(12, 12, 15, 0.36) 76%, transparent 100%);"
      ></div>
    </div>
  {/if}

  <!-- Mobile pull-down handle -->
  <div
    data-player-header
    class="relative z-10 lg:hidden shrink-0 flex justify-center pt-[calc(0.55rem+var(--safe-top))] pb-0.5"
    aria-hidden="true"
  >
    <div class="w-10 h-1 rounded-full bg-[var(--border-strong)]"></div>
  </div>

  <!-- Top context bar -->
  <div data-player-header class="relative z-10 shrink-0 flex items-center justify-between gap-3 px-5 pt-2 lg:pt-4 pb-2">
    <button
      type="button"
      class="icon-btn shrink-0 text-[var(--text-muted)] hover:text-[var(--text)]"
      title={t("player.collapse")}
      aria-label={t("player.collapse")}
      onclick={() => player.closePlayerSheet()}
    >
      <ChevronDown size={20} class="md:hidden" />
      <ChevronRight size={19} class="hidden md:block" />
    </button>
    <div class="min-w-0 flex flex-col leading-tight text-right">
      <span class="text-[11.5px] font-medium text-[var(--text-muted)]">{t("player.playing_from")}</span>
      <span class="text-[13px] font-semibold truncate">
        {player.sourceName === "Not playing" ? t("player.not_playing") : player.sourceName}
      </span>
    </div>
  </div>

  <!-- Active pane -->
  <div
    bind:this={scrollPaneEl}
    class="relative z-10 flex-1 min-h-0 px-7 pb-4 flex flex-col {player.sidebarTab === 'lyrics'
      ? 'overflow-hidden'
      : 'overflow-y-auto scroll-y'}"
  >
    {#if player.sidebarTab === "player"}
      <SidebarPlayerControls
        {sleepRemainingSecs}
        onSetSleepTimer={setSleepTimer}
        tallBackdropActive={showTallBackdrop && tallCoverReady}
      />
    {:else if player.sidebarTab === "lyrics"}
      {#await import("./sidebar/SidebarLyricsPane.svelte") then { default: SidebarLyricsPane }}
        <SidebarLyricsPane />
      {/await}
    {:else if player.sidebarTab === "related"}
      {#await import("./sidebar/SidebarRelatedPane.svelte") then { default: SidebarRelatedPane }}
        <SidebarRelatedPane />
      {/await}
    {:else}
      {#await import("./sidebar/SidebarQueuePane.svelte") then { default: SidebarQueuePane }}
        <SidebarQueuePane />
      {/await}
    {/if}
  </div>

  <!-- Bottom tab bar -->
  <nav
    class="relative z-10 shrink-0 grid grid-cols-4 gap-1 px-2.5 py-2 border-t border-[var(--border)] bg-[var(--bg-sidebar)]"
    style="padding-bottom: calc(0.5rem + var(--safe-bottom));"
    aria-label={t("a11y.player_tabs")}
  >
    <button
      type="button"
      aria-current={player.sidebarTab === "player" ? "page" : undefined}
      class="flex flex-col items-center justify-center gap-0.5 py-1.5 rounded-xl text-[11px] font-semibold border transition-colors {player.sidebarTab === 'player'
        ? 'bg-[var(--accent-soft)] border-[var(--accent-border)] text-[var(--accent-bright)]'
        : 'border-transparent text-[var(--text-muted)] hover:bg-[var(--surface)] hover:text-[var(--text)]'}"
      onclick={() => (player.sidebarTab = "player")}
    >
      <Music size={15} />
      <span class="truncate max-w-full px-0.5">{t("player.tab_player")}</span>
    </button>
    <button
      type="button"
      aria-current={player.sidebarTab === "lyrics" ? "page" : undefined}
      disabled={player.videoMode}
      class="flex flex-col items-center justify-center gap-0.5 py-1.5 rounded-xl text-[11px] font-semibold border transition-colors {player.sidebarTab === 'lyrics'
        ? 'bg-[var(--accent-soft)] border-[var(--accent-border)] text-[var(--accent-bright)]'
        : 'border-transparent text-[var(--text-muted)] hover:bg-[var(--surface)] hover:text-[var(--text)]'}"
      onclick={() => !player.videoMode && (player.sidebarTab = "lyrics")}
    >
      <MessageSquareQuote size={15} />
      <span class="truncate max-w-full px-0.5">{t("player.tab_lyrics")}</span>
    </button>
    <button
      type="button"
      aria-current={player.sidebarTab === "queue" ? "page" : undefined}
      class="flex flex-col items-center justify-center gap-0.5 py-1.5 rounded-xl text-[11px] font-semibold border transition-colors {player.sidebarTab === 'queue'
        ? 'bg-[var(--accent-soft)] border-[var(--accent-border)] text-[var(--accent-bright)]'
        : 'border-transparent text-[var(--text-muted)] hover:bg-[var(--surface)] hover:text-[var(--text)]'}"
      onclick={() => (player.sidebarTab = "queue")}
    >
      <ListMusic size={15} />
      <span class="truncate max-w-full px-0.5">{t("player.tab_queue")}</span>
    </button>
    <button
      type="button"
      aria-current={player.sidebarTab === "related" ? "page" : undefined}
      class="flex flex-col items-center justify-center gap-0.5 py-1.5 rounded-xl text-[11px] font-semibold border transition-colors {player.sidebarTab === 'related'
        ? 'bg-[var(--accent-soft)] border-[var(--accent-border)] text-[var(--accent-bright)]'
        : 'border-transparent text-[var(--text-muted)] hover:bg-[var(--surface)] hover:text-[var(--text)]'}"
      onclick={() => (player.sidebarTab = "related")}
    >
      <Sparkles size={15} />
      <span class="truncate max-w-full px-0.5">{t("player.tab_related")}</span>
    </button>
  </nav>
</aside>
