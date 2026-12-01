<script lang="ts">
  import {
    AlignLeft,
    Heart,
    LocateFixed,
    Music,
    PartyPopper,
    Pause,
    Play,
    Repeat,
    Shuffle,
    SkipBack,
    SkipForward,
    Sparkles,
    X,
  } from "lucide-svelte";
  import { cubicOut } from "svelte/easing";
  import { scale } from "svelte/transition";
  import { t } from "../lib/i18n.svelte";
  import {
    RICHSYNC_LEAD_SECS,
    computeFeatheredSweepGradient,
    computeLetterFrame,
    getWordPhase,
    groupKaraokeWords,
    hasJoiningScript,
    letterInlineStyle,
  } from "../lib/karaokeAnim";
  import {
    computeLyricOpacity,
    isWaitingForFirstLyric,
    parsePlainStanzas,
    smoothScrollToLyric,
  } from "../lib/lyricsFormat";
  import { device } from "../lib/stores/device.svelte";
  import { player } from "../lib/stores/player.svelte";
  import { formatDuration } from "../lib/types";
  import AnimatedCover from "./AnimatedCover.svelte";
  import CoverImage from "./CoverImage.svelte";
  import LyricsOptionsMenu from "./sidebar/LyricsOptionsMenu.svelte";
  import SyncedVideoPlayer from "./SyncedVideoPlayer.svelte";

  let scrollEl = $state<HTMLDivElement | null>(null);
  let lineRefs = $state<Record<number, HTMLButtonElement>>({});
  let autoScrollPaused = $state(false);
  let lastTrackId = $state<string | null>(null);
  let liveKaraokePos = $state(0);
  let cancelScrollAnim: (() => void) | null = null;
  let readingMarkerIdx = $state<number | null>(null);
  let backdropActivated = $state(player.partyAnimatedBackdrop);
  let backdropVideoUrl = $derived(player.animatedCoverTallUrl ?? player.animatedCoverSquareUrl);

  $effect(() => {
    if (player.partyAnimatedBackdrop) {
      backdropActivated = true;
    }
  });

  let isFav = $derived(player.currentTrack ? player.isFavorite(player.currentTrack.id) : false);
  let progressPct = $derived(
    player.durationSecs > 0
      ? Math.max(0, Math.min(100, (player.positionSecs / player.durationSecs) * 100))
      : 0,
  );

  $effect(() => {
    const tid = player.currentTrack?.id ?? null;
    if (tid !== lastTrackId) {
      lastTrackId = tid;
      autoScrollPaused = false;
      readingMarkerIdx = null;
    }
  });

  $effect(() => {
    const idx = player.activeLyricIndex;
    if (idx != null && player.partyMode && !autoScrollPaused) {
      cancelScrollAnim?.();
      cancelScrollAnim = smoothScrollToLyric(scrollEl, lineRefs[idx] ?? null, 0.42, 560);
      return () => {
        cancelScrollAnim?.();
        cancelScrollAnim = null;
      };
    }
  });

  function markUserScroll() {
    cancelScrollAnim?.();
    cancelScrollAnim = null;
    autoScrollPaused = true;
  }

  function resumeSync() {
    autoScrollPaused = false;
    const idx = player.activeLyricIndex;
    if (idx != null) {
      cancelScrollAnim?.();
      cancelScrollAnim = smoothScrollToLyric(scrollEl, lineRefs[idx] ?? null, 0.42, 480);
    }
  }

  let waitingForFirstLyric = $derived(
    isWaitingForFirstLyric(
      player.lyrics,
      player.activeLyricIndex,
      player.positionSecs + player.currentLyricsOffset,
    ),
  );

  let offsetLabel = $derived(
    player.currentLyricsOffset === 0
      ? "0.0s"
      : `${player.currentLyricsOffset > 0 ? "+" : ""}${player.currentLyricsOffset.toFixed(1)}s`,
  );

  let hasWordLyrics = $derived(
    player.lyrics.type === "Synced" &&
      player.lyrics.lines.some((l) => (l.words?.length ?? 0) > 0),
  );

  let hasRomanization = $derived(
    player.lyrics.type === "Synced" && player.lyrics.lines.some((l) => Boolean(l.romanized)),
  );

  let reducedMotion = $state(false);
  let docHidden = $state(typeof document !== "undefined" ? document.hidden : false);

  $effect(() => {
    if (typeof document === "undefined") return;
    const onVisibility = () => {
      docHidden = document.hidden;
    };
    document.addEventListener("visibilitychange", onVisibility);
    return () => document.removeEventListener("visibilitychange", onVisibility);
  });

  $effect(() => {
    if (typeof window === "undefined" || typeof window.matchMedia !== "function") return;
    const mq = window.matchMedia("(prefers-reduced-motion: reduce)");
    reducedMotion = mq.matches;
    const onChange = (e: MediaQueryListEvent) => {
      reducedMotion = e.matches;
    };
    mq.addEventListener("change", onChange);
    return () => mq.removeEventListener("change", onChange);
  });

  $effect(() => {
    liveKaraokePos = player.positionSecs + player.currentLyricsOffset + RICHSYNC_LEAD_SECS;
    if (!hasWordLyrics || !player.isPlaying || !player.partyMode || docHidden) return;
    let rafId = 0;
    const tick = () => {
      liveKaraokePos =
        player.getExactPositionSecs() + player.currentLyricsOffset + RICHSYNC_LEAD_SECS;
      rafId = requestAnimationFrame(tick);
    };
    rafId = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(rafId);
  });

  let plainStanzas = $derived(
    player.lyrics.type === "Plain" ? parsePlainStanzas(player.lyrics.text).stanzas : [],
  );

  function lineOpacity(idx: number): number {
    return computeLyricOpacity(idx, player.activeLyricIndex);
  }

  function handleProgressClick(e: MouseEvent) {
    if (!player.currentTrack || player.durationSecs <= 0) return;
    const rect = (e.currentTarget as HTMLDivElement).getBoundingClientRect();
    const ratio = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
    player.seek(ratio * player.durationSecs);
  }
