<script lang="ts">
  import { Globe, Share2, Wifi, X } from "lucide-svelte";
  import { cubicOut } from "svelte/easing";
  import { fly } from "svelte/transition";
  import { t } from "../../lib/i18n.svelte";
  import { device } from "../../lib/stores/device.svelte";
  import { player } from "../../lib/stores/player.svelte";
  import SpinIcon from "../icons/SpinIcon.svelte";
  import ModalSheet from "../ModalSheet.svelte";
  import SegmentedControl, { type SegmentedOption } from "../SegmentedControl.svelte";
  import SpinLocalPane from "./SpinLocalPane.svelte";
  import SpinRemotePane from "./SpinRemotePane.svelte";

  type SpinTab = "local" | "remote";
  let tab = $state<SpinTab>("local");

  let remoteActive = $derived(player.spinStatus.remote_role !== "idle");
  let localActive = $derived(player.spinStatus.local_active);

  $effect(() => {
    if (!player.spinOpen) return;
    if (remoteActive && !localActive) {
      tab = "remote";
    } else if (localActive && !remoteActive) {
      tab = "local";
    }
    void player.refreshSpinStatus();
  });

  let tabOptions = $derived<SegmentedOption<SpinTab>[]>([
    {
      value: "local",
      label: t("spin.tab_local"),
      icon: Wifi,
      disabled: remoteActive,
      title: remoteActive ? t("spin.tab_locked_remote") : undefined,
    },
    {
      value: "remote",
      label: t("spin.tab_remote"),
      icon: Globe,
      disabled: localActive,
      title: localActive ? t("spin.tab_locked_local") : undefined,
    },
  ]);

  let isLive = $derived(player.isSpinActive);

  function portal(node: HTMLElement) {
    document.body.appendChild(node);
    return {
      destroy() {
        node.remove();
      },
    };
  }

  function handleWindowKeydown(e: KeyboardEvent) {
    if (device.isMobile && player.spinOpen && e.key === "Escape") {
      e.preventDefault();
      player.closeSpin();
    }
  }
</script>

<svelte:window onkeydown={handleWindowKeydown} />

{#snippet spinContent()}
  <div class="flex flex-col flex-1 min-h-0 sm:max-h-[calc(100vh-56px)]">
    <!-- Header -->
    <header
      class="shrink-0 flex items-center justify-between gap-3 px-4 py-3 sm:px-5 sm:py-4 border-b border-[var(--border)]"
    >
      <div class="flex items-center gap-2.5 min-w-0">
        <span
          class="w-9 h-9 rounded-xl bg-[var(--gold-soft)] border border-[var(--gold-border)]/45 text-[var(--gold-bright)] inline-flex items-center justify-center shrink-0"
        >
          <SpinIcon size={18} spinning={isLive} />
        </span>
        <div class="min-w-0">
          <div class="flex items-center gap-2 flex-wrap">
            <h2 class="text-[17px] font-extrabold tracking-tight leading-tight">
              {t("spin.title")}
            </h2>
            <span
              class="inline-flex items-center px-1.5 py-0.5 rounded-md text-[10px] font-bold uppercase tracking-wider bg-[var(--surface)] text-[var(--text-muted)] border border-[var(--border)]"
            >
              {t("spin.beta")}
            </span>
            {#if isLive}
              <span
                class="inline-flex items-center gap-1.5 text-[10.5px] font-bold px-2 py-0.5 rounded-full bg-[var(--accent-soft)] text-[var(--accent-bright)] border border-[var(--accent-border)]/50"
              >
                <span class="w-1.5 h-1.5 rounded-full bg-[var(--accent-bright)] animate-pulse"></span>
                {t("spin.live")}
              </span>
            {/if}
          </div>
        </div>
      </div>

      <div class="flex items-center gap-2 shrink-0">
        {#if isLive && player.currentTrack}
          <button
            type="button"
            class="pill-btn !py-1.5 !px-3 text-[12px]"
            title={t("spin.card_title")}
            aria-label={t("spin.card_title")}
            onclick={() => player.openSpinCard()}
          >
            <Share2 size={13} />
            <span>{t("spin.card_btn")}</span>
          </button>
        {/if}
        <button
          type="button"
          class="icon-btn shrink-0 text-[var(--text-muted)] hover:text-[var(--text)]"
          title={t("spin.close")}
          aria-label={t("spin.close")}
          onclick={() => player.closeSpin()}
        >
          <X size={18} />
        </button>
      </div>
    </header>

    <!-- Body -->
    <div class="flex-1 min-h-0 overflow-y-auto scroll-y px-4 py-4 sm:p-5 space-y-4">
      <div class="max-w-[420px] md:max-w-[380px] mx-auto w-full">
        <SegmentedControl
          options={tabOptions}
          value={tab}
          fullWidth={true}
          ariaLabel={t("spin.title")}
          onchange={(v) => (tab = v)}
        />
      </div>

      {#if tab === "local"}
        <SpinLocalPane />
      {:else}
        <SpinRemotePane />
      {/if}
    </div>
  </div>
{/snippet}

{#if player.spinOpen}
  {#if device.isMobile}
    <div
      use:portal
      in:fly={{ y: 36, duration: 200, easing: cubicOut }}
      out:fly={{ y: 24, duration: 140, easing: cubicOut }}
      role="dialog"
      aria-modal="true"
      aria-label={t("spin.title")}
      class="fixed inset-0 z-[90] flex flex-col bg-[var(--bg)] text-[var(--text)] overflow-hidden"
      style="padding-top: var(--safe-top); padding-bottom: var(--safe-bottom);"
    >
      {@render spinContent()}
    </div>
  {:else}
    <ModalSheet
      open={player.spinOpen}
      label={t("spin.title")}
      maxWidth={740}
      onClose={() => player.closeSpin()}
    >
      {@render spinContent()}
    </ModalSheet>
  {/if}
{/if}
