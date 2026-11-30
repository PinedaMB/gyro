<script lang="ts">
  import { Globe, Wifi, X } from "lucide-svelte";
  import { t } from "../../lib/i18n.svelte";
  import { player } from "../../lib/stores/player.svelte";
  import SpinIcon from "../icons/SpinIcon.svelte";
  import ModalSheet from "../ModalSheet.svelte";
  import SegmentedControl, { type SegmentedOption } from "../SegmentedControl.svelte";
  import SpinLocalPane from "./SpinLocalPane.svelte";
  import SpinRemotePane from "./SpinRemotePane.svelte";

  type SpinTab = "local" | "remote";
  let tab = $state<SpinTab>("local");

  $effect(() => {
    if (!player.spinOpen) return;
    if (player.spinStatus.remote_role !== "idle" && !player.spinStatus.local_active) {
      tab = "remote";
    }
    void player.refreshSpinStatus();
  });

  let tabOptions = $derived<SegmentedOption<SpinTab>[]>([
    { value: "local", label: t("spin.tab_local"), icon: Wifi },
    { value: "remote", label: t("spin.tab_remote"), icon: Globe },
  ]);

  let isLive = $derived(
    player.spinStatus.local_active || player.spinStatus.remote_role !== "idle",
  );
</script>

<ModalSheet
  open={player.spinOpen}
  label={t("spin.title")}
  maxWidth={464}
  onClose={() => player.closeSpin()}
>
  <div class="flex flex-col max-h-[84vh] sm:max-h-[calc(100vh-56px)]">
    <!-- Sticky Header -->
    <header
      class="shrink-0 flex items-center justify-between gap-3 px-5 py-4 border-b border-[var(--border)]"
      style="background: linear-gradient(180deg, rgba(var(--ambient-rgb), 0.1) 0%, transparent 100%);"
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
              {t("spin.experimental")}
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

      <button
        type="button"
        class="icon-btn shrink-0 text-[var(--text-muted)] hover:text-[var(--text)]"
        title={t("spin.close")}
        aria-label={t("spin.close")}
        onclick={() => player.closeSpin()}
      >
        <X size={17} />
      </button>
    </header>

    <!-- Scrollable Body -->
    <div class="flex-1 min-h-0 overflow-y-auto scroll-y p-5 space-y-4">
      <!-- Segmented mode switch -->
      <SegmentedControl
        options={tabOptions}
        value={tab}
        fullWidth={true}
        ariaLabel={t("spin.title")}
        onchange={(v) => (tab = v)}
      />

      {#if tab === "local"}
        <SpinLocalPane />
      {:else}
        <SpinRemotePane />
      {/if}
    </div>
  </div>
</ModalSheet>
