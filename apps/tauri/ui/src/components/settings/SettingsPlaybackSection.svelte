<script lang="ts">
  import { AudioLines, FastForward, Music2, Radio, Sparkles } from "lucide-svelte";
  import { t } from "../../lib/i18n.svelte";
  import { device } from "../../lib/stores/device.svelte";
  import { player } from "../../lib/stores/player.svelte";
  import type { AudioQuality } from "../../lib/types";
  import SegmentedControl, { type SegmentedOption } from "../SegmentedControl.svelte";
  import SectionCard from "../ui/SectionCard.svelte";
  import SettingRow from "../ui/SettingRow.svelte";
  import ToggleSwitch from "../ui/ToggleSwitch.svelte";
  import SettingsEqSection from "./SettingsEqSection.svelte";

  let qualityOptions = $derived<SegmentedOption<AudioQuality>[]>([
    { value: "High", label: t("settings.quality_high") },
    { value: "Normal", label: t("settings.quality_normal") },
    { value: "Low", label: t("settings.quality_low") },
  ]);

  let crossfadePct = $derived(Math.round((player.crossfadeSecs / 10) * 100));
</script>

<div class="space-y-6">
  <SectionCard title={t("settings.playback")}>
    {#snippet icon()}
      <Music2 size={12} />
    {/snippet}

    <SettingRow
      title={t("settings.audio_quality")}
      subtitle={t("settings.audio_quality_sub")}
      stackOnMobile={true}
    >
      {#snippet icon()}
        <Music2 size={16} />
      {/snippet}
      {#snippet control()}
        <div class="flex sm:justify-end w-full sm:w-auto [&>*]:w-full sm:[&>*]:w-auto [&_button]:flex-1 sm:[&_button]:flex-initial">
          <SegmentedControl
            options={qualityOptions}
            value={player.audioQuality}
            ariaLabel={t("settings.audio_quality")}
            onchange={(q) => player.setAudioQuality(q)}
          />
        </div>
      {/snippet}
    </SettingRow>

    <SettingRow
      title={t("settings.crossfade")}
      subtitle={player.crossfadeSecs === 0
        ? t("settings.crossfade_off")
        : t("settings.crossfade_secs", { secs: player.crossfadeSecs })}
      subtitleNumeric={true}
      titleFor="settings-crossfade"
      stackOnMobile={true}
    >
      {#snippet icon()}
        <AudioLines size={16} />
      {/snippet}
      {#snippet control()}
        <input
          id="settings-crossfade"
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
      {/snippet}
    </SettingRow>

    <SettingRow
      title={t("settings.autoplay")}
      subtitle={t("settings.autoplay_sub")}
      titleFor="settings-autoplay"
    >
      {#snippet icon()}
        <Sparkles size={16} />
      {/snippet}
      {#snippet control()}
        <ToggleSwitch
          id="settings-autoplay"
          checked={player.autoplayRelated}
          ariaLabel={t("settings.autoplay")}
          onchange={(next) => player.setAutoplay(next)}
        />
      {/snippet}
    </SettingRow>

    <SettingRow
      title={t("settings.sponsorblock")}
      subtitle={t("settings.sponsorblock_sub")}
      titleFor="settings-sponsorblock"
    >
      {#snippet icon()}
        <FastForward size={16} />
      {/snippet}
      {#snippet control()}
        <ToggleSwitch
          id="settings-sponsorblock"
          checked={player.sponsorBlockEnabled}
          ariaLabel={t("settings.sponsorblock")}
          onchange={(next) => player.setSponsorBlockEnabled(next)}
        />
      {/snippet}
    </SettingRow>

    {#if !device.isAndroid}
      <SettingRow
        title={t("settings.background")}
        subtitle={t("settings.background_sub")}
        titleFor="settings-background"
      >
        {#snippet icon()}
          <Radio size={16} />
        {/snippet}
        {#snippet control()}
          <ToggleSwitch
            id="settings-background"
            checked={player.backgroundPlayback}
            ariaLabel={t("settings.background")}
            onchange={(next) => player.setBackgroundPlayback(next)}
          />
        {/snippet}
      </SettingRow>
    {/if}
  </SectionCard>

  <SettingsEqSection />
</div>
