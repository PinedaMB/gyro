<script lang="ts">
  import {
    ChevronRight,
    Disc3,
    Heart,
    Lock,
    Pause,
    Play,
    Repeat,
    Shuffle,
    SkipBack,
    SkipForward,
    Volume1,
    Volume2,
    VolumeX,
  } from "lucide-svelte";
  import { cubicOut } from "svelte/easing";
  import { fade, fly, scale } from "svelte/transition";
  import { t } from "../../lib/i18n.svelte";
  import { device } from "../../lib/stores/device.svelte";
  import { player } from "../../lib/stores/player.svelte";
  import { formatDuration } from "../../lib/types";
  import AnimatedCover from "../AnimatedCover.svelte";
  import SidebarPeekCard from "./SidebarPeekCard.svelte";

  interface Props {
    tallBackdropActive?: boolean;
    onExpandTab: (tab: "lyrics" | "queue" | "related") => void;
  }

  let { tallBackdropActive = false, onExpandTab }: Props = $props();

  let seeking = $state(false);
  let seekDraft = $state(0);
  let resolvingArtist = $state<string | null>(null);
  let volumeOpen = $state(false);
  let prevVolume = $state(1);

  const ARTIST_NOISE = new Set([
    "song",
    "canción",
    "cancion",
    "video",
    "vídeo",
    "album",
    "álbum",
    "single",
    "sencillo",
    "ep",
    "episode",
    "episodio",
    "podcast",
  ]);

  let artistNames = $derived.by(() => {
    const raw = player.currentTrack?.artist?.trim();
    if (!raw) return [];
    return raw
      .split(/\s*(?:,|•|·|&|\bfeat\.?|\bft\.?|\bfeaturing)\s+/i)
      .map((s) => s.trim())
      .filter((s) => s.length > 0 && !ARTIST_NOISE.has(s.toLowerCase()));
  });

  let volumePct = $derived(Math.round(player.volume * 100));
  let isFav = $derived(player.currentTrack ? player.isFavorite(player.currentTrack.id) : false);

  function toggleMute() {
    if (player.volume > 0.01) {
      prevVolume = player.volume;
      player.setVolume(0);
    } else {
      player.setVolume(prevVolume > 0.05 ? prevVolume : 0.8);
    }
  }

  async function goToArtist(name: string, index: number) {
    const tr = player.currentTrack;
    if (!tr || resolvingArtist) return;
    resolvingArtist = name;
    try {
      await player.openArtistByNameOrId(index === 0 ? tr.artist_id : null, name);
    } finally {
      resolvingArtist = null;
    }
  }

  let swipeX = $state(0);
  let swipeActive = false;
  let swipeStartX = 0;
  let swipeStartY = 0;
  let swipeLockedHorizontal = false;

  let lastTapAt = 0;
  let lastTapSide: "left" | "right" | null = null;
  let seekFeedback = $state<{ side: "left" | "right"; delta: number } | null>(null);
  let seekFeedbackTimer: number | null = null;

  $effect(() => () => {
    if (seekFeedbackTimer !== null) {
      window.clearTimeout(seekFeedbackTimer);
      seekFeedbackTimer = null;
    }
  });

  function triggerSeekFeedback(side: "left" | "right") {
    if (player.spinControlsLocked) return;
    const step = side === "right" ? 10 : -10;
    const target = Math.max(
      0,
      Math.min(player.durationSecs || 0, player.getExactPositionSecs() + step),
    );
    player.seek(target);
    const prevDelta = seekFeedback && seekFeedback.side === side ? seekFeedback.delta : 0;
    seekFeedback = { side, delta: prevDelta + step };
    if (seekFeedbackTimer !== null) window.clearTimeout(seekFeedbackTimer);
    seekFeedbackTimer = window.setTimeout(() => {
      seekFeedback = null;
      seekFeedbackTimer = null;
    }, 650);
  }

  function handleCoverTouchStart(e: TouchEvent) {
    if (e.touches.length !== 1 || !player.currentTrack || player.spinControlsLocked) return;
    const t0 = e.touches[0];
    swipeActive = true;
    swipeLockedHorizontal = false;
    swipeStartX = t0.clientX;
    swipeStartY = t0.clientY;
    swipeX = 0;
  }

  function handleCoverTouchMove(e: TouchEvent) {
    if (!swipeActive || e.touches.length !== 1) return;
    const t0 = e.touches[0];
    const dx = t0.clientX - swipeStartX;
    const dy = t0.clientY - swipeStartY;
    if (!swipeLockedHorizontal) {
      if (Math.abs(dx) < 12 && Math.abs(dy) < 12) return;
      if (Math.abs(dx) > Math.abs(dy) * 1.25) {
        swipeLockedHorizontal = true;
      } else {
        swipeActive = false;
        swipeX = 0;
        return;
      }
    }
    e.stopPropagation();
    swipeX = Math.max(-84, Math.min(84, dx * 0.72));
  }

  function handleCoverTouchEnd(e: TouchEvent) {
    if (!swipeActive) return;
    const dx = swipeX;
    const wasHorizontal = swipeLockedHorizontal;
    swipeActive = false;
    swipeLockedHorizontal = false;
    swipeX = 0;

    if (wasHorizontal) {
      e.stopPropagation();
      if (dx < -44) {
        void player.next();
      } else if (dx > 44) {
        void player.prev();
      }
      return;
    }

    const touch = e.changedTouches[0];
    const el = e.currentTarget as HTMLElement | null;
    if (!touch || !el) return;
    const rect = el.getBoundingClientRect();
    const side: "left" | "right" = touch.clientX < rect.left + rect.width / 2 ? "left" : "right";
    const now = performance.now();
    if (now - lastTapAt < 320 && lastTapSide === side) {
      lastTapAt = 0;
      lastTapSide = null;
      triggerSeekFeedback(side);
    } else {
      lastTapAt = now;
      lastTapSide = side;
    }
  }

  let displayPos = $derived(seeking ? seekDraft : player.positionSecs);
  let progressPct = $derived(
    player.durationSecs > 0
      ? Math.max(0, Math.min(100, (displayPos / player.durationSecs) * 100))
      : 0,
  );
  let controlsLocked = $derived(player.spinControlsLocked);
  let lockedTitle = $derived(
    t("spin.controls_locked", { host: player.spinRemoteConn.hostName || "Host" }),
  );
