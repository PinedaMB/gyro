<script lang="ts">
  import { AudioLines, FastForward, Music2, Radio, Sparkles } from "lucide-svelte";
  import { t } from "../../lib/i18n.svelte";
  import { device } from "../../lib/stores/device.svelte";
  import { player } from "../../lib/stores/player.svelte";
  import type { AudioQuality } from "../../lib/types";
  import SegmentedControl, { type SegmentedOption } from "../SegmentedControl.svelte";
  import SettingsEqSection from "./SettingsEqSection.svelte";

  let qualityOptions = $derived<SegmentedOption<AudioQuality>[]>([
    { value: "High", label: t("settings.quality_high") },
    { value: "Normal", label: t("settings.quality_normal") },
    { value: "Low", label: t("settings.quality_low") },
  ]);

  let crossfadePct = $derived(Math.round((player.crossfadeSecs / 10) * 100));
</script>

<div class="space-y-6">
  <section class="space-y-2.5">
    <h2 class="text-[11px] font-bold uppercase tracking-[0.09em] text-[var(--text-muted)] flex items-center gap-1.5 px-1">
      <Music2 size={12} class="text-[var(--accent-bright)]" />
      {t("settings.playback")}
    </h2>
    <div
      class="rounded-2xl bg-[var(--surface)] border border-[var(--border)] divide-y divide-[var(--border)]"
      style="box-shadow: var(--card-shadow);"
    >
      <div class="p-3.5 sm:p-4 rounded-t-2xl flex flex-col sm:flex-row sm:items-center justify-between gap-3 transition-colors hover:bg-[var(--surface-hover)]/35">
        <div class="flex items-center gap-3 min-w-0">
          <span class="w-9 h-9 rounded-xl bg-[var(--bg)]/60 border border-[var(--border)] inline-flex items-center justify-center text-[var(--accent-bright)] shrink-0">
            <Music2 size={16} />
          </span>
          <div class="min-w-0">
            <div class="text-[14px] font-semibold leading-snug">{t("settings.audio_quality")}</div>
            <div class="text-[12px] text-[var(--text-muted)]">{t("settings.audio_quality_sub")}</div>
          </div>
        </div>
        <div class="flex sm:justify-end w-full sm:w-auto [&>*]:w-full sm:[&>*]:w-auto [&_button]:flex-1 sm:[&_button]:flex-initial">
          <SegmentedControl
            options={qualityOptions}
            value={player.audioQuality}
            ariaLabel={t("settings.audio_quality")}
            onchange={(q) => player.setAudioQuality(q)}
          />
        </div>
      </div>

      <div class="p-4 flex flex-wrap sm:flex-nowrap items-center justify-between gap-4 transition-colors hover:bg-[var(--surface-hover)]/35">
        <div class="flex items-center gap-3 min-w-0">
          <span class="w-9 h-9 rounded-xl bg-[var(--bg)]/60 border border-[var(--border)] inline-flex items-center justify-center text-[var(--accent-bright)] shrink-0">
            <AudioLines size={16} />
          </span>
          <div class="min-w-0">
            <div class="text-[14px] font-semibold leading-snug">{t("settings.crossfade")}</div>
            <div class="text-[12px] text-[var(--text-muted)] numeric">
              {player.crossfadeSecs === 0
                ? t("settings.crossfade_off")
                : t("settings.crossfade_secs", { secs: player.crossfadeSecs })}
            </div>
          </div>
        </div>
        <input
          class="w-full sm:w-44 !h-1.5 shrink-0"
          type="range"
          min="0"
          max="10"
          step="1"
          value={player.crossfadeSecs}
          aria-label={t("settings.crossfade")}
          style="background: linear-gradient(to right, var(--accent-bright) {crossfadePct}%, var(--control-track) {crossfadePct}%);"
          oninput={(e) => player.setCrossfadeSecs(Number((e.currentTarget as HTMLInputElement).value))}
        />
      </div>

      <div class="p-4 flex items-center justify-between gap-4 transition-colors hover:bg-[var(--surface-hover)]/35">
        <div class="flex items-center gap-3 min-w-0">
          <span class="w-9 h-9 rounded-xl bg-[var(--bg)]/60 border border-[var(--border)] inline-flex items-center justify-center text-[var(--accent-bright)] shrink-0">
            <Sparkles size={16} />
          </span>
          <div class="min-w-0">
            <div class="text-[14px] font-semibold leading-snug">{t("settings.autoplay")}</div>
            <div class="text-[12px] text-[var(--text-muted)]">{t("settings.autoplay_sub")}</div>
          </div>
        </div>
        <button
          type="button"
          role="switch"
          aria-checked={player.autoplayRelated}
          aria-label={t("settings.autoplay")}
          class="w-11 h-6 rounded-full p-0.5 transition-colors shrink-0 {player.autoplayRelated
            ? 'bg-[var(--accent)]'
            : 'bg-[var(--control-track)]'}"
          onclick={() => player.setAutoplay(!player.autoplayRelated)}
        >
          <span
            class="block w-5 h-5 rounded-full bg-white shadow transition-transform {player.autoplayRelated
              ? 'translate-x-5'
              : 'translate-x-0'}"
          ></span>
        </button>
      </div>

      <div class="p-4 flex items-center justify-between gap-4 transition-colors hover:bg-[var(--surface-hover)]/35">
        <div class="flex items-center gap-3 min-w-0">
          <span class="w-9 h-9 rounded-xl bg-[var(--bg)]/60 border border-[var(--border)] inline-flex items-center justify-center text-[var(--accent-bright)] shrink-0">
            <FastForward size={16} />
          </span>
          <div class="min-w-0">
            <div class="text-[14px] font-semibold leading-snug">{t("settings.sponsorblock")}</div>
            <div class="text-[12px] text-[var(--text-muted)]">{t("settings.sponsorblock_sub")}</div>
          </div>
        </div>
        <button
          type="button"
          role="switch"
          aria-checked={player.sponsorBlockEnabled}
          aria-label={t("settings.sponsorblock")}
          class="w-11 h-6 rounded-full p-0.5 transition-colors shrink-0 {player.sponsorBlockEnabled
            ? 'bg-[var(--accent)]'
            : 'bg-[var(--control-track)]'}"
          onclick={() => player.setSponsorBlockEnabled(!player.sponsorBlockEnabled)}
        >
          <span
            class="block w-5 h-5 rounded-full bg-white shadow transition-transform {player.sponsorBlockEnabled
              ? 'translate-x-5'
              : 'translate-x-0'}"
          ></span>
        </button>
      </div>

      {#if !device.isAndroid}
        <div class="p-4 rounded-b-2xl flex items-center justify-between gap-4 transition-colors hover:bg-[var(--surface-hover)]/35">
          <div class="flex items-center gap-3 min-w-0">
            <span class="w-9 h-9 rounded-xl bg-[var(--bg)]/60 border border-[var(--border)] inline-flex items-center justify-center text-[var(--accent-bright)] shrink-0">
              <Radio size={16} />
            </span>
            <div class="min-w-0">
              <div class="text-[14px] font-semibold leading-snug">{t("settings.background")}</div>
              <div class="text-[12px] text-[var(--text-muted)]">{t("settings.background_sub")}</div>
            </div>
          </div>
          <button
            type="button"
            role="switch"
            aria-checked={player.backgroundPlayback}
            aria-label={t("settings.background")}
            class="w-11 h-6 rounded-full p-0.5 transition-colors shrink-0 {player.backgroundPlayback
              ? 'bg-[var(--accent)]'
              : 'bg-[var(--control-track)]'}"
            onclick={() => player.setBackgroundPlayback(!player.backgroundPlayback)}
          >
            <span
              class="block w-5 h-5 rounded-full bg-white shadow transition-transform {player.backgroundPlayback
                ? 'translate-x-5'
                : 'translate-x-0'}"
            ></span>
          </button>
        </div>
      {/if}
    </div>
  </section>

  <SettingsEqSection />
</div>
