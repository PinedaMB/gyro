import { drawRoundedRect, type CardPalette } from "./lyricsCard";

export type CardMoodId =
  | "none"
  | "late-night"
  | "nostalgia"
  | "hype"
  | "fire"
  | "chill"
  | "heartbreak"
  | "romance"
  | "roadtrip";

export type CardMoodLabelKey =
  | "lyrics.mood_none"
  | "lyrics.mood_late_night"
  | "lyrics.mood_nostalgia"
  | "lyrics.mood_hype"
  | "lyrics.mood_fire"
  | "lyrics.mood_chill"
  | "lyrics.mood_heartbreak"
  | "lyrics.mood_romance"
  | "lyrics.mood_roadtrip";

export interface CardMoodDef {
  id: CardMoodId;
  labelKey: CardMoodLabelKey;
  asset: string | null;
  glow: string;
  rotationDeg: number;
  scale: number;
}

export const CARD_MOODS: readonly CardMoodDef[] = [
  {
    id: "none",
    labelKey: "lyrics.mood_none",
    asset: null,
    glow: "rgba(255, 255, 255, 0)",
    rotationDeg: 0,
    scale: 1,
  },
  {
    id: "late-night",
    labelKey: "lyrics.mood_late_night",
    asset: "/moods/late-night.png",
    glow: "rgba(129, 140, 248, 0.42)",
    rotationDeg: -8,
    scale: 1.0,
  },
  {
    id: "nostalgia",
    labelKey: "lyrics.mood_nostalgia",
    asset: "/moods/nostalgia.png",
    glow: "rgba(251, 146, 60, 0.36)",
    rotationDeg: 7,
    scale: 1.04,
  },
  {
    id: "hype",
    labelKey: "lyrics.mood_hype",
    asset: "/moods/hype.png",
    glow: "rgba(56, 189, 248, 0.42)",
    rotationDeg: -6,
    scale: 1.0,
  },
  {
    id: "fire",
    labelKey: "lyrics.mood_fire",
    asset: "/moods/fire.png",
    glow: "rgba(249, 115, 22, 0.44)",
    rotationDeg: 6,
    scale: 1.02,
  },
  {
    id: "chill",
    labelKey: "lyrics.mood_chill",
    asset: "/moods/chill.png",
    glow: "rgba(52, 211, 153, 0.36)",
    rotationDeg: -7,
    scale: 1.0,
  },
  {
    id: "heartbreak",
    labelKey: "lyrics.mood_heartbreak",
    asset: "/moods/heartbreak.png",
    glow: "rgba(244, 63, 94, 0.40)",
    rotationDeg: -9,
    scale: 0.98,
  },
  {
    id: "romance",
    labelKey: "lyrics.mood_romance",
    asset: "/moods/romance.png",
    glow: "rgba(244, 114, 182, 0.40)",
    rotationDeg: 9,
    scale: 1.02,
  },
  {
    id: "roadtrip",
    labelKey: "lyrics.mood_roadtrip",
    asset: "/moods/roadtrip.png",
    glow: "rgba(250, 204, 21, 0.36)",
    rotationDeg: -8,
    scale: 1.06,
  },
];

const MOOD_MAP = new Map<CardMoodId, CardMoodDef>(CARD_MOODS.map((m) => [m.id, m]));
const moodImageCache = new Map<CardMoodId, Promise<HTMLImageElement | null>>();

export function getCardMood(id: CardMoodId | undefined): CardMoodDef {
  return (id ? MOOD_MAP.get(id) : undefined) ?? CARD_MOODS[0];
}

export function loadMoodIcon(id: CardMoodId | undefined): Promise<HTMLImageElement | null> {
  if (!id || id === "none") return Promise.resolve(null);
  const def = MOOD_MAP.get(id);
  if (!def?.asset) return Promise.resolve(null);

  const cached = moodImageCache.get(id);
  if (cached) return cached;

  const assetUrl = def.asset;
  const promise = new Promise<HTMLImageElement | null>((resolve) => {
    const img = new Image();
    img.decoding = "async";
    img.onload = () => resolve(img);
    img.onerror = () => {
      moodImageCache.delete(id);
      resolve(null);
    };
    img.src = assetUrl;
  });

  moodImageCache.set(id, promise);
  return promise;
}

