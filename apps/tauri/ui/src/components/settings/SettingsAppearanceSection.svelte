<script lang="ts">
  import { Check, ChevronDown, Globe, Monitor, Moon, Palette, Sparkles, Sun, SunMoon } from "lucide-svelte";
  import { t } from "../../lib/i18n.svelte";
  import { player } from "../../lib/stores/player.svelte";
  import type { AppLanguage, ThemeMode } from "../../lib/types";
  import SegmentedControl, { type SegmentedOption } from "../SegmentedControl.svelte";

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

  let paletteMenuOpen = $state(false);
  let paletteMenuEl = $state<HTMLDivElement | null>(null);
  let activePaletteSwatch = $derived(
    PALETTE_SWATCHES.find((s) => s.id === player.themePalette) ?? PALETTE_SWATCHES[0],
  );

  $effect(() => {
    if (!paletteMenuOpen) return;
    const onPointerDown = (e: PointerEvent) => {
      if (paletteMenuEl && !paletteMenuEl.contains(e.target as Node)) {
        paletteMenuOpen = false;
      }
    };
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") paletteMenuOpen = false;
    };
    window.addEventListener("pointerdown", onPointerDown);
    window.addEventListener("keydown", onKeyDown);
    return () => {
      window.removeEventListener("pointerdown", onPointerDown);
      window.removeEventListener("keydown", onKeyDown);
    };
  });
</script>

