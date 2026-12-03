import type { LyricsData, SyncedLyricLine } from "./types";

export const SECTION_HEADER_RE = /^\[[^\]]{1,40}\]$/;

export interface PlainStanzaLine {
  text: string;
  isHeader: boolean;
  selectableIdx: number | null;
}

export interface ParsedPlainLyrics {
  stanzas: PlainStanzaLine[][];
  selectable: string[];
}

export function parsePlainStanzas(text: string): ParsedPlainLyrics {
  const selectable: string[] = [];
  const rawBlocks = text
    .trim()
    .split(/\r?\n\s*\r?\n+/)
    .map((block) =>
      block
        .split(/\r?\n/)
        .map((l) => l.trim())
        .filter((l) => l.length > 0),
    )
    .filter((lines) => lines.length > 0);

  // Many static sources (e.g. YouTube Music) omit blank lines completely, producing a
  // single 30-60 line wall of text. Chunk into 4-line quatrains for comfortable reading
  // when there are no blank-line breaks or explicit [Section] headers.
  const normalizedBlocks: string[][] =
    rawBlocks.length === 1 &&
    rawBlocks[0].length >= 8 &&
    !rawBlocks[0].some((l) => SECTION_HEADER_RE.test(l))
      ? Array.from({ length: Math.ceil(rawBlocks[0].length / 4) }, (_, idx) =>
          rawBlocks[0].slice(idx * 4, idx * 4 + 4),
        )
      : rawBlocks;

  const stanzas: PlainStanzaLine[][] = normalizedBlocks.map((block) =>
    block.map((line) => {
      if (SECTION_HEADER_RE.test(line)) {
        return { text: line.slice(1, -1).trim(), isHeader: true, selectableIdx: null };
      }
      const selectableIdx = selectable.length;
      selectable.push(line);
      return { text: line, isHeader: false, selectableIdx };
    }),
  );

  return { stanzas, selectable };
}

export function isWaitingForFirstLyric(
  lyrics: LyricsData,
  activeIndex: number | null,
  positionSecs: number,
): boolean {
  if (lyrics.type !== "Synced" || lyrics.lines.length === 0) return false;
  const first = lyrics.lines[0];
  return activeIndex == null && first.time_secs >= 3 && positionSecs < first.time_secs;
}

export type LyricLineAlign = "left" | "center" | "right";

const GROUP_AGENT_IDS = new Set(["group", "v1000", "all", "both", "chorus"]);
const OPPOSITE_SINGLE_AGENT_IDS = new Set(["v2", "opposite", "right"]);

export function isGroupAgent(agent?: string | null): boolean {
  const normalized = agent?.trim().toLowerCase();
  return Boolean(normalized && GROUP_AGENT_IDS.has(normalized));
}

export function getPrimaryLyricAgent(lines: SyncedLyricLine[]): string | null {
  let firstAgent: string | null = null;
  let hasMultiplePersons = false;
  let hasUntaggedLine = false;

  for (const line of lines) {
    const agent = line.agent?.trim();
    if (!agent) {
      hasUntaggedLine = true;
      continue;
    }
    if (isGroupAgent(agent)) continue;
    if (!firstAgent) {
      firstAgent = agent;
    } else if (agent !== firstAgent) {
      hasMultiplePersons = true;
    }
  }

  if (hasMultiplePersons) {
    return firstAgent;
  }
  if (firstAgent && hasUntaggedLine && OPPOSITE_SINGLE_AGENT_IDS.has(firstAgent.toLowerCase())) {
    return "v1";
  }
  return null;
}

export function getLyricLineAlign(
  line: SyncedLyricLine,
  primaryAgent: string | null,
): LyricLineAlign {
  if (isGroupAgent(line.agent)) {
    return "center";
  }
  const agent = line.agent?.trim();
  if (primaryAgent && agent && agent !== primaryAgent) {
    return "right";
  }
  return "left";
}

export function isInstrumentalInterlude(
  lines: SyncedLyricLine[],
  nextIndex: number,
  positionSecs: number,
  minGapSecs = 5.0,
): boolean {
  if (nextIndex <= 0 || nextIndex >= lines.length) return false;
  const prev = lines[nextIndex - 1];
  const next = lines[nextIndex];
  const prevEnd =
    prev.end_secs != null && prev.end_secs > prev.time_secs
      ? prev.end_secs
      : prev.time_secs + 3.0;
  if (next.time_secs - prevEnd < minGapSecs) return false;
  return positionSecs >= prevEnd + 0.35 && positionSecs < next.time_secs - 0.15;
}

