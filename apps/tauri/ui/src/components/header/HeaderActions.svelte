<script lang="ts">
  import { PanelRight, PartyPopper, Search, Settings } from "lucide-svelte";
  import { t } from "../../lib/i18n.svelte";
  import { player } from "../../lib/stores/player.svelte";
  import SpinIcon from "../icons/SpinIcon.svelte";
  import WindowControls from "./WindowControls.svelte";

  let spinLive = $derived(player.isSpinActive);
  let spinTitle = $derived.by(() => {
    if (player.isSpinGuest) {
      return t("header.spin_mode_guest", { host: player.spinRemoteConn.hostName || "Host" });
    }
    if (player.isSpinHost) {
      return t("header.spin_mode_host");
    }
    return t("header.spin_mode");
  });
</script>

<div class="justify-self-end flex items-center gap-2 shrink-0">
  <button
    type="button"
    disabled={player.isOffline}
    class="icon-btn !w-9 !h-9 md:hidden"
    title={t("header.search_placeholder")}
    aria-label={t("header.search_placeholder")}
    onclick={() => player.openSearch()}
  >
    <Search size={19} />
  </button>

  <!-- Mode pills group -->
  <div class="flex items-center gap-1.5 sm:gap-2">
    <button
      type="button"
      disabled={player.isOffline && !spinLive}
      class="relative inline-flex items-center justify-center gap-1.5 h-9 md:h-8 px-2.5 md:px-3 rounded-full text-[12.5px] font-semibold border transition-[transform,background-color,border-color,color] active:scale-95 disabled:opacity-45 disabled:cursor-not-allowed {player.spinOpen ||
      spinLive
        ? 'bg-[var(--accent-soft)] border-[var(--accent-border)] text-[var(--accent-bright)]'
        : 'bg-[var(--surface)] hover:bg-[var(--surface-hover)] border-[var(--border)] hover:border-[var(--border-strong)] text-[var(--text)]'}"
      title={spinTitle}
      aria-label={spinTitle}
      aria-pressed={player.spinOpen}
      onclick={() => player.toggleSpin()}
    >
      <SpinIcon size={15} spinning={spinLive} />
      <span class="hidden min-[380px]:inline">SPIN</span>
      {#if spinLive}
        <span
          class="w-2 h-2 rounded-full bg-[var(--gold-bright)] ring-2 ring-[var(--bg-elevated)] absolute -top-0.5 -right-0.5 animate-pulse"
        ></span>
      {/if}
    </button>

    <button
      type="button"
      disabled={player.videoMode}
      class="hidden md:inline-flex items-center justify-center gap-1.5 h-8 px-2.5 lg:px-3 rounded-full text-[12.5px] font-semibold border transition-[transform,background-color,border-color,color] active:scale-95 disabled:opacity-45 disabled:cursor-not-allowed {player.partyMode
        ? 'bg-[var(--accent-soft)] border-[var(--accent-border)] text-[var(--accent-bright)]'
        : 'bg-[var(--surface)] hover:bg-[var(--surface-hover)] border-[var(--border)] hover:border-[var(--border-strong)] text-[var(--text)]'}"
      title={t("header.party_mode")}
      aria-label={t("header.party_mode")}
      aria-pressed={player.partyMode}
      onclick={() => player.togglePartyMode()}
    >
      <PartyPopper size={14} class={player.partyMode ? "" : "text-[var(--accent-bright)]"} />
      <span class="hidden lg:inline">{t("header.party_short")}</span>
    </button>
  </div>

  <!-- Settings shortcut stays in mobile header; desktop moved to NavSidebar footer -->
  <button
    type="button"
    class="icon-btn !w-9 !h-9 md:hidden"
    class:active={player.activeView.kind === "settings"}
    title={t("header.settings")}
    aria-label={t("header.settings")}
    aria-current={player.activeView.kind === "settings" ? "page" : undefined}
    onclick={() => player.openSettings()}
  >
    <Settings size={18} />
  </button>

  <span class="hidden md:block w-px h-4 bg-[var(--border-strong)]/60 mx-0.5" aria-hidden="true"></span>

  <button
    type="button"
    class="hidden md:inline-flex items-center justify-center w-8 h-8 rounded-lg border transition-[transform,background-color,border-color,color] active:scale-95 {player.sidebarOpen
      ? 'bg-[var(--accent-soft)] border-[var(--accent-border)]/60 text-[var(--accent-bright)]'
      : 'bg-transparent border-transparent text-[var(--text-muted)] hover:text-[var(--text)] hover:bg-[var(--surface-hover)]'}"
    title={t("header.toggle_sidebar")}
    aria-label={t("header.toggle_sidebar")}
    aria-expanded={player.sidebarOpen}
    onclick={() => {
      player.togglePlayerSheet();
    }}
  >
    <PanelRight size={17} />
  </button>

  <WindowControls />
</div>
