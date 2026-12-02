<script lang="ts">
  import { Check, Copy, Download, Share2, X } from "lucide-svelte";
  import { fade } from "svelte/transition";
  import { getAndroidBridge } from "../../lib/androidBridge";
  import { api, isTauriRuntime } from "../../lib/api";
  import { t } from "../../lib/i18n.svelte";
  import {
    LYRICS_CARD_THEMES,
    canvasToPngBlob,
    coverSwatchGradient,
    type LyricsCardThemeId,
  } from "../../lib/lyricsCard";
  import {
    renderSpinCard,
    spinCardFilename,
    type SpinCardAspect,
    type SpinCardParticipant,
  } from "../../lib/spinCard";
  import { device } from "../../lib/stores/device.svelte";
  import { player } from "../../lib/stores/player.svelte";
  import ModalSheet from "../ModalSheet.svelte";

  interface Props {
    open: boolean;
    onClose: () => void;
  }

  let { open, onClose }: Props = $props();

  let canvasEl = $state<HTMLCanvasElement | null>(null);
  let theme = $state<LyricsCardThemeId>("cover");
  let aspect = $state<SpinCardAspect>("portrait");
  let busy = $state(false);
  let copied = $state(false);
  let saved = $state(false);
  let feedback = $state<{ text: string; kind: "ok" | "err" } | null>(null);
  let feedbackTimer: number | undefined;

  let coverThumbUrl = $derived(
    player.currentTrack
      ? (player.trackCoverUrl(player.currentTrack, false) ?? player.currentTrack.cover_url ?? null)
      : null,
  );

  function formatNamesList(names: string[]): string {
    const clean = names.map((n) => n.trim()).filter(Boolean);
    if (clean.length === 0) return "";
    if (clean.length === 1) return clean[0];
    if (clean.length === 2) return `${clean[0]} ${t("spin.card_and")} ${clean[1]}`;
    if (clean.length === 3) return `${clean[0]}, ${clean[1]} ${t("spin.card_and")} ${clean[2]}`;
    return `${clean[0]}, ${clean[1]} ${t("spin.card_and")} ${t("spin.card_more", { count: clean.length - 2 })}`;
  }

  let rawParticipants = $derived.by(() => {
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

  let cardSession = $derived.by(() => {
    const myName = player.spinDisplayName.trim();
    const myNorm = myName.toLowerCase();
    const isHost = player.spinStatus.remote_role === "host";
    const isGuest = player.isSpinGuest;
    const isLocal = player.spinStatus.local_active && player.spinStatus.remote_role === "idle";

    const mapped: SpinCardParticipant[] = rawParticipants.map((p) => ({
      id: p.id,
      name: p.name,
      avatar: p.avatar ?? null,
      isHost: Boolean(p.is_host),
    }));

    if (isHost || isGuest) {
      let others = isHost
        ? mapped.filter((p) => !p.isHost)
        : mapped.filter((p) => p.isHost || !myNorm || p.name.trim().toLowerCase() !== myNorm);
      if (isGuest && others.length === 0) {
        others = mapped.filter((p) => p.isHost);
      }

      if (others.length > 0) {
        const displayList =
          mapped.length > 0
            ? mapped
            : [
                {
                  id: "self",
                  name: myName || "Gyro",
                  avatar: player.spinAvatar,
                  isHost,
                },
                ...others,
              ];
        return {
          eyebrow: t("spin.card_listening_with"),
          participantsLabel: formatNamesList(others.map((p) => p.name)),
          participants: displayList,
          extraCount: 0,
        };
      }

      const selfEntry: SpinCardParticipant = mapped[0] ?? {
        id: "self",
        name: myName || (isHost ? "Host" : "Gyro"),
        avatar: player.spinAvatar,
        isHost,
      };
      return {
        eyebrow: t("spin.card_solo_session"),
        participantsLabel: selfEntry.name,
        participants: [selfEntry],
        extraCount: 0,
      };
    }

    if (isLocal) {
      const guests = Math.max(0, player.spinStatus.guest_count);
      const selfEntry: SpinCardParticipant = {
        id: "local-host",
        name: myName || "Gyro",
        avatar: player.spinAvatar,
        isHost: true,
      };
      if (guests > 0) {
        return {
          eyebrow: t("spin.card_jukebox_with"),
          participantsLabel:
            guests === 1 ? t("spin.card_jukebox_one") : t("spin.card_jukebox_many", { count: guests }),
          participants: [selfEntry],
          extraCount: guests,
        };
      }
      return {
        eyebrow: t("spin.card_solo_session"),
        participantsLabel: selfEntry.name,
        participants: [selfEntry],
        extraCount: 0,
      };
    }

    return {
      eyebrow: t("spin.card_solo_session"),
      participantsLabel: myName || "Gyro",
      participants: [
        {
          id: "self",
          name: myName || "Gyro",
          avatar: player.spinAvatar,
          isHost: false,
        },
      ],
      extraCount: 0,
    };
  });

  function showModalFeedback(text: string, kind: "ok" | "err" = "ok") {
    feedback = { text, kind };
    window.clearTimeout(feedbackTimer);
    feedbackTimer = window.setTimeout(() => {
      feedback = null;
    }, 2600);
  }

  function canvasToBase64Png(canvas: HTMLCanvasElement): string {
    const dataUrl = canvas.toDataURL("image/png");
    const comma = dataUrl.indexOf(",");
    return comma >= 0 ? dataUrl.slice(comma + 1) : dataUrl;
  }

  $effect(() => {
    if (!open || !canvasEl || !player.currentTrack) return;
    const track = player.currentTrack;
    const coverUrl = player.trackCoverUrl(track, true) ?? track.cover_url ?? null;
    const session = cardSession;
    void renderSpinCard(canvasEl, {
      title: track.title,
      artist: track.artist,
      coverUrl,
      ambientRgb: player.ambientRgb,
      theme,
      aspect,
      eyebrow: session.eyebrow,
      participantsLabel: session.participantsLabel,
      participants: session.participants,
      extraCount: session.extraCount,
      liveBadge: t("spin.card_live_badge"),
      footerTag: t("spin.card_footer"),
    });
  });

  async function savePngInternal(): Promise<boolean> {
    if (!canvasEl) return false;
    const filename = spinCardFilename(player.currentTrack?.title ?? "spin");

    const bridge = getAndroidBridge();
    if (device.isAndroid && bridge?.saveImageToGallery) {
      const base64 = canvasToBase64Png(canvasEl);
      const res = bridge.saveImageToGallery(filename, base64);
      if (res === "ok") {
        saved = true;
        showModalFeedback(t("spin.card_saved"));
        window.setTimeout(() => (saved = false), 2000);
        return true;
      }
      showModalFeedback(res.replace(/^error:/, "") || t("spin.copy_failed"), "err");
      return false;
    }

    const blob = await canvasToPngBlob(canvasEl);
    if (!blob) return false;

    if (isTauriRuntime() && !device.isAndroid) {
      try {
        const bytes = new Uint8Array(await blob.arrayBuffer());
        await api.saveLyricsCardPng(filename, bytes);
        saved = true;
        showModalFeedback(t("spin.card_saved"));
        window.setTimeout(() => (saved = false), 2000);
        return true;
      } catch (err) {
        console.warn("[Gyro] saveSpinCardPng failed, falling back to browser download:", err);
      }
    }

    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = filename;
    document.body.appendChild(a);
    a.click();
    a.remove();
    URL.revokeObjectURL(url);
    saved = true;
    showModalFeedback(t("spin.card_saved"));
    window.setTimeout(() => (saved = false), 2000);
    return true;
  }

  async function downloadPng() {
    if (!canvasEl || busy) return;
    busy = true;
    try {
      await savePngInternal();
    } catch {
      showModalFeedback(t("spin.copy_failed"), "err");
    } finally {
      busy = false;
    }
  }

  function shareTextSummary(): string {
    const track = player.currentTrack;
    return `${cardSession.eyebrow} ${cardSession.participantsLabel} — ${track?.title ?? ""} · ${track?.artist ?? ""}`;
  }

  async function shareCard() {
    if (!canvasEl || busy) return;
    busy = true;
    try {
      const filename = spinCardFilename(player.currentTrack?.title ?? "spin");
      const title = player.currentTrack?.title ?? "Gyro";

      const bridge = getAndroidBridge();
      if (device.isAndroid && bridge?.shareImage) {
        const base64 = canvasToBase64Png(canvasEl);
        const res = bridge.shareImage(filename, base64, title);
        if (res === "ok") {
          return;
        }
      }

      const blob = await canvasToPngBlob(canvasEl);
      if (!blob) return;
      const file = new File([blob], filename, { type: "image/png" });
      if (
        typeof navigator !== "undefined" &&
        typeof navigator.share === "function" &&
        (!navigator.canShare || navigator.canShare({ files: [file] }))
      ) {
        try {
          await navigator.share({
            files: [file],
            title,
            text: shareTextSummary(),
          });
          return;
        } catch (err) {
          if ((err as { name?: string })?.name === "AbortError") return;
        }
      }

      await savePngInternal();
    } catch {
      showModalFeedback(t("spin.copy_failed"), "err");
    } finally {
      busy = false;
    }
  }

  async function copyCard() {
    if (!canvasEl || busy) return;
    busy = true;
    try {
      const blob = await canvasToPngBlob(canvasEl);
      if (!blob) return;
      if (
        typeof navigator !== "undefined" &&
        navigator.clipboard &&
        typeof ClipboardItem !== "undefined"
      ) {
        try {
          await navigator.clipboard.write([new ClipboardItem({ "image/png": blob })]);
          copied = true;
          showModalFeedback(t("spin.card_copied"));
          window.setTimeout(() => (copied = false), 1800);
          return;
        } catch {
          // Some Linux/Android WebViews disallow image clipboard write; fall back to text
        }
      }
      await navigator.clipboard.writeText(shareTextSummary());
      copied = true;
      showModalFeedback(t("spin.card_copied"));
      window.setTimeout(() => (copied = false), 1800);
    } catch {
      showModalFeedback(t("spin.copy_failed"), "err");
    } finally {
      busy = false;
    }
  }
</script>

<ModalSheet {open} label={t("spin.card_title")} maxWidth={440} {onClose}>
  <div class="flex items-center justify-between px-5 py-3.5 border-b border-[var(--border)]">
    <h2 class="text-[16px] font-extrabold tracking-tight">{t("spin.card_title")}</h2>
    <button
      type="button"
      class="icon-btn"
      title={t("spin.close")}
      aria-label={t("spin.close")}
      onclick={onClose}
    >
      <X size={16} />
    </button>
  </div>

  <div class="p-5 space-y-4">
    <!-- Live high-DPI canvas preview -->
    <div class="flex justify-center py-1">
      <canvas
        bind:this={canvasEl}
        class="rounded-2xl shadow-[0_22px_48px_rgba(0,0,0,0.48)] {aspect === 'story'
          ? 'max-h-[410px] w-auto aspect-[9/16]'
          : aspect === 'portrait'
            ? 'w-full max-w-[320px] h-auto aspect-[4/5]'
            : 'w-full max-w-[320px] h-auto aspect-square'}"
      ></canvas>
    </div>

    <!-- Theme & aspect controls -->
    <div class="flex items-center justify-between gap-3 flex-wrap">
      <div class="flex items-center gap-2" role="radiogroup" aria-label={t("lyrics.card_theme")}>
        {#each LYRICS_CARD_THEMES as item}
          <button
            type="button"
            role="radio"
            aria-checked={theme === item.id}
            aria-label={item.id}
            class="relative w-7 h-7 rounded-full border-2 overflow-hidden transition-transform active:scale-90 {theme === item.id
              ? 'border-[var(--accent-bright)] scale-110 shadow-md'
              : 'border-white/20 opacity-80 hover:opacity-100'}"
            style="background: {item.id === 'cover' ? coverSwatchGradient(player.ambientRgb) : item.swatch};"
            onclick={() => (theme = item.id)}
          >
            {#if item.id === "blur" && coverThumbUrl}
              <img
                src={coverThumbUrl}
                alt=""
                class="w-full h-full object-cover scale-125 blur-[2px]"
              />
            {/if}
          </button>
        {/each}
      </div>

      <div class="inline-flex items-center rounded-full p-0.5 bg-[var(--surface)] border border-[var(--border)] text-[11.5px] font-bold">
        <button
          type="button"
          class="px-2.5 py-1 rounded-full transition-colors {aspect === 'story'
            ? 'bg-[var(--accent)] text-white'
            : 'text-[var(--text-muted)] hover:text-[var(--text)]'}"
          onclick={() => (aspect = "story")}
        >
          9:16
        </button>
        <button
          type="button"
          class="px-2.5 py-1 rounded-full transition-colors {aspect === 'portrait'
            ? 'bg-[var(--accent)] text-white'
            : 'text-[var(--text-muted)] hover:text-[var(--text)]'}"
          onclick={() => (aspect = "portrait")}
        >
          4:5
        </button>
        <button
          type="button"
          class="px-2.5 py-1 rounded-full transition-colors {aspect === 'square'
            ? 'bg-[var(--accent)] text-white'
            : 'text-[var(--text-muted)] hover:text-[var(--text)]'}"
          onclick={() => (aspect = "square")}
        >
          1:1
        </button>
      </div>
    </div>

    {#if feedback}
      <div
        transition:fade={{ duration: 140 }}
        role="status"
        aria-live="polite"
        class="flex items-center justify-center gap-1.5 px-3 py-1.5 rounded-xl text-[12px] font-semibold border {feedback.kind === 'err'
          ? 'bg-red-500/12 border-red-500/30 text-red-400'
          : 'bg-[var(--accent-soft)] border-[var(--accent-border)] text-[var(--accent-bright)]'}"
      >
        {#if feedback.kind === "ok"}
          <Check size={13} />
        {/if}
        <span>{feedback.text}</span>
      </div>
    {/if}

    <!-- Action buttons -->
    <div class="flex items-center gap-2">
      <button
        type="button"
        class="pill-btn primary flex-1 justify-center !py-2.5"
        disabled={busy}
        onclick={() => void shareCard()}
      >
        <Share2 size={14} />
        {t("spin.share")}
      </button>
      <button
        type="button"
        class="pill-btn justify-center !px-3.5 !py-2.5"
        disabled={busy}
        title={t("lyrics.card_save")}
        onclick={() => void downloadPng()}
      >
        {#if saved}
          <Check size={14} class="text-[var(--accent-bright)]" />
        {:else}
          <Download size={14} />
        {/if}
        PNG
      </button>
      <button
        type="button"
        class="pill-btn justify-center !w-10 !h-10 !p-0 shrink-0"
        disabled={busy}
        title={t("spin.copy")}
        aria-label={t("spin.copy")}
        onclick={() => void copyCard()}
      >
        {#if copied}
          <Check size={14} class="text-[var(--accent-bright)]" />
        {:else}
          <Copy size={14} />
        {/if}
      </button>
    </div>
  </div>
</ModalSheet>
