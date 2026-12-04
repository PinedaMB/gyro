<script lang="ts">
  import { ListMusic, PartyPopper, Pause, Play, Shuffle } from "lucide-svelte";
  import { t } from "../../lib/i18n.svelte";
  import { player } from "../../lib/stores/player.svelte";
  import { formatDuration } from "../../lib/types";
  import CoverImage from "../CoverImage.svelte";
  import SpinIcon from "../icons/SpinIcon.svelte";

  interface Props {
    editorial?: boolean;
  }

  let { editorial = false }: Props = $props();

  let track = $derived(player.currentTrack);
  let spinLive = $derived(
    player.spinStatus.local_active || player.spinStatus.remote_role !== "idle",
  );
  let isHomeVisible = $derived(player.activeView.kind === "home");
  let displayPos = $derived(isHomeVisible ? player.positionSecs : 0);
  let progressRatio = $derived(
    isHomeVisible && player.durationSecs > 0
      ? Math.max(0, Math.min(1, player.positionSecs / player.durationSecs))
      : 0,
  );
  let sourceLabel = $derived(
    player.sourceName && player.sourceName !== "Not playing"
      ? player.sourceName
      : track?.artist ?? "",
  );
</script>

{#if track}
  {#if editorial}
    <section class="hidden md:flex flex-col gap-3 w-full">
      <div class="flex items-baseline justify-between gap-2">
        <h2 class="section-title">
          {player.isPlaying ? t("home.continue_playing") : t("home.continue_listening")}
        </h2>
        {#if player.durationSecs > 0}
          <span class="font-mono text-[12px] text-[var(--text-muted)] tabular-nums">
            {formatDuration(displayPos)} / {formatDuration(player.durationSecs)}
          </span>
        {/if}
      </div>

      <article
        class="flex-1 rounded-2xl bg-[var(--surface-panel)] overflow-hidden flex flex-col justify-between transition-colors"
        style="background: linear-gradient(145deg, rgba(var(--ambient-rgb), calc(var(--ambient-card-a) * 0.72)), var(--surface-panel) 58%); box-shadow: var(--card-shadow);"
      >
        <div class="p-5 flex flex-col justify-between gap-5 flex-1">
          <div class="flex items-start gap-5">
            <button
              type="button"
              class="relative shrink-0 group rounded-xl overflow-hidden focus-visible:outline-2 focus-visible:outline-[var(--accent-bright)] shadow-sm"
              aria-label={player.isPlaying ? t("player.paused") : t("home.continue_resume")}
              onclick={() => void player.togglePlay()}
            >
              <CoverImage
                class="track-cover !w-28 !h-28 xl:!w-32 xl:!h-32 !rounded-xl"
                src={player.trackCoverUrl(track, false)}
                fallbackSrc={player.offlineCoverUrl(track.id)}
                alt={track.title}
              />
              <span
                class="absolute inset-0 bg-black/35 opacity-0 group-hover:opacity-100 transition-opacity inline-flex items-center justify-center text-white"
              >
                {#if player.isPlaying}
                  <Pause size={24} fill="currentColor" />
                {:else}
                  <Play size={24} fill="currentColor" class="translate-x-[1px]" />
                {/if}
              </span>
            </button>

            <div class="min-w-0 flex-1 pt-1 flex flex-col gap-1">
              <span class="inline-flex items-center gap-1.5 text-[11px] font-bold uppercase tracking-[0.08em] text-[var(--accent-bright)]">
                {#if player.isPlaying}
                  <span class="w-1.5 h-1.5 rounded-full bg-[var(--accent-bright)] animate-pulse"></span>
                {/if}
                {sourceLabel && sourceLabel !== track.artist && sourceLabel !== track.title
                  ? sourceLabel
                  : player.isPlaying
                    ? t("home.continue_playing")
                    : t("home.continue_listening")}
              </span>
              <h3 class="text-[20px] xl:text-[22px] font-bold tracking-[-0.02em] leading-snug line-clamp-2">
                {track.title}
              </h3>
              <p class="text-[14px] text-[var(--text-muted)] truncate">
                {track.artist}
              </p>
            </div>
          </div>

          <div class="flex items-center justify-between gap-2.5 flex-wrap pt-1">
            <div class="flex items-center gap-2">
              <button
                type="button"
                class="inline-flex items-center gap-2 px-5 py-2.5 rounded-full text-[13px] font-bold bg-[var(--accent)] hover:bg-[var(--accent-bright)] text-[var(--accent-ink,#ffffff)] transition-all active:scale-95"
                onclick={() => void player.togglePlay()}
              >
                {#if player.isPlaying}
                  <Pause size={15} fill="currentColor" />
                  <span>{t("player.paused")}</span>
                {:else}
                  <Play size={15} fill="currentColor" class="translate-x-[1px]" />
                  <span>{t("home.continue_resume")}</span>
                {/if}
              </button>

              <button
                type="button"
                class="inline-flex items-center gap-1.5 px-4 py-2.5 rounded-full text-[12.5px] font-semibold transition-colors active:scale-95 {player.shuffle
                  ? 'bg-[var(--accent-soft)] text-[var(--accent-bright)]'
                  : 'bg-[var(--surface)] hover:bg-[var(--surface-hover)] text-[var(--text)]'}"
                aria-pressed={player.shuffle}
                title={t("player.shuffle")}
                onclick={() => player.toggleShuffle()}
              >
                <Shuffle size={14} class="text-[var(--accent-bright)]" />
                <span>{t("player.shuffle")}</span>
              </button>

              <button
                type="button"
                class="inline-flex items-center gap-1.5 px-3.5 py-2.5 rounded-full text-[12.5px] font-semibold bg-[var(--surface)] hover:bg-[var(--surface-hover)] text-[var(--text)] transition-colors active:scale-95"
                title={t("player.tab_queue")}
                onclick={() => player.openPlayerSheet()}
              >
                <ListMusic size={14} class="text-[var(--text-muted)]" />
                <span>{t("player.tab_queue")}</span>
              </button>
            </div>
          </div>
        </div>

        {#if player.durationSecs > 0}
          <div class="h-[3px] w-full bg-[var(--control-track)]/60 overflow-hidden">
            <div
              class="h-full w-full bg-[var(--accent-bright)] origin-left transition-transform duration-300 ease-linear"
              style="transform: scaleX({progressRatio});"
            ></div>
          </div>
        {/if}
      </article>
    </section>
  {:else}
  <section
    class="hidden md:block mb-5 rounded-2xl bg-[var(--surface-panel)] overflow-hidden transition-colors"
    style="background: linear-gradient(135deg, rgba(var(--ambient-rgb), var(--ambient-card-a)), var(--surface-panel) 62%); box-shadow: var(--card-shadow);"
  >
    <div class="flex items-center gap-3 p-3 sm:px-4 sm:py-3.5">
      <button
        type="button"
        class="relative shrink-0 group rounded-xl overflow-hidden focus-visible:outline-2 focus-visible:outline-[var(--accent-bright)]"
        aria-label={player.isPlaying ? t("player.paused") : t("home.continue_resume")}
        onclick={() => void player.togglePlay()}
      >
        <CoverImage
          class="track-cover !w-12 !h-12 sm:!w-14 sm:!h-14 !rounded-xl"
          src={player.trackCoverUrl(track, false)}
          fallbackSrc={player.offlineCoverUrl(track.id)}
          alt={track.title}
        />
        <span
          class="absolute inset-0 bg-black/40 opacity-0 group-hover:opacity-100 transition-opacity inline-flex items-center justify-center text-white"
        >
          {#if player.isPlaying}
            <Pause size={18} fill="currentColor" />
          {:else}
            <Play size={18} fill="currentColor" class="translate-x-[1px]" />
          {/if}
        </span>
      </button>

      <div class="min-w-0 flex-1">
        <div class="flex items-center gap-2">
          <span class="inline-flex items-center gap-1.5 text-[10.5px] font-extrabold uppercase tracking-[0.09em] text-[var(--accent-bright)]">
            {#if player.isPlaying}
              <span class="w-1.5 h-1.5 rounded-full bg-[var(--accent-bright)] animate-pulse"></span>
              {t("home.continue_playing")}
            {:else}
              {t("home.continue_listening")}
            {/if}
          </span>
          {#if player.durationSecs > 0}
            <span class="text-[11px] text-[var(--text-muted)] numeric">
              {formatDuration(displayPos)} / {formatDuration(player.durationSecs)}
            </span>
          {/if}
        </div>
        <strong class="block text-[14.5px] sm:text-[15.5px] font-extrabold truncate leading-snug mt-0.5">
          {track.title}
        </strong>
        <span class="block text-[12px] text-[var(--text-muted)] truncate">
          {track.artist}{sourceLabel && sourceLabel !== track.artist ? ` · ${sourceLabel}` : ""}
        </span>
      </div>

      <div class="flex items-center gap-1.5 shrink-0">
        <button
          type="button"
          class="hidden sm:inline-flex items-center gap-1.5 h-9 px-3 rounded-full text-[12px] font-semibold bg-[var(--surface)] hover:bg-[var(--surface-hover)] border border-[var(--border)] text-[var(--text)] transition-colors active:scale-95"
          title={t("header.party_mode")}
          onclick={() => player.openPartyMode()}
        >
          <PartyPopper size={14} class="text-[var(--accent-bright)]" />
          <span>{t("party.badge")}</span>
        </button>

        {#if !player.isOffline || spinLive}
          <button
            type="button"
            class="hidden md:inline-flex items-center gap-1.5 h-9 px-3 rounded-full text-[12px] font-semibold border transition-colors active:scale-95 {spinLive
              ? 'bg-[var(--accent-soft)] border-[var(--accent-border)] text-[var(--accent-bright)]'
              : 'bg-[var(--surface)] hover:bg-[var(--surface-hover)] border-[var(--border)] text-[var(--text)]'}"
            title={t("header.spin_mode")}
            onclick={() => (player.spinOpen = true)}
          >
            <SpinIcon size={14} spinning={spinLive} />
            <span>SPIN</span>
          </button>
        {/if}

        <button
          type="button"
          class="w-10 h-10 rounded-full inline-flex items-center justify-center bg-[var(--accent)] hover:bg-[var(--accent-bright)] text-white shadow-[0_6px_18px_rgba(16,185,129,0.34)] transition-[transform,background-color] active:scale-95"
          title={player.isPlaying ? t("player.paused") : t("home.continue_resume")}
          aria-label={player.isPlaying ? t("player.paused") : t("home.continue_resume")}
          onclick={() => void player.togglePlay()}
        >
          {#if player.isPlaying}
            <Pause size={17} fill="currentColor" />
          {:else}
            <Play size={17} fill="currentColor" class="translate-x-[1px]" />
          {/if}
        </button>
      </div>
    </div>

    {#if player.durationSecs > 0}
      <div class="h-[3px] w-full bg-[var(--control-track)]/70 overflow-hidden">
        <div
          class="h-full w-full bg-[var(--accent-bright)] origin-left transition-transform duration-300 ease-linear"
          style="transform: scaleX({progressRatio});"
        ></div>
      </div>
    {/if}
  </section>
  {/if}
{/if}
