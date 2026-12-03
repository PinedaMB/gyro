use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Track {
    // shortcut: catalog audio includes live albums; require recording metadata to certify studio versions.
    // Older proof flags could be supplied by guests and must be checked again.
    #[serde(default, rename = "verified_catalog_audio")]
    pub is_music: bool,
    #[serde(default)]
    pub is_video: bool,
    pub id: String,
    pub title: String,
    pub artist: String,
    #[serde(default)]
    pub artist_id: Option<String>,
    pub album: Option<String>,
    #[serde(default)]
    pub album_id: Option<String>,
    pub duration_secs: Option<u32>,
    #[serde(default)]
    pub view_count: Option<u64>,
    pub cover_url: Option<String>,
    pub cover_large_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Album {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub year: Option<u16>,
    pub cover_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Genre {
    pub id: String,
    pub name: String,
    pub color_hex: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Playlist {
    pub id: String,
    pub name: String,
    pub subtitle: String,
    pub cover_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Artist {
    pub id: String,
    pub name: String,
    pub avatar_url: Option<String>,
    pub subscriber_count: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtistDetails {
    pub name: String,
    pub header_url: Option<String>,
    pub description: Option<String>,
    pub subscriber_count: Option<u64>,
    pub tracks: Vec<Track>,
    pub albums: Vec<Album>,
    #[serde(default)]
    pub singles: Vec<Album>,
    #[serde(default)]
    pub videos: Vec<Track>,
    pub playlists: Vec<Playlist>,
    pub similar_artists: Vec<Artist>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoStreamInfo {
    pub url: String,
    pub quality_label: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SponsorSegment {
    pub start: f64,
    pub end: f64,
    pub category: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExternalTrackQuery {
    pub title: String,
    pub artist: String,
    #[serde(default)]
    pub duration_secs: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExternalPlaylistPreview {
    pub name: String,
    #[serde(default)]
    pub cover_url: Option<String>,
    pub tracks: Vec<ExternalTrackQuery>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SearchResults {
    pub artists: Vec<Artist>,
    pub albums: Vec<Album>,
    pub playlists: Vec<Playlist>,
    pub tracks: Vec<Track>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SearchSuggestions {
    pub terms: Vec<String>,
    pub tracks: Vec<Track>,
    pub artists: Vec<Artist>,
    pub albums: Vec<Album>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RelatedFeed {
    pub tracks: Vec<Track>,
    pub albums: Vec<Album>,
    pub playlists: Vec<Playlist>,
    pub artists: Vec<Artist>,
}

#[derive(Debug, Clone)]
pub struct StreamInfo {
    pub url: String,
    pub quality_label: String,
    pub user_agent: Option<String>,
    pub headers: std::collections::HashMap<String, String>,
    pub local_audio: Option<std::sync::Arc<crate::audio_cache::LocalAudio>>,
    pub loudness_db: Option<f32>,
}

pub fn upgrade_cover_url(url: &str, target_size: i32) -> String {
    if target_size <= 0 {
        return url.to_string();
    }

    if url.contains("i.ytimg.com/vi/") && !url.contains("?sqp=") {
        if let Some(base) = url.strip_suffix("/default.jpg") {
            return format!("{base}/hqdefault.jpg");
        }
        if let Some(base) = url.strip_suffix("/mqdefault.jpg") {
            return format!("{base}/hqdefault.jpg");
        }
    }

    if !url.contains("googleusercontent.com/") && !url.contains("ggpht.com/") {
        return url.to_string();
    }

    let Some(slash_idx) = url.rfind('/') else {
        return url.to_string();
    };
    let Some(eq_rel) = url[slash_idx..].rfind('=') else {
        return url.to_string();
    };

    let eq_idx = slash_idx + eq_rel;
    let prefix = &url[..=eq_idx];
    let params = &url[eq_idx + 1..];
    let mut parts = params.split('-');

    let Some(first) = parts.next() else {
        return url.to_string();
    };

    if let Some(w_str) = first.strip_prefix('w')
        && let Ok(w) = w_str.parse::<i32>()
        && let Some(second) = parts.next()
        && let Some(h_str) = second.strip_prefix('h')
        && let Ok(h) = h_str.parse::<i32>()
        && w > 0
        && h > 0
    {
        let (new_w, new_h) = if w == h {
            let new_size = w.max(target_size);
            (new_size, new_size)
        } else if w >= target_size {
            (w, h)
        } else {
            let scaled_h = ((h as i64 * target_size as i64) / w as i64).max(1) as i32;
            (target_size, scaled_h)
        };
        let rest: Vec<&str> = parts.collect();
        return if rest.is_empty() {
            format!("{prefix}w{new_w}-h{new_h}")
        } else {
            format!("{prefix}w{new_w}-h{new_h}-{}", rest.join("-"))
        };
    }

    if let Some(s_str) = first.strip_prefix('s')
        && let Ok(s) = s_str.parse::<i32>()
    {
        let new_size = s.max(target_size);
        let rest: Vec<&str> = parts.collect();
        return if rest.is_empty() {
            format!("{prefix}s{new_size}")
        } else {
            format!("{prefix}s{new_size}-{}", rest.join("-"))
        };
    }

    url.to_string()
}

pub fn pick_cover_thumbs(covers: &[(String, u32)], target_width: i32) -> Option<String> {
    covers
        .iter()
        .min_by_key(|(_, width)| (*width as i32 - target_width).abs())
        .or_else(|| covers.last())
        .map(|(url, _)| upgrade_cover_url(url, target_width))
}

pub fn color_to_hex(color: u32) -> String {
    let r = (color >> 16) & 0xFF;
    let g = (color >> 8) & 0xFF;
    let b = color & 0xFF;
    format!("#{r:02x}{g:02x}{b:02x}")
}

pub fn format_subscribers(count: u64) -> String {
    let unit = crate::i18n::tr("suscriptores", "subscribers");
    if count >= 1_000_000 {
        format!("{:.1} M {unit}", count as f64 / 1_000_000.0)
    } else if count >= 1_000 {
        format!("{:.1} K {unit}", count as f64 / 1_000.0)
    } else {
        format!("{count} {unit}")
    }
}

pub fn format_duration(secs: u32) -> String {
    let mins = secs / 60;
    let rem = secs % 60;
    format!("{mins}:{rem:02}")
}

pub fn clean_track_title(title: &str) -> String {
    let mut out = title.trim().to_string();
    for (open, close) in [('(', ')'), ('[', ']')] {
        while let Some(start) = out.rfind(open) {
            let Some(end_rel) = out[start..].find(close) else {
                break;
            };
            let end = start + end_rel;
            if end + 1 != out.len() {
                break;
            }
            let inner = out[start + 1..end].to_ascii_lowercase();
            let is_video_tag = inner.contains("official")
                || inner.contains("audio")
                || inner.contains("video")
                || inner.contains("lyric")
                || inner.contains("visualizer");
            if !is_video_tag {
                break;
            }
            out = out[..start].trim_end().to_string();
        }
    }
    out
}

static CUSTOM_DATA_DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
static CUSTOM_CACHE_DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// Overrides the default XDG/HOME storage locations (used by Tauri on Windows, macOS, Android).
pub fn init_storage_dirs(data: PathBuf, cache: PathBuf) {
    let _ = CUSTOM_DATA_DIR.set(data);
    let _ = CUSTOM_CACHE_DIR.set(cache);
}

pub(crate) fn data_dir() -> Option<PathBuf> {
    if let Some(dir) = CUSTOM_DATA_DIR.get() {
        return Some(dir.clone());
    }
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME")
        && !xdg.is_empty()
    {
        return Some(PathBuf::from(xdg).join("gyrotube"));
    }
    std::env::var("HOME")
        .ok()
        .map(|h| PathBuf::from(h).join(".local/share/gyrotube"))
}

pub fn cache_dir() -> Option<PathBuf> {
    if let Some(dir) = CUSTOM_CACHE_DIR.get() {
        return Some(dir.clone());
    }
    if let Ok(xdg) = std::env::var("XDG_CACHE_HOME")
        && !xdg.is_empty()
    {
        return Some(PathBuf::from(xdg).join("gyrotube"));
    }
    std::env::var("HOME")
        .ok()
        .map(|h| PathBuf::from(h).join(".cache/gyrotube"))
}

pub fn downloads_dir() -> Option<PathBuf> {
    data_dir().map(|d| d.join("downloads"))
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UserPlaylist {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub color_hex: Option<String>,
    #[serde(default)]
    pub icon_name: Option<String>,
    #[serde(default)]
    pub cover_path: Option<String>,
    pub tracks: Vec<Track>,
}

impl UserPlaylist {
    pub fn new_local(name: String, tracks: Vec<Track>) -> Self {
        let id = format!(
            "local-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        );
        Self {
            id,
            name,
            description: String::new(),
            color_hex: None,
            icon_name: None,
            cover_path: None,
            tracks,
        }
    }

    pub fn total_duration_secs(&self) -> u32 {
        self.tracks
            .iter()
            .filter_map(|t| t.duration_secs)
            .fold(0u32, u32::saturating_add)
    }

    pub fn effective_cover_url(&self) -> Option<&str> {
        self.tracks.iter().find_map(|t| {
            t.cover_large_url
                .as_deref()
                .or(t.cover_url.as_deref())
        })
    }
}

fn upgrade_tracks_covers(tracks: &mut [Track]) {
    for track in tracks {
        if let Some(url) = &track.cover_url {
            track.cover_url = Some(upgrade_cover_url(url, 240));
        }
        if let Some(url) = &track.cover_large_url {
            track.cover_large_url = Some(upgrade_cover_url(url, 800));
        } else if let Some(url) = &track.cover_url {
            track.cover_large_url = Some(upgrade_cover_url(url, 800));
        }
    }
}

static LOAD_FAILURES: std::sync::Mutex<Vec<(PathBuf, String)>> = std::sync::Mutex::new(Vec::new());

pub fn data_load_warnings() -> Vec<String> {
    LOAD_FAILURES
        .lock()
        .map(|failures| {
            failures
                .iter()
                .map(|(_, message)| message.clone())
                .collect()
        })
        .unwrap_or_default()
}

fn load_json_path<T: serde::de::DeserializeOwned + Default>(path: &std::path::Path) -> T {
    let result = std::fs::read(path)
        .and_then(|raw| serde_json::from_slice(&raw).map_err(std::io::Error::other));
    match result {
        Ok(value) => value,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => T::default(),
        Err(err) => {
            let message = format!(
                "No se pudo cargar {}: {err}. Se conservará el archivo original.",
                path.display()
            );
            eprintln!("{message}");
            if let Ok(mut failures) = LOAD_FAILURES.lock()
                && !failures.iter().any(|(failed, _)| failed == path)
            {
                failures.push((path.to_path_buf(), message));
            }
            T::default()
        }
    }
}

fn load_json_file<T: serde::de::DeserializeOwned + Default>(filename: &str) -> T {
    data_dir()
        .map(|dir| load_json_path(&dir.join(filename)))
        .unwrap_or_default()
}

fn save_json_path<T: serde::Serialize + ?Sized>(
    path: &std::path::Path,
    value: &T,
) -> std::io::Result<()> {
    use std::io::Write;
    let dir = path
        .parent()
        .ok_or_else(|| std::io::Error::other("Ruta de datos sin directorio"))?;
    std::fs::create_dir_all(dir)?;
    let mut staged = tempfile::NamedTempFile::new_in(dir)?;
    serde_json::to_writer_pretty(&mut staged, value).map_err(std::io::Error::other)?;
    staged.flush()?;
    staged.as_file().sync_all()?;

    let preserve = LOAD_FAILURES
        .lock()
        .map_err(|_| std::io::Error::other("Error de sincronización de datos"))?
        .iter()
        .any(|(failed, _)| failed == path);
    if preserve {
        let raw = std::fs::read(path)?;
        let prefix = format!(
            "{}.damaged-",
            path.file_name().unwrap_or_default().to_string_lossy()
        );
        let mut backup = tempfile::Builder::new().prefix(&prefix).tempfile_in(dir)?;
        backup.write_all(&raw)?;
        backup.as_file().sync_all()?;
        let (_, backup_path) = backup.keep().map_err(|err| err.error)?;
        eprintln!("Archivo dañado conservado en {}", backup_path.display());
    }
    staged.persist(path).map_err(|err| err.error)?;
    std::fs::File::open(dir)?.sync_all()?;
    if let Ok(mut failures) = LOAD_FAILURES.lock() {
        failures.retain(|(failed, _)| failed != path);
    }
    Ok(())
}

fn save_json_file<T: serde::Serialize + ?Sized>(filename: &str, value: &T) -> std::io::Result<()> {
    let dir =
        data_dir().ok_or_else(|| std::io::Error::other("No se encontró el directorio de datos"))?;
    save_json_path(&dir.join(filename), value)
}

pub fn load_favorites() -> Vec<Track> {
    let mut tracks: Vec<Track> = load_json_file("favorites.json");
    upgrade_tracks_covers(&mut tracks);
    tracks
}

pub fn save_favorites(favorites: &[Track]) -> std::io::Result<()> {
    save_json_file("favorites.json", favorites)
}

pub fn load_recent_tracks() -> Vec<Track> {
    let mut tracks: Vec<Track> = load_json_file("recent.json");
    upgrade_tracks_covers(&mut tracks);
    tracks
}

pub fn save_recent_tracks(recent: &[Track]) -> std::io::Result<()> {
    save_json_file("recent.json", recent)
}

pub fn load_user_playlists() -> Vec<UserPlaylist> {
    let mut playlists: Vec<UserPlaylist> = load_json_file("playlists.json");
    for pl in &mut playlists {
        upgrade_tracks_covers(&mut pl.tracks);
    }
    playlists
}

pub fn save_user_playlists(playlists: &[UserPlaylist]) -> std::io::Result<()> {
    save_json_file("playlists.json", playlists)
}

pub fn load_search_history() -> Vec<String> {
    load_json_file("search_history.json")
}

pub fn save_search_history(history: &[String]) -> std::io::Result<()> {
    save_json_file("search_history.json", history)
}

pub fn load_followed_artists() -> Vec<Artist> {
    load_json_file("followed_artists.json")
}

pub fn save_followed_artists(artists: &[Artist]) -> std::io::Result<()> {
    save_json_file("followed_artists.json", artists)
}

fn default_volume() -> f64 {
    1.0
}

fn default_crossfade_secs() -> u32 {
    4
}

fn default_background_playback() -> bool {
    true
}

fn default_autoplay_related() -> bool {
    true
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AudioQuality {
    #[default]
    High,
    Normal,
    Low,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SessionState {
    pub sidebar_collapsed: bool,
    pub queue: Vec<Track>,
    #[serde(default)]
    pub unshuffled_queue: Vec<Track>,
    pub current_index: Option<usize>,
    pub source_name: String,
    #[serde(default = "default_volume")]
    pub user_volume: f64,
    #[serde(default)]
    pub shuffle: bool,
    #[serde(default)]
    pub repeat: bool,
    #[serde(default)]
    pub position_secs: f64,
    #[serde(default = "default_crossfade_secs")]
    pub crossfade_secs: u32,
    #[serde(default)]
    pub language: crate::i18n::AppLanguage,
    #[serde(default = "default_background_playback")]
    pub background_playback: bool,
    #[serde(default = "default_autoplay_related")]
    pub autoplay_related: bool,
    #[serde(default)]
    pub theme_mode: String,
    #[serde(default)]
    pub audio_quality: AudioQuality,
}

pub fn load_session_state() -> SessionState {
    let mut state: SessionState = load_json_file("session.json");
    upgrade_tracks_covers(&mut state.queue);
    upgrade_tracks_covers(&mut state.unshuffled_queue);
    state
}

pub fn save_session_state(state: &SessionState) -> std::io::Result<()> {
    save_json_file("session.json", state)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LyricWord {
    pub start_secs: f64,
    pub end_secs: f64,
    pub text: String,
}

fn is_false(v: &bool) -> bool {
    !*v
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SyncedLyricLine {
    pub time_secs: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_secs: Option<f64>,
    pub text: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub words: Vec<LyricWord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub romanized: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub is_bg: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bg_text: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bg_words: Vec<LyricWord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub song_part: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub translation: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LastFmCreds {
    pub api_key: String,
    pub api_secret: String,
    pub session_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LyricsData {
    Synced(Vec<SyncedLyricLine>),
    Plain(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LyricsSyncKind {
    Word,
    Line,
    Plain,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LyricsSourceOption {
    pub id: String,
    pub label: String,
    pub sync_kind: LyricsSyncKind,
    pub data: LyricsData,
}

fn parse_elrc_words(raw: &str, line_start: f64) -> Option<(String, Vec<LyricWord>)> {
    if !raw.contains('<') {
        return None;
    }
    let mut parts: Vec<(f64, String)> = Vec::new();
    let mut rest = raw;
    let mut current_start = line_start;

    while let Some(open) = rest.find('<') {
        let before = &rest[..open];
        if !before.is_empty() && !parts.is_empty() {
            parts.last_mut().unwrap().1.push_str(before);
        } else if !before.trim().is_empty() {
            parts.push((current_start, before.to_string()));
        }
        let after_open = &rest[open + 1..];
        let Some(close) = after_open.find('>') else {
            break;
        };
        let tag = &after_open[..close];
        if let Some((min_s, sec_s)) = tag.split_once(':')
            && let (Ok(mins), Ok(secs)) =
                (min_s.trim().parse::<f64>(), sec_s.trim().parse::<f64>())
        {
            current_start = mins * 60.0 + secs;
            parts.push((current_start, String::new()));
        } else {
            // Not a timestamp tag; keep literal
            if let Some(last) = parts.last_mut() {
                last.1.push('<');
                last.1.push_str(tag);
                last.1.push('>');
            }
        }
        rest = &after_open[close + 1..];
    }
    if !rest.is_empty() {
        if let Some(last) = parts.last_mut() {
            last.1.push_str(rest);
        } else {
            parts.push((current_start, rest.to_string()));
        }
    }

    let non_empty: Vec<(f64, String)> = parts
        .into_iter()
        .filter(|(_, text)| !text.is_empty())
        .collect();
    if non_empty.len() < 2 {
        return None;
    }

    let mut words = Vec::with_capacity(non_empty.len());
    let mut full_text = String::new();
    for i in 0..non_empty.len() {
        let (start_secs, ref text) = non_empty[i];
        let end_secs = non_empty
            .get(i + 1)
            .map(|(next_t, _)| (*next_t).max(start_secs + 0.08))
            .unwrap_or(start_secs + 0.65);
        full_text.push_str(text);
        words.push(LyricWord {
            start_secs,
            end_secs,
            text: text.clone(),
        });
    }

    let clean_text = full_text.trim().to_string();
    if clean_text.is_empty() {
        None
    } else {
        Some((clean_text, words))
    }
}

pub fn parse_lrc(lrc: &str) -> Vec<SyncedLyricLine> {
    let mut out = Vec::new();
    for raw_line in lrc.lines() {
        let mut rest = raw_line.trim();
        let mut timestamps = Vec::new();
        while let Some(stripped) = rest.strip_prefix('[') {
            let Some(end) = stripped.find(']') else {
                break;
            };
            let tag = &stripped[..end];
            if let Some((min_s, sec_s)) = tag.split_once(':')
                && let (Ok(mins), Ok(secs)) =
                    (min_s.trim().parse::<f64>(), sec_s.trim().parse::<f64>())
            {
                timestamps.push(mins * 60.0 + secs);
            }
            rest = stripped[end + 1..].trim();
        }
        if timestamps.is_empty() || rest.is_empty() {
            continue;
        }
        for t in timestamps {
            if let Some((clean_text, words)) = parse_elrc_words(rest, t) {
                let end_secs = words.last().map(|w| w.end_secs);
                out.push(SyncedLyricLine {
                    time_secs: t,
                    end_secs,
                    text: clean_text,
                    words,
                    romanized: None,
                    is_bg: false,
                    bg_text: None,
                    bg_words: Vec::new(),
                    agent: None,
                    song_part: None,
                    translation: None,
                });
            } else {
                out.push(SyncedLyricLine {
                    time_secs: t,
                    end_secs: None,
                    text: rest.to_string(),
                    words: Vec::new(),
                    romanized: None,
                    is_bg: false,
                    bg_text: None,
                    bg_words: Vec::new(),
                    agent: None,
                    song_part: None,
                    translation: None,
                });
            }
        }
    }
    out.sort_by(|a, b| a.time_secs.total_cmp(&b.time_secs));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interrupted_serialization_keeps_previous_json_and_cleans_staging() {
        struct Fails;
        impl Serialize for Fails {
            fn serialize<S: serde::Serializer>(&self, _: S) -> Result<S::Ok, S::Error> {
                Err(serde::ser::Error::custom("simulated serialization failure"))
            }
        }
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("favorites.json");
        let original = br#"["saved favorite"]"#;
        std::fs::write(&path, original).unwrap();
        assert!(save_json_path(&path, &Fails).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), original);
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
        save_json_path(&path, &["new favorite"]).unwrap();
        assert_eq!(load_json_path::<Vec<String>>(&path), vec!["new favorite"]);
    }

    #[test]
    fn malformed_or_wrong_schema_data_is_preserved_before_replacement() {
        for raw in [
            br#"[{"#.as_slice(),
            br#"{"valid_json":"wrong schema"}"#.as_slice(),
        ] {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("playlists.json");
            std::fs::write(&path, raw).unwrap();
            assert!(load_json_path::<Vec<UserPlaylist>>(&path).is_empty());
            assert_eq!(std::fs::read(&path).unwrap(), raw);
            assert!(
                data_load_warnings()
                    .iter()
                    .any(|message| message.contains(path.to_str().unwrap()))
            );
            save_json_path(&path, &Vec::<UserPlaylist>::new()).unwrap();
            let backup = std::fs::read_dir(dir.path())
                .unwrap()
                .flatten()
                .find(|entry| {
                    entry
                        .file_name()
                        .to_string_lossy()
                        .starts_with("playlists.json.damaged-")
                })
                .unwrap();
            assert_eq!(std::fs::read(backup.path()).unwrap(), raw);
            assert!(
                serde_json::from_slice::<Vec<UserPlaylist>>(&std::fs::read(&path).unwrap()).is_ok()
            );
        }
    }

    #[test]
    fn failed_directory_creation_does_not_replace_existing_data() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("blocked");
        std::fs::write(&file, b"original").unwrap();
        assert!(save_json_path(&file.join("session.json"), &SessionState::default()).is_err());
        assert_eq!(std::fs::read(&file).unwrap(), b"original");
    }

    #[test]
    fn shuffled_order_survives_session_roundtrip_and_older_sessions_still_load() {
        let state = SessionState {
            queue: vec![serde_json::from_value(serde_json::json!({
                "id":"audio123456", "title":"Song", "artist":"Artist", "verified_catalog_audio":true
            })).unwrap()],
            shuffle: true,
            ..SessionState::default()
        };
        let mut state = state;
        state.unshuffled_queue = state.queue.clone();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("session.json");
        save_json_path(&path, &state).unwrap();
        let loaded: SessionState = load_json_path(&path);
        assert_eq!(loaded.unshuffled_queue, state.unshuffled_queue);
        let mut old = serde_json::to_value(&state).unwrap();
        old.as_object_mut().unwrap().remove("unshuffled_queue");
        assert!(
            serde_json::from_value::<SessionState>(old)
                .unwrap()
                .unshuffled_queue
                .is_empty()
        );
    }

    #[test]
    fn music_provenance_comes_from_catalog_type() {
        for (mvt, expected) in [
            ("MUSIC_VIDEO_TYPE_ATV", true),
            ("MUSIC_VIDEO_TYPE_OMV", false),
            ("MUSIC_VIDEO_TYPE_PODCAST_EPISODE", false),
        ] {
            let payload = serde_json::json!({
                "playlistPanelVideoRenderer": {
                    "videoId": "Abc_123-xyz",
                    "title": { "runs": [{ "text": "Song" }] },
                    "navigationEndpoint": {
                        "watchEndpoint": {
                            "videoId": "Abc_123-xyz",
                            "watchEndpointMusicSupportedConfigs": {
                                "watchEndpointMusicConfig": { "musicVideoType": mvt }
                            }
                        }
                    }
                }
            });
            let details = crate::innertube::parse_music_details_json("Abc_123-xyz", &payload).unwrap();
            assert_eq!(details.item.track.is_music, expected);
        }
    }

    #[test]
    fn old_saved_tracks_require_music_verification() {
        let track: Track = serde_json::from_value(serde_json::json!({
            "id":"Abc_123-xyz", "title":"Song", "artist":"Artist", "album":"Album",
            "is_music":true, "verified_music_audio":true,
            "duration_secs":180,"cover_url":"https://lh3.googleusercontent.com/cover",
            "cover_large_url":null
        }))
        .unwrap();
        assert!(
            !track.is_music,
            "Album and image host do not prove audio identity"
        );
        let mut verified = track;
        verified.is_music = true;
        let roundtrip: Track =
            serde_json::from_slice(&serde_json::to_vec(&verified).unwrap()).unwrap();
        assert_eq!(verified, roundtrip);
    }

    #[test]
    fn formats_duration_mm_ss() {
        assert_eq!(format_duration(0), "0:00");
        assert_eq!(format_duration(5), "0:05");
        assert_eq!(format_duration(65), "1:05");
        assert_eq!(format_duration(225), "3:45");
    }

    #[test]
    fn converts_genre_color_to_hex() {
        assert_eq!(color_to_hex(0xFFE53935), "#e53935");
    }

    #[test]
    fn upgrades_googleusercontent_cover_urls() {
        assert_eq!(
            upgrade_cover_url(
                "https://lh3.googleusercontent.com/abc123=w120-h120-l90-rj",
                800
            ),
            "https://lh3.googleusercontent.com/abc123=w800-h800-l90-rj"
        );
        assert_eq!(
            upgrade_cover_url("https://yt3.ggpht.com/xyz=s120-c-k-c0x00ffffff-no-rj", 544),
            "https://yt3.ggpht.com/xyz=s544-c-k-c0x00ffffff-no-rj"
        );
        assert_eq!(
            upgrade_cover_url("https://i.ytimg.com/vi/abc/hqdefault.jpg?sqp=-oaymwE", 800),
            "https://i.ytimg.com/vi/abc/hqdefault.jpg?sqp=-oaymwE"
        );
    }

    #[test]
    fn formats_subscriber_counts() {
        assert_eq!(format_subscribers(850), "850 suscriptores");
        assert_eq!(format_subscribers(12_500), "12.5 K suscriptores");
        assert_eq!(format_subscribers(4_200_000), "4.2 M suscriptores");
    }

    #[test]
    fn cleans_youtube_video_tags_from_title() {
        assert_eq!(
            clean_track_title("Don't Stop Believin' (Official Audio)"),
            "Don't Stop Believin'"
        );
        assert_eq!(
            clean_track_title("Feel Good Inc. (Official Video) [HD]"),
            "Feel Good Inc. (Official Video) [HD]"
        );
        assert_eq!(
            clean_track_title("DARE (feat. Shaun Ryder) (Official Audio)"),
            "DARE (feat. Shaun Ryder)"
        );
    }

    #[test]
    fn parses_lrc_timestamps() {
        let lrc = "[00:12.50] First line\n[01:02.00][01:10.25] Chorus\n[ti:Ignored]\n";
        let lines = parse_lrc(lrc);
        assert_eq!(lines.len(), 3);
        assert!((lines[0].time_secs - 12.5).abs() < 0.01);
        assert_eq!(lines[0].text, "First line");
        assert!((lines[1].time_secs - 62.0).abs() < 0.01);
        assert_eq!(lines[1].text, "Chorus");
        assert!((lines[2].time_secs - 70.25).abs() < 0.01);
    }

    #[test]
    fn user_playlist_deserializes_legacy_json_and_computes_stats() {
        let legacy: UserPlaylist = serde_json::from_value(serde_json::json!({
            "id": "local-1",
            "name": "Roadtrip",
            "tracks": [
                {
                    "id": "abcdefghijk",
                    "title": "Track 1",
                    "artist": "Artist",
                    "duration_secs": 180,
                    "cover_url": "https://example.com/small.jpg"
                },
                {
                    "id": "bcdefghijkl",
                    "title": "Track 2",
                    "artist": "Artist",
                    "duration_secs": 210
                }
            ]
        }))
        .unwrap();
        assert_eq!(legacy.name, "Roadtrip");
        assert!(legacy.description.is_empty());
        assert_eq!(legacy.color_hex, None);
        assert_eq!(legacy.icon_name, None);
        assert_eq!(legacy.cover_path, None);
        assert_eq!(legacy.total_duration_secs(), 390);
        assert_eq!(legacy.effective_cover_url(), Some("https://example.com/small.jpg"));
    }
}
