<script lang="ts">
  import {
    ChevronUp,
    Heart,
    ListMusic,
    PartyPopper,
    Pause,
    Play,
    Repeat,
    Shuffle,
    SkipBack,
    SkipForward,
  } from "lucide-svelte";
  import { cubicOut } from "svelte/easing";
  import type { TransitionConfig } from "svelte/transition";
  import { t } from "../lib/i18n.svelte";
  import { contextMenu } from "../lib/stores/contextMenu.svelte";
  import { player } from "../lib/stores/player.svelte";
  import { formatDuration } from "../lib/types";
  import CoverImage from "./CoverImage.svelte";

  let progressRatio = $derived(
    player.durationSecs > 0
      ? Math.max(0, Math.min(1, player.positionSecs / player.durationSecs))
      : 0,
  );
  let controlsLocked = $derived(player.spinControlsLocked);
  let lockedTitle = $derived(
    t("spin.controls_locked", { host: player.spinRemoteConn.hostName || "Host" }),
  );

  function miniDock(node: Element): TransitionConfig {
    const reduced =
      typeof window !== "undefined" &&
      window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    if (reduced) return { duration: 0 };
    const height = (node as HTMLElement).offsetHeight || 72;
    return {
      duration: 220,
      easing: cubicOut,
      css: (t) =>
        `max-height: ${(t * height).toFixed(1)}px; opacity: ${t.toFixed(3)}; transform: translateY(${((1 - t) * 10).toFixed(1)}px);`,
    };
  }

  function handleProgressClick(e: MouseEvent) {
    if (controlsLocked || player.durationSecs <= 0) return;
    const bar = e.currentTarget as HTMLElement;
    const rect = bar.getBoundingClientRect();
    const ratio = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
    void player.seek(ratio * player.durationSecs);
  }
</script>

