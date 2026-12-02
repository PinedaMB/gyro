import type {
  IntegrationsSettings,
  LyricsAlign,
  LyricsFontSize,
  RecentSearchEntry,
  SpinRecentRoom,
} from "../types";

const KEYS = {
  recentSearches: "gyrotube.recent_searches_v1",
  pinnedPlaylists: "gyrotube.pinned_playlists_v1",
  recentPlayedAt: "gyrotube.recent_played_at_v1",
  hiddenTracks: "gyrotube.hidden_tracks_v1",
  downloadedPlaylists: "gyrotube.downloaded_playlists_v1",
  spinDisplayName: "gyrotube.spin_display_name_v1",
  spinAvatar: "gyrotube.spin_avatar_v1",
  spinRecentRooms: "gyrotube.spin_recent_rooms_v1",
  sponsorBlockEnabled: "gyrotube.sponsorblock_enabled_v1",
  animatedCoversEnabled: "gyrotube.animated_covers_enabled_v1",
  partyAnimatedBackdrop: "gyrotube.party_animated_backdrop_v1",
  lastSeenChangelogVersion: "gyrotube.last_seen_changelog_v1",
  lyricsOffsets: "gyrotube.lyrics_offsets_v1",
  showRomanization: "gyrotube.show_romanization_v1",
  showTranslation: "gyrotube.show_translation_v1",
  translationLang: "gyrotube.translation_lang_v1",
  lyricsFontSize: "gyrotube.lyrics_font_size_v1",
  lyricsAlign: "gyrotube.lyrics_align_v1",
  integrations: "gyrotube.integrations_v1",
} as const;

function readJson<T>(key: string): T | null {
  if (typeof localStorage === "undefined") return null;
  try {
    const raw = localStorage.getItem(key);
    return raw ? (JSON.parse(raw) as T) : null;
  } catch {
    return null;
  }
}

function writeJson(key: string, value: unknown): void {
  if (typeof localStorage === "undefined") return;
  try {
    localStorage.setItem(key, JSON.stringify(value));
  } catch {
    // ignore storage quota errors
  }
}

export function readRecentSearches(): RecentSearchEntry[] {
  const parsed = readJson<unknown>(KEYS.recentSearches);
  return Array.isArray(parsed) ? (parsed as RecentSearchEntry[]).slice(0, 10) : [];
}

export function writeRecentSearches(entries: RecentSearchEntry[]): void {
  writeJson(KEYS.recentSearches, entries);
}

export function readPinnedPlaylistIds(): string[] {
  const parsed = readJson<unknown>(KEYS.pinnedPlaylists);
  return Array.isArray(parsed)
    ? parsed.filter((x): x is string => typeof x === "string").slice(0, 4)
    : [];
}

export function writePinnedPlaylistIds(ids: string[]): void {
  writeJson(KEYS.pinnedPlaylists, ids);
}

export function readRecentPlayedAt(): Record<string, number> {
  const parsed = readJson<unknown>(KEYS.recentPlayedAt);
  return parsed && typeof parsed === "object" && !Array.isArray(parsed)
    ? (parsed as Record<string, number>)
    : {};
}

export function writeRecentPlayedAt(map: Record<string, number>): void {
  writeJson(KEYS.recentPlayedAt, map);
}

export function readHiddenTrackIds(): Set<string> {
  const parsed = readJson<unknown>(KEYS.hiddenTracks);
  return Array.isArray(parsed)
    ? new Set(parsed.filter((x): x is string => typeof x === "string"))
    : new Set();
}

export function writeHiddenTrackIds(ids: Set<string>): void {
  writeJson(KEYS.hiddenTracks, [...ids]);
}

export function readDownloadedPlaylistKeys(): Set<string> {
  const parsed = readJson<unknown>(KEYS.downloadedPlaylists);
  return Array.isArray(parsed)
    ? new Set(parsed.filter((x): x is string => typeof x === "string"))
    : new Set();
}

export function writeDownloadedPlaylistKeys(keys: Set<string>): void {
  writeJson(KEYS.downloadedPlaylists, [...keys]);
}

export function readSpinDisplayName(): string {
  if (typeof localStorage === "undefined") return "";
  try {
    return localStorage.getItem(KEYS.spinDisplayName) ?? "";
  } catch {
    return "";
  }
}

