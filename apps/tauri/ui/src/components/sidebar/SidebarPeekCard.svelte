<script lang="ts">
  import { ChevronUp, ListMusic, MessageSquareQuote, Sparkles } from "lucide-svelte";
  import { untrack } from "svelte";
  import { t } from "../../lib/i18n.svelte";
  import { parsePlainStanzas } from "../../lib/lyricsFormat";
  import { player } from "../../lib/stores/player.svelte";
  import { formatDuration } from "../../lib/types";
  import CoverImage from "../CoverImage.svelte";

  type PeekTab = "lyrics" | "queue" | "related";

  interface Props {
    onExpand: (tab: PeekTab) => void;
  }

  let { onExpand }: Props = $props();

  let peekTab = $state<PeekTab>("lyrics");
  let userPickedForTrackId = $state<string | null>(null);

  let plainLines = $derived.by(() => {
    if (player.lyrics.type !== "Plain") return [];
    const parsed = parsePlainStanzas(player.lyrics.text);
    return parsed.selectable.filter(Boolean);
  });

  let syncedLines = $derived(
    player.lyrics.type === "Synced" ? player.lyrics.lines : [],
  );

  let hasLyrics = $derived(syncedLines.length > 0 || plainLines.length > 0);

  let previewSyncedWindow = $derived.by(() => {
    if (syncedLines.length === 0) return [];
    const active = player.activeLyricIndex ?? -1;
    const start = active <= 0 ? 0 : Math.max(0, Math.min(active - 1, syncedLines.length - 4));
    return syncedLines.slice(start, start + 4).map((line, idx) => ({
      text: line.text,
      index: start + idx,
      isActive: start + idx === active,
    }));
  });

  let upNextTracks = $derived.by(() => {
    const idx = player.currentIndex ?? -1;
    const upcoming = player.queue.slice(idx + 1, idx + 4);
    if (upcoming.length > 0) return upcoming;
    if (player.queue.length === 0) return [];
    const start = Math.max(0, Math.min(idx, player.queue.length - 1));
    return player.queue.slice(start, start + 3);
  });

  let relatedTracks = $derived(
    player.relatedFeed?.tracks.slice(0, 3) ?? [],
  );

  $effect(() => {
    const trackId = player.currentTrack?.id ?? null;
    if (userPickedForTrackId !== trackId) {
      if (player.videoMode) {
        peekTab = "queue";
      } else if (!player.lyricsLoading && !hasLyrics) {
        peekTab = "queue";
      } else if (hasLyrics) {
        peekTab = "lyrics";
      }
    }
  });

  $effect(() => {
    if (peekTab === "related" && player.currentTrack?.id && !player.isOffline && !player.relatedFeed && !player.relatedLoading) {
      untrack(() => {
        void player.loadRelatedForCurrent();
      });
    }
  });

  function selectTab(tab: PeekTab) {
    if (tab === "lyrics" && player.videoMode) return;
    peekTab = tab;
    userPickedForTrackId = player.currentTrack?.id ?? null;
  }
</script>