</script>

<div
  class="fixed inset-0 z-50 flex flex-col bg-[var(--bg)] text-[var(--text)] select-none overflow-hidden"
  style="background-image: radial-gradient(ellipse at 26% 36%, rgba(var(--ambient-rgb), var(--ambient-party-a)) 0%, rgba(var(--ambient-rgb), var(--ambient-party-b)) 42%, transparent 74%);"
>
  {#if !player.videoMode && backdropActivated && backdropVideoUrl}
    <div
      class="pointer-events-none absolute inset-0 z-0 overflow-hidden transition-opacity duration-300 {player.partyAnimatedBackdrop
        ? 'opacity-100'
        : 'opacity-0'}"
    >
      <AnimatedCover
        showStaticFallback={false}
        videoUrl={backdropVideoUrl}
        playing={player.isPlaying && player.partyAnimatedBackdrop}
        maxRenderPx={device.isMobile ? undefined : 480}
        class="w-full h-full opacity-35 scale-105"
      />
      <div
        class="absolute inset-0"
        style="background: radial-gradient(ellipse at 30% 35%, transparent 0%, rgba(0, 0, 0, 0.55) 62%, var(--bg) 100%), linear-gradient(180deg, rgba(0, 0, 0, 0.35) 0%, rgba(0, 0, 0, 0.2) 45%, var(--bg) 100%);"
      ></div>
    </div>
  {/if}

  <!-- Desktop top bar -->
  <header
    class="relative z-10 hidden lg:flex shrink-0 items-center justify-between gap-2 px-7 py-5"
  >
    <div class="flex items-center gap-3 min-w-0">
      <span
        class="inline-flex items-center gap-1.5 px-3.5 py-1.5 rounded-full text-[12px] font-bold tracking-wide bg-[var(--accent-soft)] text-[var(--accent-bright)] border border-[var(--accent-border)]/50 shrink-0"
      >
        <PartyPopper size={14} />
        {t("party.badge")}
      </span>
      <span class="text-[13.5px] font-medium text-[var(--text-muted)] truncate">
        {player.sourceName === "Not playing" ? t("player.not_playing") : player.sourceName}
      </span>
    </div>

    <div class="flex items-center gap-2 shrink-0">
      {#if !player.videoMode && player.animatedCoversEnabled}
        <button
          type="button"
          aria-pressed={player.partyAnimatedBackdrop}
          title={player.partyAnimatedBackdrop ? t("party.animated_bg_on") : t("party.animated_bg_off")}
          class="inline-flex items-center gap-1.5 px-3.5 py-1.5 rounded-full text-[12.5px] font-semibold border transition-colors shrink-0 {player.partyAnimatedBackdrop
            ? 'bg-[var(--accent-soft)] text-[var(--accent-bright)] border-[var(--accent-border)]/55'
            : 'bg-[var(--surface)] hover:bg-[var(--surface-hover)] text-[var(--text-muted)] border-[var(--border)]'}"
          onclick={() => player.setPartyAnimatedBackdrop(!player.partyAnimatedBackdrop)}
        >
          <Sparkles size={14} class="shrink-0" />
          <span>{t("party.animated_bg")}</span>
        </button>
      {/if}

      <button
        type="button"
        class="inline-flex items-center gap-1.5 px-4 py-1.5 rounded-full text-[13px] font-semibold bg-[var(--surface)] hover:bg-[var(--surface-hover)] border border-[var(--border)] transition-colors shrink-0"
        onclick={() => player.closePartyMode()}
      >
        <X size={15} />
        {t("party.exit")}
      </button>
    </div>
  </header>

  <!-- Mobile unified compact header (track info + icon actions in a single uncluttered row) -->
  <header
    class="relative z-30 flex lg:hidden shrink-0 items-center justify-between gap-2.5 px-4 pt-[calc(0.75rem+var(--safe-top))] pb-2"
  >
    {#if player.currentTrack}
      <div class="flex items-center gap-2.5 min-w-0 flex-1">
        <CoverImage
          class="track-cover !w-10 !h-10 !rounded-[9px] shrink-0 shadow-md"
          src={player.currentTrack.cover_url}
          fallbackSrc={player.currentTrack.cover_large_url}
          alt={player.currentTrack.title}
          eager={true}
        />
        <div class="min-w-0 flex-1">
          <h1 class="text-[15px] font-extrabold tracking-tight truncate leading-snug">
            {player.currentTrack.title}
          </h1>
          <p class="text-[12.5px] font-medium text-[var(--text-muted)] truncate leading-tight">
            {player.currentTrack.artist}
          </p>
        </div>
      </div>
    {:else}
      <span
        class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full text-[11.5px] font-bold tracking-wide bg-[var(--accent-soft)] text-[var(--accent-bright)] border border-[var(--accent-border)]/50 shrink-0"
      >
        <PartyPopper size={13} />
        {t("party.badge")}
      </span>
    {/if}

    <div class="flex items-center gap-1.5 shrink-0">
      {#if player.currentTrack}
        <button
          type="button"
          class="w-8 h-8 rounded-full inline-flex items-center justify-center transition-transform active:scale-90 {isFav
            ? 'text-[var(--coral)]'
            : 'text-[var(--text-muted)] hover:text-[var(--text)]'}"
          title={isFav ? t("player.favorite_remove") : t("player.favorite_add")}
          aria-label={isFav ? t("player.favorite_remove") : t("player.favorite_add")}
          onclick={() => player.currentTrack && player.toggleFavorite(player.currentTrack)}
        >
          <Heart size={18} fill={isFav ? "currentColor" : "none"} />
        </button>
      {/if}

      {#if !player.videoMode && player.animatedCoversEnabled}
        <button
          type="button"
          aria-pressed={player.partyAnimatedBackdrop}
          title={player.partyAnimatedBackdrop ? t("party.animated_bg_on") : t("party.animated_bg_off")}
          aria-label={t("party.animated_bg")}
          class="w-8 h-8 rounded-full inline-flex items-center justify-center border transition-colors active:scale-95 shrink-0 {player.partyAnimatedBackdrop
            ? 'bg-[var(--accent-soft)] text-[var(--accent-bright)] border-[var(--accent-border)]/55'
            : 'bg-[var(--surface)] text-[var(--text-muted)] border-[var(--border)]'}"
          onclick={() => player.setPartyAnimatedBackdrop(!player.partyAnimatedBackdrop)}
        >
          <Sparkles size={14} />
        </button>
      {/if}

      <LyricsOptionsMenu
        hasLyrics={player.lyrics.type === "Synced" || player.lyrics.type === "Plain"}
        {hasRomanization}
        showSidebarActions={false}
        compact={true}
      />

      <button
        type="button"
        class="w-8 h-8 rounded-full inline-flex items-center justify-center bg-[var(--surface)] hover:bg-[var(--surface-hover)] border border-[var(--border)] text-[var(--text)] transition-colors active:scale-95 shrink-0"
        title={t("party.exit")}
        aria-label={t("party.exit")}
        onclick={() => player.closePartyMode()}
      >
        <X size={15} />
      </button>
    </div>
  </header>

  <!-- Main stage: full-height lyrics on mobile, 2-column stage on desktop -->
  <div class="relative z-10 flex-1 min-h-0 overflow-hidden flex flex-col lg:grid lg:grid-cols-[440px_minmax(0,1fr)] lg:gap-10 px-4 sm:px-8 lg:px-10 lg:pb-8 max-w-[1440px] w-full mx-auto">
    <!-- Desktop left column: Art / Synced Video + Info + Controls + Up Next -->
    <div class="hidden lg:flex flex-col items-center justify-center gap-5">
      {#if player.videoMode && player.currentTrack}
        <SyncedVideoPlayer class="w-full max-w-[420px] aspect-video rounded-[20px]" />
      {:else}
        {#key player.currentTrack?.id ?? "none"}
          <div in:scale={{ start: 0.94, duration: 280, easing: cubicOut }}>
            <AnimatedCover
              class="party-cover !w-[292px] !h-[292px] !rounded-[22px] border border-white/12 shadow-[0_26px_64px_rgba(0,0,0,0.58)]"
              src={player.currentTrack?.cover_large_url}
              fallbackSrc={player.currentTrack?.cover_url}
              videoUrl={!device.isMobile ? (player.animatedCover?.square_url ?? null) : null}
              playing={player.isPlaying && !device.isMobile}
              alt={player.currentTrack?.title ?? ""}
              eager={true}
            />
          </div>
        {/key}
      {/if}

      <div class="w-full max-w-[340px] text-center space-y-1">
        <h1 class="text-[28px] font-black tracking-[-0.03em] leading-tight line-clamp-2">
          {player.currentTrack?.title ?? t("player.nothing_playing")}
        </h1>
        <p class="text-[16px] font-medium text-[var(--text-muted)] truncate">
          {player.currentTrack?.artist ?? ""}
        </p>
      </div>

      <!-- Interactive progress bar -->
      <div class="w-full max-w-[340px] space-y-2.5">
        <div
          class="h-1.5 w-full rounded-full bg-[var(--control-track)] cursor-pointer overflow-hidden group"
          role="slider"
          tabindex="0"
          aria-label={t("a11y.seek")}
          aria-valuemin={0}
          aria-valuemax={Math.round(player.durationSecs)}
          aria-valuenow={Math.round(player.positionSecs)}
          onclick={handleProgressClick}
          onkeydown={(e) => {
            if (e.key === "ArrowRight") player.seek(player.positionSecs + 5);
            else if (e.key === "ArrowLeft") player.seek(Math.max(0, player.positionSecs - 5));
          }}
        >
          <div
            class="h-full w-full rounded-full bg-[var(--accent-bright)] origin-left transition-transform duration-200 ease-linear"
            style="transform: scaleX({progressPct / 100});"
          ></div>
        </div>

        <div class="flex items-center justify-between text-[12.5px] font-medium text-[var(--text-muted)] numeric">
          <span>{formatDuration(player.positionSecs)}</span>
          <button
            type="button"
            class="icon-btn !w-9 !h-9 transition-transform active:scale-90 {isFav
              ? 'text-[var(--coral)]'
              : 'text-[var(--text-muted)] hover:text-[var(--text)]'}"
            disabled={!player.currentTrack}
            title={isFav ? t("player.favorite_remove") : t("player.favorite_add")}
            onclick={() => player.currentTrack && player.toggleFavorite(player.currentTrack)}
          >
            <Heart size={18} fill={isFav ? "currentColor" : "none"} />
          </button>
          <span>{formatDuration(player.durationSecs)}</span>
        </div>
      </div>

      <!-- Transport controls -->
      <div class="flex items-center justify-center gap-4">
        <button
          type="button"
          class="icon-btn !w-10 !h-10 relative {player.shuffle
            ? 'active'
            : 'text-[var(--text-muted)] hover:text-[var(--text)]'}"
          title={t("player.shuffle")}
          onclick={() => player.toggleShuffle()}
        >
          <Shuffle size={18} />
          {#if player.shuffle}
            <span class="w-1 h-1 rounded-full bg-[var(--accent-bright)] absolute bottom-1"></span>
          {/if}
        </button>

        <button
          type="button"
          class="icon-btn !w-11 !h-11"
          disabled={!player.currentTrack}
          title={t("player.previous")}
          onclick={() => void player.prev()}
        >
          <SkipBack size={22} fill="currentColor" />
        </button>

        <button
          type="button"
          class="play-circle !w-[62px] !h-[62px]"
          disabled={!player.currentTrack}
          title={t("player.play_pause")}
          onclick={() => void player.togglePlay()}
        >
          {#if player.isPlaying}
            <Pause size={24} fill="currentColor" />
          {:else}
            <Play size={24} fill="currentColor" class="translate-x-[1.5px]" />
          {/if}
        </button>

        <button
          type="button"
          class="icon-btn !w-11 !h-11"
          disabled={!player.currentTrack}
          title={t("player.next")}
          onclick={() => void player.next()}
        >
          <SkipForward size={22} fill="currentColor" />
        </button>

        <button
          type="button"
          class="icon-btn !w-10 !h-10 relative {player.repeat
            ? 'active'
            : 'text-[var(--text-muted)] hover:text-[var(--text)]'}"
          title={t("player.repeat")}
          onclick={() => player.toggleRepeat()}
        >
          <Repeat size={18} />
          {#if player.repeat}
            <span class="w-1 h-1 rounded-full bg-[var(--accent-bright)] absolute bottom-1"></span>
          {/if}
        </button>
      </div>

      <!-- Up Next card -->
      {#if player.nextTrack}
        <button
          type="button"
          class="w-full max-w-[340px] flex items-center gap-3 p-3 rounded-2xl bg-[var(--surface)] hover:bg-[var(--surface-hover)] border border-[var(--border)] text-left transition-colors"
          onclick={() => void player.next()}
        >
          <CoverImage class="up-next-cover !w-11 !h-11 !rounded-[8px]" src={player.nextTrack.cover_url} alt="" />
          <div class="min-w-0 flex-1">
            <span class="block text-[10px] font-extrabold uppercase tracking-[0.1em] text-[var(--text-muted)]">
              {t("party.up_next")}
            </span>
            <span class="block text-[13.5px] font-bold truncate">{player.nextTrack.title}</span>
            <span class="block text-[12px] text-[var(--text-muted)] truncate">{player.nextTrack.artist}</span>
          </div>
        </button>
      {/if}
    </div>

    <!-- Cinema-grade lyrics (full-height on mobile, right column on desktop) -->
    <div class="flex-1 min-h-0 flex flex-col pt-1 lg:pt-0">
      <div class="hidden lg:flex shrink-0 flex-wrap items-center justify-between gap-2 pb-2">
        <div class="flex items-center gap-2.5">
          <span class="text-[12px] lg:text-[13px] font-bold uppercase tracking-[0.08em] text-[var(--text-muted)]">
            {t("lyrics.title")}
          </span>
          {#if player.lyrics.type === "Synced"}
            <span
              class="inline-flex items-center gap-1.5 px-2.5 py-0.5 rounded-full text-[10.5px] lg:text-[11px] font-bold bg-[var(--accent-soft)] text-[var(--accent-bright)]"
            >
              <span class="w-1.5 h-1.5 rounded-full bg-[var(--accent-bright)]"></span>
              {t("lyrics.synced")}
            </span>
          {:else if player.lyrics.type === "Plain"}
            <span class="px-2.5 py-0.5 rounded-full text-[10.5px] lg:text-[11px] font-semibold bg-[var(--surface)] text-[var(--text-muted)]">
              {t("lyrics.static")}
            </span>
          {/if}
        </div>
        <LyricsOptionsMenu
          hasLyrics={player.lyrics.type === "Synced" || player.lyrics.type === "Plain"}
          {hasRomanization}
          showSidebarActions={false}
          compact={false}
        />
      </div>

      {#if player.lyricsLoading && player.currentTrack}
        <div class="flex-1 flex flex-col justify-center gap-5 lg:gap-6 py-8 lg:py-10 lg:pr-8 animate-pulse" aria-busy="true">
          {#each [68, 52, 80, 60, 44, 74] as w}
            <div class="h-6 lg:h-7 rounded-lg bg-[var(--skeleton)]" style="width: {w}%;"></div>
          {/each}
        </div>
      {:else if player.lyrics.type === "Synced"}
        <div class="relative flex-1 min-h-0 flex flex-col">
          <div
            bind:this={scrollEl}
            data-lyrics-size={player.lyricsFontSize}
            data-lyrics-align={player.lyricsAlign}
            role="region"
            aria-label={t("lyrics.title")}
            class="party-lyrics-scroll party-scroll-pad flex-1 min-h-0 overflow-y-auto overflow-x-hidden pt-10 pb-24 lg:pt-16 lg:pb-36 flex flex-col gap-5 lg:gap-6"
            onwheel={markUserScroll}
            ontouchmove={markUserScroll}
          >
            {#if waitingForFirstLyric}
              <div class="flex items-center gap-2 pb-2" aria-hidden="true">
                <span class="party-intro-dot"></span>
                <span class="party-intro-dot" style="animation-delay: 180ms;"></span>
                <span class="party-intro-dot" style="animation-delay: 360ms;"></span>
              </div>
            {/if}

            {#each player.lyrics.lines as line, i (`${line.time_secs}:${i}`)}
              {@const active = player.activeLyricIndex === i}
              {@const prevLine = i > 0 ? player.lyrics.lines[i - 1] : null}
              {@const stanzaBreak = prevLine != null && line.time_secs - prevLine.time_secs >= 5.5}
              <button
                type="button"
                bind:this={lineRefs[i]}
                class="party-line text-left origin-left rounded-2xl {line.is_bg
                  ? 'party-bg-line'
                  : ''} {active ? 'active-line' : ''} {stanzaBreak && !line.is_bg ? 'mt-4 lg:mt-5' : ''}"
                style="opacity: {lineOpacity(i)};"
                onclick={() => {
                  autoScrollPaused = false;
                  player.seek(Math.max(0, line.time_secs - player.currentLyricsOffset));
                }}
              >
                {#if active && line.words && line.words.length > 0}
                  {#each groupKaraokeWords(line.words) as cluster}{#if cluster.kind === "space"}{cluster.text}{:else}<span class={cluster.nowrap ? "party-karaoke-nowrap" : "party-karaoke-group"}>{#each cluster.segments as seg}{@const phase = getWordPhase(seg.word, liveKaraokePos)}{#if phase === "settled"}<span class="party-karaoke-sung">{seg.text}</span>{:else if phase === "pending"}<span class="party-karaoke-pending">{seg.text}</span>{:else if hasJoiningScript(seg.text)}<span
                              class="party-karaoke-active"
                              style="background-image: {computeFeatheredSweepGradient(seg.word, liveKaraokePos)};"
                            >{seg.text}</span>{:else}{#each seg.chars as ch, offset (offset)}<span
                              class="party-karaoke-letter"
                              style={letterInlineStyle(
                                computeLetterFrame(
                                  seg.word,
                                  seg.charStart + offset,
                                  seg.wordCharCount,
                                  liveKaraokePos,
                                  reducedMotion,
                                ),
                                true,
                              )}
                            >{ch}</span>{/each}{/if}{/each}</span>{/if}{/each}
                {:else}
                  {line.text}
                {/if}
                {#if line.bg_text}
                  <span class="party-bg-subline block mt-1">
                    {#if active && line.bg_words && line.bg_words.length > 0}
                      {#each groupKaraokeWords(line.bg_words) as cluster}{#if cluster.kind === "space"}{cluster.text}{:else}<span class={cluster.nowrap ? "party-karaoke-nowrap" : "party-karaoke-group"}>{#each cluster.segments as seg}{@const phase = getWordPhase(seg.word, liveKaraokePos)}{#if phase === "settled"}<span class="party-karaoke-sung">{seg.text}</span>{:else if phase === "pending"}<span class="party-karaoke-pending">{seg.text}</span>{:else if hasJoiningScript(seg.text)}<span
                                  class="party-karaoke-active"
                                  style="background-image: {computeFeatheredSweepGradient(seg.word, liveKaraokePos)};"
                                >{seg.text}</span>{:else}{#each seg.chars as ch, offset (offset)}<span
                                  class="party-karaoke-letter"
                                  style={letterInlineStyle(
                                    computeLetterFrame(
                                      seg.word,
                                      seg.charStart + offset,
                                      seg.wordCharCount,
                                      liveKaraokePos,
                                      reducedMotion,
                                    ),
                                    true,
                                  )}
                                >{ch}</span>{/each}{/if}{/each}</span>{/if}{/each}
                    {:else}
                      {line.bg_text}
                    {/if}
                  </span>
                {/if}
                {#if player.showRomanization && line.romanized}
                  <span class="block text-[14px] lg:text-[17px] font-medium leading-snug text-[var(--text-muted)] mt-1">
                    {line.romanized}
                  </span>
                {/if}
                {#if player.showTranslation && player.translatedLines?.[i]}
                  <span class="block text-[15px] lg:text-[18px] font-medium leading-snug text-[var(--accent-bright)]/85 mt-1">
                    {player.translatedLines[i]}
                  </span>
                {/if}
              </button>
            {/each}
          </div>

          {#if autoScrollPaused && player.activeLyricIndex != null}
            <button
              type="button"
              transition:scale={{ start: 0.88, duration: 180, easing: cubicOut }}
              class="absolute bottom-4 lg:bottom-6 left-1/2 -translate-x-1/2 inline-flex items-center gap-2 px-4 py-2 rounded-full text-[13px] font-bold bg-[var(--accent)] hover:bg-[var(--accent-bright)] text-white shadow-[0_10px_28px_rgba(0,0,0,0.5)] transition-all active:scale-95"
              onclick={resumeSync}
            >
              <LocateFixed size={15} />
              {t("lyrics.sync_btn")}
            </button>
          {/if}
        </div>
      {:else if player.lyrics.type === "Plain"}
        <div
          data-lyrics-size={player.lyricsFontSize}
          data-lyrics-align={player.lyricsAlign}
          role="region"
          aria-label={t("lyrics.title")}
          class="party-lyrics-scroll party-scroll-pad flex-1 min-h-0 overflow-y-auto overflow-x-hidden pt-7 pb-28 lg:pt-12 lg:pb-36 space-y-7 lg:space-y-9"
        >
          <div class="party-static-align-wrap flex">
            <span class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full text-[11.5px] font-semibold bg-[var(--surface)]/75 border border-[var(--border)] text-[var(--text-muted)] select-none">
              <AlignLeft size={12} class="text-[var(--accent-bright)] opacity-85" />
              {t("lyrics.unsynced_notice")}
            </span>
          </div>
          {#each plainStanzas as stanza, sIdx (sIdx)}
            <div class="flex flex-col gap-2.5 lg:gap-3">
              {#each stanza as item, lIdx (`${sIdx}:${lIdx}`)}
                {#if item.isHeader}
                  <div class="party-static-align-wrap flex pt-1 pb-0.5 select-none">
                    <span class="inline-flex items-center px-3 py-0.5 rounded-full text-[11px] lg:text-[12px] font-extrabold uppercase tracking-[0.11em] bg-[var(--accent-soft)]/80 text-[var(--accent-bright)] border border-[var(--accent-border)]/40">
                      {item.text}
                    </span>
                  </div>
                {:else}
                  {@const sIndex = item.selectableIdx}
                  {@const marked = sIndex != null && readingMarkerIdx === sIndex}
                  {@const dimmed = readingMarkerIdx != null && !marked}
                  <button
                    type="button"
                    dir="auto"
                    class="party-static-line party-static-interactive text-left w-full rounded-2xl {marked
                      ? 'party-static-marked'
                      : ''}"
                    style={dimmed ? "opacity: 0.46;" : undefined}
                    onclick={() => {
                      if (sIndex == null) return;
                      readingMarkerIdx = readingMarkerIdx === sIndex ? null : sIndex;
                    }}
                  >
                    {item.text}
                  </button>
                {/if}
              {/each}
            </div>
          {/each}

          <div class="party-static-align-wrap flex pt-2 pb-4 opacity-30 select-none" aria-hidden="true">
            <span class="inline-flex items-center gap-2">
              <span class="w-1.5 h-1.5 rounded-full bg-[var(--text-muted)]"></span>
              <span class="w-2 h-2 rounded-full bg-[var(--accent-bright)]"></span>
              <span class="w-1.5 h-1.5 rounded-full bg-[var(--text-muted)]"></span>
            </span>
          </div>
        </div>
      {:else}
        <div class="flex-1 flex flex-col items-center justify-center text-center gap-3 text-[var(--text-muted)]">
          <Music size={36} class="opacity-30" />
          <p class="text-[16px] lg:text-[18px] font-semibold">{t("lyrics.none_track")}</p>
        </div>
      {/if}
    </div>
  </div>

  <!-- Mobile pinned bottom controls dock -->
  <div
    class="relative z-10 flex lg:hidden shrink-0 flex-col gap-3 px-5 pt-2"
    style="padding-bottom: calc(1rem + var(--safe-bottom));"
  >
    <div class="space-y-1.5">
      <div
        class="h-2 w-full rounded-full bg-[var(--control-track)] cursor-pointer overflow-hidden"
        role="slider"
        tabindex="0"
        aria-label={t("a11y.seek")}
        aria-valuemin={0}
        aria-valuemax={Math.round(player.durationSecs)}
        aria-valuenow={Math.round(player.positionSecs)}
        onclick={handleProgressClick}
        onkeydown={(e) => {
          if (e.key === "ArrowRight") player.seek(player.positionSecs + 5);
          else if (e.key === "ArrowLeft") player.seek(Math.max(0, player.positionSecs - 5));
        }}
      >
        <div
          class="h-full w-full rounded-full bg-[var(--accent-bright)] origin-left transition-transform duration-200 ease-linear"
          style="transform: scaleX({progressPct / 100});"
        ></div>
      </div>
      <div class="flex items-center justify-between text-[11.5px] font-medium text-[var(--text-muted)] numeric">
        <span>{formatDuration(player.positionSecs)}</span>
        <span>{formatDuration(player.durationSecs)}</span>
      </div>
    </div>

    <div class="flex items-center justify-between max-w-[340px] w-full mx-auto">
      <button
        type="button"
        class="icon-btn !w-10 !h-10 relative {player.shuffle
          ? 'active'
          : 'text-[var(--text-muted)] hover:text-[var(--text)]'}"
        title={t("player.shuffle")}
        onclick={() => player.toggleShuffle()}
      >
        <Shuffle size={18} />
        {#if player.shuffle}
          <span class="w-1 h-1 rounded-full bg-[var(--accent-bright)] absolute bottom-1"></span>
        {/if}
      </button>

      <button
        type="button"
        class="icon-btn !w-11 !h-11"
        disabled={!player.currentTrack}
        title={t("player.previous")}
        onclick={() => void player.prev()}
      >
        <SkipBack size={22} fill="currentColor" />
      </button>

      <button
        type="button"
        class="play-circle !w-14 !h-14"
        disabled={!player.currentTrack}
        title={t("player.play_pause")}
        onclick={() => void player.togglePlay()}
      >
        {#if player.isPlaying}
          <Pause size={22} fill="currentColor" />
        {:else}
          <Play size={22} fill="currentColor" class="translate-x-[1.5px]" />
        {/if}
      </button>

      <button
        type="button"
        class="icon-btn !w-11 !h-11"
        disabled={!player.currentTrack}
        title={t("player.next")}
        onclick={() => void player.next()}
      >
        <SkipForward size={22} fill="currentColor" />
      </button>

      <button
        type="button"
        class="icon-btn !w-10 !h-10 relative {player.repeat
          ? 'active'
          : 'text-[var(--text-muted)] hover:text-[var(--text)]'}"
        title={t("player.repeat")}
        onclick={() => player.toggleRepeat()}
      >
        <Repeat size={18} />
        {#if player.repeat}
          <span class="w-1 h-1 rounded-full bg-[var(--accent-bright)] absolute bottom-1"></span>
        {/if}
      </button>
    </div>
  </div>
</div>

<style>
  .party-lyrics-scroll {
    scrollbar-width: none;
    mask-image: linear-gradient(to bottom, transparent 0%, black 9%, black 88%, transparent 100%);
    -webkit-mask-image: linear-gradient(to bottom, transparent 0%, black 9%, black 88%, transparent 100%);
  }

  .party-lyrics-scroll::-webkit-scrollbar {
    display: none;
  }

  .party-scroll-pad {
    padding-inline: max(16px, 4%);
  }

  .party-line {
    position: relative;
    width: 100%;
    max-width: 100%;
    font-family: var(--lyrics-font);
    font-size: clamp(20px, 5.2vw, 34px);
    font-weight: 700;
    line-height: 1.38;
    letter-spacing: -0.02em;
    overflow-wrap: break-word;
    color: var(--text);
    padding: 6px 10px;
    transition:
      opacity 420ms cubic-bezier(0.22, 1, 0.36, 1),
      transform 420ms cubic-bezier(0.22, 1, 0.36, 1),
      background-color 200ms ease,
      color 280ms ease;
  }

  [data-lyrics-size="sm"] .party-line {
    font-size: clamp(17px, 4.2vw, 27px);
  }

  [data-lyrics-size="lg"] .party-line {
    font-size: clamp(24px, 6vw, 42px);
  }

  [data-lyrics-align="center"] .party-line,
  [data-lyrics-align="center"] .party-static-line {
    text-align: center;
    transform-origin: center;
  }

  [data-lyrics-align="right"] .party-line,
  [data-lyrics-align="right"] .party-static-line {
    text-align: right;
    transform-origin: right;
  }

  @media (hover: hover) and (pointer: fine) {
    .party-line:hover {
      opacity: 0.94 !important;
      background: color-mix(in srgb, var(--surface-hover) 50%, transparent);
    }
  }

  .party-line {
    -webkit-tap-highlight-color: transparent;
    outline: none;
  }

  .party-line:focus-visible {
    outline: 2px solid var(--accent-bright);
    outline-offset: 2px;
  }

  .party-line.active-line {
    transform: scale(1.035);
    color: var(--text);
  }

  .party-line.party-bg-line,
  .party-bg-subline {
    font-size: clamp(16px, 4.1vw, 26px);
    font-weight: 600;
    line-height: 1.35;
  }

  .party-line.party-bg-line {
    padding-top: 2px;
    padding-bottom: 4px;
    margin-top: -12px;
  }

  .party-karaoke-sung {
    color: var(--text);
  }

  .party-karaoke-pending {
    color: var(--text);
    opacity: 0.34;
  }

  .party-karaoke-active {
    display: inline;
    padding-block: 0.12em;
    margin-block: -0.12em;
    -webkit-box-decoration-break: clone;
    box-decoration-break: clone;
    -webkit-background-clip: text;
    background-clip: text;
    -webkit-text-fill-color: transparent;
    color: transparent;
  }

  .party-karaoke-group {
    display: inline;
  }

  .party-karaoke-nowrap {
    display: inline-block;
    white-space: nowrap;
  }

  .party-karaoke-letter {
    display: inline-block;
    color: var(--text);
    transform-origin: center bottom;
    will-change: transform, opacity;
  }

  [data-lyrics-align="center"] .party-static-align-wrap {
    justify-content: center;
  }

  [data-lyrics-align="right"] .party-static-align-wrap {
    justify-content: flex-end;
  }

  .party-static-line {
    font-family: var(--lyrics-font);
    font-size: clamp(19px, 4.4vw, 25px);
    font-weight: 700;
    line-height: 1.48;
    letter-spacing: -0.02em;
    overflow-wrap: break-word;
    text-wrap: pretty;
    color: color-mix(in srgb, var(--text) 88%, transparent);
    margin: 0;
  }

  .party-static-interactive {
    padding: 5px 10px;
    border: 1px solid transparent;
    -webkit-tap-highlight-color: transparent;
    outline: none;
    transition:
      opacity 220ms ease,
      background-color 180ms ease,
      border-color 180ms ease,
      color 180ms ease;
  }

  .party-static-interactive:focus-visible {
    outline: 2px solid var(--accent-bright);
    outline-offset: 2px;
  }

  @media (hover: hover) and (pointer: fine) {
    .party-static-interactive:hover {
      background: color-mix(in srgb, var(--surface-hover) 50%, transparent);
      color: var(--text);
    }
  }

  .party-static-marked {
    background: color-mix(in srgb, var(--accent-soft) 75%, transparent);
    border-color: color-mix(in srgb, var(--accent-border) 50%, transparent);
    color: var(--text);
  }

  [data-lyrics-size="sm"] .party-static-line {
    font-size: clamp(16px, 3.6vw, 21px);
  }

  [data-lyrics-size="lg"] .party-static-line {
    font-size: clamp(22px, 5vw, 30px);
  }

  @media (prefers-reduced-motion: reduce) {
    .party-line.active-line {
      transform: none;
    }
    .party-karaoke-letter {
      translate: none !important;
      scale: none !important;
    }
  }

  .party-intro-dot {
    width: 9px;
    height: 9px;
    border-radius: 9999px;
    background: var(--accent-bright);
    opacity: 0.35;
    animation: partyIntroPulse 1.2s ease-in-out infinite;
  }

  @keyframes partyIntroPulse {
    0%, 100% {
      opacity: 0.25;
      transform: scale(0.85);
    }
    50% {
      opacity: 1;
      transform: scale(1.15);
    }
  }
</style>
