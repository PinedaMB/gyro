mod audio;
mod catalog;
mod persistence;
mod spin;
mod updater;

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, RwLock};

use gyrotube_core::audio_cache::LocalAudio;
use gyrotube_core::backend::Backend;
use gyrotube_core::jam::{JamRequest, JamServerHandle, JamSnapshot};
use gyrotube_core::spin_remote::{
    GuestSession, HostPublisher, HostRosterUpdate, RemoteEvent, RemoteRole, RemoteUpdate,
    SpinParticipant, local_display_name,
};
use serde::Serialize;

pub use audio::*;
pub use catalog::*;
pub use persistence::*;
pub use spin::*;
pub use updater::*;

pub struct SpinState {
    pub snapshot: Arc<RwLock<JamSnapshot>>,
    pub server: Option<JamServerHandle>,
    pub cmd_tx: async_channel::Sender<JamRequest>,
    pub remote_role: RemoteRole,
    pub host_publisher: Option<HostPublisher>,
    pub guest_session: Option<GuestSession>,
    pub remote_tx: async_channel::Sender<RemoteUpdate>,
    pub roster_tx: async_channel::Sender<HostRosterUpdate>,
    pub host_name: String,
    pub host_avatar: Option<String>,
}

pub struct AppCoreState {
    pub backend: Backend,
    pub active_audio_lease: Mutex<Option<Arc<LocalAudio>>>,
    #[cfg(desktop)]
    pub native_audio: gyrotube_core::native_audio::NativeAudioEngine,
    pub spin: Mutex<SpinState>,
    pub background_playback: Arc<AtomicBool>,
    #[cfg_attr(not(desktop), allow(dead_code))]
    pub quitting: Arc<AtomicBool>,
}

impl AppCoreState {
    #[cfg(desktop)]
    pub fn new() -> (
        Self,
        async_channel::Receiver<JamRequest>,
        async_channel::Receiver<RemoteUpdate>,
        async_channel::Receiver<HostRosterUpdate>,
        async_channel::Receiver<gyrotube_core::native_audio::NativeAudioEvent>,
    ) {
        let (cmd_tx, cmd_rx) = async_channel::unbounded();
        let (remote_tx, remote_rx) = async_channel::unbounded();
        let (roster_tx, roster_rx) = async_channel::unbounded();
        let (native_audio, native_audio_rx) = gyrotube_core::native_audio::NativeAudioEngine::start();
        let state = Self {
            backend: Backend::new(),
            active_audio_lease: Mutex::new(None),
            native_audio,
            spin: Mutex::new(SpinState {
                snapshot: Arc::new(RwLock::new(JamSnapshot::default())),
                server: None,
                cmd_tx,
                remote_role: RemoteRole::Idle,
                host_publisher: None,
                guest_session: None,
                remote_tx,
                roster_tx,
                host_name: local_display_name(),
                host_avatar: None,
            }),
            background_playback: Arc::new(AtomicBool::new(true)),
            quitting: Arc::new(AtomicBool::new(false)),
        };
        (state, cmd_rx, remote_rx, roster_rx, native_audio_rx)
    }

    #[cfg(not(desktop))]
    pub fn new() -> (
        Self,
        async_channel::Receiver<JamRequest>,
        async_channel::Receiver<RemoteUpdate>,
        async_channel::Receiver<HostRosterUpdate>,
    ) {
        let (cmd_tx, cmd_rx) = async_channel::unbounded();
        let (remote_tx, remote_rx) = async_channel::unbounded();
        let (roster_tx, roster_rx) = async_channel::unbounded();
        let state = Self {
            backend: Backend::new(),
            active_audio_lease: Mutex::new(None),
            spin: Mutex::new(SpinState {
                snapshot: Arc::new(RwLock::new(JamSnapshot::default())),
                server: None,
                cmd_tx,
                remote_role: RemoteRole::Idle,
                host_publisher: None,
                guest_session: None,
                remote_tx,
                roster_tx,
                host_name: local_display_name(),
                host_avatar: None,
            }),
            background_playback: Arc::new(AtomicBool::new(true)),
            quitting: Arc::new(AtomicBool::new(false)),
        };
        (state, cmd_rx, remote_rx, roster_rx)
    }
}

#[derive(Clone, Serialize)]
#[serde(tag = "kind")]
pub enum SpinCommandEvent {
    #[serde(rename = "add_track")]
    AddTrack {
        video_id: String,
        guest_name: String,
        track: Option<Box<gyrotube_core::models::Track>>,
    },
    #[serde(rename = "toggle_play_pause")]
    TogglePlayPause,
    #[serde(rename = "next_track")]
    NextTrack,
    #[serde(rename = "prev_track")]
    PrevTrack,
    #[serde(rename = "seek")]
    Seek { position_secs: f64 },
    #[serde(rename = "move_track")]
    MoveTrack {
        from: usize,
        to: usize,
        relative: bool,
    },
}

#[derive(Clone, Serialize)]
pub struct SpinRemoteSyncEvent {
    pub target: String,
    pub event: RemoteEvent,
}

#[derive(Clone, Serialize)]
pub struct SpinHostRosterEvent {
    pub participants: Vec<SpinParticipant>,
    pub joined: Option<String>,
    pub left: Option<String>,
}

#[tauri::command]
pub fn open_external_url(url: String) -> Result<(), String> {
    let trimmed = url.trim();
    if !trimmed.starts_with("https://") && !trimmed.starts_with("http://") {
        return Err("URL inválida".into());
    }
    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(trimmed)
            .spawn()
            .map_err(|e| format!("No se pudo abrir el navegador: {e}"))?;
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(trimmed)
            .spawn()
            .map_err(|e| format!("No se pudo abrir el navegador: {e}"))?;
        Ok(())
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", trimmed])
            .spawn()
            .map_err(|e| format!("No se pudo abrir el navegador: {e}"))?;
        Ok(())
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        Err("No soportado en esta plataforma".into())
    }
}

pub(crate) fn sanitize_export_filename(
    filename: &str,
    default_name: &str,
    required_ext: &str,
) -> String {
    let sanitized: String = filename
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
                c
            } else {
                '-'
            }
        })
        .collect();
    let clean_name = sanitized.trim_matches(['.', '-', '_']);
    if clean_name.is_empty() {
        default_name.to_string()
    } else if clean_name
        .to_ascii_lowercase()
        .ends_with(&required_ext.to_ascii_lowercase())
    {
        clean_name.to_string()
    } else {
        format!("{clean_name}{required_ext}")
    }
}

#[cfg(test)]
mod tests {
    use super::sanitize_export_filename;

    #[test]
    fn sanitize_export_filename_strips_traversal_and_enforces_ext() {
        assert_eq!(
            sanitize_export_filename("../../etc/passwd", "gyro-library.json", ".json"),
            "etc-passwd.json"
        );
        assert_eq!(
            sanitize_export_filename("...", "gyro-lyrics.png", ".png"),
            "gyro-lyrics.png"
        );
        assert_eq!(
            sanitize_export_filename("my-card.PNG", "gyro-lyrics.png", ".png"),
            "my-card.PNG"
        );
    }
}
