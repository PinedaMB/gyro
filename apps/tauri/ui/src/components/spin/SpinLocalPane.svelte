<script lang="ts">
  import { Radio, SlidersHorizontal } from "lucide-svelte";
  import { api, isTauriRuntime } from "../../lib/api";
  import { t } from "../../lib/i18n.svelte";
  import { player } from "../../lib/stores/player.svelte";
  import SettingRow from "../ui/SettingRow.svelte";
  import ToggleSwitch from "../ui/ToggleSwitch.svelte";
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
    <SettingRow
      title={t("spin.local_enable")}
      subtitle={t("spin.local_enable_sub")}
      titleFor="spin-local-enable"
      iconTone={player.spinStatus.local_active ? "accent" : "muted"}
      dense={true}
    >
      {#snippet icon()}
        <Radio size={15} />
      {/snippet}
      {#snippet control()}
        <ToggleSwitch
          id="spin-local-enable"
          checked={player.spinStatus.local_active}
          ariaLabel={t("spin.local_enable")}
          disabled={busy || player.spinStatus.remote_role !== "idle"}
          title={player.spinStatus.remote_role !== "idle" ? t("spin.tab_locked_remote") : undefined}
          onchange={() => void toggleLocal()}
        />
      {/snippet}
    </SettingRow>

    <!-- Allow guest controls -->
    <SettingRow
      title={t("spin.allow_controls")}
      subtitle={t("spin.allow_controls_sub")}
      titleFor="spin-local-allow-controls"
      iconTone="muted"
      dense={true}
    >
      {#snippet icon()}
        <SlidersHorizontal size={15} />
      {/snippet}
      {#snippet control()}
        <ToggleSwitch
          id="spin-local-allow-controls"
          checked={player.spinStatus.allow_controls}
          ariaLabel={t("spin.allow_controls")}
          onchange={() => void toggleAllowControls()}
        />
      {/snippet}
    </SettingRow>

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
