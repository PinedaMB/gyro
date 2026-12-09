<script lang="ts">
  import { Lock, LogOut, RefreshCw, Share2, Unlock } from "lucide-svelte";
  import { cubicOut } from "svelte/easing";
  import { fly } from "svelte/transition";
  import { api, isTauriRuntime } from "../../lib/api";
  import { t } from "../../lib/i18n.svelte";
  import { player } from "../../lib/stores/player.svelte";
  import SpinAvatar from "./SpinAvatar.svelte";
  import SpinIcon from "../icons/SpinIcon.svelte";

  let isReconnecting = $derived(
    player.isSpinGuest &&
      (player.spinRemoteConn.status === "connecting" ||
        player.spinRemoteConn.status === "reconnecting"),
  );

  let hostLabel = $derived(player.spinRemoteConn.hostName || "Host");

  let participants = $derived.by(() => {
    if (player.isSpinGuest) {
      return player.spinRemoteConn.participants;
    }
    if (player.spinStatus.remote_role === "host") {
      return player.spinHostParticipants.length > 0
        ? player.spinHostParticipants
        : player.spinStatus.remote_participants;
    }
    return [];
  });

  let visibleAvatars = $derived(participants.slice(0, 4));
  let extraCount = $derived(Math.max(0, participants.length - 4));

  let totalGuestCount = $derived(
    player.spinStatus.remote_role === "host"
      ? Math.max(
          player.spinStatus.remote_guest_count,
          participants.filter((p) => !p.is_host).length,
        )
      : player.spinStatus.guest_count,
  );

  let statusText = $derived.by(() => {
    if (player.isSpinGuest) {
      if (player.spinRemoteConn.status === "connecting") return t("spin.bar_connecting");
      if (player.spinRemoteConn.status === "reconnecting") return t("spin.bar_reconnecting");
      return t("spin.bar_guest_connected", { host: hostLabel });
    }
    const count = totalGuestCount + (player.spinStatus.local_active && player.spinStatus.remote_role === "host" ? player.spinStatus.guest_count : 0);
    if (count > 0) {
      return t("spin.bar_host_active", { count });
    }
    return t("spin.bar_host_waiting");
  });

  let togglingControls = $state(false);

  async function toggleAllowControls() {
    if (!isTauriRuntime() || togglingControls) return;
    togglingControls = true;
    try {
      player.spinStatus = await api.spinSetAllowControls(!player.spinStatus.allow_controls);
    } catch (err) {
      player.showToast(String(err));
    } finally {
      togglingControls = false;
    }
  }

  async function handleStopOrLeave() {
    if (!isTauriRuntime()) return;
    try {
      if (player.spinStatus.remote_role !== "idle") {
        await player.disconnectSpinRemote();
      } else if (player.spinStatus.local_active) {
        player.closeSpinCard();
        player.spinStatus = await api.spinStopLocal();
      }
    } catch (err) {
      player.showToast(String(err));
    }
  }
</script>

