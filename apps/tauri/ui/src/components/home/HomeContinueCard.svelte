<script lang="ts">
  import { PartyPopper, Pause, Play } from "lucide-svelte";
  import { t } from "../../lib/i18n.svelte";
  import { player } from "../../lib/stores/player.svelte";
  import { formatDuration } from "../../lib/types";
  import CoverImage from "../CoverImage.svelte";
  import SpinIcon from "../icons/SpinIcon.svelte";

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
  <section
    class="hidden md:block mb-5 rounded-2xl border border-[var(--border)] bg-[var(--card-bg)] overflow-hidden transition-colors"
    style="background: linear-gradient(135deg, rgba(var(--ambient-rgb), var(--ambient-card-a)), var(--card-bg) 62%); box-shadow: var(--card-shadow);"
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