export function writeSpinDisplayName(name: string): void {
  if (typeof localStorage === "undefined") return;
  try {
    localStorage.setItem(KEYS.spinDisplayName, name);
  } catch {
    // ignore
  }
}

export function readSpinAvatar(): string | null {
  if (typeof localStorage === "undefined") return null;
  try {
    const raw = localStorage.getItem(KEYS.spinAvatar);
    if (!raw) return null;
    if (
      raw.startsWith("data:image/webp;base64,") ||
      raw.startsWith("data:image/jpeg;base64,") ||
      raw.startsWith("data:image/png;base64,")
    ) {
      return raw;
    }
    return null;
  } catch {
    return null;
  }
}

export function writeSpinAvatar(avatar: string | null): void {
  if (typeof localStorage === "undefined") return;
  try {
    if (avatar && avatar.trim()) {
      localStorage.setItem(KEYS.spinAvatar, avatar.trim());
    } else {
      localStorage.removeItem(KEYS.spinAvatar);
    }
  } catch {
    // ignore
  }
}

export function readSpinRecentRooms(): SpinRecentRoom[] {
  const parsed = readJson<unknown>(KEYS.spinRecentRooms);
  if (!Array.isArray(parsed)) return [];
  return parsed
    .filter(
      (x): x is SpinRecentRoom =>
        Boolean(x) &&
        typeof x === "object" &&
        typeof (x as SpinRecentRoom).code === "string" &&
        typeof (x as SpinRecentRoom).hostName === "string",
    )
    .slice(0, 3);
}

export function writeSpinRecentRooms(rooms: SpinRecentRoom[]): void {
  writeJson(KEYS.spinRecentRooms, rooms.slice(0, 3));
}

export function readSponsorBlockEnabled(): boolean {
  if (typeof localStorage === "undefined") return true;
  try {
    const raw = localStorage.getItem(KEYS.sponsorBlockEnabled);
    if (raw === "0" || raw === "false") return false;
    return true;
  } catch {
    return true;
  }
}

export function writeSponsorBlockEnabled(enabled: boolean): void {
  if (typeof localStorage === "undefined") return;
  try {
    localStorage.setItem(KEYS.sponsorBlockEnabled, enabled ? "1" : "0");
  } catch {
    // ignore
  }
}

export function readAnimatedCoversEnabled(): boolean {
  if (typeof localStorage === "undefined") return true;
  try {
    const raw = localStorage.getItem(KEYS.animatedCoversEnabled);
    if (raw === "0" || raw === "false") return false;
    return true;
  } catch {
    return true;
  }
}

export function writeAnimatedCoversEnabled(enabled: boolean): void {
  if (typeof localStorage === "undefined") return;
  try {
    localStorage.setItem(KEYS.animatedCoversEnabled, enabled ? "1" : "0");
  } catch {
    // ignore
  }
}

export function readPartyAnimatedBackdrop(): boolean {
  if (typeof localStorage === "undefined") return false;
  try {
    const raw = localStorage.getItem(KEYS.partyAnimatedBackdrop);
    return raw === "1" || raw === "true";
  } catch {
    return false;
  }
}

export function writePartyAnimatedBackdrop(enabled: boolean): void {
  if (typeof localStorage === "undefined") return;
  try {
    localStorage.setItem(KEYS.partyAnimatedBackdrop, enabled ? "1" : "0");
  } catch {
    // ignore
  }
}

export function readLastSeenChangelogVersion(): string | null {
  if (typeof localStorage === "undefined") return null;
  try {
    const raw = localStorage.getItem(KEYS.lastSeenChangelogVersion);
    return raw && raw.trim() ? raw.trim() : null;
  } catch {
    return null;
  }
}

export function writeLastSeenChangelogVersion(version: string): void {
  if (typeof localStorage === "undefined") return;
  try {
    localStorage.setItem(KEYS.lastSeenChangelogVersion, version.trim());
  } catch {
    // ignore
  }
}

export function readLyricsOffsets(): Record<string, number> {
  const parsed = readJson<unknown>(KEYS.lyricsOffsets);
  if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) return {};
  const out: Record<string, number> = {};
  for (const [k, v] of Object.entries(parsed as Record<string, unknown>)) {
    if (typeof v === "number" && Number.isFinite(v) && v !== 0) {
      out[k] = Math.max(-10, Math.min(10, Math.round(v * 10) / 10));
    }
  }
  return out;
}