{#if player.isSpinActive}
  <div
    transition:fly={{ y: 12, duration: 180, easing: cubicOut }}
    role="status"
    aria-live="polite"
    class="relative z-30 shrink-0 w-full px-3 sm:px-5 h-10 flex items-center justify-between gap-2 text-[12px] font-medium select-none transition-colors backdrop-blur-md border-t {isReconnecting ? 'bg-[var(--gold-soft)] text-[var(--text)] border-transparent' : 'bg-[var(--bg-sidebar)]/95 text-[var(--text)] border-[var(--border-hairline)]'}"
    style={isReconnecting
      ? undefined
      : "background-image: linear-gradient(90deg, rgba(var(--accent-rgb), 0.16) 0%, rgba(var(--accent-rgb), 0.05) 48%, transparent 100%);"}
  >
    <button
      type="button"
      class="flex items-center gap-2.5 min-w-0 flex-1 text-left rounded-lg py-1 -my-1 px-1.5 -mx-1.5 hover:bg-[var(--surface)] transition-colors"
      onclick={() => player.openSpin()}
    >
      {#if isReconnecting}
        <span
          class="w-3.5 h-3.5 rounded-full border-2 border-current/30 border-t-current animate-spin shrink-0"
          aria-hidden="true"
        ></span>
      {:else if player.isPlaying}
        <span class="spin-eq-bars text-[var(--accent-bright)] shrink-0" aria-hidden="true">
          <span class="spin-eq-bar"></span>
          <span class="spin-eq-bar"></span>
          <span class="spin-eq-bar"></span>
        </span>
      {:else}
        <SpinIcon size={15} spinning={true} class="text-[var(--accent-bright)] shrink-0" />
      {/if}

      {#if visibleAvatars.length > 0}
        <span class="hidden sm:inline-flex items-center -space-x-1.5 shrink-0">
          {#each visibleAvatars as person (person.id)}
            <SpinAvatar
              src={person.avatar}
              name={person.name}
              size="xs"
              ring={true}
            />
          {/each}
          {#if extraCount > 0}
            <span class="w-6 h-6 rounded-full bg-black/25 text-[10px] font-bold inline-flex items-center justify-center ring-2 ring-[var(--bg-elevated)]">
              +{extraCount}
            </span>
          {/if}
        </span>
      {/if}

      <span class="truncate font-semibold">{statusText}</span>

      {#if player.isSpinGuest && player.spinRemoteConn.status === "connected"}
        <span
          class="hidden md:inline-flex items-center gap-1 px-2 py-0.5 rounded-full text-2xs font-semibold shrink-0 bg-[var(--surface)] text-[var(--text-muted)]"
        >
          {#if player.spinRemoteConn.allowControls}
            <Unlock size={11} class="text-[var(--accent-bright)]" />
            {t("spin.controls_shared")}
          {:else}
            <Lock size={11} />
            {t("spin.controls_off")}
          {/if}
        </span>
      {/if}
    </button>

    <div class="flex items-center gap-1.5 shrink-0">
      {#if player.currentTrack && !isReconnecting}
        <button
          type="button"
          class="inline-flex items-center gap-1 px-2 sm:px-2.5 py-1 rounded-full text-2xs sm:text-[11.5px] font-semibold bg-[var(--surface)] hover:bg-[var(--surface-hover)] text-[var(--text)] transition-colors"
          title={t("spin.card_title")}
          aria-label={t("spin.card_title")}
          onclick={() => player.openSpinCard()}
        >
          <Share2 size={12} class="text-[var(--accent-bright)] shrink-0" />
          <span>{t("spin.card_btn")}</span>
        </button>
      {/if}
      {#if player.isSpinGuest}
        {#if player.spinRemoteConn.status === "connected"}
          <button
            type="button"
            class="inline-flex items-center gap-1 px-2 sm:px-2.5 py-1 rounded-full text-2xs sm:text-[11.5px] font-semibold bg-[var(--surface)] hover:bg-[var(--surface-hover)] text-[var(--text)] transition-colors"
            title={t("spin.resync")}
            aria-label={t("spin.resync")}
            onclick={() => void player.requestSpinResync()}
          >
            <RefreshCw size={12} class="shrink-0" />
            <span>{t("spin.resync_short")}</span>
          </button>
        {/if}
        <button
          type="button"
          class="inline-flex items-center gap-1 px-2 sm:px-2.5 py-1 rounded-full text-2xs sm:text-[11.5px] font-semibold bg-[var(--danger)]/18 hover:bg-[var(--danger)]/28 text-[var(--danger-text)] transition-colors"
          title={t("spin.leave_room")}
          aria-label={t("spin.leave_room")}
          onclick={() => void handleStopOrLeave()}
        >
          <LogOut size={12} class="shrink-0" />
          <span>{t("spin.disconnect_btn")}</span>
        </button>
      {:else}
        <button
          type="button"
          disabled={togglingControls}
          class="inline-flex items-center gap-1 px-2 sm:px-2.5 py-1 rounded-full text-2xs sm:text-[11.5px] font-semibold transition-colors disabled:opacity-50 {player.spinStatus.allow_controls
            ? 'bg-[var(--accent-soft)] text-[var(--accent-bright)]'
            : 'bg-[var(--surface)] hover:bg-[var(--surface-hover)] text-[var(--text-muted)]'}"
          title={t("spin.allow_controls")}
          aria-label={t("spin.allow_controls")}
          onclick={() => void toggleAllowControls()}
        >
          {#if player.spinStatus.allow_controls}
            <Unlock size={12} class="shrink-0" />
            <span class="sm:hidden">Control</span>
            <span class="hidden sm:inline">{t("spin.controls_shared")}</span>
          {:else}
            <Lock size={12} class="shrink-0" />
            <span class="sm:hidden">Control</span>
            <span class="hidden sm:inline">{t("spin.controls_off")}</span>
          {/if}
        </button>
        <button
          type="button"
          class="inline-flex items-center gap-1 px-2.5 sm:px-3 py-1 rounded-full text-2xs sm:text-[11.5px] font-bold bg-[var(--danger)]/18 hover:bg-[var(--danger)]/28 text-[var(--danger-text)] transition-colors"
          title={t("spin.stop_btn")}
          aria-label={t("spin.stop_btn")}
          onclick={() => void handleStopOrLeave()}
        >
          <LogOut size={12} class="shrink-0" />
          <span>{t("spin.stop_btn")}</span>
        </button>
      {/if}
    </div>
  </div>
{/if}

<style>
  .spin-eq-bars {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    height: 13px;
  }

  .spin-eq-bar {
    width: 2.25px;
    height: 12px;
    border-radius: 999px;
    background: currentColor;
    transform-origin: center;
    animation: spin-eq 0.72s ease-in-out infinite alternate;
  }

  .spin-eq-bar:nth-child(1) {
    animation-duration: 0.7s;
    animation-delay: -0.1s;
  }

  .spin-eq-bar:nth-child(2) {
    animation-duration: 0.54s;
    animation-delay: -0.35s;
  }

  .spin-eq-bar:nth-child(3) {
    animation-duration: 0.8s;
    animation-delay: -0.22s;
  }

  @keyframes spin-eq {
    0% {
      transform: scaleY(0.28);
    }
    55% {
      transform: scaleY(0.95);
    }
    100% {
      transform: scaleY(0.42);
    }
  }
</style>