</script>

<div in:fade={{ duration: 160 }} class="flex-1 flex flex-col pt-2 pb-1 gap-4">
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class="relative flex-1 min-h-0 flex items-center justify-center w-full py-2"
    ontouchstart={handleCoverTouchStart}
    ontouchmove={handleCoverTouchMove}
    ontouchend={handleCoverTouchEnd}
    ontouchcancel={() => {
      swipeActive = false;
      swipeLockedHorizontal = false;
      swipeX = 0;
    }}
  >
    {#if player.videoMode && player.currentTrack}
      {#await import("../SyncedVideoPlayer.svelte") then { default: SyncedVideoPlayer }}
        <SyncedVideoPlayer class="w-full aspect-video rounded-2xl" />
      {/await}
    {:else}
      {#key player.currentTrack?.id ?? "none"}
        <div
          in:scale={{ start: 0.94, duration: 240, easing: cubicOut }}
          class="w-full flex justify-center transition-all duration-500 {tallBackdropActive
            ? 'opacity-0 scale-95 pointer-events-none'
            : 'opacity-100 scale-100'}"
          style={swipeX !== 0
            ? `transform: translateX(${swipeX}px); opacity: ${Math.max(0.55, 1 - Math.abs(swipeX) / 180)}; transition: none;`
            : "transition: transform 180ms cubic-bezier(0.22, 1, 0.36, 1), opacity 300ms ease;"}
        >
          <AnimatedCover
            class="cover-large mx-auto w-full max-w-[328px] aspect-square h-auto rounded-2xl shadow-hero transition-transform duration-300 hover:scale-[1.015]"
            src={player.trackCoverUrl(player.currentTrack, true)}
            fallbackSrc={player.currentTrack ? (player.offlineCoverUrl(player.currentTrack.id) ?? player.currentTrack.cover_url) : null}
            videoUrl={player.animatedCoverTallUrl ? null : player.animatedCoverSquareUrl}
            playing={player.isPlaying && !player.partyMode}
            alt={player.currentTrack?.title ?? ""}
            eager={true}
          />
        </div>
      {/key}
    {/if}

    {#if seekFeedback}
      <div
        transition:fade={{ duration: 120 }}
        class="pointer-events-none absolute top-1/2 -translate-y-1/2 px-3.5 py-2 rounded-full bg-black/75 text-white text-[13px] font-extrabold numeric shadow-lg border border-white/15 {seekFeedback.side === 'left' ? 'left-4' : 'right-4'}"
      >
        {seekFeedback.delta > 0 ? `+${seekFeedback.delta}s` : `${seekFeedback.delta}s`}
      </div>
    {/if}
  </div>

  <div class="w-full flex flex-col gap-3.5">
    <div class="w-full flex items-start justify-between gap-2.5">
      <div class="min-w-0 flex-1 flex flex-col gap-0.5 text-left">
        <h2 class="font-display text-[20px] font-bold leading-tight tracking-[-0.02em] truncate">
          {player.currentTrack?.title ?? t("player.nothing_playing")}
        </h2>

        {#if artistNames.length > 0}
          {#if player.isOffline}
            <p class="text-[13.5px] font-medium text-[var(--text-muted)] truncate">
              {artistNames.join(", ")}
            </p>
          {:else}
            <div class="flex flex-wrap items-center gap-x-1 gap-y-0.5">
              {#each artistNames as name, i (`${name}:${i}`)}
                <button
                  type="button"
                  disabled={resolvingArtist !== null}
                  class="text-[13.5px] font-medium text-[var(--text-muted)] hover:text-[var(--accent-bright)] hover:underline truncate max-w-full transition-colors"
                  title={t("ctx.go_artist")}
                  onclick={() => void goToArtist(name, i)}
                >
                  {name}
                </button>{#if i < artistNames.length - 1}<span class="text-[12px] text-[var(--text-muted)]/50 select-none" aria-hidden="true">·</span>{/if}
              {/each}
            </div>
          {/if}
        {:else}
          <p class="text-[13.5px] font-medium text-[var(--text-muted)] truncate">
            {t("player.select_song")}
          </p>
        {/if}

        {#if player.currentTrack?.album}
          {#if player.currentTrack.album_id && !player.isOffline}
            <button
              type="button"
              class="inline-flex items-center gap-1 max-w-full text-[11.5px] font-medium text-[var(--text-muted)]/80 hover:text-[var(--text)] transition-colors mt-0.5"
              title={t("player.album_prefix", { album: player.currentTrack.album })}
              onclick={() => {
                const tr = player.currentTrack;
                if (!tr?.album_id || !tr.album) return;
                player.openAlbum(tr.album_id, tr.album, tr.cover_large_url ?? tr.cover_url);
              }}
            >
              <Disc3 size={11} class="shrink-0 opacity-75" />
              <span class="truncate">{player.currentTrack.album}</span>
              <ChevronRight size={11} class="shrink-0 opacity-60" />
            </button>
          {:else}
            <span class="inline-flex items-center gap-1 max-w-full text-[11.5px] font-medium text-[var(--text-muted)]/80 mt-0.5">
              <Disc3 size={11} class="shrink-0 opacity-75" />
              <span class="truncate">{player.currentTrack.album}</span>
            </span>
          {/if}
        {/if}
      </div>

      <div class="relative flex items-center gap-1 shrink-0 pt-0.5">
        {#if !device.isAndroid}
          <button
            type="button"
            class="icon-btn w-9 h-9 {volumeOpen || player.volume === 0
              ? 'active'
              : 'text-[var(--text-muted)] hover:text-[var(--text)]'}"
            title="{t('player.volume')} ({volumePct}%)"
            aria-label={`${t("player.volume")} (${volumePct}%)`}
            aria-expanded={volumeOpen}
            onclick={() => (volumeOpen = !volumeOpen)}
          >
            {#if player.volume === 0}
              <VolumeX size={18} />
            {:else if player.volume < 0.5}
              <Volume1 size={18} />
            {:else}
              <Volume2 size={18} />
            {/if}
          </button>
        {/if}

        <button
          type="button"
          class="icon-btn w-9 h-9 transition-transform active:scale-90 {isFav
            ? 'text-[var(--coral)]'
            : 'text-[var(--text-muted)] hover:text-[var(--text)]'}"
          disabled={!player.currentTrack}
          title={isFav ? t("player.favorite_remove") : t("player.favorite_add")}
          aria-label={isFav ? t("player.favorite_remove") : t("player.favorite_add")}
          aria-pressed={isFav}
          onclick={() => player.currentTrack && player.toggleFavorite(player.currentTrack)}
        >
          <Heart size={19} fill={isFav ? "currentColor" : "none"} />
        </button>

        {#if volumeOpen}
          <button
            type="button"
            aria-label={t("common.close")}
            class="fixed inset-0 z-20 cursor-default bg-transparent"
            onclick={() => (volumeOpen = false)}
          ></button>
          <div
            transition:fly={{ y: 6, duration: 150, easing: cubicOut }}
            class="absolute bottom-11 right-0 w-[236px] max-w-[calc(100vw-24px)] p-3.5 rounded-2xl bg-[var(--bg-elevated)] border border-[var(--border-strong)] shadow-popover z-[var(--z-popover)] space-y-2.5"
          >
            <div class="flex items-center justify-between text-[12px]">
              <span class="font-semibold text-[var(--text-muted)]">{t("player.volume")}</span>
              <span class="font-mono font-semibold text-[var(--accent-bright)] numeric">{volumePct}%</span>
            </div>
            <div class="flex items-center gap-3">
              <button
                type="button"
                class="icon-btn w-8 h-8 shrink-0 bg-[var(--surface)] hover:bg-[var(--surface-hover)] {player.volume === 0
                  ? 'text-[var(--coral)]'
                  : 'text-[var(--text)]'}"
                onclick={toggleMute}
                title={player.volume === 0 ? t("player.unmute") : t("player.mute")}
                aria-label={player.volume === 0 ? t("player.unmute") : t("player.mute")}
                aria-pressed={player.volume === 0}
              >
                {#if player.volume === 0}
                  <VolumeX size={16} />
                {:else if player.volume < 0.5}
                  <Volume1 size={16} />
                {:else}
                  <Volume2 size={16} />
                {/if}
              </button>
              <input
                class="sidebar-seek flex-1 min-w-0"
                type="range"
                min="0"
                max="1"
                step="0.01"
                value={player.volume}
                aria-label={t("player.volume")}
                style="background: linear-gradient(to right, var(--accent-bright) {volumePct}%, var(--control-track) {volumePct}%);"
                oninput={(e) => player.setVolume(Number((e.currentTarget as HTMLInputElement).value))}
              />
            </div>
          </div>
        {/if}
      </div>
    </div>

    <div class="w-full space-y-2">
      <input
        class="sidebar-seek w-full"
        class:spin-seek-locked={controlsLocked}
        type="range"
        min="0"
        max={Math.max(1, player.durationSecs)}
        step="0.5"
        value={displayPos}
        disabled={!player.currentTrack || controlsLocked}
        title={controlsLocked ? lockedTitle : undefined}
        aria-label={t("a11y.seek")}
        style="background: linear-gradient(to right, var(--accent-bright) {progressPct}%, var(--control-track) {progressPct}%);"
        onpointerdown={() => {
          if (controlsLocked) return;
          seeking = true;
          seekDraft = player.positionSecs;
        }}
        oninput={(e) => {
          if (controlsLocked) return;
          seekDraft = Number((e.currentTarget as HTMLInputElement).value);
        }}
        onchange={(e) => {
          if (controlsLocked) {
            seeking = false;
            return;
          }
          const target = Number((e.currentTarget as HTMLInputElement).value);
          seeking = false;
          player.seek(target);
        }}
      />
      <div class="flex items-center justify-between font-mono text-[12px] text-[var(--text-muted)] tabular-nums">
        <span>{formatDuration(displayPos)}</span>
        <span class="font-sans px-3 py-0.5 rounded-full text-2xs font-semibold bg-[var(--gold-soft)] text-[var(--gold)]">
          {player.qualityLabel}
        </span>
        <span>{formatDuration(player.durationSecs)}</span>
      </div>
    </div>

    {#if controlsLocked}
      <div class="self-center inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-[var(--surface)] text-[11.5px] font-semibold text-[var(--text-muted)]">
        <Lock size={12} class="shrink-0" />
        <span>{lockedTitle}</span>
      </div>
    {/if}

    <div class="w-full max-w-[280px] mx-auto flex items-center justify-between pt-0.5 pb-1">
      <button
        type="button"
        disabled={player.isSpinGuest}
        class="icon-btn relative {player.isSpinGuest
          ? 'opacity-35 cursor-not-allowed'
          : player.shuffle
            ? 'active'
            : 'text-[var(--text-muted)] hover:text-[var(--text)]'}"
        title={player.isSpinGuest ? t("toast.spin_guest_only_queue") : t("player.shuffle")}
        aria-label={player.isSpinGuest ? t("toast.spin_guest_only_queue") : t("player.shuffle")}
        aria-pressed={player.shuffle && !player.isSpinGuest}
        onclick={() => player.toggleShuffle()}
      >
        <Shuffle size={17} />
        {#if player.shuffle && !player.isSpinGuest}
          <span class="w-1 h-1 rounded-full bg-[var(--accent-bright)] absolute bottom-0.5"></span>
        {/if}
      </button>

      <button
        type="button"
        class="icon-btn w-9 h-9 {controlsLocked ? 'opacity-40 cursor-not-allowed' : ''}"
        disabled={controlsLocked}
        title={controlsLocked ? lockedTitle : t("player.previous")}
        aria-label={controlsLocked ? lockedTitle : t("player.previous")}
        onclick={() => void player.prev()}
      >
        <SkipBack size={21} fill="currentColor" />
      </button>

      <button
        type="button"
        class="play-circle w-14 h-14 {controlsLocked ? 'opacity-45 cursor-not-allowed' : ''}"
        disabled={!player.currentTrack || controlsLocked}
        aria-busy={player.isLoadingAudio || player.spinPendingAction === "play_pause"}
        title={controlsLocked ? lockedTitle : t("player.play_pause")}
        aria-label={controlsLocked ? lockedTitle : t("player.play_pause")}
        aria-pressed={player.isPlaying}
        onclick={() => void player.togglePlay()}
      >
        {#if player.isLoadingAudio || player.spinPendingAction === "play_pause"}
          <span class="w-5 h-5 rounded-full border-2 border-current/35 border-t-current animate-spin"></span>
        {:else if player.isPlaying}
          <Pause size={24} fill="currentColor" />
        {:else}
          <Play size={24} fill="currentColor" class="translate-x-[2px]" />
        {/if}
      </button>

      <button
        type="button"
        class="icon-btn w-9 h-9 {controlsLocked ? 'opacity-40 cursor-not-allowed' : ''}"
        disabled={!player.currentTrack || controlsLocked}
        title={controlsLocked ? lockedTitle : t("player.next")}
        aria-label={controlsLocked ? lockedTitle : t("player.next")}
        onclick={() => void player.next()}
      >
        <SkipForward size={21} fill="currentColor" />
      </button>

      <button
        type="button"
        disabled={player.isSpinGuest}
        class="icon-btn relative {player.isSpinGuest
          ? 'opacity-35 cursor-not-allowed'
          : player.repeat
            ? 'active'
            : 'text-[var(--text-muted)] hover:text-[var(--text)]'}"
        title={player.isSpinGuest ? t("toast.spin_guest_only_queue") : t("player.repeat")}
        aria-label={player.isSpinGuest ? t("toast.spin_guest_only_queue") : t("player.repeat")}
        aria-pressed={player.repeat && !player.isSpinGuest}
        onclick={() => player.toggleRepeat()}
      >
        <Repeat size={17} />
        {#if player.repeat && !player.isSpinGuest}
          <span class="w-1 h-1 rounded-full bg-[var(--accent-bright)] absolute bottom-0.5"></span>
        {/if}
      </button>
    </div>

    <SidebarPeekCard onExpand={onExpandTab} />
  </div>
</div>
