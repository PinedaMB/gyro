<script lang="ts">
  import { Globe, Monitor, Moon, Palette, Sparkles, Sun, SunMoon } from "lucide-svelte";
  import { t } from "../../lib/i18n.svelte";
  import { player } from "../../lib/stores/player.svelte";
  import type { AppLanguage, ThemeMode, ThemePalette } from "../../lib/types";
  import SegmentedControl, { type SegmentedOption } from "../SegmentedControl.svelte";
  import SelectDropdown, { type SelectOption } from "../SelectDropdown.svelte";
  import SectionCard from "../ui/SectionCard.svelte";
  import SettingRow from "../ui/SettingRow.svelte";
  import ToggleSwitch from "../ui/ToggleSwitch.svelte";

  let themeOptions = $derived<SegmentedOption<ThemeMode>[]>([
    { value: "system", label: t("settings.theme_system"), icon: Monitor },
    { value: "dark", label: t("settings.theme_dark"), icon: Moon },
    { value: "light", label: t("settings.theme_light"), icon: Sun },
  ]);

  let languageOptions = $derived<SegmentedOption<AppLanguage>[]>([
    { value: "Auto", label: t("settings.lang_auto") },
    { value: "Es", label: "Español" },
    { value: "En", label: "English" },
  ]);

  const PALETTE_SWATCHES = [
    { id: "gyro", labelKey: "settings.palette_gyro", colors: ["#131218", "#1e1c26", "#10b981"] },
    { id: "amoled", labelKey: "settings.palette_amoled", colors: ["#000000", "#101014", "#10b981"] },
    { id: "catppuccin", labelKey: "settings.palette_catppuccin", colors: ["#1e1e2e", "#28283d", "#cba6f7"] },
    { id: "nord", labelKey: "settings.palette_nord", colors: ["#2e3440", "#3b4252", "#88c0d0"] },
    { id: "rose-pine", labelKey: "settings.palette_rose_pine", colors: ["#1b131a", "#f8b4cc", "#f48fb1"] },
    { id: "tokyo-night", labelKey: "settings.palette_tokyo_night", colors: ["#1a1b26", "#24283b", "#7aa2f7"] },
    { id: "gruvbox", labelKey: "settings.palette_gruvbox", colors: ["#282828", "#3c3836", "#fe8019"] },
  ] as const;

  type PaletteOption = SelectOption & { colors: readonly string[] };
  let paletteOptions = $derived<PaletteOption[]>(
    PALETTE_SWATCHES.map((sw) => ({
      value: sw.id,
      label: t(sw.labelKey),
      colors: sw.colors,
    })),
  );
</script>

<SectionCard title={t("settings.appearance")} overflowHidden={false}>
  {#snippet icon()}
    <Palette size={12} />
  {/snippet}

  <SettingRow title={t("settings.theme")} subtitle={t("settings.theme_sub")} stackOnMobile={true}>
    {#snippet icon()}
      <SunMoon size={16} />
    {/snippet}
    {#snippet control()}
      <div class="flex sm:justify-end w-full sm:w-auto [&>*]:w-full sm:[&>*]:w-auto [&_button]:flex-1 sm:[&_button]:flex-initial">
        <SegmentedControl
          options={themeOptions}
          value={player.themeMode}
          ariaLabel={t("settings.theme")}
          onchange={(mode) => player.setThemeMode(mode)}
        />
      </div>
    {/snippet}
  </SettingRow>

  <SettingRow title={t("settings.palette")} subtitle={t("settings.palette_sub")} stackOnMobile={true}>
    {#snippet icon()}
      <Palette size={16} />
    {/snippet}
    {#snippet control()}
      <div class="w-full sm:w-52">
        <SelectDropdown
          variant="field"
          align="stretch"
          value={player.themePalette}
          options={paletteOptions}
          ariaLabel={t("settings.palette")}
          onChange={(val) => player.setThemePalette(val as ThemePalette)}
        >
          {#snippet triggerContent(opt)}
            <span class="flex items-center gap-2.5 min-w-0 flex-1">
              <span class="flex items-center -space-x-1 shrink-0" aria-hidden="true">
                {#each opt.colors as col}
                  <span
                    class="w-3.5 h-3.5 rounded-full border border-[var(--border-strong)]"
                    style="background: {col};"
                  ></span>
                {/each}
              </span>
              <span class="text-[13px] font-semibold text-[var(--text)] truncate">
                {opt.label}
              </span>
            </span>
          {/snippet}
          {#snippet optionContent(opt)}
            <span class="flex items-center gap-2.5 min-w-0">
              <span class="flex items-center -space-x-1 shrink-0" aria-hidden="true">
                {#each opt.colors as col}
                  <span
                    class="w-3.5 h-3.5 rounded-full border border-[var(--border-strong)]"
                    style="background: {col};"
                  ></span>
                {/each}
              </span>
              <span class="font-semibold truncate">{opt.label}</span>
            </span>
          {/snippet}
        </SelectDropdown>
      </div>
    {/snippet}
  </SettingRow>

  <SettingRow title={t("settings.language")} subtitle={t("settings.language_sub")} stackOnMobile={true}>
    {#snippet icon()}
      <Globe size={16} />
    {/snippet}
    {#snippet control()}
      <div class="flex sm:justify-end w-full sm:w-auto [&>*]:w-full sm:[&>*]:w-auto [&_button]:flex-1 sm:[&_button]:flex-initial">
        <SegmentedControl
          options={languageOptions}
          value={player.language}
          ariaLabel={t("settings.language")}
          onchange={(lang) => player.setLanguage(lang)}
        />
      </div>
    {/snippet}
  </SettingRow>

  <SettingRow
    title={t("settings.animated_covers")}
    subtitle={t("settings.animated_covers_sub")}
    titleFor="settings-animated-covers"
  >
    {#snippet icon()}
      <Sparkles size={16} />
    {/snippet}
    {#snippet control()}
      <ToggleSwitch
        id="settings-animated-covers"
        checked={player.animatedCoversEnabled}
        ariaLabel={t("settings.animated_covers")}
        onchange={(next) => player.setAnimatedCoversEnabled(next)}
      />
    {/snippet}
  </SettingRow>
</SectionCard>
