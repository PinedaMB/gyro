<script lang="ts">
  import {
    ChevronDown,
    ChevronRight,
    Disc3,
    Ellipsis,
    Film,
    ListMusic,
    MessageSquareQuote,
    Music,
    PartyPopper,
    Radio,
    Timer,
  } from "lucide-svelte";
  import { onDestroy } from "svelte";
  import { cubicOut } from "svelte/easing";
  import { scale } from "svelte/transition";
  import { t } from "../lib/i18n.svelte";
  import { device } from "../lib/stores/device.svelte";
  import { player } from "../lib/stores/player.svelte";
  import { formatDuration } from "../lib/types";
  import AnimatedCover from "./AnimatedCover.svelte";
  import ModalSheet from "./ModalSheet.svelte";
  import SegmentedControl, { type SegmentedOption } from "./SegmentedControl.svelte";
  import SidebarPlayerControls from "./sidebar/SidebarPlayerControls.svelte";

  type MediaMode = "song" | "video";

  let sleepRemainingSecs = $state<number | null>(null);
  let sleepInterval: number | undefined;
  let tallCoverReady = $state(false);
  let menuOpen = $state(false);
  let startingRadio = $state(false);

  let hasTallBackdrop = $derived(
    !player.videoMode && Boolean(player.animatedCoverTallUrl),
  );

  $effect(() => {
    void player.animatedCoverTallUrl;
    tallCoverReady = false;
  });

  let modeOptions = $derived<SegmentedOption<MediaMode>[]>([
    {
      value: "song",
      label: t("player.mode_song"),
      icon: Music,
      disabled: false,
    },
    {
      value: "video",
      label: t("player.mode_video"),
      icon: Film,
      disabled:
        !player.videoFeatureEnabled ||
        player.isOffline ||
        (!player.videoMode && !player.currentTrack?.is_video && !player.canSwitchVideoMode),
    },
  ]);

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
  class="w-full md:w-[360px] xl:w-[388px] shrink-0 h-full flex flex-col border-l-0 md:border-l border-[var(--border-hairline)] bg-[var(--bg-sidebar)] overflow-hidden relative select-none"
  style="contain: layout paint; background-image: linear-gradient(180deg, rgba(var(--ambient-rgb), 0.2) 0%, rgba(var(--ambient-rgb), 0.06) 48%, transparent 100%);{swipeDownY > 0
    ? ` transform: translateY(${swipeDownY}px); transition: none;`
    : ' transition: transform 240ms cubic-bezier(0.2, 0, 0, 1);'}"
  ontouchstart={handleTouchStart}
  ontouchmove={handleTouchMove}
  ontouchend={handleTouchEnd}
  ontouchcancel={handleTouchEnd}
