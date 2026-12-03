<script lang="ts">
  import { AlignCenter, AlignLeft, AlignRight, Languages } from "lucide-svelte";
  import { getCardMood, type CardMoodId } from "../../lib/cardMoods";
  import { t } from "../../lib/i18n.svelte";
  import {
    lyricsCardFilename,
    renderLyricsCard,
    type LyricsCardAlign,
    type LyricsCardAspect,
    type LyricsCardThemeId,
  } from "../../lib/lyricsCard";
  import { player } from "../../lib/stores/player.svelte";
  import ShareCardModal from "../ui/ShareCardModal.svelte";

  interface Props {
    open: boolean;
    lines: string[];
    translations?: (string | null)[];
    onClose: () => void;
  }

  let { open, lines, translations = [], onClose }: Props = $props();

  const ASPECTS: { id: LyricsCardAspect; label: string }[] = [
    { id: "portrait", label: "4:5" },
    { id: "square", label: "1:1" },
  ];

  let canvasEl = $state<HTMLCanvasElement | null>(null);
  let theme = $state<LyricsCardThemeId>("cover");
  let aspect = $state<LyricsCardAspect>("portrait");
  let mood = $state<CardMoodId>("none");
  let align = $state<LyricsCardAlign>("left");
  let includeTranslation = $state(true);

  let hasTranslations = $derived(translations.some((tr) => Boolean(tr?.trim())));
  let activeTranslations = $derived(
    hasTranslations && includeTranslation ? translations : undefined,
  );
  let coverThumbUrl = $derived(
    player.currentTrack
      ? (player.trackCoverUrl(player.currentTrack, false) ?? player.currentTrack.cover_url ?? null)
      : null,
  );

  $effect(() => {
    if (!open || !canvasEl || !player.currentTrack || lines.length === 0) return;
    const track = player.currentTrack;
    const coverUrl = player.trackCoverUrl(track, true) ?? track.cover_url ?? null;
    void renderLyricsCard(canvasEl, {
      lines,
      translations: activeTranslations,
      align,
      title: track.title,
      artist: track.artist,
      coverUrl,
      ambientRgb: player.ambientRgb,
      theme,
      aspect,
      mood,
      moodLabel: mood !== "none" ? t(getCardMood(mood).labelKey) : undefined,
    });
  });
</script>

<ShareCardModal
  {open}
  title={t("lyrics.card_title")}
  aspects={ASPECTS}
  bind:aspect
  bind:theme
  bind:mood
  bind:canvasEl
  canvasClass={aspect === "portrait"
    ? "max-h-[min(54dvh,440px)] md:max-h-[min(70dvh,560px)] w-auto max-w-full aspect-[4/5]"
    : "max-h-[min(52dvh,400px)] md:max-h-[min(66dvh,480px)] w-auto max-w-full aspect-square"}
  {coverThumbUrl}
  ambientRgb={player.ambientRgb}
  getFilename={() => lyricsCardFilename(player.currentTrack?.title ?? "lyrics")}
  getShareTitle={() => player.currentTrack?.title ?? "Gyro"}
  getShareText={() =>
    `${lines.join("\n")}\n— ${player.currentTrack?.title ?? ""} · ${player.currentTrack?.artist ?? ""}`}
  savedMessage={t("lyrics.card_saved")}
  copiedMessage={t("lyrics.card_copied")}
  {onClose}
>
  {#snippet extraControls()}
    <div class="flex items-center justify-between gap-2">
      <div
        class="inline-flex items-center rounded-full p-0.5 bg-[var(--surface)] border border-[var(--border)]"
        role="radiogroup"
        aria-label="Alignment"
      >
        <button
          type="button"
          role="radio"
          aria-checked={align === "left"}
          aria-label="Left"
          class="w-8 h-7 rounded-full inline-flex items-center justify-center transition-colors {align === 'left'
            ? 'bg-[var(--accent)] text-[var(--accent-ink,#ffffff)]'
            : 'text-[var(--text-muted)] hover:text-[var(--text)]'}"
          onclick={() => (align = "left")}
        >
          <AlignLeft size={13} />
        </button>
        <button
          type="button"
          role="radio"
          aria-checked={align === "center"}
          aria-label="Center"
          class="w-8 h-7 rounded-full inline-flex items-center justify-center transition-colors {align === 'center'
            ? 'bg-[var(--accent)] text-[var(--accent-ink,#ffffff)]'
            : 'text-[var(--text-muted)] hover:text-[var(--text)]'}"
          onclick={() => (align = "center")}
        >
          <AlignCenter size={13} />
        </button>
        <button
          type="button"
          role="radio"
          aria-checked={align === "right"}
          aria-label="Right"
          class="w-8 h-7 rounded-full inline-flex items-center justify-center transition-colors {align === 'right'
            ? 'bg-[var(--accent)] text-[var(--accent-ink,#ffffff)]'
            : 'text-[var(--text-muted)] hover:text-[var(--text)]'}"
          onclick={() => (align = "right")}
        >
          <AlignRight size={13} />
        </button>
      </div>

      {#if hasTranslations}
        <button
          type="button"
          aria-pressed={includeTranslation}
          class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full text-[11.5px] font-semibold border transition-colors {includeTranslation
            ? 'bg-[var(--accent-soft)] border-[var(--accent-border)] text-[var(--accent-bright)]'
            : 'bg-[var(--surface)] border-[var(--border)] text-[var(--text-muted)] hover:text-[var(--text)]'}"
          onclick={() => (includeTranslation = !includeTranslation)}
        >
          <Languages size={13} />
          {t("lyrics.translate_label")}
        </button>
      {/if}
    </div>
  {/snippet}
</ShareCardModal>
