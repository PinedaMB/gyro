<script lang="ts">
  import { ArrowDownCircle, Check, EllipsisVertical, EyeOff, Heart, ListPlus, Pause, Play, Plus, Trash2, X } from "lucide-svelte";
  import type { Snippet } from "svelte";
  import { cubicOut } from "svelte/easing";
  import { fly } from "svelte/transition";
  import { t } from "../lib/i18n.svelte";
  import { contextMenu } from "../lib/stores/contextMenu.svelte";
  import { player } from "../lib/stores/player.svelte";
  import { formatDuration, formatPlays, type Track } from "../lib/types";
  import CoverImage from "./CoverImage.svelte";
  import PlaylistIcon from "./collection/PlaylistIcon.svelte";
  import EqBars from "./ui/EqBars.svelte";

  let {
    track,
    onPlay,
    number,
    active,
    leading,
    trailing,
    onRemove,
    removeLabel,
    onAddToQueue,
    metaBadge,
    compact = false,
    variant,
    showAlbum = true,
    showPlaylistAction = true,
  }: {
    track: Track;
    onPlay: () => void;
    number?: number;
    active?: boolean;
    leading?: Snippet;
    trailing?: Snippet;
    onRemove?: () => void;
    removeLabel?: string;
    onAddToQueue?: () => void;
    metaBadge?: string | null;
    compact?: boolean;
    variant?: "row" | "compact" | "card";
    showAlbum?: boolean;
    showPlaylistAction?: boolean;
  } = $props();

  let mode = $derived<"row" | "compact" | "card">(variant ?? (compact ? "compact" : "row"));
  let isTight = $derived(mode !== "row");

  let current = $derived(active ?? player.currentTrack?.id === track.id);
  let playing = $derived(current && player.isPlaying);
  let playbackLabel = $derived(t(playing ? "player.playing" : "player.paused"));
  let favorite = $derived(player.isFavorite(track.id));
  let hidden = $derived(player.isTrackHidden(track.id));
  let displayDuration = $derived(
    track.duration_secs ?? (current && player.durationSecs > 0 ? Math.round(player.durationSecs) : null),
  );
  let pickerOpen = $state(false);
  let pickerId = $props.id();
</script>

