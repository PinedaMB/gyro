<script lang="ts">
  import {
    CheckCircle2,
    Download,
    Heart,
    ListPlus,
    Pencil,
    Shuffle,
    Trash2,
  } from "lucide-svelte";
  import { t } from "../../lib/i18n.svelte";
  import { player } from "../../lib/stores/player.svelte";
  import type { Track, UserPlaylist } from "../../lib/types";
  import MediaDetailHero from "../ui/MediaDetailHero.svelte";
  import PlaylistIcon from "./PlaylistIcon.svelte";

  interface Props {
    mode: "favorites" | "playlist";
    playlist?: UserPlaylist | null;
    title: string;
    description: string;
    accentColor: string;
    tracks: Track[];
    totalMins: number;
    onBack: () => void;
    onPlayAll: () => void;
    onShuffle: () => void;
    onEdit?: (pl: UserPlaylist) => void;
    onDelete?: (pl: UserPlaylist) => void;
  }

  let {
    mode,
    playlist = null,
    title,
    description,
    accentColor,
    tracks,
    totalMins,
    onBack,
    onPlayAll,
    onShuffle,
    onEdit,
    onDelete,
  }: Props = $props();

  let playlistKey = $derived(mode === "favorites" ? "__favorites__" : (playlist?.id ?? "__playlist__"));
  let markedDownloaded = $derived(player.isPlaylistMarkedDownloaded(playlistKey));
  let downloadedCount = $derived(
    tracks.reduce((acc, tr) => acc + (player.isTrackDownloaded(tr.id) ? 1 : 0), 0),
  );
  let allDownloaded = $derived(tracks.length > 0 && downloadedCount === tracks.length);
  let isDownloadingThis = $derived(player.downloadingPlaylistKey === playlistKey);
  let isDownloadingAny = $derived(player.downloadingPlaylistKey !== null);
  let metaText = $derived(
    `${
      tracks.length === 1
        ? t("collection.song_one")
        : t("collection.song_many", { count: tracks.length })
    }${totalMins ? ` · ${totalMins} min` : ""}`,
  );

  async function handleDownloadClick() {
    if (tracks.length === 0 || isDownloadingAny) return;
    if (!markedDownloaded && player.isOffline) return;
    const outcome = await player.togglePlaylistDownload(playlistKey, tracks);
    if (outcome === "removed") {
      player.showToast(t("offline.downloads_removed"));
    } else if (outcome === "downloaded") {
      player.showToast(t("offline.download_done"));
    } else if (outcome === "partial") {
      player.showToast(
        t("offline.download_partial", { done: downloadedCount, total: tracks.length }),
      );
    }
  }

  function queueAll() {
    if (!tracks.length) return;
    for (const tr of tracks) {
      player.queue = [...player.queue, tr];
    }
    void player.persistSession();
    player.showToast(t("toast.added_many_to_queue", { count: tracks.length }));
  }
</script>

<MediaDetailHero
  {title}
  description={description || null}
  badge={mode === "favorites" ? t("collection.favorites") : t("collection.local_badge")}
  badgeTone="neutral"
  {metaText}
  playLabel={t("collection.play_all")}
  playDisabled={tracks.length === 0}
  {onBack}
  onPlay={onPlayAll}
