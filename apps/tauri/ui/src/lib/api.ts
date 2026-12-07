import { invoke } from "@tauri-apps/api/core";
import type {
  AlbumExtras,
  Artist,
  ArtistDetails,
  ExternalPlaylistPreview,
  Genre,
  HomeFeed,
  InitialAppData,
  LastFmCreds,
  LyricsData,
  LyricsSourceOption,
  Playlist,
  RelatedFeed,
  SearchResults,
  SessionState,
  SpinStatus,
  SponsorSegment,
  StreamInfo,
  Track,
  UserPlaylist,
  VideoStreamInfo,
} from "./types";

declare global {
  interface Window {
    __TAURI_INTERNALS__?: unknown;
  }
}

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && Boolean(window.__TAURI_INTERNALS__);
}

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (!isTauriRuntime()) {
    throw new Error(`Tauri runtime not available for command "${cmd}"`);
  }
  return invoke<T>(cmd, args);
}

export const api = {
  loadInitialState: (): Promise<InitialAppData> => call("load_initial_state"),
  saveSession: (session: SessionState): Promise<void> => call("save_session", { session }),
  saveFavorites: (favorites: Track[]): Promise<void> => call("save_favorites_cmd", { favorites }),
  saveRecentTracks: (tracks: Track[]): Promise<void> =>
    call("save_recent_tracks_cmd", { tracks }),
  saveUserPlaylists: (playlists: UserPlaylist[]): Promise<void> =>
    call("save_user_playlists_cmd", { playlists }),
  saveSearchHistory: (history: string[]): Promise<void> =>
    call("save_search_history_cmd", { history }),
  saveFollowedArtists: (artists: Artist[]): Promise<void> =>
    call("save_followed_artists_cmd", { artists }),

  getHomeFeed: (forceRefresh = false, country: string | null = null): Promise<HomeFeed> =>
    call("get_home_feed", { forceRefresh, country }),
  getGenres: (forceRefresh = false): Promise<Genre[]> =>
    call("get_genres", { forceRefresh }),
  getGenrePlaylists: (genreId: string): Promise<[string, Playlist[]]> =>
    call("get_genre_playlists", { genreId }),
  searchAll: (query: string): Promise<SearchResults> => call("search_all", { query }),
  getSearchSuggestions: (query: string): Promise<import("./types").SearchSuggestions> =>
    call("get_search_suggestions", { query }),
  getArtist: (artistId: string, fallbackName: string): Promise<ArtistDetails> =>
    call("get_artist", { artistId, fallbackName }),
  getAlbumTracks: (albumId: string): Promise<[string, Track[]]> =>
    call("get_album_tracks", { albumId }),
  getAlbumExtras: (albumId: string): Promise<AlbumExtras> =>
    call("get_album_extras", { albumId }),
  getPlaylistTracks: (playlistId: string): Promise<[string, Track[]]> =>
    call("get_playlist_tracks", { playlistId }),
  getRadioTracks: (trackId: string): Promise<Track[]> =>
    call("get_radio_tracks", { trackId }),
  getPlaylistRadio: (playlistId: string): Promise<Track[]> =>
    call("get_playlist_radio", { playlistId }),
  getRelatedForTrack: (trackId: string): Promise<RelatedFeed> =>
    call("get_related_for_track", { trackId }),
  getLyrics: (
    title: string,
    artist: string,
    durationSecs?: number | null,
    trackId?: string | null,
  ): Promise<LyricsData> =>
    call("get_lyrics", {
      trackId: trackId ?? null,
      title,
      artist,
      durationSecs: durationSecs ?? null,
    }),
  getLyricsSources: (
    title: string,
    artist: string,
    durationSecs?: number | null,
    trackId?: string | null,
  ): Promise<LyricsSourceOption[]> =>
    call("get_lyrics_sources", {
      trackId: trackId ?? null,
      title,
      artist,
      durationSecs: durationSecs ?? null,
    }),
  translateLyrics: (
    cacheKey: string,
    lines: string[],
    targetLang: string,
  ): Promise<string[]> =>
    call("translate_lyrics", { cacheKey, lines, targetLang }),
  getAnimatedCover: (
    title: string,
    artist: string,
    album?: string | null,
  ): Promise<import("./types").AnimatedCoverUrls | null> =>
    call("get_animated_cover", {
      title,
      artist,
      album: album ?? null,
    }),

  resolveAudioStream: (track: Track): Promise<StreamInfo> =>
    call("resolve_audio_stream", { track }),
  resolveVideoStream: (trackId: string, maxHeight = 720): Promise<VideoStreamInfo> =>
    call("resolve_video_stream", { trackId, maxHeight }),
  findCounterpartTrack: (track: Track, wantVideo: boolean): Promise<Track | null> =>
    call("find_counterpart_track", { track, wantVideo }),
  getSponsorBlockSegments: (trackId: string): Promise<SponsorSegment[]> =>
    call("get_sponsorblock_segments", { trackId }),
  fetchSpotifyPlaylist: (url: string): Promise<ExternalPlaylistPreview> =>
    call("fetch_spotify_playlist", { url }),
  matchExternalTrack: (
    title: string,
    artist: string,
    durationSecs?: number | null,
  ): Promise<Track | null> =>
    call("match_external_track", {
      title,
      artist,
      durationSecs: durationSecs ?? null,
    }),
  prefetchAudio: (track: Track): Promise<void> => call("prefetch_audio", { track }),
  cancelStaleStreams: (keepIds: string[]): Promise<void> =>
    call("cancel_stale_streams", { keepIds }),
  getCacheBytes: (): Promise<number> => call("get_cache_bytes"),
  clearAudioCache: (): Promise<void> => call("clear_audio_cache"),
  listDownloadedTracks: (): Promise<string[]> => call("list_downloaded_tracks"),
  downloadTrackOffline: (track: Track): Promise<string> =>
    call("download_track_offline", { track }),
  removeDownloadedTracks: (trackIds: string[]): Promise<void> =>
    call("remove_downloaded_tracks", { trackIds }),
  getDownloadsBytes: (): Promise<number> => call("get_downloads_bytes"),
  clearAllDownloads: (): Promise<void> => call("clear_all_downloads"),
  getOfflineCoverBaseUrl: (): Promise<string> => call("get_offline_cover_base_url"),

  spinStatus: (): Promise<SpinStatus> => call("spin_status"),
  spinStartLocal: (): Promise<SpinStatus> => call("spin_start_local"),
  spinStopLocal: (): Promise<SpinStatus> => call("spin_stop_local"),
  spinSetAllowControls: (allow: boolean): Promise<SpinStatus> =>
    call("spin_set_allow_controls", { allow }),
  spinStartRemoteHost: (displayName?: string, avatar?: string | null): Promise<SpinStatus> =>
    call("spin_start_remote_host", {
      displayName: displayName?.trim() || null,
      avatar: avatar || null,
    }),
  spinStopRemote: (): Promise<SpinStatus> => call("spin_stop_remote"),
  spinJoinRemote: (
    code: string,
    displayName?: string,
    avatar?: string | null,
  ): Promise<SpinStatus> =>
    call("spin_join_remote", {
      code,
      displayName: displayName?.trim() || null,
      avatar: avatar || null,
    }),
  spinUpdateProfile: (displayName?: string, avatar?: string | null): Promise<void> =>
    call("spin_update_profile", {
      displayName: displayName?.trim() || null,
      avatar: avatar || null,
    }),
  spinRemoteControl: (action: "play_pause" | "next" | "prev"): Promise<void> =>
    call("spin_remote_control", { action }),
  spinRemoteSeek: (positionSecs: number): Promise<void> =>
    call("spin_remote_seek", { positionSecs }),
  spinRemoteMoveQueue: (from: number, to: number): Promise<void> =>
    call("spin_remote_move_queue", { from, to }),
  spinRemoteResync: (): Promise<void> => call("spin_remote_resync"),
  spinKickGuest: (guestId: string): Promise<SpinStatus> =>
    call("spin_kick_guest", { guestId }),
  spinRemoteAddTrack: (track: Track, guestName?: string): Promise<void> =>
    call("spin_remote_add_track", {
      track,
      guestName: guestName?.trim() || null,
    }),
  spinSyncSnapshot: (payload: {
    isPlaying: boolean;
    positionSecs: number;
    sourceName: string;
    currentIndex: number | null;
    queue: Track[];
    displayName?: string;
    avatar?: string | null;
    addedBy?: Record<string, string>;
  }): Promise<void> =>
    call("spin_sync_snapshot", {
      isPlaying: payload.isPlaying,
      positionSecs: payload.positionSecs,
      sourceName: payload.sourceName,
      currentIndex: payload.currentIndex,
      queue: payload.queue,
      displayName: payload.displayName?.trim() || null,
      avatar: payload.avatar ?? "",
      addedBy: payload.addedBy ?? null,
    }),
  getAppVersion: (): Promise<string> => call("get_app_version"),
  checkForUpdates: (): Promise<{
    current_version: string;
    latest_version: string | null;
    update_available: boolean;
    can_auto_install: boolean;
    release_url: string;
    download_url: string | null;
    notes: string | null;
  }> => call("check_for_updates"),
  installUpdate: (): Promise<void> => call("install_update"),
  openExternalUrl: (url: string): Promise<void> => call("open_external_url", { url }),
  saveLyricsCardPng: (filename: string, pngBytes: Uint8Array): Promise<string> =>
    call("save_lyrics_card_png", { filename, pngBytes: Array.from(pngBytes) }),
  saveBackupJson: (filename: string, jsonContent: string): Promise<string> =>
    call("save_backup_json", { filename, jsonContent }),
  mprisSyncState: (payload: {
    track_id: string | null;
    title: string | null;
    artist: string | null;
    album: string | null;
    art_url: string | null;
    duration_secs: number;
    position_secs: number;
    is_playing: boolean;
    can_go_next: boolean;
    can_go_previous: boolean;
    shuffle: boolean;
    repeat: boolean;
    volume: number;
    seeked?: boolean;
  }): Promise<void> => call("mpris_sync_state", { payload }),
  discordRpcSync: (payload: {
    enabled: boolean;
    client_id: string;
    title: string | null;
    artist: string | null;
    album: string | null;
    art_url: string | null;
    duration_secs: number;
    position_secs: number;
    is_playing: boolean;
  }): Promise<void> => call("discord_rpc_sync", { payload }),
  validateListenBrainzToken: (token: string): Promise<string> =>
    call("validate_listenbrainz_token", { token }),
  scrobbleListenBrainz: (
    token: string,
    track: Track,
    nowPlaying: boolean,
    timestamp?: number | null,
  ): Promise<void> =>
    call("scrobble_listenbrainz", {
      token,
      track,
      nowPlaying,
      timestamp: timestamp ?? null,
    }),
  scrobbleLastFm: (
    creds: LastFmCreds,
    track: Track,
    nowPlaying: boolean,
    timestamp?: number | null,
  ): Promise<void> =>
    call("scrobble_lastfm", {
      creds,
      track,
      nowPlaying,
      timestamp: timestamp ?? null,
    }),
  nativeAudioLoad: (
    url: string,
    startSecs: number,
    useCrossfade: boolean,
    startPaused: boolean,
    durationSecs?: number | null,
  ): Promise<void> =>
    call("native_audio_load", {
      url,
      startSecs,
      useCrossfade,
      startPaused,
      durationSecs: durationSecs ?? null,
    }),
  nativeAudioPlay: (): Promise<void> => call("native_audio_play"),
  nativeAudioPause: (): Promise<void> => call("native_audio_pause"),
  nativeAudioStop: (): Promise<void> => call("native_audio_stop"),
  nativeAudioSeek: (secs: number): Promise<void> => call("native_audio_seek", { secs }),
  nativeAudioSetVolume: (volume: number): Promise<void> =>
    call("native_audio_set_volume", { volume }),
  nativeAudioSetCrossfade: (secs: number): Promise<void> =>
    call("native_audio_set_crossfade", { secs }),
  nativeAudioSetEq: (
    enabled: boolean,
    normalize: boolean,
    bands: [number, number, number, number, number],
  ): Promise<void> => call("native_audio_set_eq", { enabled, normalize, bands }),
};
