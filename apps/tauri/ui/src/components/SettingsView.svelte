<script lang="ts">
  import {
    ArrowLeft,
    ChevronRight,
    HardDrive,
    Info,
    Music2,
    Palette,
    Plug,
    Radio,
    Search,
    X,
  } from "lucide-svelte";
  import { api, isTauriRuntime } from "../lib/api";
  import { t } from "../lib/i18n.svelte";
  import { player } from "../lib/stores/player.svelte";
  import { updater } from "../lib/stores/updater.svelte";
  import type { SettingsSection, ThemePalette } from "../lib/types";
  import SettingsAboutSection from "./settings/SettingsAboutSection.svelte";
  import SettingsAppearanceSection from "./settings/SettingsAppearanceSection.svelte";
  import SettingsIntegrationsSection from "./settings/SettingsIntegrationsSection.svelte";
  import SettingsPlaybackSection from "./settings/SettingsPlaybackSection.svelte";
  import SettingsSpinProfileSection from "./settings/SettingsSpinProfileSection.svelte";
  import SettingsStorageSection from "./settings/SettingsStorageSection.svelte";
  import SpinAvatar from "./spin/SpinAvatar.svelte";

  let cacheBytes = $state(0);
  let downloadsBytes = $state(0);
  let searchQuery = $state("");

  $effect(() => {
    if (player.activeView.kind === "settings" && isTauriRuntime()) {
      void api.getCacheBytes().then((b) => (cacheBytes = b)).catch(() => {});
      void api.getDownloadsBytes().then((b) => (downloadsBytes = b)).catch(() => {});
    }
  });

  async function clearCache() {
    if (!isTauriRuntime()) return;
    await api.clearAudioCache();
    cacheBytes = 0;
    player.showToast(t("settings.cache_cleared"));
  }

  async function clearDownloads() {
    if (!isTauriRuntime()) return;
    try {
      await player.clearAllDownloads();
      downloadsBytes = 0;
      player.showToast(t("offline.downloads_removed"));
    } catch (err) {
      player.showToast(String(err));
    }
  }

  let routeSection = $derived<SettingsSection | undefined>(
    player.activeView.kind === "settings" ? player.activeView.section : undefined,
  );

  let desktopSection = $derived<SettingsSection>(routeSection ?? "appearance");

  let spinConfigured = $derived(
    Boolean(player.spinAvatar) || player.spinDisplayName.trim().length > 0,
  );

  let themeSummary = $derived(
    player.themeMode === "dark"
      ? t("settings.theme_dark")
      : player.themeMode === "light"
        ? t("settings.theme_light")
        : t("settings.theme_system"),
  );

  const PALETTE_LABEL_KEYS: Record<ThemePalette, Parameters<typeof t>[0]> = {
    gyro: "settings.palette_gyro",
    amoled: "settings.palette_amoled",
    catppuccin: "settings.palette_catppuccin",
    nord: "settings.palette_nord",
    "rose-pine": "settings.palette_rose_pine",
    "tokyo-night": "settings.palette_tokyo_night",
    gruvbox: "settings.palette_gruvbox",
  };

  let paletteSummary = $derived(t(PALETTE_LABEL_KEYS[player.themePalette] ?? "settings.palette_gyro"));

  let qualitySummary = $derived(
    player.audioQuality === "High"
      ? t("settings.quality_high")
      : player.audioQuality === "Low"
        ? t("settings.quality_low")
        : t("settings.quality_normal"),
  );

  let activeIntegrationsCount = $derived(
    (player.integrations.discordRpcEnabled ? 1 : 0) +
      (player.integrations.listenBrainzEnabled ? 1 : 0) +
      (player.integrations.lastFmEnabled ? 1 : 0),
  );

  let integrationsSummary = $derived(
    activeIntegrationsCount === 0
      ? t("settings.summary_integrations_none")
      : activeIntegrationsCount === 1
        ? t("settings.summary_integrations_one")
        : t("settings.summary_integrations_count", { count: activeIntegrationsCount }),
  );

  let cacheMb = $derived((cacheBytes / (1024 * 1024)).toFixed(0));
  let downloadsMb = $derived((downloadsBytes / (1024 * 1024)).toFixed(0));

  interface CategoryItem {
    id: SettingsSection;
    title: string;
    summary: string;
    keywords: string;
    icon: typeof Palette;
    badge?: "dot" | "update" | null;
  }

  let categories = $derived<CategoryItem[]>([
    {
      id: "spin",
      title: t("settings.spin_profile"),
      summary: player.spinDisplayName.trim() || t("settings.summary_spin_empty"),
      keywords: "spin profile perfil avatar photo foto name nombre",
      icon: Radio,
      badge: !spinConfigured ? "dot" : null,
    },
    {
      id: "appearance",
      title: t("settings.appearance"),
      summary: `${themeSummary} · ${paletteSummary}`,
      keywords: "theme tema dark oscuro light claro system palette paleta color language idioma animated covers portadas",
      icon: Palette,
    },
    {
      id: "audio",
      title: t("settings.audio_section"),
      summary: `${qualitySummary}${player.eqSettings.enabled ? ` · ${t("settings.summary_eq_on")}` : ""}`,
      keywords: "audio quality calidad crossfade autoplay sponsorblock background eq equalizer ecualizador bass normalize",
      icon: Music2,
    },
    {
      id: "integrations",
      title: t("settings.integrations"),
      summary: integrationsSummary,
      keywords: "discord rpc listenbrainz lastfm scrobble token api key",
      icon: Plug,
    },
    {
      id: "storage",
      title: t("settings.storage"),
      summary: t("settings.summary_storage", { cache: cacheMb, downloads: downloadsMb }),
      keywords: "cache caché downloads descargas offline search history historial backup respaldo export import json",
      icon: HardDrive,
    },
    {
      id: "about",
      title: t("settings.about"),
      summary:
        updater.status === "available" && updater.latestVersion
          ? t("settings.summary_update", { version: updater.latestVersion })
          : `v${updater.currentVersion}`,
      keywords: "about acerca version updater actualizar changelog github license",
      icon: Info,
      badge: updater.status === "available" ? "update" : null,
    },
  ]);

  let normalizedQuery = $derived(searchQuery.trim().toLowerCase());
  let filteredCategories = $derived(
    normalizedQuery
      ? categories.filter(
          (cat) =>
            cat.title.toLowerCase().includes(normalizedQuery) ||
            cat.summary.toLowerCase().includes(normalizedQuery) ||
            cat.keywords.toLowerCase().includes(normalizedQuery),
        )
      : categories,
  );

  let effectiveDesktopSection = $derived.by(() => {
    if (
      normalizedQuery &&
      filteredCategories.length > 0 &&
      !filteredCategories.some((c) => c.id === desktopSection)
    ) {
      return filteredCategories[0].id;
    }
    return desktopSection;
  });

  let activeMobileCategory = $derived(
    routeSection ? (categories.find((c) => c.id === routeSection) ?? null) : null,
  );

  let mobileBottomSpace = $derived(
    player.isSpinActive || (!player.sidebarOpen && Boolean(player.currentTrack))
      ? "!pb-24 md:!pb-28"
      : "!pb-10 md:!pb-28",
  );
