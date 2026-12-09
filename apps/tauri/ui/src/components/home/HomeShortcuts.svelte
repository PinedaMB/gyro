<script lang="ts">
  import { CheckCircle2, Heart, Play } from "lucide-svelte";
  import { t } from "../../lib/i18n.svelte";
  import { player } from "../../lib/stores/player.svelte";
  import type { Track, UserPlaylist } from "../../lib/types";
  import PlaylistIcon from "../collection/PlaylistIcon.svelte";

  type ShortcutItem =
    | { kind: "favorites"; tracks: Track[] }
    | { kind: "playlist"; playlist: UserPlaylist };

  let items = $derived.by<ShortcutItem[]>(() => {
    const out: ShortcutItem[] = [];
    if (player.favorites.length > 0) {
      out.push({ kind: "favorites", tracks: player.favorites });
    }
    for (const pl of player.sortedUserPlaylists) {
      if (out.length >= 6) break;
      out.push({ kind: "playlist", playlist: pl });
    }
    return out;
  });

  function isAllDownloaded(tracks: Track[]): boolean {
    return tracks.length > 0 && tracks.every((tr) => player.isTrackDownloaded(tr.id));
  }
</script>

{#if items.length > 0}
  <section class="grid grid-cols-2 lg:grid-cols-3 gap-2.5 mb-5 md:mb-6">
    {#each items as item (item.kind === "favorites" ? "fav" : item.playlist.id)}
      {#if item.kind === "favorites"}
        <div
          role="button"
          tabindex="0"
          class="group flex items-center gap-3 p-2.5 rounded-2xl bg-[var(--surface-panel)] hover:bg-[var(--surface-hover)] cursor-pointer transition-all duration-150 hover:-translate-y-0.5"
          style="box-shadow: var(--card-shadow);"
          onclick={() => player.openLocalPlaylist("favorites")}
          onkeydown={(e) => e.key === "Enter" && player.openLocalPlaylist("favorites")}
        >
          <span
            class="w-11 h-11 rounded-xl shrink-0 inline-flex items-center justify-center text-[var(--accent-ink,#ffffff)] shadow-sm"
            style="background: linear-gradient(135deg, var(--accent-bright), var(--accent));"
          >
            <Heart size={19} fill="currentColor" />
          </span>
          <div class="min-w-0 flex-1 py-1.5">
            <div class="flex items-center gap-1">
              <strong class="text-[13px] sm:text-[13.5px] font-bold truncate">{t("collection.favorites")}</strong>
              {#if isAllDownloaded(item.tracks)}
                <CheckCircle2 size={12} class="text-[var(--accent-bright)] shrink-0" />
              {/if}
            </div>
            <span class="block text-[11.5px] text-[var(--text-muted)] truncate">
              {item.tracks.length === 1
                ? t("collection.song_one")
                : t("collection.song_many", { count: item.tracks.length })}
            </span>
          </div>
          <button
            type="button"
            class="w-7 h-7 sm:w-8 sm:h-8 rounded-full inline-flex items-center justify-center shrink-0 bg-[var(--accent)] text-[var(--accent-ink)] opacity-100 sm:opacity-0 sm:group-hover:opacity-100 focus-visible:opacity-100 shadow-md transition-all active:scale-95"
            title={t("home.play")}
            onclick={(e) => {
              e.stopPropagation();
              player.replaceQueueAndPlay(item.tracks, 0, t("collection.favorites"));
            }}
          >
            <Play size={13} fill="currentColor" class="translate-x-[1px]" />
          </button>
        </div>
      {:else}
        {@const pl = item.playlist}
        {@const accent = pl.color_hex || "#10b981"}
        <div
          role="button"
          tabindex="0"
          class="group flex items-center gap-3 p-2.5 rounded-2xl bg-[var(--surface-panel)] hover:bg-[var(--surface-hover)] cursor-pointer transition-all duration-150 hover:-translate-y-0.5"
          style="box-shadow: var(--card-shadow);"
          onclick={() => player.openLocalPlaylist(pl.id)}
          onkeydown={(e) => e.key === "Enter" && player.openLocalPlaylist(pl.id)}
        >
          <span
            class="w-11 h-11 rounded-xl shrink-0 inline-flex items-center justify-center text-white overflow-hidden shadow-sm"
            style="background: {accent};"
          >
            {#if pl.cover_path}
              <img src={pl.cover_path} alt={pl.name} class="w-full h-full object-cover" />
            {:else}
              <PlaylistIcon name={pl.icon_name} size={20} />
            {/if}
          </span>
          <div class="min-w-0 flex-1 py-1.5">
            <div class="flex items-center gap-1">
              <strong class="text-[13px] sm:text-[13.5px] font-bold truncate">{pl.name}</strong>
              {#if isAllDownloaded(pl.tracks)}
                <CheckCircle2 size={12} class="text-[var(--accent-bright)] shrink-0" />
              {/if}
            </div>
            <span class="block text-[11.5px] text-[var(--text-muted)] truncate">
              {pl.tracks.length === 1
                ? t("collection.song_one")
                : t("collection.song_many", { count: pl.tracks.length })}
            </span>
          </div>
          {#if pl.tracks.length > 0}
            <button
              type="button"
              class="w-7 h-7 sm:w-8 sm:h-8 rounded-full inline-flex items-center justify-center shrink-0 bg-[var(--accent)] text-[var(--accent-ink)] opacity-100 sm:opacity-0 sm:group-hover:opacity-100 focus-visible:opacity-100 shadow-md transition-all active:scale-95"
              title={t("home.play")}
              onclick={(e) => {
                e.stopPropagation();
                player.replaceQueueAndPlay(pl.tracks, 0, pl.name);
              }}
            >
              <Play size={13} fill="currentColor" class="translate-x-[1px]" />
            </button>
          {/if}
        </div>
      {/if}
    {/each}
  </section>
{/if}
