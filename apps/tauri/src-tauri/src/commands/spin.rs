use std::collections::HashMap;
use std::sync::Arc;

use gyrotube_core::jam::{JamTrackInfo, generate_qr_svg, start_jam_server};
use gyrotube_core::models::Track;
use gyrotube_core::spin_remote::{
    GuestProfile, HostPublisher, MAX_REMOTE_QUEUE_ITEMS, RemoteGuestEvent, RemoteRole,
    RemoteSyncPayload, SpinParticipant, local_display_name, normalize_room_code, now_ms,
    sanitize_avatar, sanitize_name, start_guest_sync, ticket_qr_svg,
};
use serde::Serialize;
use tauri::State;

use super::{AppCoreState, SpinState};

#[derive(Serialize)]
pub struct SpinStatusPayload {
    pub local_active: bool,
    pub local_url: String,
    pub local_qr_svg: Option<String>,
    pub allow_controls: bool,
    pub guest_count: usize,
    pub added_count: usize,
    pub remote_role: &'static str,
    pub remote_ticket: Option<String>,
    pub remote_qr_svg: Option<String>,
    pub remote_guest_count: usize,
    pub remote_participants: Vec<SpinParticipant>,
}

fn build_spin_payload(spin: &SpinState) -> SpinStatusPayload {
    let snap = spin.snapshot.read().ok();
    let local_active = spin.server.is_some();
    let local_url = snap.as_ref().map(|n| n.url.clone()).unwrap_or_default();
    let local_qr_svg = if local_active && !local_url.is_empty() {
        generate_qr_svg(&local_url)
    } else {
        None
    };
    let (remote_role, remote_ticket, remote_qr_svg) = match &spin.remote_role {
        RemoteRole::Idle => ("idle", None, None),
        RemoteRole::Host(code) => {
            let ticket = format!("GYRO-{code}");
            let deep_link = format!("gyro://spin/{ticket}");
            let qr = ticket_qr_svg(&deep_link);
            ("host", Some(ticket), qr)
        }
        RemoteRole::Guest(target) => ("guest", Some(target.clone()), None),
    };
    let remote_guest_count = spin
        .host_publisher
        .as_ref()
        .map(HostPublisher::guest_count)
        .unwrap_or(0);
    let remote_participants = spin
        .host_publisher
        .as_ref()
        .map(HostPublisher::participants)
        .unwrap_or_default();
    SpinStatusPayload {
        local_active,
        local_url,
        local_qr_svg,
        allow_controls: snap.as_ref().map(|n| n.allow_controls).unwrap_or(false),
        guest_count: snap.as_ref().map(|n| n.guest_count).unwrap_or(0),
        added_count: snap.as_ref().map(|n| n.added_count).unwrap_or(0),
        remote_role,
        remote_ticket,
        remote_qr_svg,
        remote_guest_count,
        remote_participants,
    }
}

#[tauri::command]
pub async fn spin_status(state: State<'_, AppCoreState>) -> Result<SpinStatusPayload, String> {
    let spin = state.spin.lock().map_err(|e| e.to_string())?;
    Ok(build_spin_payload(&spin))
}

#[tauri::command]
pub async fn spin_start_local(state: State<'_, AppCoreState>) -> Result<SpinStatusPayload, String> {
    let mut spin = state.spin.lock().map_err(|e| e.to_string())?;
    if !matches!(spin.remote_role, RemoteRole::Idle) {
        return Err("Desconecta primero App a App para activar Jukebox Wi-Fi.".into());
    }
    if spin.server.is_none() {
        let handle = start_jam_server(
            state.backend.clone(),
            Arc::clone(&spin.snapshot),
            spin.cmd_tx.clone(),
        )?;
        let url = handle.url.clone();
        let host_name = spin.host_name.clone();
        if let Ok(mut sn) = spin.snapshot.write() {
            sn.active = true;
            sn.url = url;
            sn.host_name = host_name;
            sn.guests.clear();
            sn.guest_list.clear();
            sn.guest_count = 0;
            sn.added_count = 0;
        }
        spin.server = Some(handle);
    }
    Ok(build_spin_payload(&spin))
}

#[tauri::command]
pub fn spin_stop_local(state: State<'_, AppCoreState>) -> Result<SpinStatusPayload, String> {
    let mut spin = state.spin.lock().map_err(|e| e.to_string())?;
    if let Some(mut srv) = spin.server.take() {
        srv.stop();
    }
    if let Ok(mut sn) = spin.snapshot.write() {
        sn.active = false;
    }
    Ok(build_spin_payload(&spin))
}

#[tauri::command]
pub fn spin_set_allow_controls(
    state: State<'_, AppCoreState>,
    allow: bool,
) -> Result<SpinStatusPayload, String> {
    let spin = state.spin.lock().map_err(|e| e.to_string())?;
    if let Ok(mut sn) = spin.snapshot.write() {
        sn.allow_controls = allow;
    }
    if let Some(publisher) = &spin.host_publisher {
        publisher.set_allow_controls(allow);
    }
    Ok(build_spin_payload(&spin))
}