</script>

<div class="page-clamp !max-w-[960px] space-y-5 {mobileBottomSpace}">
  <!-- Header -->
  <header class="flex items-center justify-between gap-3">
    <div class="flex items-center gap-3 min-w-0">
      <button
        type="button"
        class="w-9 h-9 rounded-full inline-flex items-center justify-center text-[var(--text-muted)] hover:text-[var(--text)] bg-[var(--surface)] hover:bg-[var(--surface-hover)] border border-[var(--border)] transition-all active:scale-95 shrink-0"
        title={t("nav.back")}
        aria-label={t("nav.back")}
        onclick={() => player.goBack()}
      >
        <ArrowLeft size={16} />
      </button>
      <div class="min-w-0">
        {#if activeMobileCategory}
          <div class="md:hidden">
            <div class="text-[11px] font-semibold uppercase tracking-wider text-[var(--text-muted)] leading-none">
              {t("settings.title")}
            </div>
            <h1 class="text-[21px] font-extrabold tracking-[-0.02em] leading-tight truncate mt-0.5">
              {activeMobileCategory.title}
            </h1>
          </div>
          <h1 class="hidden md:block text-[28px] font-extrabold tracking-[-0.025em] leading-tight">
            {t("settings.title")}
          </h1>
        {:else}
          <h1 class="text-[24px] sm:text-[28px] font-extrabold tracking-[-0.025em] leading-tight">
            {t("settings.title")}
          </h1>
        {/if}
      </div>
    </div>

    <button
      type="button"
      class="px-2.5 py-1 rounded-full text-[11px] font-bold numeric shrink-0 transition-colors {updater.status === 'available'
        ? 'bg-[var(--accent-soft)] border border-[var(--accent-border)] text-[var(--accent-bright)]'
        : 'bg-[var(--surface)] border border-[var(--border)] text-[var(--text-muted)]'}"
      onclick={() => {
        const isDesktop = typeof window !== "undefined" && window.innerWidth >= 768;
        player.openSettingsSection("about", !isDesktop);
      }}
    >
      Gyro v{updater.currentVersion}
    </button>
  </header>

  <!-- Quick search bar (always visible on desktop and on mobile index) -->
  <div class={activeMobileCategory ? "hidden md:block" : ""}>
    <div class="flex items-center gap-2 px-3 py-2 rounded-2xl bg-[var(--surface)] border border-[var(--border)] focus-within:border-[var(--accent-border)] transition-colors">
      <Search size={15} class="text-[var(--text-muted)] shrink-0" />
      <input
        type="search"
        bind:value={searchQuery}
        placeholder={t("settings.search_placeholder")}
        aria-label={t("settings.search_placeholder")}
        class="flex-1 min-w-0 bg-transparent text-[13.5px] text-[var(--text)] placeholder:text-[var(--text-muted)]/65 outline-none"
      />
      {#if searchQuery}
        <button
          type="button"
          class="icon-btn !w-6 !h-6 text-[var(--text-muted)] hover:text-[var(--text)] shrink-0"
          title={t("header.clear")}
          aria-label={t("header.clear")}
          onclick={() => (searchQuery = "")}
        >
          <X size={13} />
        </button>
      {/if}
    </div>
  </div>

  <!-- MOBILE: Index list (when no sub-section) OR focused sub-section -->
  <div class="md:hidden space-y-4">
    {#if activeMobileCategory}
      {#if activeMobileCategory.id === "spin"}
        <SettingsSpinProfileSection />
      {:else if activeMobileCategory.id === "appearance"}
        <SettingsAppearanceSection />
      {:else if activeMobileCategory.id === "audio"}
        <SettingsPlaybackSection />
      {:else if activeMobileCategory.id === "integrations"}
        <SettingsIntegrationsSection />
      {:else if activeMobileCategory.id === "storage"}
        <SettingsStorageSection
          {cacheBytes}
          {downloadsBytes}
          onClearCache={clearCache}
          onClearDownloads={clearDownloads}
        />
      {:else if activeMobileCategory.id === "about"}
        <SettingsAboutSection />
      {/if}
    {:else if filteredCategories.length === 0}
      <div class="rounded-2xl bg-[var(--surface)] border border-[var(--border)] p-8 text-center text-[13px] text-[var(--text-muted)]">
        {t("settings.search_empty", { query: searchQuery.trim() })}
      </div>
    {:else}
      <nav aria-label={t("settings.categories_label")} class="rounded-2xl bg-[var(--surface)] border border-[var(--border)] divide-y divide-[var(--border)] overflow-hidden" style="box-shadow: var(--card-shadow);">
        {#each filteredCategories as cat (cat.id)}
          {@const Icon = cat.icon}
          <button
            type="button"
            class="w-full min-h-[62px] px-3.5 py-3 flex items-center justify-between gap-3 text-left hover:bg-[var(--surface-hover)]/60 active:bg-[var(--surface-hover)] transition-colors"
            onclick={() => {
              searchQuery = "";
              player.openSettingsSection(cat.id, true);
            }}
          >
            <div class="flex items-center gap-3 min-w-0 flex-1">
              {#if cat.id === "spin" && spinConfigured}
                <SpinAvatar
                  src={player.spinAvatar}
                  name={player.spinDisplayName || "?"}
                  size="sm"
                />
              {:else}
                <span class="w-9 h-9 rounded-xl bg-[var(--bg)]/60 border border-[var(--border)] inline-flex items-center justify-center text-[var(--accent-bright)] shrink-0">
                  <Icon size={17} />
                </span>
              {/if}
              <div class="min-w-0 flex-1">
                <div class="flex items-center gap-2">
                  <span class="text-[14.5px] font-semibold leading-snug truncate">
                    {cat.title}
                  </span>
                  {#if cat.badge === "update"}
                    <span class="w-2 h-2 rounded-full bg-[var(--accent-bright)] shrink-0"></span>
                  {:else if cat.badge === "dot"}
                    <span class="w-2 h-2 rounded-full bg-[var(--gold-bright)] shrink-0"></span>
                  {/if}
                </div>
                <div class="text-[12px] text-[var(--text-muted)] truncate mt-0.5">
                  {cat.summary}
                </div>
              </div>
            </div>
            <ChevronRight size={17} class="text-[var(--text-muted)]/70 shrink-0" />
          </button>
        {/each}
      </nav>
    {/if}
  </div>

  <!-- DESKTOP: Master-Detail (Category rail on the left + Detail pane on the right) -->
  <div class="hidden md:grid md:grid-cols-[248px_minmax(0,1fr)] md:gap-6 md:items-start">
    <nav
      aria-label={t("settings.categories_label")}
      class="sticky top-4 rounded-2xl bg-[var(--surface)] border border-[var(--border)] p-1.5 space-y-1"
      style="box-shadow: var(--card-shadow);"
    >
      {#if filteredCategories.length === 0}
        <p class="px-3 py-4 text-[12px] text-[var(--text-muted)] text-center">
          {t("settings.search_empty", { query: searchQuery.trim() })}
        </p>
      {:else}
        {#each filteredCategories as cat (cat.id)}
          {@const Icon = cat.icon}
          {@const active = effectiveDesktopSection === cat.id}
          <button
            type="button"
            class="w-full px-3 py-2.5 rounded-xl flex items-center gap-3 text-left transition-colors border {active
              ? 'bg-[var(--accent-soft)] border-[var(--accent-border)]/50 text-[var(--text)]'
              : 'border-transparent hover:bg-[var(--surface-hover)]/70 text-[var(--text-muted)] hover:text-[var(--text)]'}"
            onclick={() => player.openSettingsSection(cat.id, false)}
          >
            {#if cat.id === "spin" && spinConfigured}
              <SpinAvatar
                src={player.spinAvatar}
                name={player.spinDisplayName || "?"}
                size="sm"
              />
            {:else}
              <span
                class="w-8 h-8 rounded-xl inline-flex items-center justify-center shrink-0 {active
                  ? 'bg-[var(--accent)]/15 text-[var(--accent-bright)]'
                  : 'bg-[var(--bg)]/55 text-[var(--text-muted)]'}"
              >
                <Icon size={16} />
              </span>
            {/if}
            <div class="min-w-0 flex-1">
              <div class="flex items-center gap-1.5">
                <span class="text-[13.5px] font-semibold truncate">{cat.title}</span>
                {#if cat.badge === "update"}
                  <span class="w-1.5 h-1.5 rounded-full bg-[var(--accent-bright)] shrink-0"></span>
                {:else if cat.badge === "dot"}
                  <span class="w-1.5 h-1.5 rounded-full bg-[var(--gold-bright)] shrink-0"></span>
                {/if}
              </div>
              <div class="text-[11px] text-[var(--text-muted)] truncate mt-0.5">
                {cat.summary}
              </div>
            </div>
          </button>
        {/each}
      {/if}
    </nav>

    <div class="min-w-0">
      {#if effectiveDesktopSection === "spin"}
        <SettingsSpinProfileSection />
      {:else if effectiveDesktopSection === "appearance"}
        <SettingsAppearanceSection />
      {:else if effectiveDesktopSection === "audio"}
        <SettingsPlaybackSection />
      {:else if effectiveDesktopSection === "integrations"}
        <SettingsIntegrationsSection />
      {:else if effectiveDesktopSection === "storage"}
        <SettingsStorageSection
          {cacheBytes}
          {downloadsBytes}
          onClearCache={clearCache}
          onClearDownloads={clearDownloads}
        />
      {:else if effectiveDesktopSection === "about"}
        <SettingsAboutSection />
      {/if}
    </div>
  </div>
</div>
