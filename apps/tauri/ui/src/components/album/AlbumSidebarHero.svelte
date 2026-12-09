<script lang="ts">
  import { ArrowLeft, Bookmark, BookmarkCheck, ListPlus, Play, Radio, Shuffle } from "lucide-svelte";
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
    year?: number | null;
    description?: string | null;
  }

  let {
    id,
    title,
    coverUrl = null,
    isPlaylist = false,
    tracks,
    loading = false,
    year = null,
    description = null,
  }: Props = $props();
  let startingRadio = $state(false);
  let descExpanded = $state(false);

  $effect(() => {
    void id;
    descExpanded = false;
  });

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

<div class="md:hidden">
<MediaDetailHero
  {title}
  eyebrow={artistLabel || null}
  onEyebrowClick={artistLabel && !player.isOffline
    ? () => void player.openArtistByNameOrId(tracks[0]?.artist_id, artistLabel)
    : undefined}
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
      class="album-cover w-44 h-44 sm:w-[216px] sm:h-[216px] lg:w-[248px] lg:h-[248px] rounded-2xl border border-[var(--border-strong)] shadow-hero"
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
        class="w-10 h-10 sm:w-11 sm:h-11 rounded-full inline-flex items-center justify-center transition-all active:scale-95 disabled:opacity-35 disabled:cursor-not-allowed {isSavedToCollection ?'bg-[var(--accent-soft)] text-[var(--accent-bright)]':'bg-[var(--surface)] hover:bg-[var(--surface-hover)]'}"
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
      class="w-10 h-10 sm:w-11 sm:h-11 rounded-full inline-flex items-center justify-center bg-[var(--surface)] hover:bg-[var(--surface-hover)] transition-all active:scale-95 disabled:opacity-35 disabled:cursor-not-allowed"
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
      class="w-10 h-10 sm:w-11 sm:h-11 rounded-full inline-flex items-center justify-center bg-[var(--surface)] hover:bg-[var(--surface-hover)] transition-all active:scale-95 disabled:opacity-35 disabled:cursor-not-allowed"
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
        class="w-10 h-10 sm:w-11 sm:h-11 rounded-full inline-flex items-center justify-center bg-[var(--surface)] hover:bg-[var(--surface-hover)] transition-all active:scale-95 disabled:opacity-35 disabled:cursor-not-allowed"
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
</div>

<section class="hidden md:flex flex-col gap-5">
  <div>
    <button
      type="button"
      class="inline-flex items-center gap-2 px-2.5 py-1.5 -ml-2.5 rounded-full text-[13px] font-semibold text-[var(--text-muted)] hover:text-[var(--text)] hover:bg-[var(--surface)] transition-colors"
      onclick={() => player.goBack()}
    >
      <ArrowLeft size={16} />
      <span>{t("nav.back")}</span>
    </button>
  </div>

  <div class="flex items-end gap-7 lg:gap-8">
    <div class="w-52 h-52 lg:w-56 lg:h-56 rounded-2xl overflow-hidden bg-[var(--surface-panel)] border border-[var(--border-strong)] shadow-hero shrink-0">
      <CoverImage
        class="w-full h-full object-cover rounded-2xl"
        src={coverUrl}
        fallbackSrc={tracks[0]?.cover_large_url ?? tracks[0]?.cover_url}
        alt={title}
        eager={true}
      />
    </div>

    <div class="min-w-0 flex-1 flex flex-col gap-2 pb-1">
      <span class="text-2xs font-bold uppercase tracking-[0.1em] text-[var(--accent-bright)] tabular-nums">
        {isPlaylist ? t("album.badge_playlist") : t("album.badge_album")}{year ? ` · ${year}` : ""}
      </span>

      <h1 class="text-[34px] lg:text-[42px] font-extrabold tracking-[-0.03em] leading-[1.06] text-[var(--text)] text-balance">
        {title}
      </h1>

      {#if loading && tracks.length === 0}
        <div class="h-4 w-48 rounded-md skeleton"></div>
      {:else}
        <div class="flex flex-wrap items-center gap-x-1.5 gap-y-0.5 text-[14px] text-[var(--text-muted)] tabular-nums">
          {#if artistLabel}
            <button
              type="button"
              class="font-semibold text-[var(--text)] hover:text-[var(--accent-bright)] hover:underline transition-colors"
              onclick={() => void player.openArtistByNameOrId(tracks[0]?.artist_id, artistLabel)}
            >
              {artistLabel}
            </button>
            <span aria-hidden="true">·</span>
          {/if}
          <span>{metaText}</span>
        </div>
      {/if}

      {#if description}
        <div class="max-w-2xl pt-0.5">
          <p class="text-[13px] leading-relaxed text-[var(--text-muted)] {descExpanded ? '' : 'line-clamp-2'}">
            {description}
          </p>
          {#if description.length > 120}
            <button
              type="button"
              class="mt-1 text-2xs font-bold uppercase tracking-wider text-[var(--accent-bright)] hover:underline"
              onclick={() => (descExpanded = !descExpanded)}
            >
              {descExpanded ? t("artist.show_less") : t("artist.more")}
            </button>
          {/if}
        </div>
      {/if}

      <div class="flex flex-wrap items-center gap-2.5 pt-2.5">
        <button
          type="button"
          class="inline-flex items-center gap-2 px-6 py-2.5 rounded-full text-[13.5px] font-bold bg-[var(--accent)] hover:bg-[var(--accent-bright)] text-[var(--accent-ink,#ffffff)] shadow-[0_6px_20px_rgba(var(--accent-rgb,16,185,129),0.32)] transition-all active:scale-95 disabled:opacity-40"
          disabled={tracks.length === 0}
          onclick={playAll}
        >
          <Play size={15} fill="currentColor" class="translate-x-[1px]" />
          <span>{t("home.play")}</span>
        </button>

        <button
          type="button"
          class="inline-flex items-center gap-2 px-5 py-2.5 rounded-full text-[13px] font-semibold bg-[var(--surface)] hover:bg-[var(--surface-hover)] text-[var(--text)] transition-colors active:scale-95 disabled:opacity-40"
          disabled={tracks.length === 0}
          onclick={shuffleAll}
        >
          <Shuffle size={15} class="text-[var(--accent-bright)]" />
          <span>{t("player.shuffle")}</span>
        </button>

        <button
          type="button"
          class="inline-flex items-center gap-2 px-4 py-2.5 rounded-full text-[13px] font-semibold bg-[var(--surface)] hover:bg-[var(--surface-hover)] text-[var(--text)] transition-colors active:scale-95 disabled:opacity-40"
          disabled={tracks.length === 0}
          title={t("queue.add")}
          onclick={queueAll}
        >
          <ListPlus size={15} />
          <span>{t("queue.add")}</span>
        </button>

        {#if isPlaylist}
          <button
            type="button"
            class="w-10 h-10 rounded-full inline-flex items-center justify-center transition-colors active:scale-95 disabled:opacity-40 {isSavedToCollection ?'bg-[var(--accent-soft)] text-[var(--accent-bright)]':'bg-[var(--surface)] hover:bg-[var(--surface-hover)] text-[var(--text)]'}"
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

          <button
            type="button"
            class="w-10 h-10 rounded-full inline-flex items-center justify-center bg-[var(--surface)] hover:bg-[var(--surface-hover)] text-[var(--text)] transition-colors active:scale-95 disabled:opacity-40"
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
      </div>
    </div>
  </div>
</section>
