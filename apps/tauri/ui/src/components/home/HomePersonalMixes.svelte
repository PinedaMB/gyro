<script lang="ts">
  import { Heart, Play, Radio, Sparkles } from "lucide-svelte";
  import { api, isTauriRuntime } from "../../lib/api";
  import { t } from "../../lib/i18n.svelte";
  import { player } from "../../lib/stores/player.svelte";
  import type { Track } from "../../lib/types";

  interface PersonalMix {
    key: string;
    title: string;
    subtitle: string;
    seed: Track;
    color: string;
    icon: "heart" | "radio" | "sparkles";
  }

  let loadingKey = $state<string | null>(null);

  let mixes = $derived.by<PersonalMix[]>(() => {
    const out: PersonalMix[] = [];
    const usedIds = new Set<string>();

    // 1. Favorites Mix
    if (player.favorites.length > 0) {
      const seed = player.favorites[0];
      usedIds.add(seed.id);
      out.push({
        key: "favorites",
        title: t("home.mix_favorites"),
        subtitle: t("home.mix_favorites_sub"),
        seed,
        color: "#e11d48",
        icon: "heart",
      });
    }

    // 2. Top Artist Mix (most frequent artist across recent + favorites)
    const pool = [...player.recentTracks, ...player.favorites];
    if (pool.length > 0) {
      const counts = new Map<string, { count: number; track: Track }>();
      for (const tr of pool) {
        const key = tr.artist.split(",")[0]?.trim() || tr.artist;
        if (!key) continue;
        const prev = counts.get(key);
        if (prev) prev.count += 1;
        else counts.set(key, { count: 1, track: tr });
      }
      const best = [...counts.entries()].sort((a, b) => b[1].count - a[1].count)[0];
      if (best) {
        const [artistName, { track }] = best;
        if (!usedIds.has(track.id) || out.length === 0) {
          usedIds.add(track.id);
          out.push({
            key: `artist:${artistName}`,
            title: t("home.mix_artist", { artist: artistName }),
            subtitle: t("home.mix_artist_sub", { artist: artistName }),
            seed: track,
            color: "#7c3aed",
            icon: "radio",
          });
        }
      }
    }

    // 3. Discovery Mix (another recent track not used yet)
    const discoverySeed = player.recentTracks.find((tr) => !usedIds.has(tr.id));
    if (discoverySeed) {
      out.push({
        key: `discovery:${discoverySeed.id}`,
        title: t("home.mix_discovery"),
        subtitle: t("home.mix_discovery_sub"),
        seed: discoverySeed,
        color: "#0ea5e9",
        icon: "sparkles",
      });
    }

    return out;
  });

  async function startMix(mix: PersonalMix) {
    if (!isTauriRuntime() || loadingKey || player.isOffline) return;
    loadingKey = mix.key;
    try {
      const radio = await api.getRadioTracks(mix.seed.id);
      const unique = radio.filter((tr) => tr.id !== mix.seed.id);
      const list = [mix.seed, ...unique];
      player.replaceQueueAndPlay(list, 0, mix.title);
    } catch (err) {
      player.showToast(String(err));
    } finally {
      loadingKey = null;
    }
  }
</script>

{#if mixes.length > 0}
  <section class="mt-8 flex flex-col gap-3">
    <h2 class="section-title">{t("home.made_for_you")}</h2>
    <div
      class="grid gap-3.5 {mixes.length <= 2
        ? 'grid-cols-1 sm:grid-cols-2'
        : 'grid-cols-1 sm:grid-cols-2 lg:grid-cols-3'}"
    >
      {#each mixes as mix, idx (mix.key)}
        {@const bgUrl = mix.seed.cover_large_url || mix.seed.cover_url}
        {@const isFeatured = idx === 0}
        <button
          type="button"
          disabled={loadingKey !== null}
          class="group relative overflow-hidden rounded-2xl p-4 sm:p-5 text-left flex flex-col justify-between gap-4 bg-[var(--surface-panel)] hover:bg-[var(--surface-hover)] transition-all duration-200 hover:-translate-y-0.5"
          style="box-shadow: var(--card-shadow);"
          onclick={() => void startMix(mix)}
        >
          <div class="flex items-start justify-between gap-3">
            <div class="w-14 h-14 rounded-xl overflow-hidden bg-[var(--surface)] shadow-sm shrink-0 flex items-center justify-center">
              {#if bgUrl}
                <img
                  src={bgUrl}
                  alt=""
                  loading="lazy"
                  decoding="async"
                  referrerpolicy="no-referrer"
                  class="w-full h-full object-cover transition-transform duration-300 group-hover:scale-105"
                />
              {:else if mix.icon === "heart"}
                <Heart size={20} class="text-[var(--accent-bright)]" fill="currentColor" />
              {:else if mix.icon === "radio"}
                <Radio size={20} class="text-[var(--accent-bright)]" />
              {:else}
                <Sparkles size={20} class="text-[var(--accent-bright)]" />
              {/if}
            </div>

            <span
              class="w-10 h-10 rounded-full inline-flex items-center justify-center shrink-0 shadow-sm transition-transform duration-150 group-hover:scale-105 active:scale-95 {isFeatured
                ? 'bg-[var(--accent)] text-[var(--accent-ink,#ffffff)]'
                : 'bg-[var(--text)] text-[var(--bg)]'}"
            >
              {#if loadingKey === mix.key}
                <span class="w-4 h-4 rounded-full border-2 border-current/30 border-t-current animate-spin"></span>
              {:else}
                <Play size={16} fill="currentColor" class="translate-x-[1px]" />
              {/if}
            </span>
          </div>

          <div class="min-w-0">
            <span
              class="block text-[10.5px] font-bold uppercase tracking-[0.09em] {isFeatured
                ? 'text-[var(--accent-bright)]'
                : 'text-[var(--text-muted)]'}"
            >
              Mix
            </span>
            <strong class="block text-[15.5px] font-bold tracking-[-0.015em] leading-snug text-[var(--text)] truncate mt-0.5">
              {mix.title}
            </strong>
            <span class="block text-[12.5px] text-[var(--text-muted)] line-clamp-2 leading-snug mt-0.5">
              {mix.subtitle}
            </span>
          </div>
        </button>
      {/each}
    </div>
  </section>
{/if}