<section class="space-y-2.5">
  <h2 class="text-[11px] font-bold uppercase tracking-[0.09em] text-[var(--text-muted)] flex items-center gap-1.5 px-1">
    <Palette size={12} class="text-[var(--accent-bright)]" />
    {t("settings.appearance")}
  </h2>
  <div
    class="rounded-2xl bg-[var(--surface)] border border-[var(--border)] divide-y divide-[var(--border)]"
    style="box-shadow: var(--card-shadow);"
  >
    <div class="p-3.5 sm:p-4 rounded-t-2xl flex flex-col sm:flex-row sm:items-center justify-between gap-3 transition-colors hover:bg-[var(--surface-hover)]/35">
      <div class="flex items-center gap-3 min-w-0">
        <span class="w-9 h-9 rounded-xl bg-[var(--bg)]/60 border border-[var(--border)] inline-flex items-center justify-center text-[var(--accent-bright)] shrink-0">
          <SunMoon size={16} />
        </span>
        <div class="min-w-0">
          <div class="text-[14px] font-semibold leading-snug">{t("settings.theme")}</div>
          <div class="text-[12px] text-[var(--text-muted)]">{t("settings.theme_sub")}</div>
        </div>
      </div>
      <div class="flex sm:justify-end w-full sm:w-auto [&>*]:w-full sm:[&>*]:w-auto [&_button]:flex-1 sm:[&_button]:flex-initial">
        <SegmentedControl
          options={themeOptions}
          value={player.themeMode}
          ariaLabel={t("settings.theme")}
          onchange={(mode) => player.setThemeMode(mode)}
        />
      </div>
    </div>

    <div class="p-3.5 sm:p-4 flex flex-col sm:flex-row sm:items-center justify-between gap-3 transition-colors hover:bg-[var(--surface-hover)]/35">
      <div class="flex items-center gap-3 min-w-0">
        <span class="w-9 h-9 rounded-xl bg-[var(--bg)]/60 border border-[var(--border)] inline-flex items-center justify-center text-[var(--accent-bright)] shrink-0">
          <Palette size={16} />
        </span>
        <div class="min-w-0">
          <div class="text-[14px] font-semibold leading-snug">{t("settings.palette")}</div>
          <div class="text-[12px] text-[var(--text-muted)]">{t("settings.palette_sub")}</div>
        </div>
      </div>
      <div class="relative w-full sm:w-52 shrink-0" bind:this={paletteMenuEl}>
        <button
          type="button"
          class="w-full flex items-center justify-between gap-2.5 px-3 py-2 rounded-xl bg-[var(--bg)]/65 hover:bg-[var(--surface-hover)] border transition-colors text-left {paletteMenuOpen
            ? 'border-[var(--accent-border)]'
            : 'border-[var(--border)]'}"
          aria-haspopup="listbox"
          aria-expanded={paletteMenuOpen}
          aria-label={t("settings.palette")}
          onclick={() => (paletteMenuOpen = !paletteMenuOpen)}
        >
          <span class="flex items-center gap-2.5 min-w-0">
            <span class="flex items-center -space-x-1 shrink-0" aria-hidden="true">
              {#each activePaletteSwatch.colors as col}
                <span
                  class="w-3.5 h-3.5 rounded-full border border-white/25"
                  style="background: {col};"
                ></span>
              {/each}
            </span>
            <span class="text-[13px] font-semibold text-[var(--text)] truncate">
              {t(activePaletteSwatch.labelKey)}
            </span>
          </span>
          <ChevronDown
            size={15}
            class="text-[var(--text-muted)] shrink-0 transition-transform duration-150 {paletteMenuOpen ? 'rotate-180' : ''}"
          />
        </button>

        {#if paletteMenuOpen}
          <div
            role="listbox"
            aria-label={t("settings.palette")}
            class="absolute right-0 left-0 mt-1.5 z-30 rounded-xl bg-[var(--bg-elevated)] border border-[var(--border-strong)] p-1.5 shadow-[0_14px_34px_rgba(0,0,0,0.42)] space-y-0.5"
          >
            {#each PALETTE_SWATCHES as sw (sw.id)}
              {@const active = player.themePalette === sw.id}
              <button
                type="button"
                role="option"
                aria-selected={active}
                class="w-full flex items-center justify-between gap-2.5 px-2.5 py-2 rounded-lg text-left transition-colors {active
                  ? 'bg-[var(--accent-soft)] text-[var(--text)]'
                  : 'hover:bg-[var(--surface-hover)] text-[var(--text-muted)] hover:text-[var(--text)]'}"
                onclick={() => {
                  player.setThemePalette(sw.id);
                  paletteMenuOpen = false;
                }}
              >
                <span class="flex items-center gap-2.5 min-w-0">
                  <span class="flex items-center -space-x-1 shrink-0" aria-hidden="true">
                    {#each sw.colors as col}
                      <span
                        class="w-3.5 h-3.5 rounded-full border border-white/25"
                        style="background: {col};"
                      ></span>
                    {/each}
                  </span>
                  <span class="text-[12.5px] font-semibold truncate">{t(sw.labelKey)}</span>
                </span>
                {#if active}
                  <Check size={14} class="text-[var(--accent-bright)] shrink-0" />
                {/if}
              </button>
            {/each}
          </div>
        {/if}
      </div>
    </div>

    <div class="p-3.5 sm:p-4 flex flex-col sm:flex-row sm:items-center justify-between gap-3 transition-colors hover:bg-[var(--surface-hover)]/35">
      <div class="flex items-center gap-3 min-w-0">
        <span class="w-9 h-9 rounded-xl bg-[var(--bg)]/60 border border-[var(--border)] inline-flex items-center justify-center text-[var(--accent-bright)] shrink-0">
          <Globe size={16} />
        </span>
        <div class="min-w-0">
          <div class="text-[14px] font-semibold leading-snug">{t("settings.language")}</div>
          <div class="text-[12px] text-[var(--text-muted)]">{t("settings.language_sub")}</div>
        </div>
      </div>
      <div class="flex sm:justify-end w-full sm:w-auto [&>*]:w-full sm:[&>*]:w-auto [&_button]:flex-1 sm:[&_button]:flex-initial">
        <SegmentedControl
          options={languageOptions}
          value={player.language}
          ariaLabel={t("settings.language")}
          onchange={(lang) => player.setLanguage(lang)}
        />
      </div>
    </div>

    <div class="p-4 rounded-b-2xl flex items-center justify-between gap-4 transition-colors hover:bg-[var(--surface-hover)]/35">
      <div class="flex items-center gap-3 min-w-0">
        <span class="w-9 h-9 rounded-xl bg-[var(--bg)]/60 border border-[var(--border)] inline-flex items-center justify-center text-[var(--accent-bright)] shrink-0">
          <Sparkles size={16} />
        </span>
        <div class="min-w-0">
          <div class="text-[14px] font-semibold leading-snug">{t("settings.animated_covers")}</div>
          <div class="text-[12px] text-[var(--text-muted)]">{t("settings.animated_covers_sub")}</div>
        </div>
      </div>
      <button
        type="button"
        role="switch"
        aria-checked={player.animatedCoversEnabled}
        aria-label={t("settings.animated_covers")}
        class="w-11 h-6 rounded-full p-0.5 transition-colors shrink-0 {player.animatedCoversEnabled
          ? 'bg-[var(--accent)]'
          : 'bg-[var(--control-track)]'}"
        onclick={() => player.setAnimatedCoversEnabled(!player.animatedCoversEnabled)}
      >
        <span
          class="block w-5 h-5 rounded-full bg-white shadow transition-transform {player.animatedCoversEnabled
            ? 'translate-x-5'
            : 'translate-x-0'}"
        ></span>
      </button>
    </div>
  </div>
</section>
