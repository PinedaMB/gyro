<script lang="ts">
  import { Radio, SlidersHorizontal } from "lucide-svelte";
  import { api, isTauriRuntime } from "../../lib/api";
  import { t } from "../../lib/i18n.svelte";
  import { player } from "../../lib/stores/player.svelte";
  import SpinQrCard from "./SpinQrCard.svelte";

  let busy = $state(false);

  $effect(() => {
    if (!player.spinOpen || !player.spinStatus.local_active || !isTauriRuntime()) return;
    const timer = window.setInterval(() => {
      void api
        .spinStatus()
        .then((status) => {
          player.spinStatus = status;
        })
        .catch(() => {});
    }, 3000);
    return () => window.clearInterval(timer);
  });

  async function toggleLocal() {
    if (!isTauriRuntime() || busy) return;
    busy = true;
    const next = !player.spinStatus.local_active;
    try {
      player.spinStatus = next ? await api.spinStartLocal() : await api.spinStopLocal();
      if (next) void player.syncSpinSnapshot();
    } catch (err) {
      player.showToast(String(err));
    } finally {
      busy = false;
    }
  }

  async function toggleAllowControls() {
    if (!isTauriRuntime()) return;
    try {
      player.spinStatus = await api.spinSetAllowControls(!player.spinStatus.allow_controls);
    } catch (err) {
      player.showToast(String(err));
    }
  }
</script>

<div class="grid grid-cols-1 gap-4 items-stretch {player.spinStatus.local_active ? 'md:grid-cols-2' : 'max-w-[480px] mx-auto'}">
  <div class="rounded-2xl bg-[var(--surface)] border border-[var(--border)] divide-y divide-[var(--border)] h-fit">
    <!-- Enable local Jukebox -->
    <div class="p-3.5 flex items-center justify-between gap-3">
      <div class="flex items-center gap-3 min-w-0">
        <span
          class="w-8 h-8 rounded-xl bg-[var(--bg)]/60 border border-[var(--border)] inline-flex items-center justify-center shrink-0 {player.spinStatus.local_active
            ? 'text-[var(--accent-bright)]'
            : 'text-[var(--text-muted)]'}"
        >
          <Radio size={15} />
        </span>
        <div class="min-w-0">
          <div class="text-[13.5px] font-semibold leading-snug">{t("spin.local_enable")}</div>
          <div class="text-[12px] text-[var(--text-muted)] leading-snug">{t("spin.local_enable_sub")}</div>
        </div>
      </div>
      <button
        type="button"
        role="switch"
        aria-checked={player.spinStatus.local_active}
        aria-label={t("spin.local_enable")}
        disabled={busy || player.spinStatus.remote_role !== "idle"}
        title={player.spinStatus.remote_role !== "idle" ? t("spin.tab_locked_remote") : undefined}
        class="relative w-11 h-6 rounded-full transition-colors shrink-0 disabled:opacity-50 {player.spinStatus.local_active
          ? 'bg-[var(--accent)]'
          : 'bg-[var(--control-track)]'}"
        onclick={() => void toggleLocal()}
      >
        <span
          class="absolute top-0.5 left-0.5 w-5 h-5 rounded-full bg-white shadow transition-transform {player.spinStatus.local_active
            ? 'translate-x-5'
            : ''}"
        ></span>
      </button>
    </div>

    <!-- Allow guest controls -->
    <div class="p-3.5 flex items-center justify-between gap-3">
      <div class="flex items-center gap-3 min-w-0">
        <span class="w-8 h-8 rounded-xl bg-[var(--bg)]/60 border border-[var(--border)] inline-flex items-center justify-center text-[var(--text-muted)] shrink-0">
          <SlidersHorizontal size={15} />
        </span>
        <div class="min-w-0">
          <div class="text-[13.5px] font-semibold leading-snug">{t("spin.allow_controls")}</div>
          <div class="text-[12px] text-[var(--text-muted)] leading-snug">{t("spin.allow_controls_sub")}</div>
        </div>
      </div>
      <button
        type="button"
        role="switch"
        aria-checked={player.spinStatus.allow_controls}
        aria-label={t("spin.allow_controls")}
        class="relative w-11 h-6 rounded-full transition-colors shrink-0 {player.spinStatus.allow_controls
          ? 'bg-[var(--accent)]'
          : 'bg-[var(--control-track)]'}"
        onclick={() => void toggleAllowControls()}
      >
        <span
          class="absolute top-0.5 left-0.5 w-5 h-5 rounded-full bg-white shadow transition-transform {player.spinStatus.allow_controls
            ? 'translate-x-5'
            : ''}"
        ></span>
      </button>
    </div>

    <!-- Status row -->
    <div class="px-3.5 py-2.5 flex items-center justify-between text-[12px]">
      <span class="text-[var(--text-muted)] font-medium">{t("spin.status")}</span>
      <span
        class="inline-flex items-center gap-1.5 font-semibold numeric {player.spinStatus.local_active
          ? 'text-[var(--accent-bright)]'
          : 'text-[var(--text-muted)]'}"
      >
        {#if player.spinStatus.local_active}
          <span class="w-1.5 h-1.5 rounded-full bg-[var(--accent-bright)]"></span>
        {/if}
        {player.spinStatus.local_active
          ? t("spin.status_active", {
              guests: player.spinStatus.guest_count,
              added: player.spinStatus.added_count,
            })
          : t("spin.status_inactive")}
      </span>
    </div>
  </div>

  {#if player.spinStatus.local_active}
    <SpinQrCard
      class="h-full"
      kicker={t("spin.scan_to_join")}
      qrSvg={player.spinStatus.local_qr_svg}
      value={player.spinStatus.local_url}
      copyToast={t("spin.link_copied")}
    />
  {/if}
</div>