/**
 * Asymmetric forward-reading opacity curve: upcoming lines stay clearer
 * than already-sung lines so the listener can comfortably read ahead.
 */
export function computeLyricOpacity(idx: number, activeIndex: number | null): number {
  if (activeIndex == null) {
    if (idx === 0) return 0.84;
    if (idx === 1) return 0.56;
    return 0.34;
  }
  if (idx === activeIndex) return 1.0;
  const delta = idx - activeIndex;
  if (delta === 1) return 0.58;
  if (delta === 2) return 0.38;
  if (delta > 2) return 0.24;
  if (delta === -1) return 0.34;
  return 0.2;
}

export const MAX_SELECTED_LYRIC_LINES = 5;
const INSTRUMENTAL_ONLY_RE = /^[\s♪♫♬♩•·…\-—]+$/;

export function isSelectableLyricText(text: string): boolean {
  return text.trim().length > 0 && !INSTRUMENTAL_ONLY_RE.test(text);
}

export function buildContiguousLyricRange(
  from: number,
  to: number,
  isSelectable: (idx: number) => boolean,
): number[] {
  const start = Math.min(from, to);
  const end = Math.max(from, to);
  const out: number[] = [];
  for (let i = start; i <= end; i++) {
    if (isSelectable(i)) out.push(i);
  }
  return out;
}

export function toggleContiguousLyricSelection(
  current: number[],
  idx: number,
  isSelectable: (idx: number) => boolean,
  maxLines = MAX_SELECTED_LYRIC_LINES,
): number[] {
  if (!isSelectable(idx)) return current;
  if (current.length === 0) return [idx];

  const sorted = current.toSorted((a, b) => a - b);
  const min = sorted[0];
  const max = sorted[sorted.length - 1];

  if (sorted.includes(idx)) {
    if (sorted.length === 1) return [];
    if (idx === min) return sorted.slice(1);
    if (idx === max) return sorted.slice(0, -1);
    return sorted.slice(0, sorted.indexOf(idx) + 1);
  }

  const candidate = buildContiguousLyricRange(Math.min(min, idx), Math.max(max, idx), isSelectable);
  return candidate.length <= maxLines ? candidate : [idx];
}

/**
 * Silky vertical scroll animation for synced lyrics containers using easeOutQuart.
 * Returns a cancel callback so manual user scrolling or a new line immediately takes over.
 */
export function smoothScrollToLyric(
  container: HTMLElement | null,
  target: HTMLElement | null,
  anchorRatio = 0.42,
  durationMs = 520,
): () => void {
  if (!container || !target) return () => {};
  const containerRect = container.getBoundingClientRect();
  const targetRect = target.getBoundingClientRect();
  const desiredTop =
    container.scrollTop +
    (targetRect.top - containerRect.top) -
    container.clientHeight * anchorRatio +
    targetRect.height * 0.5;
  const maxScroll = Math.max(0, container.scrollHeight - container.clientHeight);
  const end = Math.max(0, Math.min(maxScroll, desiredTop));
  const start = container.scrollTop;
  const delta = end - start;

  if (Math.abs(delta) < 1) return () => {};

  const reduceMotion =
    typeof window !== "undefined" &&
    typeof window.matchMedia === "function" &&
    window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  if (reduceMotion || durationMs <= 0) {
    container.scrollTop = end;
    return () => {};
  }

  let rafId = 0;
  let cancelled = false;
  const t0 = performance.now();

  const step = (now: number) => {
    if (cancelled) return;
    const progress = Math.min(1, (now - t0) / durationMs);
    // easeOutQuart: silky deceleration with zero bounce
    const eased = 1 - Math.pow(1 - progress, 4);
    container.scrollTop = start + delta * eased;
    if (progress < 1) {
      rafId = requestAnimationFrame(step);
    }
  };

  rafId = requestAnimationFrame(step);
  return () => {
    cancelled = true;
    if (rafId) cancelAnimationFrame(rafId);
  };
}