#[tauri::command]
pub async fn spin_start_remote_host(
    state: State<'_, AppCoreState>,
    display_name: Option<String>,
    avatar: Option<String>,
) -> Result<SpinStatusPayload, String> {
    let (cmd_tx, roster_tx, host_name, host_avatar, allow_controls) = {
        let mut spin = state.spin.lock().map_err(|e| e.to_string())?;
        if spin.server.is_some() {
            return Err("Detén primero Jukebox Wi-Fi para transmitir en App a App.".into());
        }
        if let Some(clean_name) = sanitize_name(display_name.as_deref()) {
            spin.host_name = clean_name;
        }
        if avatar.is_some() {
            spin.host_avatar = sanitize_avatar(avatar.as_deref());
        }
        let allow = spin.snapshot.read().map(|s| s.allow_controls).unwrap_or(false);
        (
            spin.cmd_tx.clone(),
            spin.roster_tx.clone(),
            spin.host_name.clone(),
            spin.host_avatar.clone(),
            allow,
        )
    };
    let publisher = HostPublisher::new(cmd_tx, roster_tx, Some(host_name), host_avatar)
        .await
        .map_err(|e| e.to_string())?;
    publisher.set_allow_controls(allow_controls);
    let code = publisher.invitation.clone();
    let mut spin = state.spin.lock().map_err(|e| e.to_string())?;
    spin.guest_session = None;
    if let Some(prev) = spin.host_publisher.take() {
        prev.shutdown();
    }
    spin.host_publisher = Some(publisher);
    spin.remote_role = RemoteRole::Host(code);
    Ok(build_spin_payload(&spin))
}

#[tauri::command]
pub fn spin_stop_remote(state: State<'_, AppCoreState>) -> Result<SpinStatusPayload, String> {
    let mut spin = state.spin.lock().map_err(|e| e.to_string())?;
    if let Some(publisher) = spin.host_publisher.take() {
        publisher.shutdown();
    }
    spin.guest_session = None;
    spin.remote_role = RemoteRole::Idle;
    Ok(build_spin_payload(&spin))
}

#[tauri::command]
pub fn spin_join_remote(
    state: State<'_, AppCoreState>,
    code: String,
    display_name: Option<String>,
    avatar: Option<String>,
) -> Result<SpinStatusPayload, String> {
    let target = normalize_room_code(&code)?;
    let mut spin = state.spin.lock().map_err(|e| e.to_string())?;
    if spin.server.is_some() {
        return Err("Detén primero Jukebox Wi-Fi para unirte en App a App.".into());
    }
    if let Some(publisher) = spin.host_publisher.take() {
        publisher.shutdown();
    }
    if let Some(clean_name) = sanitize_name(display_name.as_deref()) {
        spin.host_name = clean_name;
    }
    if avatar.is_some() {
        spin.host_avatar = sanitize_avatar(avatar.as_deref());
    }
    let profile = GuestProfile::sanitized(
        Some(spin.host_name.clone()),
        spin.host_avatar.clone(),
        &local_display_name(),
    );
    spin.remote_role = RemoteRole::Guest(target.clone());
    let tx = spin.remote_tx.clone();
    spin.guest_session = Some(start_guest_sync(target, profile, tx));
    Ok(build_spin_payload(&spin))
}

#[tauri::command]
pub fn spin_update_profile(
    state: State<'_, AppCoreState>,
    display_name: Option<String>,
    avatar: Option<String>,
) -> Result<(), String> {
    let mut spin = state.spin.lock().map_err(|e| e.to_string())?;
    let next_name = sanitize_name(display_name.as_deref()).unwrap_or_else(local_display_name);
    let next_avatar = sanitize_avatar(avatar.as_deref());
    spin.host_name = next_name.clone();
    spin.host_avatar = next_avatar.clone();
    if let Ok(mut sn) = spin.snapshot.write() {
        sn.host_name = next_name.clone();
    }
    if let Some(publisher) = &spin.host_publisher {
        publisher.set_host_profile(Some(next_name.clone()), next_avatar.clone());
    }
    if let Some(guest) = &spin.guest_session {
        guest.update_profile(Some(next_name), next_avatar);
    }
    Ok(())
}

#[tauri::command]
pub fn spin_remote_control(
    state: State<'_, AppCoreState>,
    action: String,
) -> Result<(), String> {
    if !matches!(action.as_str(), "play_pause" | "next" | "prev") {
        return Err("Acción SPIN inválida".into());
    }
    let spin = state.spin.lock().map_err(|e| e.to_string())?;
    let Some(guest) = &spin.guest_session else {
        return Err("No estás conectado a una sala SPIN".into());
    };
    if !guest.send(RemoteGuestEvent::Control(action)) {
        return Err("La sala SPIN aún no está conectada".into());
    }
    Ok(())
}

#[tauri::command]
pub fn spin_remote_seek(
    state: State<'_, AppCoreState>,
    position_secs: f64,
) -> Result<(), String> {
    if !position_secs.is_finite() || position_secs < 0.0 {
        return Err("Posición SPIN inválida".into());
    }
    let spin = state.spin.lock().map_err(|e| e.to_string())?;
    let Some(guest) = &spin.guest_session else {
        return Err("No estás conectado a una sala SPIN".into());
    };
    if !guest.send(RemoteGuestEvent::Seek { position_secs }) {
        return Err("La sala SPIN aún no está conectada".into());
    }
    Ok(())
}

