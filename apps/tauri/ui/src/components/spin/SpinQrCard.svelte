<script lang="ts">
  import { Check, Copy, Share2 } from "lucide-svelte";
  import { t } from "../../lib/i18n.svelte";
  import { player } from "../../lib/stores/player.svelte";

  interface Props {
    kicker: string;
    qrSvg?: string | null;
    value: string;
    copyToast: string;
    shareUrl?: string | null;
    class?: string;
  }

  let {
    kicker,
    qrSvg = null,
    value,
    copyToast,
    shareUrl = null,
    class: extraClass = "",
  }: Props = $props();

  let copied = $state(false);
  let copyTimer: number | null = null;

  $effect(() => () => {
    if (copyTimer !== null) {
      window.clearTimeout(copyTimer);
      copyTimer = null;
    }
  });

  async function handleCopy() {
    if (!value) return;
    try {
      await navigator.clipboard.writeText(value);
      player.showToast(copyToast);
      copied = true;
      if (copyTimer !== null) window.clearTimeout(copyTimer);
      copyTimer = window.setTimeout(() => {
        copied = false;
        copyTimer = null;
      }, 1800);
    } catch {
      player.showToast(t("spin.copy_failed"));
    }
  }

  async function handleShare() {
    const link = shareUrl || value;
    if (!link) return;
    if (typeof navigator !== "undefined" && typeof navigator.share === "function") {
      try {
        await navigator.share({
          title: "Gyro SPIN",
          text: value,
          url: link,
        });
        return;
      } catch (err) {
        if ((err as { name?: string })?.name === "AbortError") return;
      }
    }
    try {
      await navigator.clipboard.writeText(link);
      player.showToast(copyToast);
    } catch {
      player.showToast(t("spin.copy_failed"));
    }
  }
</script>

<div
  class="rounded-2xl bg-[var(--surface)] border border-[var(--accent-border)]/35 p-4 flex flex-col items-center justify-center gap-3.5 {extraClass}"
  style="background-image: radial-gradient(ellipse at 50% 0%, rgba(var(--ambient-rgb), 0.09) 0%, transparent 65%);"
>
  <span class="text-[11px] font-bold uppercase tracking-[0.09em] text-[var(--text-muted)]">
    {kicker}
  </span>

  {#if qrSvg}
    <div
      class="qr-box w-[172px] h-[172px] md:w-[188px] md:h-[188px] p-2.5 rounded-2xl bg-white ring-1 ring-black/10 shadow-[0_10px_28px_rgba(0,0,0,0.28)]"
    >
      <img
        src={`data:image/svg+xml;charset=utf-8,${encodeURIComponent(qrSvg)}`}
        alt={kicker}
        class="w-full h-full block"
      />
    </div>
  {/if}

  <div
    class="w-full flex items-center gap-1.5 bg-[var(--bg)]/70 border border-[var(--border)] rounded-xl pl-3 pr-1.5 py-1.5"
  >
    <code class="flex-1 min-w-0 font-mono text-[11.5px] text-[var(--text)]/90 truncate select-all">
      {value}
    </code>
    <button
      type="button"
      class="inline-flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg text-[12px] font-semibold shrink-0 transition-[transform,background-color,border-color,color] active:scale-95 {copied
        ? 'bg-[var(--accent-soft)] text-[var(--accent-bright)] border border-[var(--accent-border)]'
        : 'bg-[var(--surface)] hover:bg-[var(--surface-hover)] text-[var(--text)] border border-[var(--border)]'}"
      onclick={() => void handleCopy()}
    >
      {#if copied}
        <Check size={13} />
        {t("spin.copied")}
      {:else}
        <Copy size={13} />
        {t("spin.copy")}
      {/if}
    </button>
    {#if shareUrl}
      <button
        type="button"
        class="inline-flex items-center justify-center w-8 h-8 rounded-lg shrink-0 bg-[var(--surface)] hover:bg-[var(--surface-hover)] text-[var(--text)] border border-[var(--border)] transition-[transform,background-color,border-color] active:scale-95"
        title={t("spin.share")}
        aria-label={t("spin.share")}
        onclick={() => void handleShare()}
      >
        <Share2 size={13.5} />
      </button>
    {/if}
  </div>
</div>

<style>
  .qr-box :global(svg),
  .qr-box img {
    display: block;
    width: 100%;
    height: 100%;
  }
</style>
