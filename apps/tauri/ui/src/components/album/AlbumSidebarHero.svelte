<script lang="ts">
  import { Bookmark, BookmarkCheck, ListPlus, Radio, Shuffle } from "lucide-svelte";
  import { api, isTauriRuntime } from "../../lib/api";
  import { t } from "../../lib/i18n.svelte";
  import { player } from "../../lib/stores/player.svelte";
  import { shuffleItems } from "../../lib/stores/queueOps";
  import type { Track } from "../../lib/types";
  import CoverImage from "../CoverImage.svelte";
  import MediaDetailHero from "../ui/MediaDetailHero.svelte";

  interface Props {
    id: string;
    title: string;
    coverUrl?: string | null;
    isPlaylist?: boolean;
    tracks: Track[];
    loading?: boolean;
  }

  let { id, title, coverUrl = null, isPlaylist = false, tracks, loading = false }: Props = $props();
  let startingRadio = $state(false);

  async function startPlaylistRadio() {
    if (!isPlaylist || startingRadio || !isTauriRuntime()) return;
    startingRadio = true;
    try {
      const radio = await api.getPlaylistRadio(id);
      if (radio.length > 0) {
        player.replaceQueueAndPlay(radio, 0, `Radio · ${title}`);
      } else {
        player.showToast(t("toast.radio_empty"));
      }
    } catch (err) {
      player.showToast(String(err));
    } finally {
      startingRadio = false;
    }
  }

  let totalMins = $derived(
    Math.round(tracks.reduce((sum, t) => sum + (t.duration_secs ?? 0), 0) / 60),
  );
  let artistLabel = $derived(tracks[0]?.artist ?? "");
  let isSavedToCollection = $derived(
    player.userPlaylists.some(
      (p) => p.name.trim().toLowerCase() === title.trim().toLowerCase(),
    ),
  );
  let metaText = $derived(
    `${
      tracks.length === 1
        ? t("collection.song_one")
        : t("collection.song_many", { count: tracks.length })
    }${totalMins ? ` · ${totalMins} min` : ""}`,
  );

  function savePlaylistToCollection() {
    if (!tracks.length) return;
    if (isSavedToCollection) {
      player.showToast(t("album.already_saved_toast"));
      return;
    }
    player.createUserPlaylist(title, artistLabel, null, null, [...tracks]);
    player.showToast(t("album.saved_toast"));
  }

  function playAll() {
    if (!tracks.length) return;
    player.replaceQueueAndPlay(tracks, 0, title);
  }

  function shuffleAll() {
    if (!tracks.length) return;
    const shuffled = shuffleItems(tracks);
    player.replaceQueueAndPlay(shuffled, 0, title);
  }

  function queueAll() {
    if (!tracks.length) return;
    for (const t of tracks) {
      player.queue = [...player.queue, t];
    }
    void player.persistSession();
    player.showToast(t("toast.added_many_to_queue", { count: tracks.length }));
  }
</script>

<MediaDetailHero
  {title}
  eyebrow={artistLabel || null}
  badge={isPlaylist ? t("album.badge_playlist") : t("album.badge_album")}
  badgeTone="accent"
  {metaText}
  loadingMeta={loading && tracks.length === 0}
  playLabel={t("home.play")}
  playDisabled={tracks.length === 0}
  onBack={() => player.goBack()}
  onPlay={playAll}
>
  {#snippet artwork()}
    <CoverImage
      class="album-cover !w-44 !h-44 sm:!w-[216px] sm:!h-[216px] lg:!w-[248px] lg:!h-[248px] !rounded-2xl border border-[var(--border-strong)] [box-shadow:var(--shadow-hero)]"
      src={coverUrl}
      fallbackSrc={tracks[0]?.cover_large_url ?? tracks[0]?.cover_url}
      alt={title}
      eager={true}
    />
  {/snippet}

  {#snippet leftActions()}
    {#if isPlaylist}
      <button
        type="button"
        class="w-10 h-10 sm:w-11 sm:h-11 rounded-full inline-flex items-center justify-center border transition-all active:scale-95 disabled:opacity-35 disabled:cursor-not-allowed {isSavedToCollection
          ? 'bg-[var(--accent-soft)] text-[var(--accent-bright)] border-[var(--accent-border)]'
          : 'bg-[var(--surface)] hover:bg-[var(--surface-hover)] border-[var(--border)]'}"
        disabled={tracks.length === 0}
        title={isSavedToCollection ? t("album.saved_playlist") : t("album.save_playlist")}
        aria-label={isSavedToCollection ? t("album.saved_playlist") : t("album.save_playlist")}
        aria-pressed={isSavedToCollection}
        onclick={savePlaylistToCollection}
      >
        {#if isSavedToCollection}
          <BookmarkCheck size={17} />
        {:else}
          <Bookmark size={17} />
        {/if}
      </button>
    {/if}

    <button
      type="button"
      class="w-10 h-10 sm:w-11 sm:h-11 rounded-full inline-flex items-center justify-center bg-[var(--surface)] hover:bg-[var(--surface-hover)] border border-[var(--border)] transition-all active:scale-95 disabled:opacity-35 disabled:cursor-not-allowed"
      disabled={tracks.length === 0}
      title={t("player.shuffle")}
      aria-label={t("player.shuffle")}
      onclick={shuffleAll}
    >
      <Shuffle size={17} />
    </button>
  {/snippet}

  {#snippet rightActions()}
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

    {#if isPlaylist}
      <button
        type="button"
        class="w-10 h-10 sm:w-11 sm:h-11 rounded-full inline-flex items-center justify-center bg-[var(--surface)] hover:bg-[var(--surface-hover)] border border-[var(--border)] transition-all active:scale-95 disabled:opacity-35 disabled:cursor-not-allowed"
        disabled={startingRadio}
        title={t("album.start_radio")}
        aria-label={t("album.start_radio")}
        onclick={() => void startPlaylistRadio()}
      >
        {#if startingRadio}
          <span class="w-4 h-4 rounded-full border-2 border-current/30 border-t-current animate-spin"></span>
        {:else}
          <Radio size={17} />
        {/if}
      </button>
    {/if}
  {/snippet}
</MediaDetailHero>