#[tauri::command]
pub fn spin_remote_move_queue(
    state: State<'_, AppCoreState>,
    from: usize,
    to: usize,
) -> Result<(), String> {
    if from == 0 || to == 0 || from == to {
        return Ok(());
    }
    let spin = state.spin.lock().map_err(|e| e.to_string())?;
    let Some(guest) = &spin.guest_session else {
        return Err("No estás conectado a una sala SPIN".into());
    };
    if !guest.send(RemoteGuestEvent::MoveQueue { from, to }) {
        return Err("La sala SPIN aún no está conectada".into());
    }
    Ok(())
}

#[tauri::command]
pub fn spin_remote_resync(state: State<'_, AppCoreState>) -> Result<(), String> {
    let spin = state.spin.lock().map_err(|e| e.to_string())?;
    let Some(guest) = &spin.guest_session else {
        return Err("No estás conectado a una sala SPIN".into());
    };
    if !guest.request_resync() {
        return Err("La sala SPIN aún no está conectada".into());
    }
    Ok(())
}

#[tauri::command]
pub fn spin_kick_guest(
    state: State<'_, AppCoreState>,
    guest_id: String,
) -> Result<SpinStatusPayload, String> {
    let spin = state.spin.lock().map_err(|e| e.to_string())?;
    if let Some(publisher) = &spin.host_publisher {
        publisher.kick_guest(&guest_id);
    }
    Ok(build_spin_payload(&spin))
}

#[tauri::command]
pub fn spin_remote_add_track(
    state: State<'_, AppCoreState>,
    track: Track,
    guest_name: Option<String>,
) -> Result<(), String> {
    let spin = state.spin.lock().map_err(|e| e.to_string())?;
    let Some(guest) = &spin.guest_session else {
        return Err("No estás conectado a una sala SPIN".into());
    };
    if !guest.send(RemoteGuestEvent::AddTrackNamed { track, guest_name }) {
        return Err("La sala SPIN aún no está conectada".into());
    }
    Ok(())
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn spin_sync_snapshot(
    state: State<'_, AppCoreState>,
    is_playing: bool,
    position_secs: f64,
    source_name: String,
    current_index: Option<usize>,
    queue: Vec<Track>,
    display_name: Option<String>,
    avatar: Option<String>,
    added_by: Option<HashMap<String, String>>,
) -> Result<(), String> {
    let mut spin = state.spin.lock().map_err(|e| e.to_string())?;
    let current_track = current_index.and_then(|idx| queue.get(idx)).cloned();
    let up_next: Vec<Track> = current_index
        .map(|idx| {
            queue
                .iter()
                .skip(idx + 1)
                .take(MAX_REMOTE_QUEUE_ITEMS)
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    let host_name = sanitize_name(display_name.as_deref()).unwrap_or_else(|| spin.host_name.clone());
    if host_name != spin.host_name {
        spin.host_name = host_name.clone();
    }
    if let Some(raw_avatar) = avatar {
        spin.host_avatar = sanitize_avatar(Some(&raw_avatar));
    }
    let host_avatar = spin.host_avatar.clone();
    let jam_queue: Vec<JamTrackInfo> = queue
        .iter()
        .enumerate()
        .map(|(i, t)| JamTrackInfo {
            id: t.id.clone(),
            title: t.title.clone(),
            artist: t.artist.clone(),
            album: t.album.clone(),
            duration_secs: t.duration_secs,
            cover_url: t.cover_url.clone(),
            is_current: current_index == Some(i),
            added_by: added_by.as_ref().and_then(|m| m.get(&t.id)).cloned(),
        })
        .collect();
    let now_playing = current_index.and_then(|idx| jam_queue.get(idx).cloned());

    let allow_controls = if let Ok(mut sn) = spin.snapshot.write() {
        sn.is_playing = is_playing;
        sn.position_secs = position_secs;
        sn.now_playing = now_playing;
        sn.queue = jam_queue;
        sn.host_name = host_name.clone();
        sn.allow_controls
    } else {
        false
    };

    if let Some(publisher) = &spin.host_publisher {
        publisher.set_host_profile(Some(host_name.clone()), host_avatar);
        let mut filtered_added_by = HashMap::new();
        if let Some(map) = added_by {
            if let Some(cur) = &current_track
                && let Some(who) = map.get(&cur.id)
            {
                filtered_added_by.insert(cur.id.clone(), who.clone());
            }
            for tr in &up_next {
                if let Some(who) = map.get(&tr.id) {
                    filtered_added_by.insert(tr.id.clone(), who.clone());
                }
            }
        }
        publisher.publish(RemoteSyncPayload {
            track: current_track,
            position_secs,
            is_playing,
            sent_at_ms: now_ms(),
            allow_controls,
            source_name,
            host_name,
            queue: up_next,
            added_by: filtered_added_by,
        });
    }
    Ok(())
}