<div class="w-full rounded-2xl bg-[var(--surface-panel)] shadow-card overflow-hidden">
  <div class="flex items-center justify-between gap-1.5 px-3 pt-2.5 pb-2 border-b border-[var(--border-hairline)]">
    <div class="flex items-center gap-1 min-w-0">
      <button
        type="button"
        disabled={player.videoMode}
        class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full text-[12px] font-semibold transition-all duration-[120ms] ease-out active:scale-[0.97] disabled:opacity-35 {peekTab === 'lyrics'
          ? 'bg-[var(--accent-soft)] text-[var(--accent-bright)]'
          : 'text-[var(--text-muted)] hover:bg-[var(--surface)] hover:text-[var(--text)]'}"
        onclick={() => selectTab("lyrics")}
      >
        <MessageSquareQuote size={13} />
        <span>{t("player.tab_lyrics")}</span>
      </button>

      <button
        type="button"
        class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full text-[12px] font-semibold transition-all duration-[120ms] ease-out active:scale-[0.97] {peekTab === 'queue'
          ? 'bg-[var(--accent-soft)] text-[var(--accent-bright)]'
          : 'text-[var(--text-muted)] hover:bg-[var(--surface)] hover:text-[var(--text)]'}"
        onclick={() => selectTab("queue")}
      >
        <ListMusic size={13} />
        <span>{t("player.tab_queue")}</span>
      </button>

      <button
        type="button"
        class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full text-[12px] font-semibold transition-all duration-[120ms] ease-out active:scale-[0.97] {peekTab === 'related'
          ? 'bg-[var(--accent-soft)] text-[var(--accent-bright)]'
          : 'text-[var(--text-muted)] hover:bg-[var(--surface)] hover:text-[var(--text)]'}"
        onclick={() => selectTab("related")}
      >
        <Sparkles size={13} />
        <span>{t("player.tab_related")}</span>
      </button>
    </div>

    <button
      type="button"
      class="icon-btn w-7 h-7 shrink-0 text-[var(--text-muted)] hover:text-[var(--text)]"
      title={t("artist.more")}
      aria-label={t("artist.more")}
      onclick={() => onExpand(peekTab)}
    >
      <ChevronUp size={16} />
    </button>
  </div>

  <button
    type="button"
    class="w-full text-left px-4 py-3.5 hover:bg-[var(--surface)]/50 transition-colors duration-[120ms] ease-out"
    onclick={() => onExpand(peekTab)}
  >
    {#if peekTab === "lyrics"}
      {#if player.lyricsLoading}
        <div class="space-y-2 py-0.5 animate-pulse">
          <div class="h-3.5 w-3/4 rounded bg-[var(--skeleton)]"></div>
          <div class="h-3.5 w-5/6 rounded bg-[var(--skeleton)]"></div>
          <div class="h-3.5 w-2/3 rounded bg-[var(--skeleton-soft)]"></div>
        </div>
      {:else if previewSyncedWindow.length > 0}
        <div class="space-y-1.5">
          {#each previewSyncedWindow as line (line.index)}
            <p
              class="leading-snug truncate transition-colors duration-200 {line.isActive
                ? 'text-[14px] font-bold text-[var(--text)]'
                : 'text-[13px] font-medium text-[var(--text-muted)]/60'}"
            >
              {line.text || "♪"}
            </p>
          {/each}
        </div>
      {:else if plainLines.length > 0}
        <div class="space-y-1.5">
          {#each plainLines.slice(0, 4) as line, i (i)}
            <p class="text-[13px] font-medium leading-snug text-[var(--text-muted)] truncate">
              {line}
            </p>
          {/each}
        </div>
      {:else}
        <p class="text-[12.5px] text-[var(--text-muted)] py-1">
          {player.currentTrack ? t("lyrics.none_track") : t("lyrics.none_idle")}
        </p>
      {/if}
    {:else if peekTab === "queue"}
      {#if upNextTracks.length > 0}
        <div class="space-y-2">
          {#each upNextTracks as tr, i (tr.id + ":" + i)}
            <div class="flex items-center gap-2.5 min-w-0">
              <CoverImage
                class="w-8 h-8 rounded-[7px] shrink-0"
                src={player.trackCoverUrl(tr, false)}
                fallbackSrc={player.offlineCoverUrl(tr.id)}
                alt=""
              />
              <div class="min-w-0 flex-1">
                <div class="text-[12.5px] font-semibold text-[var(--text)] truncate leading-tight">
                  {tr.title}
                </div>
                <div class="text-2xs text-[var(--text-muted)] truncate">
                  {tr.artist}
                </div>
              </div>
              {#if tr.duration_secs}
                <span class="font-mono text-2xs text-[var(--text-muted)] tabular-nums shrink-0">
                  {formatDuration(tr.duration_secs)}
                </span>
              {/if}
            </div>
          {/each}
        </div>
      {:else}
        <p class="text-[12.5px] text-[var(--text-muted)] py-1">
          {t("queue.empty")}
        </p>
      {/if}
    {:else}
      {#if player.relatedLoading}
        <div class="space-y-2 py-0.5 animate-pulse">
          <div class="h-8 w-full rounded-lg bg-[var(--skeleton-soft)]"></div>
          <div class="h-8 w-full rounded-lg bg-[var(--skeleton-soft)]"></div>
        </div>
      {:else if relatedTracks.length > 0}
        <div class="space-y-2">
          {#each relatedTracks as tr, i (tr.id + ":" + i)}
            <div class="flex items-center gap-2.5 min-w-0">
              <CoverImage
                class="w-8 h-8 rounded-[7px] shrink-0"
                src={player.trackCoverUrl(tr, false)}
                fallbackSrc={player.offlineCoverUrl(tr.id)}
                alt=""
              />
              <div class="min-w-0 flex-1">
                <div class="text-[12.5px] font-semibold text-[var(--text)] truncate leading-tight">
                  {tr.title}
                </div>
                <div class="text-2xs text-[var(--text-muted)] truncate">
                  {tr.artist}
                </div>
              </div>
            </div>
          {/each}
        </div>
      {:else}
        <p class="text-[12.5px] text-[var(--text-muted)] py-1">
          {t("related.empty")}
        </p>
      {/if}
    {/if}
  </button>
</div>