export function writeLyricsOffsets(map: Record<string, number>): void {
  const entries = Object.entries(map).filter(
    ([, v]) => typeof v === "number" && Number.isFinite(v) && v !== 0,
  );
  const trimmed = entries.slice(-200);
  writeJson(KEYS.lyricsOffsets, Object.fromEntries(trimmed));
}

export function readShowRomanization(): boolean {
  if (typeof localStorage === "undefined") return true;
  try {
    const raw = localStorage.getItem(KEYS.showRomanization);
    if (raw === "0" || raw === "false") return false;
    return true;
  } catch {
    return true;
  }
}

export function writeShowRomanization(show: boolean): void {
  if (typeof localStorage === "undefined") return;
  try {
    localStorage.setItem(KEYS.showRomanization, show ? "1" : "0");
  } catch {
    // ignore
  }
}

export function readShowTranslation(): boolean {
  if (typeof localStorage === "undefined") return false;
  try {
    return localStorage.getItem(KEYS.showTranslation) === "1";
  } catch {
    return false;
  }
}

export function writeShowTranslation(show: boolean): void {
  if (typeof localStorage === "undefined") return;
  try {
    localStorage.setItem(KEYS.showTranslation, show ? "1" : "0");
  } catch {
    // ignore
  }
}

export function readTranslationLang(): "es" | "en" | null {
  if (typeof localStorage === "undefined") return null;
  try {
    const raw = localStorage.getItem(KEYS.translationLang);
    if (raw === "es" || raw === "en") return raw;
  } catch {
    // ignore
  }
  return null;
}

export function writeTranslationLang(lang: "es" | "en"): void {
  if (typeof localStorage === "undefined") return;
  try {
    localStorage.setItem(KEYS.translationLang, lang);
  } catch {
    // ignore
  }
}

export function readLyricsFontSize(): LyricsFontSize {
  if (typeof localStorage === "undefined") return "md";
  try {
    const raw = localStorage.getItem(KEYS.lyricsFontSize);
    if (raw === "sm" || raw === "md" || raw === "lg") return raw;
  } catch {
    // ignore
  }
  return "md";
}

export function writeLyricsFontSize(size: LyricsFontSize): void {
  if (typeof localStorage === "undefined") return;
  try {
    localStorage.setItem(KEYS.lyricsFontSize, size);
  } catch {
    // ignore
  }
}

export function readLyricsAlign(): LyricsAlign {
  if (typeof localStorage === "undefined") return "left";
  try {
    const raw = localStorage.getItem(KEYS.lyricsAlign);
    if (raw === "left" || raw === "center" || raw === "right") return raw;
  } catch {
    // ignore
  }
  return "left";
}

export function writeLyricsAlign(align: LyricsAlign): void {
  if (typeof localStorage === "undefined") return;
  try {
    localStorage.setItem(KEYS.lyricsAlign, align);
  } catch {
    // ignore
  }
}

export const DEFAULT_INTEGRATIONS: IntegrationsSettings = {
  discordRpcEnabled: false,
  discordClientId: "",
  listenBrainzEnabled: false,
  listenBrainzToken: "",
  lastFmEnabled: false,
  lastFmApiKey: "",
  lastFmApiSecret: "",
  lastFmSessionKey: "",
};

export function readIntegrationsSettings(): IntegrationsSettings {
  const parsed = readJson<Partial<IntegrationsSettings>>(KEYS.integrations);
  if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) {
    return { ...DEFAULT_INTEGRATIONS };
  }
  return {
    discordRpcEnabled: Boolean(parsed.discordRpcEnabled),
    discordClientId: typeof parsed.discordClientId === "string" ? parsed.discordClientId : "",
    listenBrainzEnabled: Boolean(parsed.listenBrainzEnabled),
    listenBrainzToken: typeof parsed.listenBrainzToken === "string" ? parsed.listenBrainzToken : "",
    lastFmEnabled: Boolean(parsed.lastFmEnabled),
    lastFmApiKey: typeof parsed.lastFmApiKey === "string" ? parsed.lastFmApiKey : "",
    lastFmApiSecret: typeof parsed.lastFmApiSecret === "string" ? parsed.lastFmApiSecret : "",
    lastFmSessionKey: typeof parsed.lastFmSessionKey === "string" ? parsed.lastFmSessionKey : "",
  };
}

export function writeIntegrationsSettings(settings: IntegrationsSettings): void {
  writeJson(KEYS.integrations, settings);
}