<div class="relative" class:has-open-popover={pickerOpen} class:z-30={pickerOpen}>
  <div
    role="group"
    class="group relative flex min-w-0 items-center gap-2 rounded-xl {mode === 'card'
      ? 'border px-2.5 py-2 transition-[background-color,border-color,color] duration-150'
      : 'px-2 py-1.5 transition-colors'} {hidden ? 'opacity-45' : ''} {mode === 'card'
      ? playing
        ? 'bg-[var(--accent-soft)] border-[var(--accent-border)]/70'
        : current
          ? 'bg-[var(--surface-hover)] border-[var(--border-strong)]'
          : 'bg-[var(--card-bg)]/65 hover:bg-[var(--surface-hover)] border-[var(--border)] hover:border-[var(--border-strong)]'
      : playing
        ? 'bg-[var(--accent-soft)]'
        : current
          ? 'bg-[var(--surface-hover)]'
          : 'hover:bg-[var(--surface-hover)]'}"
    oncontextmenu={(e) => contextMenu.openTrackMenu(e, track, { onPlay, onRemove, removeLabel })}
  >
    {@render leading?.()}

    <button
      type="button"
      class="flex min-w-0 flex-1 items-center gap-2.5 text-left"
      aria-label={`${t("home.play")} ${track.title}`}
      aria-current={current ? "true" : undefined}
      aria-describedby={current ? `${pickerId}-playback` : undefined}
      onclick={onPlay}
    >
      {#if number != null}
        <span class="w-5 shrink-0 text-center text-[12px] font-semibold text-[var(--text-muted)] tabular-nums" aria-hidden="true">
          {number}
        </span>
      {/if}

      <div class="relative shrink-0">
        <CoverImage
          class="track-cover {mode === 'card'
            ? '!w-11 !h-11'
            : mode === 'compact'
              ? '!w-10 !h-10'
              : '!w-10 !h-10 md:!w-11 md:!h-11'} !rounded-[8px]"
          src={player.trackCoverUrl(track, false)}
          fallbackSrc={player.offlineCoverUrl(track.id)}
          alt=""
        />
        {#if current}
          <span
            class="absolute inset-0 rounded-[8px] bg-black/55 flex items-center justify-center text-[var(--accent-bright)]"
            aria-hidden="true"
            title={playbackLabel}
          >
            {#if playing}
              <EqBars />
            {:else}
              <Pause size={15} fill="currentColor" />
            {/if}
          </span>
        {:else}
          <span
            class="absolute inset-0 rounded-[8px] bg-black/50 opacity-0 group-hover:opacity-100 transition-opacity flex items-center justify-center text-white"
            aria-hidden="true"
          >
            <Play size={15} fill="currentColor" class="translate-x-[1px]" />
          </span>
        {/if}
      </div>

      <div class="min-w-0 flex-1">
        <div
          class="{mode === 'row'
            ? 'text-[14px] md:text-[15px]'
            : 'text-[13.5px]'} font-semibold truncate flex items-center gap-1.5 {current
            ? 'text-[var(--accent-bright)] font-bold'
            : ''} {hidden ? 'line-through' : ''}"
          title={track.title}
        >
          {#if hidden}
            <EyeOff size={13} class="text-[var(--text-muted)] shrink-0" aria-hidden="true" />
          {/if}
          <span class="truncate">{track.title}</span>
        </div>
        <div
          class="flex items-center gap-1.5 {mode === 'row'
            ? 'text-[12.5px] md:text-[13px]'
            : 'text-[12px]'} text-[var(--text-muted)]"
          title={track.artist}
        >
          {#if player.isTrackDownloading(track.id)}
            <span
              class="w-3 h-3 rounded-full border-[1.5px] border-[var(--accent-bright)]/35 border-t-[var(--accent-bright)] animate-spin shrink-0"
              aria-hidden="true"
            ></span>
          {:else if player.isTrackDownloaded(track.id)}
            <ArrowDownCircle size={13} class="text-[var(--accent-bright)] shrink-0" aria-hidden="true" />
          {/if}
          <span class="truncate">{track.artist}{showAlbum && track.album ? ` · ${track.album}` : ""}</span>
        </div>
        {#if metaBadge}
          <div class="mt-0.5 flex items-center">
            <span class="inline-flex max-w-full truncate px-1.5 py-0.5 rounded-md text-[10px] font-bold bg-[var(--accent-soft)] text-[var(--accent-bright)]">
              {metaBadge}
            </span>
          </div>
        {/if}
      </div>

      {#if track.view_count && mode === "row"}
        <span class="hidden lg:inline text-[11.5px] text-[var(--text-muted)] tabular-nums shrink-0 mr-1 transition-opacity duration-150 {pickerOpen
          ? 'opacity-0'
          : 'md:group-hover:opacity-0 md:group-has-[:focus-visible]:opacity-0'}">
          {t("artist.plays", { count: formatPlays(track.view_count) })}
        </span>
      {/if}

      {#if favorite}
        <span class="md:hidden text-[var(--coral)] shrink-0" aria-hidden="true">
          <Heart size={14} fill="currentColor" />
        </span>
      {/if}

      {#if displayDuration != null}
        <span class="md:hidden font-mono text-[11.5px] text-[var(--text-muted)] tabular-nums shrink-0 min-w-[34px] text-right">
          {formatDuration(displayDuration)}
        </span>
      {/if}
    </button>

    {#if current}
      <span id={`${pickerId}-playback`} class="sr-only">{playbackLabel}</span>
    {/if}

    <!-- Desktop actions: extra icons fade/slide in smoothly (collapsed in tight modes until hover so title/artist keep full width) -->
    <div class="hidden md:flex items-center gap-0.5 shrink-0">
      <div
        class="{isTight
          ? pickerOpen
            ? 'flex'
            : 'hidden group-hover:flex group-focus-within:flex group-has-[:focus-visible]:flex'
          : 'flex'} items-center gap-0.5 transition-[opacity,transform] duration-150 ease-out {pickerOpen
          ? 'opacity-100 translate-x-0 pointer-events-auto'
          : 'opacity-0 translate-x-1.5 pointer-events-none group-hover:opacity-100 group-hover:translate-x-0 group-hover:pointer-events-auto group-focus-within:opacity-100 group-focus-within:translate-x-0 group-focus-within:pointer-events-auto group-has-[:focus-visible]:opacity-100 group-has-[:focus-visible]:translate-x-0 group-has-[:focus-visible]:pointer-events-auto'}"
      >
        {#if onAddToQueue}
          <button
            type="button"
            class="icon-btn !w-7 !h-7 shrink-0"
            title={t("queue.add")}
            aria-label={t("queue.add")}
            onclick={() => onAddToQueue()}
          >
            <ListPlus size={15} />
          </button>
        {:else if mode !== "compact"}
          <button
            type="button"
            class="icon-btn !w-7 !h-7 shrink-0"
            title={t("queue.add")}
            aria-label={t("queue.add")}
            onclick={() => player.enqueueTrack(track)}
          >
            <ListPlus size={15} />
          </button>
        {/if}
        {#if showPlaylistAction}
          <button
            type="button"
            class="icon-btn !w-7 !h-7 shrink-0"
            class:active={pickerOpen}
            title={t("collection.add_to_playlist")}
            aria-label={t("collection.add_to_playlist")}
            aria-expanded={pickerOpen}
            aria-controls={pickerOpen ? pickerId : undefined}
            onclick={() => (pickerOpen = !pickerOpen)}
          >
            <Plus size={15} />
          </button>
        {/if}
        {#if onRemove}
          <button
            type="button"
            class="icon-btn !w-7 !h-7 shrink-0 hover:!text-red-400"
            title={removeLabel}
            aria-label={removeLabel}
            onclick={onRemove}
          >
            <Trash2 size={14} />
          </button>
        {/if}
      </div>

      <button
        type="button"
        class="{isTight && !favorite && !pickerOpen
          ? 'hidden group-hover:inline-flex group-focus-within:inline-flex group-has-[:focus-visible]:inline-flex'
          : 'inline-flex'} icon-btn !w-7 !h-7 shrink-0 transition-opacity duration-150 ease-out {favorite || pickerOpen
          ? 'opacity-100'
          : 'opacity-0 pointer-events-none group-hover:opacity-100 group-hover:pointer-events-auto group-focus-within:opacity-100 group-focus-within:pointer-events-auto group-has-[:focus-visible]:opacity-100 group-has-[:focus-visible]:pointer-events-auto'}"
        class:fav-active={favorite}
        title={favorite ? t("player.favorite_remove") : t("player.favorite_add")}
        aria-label={favorite ? t("player.favorite_remove") : t("player.favorite_add")}
        aria-pressed={favorite}
        onclick={() => player.toggleFavorite(track)}
      >
        <Heart size={15} fill={favorite ? "currentColor" : "none"} />
      </button>

      {#if displayDuration != null}
        <span class="text-[12px] text-[var(--text-muted)] tabular-nums shrink-0 min-w-[38px] text-right pr-1">
          {formatDuration(displayDuration)}
        </span>
      {/if}
    </div>

    <!-- Mobile actions -->
    {#if onAddToQueue}
      <button
        type="button"
        class="md:hidden icon-btn !w-9 !h-9 shrink-0 text-[var(--text-muted)] hover:text-[var(--text)] active:scale-95"
        title={t("queue.add")}
        aria-label={t("queue.add")}
        onclick={() => onAddToQueue()}
      >
        <ListPlus size={18} />
      </button>
    {/if}
    {@render trailing?.()}
    <button
      type="button"
      class="md:hidden icon-btn !w-9 !h-9 -mr-1 shrink-0 text-[var(--text-muted)] hover:text-[var(--text)] active:scale-95"
      aria-label={t("a11y.track_actions")}
      onclick={() => contextMenu.openTrackSheet(track, { onPlay, onRemove, removeLabel })}
    >
      <EllipsisVertical size={20} strokeWidth={2.2} />
    </button>
  </div>

  {#if pickerOpen}
    <button
      type="button"
      aria-label={t("common.close")}
      class="fixed inset-0 z-30 cursor-default bg-transparent"
      onclick={() => (pickerOpen = false)}
    ></button>
    <div
      id={pickerId}
      transition:fly={{ y: -6, duration: 150, easing: cubicOut }}
      class="absolute right-2 top-full mt-1 z-40 w-[236px] rounded-2xl bg-[var(--bg-elevated)] border border-[var(--border-strong)] shadow-[0_18px_44px_rgba(0,0,0,0.6)] p-1.5 select-none"
    >
      <div class="flex items-center justify-between px-2.5 pt-1 pb-1.5 mb-1 border-b border-[var(--border)]">
        <span class="text-[11px] font-bold uppercase tracking-[0.06em] text-[var(--text-muted)]">
          {t("collection.add_to_playlist").replace(/:$/, "")}
        </span>
        <button
          type="button"
          class="w-5 h-5 rounded-full flex items-center justify-center text-[var(--text-muted)] hover:text-[var(--text)] hover:bg-[var(--surface-hover)] transition-colors"
          aria-label={t("common.close")}
          onclick={() => (pickerOpen = false)}
        >
          <X size={12} />
        </button>
      </div>

      {#if player.userPlaylists.length > 0}
        <div class="max-h-44 overflow-y-auto scroll-y space-y-0.5 mb-1">
          {#each player.userPlaylists as playlist (playlist.id)}
            {@const alreadyIn = playlist.tracks.some((tr) => tr.id === track.id)}
            <button
              type="button"
              class="w-full flex items-center gap-2.5 px-2.5 py-2 rounded-xl text-[13px] font-medium text-left hover:bg-[var(--surface-hover)] transition-colors"
              onclick={() => {
                player.addTrackToPlaylist(playlist.id, track);
                pickerOpen = false;
              }}
            >
              <span
                class="w-6 h-6 rounded-lg flex items-center justify-center shrink-0 text-white"
                style="background: {playlist.color_hex || '#10b981'};"
              >
                <PlaylistIcon name={playlist.icon_name} size={13} />
              </span>
              <span class="truncate flex-1">{playlist.name}</span>
              {#if alreadyIn}
                <Check size={14} class="text-[var(--accent-bright)] shrink-0" />
              {/if}
            </button>
          {/each}
        </div>
      {/if}

      <button
        type="button"
        class="w-full flex items-center gap-2 px-2.5 py-2 rounded-xl text-[13px] font-semibold text-[var(--accent-bright)] hover:bg-[var(--accent-soft)] transition-colors"
        onclick={() => {
          pickerOpen = false;
          player.playlistDraftTrack = track;
        }}
      >
        <Plus size={14} />
        <span>{t("collection.new_playlist")}</span>
      </button>
    </div>
  {/if}
</div>