/**
 * Draws a subtle oversized ambient silhouette in the background corner for
 * editorial depth without reducing foreground text legibility.
 */
export function drawMoodDepthLayer(
  ctx: CanvasRenderingContext2D,
  img: HTMLImageElement,
  mood: CardMoodDef,
  width: number,
  height: number,
  pal: CardPalette,
): void {
  const size = Math.round(width * 0.44);
  const cx = width - size * 0.16;
  const cy = height - size * 0.28;
  const rad = ((mood.rotationDeg * -1.4) * Math.PI) / 180;

  ctx.save();
  ctx.globalAlpha = pal.isLight ? 0.08 : 0.11;
  ctx.translate(cx, cy);
  ctx.rotate(rad);
  ctx.imageSmoothingEnabled = true;
  ctx.imageSmoothingQuality = "high";
  if ("filter" in ctx) {
    ctx.filter = "blur(6px)";
  }
  ctx.drawImage(img, -size / 2, -size / 2, size, size);
  ctx.restore();
}

/**
 * Draws the hero 3D mood icon floating in a free corner with an ambient radial
 * glow and soft drop shadow.
 */
export function drawMoodFloatingCorner(
  ctx: CanvasRenderingContext2D,
  img: HTMLImageElement,
  mood: CardMoodDef,
  cx: number,
  cy: number,
  baseSize: number,
  pal: CardPalette,
): void {
  const size = Math.round(baseSize * mood.scale);
  const rad = (mood.rotationDeg * Math.PI) / 180;

  // Ambient glow halo behind the 3D icon
  ctx.save();
  const glowR = size * 0.92;
  const grad = ctx.createRadialGradient(cx, cy, size * 0.08, cx, cy, glowR);
  grad.addColorStop(0, mood.glow);
  grad.addColorStop(1, "rgba(0, 0, 0, 0)");
  ctx.fillStyle = grad;
  ctx.beginPath();
  ctx.arc(cx, cy, glowR, 0, Math.PI * 2);
  ctx.fill();
  ctx.restore();

  // Tactile 3D icon with realistic soft drop shadow
  ctx.save();
  ctx.translate(cx, cy);
  ctx.rotate(rad);
  ctx.shadowColor = pal.isLight ? "rgba(15, 23, 42, 0.22)" : "rgba(0, 0, 0, 0.48)";
  ctx.shadowBlur = 32;
  ctx.shadowOffsetY = 14;
  ctx.imageSmoothingEnabled = true;
  ctx.imageSmoothingQuality = "high";
  ctx.drawImage(img, -size / 2, -size / 2, size, size);
  ctx.restore();
}

/**
 * Draws a sleek glassmorphism mood pill aligned to the right edge of the footer.
 */
export function drawMoodFooterPill(
  ctx: CanvasRenderingContext2D,
  label: string,
  img: HTMLImageElement,
  rightX: number,
  centerY: number,
  pal: CardPalette,
  fontFamily: string,
): void {
  const clean = label.trim();
  if (!clean) return;

  ctx.save();
  ctx.font = `700 24px ${fontFamily}`;
  const textW = ctx.measureText(clean).width;
  const iconSize = 30;
  const padX = 20;
  const gap = 11;
  const pillH = 52;
  const pillW = Math.round(padX * 2 + iconSize + gap + textW);
  const pillX = rightX - pillW;
  const pillY = centerY - pillH / 2;

  drawRoundedRect(ctx, pillX, pillY, pillW, pillH, pillH / 2);
  ctx.fillStyle = pal.isLight ? "rgba(24, 24, 27, 0.07)" : "rgba(255, 255, 255, 0.11)";
  ctx.fill();
  ctx.strokeStyle = pal.isLight ? "rgba(24, 24, 27, 0.12)" : "rgba(255, 255, 255, 0.18)";
  ctx.lineWidth = 1.5;
  ctx.stroke();

  ctx.imageSmoothingEnabled = true;
  ctx.imageSmoothingQuality = "high";
  ctx.drawImage(img, pillX + padX - 2, centerY - iconSize / 2, iconSize, iconSize);

  ctx.fillStyle = pal.text;
  ctx.globalAlpha = 0.92;
  ctx.textAlign = "left";
  ctx.textBaseline = "middle";
  ctx.fillText(clean, pillX + padX + iconSize + gap - 2, centerY + 1);
  ctx.restore();
}
