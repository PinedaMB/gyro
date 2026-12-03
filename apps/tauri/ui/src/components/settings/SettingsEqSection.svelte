<script lang="ts">
  import { Sliders, Volume2 } from "lucide-svelte";
  import { EQ_LABELS, type EqPresetId } from "../../lib/equalizer";
  import { t } from "../../lib/i18n.svelte";
  import { player } from "../../lib/stores/player.svelte";
  import SectionCard from "../ui/SectionCard.svelte";
  import SettingRow from "../ui/SettingRow.svelte";
  import ToggleSwitch from "../ui/ToggleSwitch.svelte";

  const eqPresetList: { id: Exclude<EqPresetId, "custom">; key: Parameters<typeof t>[0] }[] = [
    { id: "flat", key: "eq.preset_flat" },
    { id: "bass", key: "eq.preset_bass" },
    { id: "vocal", key: "eq.preset_vocal" },
    { id: "rock", key: "eq.preset_rock" },
    { id: "pop", key: "eq.preset_pop" },
    { id: "electronic", key: "eq.preset_electronic" },
    { id: "acoustic", key: "eq.preset_acoustic" },
  ];
</script>

<SectionCard title={t("eq.title")}>
  {#snippet icon()}
    <Sliders size={12} />
  {/snippet}

  <SettingRow title={t("eq.enable")} subtitle={t("eq.enable_sub")} titleFor="settings-eq-enable">
    {#snippet icon()}
      <Sliders size={16} />
    {/snippet}
    {#snippet control()}
      <ToggleSwitch
        id="settings-eq-enable"
        checked={player.eqSettings.enabled}
        ariaLabel={t("eq.enable")}
        onchange={(next) => player.setEqEnabled(next)}
      />
    {/snippet}
  </SettingRow>

  {#if player.eqSettings.enabled}
    <div class="p-4 space-y-4 bg-[var(--bg)]/25">
      <div class="flex flex-wrap gap-1.5">
        {#each eqPresetList as preset (preset.id)}
          <button
            type="button"
            class="px-3 py-1 rounded-full text-[12px] font-semibold border transition-colors {player.eqSettings.preset === preset.id
              ? 'bg-[var(--accent-soft)] text-[var(--accent-bright)] border-[var(--accent-border)]'
              : 'bg-[var(--surface)] border-[var(--border)] text-[var(--text-muted)] hover:text-[var(--text)]'}"
            onclick={() => player.setEqPreset(preset.id)}
          >
            {t(preset.key)}
          </button>
        {/each}
      </div>

      <div class="space-y-2.5">
        {#each EQ_LABELS as label, idx (label)}
          {@const db = player.eqSettings.bands[idx]}
          {@const pct = Math.round(((db + 12) / 24) * 100)}
          <div class="flex items-center gap-3">
            <span class="w-14 text-[12px] font-semibold text-[var(--text-muted)] numeric shrink-0">
              {label}
            </span>
            <input
              type="range"
              min="-12"
              max="12"
              step="1"
              value={db}
              aria-label={label}
              class="flex-1 !h-1.5"
              style="background: linear-gradient(to right, var(--accent-bright) {pct}%, var(--control-track) {pct}%);"
              oninput={(e) => player.setEqBand(idx, Number((e.currentTarget as HTMLInputElement).value))}
            />
            <span class="w-12 text-right text-[12px] font-bold numeric shrink-0 {db !== 0 ? 'text-[var(--accent-bright)]' : 'text-[var(--text-muted)]'}">
              {db > 0 ? `+${db}` : db} dB
            </span>
          </div>
        {/each}
      </div>
    </div>
  {/if}

  <SettingRow title={t("eq.normalize")} subtitle={t("eq.normalize_sub")} titleFor="settings-eq-normalize">
    {#snippet icon()}
      <Volume2 size={16} />
    {/snippet}
    {#snippet control()}
      <ToggleSwitch
        id="settings-eq-normalize"
        checked={player.eqSettings.normalize}
        ariaLabel={t("eq.normalize")}
        onchange={(next) => player.setEqNormalize(next)}
      />
    {/snippet}
  </SettingRow>
</SectionCard>
