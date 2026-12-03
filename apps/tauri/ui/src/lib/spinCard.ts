import {
  drawMoodDepthLayer,
  drawMoodFloatingCorner,
  getCardMood,
  loadMoodIcon,
  type CardMoodId,
} from "./cardMoods";
import {
  drawRoundedRect,
  gaussianBlurCanvas,
  loadAppLogo,
  loadCorsImage,
  paletteFor,
  truncateText,
  wrapLines,
  type LyricsCardThemeId,
} from "./lyricsCard";

export type SpinCardAspect = "portrait" | "story" | "square";

export interface SpinCardParticipant {
  id: string;
  name: string;
  avatar?: string | null;
  isHost?: boolean;
}

export interface SpinCardOptions {
  title: string;
  artist: string;
  coverUrl: string | null;
  ambientRgb: [number, number, number] | null;
  theme: LyricsCardThemeId;
  aspect: SpinCardAspect;
  eyebrow: string;
  participantsLabel: string;
  participants: SpinCardParticipant[];
  extraCount?: number;
  liveBadge: string;
  footerTag: string;
  mood?: CardMoodId;
  moodLabel?: string;
}

const AVATAR_PALETTES: [string, string][] = [
  ["#10b981", "#059669"],
  ["#6366f1", "#4f46e5"],
  ["#ec4899", "#db2777"],
  ["#f59e0b", "#d97706"],
  ["#06b6d4", "#0284c7"],
  ["#8b5cf6", "#7c3aed"],
  ["#f43f5e", "#e11d48"],
  ["#14b8a6", "#0d9488"],
];

function avatarGradientColors(name: string): [string, string] {
  const clean = name.trim() || "Gyro";
  let hash = 0;
  for (let i = 0; i < clean.length; i++) {
    hash = (hash * 31 + clean.charCodeAt(i)) | 0;
  }
  return AVATAR_PALETTES[Math.abs(hash) % AVATAR_PALETTES.length];
}

function avatarInitials(name: string): string {
  const clean = name.trim() || "Gyro";
  const parts = clean.split(/\s+/).filter(Boolean);
  if (parts.length >= 2) {
    return `${parts[0][0] ?? ""}${parts[1][0] ?? ""}`.toUpperCase();
  }
  return clean.slice(0, 2).toUpperCase();
}

export function spinCardFilename(title: string): string {
  const slug = title
    .toLowerCase()
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "")
    .slice(0, 40);
  return `gyro-spin-${slug || "card"}.png`;
}

let activeSpinRenderSeq = 0;

