<script lang="ts">
  import { Compass, Home, Library } from "lucide-svelte";
  import { t } from "../lib/i18n.svelte";
  import { player } from "../lib/stores/player.svelte";

  let isSettings = $derived(player.activeView.kind === "settings");
  let homeActive = $derived(!isSettings && player.activeTab === "home");
  let exploreActive = $derived(!isSettings && player.activeTab === "explore");
  let collectionActive = $derived(!isSettings && player.activeTab === "collection");
</script>

<nav
  class="md:hidden relative z-30 shrink-0 min-h-[calc(3.75rem+var(--safe-bottom))] grid grid-cols-3 bg-[var(--bg-elevated)] border-t border-[var(--border)] px-2"
  style="padding-bottom: var(--safe-bottom);"
  aria-label={t("a11y.mobile_nav")}
>
  <button
    type="button"
    aria-current={homeActive ? "page" : undefined}
    class="flex flex-col items-center justify-center gap-0.5 min-h-[52px] py-1.5 text-[11px] font-semibold transition-colors {homeActive
      ? 'text-[var(--accent-bright)]'
      : 'text-[var(--text-muted)]'}"
    onclick={() => player.navigateTab("home")}
  >
    <span
      aria-hidden="true"
      class="inline-flex items-center justify-center w-14 h-7 rounded-full transition-colors {homeActive
        ? 'bg-[var(--accent-soft)]'
        : ''}"
    >
      <Home size={19} />
    </span>
    <span>{t("nav.home")}</span>
  </button>

  <button
    type="button"
    aria-current={exploreActive ? "page" : undefined}
    class="flex flex-col items-center justify-center gap-0.5 min-h-[52px] py-1.5 text-[11px] font-semibold transition-colors {exploreActive
      ? 'text-[var(--accent-bright)]'
      : 'text-[var(--text-muted)]'}"
    onclick={() => player.navigateTab("explore")}
  >
    <span
      aria-hidden="true"
      class="inline-flex items-center justify-center w-14 h-7 rounded-full transition-colors {exploreActive
        ? 'bg-[var(--accent-soft)]'
        : ''}"
    >
      <Compass size={19} />
    </span>
    <span>{t("nav.explore")}</span>
  </button>

  <button
    type="button"
    aria-current={collectionActive ? "page" : undefined}
    class="flex flex-col items-center justify-center gap-0.5 min-h-[52px] py-1.5 text-[11px] font-semibold transition-colors {collectionActive
      ? 'text-[var(--accent-bright)]'
      : 'text-[var(--text-muted)]'}"
    onclick={() => player.navigateTab("collection")}
  >
    <span
      aria-hidden="true"
      class="inline-flex items-center justify-center w-14 h-7 rounded-full transition-colors {collectionActive
        ? 'bg-[var(--accent-soft)]'
        : ''}"
    >
      <Library size={19} />
    </span>
    <span>{t("nav.collection")}</span>
  </button>
</nav>