>
  {#snippet topRight()}
    {#if mode === "playlist" && playlist}
      <button
        type="button"
        class="inline-flex items-center justify-center w-9 h-9 rounded-full text-[var(--text-muted)] hover:text-red-500 bg-[var(--surface)] hover:bg-red-500/12 border border-[var(--border)] transition-all active:scale-95"
        title={t("collection.delete")}
        aria-label={t("collection.delete")}
        onclick={() => onDelete?.(playlist)}
      >
        <Trash2 size={15} />
      </button>
    {/if}
  {/snippet}

  {#snippet artwork()}
    <div
      class="relative w-44 h-44 sm:w-[216px] sm:h-[216px] @4xl/main:w-[248px] @4xl/main:h-[248px] rounded-2xl flex items-center justify-center text-white overflow-hidden border border-[var(--border-strong)] shadow-hero"
      style={mode === "favorites"
        ? "background: linear-gradient(135deg, #e01b24 0%, #ff6b81 100%);"
        : `background: linear-gradient(135deg, ${accentColor} 0%, ${accentColor}b8 100%);`}
    >
      {#if mode === "playlist" && playlist?.cover_path}
        <img src={playlist.cover_path} alt={title} class="w-full h-full object-cover" />
      {:else}
        <div
          class="pointer-events-none absolute inset-0 bg-gradient-to-br from-white/20 via-transparent to-black/30"
        ></div>
        <div class="relative z-10 drop-shadow-[0_10px_24px_rgba(0,0,0,0.35)]">
          {#if mode === "favorites"}
            <Heart size={68} fill="currentColor" class="@4xl/main:w-[82px] @4xl/main:h-[82px]" />
          {:else}
            <PlaylistIcon name={playlist?.icon_name} size={68} />
          {/if}
        </div>
      {/if}
    </div>
  {/snippet}

  {#snippet leftActions()}
    {#if mode === "playlist" && tracks.length > 0}
      <button
        type="button"
        class="w-10 h-10 sm:w-11 sm:h-11 rounded-full inline-flex items-center justify-center border transition-all active:scale-95 disabled:opacity-35 disabled:cursor-not-allowed {markedDownloaded ||
        allDownloaded
          ? 'bg-[var(--accent-soft)] border-[var(--accent-border)] text-[var(--accent-bright)]'
          : 'bg-[var(--surface)] hover:bg-[var(--surface-hover)] border-[var(--border)]'}"
        disabled={isDownloadingAny || (!markedDownloaded && player.isOffline)}
        title={markedDownloaded ? t("offline.remove_downloads") : t("offline.download")}
        aria-label={markedDownloaded ? t("offline.remove_downloads") : t("offline.download")}
        onclick={() => void handleDownloadClick()}
      >
        {#if isDownloadingThis}
          <span class="w-4 h-4 rounded-full border-2 border-current/30 border-t-current animate-spin"></span>
        {:else if markedDownloaded || allDownloaded}
          <CheckCircle2 size={17} />
        {:else}
          <Download size={17} />
        {/if}
      </button>
    {/if}

    <button
      type="button"
      class="w-10 h-10 sm:w-11 sm:h-11 rounded-full inline-flex items-center justify-center bg-[var(--surface)] hover:bg-[var(--surface-hover)] border border-[var(--border)] transition-all active:scale-95 disabled:opacity-35 disabled:cursor-not-allowed"
      disabled={tracks.length === 0}
      title={t("artist.shuffle")}
      aria-label={t("artist.shuffle")}
      onclick={onShuffle}
    >
      <Shuffle size={17} />
    </button>
  {/snippet}

  {#snippet rightActions()}
    {#if mode === "playlist" && playlist}
      <button
        type="button"
        class="w-10 h-10 sm:w-11 sm:h-11 rounded-full inline-flex items-center justify-center bg-[var(--surface)] hover:bg-[var(--surface-hover)] border border-[var(--border)] transition-all active:scale-95"
        title={t("collection.customize")}
        aria-label={t("collection.customize")}
        onclick={() => onEdit?.(playlist)}
      >
        <Pencil size={16} />
      </button>
    {/if}

    <button
      type="button"
      class="w-10 h-10 sm:w-11 sm:h-11 rounded-full inline-flex items-center justify-center bg-[var(--surface)] hover:bg-[var(--surface-hover)] border border-[var(--border)] transition-all active:scale-95 disabled:opacity-35 disabled:cursor-not-allowed"
      disabled={tracks.length === 0}
      title={t("queue.add")}
      aria-label={t("queue.add")}
      onclick={queueAll}
    >
      <ListPlus size={17} />
    </button>
  {/snippet}

  {#snippet footer()}
    {#if mode === "playlist" && isDownloadingThis && player.downloadProgress}
      <div class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full text-[11.5px] font-semibold bg-[var(--accent-soft)] border border-[var(--accent-border)] text-[var(--accent-bright)]">
        <span class="w-3 h-3 rounded-full border-2 border-current/30 border-t-current animate-spin"></span>
        <span>
          {t("offline.downloading", {
            done: player.downloadProgress.done,
            total: player.downloadProgress.total,
          })}
        </span>
      </div>
    {/if}

    {#if mode === "favorites" && tracks.length > 0}
      <button
        type="button"
        class="inline-flex pill-btn px-4 py-1.5 text-[12.5px] {markedDownloaded || allDownloaded
          ? 'bg-[var(--accent-soft)] border-[var(--accent-border)] text-[var(--accent-bright)]'
          : ''}"
        disabled={isDownloadingAny || (!markedDownloaded && player.isOffline)}
        title={markedDownloaded ? t("offline.remove_downloads") : t("offline.download")}
        onclick={() => void handleDownloadClick()}
      >
        {#if isDownloadingThis && player.downloadProgress}
          <span class="w-3.5 h-3.5 rounded-full border-2 border-current/30 border-t-current animate-spin"></span>
          <span>
            {t("offline.downloading", {
              done: player.downloadProgress.done,
              total: player.downloadProgress.total,
            })}
          </span>
        {:else if markedDownloaded && allDownloaded}
          <CheckCircle2 size={14} />
          <span>{t("offline.downloaded")}</span>
        {:else if markedDownloaded}
          <CheckCircle2 size={14} />
          <span>{t("offline.downloaded")} ({downloadedCount}/{tracks.length})</span>
        {:else}
          <Download size={14} />
          <span>
            {downloadedCount > 0
              ? `${t("offline.download")} (${downloadedCount}/${tracks.length})`
              : t("offline.download")}
          </span>
        {/if}
      </button>
    {/if}
  {/snippet}
</MediaDetailHero>