export async function renderSpinCard(
  canvas: HTMLCanvasElement,
  opts: SpinCardOptions,
): Promise<void> {
  const seq = ++activeSpinRenderSeq;
  const width = 1080;
  const height = opts.aspect === "story" ? 1920 : opts.aspect === "portrait" ? 1350 : 1080;

  const pal = paletteFor(opts.theme, opts.ambientRgb);
  if (typeof document !== "undefined" && document.fonts?.ready) {
    await document.fonts.ready.catch(() => {});
  }

  const maxVisibleAvatars = 5;
  const visibleParticipants = opts.participants.slice(0, maxVisibleAvatars);
  const remainingAvatars = Math.max(0, opts.participants.length - maxVisibleAvatars);
  const extraCount = remainingAvatars + Math.max(0, opts.extraCount ?? 0);

  const moodDef = getCardMood(opts.mood);
  const [coverImg, logoImg, moodImg, avatarImgs] = await Promise.all([
    opts.coverUrl ? loadCorsImage(opts.coverUrl) : Promise.resolve(null),
    loadAppLogo(),
    loadMoodIcon(opts.mood),
    Promise.all(
      visibleParticipants.map((p) =>
        p.avatar && p.avatar.trim() ? loadCorsImage(p.avatar.trim()) : Promise.resolve(null),
      ),
    ),
  ]);
  if (seq !== activeSpinRenderSeq) return;

  canvas.width = width;
  canvas.height = height;

  const ctx = canvas.getContext("2d", { alpha: true });
  if (!ctx) return;

  const fontFamily =
    '"Plus Jakarta Sans Variable", "Plus Jakarta Sans", system-ui, -apple-system, sans-serif';

  ctx.clearRect(0, 0, width, height);

  // 1. Rich 3-stop editorial gradient background
  const bg = ctx.createLinearGradient(0, 0, width * 0.42, height);
  bg.addColorStop(0, pal.bgStart);
  bg.addColorStop(0.52, pal.bgMid);
  bg.addColorStop(1, pal.bgEnd);
  ctx.fillStyle = bg;
  ctx.fillRect(0, 0, width, height);

  if (opts.theme === "blur" && coverImg) {
    const bleed = 96;
    const drawW = width + bleed * 2;
    const drawH = height + bleed * 2;
    const imgAspect = coverImg.naturalWidth / Math.max(1, coverImg.naturalHeight);
    const boxAspect = drawW / drawH;
    let sx = 0;
    let sy = 0;
    let sw = coverImg.naturalWidth;
    let sh = coverImg.naturalHeight;
    if (imgAspect > boxAspect) {
      sw = coverImg.naturalHeight * boxAspect;
      sx = (coverImg.naturalWidth - sw) / 2;
    } else {
      sh = coverImg.naturalWidth / boxAspect;
      sy = (coverImg.naturalHeight - sh) / 2;
    }

    const blurCanvas = document.createElement("canvas");
    blurCanvas.width = 180;
    blurCanvas.height = Math.round(180 * (drawH / drawW));
    const bctx = blurCanvas.getContext("2d");
    if (bctx) {
      bctx.imageSmoothingEnabled = true;
      bctx.imageSmoothingQuality = "high";
      bctx.drawImage(coverImg, sx, sy, sw, sh, 0, 0, blurCanvas.width, blurCanvas.height);
      gaussianBlurCanvas(blurCanvas, 12, 1.38);
    }

    ctx.save();
    ctx.imageSmoothingEnabled = true;
    ctx.imageSmoothingQuality = "high";
    ctx.drawImage(bctx ? blurCanvas : coverImg, -bleed, -bleed, drawW, drawH);
    ctx.restore();

    const scrim = ctx.createLinearGradient(0, 0, 0, height);
    scrim.addColorStop(0, "rgba(8, 10, 14, 0.32)");
    scrim.addColorStop(0.48, "rgba(8, 10, 14, 0.48)");
    scrim.addColorStop(1, "rgba(6, 8, 12, 0.76)");
    ctx.fillStyle = scrim;
    ctx.fillRect(0, 0, width, height);
  } else {
    const glowTop = ctx.createRadialGradient(
      width * 0.84,
      height * 0.14,
      24,
      width * 0.84,
      height * 0.14,
      width * 0.84,
    );
    glowTop.addColorStop(0, pal.glowTop);
    glowTop.addColorStop(1, "rgba(0,0,0,0)");
    ctx.fillStyle = glowTop;
    ctx.fillRect(0, 0, width, height);

    const glowBot = ctx.createRadialGradient(
      width * 0.16,
      height * 0.86,
      24,
      width * 0.16,
      height * 0.86,
      width * 0.72,
    );
    glowBot.addColorStop(0, pal.glowBottom);
    glowBot.addColorStop(1, "rgba(0,0,0,0)");
    ctx.fillStyle = glowBot;
    ctx.fillRect(0, 0, width, height);
  }

  // Subtle top studio sheen
  const sheen = ctx.createLinearGradient(0, 0, 0, height * 0.34);
  sheen.addColorStop(0, pal.isLight ? "rgba(255,255,255,0.45)" : "rgba(255,255,255,0.06)");
  sheen.addColorStop(1, "rgba(255,255,255,0)");
  ctx.fillStyle = sheen;
  ctx.fillRect(0, 0, width, height * 0.34);

  if (moodImg) {
    drawMoodDepthLayer(ctx, moodImg, moodDef, width, height, pal);
  }

  // Layout metrics per aspect
  const isStory = opts.aspect === "story";
  const isSquare = opts.aspect === "square";
  const pad = isStory ? 72 : isSquare ? 64 : 68;
  const badgeY = isStory ? 104 : isSquare ? 40 : 56;
  const badgeH = isStory ? 58 : isSquare ? 48 : 56;
  const coverSize = isStory ? 536 : isSquare ? 310 : 436;
  const vinylPeek = Math.round(coverSize * 0.22);
  const coverY = badgeY + badgeH + (isStory ? 76 : isSquare ? 24 : 38);
  const footerLineY = height - (isSquare ? 112 : isStory ? 140 : 130);

  if (moodImg) {
    drawMoodFloatingCorner(
      ctx,
      moodImg,
      moodDef,
      width - pad - 64,
      badgeY + badgeH / 2 + (isStory ? 18 : 10),
      isSquare ? 124 : isStory ? 156 : 142,
      pal,
    );
  }

  // 2. Subtle SPIN orbital rings centered behind the cover + vinyl stage
  const orbitCx = width / 2;
  const orbitCy = coverY + coverSize / 2;
  ctx.save();
  ctx.lineWidth = 2;
  const ringRadii = [coverSize * 0.62, coverSize * 0.82, coverSize * 1.04];
  ringRadii.forEach((r, idx) => {
    ctx.beginPath();
    ctx.arc(orbitCx, orbitCy, r, 0, Math.PI * 2);
    const alpha = Math.max(0.03, 0.085 - idx * 0.022);
    ctx.strokeStyle = pal.isLight
      ? `rgba(24, 24, 27, ${alpha})`
      : `rgba(255, 255, 255, ${alpha})`;
    ctx.stroke();
  });
  ctx.restore();

  // 3. Top centered SPIN · LIVE badge
  ctx.save();
  ctx.font = `800 ${isSquare ? 21 : isStory ? 26 : 24}px ${fontFamily}`;
  if ("letterSpacing" in ctx) {
    (ctx as CanvasRenderingContext2D & { letterSpacing: string }).letterSpacing = "0.10em";
  }
  const badgeText = opts.liveBadge.toUpperCase();
  const badgeTextW = ctx.measureText(badgeText).width;
  const dotR = isSquare ? 7 : 8;
  const badgePadX = isSquare ? 26 : 32;
  const badgeW = badgePadX * 2 + dotR * 2 + 14 + badgeTextW;
  const badgeX = (width - badgeW) / 2;

  drawRoundedRect(ctx, badgeX, badgeY, badgeW, badgeH, badgeH / 2);
  ctx.fillStyle = pal.badgeBg;
  ctx.fill();
  ctx.strokeStyle = pal.isLight ? "rgba(24, 24, 27, 0.12)" : "rgba(255, 255, 255, 0.20)";
  ctx.lineWidth = 1.5;
  ctx.stroke();

  const dotCx = badgeX + badgePadX + dotR;
  const dotCy = badgeY + badgeH / 2;
  ctx.beginPath();
  ctx.arc(dotCx, dotCy, dotR + 5, 0, Math.PI * 2);
  ctx.fillStyle = pal.accent;
  ctx.globalAlpha = 0.28;
  ctx.fill();
  ctx.globalAlpha = 1;

  ctx.beginPath();
  ctx.arc(dotCx, dotCy, dotR, 0, Math.PI * 2);
  ctx.fillStyle = pal.accent;
  ctx.fill();

  ctx.fillStyle = pal.text;
  ctx.textBaseline = "middle";
  ctx.textAlign = "left";
  ctx.fillText(badgeText, dotCx + dotR + 14, dotCy + 1);
  ctx.restore();

  // 4. Hero artwork + peeking vinyl disc
  const stageTotalW = coverSize + vinylPeek;
  const coverX = Math.round((width - stageTotalW) / 2);
  const vinylR = Math.round(coverSize * 0.465);
  const vinylCx = coverX + coverSize - Math.round(coverSize * 0.5) + vinylPeek;
  const vinylCy = coverY + Math.round(coverSize / 2);

  // Vinyl shadow + outer disc
  ctx.save();
  ctx.shadowColor = "rgba(0, 0, 0, 0.45)";
  ctx.shadowBlur = 32;
  ctx.shadowOffsetX = 6;
  ctx.shadowOffsetY = 12;
  ctx.beginPath();
  ctx.arc(vinylCx, vinylCy, vinylR, 0, Math.PI * 2);
  const vinylGrad = ctx.createRadialGradient(
    vinylCx - vinylR * 0.25,
    vinylCy - vinylR * 0.25,
    vinylR * 0.1,
    vinylCx,
    vinylCy,
    vinylR,
  );
  vinylGrad.addColorStop(0, "#27272d");
  vinylGrad.addColorStop(0.55, "#111115");
  vinylGrad.addColorStop(1, "#060608");
  ctx.fillStyle = vinylGrad;
  ctx.fill();
  ctx.restore();

  // Subtle vinyl grooves + sheen
  ctx.save();
  ctx.beginPath();
  ctx.arc(vinylCx, vinylCy, vinylR, 0, Math.PI * 2);
  ctx.clip();
  for (let frac = 0.46; frac <= 0.92; frac += 0.085) {
    ctx.beginPath();
    ctx.arc(vinylCx, vinylCy, vinylR * frac, 0, Math.PI * 2);
    ctx.strokeStyle = "rgba(255, 255, 255, 0.07)";
    ctx.lineWidth = 1.5;
    ctx.stroke();
  }
  const vinylSheen = ctx.createLinearGradient(
    vinylCx - vinylR,
    vinylCy - vinylR,
    vinylCx + vinylR,
    vinylCy + vinylR,
  );
  vinylSheen.addColorStop(0.38, "rgba(255, 255, 255, 0)");
  vinylSheen.addColorStop(0.5, "rgba(255, 255, 255, 0.11)");
  vinylSheen.addColorStop(0.62, "rgba(255, 255, 255, 0)");
  ctx.fillStyle = vinylSheen;
  ctx.fillRect(vinylCx - vinylR, vinylCy - vinylR, vinylR * 2, vinylR * 2);
  ctx.restore();

  // Vinyl center label & spindle hole
  ctx.save();
  ctx.beginPath();
  ctx.arc(vinylCx, vinylCy, vinylR * 0.31, 0, Math.PI * 2);
  ctx.fillStyle = pal.accent;
  ctx.fill();
  ctx.beginPath();
  ctx.arc(vinylCx, vinylCy, vinylR * 0.08, 0, Math.PI * 2);
  ctx.fillStyle = pal.vinylCore;
  ctx.fill();
  ctx.restore();

  // Cover art elevated card
  const coverRadius = isSquare ? 18 : 22;
  ctx.save();
  ctx.shadowColor = pal.isLight ? "rgba(15, 23, 42, 0.24)" : "rgba(0, 0, 0, 0.56)";
  ctx.shadowBlur = 46;
  ctx.shadowOffsetY = 18;
  drawRoundedRect(ctx, coverX, coverY, coverSize, coverSize, coverRadius);
  ctx.fillStyle = pal.badgeBg;
  ctx.fill();
  ctx.restore();

  if (coverImg) {
    ctx.save();
    drawRoundedRect(ctx, coverX, coverY, coverSize, coverSize, coverRadius);
    ctx.clip();
    const s = Math.min(coverImg.naturalWidth, coverImg.naturalHeight);
    const sx = (coverImg.naturalWidth - s) / 2;
    const sy = (coverImg.naturalHeight - s) / 2;
    ctx.drawImage(coverImg, sx, sy, s, s, coverX, coverY, coverSize, coverSize);
    ctx.restore();

    ctx.save();
    drawRoundedRect(ctx, coverX + 1, coverY + 1, coverSize - 2, coverSize - 2, coverRadius - 1);
    ctx.strokeStyle = pal.isLight ? "rgba(24, 24, 27, 0.12)" : "rgba(255, 255, 255, 0.22)";
    ctx.lineWidth = 2;
    ctx.stroke();
    ctx.restore();
  } else {
    ctx.save();
    ctx.fillStyle = pal.accent;
    ctx.font = `800 ${Math.round(coverSize * 0.3)}px ${fontFamily}`;
    ctx.textBaseline = "middle";
    ctx.textAlign = "center";
    ctx.fillText("♪", coverX + coverSize / 2, coverY + coverSize / 2 + 4);
    ctx.restore();
  }

  // 5. Track title, artist, and 5-bar equalizer
  const maxMetaW = width - pad * 2;
  const titleFontSize = isStory ? 60 : isSquare ? 44 : 54;
  const titleLineH = Math.round(titleFontSize * 1.18);
  let cursorY = coverY + coverSize + (isStory ? 64 : isSquare ? 30 : 44);

  ctx.save();
  ctx.font = `800 ${titleFontSize}px ${fontFamily}`;
  if ("letterSpacing" in ctx) {
    (ctx as CanvasRenderingContext2D & { letterSpacing: string }).letterSpacing = "-0.02em";
  }
  const wrappedTitle = wrapLines(ctx, [opts.title || "Gyro"], maxMetaW);
  const titleLines =
    wrappedTitle.length <= 2
      ? wrappedTitle
      : [wrappedTitle[0], truncateText(ctx, wrappedTitle.slice(1).join(" "), maxMetaW)];

  ctx.fillStyle = pal.text;
  ctx.textAlign = "center";
  ctx.textBaseline = "middle";
  if (!pal.isLight) {
    ctx.shadowColor = "rgba(0, 0, 0, 0.30)";
    ctx.shadowBlur = 18;
    ctx.shadowOffsetY = 4;
  }
  for (const line of titleLines) {
    ctx.fillText(line, width / 2, cursorY + titleLineH / 2);
    cursorY += titleLineH;
  }
  ctx.restore();

  const artistFontSize = isStory ? 38 : isSquare ? 28 : 34;
  cursorY += isSquare ? 8 : isStory ? 14 : 10;
  ctx.save();
  ctx.fillStyle = pal.muted;
  ctx.font = `600 ${artistFontSize}px ${fontFamily}`;
  ctx.textAlign = "center";
  ctx.textBaseline = "middle";
  ctx.fillText(truncateText(ctx, opts.artist || "", maxMetaW), width / 2, cursorY + artistFontSize * 0.5);
  cursorY += Math.round(artistFontSize * 1.25);
  ctx.restore();

  // Decorative equalizer bars
  const eqHeights = isSquare ? [11, 22, 15, 24, 13] : isStory ? [15, 28, 19, 32, 17] : [14, 26, 18, 30, 16];
  const eqBarW = isSquare ? 6.5 : 8;
  const eqGap = isSquare ? 7 : 9;
  const eqMaxH = Math.max(...eqHeights);
  const eqTotalW = eqHeights.length * eqBarW + (eqHeights.length - 1) * eqGap;
  cursorY += isStory ? 30 : isSquare ? 14 : 20;
  const eqStartX = (width - eqTotalW) / 2;

  ctx.save();
  ctx.fillStyle = pal.accent;
  eqHeights.forEach((h, idx) => {
    const bx = eqStartX + idx * (eqBarW + eqGap);
    const by = cursorY + (eqMaxH - h) / 2;
    drawRoundedRect(ctx, bx, by, eqBarW, h, eqBarW / 2);
    ctx.fill();
  });
  ctx.restore();
  cursorY += eqMaxH;

  // 6. Glassmorphic "Listening with" participant card
  const regionTop = cursorY + (isStory ? 40 : isSquare ? 18 : 24);
  const regionBottom = footerLineY - (isStory ? 40 : isSquare ? 18 : 24);
  const cardW = width - pad * 2;
  const cardPadX = isSquare ? 38 : 48;
  const cardPadY = isStory ? 44 : isSquare ? 22 : 30;
  const eyebrowSize = isSquare ? 20 : isStory ? 25 : 23;
  const avatarDiam = isSquare ? 84 : isStory ? 116 : 100;
  const avatarOverlap = isSquare ? 16 : 20;
  const nameFontSize = isSquare ? 30 : isStory ? 40 : 35;
  const nameLineH = Math.round(nameFontSize * 1.28);

  ctx.save();
  ctx.font = `700 ${nameFontSize}px ${fontFamily}`;
  const rawNameLines = wrapLines(ctx, [opts.participantsLabel || "Gyro"], cardW - cardPadX * 2);
  const nameLines =
    rawNameLines.length <= 2
      ? rawNameLines
      : [rawNameLines[0], truncateText(ctx, rawNameLines.slice(1).join(" "), cardW - cardPadX * 2)];
  ctx.restore();

  const totalAvatarBubbles = visibleParticipants.length + (extraCount > 0 ? 1 : 0);
  const hasAvatars = totalAvatarBubbles > 0;
  const gapAfterEyebrow = isSquare ? 14 : isStory ? 26 : 20;
  const gapAfterAvatars = isSquare ? 14 : isStory ? 26 : 20;
  const cardContentH =
    eyebrowSize +
    (hasAvatars ? gapAfterEyebrow + avatarDiam : 0) +
    gapAfterAvatars +
    nameLines.length * nameLineH;
  const cardH = cardPadY * 2 + cardContentH;
  const cardY = Math.round(
    regionTop + Math.max(0, (regionBottom - regionTop - cardH) / 2),
  );

  // Glass box
  ctx.save();
  drawRoundedRect(ctx, pad, cardY, cardW, cardH, isSquare ? 28 : 34);
  ctx.fillStyle = pal.isLight ? "rgba(24, 24, 27, 0.055)" : "rgba(255, 255, 255, 0.09)";
  ctx.fill();
  ctx.strokeStyle = pal.isLight ? "rgba(24, 24, 27, 0.10)" : "rgba(255, 255, 255, 0.18)";
  ctx.lineWidth = 2;
  ctx.stroke();
  ctx.restore();

  let innerY = cardY + cardPadY;

  // Eyebrow ("ESCUCHANDO CON")
  ctx.save();
  ctx.fillStyle = pal.accent;
  ctx.font = `800 ${eyebrowSize}px ${fontFamily}`;
  if ("letterSpacing" in ctx) {
    (ctx as CanvasRenderingContext2D & { letterSpacing: string }).letterSpacing = "0.14em";
  }
  ctx.textAlign = "center";
  ctx.textBaseline = "middle";
  ctx.fillText(opts.eyebrow.toUpperCase(), width / 2, innerY + eyebrowSize / 2);
  ctx.restore();
  innerY += eyebrowSize + gapAfterEyebrow;

  // Overlapping circular avatar cluster
  if (hasAvatars) {
    const step = avatarDiam - avatarOverlap;
    const clusterW = avatarDiam + (totalAvatarBubbles - 1) * step;
    const startAx = (width - clusterW) / 2;
    const cy = innerY + avatarDiam / 2;
    const r = avatarDiam / 2;

    for (let i = 0; i < visibleParticipants.length; i++) {
      const person = visibleParticipants[i];
      const img = avatarImgs[i];
      const cx = startAx + r + i * step;

      // Clean cutout ring around overlapping avatar
      ctx.save();
      ctx.beginPath();
      ctx.arc(cx, cy, r + 4, 0, Math.PI * 2);
      ctx.fillStyle = pal.isLight ? "#f5f5f4" : pal.bgMid;
      ctx.fill();
      ctx.restore();

      // Avatar circle fill or photo
      ctx.save();
      ctx.beginPath();
      ctx.arc(cx, cy, r, 0, Math.PI * 2);
      ctx.clip();

      if (img) {
        const s = Math.min(img.naturalWidth, img.naturalHeight);
        const sx = (img.naturalWidth - s) / 2;
        const sy = (img.naturalHeight - s) / 2;
        ctx.drawImage(img, sx, sy, s, s, cx - r, cy - r, avatarDiam, avatarDiam);
      } else {
        const [c1, c2] = avatarGradientColors(person.name);
        const ag = ctx.createLinearGradient(cx - r, cy - r, cx + r, cy + r);
        ag.addColorStop(0, c1);
        ag.addColorStop(1, c2);
        ctx.fillStyle = ag;
        ctx.fillRect(cx - r, cy - r, avatarDiam, avatarDiam);

        ctx.fillStyle = "#ffffff";
        ctx.font = `800 ${Math.round(avatarDiam * 0.36)}px ${fontFamily}`;
        ctx.textAlign = "center";
        ctx.textBaseline = "middle";
        ctx.fillText(avatarInitials(person.name), cx, cy + 2);
      }
      ctx.restore();

      // Subtle ring (warm gold tint for host, hairline white/dark for guests)
      ctx.save();
      ctx.beginPath();
      ctx.arc(cx, cy, r, 0, Math.PI * 2);
      ctx.strokeStyle = person.isHost
        ? "#fbbf24"
        : pal.isLight
          ? "rgba(24, 24, 27, 0.16)"
          : "rgba(255, 255, 255, 0.28)";
      ctx.lineWidth = person.isHost ? 3 : 2;
      ctx.stroke();
      ctx.restore();
    }

    if (extraCount > 0) {
      const cx = startAx + r + visibleParticipants.length * step;
      ctx.save();
      ctx.beginPath();
      ctx.arc(cx, cy, r + 4, 0, Math.PI * 2);
      ctx.fillStyle = pal.isLight ? "#f5f5f4" : pal.bgMid;
      ctx.fill();

      ctx.beginPath();
      ctx.arc(cx, cy, r, 0, Math.PI * 2);
      ctx.fillStyle = pal.isLight ? "rgba(24, 24, 27, 0.10)" : "rgba(255, 255, 255, 0.16)";
      ctx.fill();
      ctx.strokeStyle = pal.isLight ? "rgba(24, 24, 27, 0.16)" : "rgba(255, 255, 255, 0.26)";
      ctx.lineWidth = 2;
      ctx.stroke();

      ctx.fillStyle = pal.text;
      ctx.font = `800 ${Math.round(avatarDiam * 0.32)}px ${fontFamily}`;
      ctx.textAlign = "center";
      ctx.textBaseline = "middle";
      ctx.fillText(`+${extraCount}`, cx, cy + 1);
      ctx.restore();
    }

    innerY += avatarDiam + gapAfterAvatars;
  }

  // Participants names
  ctx.save();
  ctx.fillStyle = pal.text;
  ctx.font = `700 ${nameFontSize}px ${fontFamily}`;
  ctx.textAlign = "center";
  ctx.textBaseline = "middle";
  for (const line of nameLines) {
    ctx.fillText(line, width / 2, innerY + nameLineH / 2);
    innerY += nameLineH;
  }
  ctx.restore();

  // 7. Footer separator + Gyro logo & SPIN MODE label
  ctx.save();
  ctx.strokeStyle = pal.isLight ? "rgba(24, 24, 27, 0.09)" : "rgba(255, 255, 255, 0.13)";
  ctx.lineWidth = 2;
  ctx.beginPath();
  ctx.moveTo(pad, footerLineY);
  ctx.lineTo(width - pad, footerLineY);
  ctx.stroke();
  ctx.restore();

  const footerY = height - Math.round((height - footerLineY) / 2);
  const logoSize = 50;
  if (logoImg) {
    ctx.drawImage(logoImg, pad, footerY - logoSize / 2, logoSize, logoSize);
  } else {
    ctx.beginPath();
    ctx.arc(pad + 18, footerY, 16, 0, Math.PI * 2);
    ctx.fillStyle = pal.accent;
    ctx.fill();

    ctx.beginPath();
    ctx.arc(pad + 18, footerY, 5.5, 0, Math.PI * 2);
    ctx.fillStyle = pal.vinylCore;
    ctx.fill();
  }

  ctx.save();
  ctx.textBaseline = "middle";
  ctx.fillStyle = pal.text;
  ctx.globalAlpha = 0.88;
  ctx.font = `800 36px ${fontFamily}`;
  ctx.fillText("Gyro", pad + (logoImg ? logoSize + 16 : 48), footerY + 1);

  ctx.globalAlpha = 0.65;
  ctx.fillStyle = pal.muted;
  ctx.font = `700 24px ${fontFamily}`;
  if ("letterSpacing" in ctx) {
    (ctx as CanvasRenderingContext2D & { letterSpacing: string }).letterSpacing = "0.12em";
  }
  ctx.textAlign = "right";
  ctx.fillText(opts.footerTag.toUpperCase(), width - pad, footerY + 1);
  ctx.restore();
}