>
  {#if hasTallBackdrop}
    <div
      class="pointer-events-none absolute inset-x-0 top-0 h-[72%] z-0 overflow-hidden transition-[opacity,filter,transform] duration-300 {player.sidebarTab === 'player'
        ? 'opacity-100 blur-0 scale-100'
        : 'opacity-35 blur-xl scale-105'}"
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
          playing={player.isPlaying && !player.partyMode && player.sidebarOpen}
          onReadyChange={(r) => (tallCoverReady = r)}
          class="w-full h-full"
        />
      </div>
      <div
        class="absolute inset-0 transition-opacity duration-500 {tallCoverReady ? 'opacity-100' : 'opacity-0'}"
        style="background: linear-gradient(180deg, rgba(12, 12, 15, 0.34) 0%, rgba(12, 12, 15, 0.08) 20%, transparent 45%, rgba(12, 12, 15, 0.36) 76%, transparent 100%);"
      ></div>
    </div>
  {/if}

  <div
    data-player-header
    class="relative z-10 md:hidden shrink-0 flex justify-center pt-[calc(0.55rem+var(--safe-top))] pb-0.5"
    aria-hidden="true"
  >
    <div class="w-10 h-1 rounded-full bg-[var(--handle-pill)]"></div>
  </div>

  <div data-player-header class="relative z-20 shrink-0 flex items-center justify-between gap-2 px-5 pt-2.5 lg:pt-4 pb-2">
    <button
      type="button"
      class="w-8 h-8 rounded-full inline-flex items-center justify-center shrink-0 border border-[var(--border-strong)] bg-[var(--bg-elevated)]/85 text-[var(--text)] shadow-sm backdrop-blur-sm hover:bg-[var(--bg-elevated)] transition-all duration-[120ms] ease-out active:scale-[0.97]"
      title={t("player.collapse")}
      aria-label={t("player.collapse")}
      onclick={() => player.closePlayerSheet()}
    >
      <ChevronDown size={18} class="md:hidden" />
      <ChevronRight size={17} class="hidden md:block" />
    </button>

    <div class="min-w-0 flex-1 flex justify-center">
      {#if player.currentTrack && player.videoFeatureEnabled}
        <SegmentedControl
          options={modeOptions}
          value={player.videoMode ? "video" : "song"}
          size="sm"
          ariaLabel={t("player.mode_song")}
          onchange={(mode) => player.setVideoMode(mode === "video")}
        />
      {:else}
        <div class="min-w-0 flex flex-col leading-tight text-center">
          <span class="text-2xs font-medium text-[var(--text-muted)]">{t("player.playing_from")}</span>
          <span class="text-[12.5px] font-semibold truncate">
            {player.sourceName === "Not playing" ? t("player.not_playing") : player.sourceName}
          </span>
        </div>
      {/if}
    </div>

    <div class="relative shrink-0">
      <button
        type="button"
        class="relative w-8 h-8 rounded-full inline-flex items-center justify-center border border-[var(--border-strong)] shadow-sm backdrop-blur-sm transition-all duration-[120ms] ease-out active:scale-[0.97] {menuOpen
          ? 'bg-[var(--accent)] text-[var(--accent-ink)]'
          : 'bg-[var(--bg-elevated)]/85 text-[var(--text)] hover:bg-[var(--bg-elevated)]'}"
        title={t("artist.more")}
        aria-label={t("artist.more")}
        aria-expanded={menuOpen}
        onclick={() => (menuOpen = !menuOpen)}
      >
        <Ellipsis size={17} />
        {#if sleepRemainingSecs != null}
          <span class="w-1.5 h-1.5 rounded-full bg-[var(--accent-bright)] absolute top-1 right-1"></span>
        {/if}
      </button>

      {#snippet playerMenu()}
        {#if player.currentTrack?.album && player.currentTrack.album_id && !player.isOffline}
          <button
            type="button"
            class="ctx-item text-[13px]"
            onclick={() => {
              const tr = player.currentTrack;
              menuOpen = false;
              if (tr?.album_id && tr.album) {
                player.openAlbum(tr.album_id, tr.album, tr.cover_large_url ?? tr.cover_url);
              }
            }}
          >
            <Disc3 size={15} class="text-[var(--text-muted)] shrink-0" />
            <span class="truncate">{player.currentTrack.album}</span>
          </button>
        {/if}

        <button
          type="button"
          class="ctx-item text-[13px] disabled:opacity-40"
          disabled={!player.currentTrack || startingRadio || player.isOffline}
          onclick={async () => {
            menuOpen = false;
            startingRadio = true;
            try {
              await player.startRadioFromCurrent();
            } finally {
              startingRadio = false;
            }
          }}
        >
          <Radio size={15} class="text-[var(--text-muted)] shrink-0" />
          <span>{t("ctx.start_radio")}</span>
        </button>

        <button
          type="button"
          class="ctx-item text-[13px] disabled:opacity-40"
          disabled={player.videoMode}
          onclick={() => {
            if (player.videoMode) return;
            menuOpen = false;
            player.openPartyMode();
          }}
        >
          <PartyPopper size={15} class="text-[var(--accent-bright)] shrink-0" />
          <span>{t("header.party_mode")}</span>
        </button>

        <div class="pt-1.5 mt-1 border-t border-[var(--border-hairline)] px-2 pb-1.5 space-y-2">
          <div class="flex items-center justify-between text-[11.5px]">
            <span class="inline-flex items-center gap-1.5 font-semibold text-[var(--text-muted)]">
              <Timer size={13} />
              {t("player.sleep_timer")}
            </span>
            {#if sleepRemainingSecs != null}
              <span class="font-mono font-semibold text-[var(--accent-bright)] numeric">
                {formatDuration(sleepRemainingSecs)}
              </span>
            {/if}
          </div>
          <div class="grid grid-cols-5 gap-1">
            {#each [null, 15, 30, 45, 60] as mins}
              <button
                type="button"
                class="py-1 rounded-lg text-2xs font-semibold transition-colors {mins === null && sleepRemainingSecs === null
                  ? 'bg-[var(--accent-soft)] text-[var(--accent-bright)]'
                  : 'bg-[var(--surface)] hover:bg-[var(--surface-hover)] text-[var(--text)]'}"
                onclick={() => {
                  setSleepTimer(mins);
                  menuOpen = false;
                }}
              >
                {mins === null ? "Off" : `${mins}m`}
              </button>
            {/each}
          </div>
        </div>
      {/snippet}

      {#if menuOpen}
        {#if device.isMobile}
          <ModalSheet
            open={menuOpen}
            label={t("artist.more")}
            title={t("artist.more")}
            scrollBody={false}
            onClose={() => (menuOpen = false)}
          >
            <div class="px-2 pb-2 space-y-1">
              {@render playerMenu()}
            </div>
          </ModalSheet>
        {:else}
          <button
            type="button"
            aria-label={t("common.close")}
            class="fixed inset-0 z-20 cursor-default bg-transparent"
            onclick={() => (menuOpen = false)}
          ></button>
          <div
            transition:scale={{ start: 0.95, duration: 130, easing: cubicOut }}
            class="absolute right-0 top-10 z-[var(--z-popover)] w-[244px] max-w-[calc(100vw-24px)] rounded-2xl bg-[var(--bg-elevated)] border border-[var(--border-strong)] shadow-popover p-1.5 space-y-1 origin-top-right"
          >
            {@render playerMenu()}
          </div>
        {/if}
      {/if}
    </div>
  </div>

  <div
    bind:this={scrollPaneEl}
    class="relative z-10 flex-1 min-h-0 px-5 flex flex-col {player.sidebarTab === 'lyrics'
      ? 'overflow-visible pb-2'
      : 'scroll-y'}"
    style={player.sidebarTab === "lyrics"
      ? undefined
      : player.sidebarTab === "queue"
        ? "padding-bottom: calc(5.25rem + var(--safe-bottom)); -webkit-mask-image: linear-gradient(to bottom, #000 0%, #000 calc(100% - 76px), transparent 100%); mask-image: linear-gradient(to bottom, #000 0%, #000 calc(100% - 76px), transparent 100%);"
        : "padding-bottom: calc(4.75rem + var(--safe-bottom));"}
  >
    {#if player.sidebarTab === "player"}
      <SidebarPlayerControls tallBackdropActive={hasTallBackdrop && tallCoverReady} />
    {:else if player.sidebarTab === "lyrics"}
      {#await import("./sidebar/SidebarLyricsPane.svelte") then { default: SidebarLyricsPane }}
        <SidebarLyricsPane />
      {/await}
    {:else}
      {#await import("./sidebar/SidebarQueuePane.svelte") then { default: SidebarQueuePane }}
        <SidebarQueuePane />
      {/await}
    {/if}
  </div>

  <nav
    class="flex justify-center px-4 {player.sidebarTab === 'lyrics'
      ? 'relative z-20 shrink-0 pt-2'
      : 'pointer-events-none absolute inset-x-0 bottom-0 z-20'}"
    style="padding-bottom: calc(0.875rem + var(--safe-bottom));"
    aria-label={t("a11y.player_tabs")}
  >
    <div
      class="pointer-events-auto w-full max-w-[336px] grid grid-cols-3 items-center gap-0.5 p-1 rounded-full bg-[var(--surface)]/78 backdrop-blur-md ring-1 ring-[var(--border-strong)]/45 shadow-card"
    >
      <button
        type="button"
        aria-current={player.sidebarTab === "player" ? "page" : undefined}
        class="h-8 px-1.5 rounded-full inline-flex items-center justify-center gap-1 text-[11.5px] transition-all duration-150 {player.sidebarTab === 'player'
          ? 'bg-[var(--bg-elevated)] text-[var(--text)] font-semibold shadow-sm'
          : 'font-medium text-[var(--text-muted)]/75 hover:text-[var(--text)]'}"
        onclick={() => (player.sidebarTab = "player")}
      >
        <Music size={13} class="shrink-0 {player.sidebarTab === 'player' ? 'text-[var(--accent-bright)]' : ''}" />
        <span class="truncate">{t("player.tab_player")}</span>
      </button>
      <button
        type="button"
        aria-current={player.sidebarTab === "lyrics" ? "page" : undefined}
        disabled={player.videoMode}
        class="h-8 px-1.5 rounded-full inline-flex items-center justify-center gap-1 text-[11.5px] transition-all duration-150 disabled:opacity-35 {player.sidebarTab === 'lyrics'
          ? 'bg-[var(--bg-elevated)] text-[var(--text)] font-semibold shadow-sm'
          : 'font-medium text-[var(--text-muted)]/75 hover:text-[var(--text)]'}"
        onclick={() => !player.videoMode && (player.sidebarTab = "lyrics")}
      >
        <MessageSquareQuote size={13} class="shrink-0 {player.sidebarTab === 'lyrics' ? 'text-[var(--accent-bright)]' : ''}" />
        <span class="truncate">{t("player.tab_lyrics")}</span>
      </button>
      <button
        type="button"
        aria-current={player.sidebarTab === "queue" ? "page" : undefined}
        class="h-8 px-1.5 rounded-full inline-flex items-center justify-center gap-1 text-[11.5px] transition-all duration-150 {player.sidebarTab === 'queue'
          ? 'bg-[var(--bg-elevated)] text-[var(--text)] font-semibold shadow-sm'
          : 'font-medium text-[var(--text-muted)]/75 hover:text-[var(--text)]'}"
        onclick={() => (player.sidebarTab = "queue")}
      >
        <ListMusic size={13} class="shrink-0 {player.sidebarTab === 'queue' ? 'text-[var(--accent-bright)]' : ''}" />
        <span class="truncate">{t("player.tab_queue")}</span>
      </button>
    </div>
  </nav>
</aside>
