<script lang="ts">
  import { AlertCircle, CheckCircle2, Info, X } from "lucide-svelte";
  import { cubicOut } from "svelte/easing";
  import { fade, fly } from "svelte/transition";
  import { t } from "../lib/i18n.svelte";
  import { player, type ToastKind } from "../lib/stores/player.svelte";

  interface Props {
    bottomClass: string;
  }

  let { bottomClass }: Props = $props();

  function toneClasses(kind: ToastKind): { border: string; icon: string } {
    if (kind === "error") {
      return {
        border: "border-[var(--danger)]/45",
        icon: "bg-[var(--danger)]/15 text-rose-400",
      };
    }
    if (kind === "success") {
      return {
        border: "border-[var(--accent-border)]/55",
        icon: "bg-[var(--accent-soft)] text-[var(--accent-bright)]",
      };
    }
    return {
      border: "border-[var(--border-strong)]",
      icon: "bg-[var(--surface)] text-[var(--text-muted)]",
    };
  }
</script>

{#if player.toasts.length > 0}
  <div
    class="fixed {bottomClass} left-1/2 -translate-x-1/2 z-[110] w-max max-w-[min(420px,calc(100vw-2rem))] flex flex-col items-center gap-2 pointer-events-none transition-[bottom] duration-200"
    aria-live="polite"
    aria-atomic="false"
  >
    {#each player.toasts as toast (toast.id)}
      {@const tone = toneClasses(toast.kind)}
      <div
        in:fly={{ y: 12, duration: 180, easing: cubicOut }}
        out:fade={{ duration: 130 }}
        role={toast.kind === "error" ? "alert" : "status"}
        class="pointer-events-auto flex items-center gap-2.5 pl-2.5 pr-2 py-2 rounded-2xl bg-[var(--bg-elevated)] border {tone.border} shadow-[0_14px_38px_rgba(0,0,0,0.48)] text-[var(--text)]"
      >
        <span
          class="w-6 h-6 rounded-xl inline-flex items-center justify-center shrink-0 {tone.icon}"
          aria-hidden="true"
        >
          {#if toast.kind === "success"}
            <CheckCircle2 size={14} />
          {:else if toast.kind === "error"}
            <AlertCircle size={14} />
          {:else}
            <Info size={14} />
          {/if}
        </span>

        <span class="text-[13px] font-semibold leading-snug text-left min-w-0 break-words">
          {toast.message}
        </span>

        <button
          type="button"
          class="w-6 h-6 rounded-lg inline-flex items-center justify-center shrink-0 text-[var(--text-muted)] hover:text-[var(--text)] hover:bg-[var(--surface-hover)] transition-colors"
          aria-label={t("common.close")}
          onclick={() => player.dismissToast(toast.id)}
        >
          <X size={13} />
        </button>
      </div>
    {/each}
  </div>
{/if}