{#if !player.sidebarOpen && player.currentTrack}
  {@const track = player.currentTrack}
  {@const favorited = player.isFavorite(track.id)}

  <div
    transition:miniDock
    role="region"
    aria-label={t("player.tab_player")}
    oncontextmenu={(e) => contextMenu.openTrackMenu(e, track)}
    class="relative z-30 shrink-0 w-full overflow-hidden bg-[var(--bg-elevated)] md:bg-[var(--bg-sidebar)]/95 md:backdrop-blur-md border-t border-[var(--border)] md:border-[var(--border-hairline)]"
    style="background-image: linear-gradient(95deg, rgba(var(--ambient-rgb), var(--ambient-mini-a)) 0%, rgba(var(--ambient-rgb), var(--ambient-mini-b)) 42%, transparent 100%);"
  >
    <!-- Mobile thin top progress bar -->
    <div
      class="md:hidden pointer-events-none absolute left-0 right-0 top-0 h-[2.5px] bg-[var(--control-track)] overflow-hidden"
      aria-hidden="true"
    >
      {#if player.isLoadingAudio}
        <div class="h-full w-1/3 bg-[var(--accent-bright)] rounded-full animate-pulse opacity-85"></div>
      {:else}
        <div
          class="h-full w-full bg-[var(--accent-bright)] origin-left transition-transform duration-200 ease-linear"
          style="transform: scaleX({progressRatio});"
        ></div>
      {/if}
    </div>

    <!-- Mobile layout (< md): unchanged compact bar -->
    <div class="flex md:hidden items-center gap-2 sm:gap-3 px-3 sm:px-3.5 py-2.5">
      <button
        type="button"
        class="group flex-1 min-w-0 flex items-center gap-3 text-left rounded-xl -my-1 py-1 pr-1 hover:bg-[var(--surface)] transition-colors"
        onclick={() => player.openPlayerSheet()}
      >
        <div class="relative shrink-0">
          <CoverImage
            class="track-cover !w-[42px] !h-[42px] !rounded-[9px] shadow-sm"
            src={player.trackCoverUrl(track, false)}
            fallbackSrc={player.offlineCoverUrl(track.id)}
            alt=""
            eager={true}
          />
          <span
            class="absolute inset-0 rounded-[9px] bg-black/45 opacity-0 group-hover:opacity-100 transition-opacity flex items-center justify-center text-white"
            aria-hidden="true"
          >
            <ChevronUp size={16} />
          </span>
        </div>

        <div class="min-w-0 flex-1">
          <div class="text-[13.5px] font-bold truncate leading-tight">
            {track.title}
          </div>
          <div class="text-[12px] text-[var(--text-muted)] truncate mt-0.5">
            {track.artist}
          </div>
        </div>
      </button>

      <div class="flex items-center gap-1 shrink-0">
        <button
          type="button"
          class="icon-btn !w-9 !h-9"
          class:fav-active={favorited}
          title={favorited ? t("player.favorite_remove") : t("player.favorite_add")}
          aria-label={favorited ? t("player.favorite_remove") : t("player.favorite_add")}
          aria-pressed={favorited}
          onclick={() => player.toggleFavorite(track)}
        >
          <Heart size={17} fill={favorited ? "currentColor" : "none"} />
        </button>

        <button
          type="button"
          class="icon-btn !w-9 !h-9 hidden sm:inline-flex {controlsLocked ? 'opacity-40 cursor-not-allowed' : ''}"
          disabled={controlsLocked}
          title={controlsLocked ? lockedTitle : t("player.previous")}
          aria-label={controlsLocked ? lockedTitle : t("player.previous")}
          onclick={() => void player.prev()}
        >
          <SkipBack size={17} fill="currentColor" class={player.spinPendingAction === "prev" ? "animate-pulse" : ""} />
        </button>

        <button
          type="button"
          class="play-circle !w-10 !h-10 {controlsLocked ? 'opacity-45 cursor-not-allowed' : ''}"
          disabled={player.isLoadingAudio || controlsLocked}
          aria-busy={player.isLoadingAudio || player.spinPendingAction === "play_pause"}
          title={controlsLocked ? lockedTitle : t("player.play_pause")}
          aria-label={controlsLocked ? lockedTitle : t("player.play_pause")}
          onclick={() => void player.togglePlay()}
        >
          {#if player.isLoadingAudio || player.spinPendingAction === "play_pause"}
            <span class="w-4 h-4 rounded-full border-2 border-current/35 border-t-current animate-spin"></span>
          {:else if player.isPlaying}
            <Pause size={17} fill="currentColor" />
          {:else}
            <Play size={17} fill="currentColor" class="translate-x-[1px]" />
          {/if}
        </button>

        <button
          type="button"
          class="icon-btn !w-9 !h-9 {controlsLocked ? 'opacity-40 cursor-not-allowed' : ''}"
          disabled={controlsLocked}
          title={controlsLocked ? lockedTitle : t("player.next")}
          aria-label={controlsLocked ? lockedTitle : t("player.next")}
          onclick={() => void player.next()}
        >
          <SkipForward size={17} fill="currentColor" class={player.spinPendingAction === "next" ? "animate-pulse" : ""} />
        </button>
      </div>
    </div>

    <!-- Desktop layout (md+): Pulse-inspired docked 3-zone editorial playback bar -->
    <div class="hidden md:grid grid-cols-[minmax(0,1fr)_minmax(280px,1.45fr)_minmax(0,1fr)] items-center gap-4 px-5 py-2.5">
      <!-- Left: Now Playing Track + Favorite -->
      <div class="flex items-center gap-3 min-w-0">
        <button
          type="button"
          class="group flex items-center gap-3 min-w-0 text-left rounded-xl py-0.5 pr-2 hover:bg-[var(--surface)] transition-colors"
          onclick={() => player.openPlayerSheet()}
        >
          <div class="relative shrink-0">
            <CoverImage
              class="track-cover !w-12 !h-12 !rounded-lg shadow-sm"
              src={player.trackCoverUrl(track, false)}
              fallbackSrc={player.offlineCoverUrl(track.id)}
              alt=""
              eager={true}
            />
            <span
              class="absolute inset-0 rounded-lg bg-black/45 opacity-0 group-hover:opacity-100 transition-opacity flex items-center justify-center text-white"
              aria-hidden="true"
            >
              <ChevronUp size={16} />
            </span>
          </div>

          <div class="min-w-0">
            <div class="text-[14px] font-semibold truncate leading-snug text-[var(--text)]">
              {track.title}
            </div>
            <div class="text-[12.5px] text-[var(--text-muted)] truncate">
              {track.artist}
            </div>
          </div>
        </button>

        <button
          type="button"
          class="icon-btn !w-8 !h-8 shrink-0"
          class:fav-active={favorited}
          title={favorited ? t("player.favorite_remove") : t("player.favorite_add")}
          aria-label={favorited ? t("player.favorite_remove") : t("player.favorite_add")}
          aria-pressed={favorited}
          onclick={() => player.toggleFavorite(track)}
        >
          <Heart size={16} fill={favorited ? "currentColor" : "none"} />
        </button>
      </div>

      <!-- Center: Transport Controls + Scrubbable Progress -->
      <div class="flex flex-col items-center gap-1.5 min-w-0">
        <div class="flex items-center gap-3">
          <button
            type="button"
            class="icon-btn !w-8 !h-8 {player.shuffle ? '!text-[var(--accent-bright)]' : ''} {controlsLocked ? 'opacity-40 cursor-not-allowed' : ''}"
            disabled={controlsLocked}
            aria-pressed={player.shuffle}
            title={t("player.shuffle")}
            aria-label={t("player.shuffle")}
            onclick={() => player.toggleShuffle()}
          >
            <Shuffle size={15} />
          </button>

          <button
            type="button"
            class="icon-btn !w-8 !h-8 {controlsLocked ? 'opacity-40 cursor-not-allowed' : ''}"
            disabled={controlsLocked}
            title={controlsLocked ? lockedTitle : t("player.previous")}
            aria-label={controlsLocked ? lockedTitle : t("player.previous")}
            onclick={() => void player.prev()}
          >
            <SkipBack size={17} fill="currentColor" class={player.spinPendingAction === "prev" ? "animate-pulse" : ""} />
          </button>

          <button
            type="button"
            class="w-10 h-10 rounded-full inline-flex items-center justify-center bg-[var(--text)] text-[var(--bg)] hover:scale-105 active:scale-95 transition-transform {controlsLocked ? 'opacity-45 cursor-not-allowed' : ''}"
            disabled={player.isLoadingAudio || controlsLocked}
            aria-busy={player.isLoadingAudio || player.spinPendingAction === "play_pause"}
            title={controlsLocked ? lockedTitle : t("player.play_pause")}
            aria-label={controlsLocked ? lockedTitle : t("player.play_pause")}
            onclick={() => void player.togglePlay()}
          >
            {#if player.isLoadingAudio || player.spinPendingAction === "play_pause"}
              <span class="w-4 h-4 rounded-full border-2 border-current/35 border-t-current animate-spin"></span>
            {:else if player.isPlaying}
              <Pause size={17} fill="currentColor" />
            {:else}
              <Play size={17} fill="currentColor" class="translate-x-[1px]" />
            {/if}
          </button>

          <button
            type="button"
            class="icon-btn !w-8 !h-8 {controlsLocked ? 'opacity-40 cursor-not-allowed' : ''}"
            disabled={controlsLocked}
            title={controlsLocked ? lockedTitle : t("player.next")}
            aria-label={controlsLocked ? lockedTitle : t("player.next")}
            onclick={() => void player.next()}
          >
            <SkipForward size={17} fill="currentColor" class={player.spinPendingAction === "next" ? "animate-pulse" : ""} />
          </button>

          <button
            type="button"
            class="icon-btn !w-8 !h-8 {player.repeat ? '!text-[var(--accent-bright)]' : ''} {controlsLocked ? 'opacity-40 cursor-not-allowed' : ''}"
            disabled={controlsLocked}
            aria-pressed={player.repeat}
            title={t("player.repeat")}
            aria-label={t("player.repeat")}
            onclick={() => player.toggleRepeat()}
          >
            <Repeat size={15} />
          </button>
        </div>

        <div class="w-full max-w-md flex items-center gap-2.5">
          <span class="font-mono text-[11.5px] text-[var(--text-muted)] tabular-nums min-w-[34px] text-right">
            {formatDuration(player.positionSecs)}
          </span>
          <button
            type="button"
            class="group relative flex-1 h-3 flex items-center cursor-pointer {controlsLocked ? 'pointer-events-none opacity-60' : ''}"
            aria-label={t("player.tab_player")}
            onclick={handleProgressClick}
          >
            <span class="w-full h-1 rounded-full bg-[var(--control-track)] overflow-hidden block">
              {#if player.isLoadingAudio}
                <span class="block h-full w-1/3 rounded-full bg-[var(--accent-bright)] animate-pulse"></span>
              {:else}
                <span
                  class="block h-full w-full rounded-full bg-[var(--accent-bright)] origin-left transition-transform duration-200 ease-linear"
                  style="transform: scaleX({progressRatio});"
                ></span>
              {/if}
            </span>
          </button>
          <span class="font-mono text-[11.5px] text-[var(--text-muted)] tabular-nums min-w-[34px]">
            {formatDuration(player.durationSecs)}
          </span>
        </div>
      </div>

      <!-- Right: Party Mode + Open Queue / Full Player Sidebar -->
      <div class="flex items-center justify-end gap-2 min-w-0">
        <button
          type="button"
          class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full text-[12px] font-semibold bg-[var(--surface)] hover:bg-[var(--surface-hover)] text-[var(--text)] transition-colors active:scale-95"
          title={t("header.party_mode")}
          onclick={() => player.openPartyMode()}
        >
          <PartyPopper size={14} class="text-[var(--accent-bright)]" aria-hidden="true" />
          <span class="hidden lg:inline">{t("party.badge")}</span>
        </button>

        <button
          type="button"
          class="icon-btn !w-9 !h-9"
          title={t("player.tab_queue")}
          aria-label={t("player.tab_queue")}
          onclick={() => player.openPlayerSheet()}
        >
          <ListMusic size={17} />
        </button>
      </div>
    </div>
  </div>
{/if}
