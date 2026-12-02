use std::collections::HashMap;
use std::sync::{
    Arc, Mutex, OnceLock,
    atomic::{AtomicBool, AtomicU64, Ordering},
};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{Result, bail, ensure};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use iroh::{
    Endpoint, EndpointAddr,
    endpoint::{Connection, RecvStream, SendStream, presets},
};
use iroh_tickets::{Ticket, endpoint::EndpointTicket};
use ring::rand::{SecureRandom, SystemRandom};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    sync::{mpsc, oneshot, watch},
    task::{JoinHandle, JoinSet},
    time::{Instant, timeout},
};

use crate::backend::runtime;
use crate::jam::{JamCommand, JamRequest, JamSource};
use crate::models::Track;

const ALPN: &[u8] = b"gyrotube/spin/2";
const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
const IO_TIMEOUT: Duration = Duration::from_secs(12);
const READ_IDLE_TIMEOUT: Duration = Duration::from_secs(10);
const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(2);
const PING_INTERVAL: Duration = Duration::from_secs(5);
const GUEST_IDLE_TIMEOUT: Duration = Duration::from_secs(16);
const MAX_FRAME: usize = 524_288;
const MAX_AVATAR_LEN: usize = 64_000;
const MAX_GUESTS: usize = 16;
pub const MAX_REMOTE_QUEUE_ITEMS: usize = 20;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum RemoteRole {
    #[default]
    Idle,
    Host(String),
    Guest(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpinParticipant {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub avatar: Option<String>,
    #[serde(default)]
    pub is_host: bool,
}

#[derive(Debug, Clone, Default)]
pub struct GuestProfile {
    pub name: String,
    pub avatar: Option<String>,
}

impl GuestProfile {
    pub fn sanitized(name: Option<String>, avatar: Option<String>, fallback_name: &str) -> Self {
        let clean_name = sanitize_name(name.as_deref()).unwrap_or_else(|| fallback_name.to_string());
        let clean_avatar = sanitize_avatar(avatar.as_deref());
        Self {
            name: clean_name,
            avatar: clean_avatar,
        }
    }
}

pub fn sanitize_name(raw: Option<&str>) -> Option<String> {
    let trimmed = raw?.trim();
    if trimmed.is_empty() {
        return None;
    }
    let clean: String = trimmed.chars().take(28).collect();
    if clean.is_empty() {
        None
    } else {
        Some(clean)
    }
}

pub fn sanitize_avatar(raw: Option<&str>) -> Option<String> {
    let trimmed = raw?.trim();
    if trimmed.is_empty() || trimmed.len() > MAX_AVATAR_LEN {
        return None;
    }
    let allowed = trimmed.starts_with("data:image/webp;base64,")
        || trimmed.starts_with("data:image/jpeg;base64,")
        || trimmed.starts_with("data:image/png;base64,");
    if !allowed {
        return None;
    }
    Some(trimmed.to_string())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteSyncPayload {
    pub track: Option<Track>,
    pub position_secs: f64,
    pub is_playing: bool,
    pub sent_at_ms: u64,
    pub allow_controls: bool,
    pub source_name: String,
    #[serde(default)]
    pub host_name: String,
    #[serde(default)]
    pub queue: Vec<Track>,
    #[serde(default)]
    pub added_by: HashMap<String, String>,
}

impl RemoteSyncPayload {
    pub fn position_at(&self, now: u64) -> f64 {
        self.position_secs
            + if self.is_playing {
                now.saturating_sub(self.sent_at_ms) as f64 / 1000.0
            } else {
                0.0
            }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", content = "data")]
pub enum ServerMessage {
    Pong {
        client_ms: u64,
        host_ms: u64,
    },
    Roster {
        host_name: String,
        host_avatar: Option<String>,
        participants: Vec<SpinParticipant>,
    },
    Sync(Box<RemoteSyncPayload>),
    HostClosed {
        reason: String,
    },
    Kicked {
        reason: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", content = "data")]
pub enum RemoteGuestEvent {
    Hello {
        name: String,
        #[serde(default)]
        avatar: Option<String>,
        #[serde(default)]
        client_id: Option<String>,
    },
    Ping {
        client_ms: u64,
    },
    RequestResync,
    AddTrack(Track),
    AddTrackNamed {
        track: Track,
        guest_name: Option<String>,
    },
    Control(String),
    Seek {
        position_secs: f64,
    },
    MoveQueue {
        from: usize,
        to: usize,
    },
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind")]
pub enum RemoteEvent {
    #[serde(rename = "status")]
    Status {
        status: &'static str,
        attempt: u32,
        message: Option<String>,
    },
    #[serde(rename = "sync")]
    Sync {
        payload: Box<RemoteSyncPayload>,
        rtt_ms: u32,
    },
    #[serde(rename = "roster")]
    Roster {
        host_name: String,
        host_avatar: Option<String>,
        participants: Vec<SpinParticipant>,
    },
    #[serde(rename = "closed")]
    Closed {
        reason: String,
        kicked: bool,
    },
    #[serde(rename = "error")]
    Error { message: String },
}

#[derive(Debug, Clone)]
pub struct RemoteUpdate {
    pub target: String,
    pub event: RemoteEvent,
}

#[derive(Debug, Clone)]
pub struct HostRosterUpdate {
    pub participants: Vec<SpinParticipant>,
    pub joined: Option<String>,
    pub left: Option<String>,
}

fn encode_ticket(addr: EndpointAddr, token: &[u8; 16]) -> String {
    let mut bytes = EndpointTicket::new(addr).encode_bytes();
    bytes.extend_from_slice(token);
    URL_SAFE_NO_PAD.encode(bytes)
}

fn parse_ticket(code: &str) -> Result<(EndpointAddr, [u8; 16]), String> {
    let invalid = || "Invitación SPIN inválida. Pide un ticket GYRO nuevo.".to_string();
    if code.len() > 2048 {
        return Err(invalid());
    }
    if let Some((ticket, token)) = code.split_once('.') {
        let ticket: EndpointTicket = ticket.parse().map_err(|_| invalid())?;
        let token = URL_SAFE_NO_PAD.decode(token).map_err(|_| invalid())?;
        return Ok((ticket.into(), token.try_into().map_err(|_| invalid())?));
    }
    let bytes = URL_SAFE_NO_PAD.decode(code).map_err(|_| invalid())?;
    let split = bytes.len().checked_sub(16).ok_or_else(invalid)?;
    let (ticket, token) = bytes.split_at(split);
    let ticket = EndpointTicket::decode_bytes(ticket).map_err(|_| invalid())?;
    Ok((ticket.into(), token.try_into().map_err(|_| invalid())?))
}

pub fn normalize_room_code(input: &str) -> Result<String, String> {
    let trimmed = input.trim();
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        let url =
            reqwest::Url::parse(trimmed).map_err(|_| String::from("URL de anfitrión inválida."))?;
        if url.host_str().is_none()
            || url.path() != "/"
            || url.query().is_some()
            || url.fragment().is_some()
            || !url.username().is_empty()
            || url.password().is_some()
        {
            return Err(String::from(
                "Usa la URL raíz del anfitrión, sin credenciales ni parámetros.",
            ));
        }
        return Ok(trimmed.trim_end_matches('/').to_string());
    }
    let trimmed = trimmed
        .strip_prefix("gyro://spin/")
        .or_else(|| trimmed.strip_prefix("GYRO://SPIN/"))
        .or_else(|| trimmed.strip_prefix("gyrotube://spin/"))
        .or_else(|| trimmed.strip_prefix("GYROTUBE://SPIN/"))
        .unwrap_or(trimmed)
        .trim_matches('/');
    let code = trimmed.strip_prefix("GYRO-").unwrap_or(trimmed);
    parse_ticket(code)?;
    Ok(code.to_owned())
}

pub fn local_display_name() -> String {
    std::env::var("USER")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| String::from("Host"))
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn client() -> reqwest::Client {
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    CLIENT
        .get_or_init(|| {
            crate::tls::http_client_builder()
                .connect_timeout(Duration::from_secs(5))
                .build()
                .expect("SPIN HTTP client")
        })
        .clone()
}

fn state_changed(previous: Option<&RemoteSyncPayload>, next: &RemoteSyncPayload) -> bool {
    let Some(old) = previous else {
        return true;
    };
    let expected = old.position_secs
        + if old.is_playing {
            next.sent_at_ms.saturating_sub(old.sent_at_ms) as f64 / 1000.0
        } else {
            0.0
        };
    let queue_changed = old.queue.len() != next.queue.len()
        || old
            .queue
            .iter()
            .zip(next.queue.iter())
            .any(|(a, b)| a.id != b.id);
    old.track.as_ref().map(|t| &t.id) != next.track.as_ref().map(|t| &t.id)
        || old.is_playing != next.is_playing
        || old.allow_controls != next.allow_controls
        || old.source_name != next.source_name
        || old.host_name != next.host_name
        || old.added_by != next.added_by
        || queue_changed
        || (expected - next.position_secs).abs() > 0.8
}

async fn write_frame<T: Serialize>(send: &mut SendStream, message: &T) -> Result<()> {
    let bytes = serde_json::to_vec(message)?;
    ensure!(bytes.len() <= MAX_FRAME, "Mensaje SPIN demasiado grande");
    timeout(IO_TIMEOUT, async {
        send.write_u32(bytes.len() as u32).await?;
        send.write_all(&bytes).await?;
        Ok::<_, anyhow::Error>(())
    })
    .await??;
    Ok(())
}

async fn read_frame<T: DeserializeOwned>(recv: &mut RecvStream) -> Result<T> {
    let len = recv.read_u32().await? as usize;
    ensure!(len <= MAX_FRAME, "Mensaje SPIN demasiado grande");
    let mut bytes = vec![0; len];
    recv.read_exact(&mut bytes).await?;
    Ok(serde_json::from_slice(&bytes)?)
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct RosterState {
    host_name: String,
    host_avatar: Option<String>,
    participants: Vec<SpinParticipant>,
}

fn sanitize_client_id(raw: Option<&str>) -> Option<String> {
    let trimmed = raw?.trim();
    if trimmed.len() < 8 || trimmed.len() > 64 {
        return None;
    }
    if trimmed
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        Some(trimmed.to_string())
    } else {
        None
    }
}

fn generate_client_id() -> String {
    let mut bytes = [0u8; 16];
    let _ = SystemRandom::new().fill(&mut bytes);
    let mut out = String::with_capacity(32);
    for b in bytes {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

fn local_client_id() -> String {
    static CLIENT_ID: OnceLock<String> = OnceLock::new();
    CLIENT_ID
        .get_or_init(|| {
            if let Some(dir) = crate::models::data_dir() {
                let path = dir.join("spin-client-id");
                if let Ok(raw) = std::fs::read_to_string(&path)
                    && let Some(clean) = sanitize_client_id(Some(&raw))
                {
                    return clean;
                }
                let generated = generate_client_id();
                let _ = std::fs::create_dir_all(&dir);
                let _ = std::fs::write(&path, &generated);
                return generated;
            }
            generate_client_id()
        })
        .clone()
}

enum GuestTerminate {
    Kicked,
    Replaced,
}

struct ConnectedGuest {
    name: String,
    avatar: Option<String>,
    client_id: Option<String>,
    terminate_tx: Option<oneshot::Sender<GuestTerminate>>,
}

struct HostShared {
    next_guest_id: AtomicU64,
    allow_controls: AtomicBool,
    host_profile: Mutex<GuestProfile>,
    guests: Mutex<HashMap<String, ConnectedGuest>>,
    roster_tx: watch::Sender<RosterState>,
    roster_ui_tx: async_channel::Sender<HostRosterUpdate>,
}

impl HostShared {
    fn build_roster_locked(
        profile: &GuestProfile,
        guests: &HashMap<String, ConnectedGuest>,
    ) -> RosterState {
        let mut participants = Vec::with_capacity(guests.len() + 1);
        participants.push(SpinParticipant {
            id: "host".into(),
            name: profile.name.clone(),
            avatar: profile.avatar.clone(),
            is_host: true,
        });
        let mut guest_entries: Vec<(&String, &ConnectedGuest)> = guests.iter().collect();
        guest_entries.sort_by_key(|(a, _)| *a);
        for (id, guest) in guest_entries {
            participants.push(SpinParticipant {
                id: id.clone(),
                name: guest.name.clone(),
                avatar: guest.avatar.clone(),
                is_host: false,
            });
        }
        RosterState {
            host_name: profile.name.clone(),
            host_avatar: profile.avatar.clone(),
            participants,
        }
    }

    fn emit_roster(&self, joined: Option<String>, left: Option<String>) {
        let profile = self.host_profile.lock().map(|g| g.clone()).unwrap_or_default();
        let guests = self.guests.lock().expect("SPIN guests mutex");
        let roster = Self::build_roster_locked(&profile, &guests);
        drop(guests);
        let participants = roster.participants.clone();
        self.roster_tx.send_replace(roster);
        let _ = self.roster_ui_tx.try_send(HostRosterUpdate {
            participants,
            joined,
            left,
        });
    }

    fn register_guest(&self, terminate_tx: oneshot::Sender<GuestTerminate>) -> String {
        let seq = self.next_guest_id.fetch_add(1, Ordering::Relaxed) + 1;
        let id = format!("g-{seq}");
        let mut guests = self.guests.lock().expect("SPIN guests mutex");
        guests.insert(
            id.clone(),
            ConnectedGuest {
                name: format!("Guest {seq}"),
                avatar: None,
                client_id: None,
                terminate_tx: Some(terminate_tx),
            },
        );
        drop(guests);
        self.emit_roster(None, None);
        id
    }

    fn update_guest_profile(
        &self,
        id: &str,
        name: Option<&str>,
        avatar: Option<&str>,
        client_id: Option<&str>,
    ) -> Option<String> {
        let clean_name = sanitize_name(name);
        let clean_avatar = sanitize_avatar(avatar);
        let clean_client_id = sanitize_client_id(client_id);
        let mut joined_name = None;
        let mut changed = false;
        let mut replaced_senders: Vec<oneshot::Sender<GuestTerminate>> = Vec::new();
        if let Ok(mut guests) = self.guests.lock() {
            let current_name = if let Some(guest) = guests.get_mut(id) {
                if let Some(n) = clean_name
                    && guest.name != n
                {
                    if guest.name.starts_with("Guest ") {
                        joined_name = Some(n.clone());
                    }
                    guest.name = n;
                    changed = true;
                }
                if guest.avatar != clean_avatar {
                    guest.avatar = clean_avatar;
                    changed = true;
                }
                if clean_client_id.is_some() && guest.client_id != clean_client_id {
                    guest.client_id = clean_client_id.clone();
                }
                let final_name = guest.name.clone();
                let final_avatar = guest.avatar.clone();
                let final_cid = guest.client_id.clone();

                // Deduplicate stale connections from the same device (by client_id, or fallback by
                // identical non-generic name + avatar for older clients without client_id).
                let dup_ids: Vec<String> = guests
                    .iter()
                    .filter(|(other_id, other)| {
                        if other_id.as_str() == id {
                            return false;
                        }
                        if let (Some(cid), Some(other_cid)) = (&final_cid, &other.client_id) {
                            return cid == other_cid;
                        }
                        final_cid.is_none()
                            && other.client_id.is_none()
                            && !final_name.starts_with("Guest ")
                            && other.name == final_name
                            && other.avatar == final_avatar
                    })
                    .map(|(other_id, _)| other_id.clone())
                    .collect();

                for dup_id in dup_ids {
                    if let Some(mut stale) = guests.remove(&dup_id) {
                        if let Some(tx) = stale.terminate_tx.take() {
                            replaced_senders.push(tx);
                        }
                        changed = true;
                        joined_name = None;
                    }
                }
                Some(final_name)
            } else {
                None
            };
            drop(guests);
            for tx in replaced_senders {
                let _ = tx.send(GuestTerminate::Replaced);
            }
            if let Some(name) = current_name {
                if changed {
                    self.emit_roster(joined_name, None);
                }
                return Some(name);
            }
        }
        None
    }

    fn guest_name(&self, id: &str) -> String {
        self.guests
            .lock()
            .ok()
            .and_then(|g| g.get(id).map(|entry| entry.name.clone()))
            .unwrap_or_else(|| String::from("remoto"))
    }

    fn remove_guest(&self, id: &str) {
        let removed_name = self
            .guests
            .lock()
            .ok()
            .and_then(|mut g| g.remove(id))
            .map(|g| g.name);
        if let Some(name) = removed_name {
            let left = if name.starts_with("Guest ") {
                None
            } else {
                Some(name)
            };
            self.emit_roster(None, left);
        }
    }

    fn kick_guest(&self, id: &str) -> bool {
        let terminate_tx = self
            .guests
            .lock()
            .ok()
            .and_then(|mut g| g.get_mut(id).and_then(|entry| entry.terminate_tx.take()));
        if let Some(tx) = terminate_tx {
            let _ = tx.send(GuestTerminate::Kicked);
            return true;
        }
        false
    }

    fn guest_count(&self) -> usize {
        self.guests.lock().map(|g| g.len()).unwrap_or(0)
    }

    fn participants(&self) -> Vec<SpinParticipant> {
        self.roster_tx.borrow().participants.clone()
    }
}

pub struct HostPublisher {
    pub invitation: String,
    sender: watch::Sender<Option<RemoteSyncPayload>>,
    shared: Arc<HostShared>,
    shutdown_tx: watch::Sender<bool>,
    task: Option<JoinHandle<()>>,
    endpoint: Endpoint,
}

impl HostPublisher {
    pub async fn new(
        commands: async_channel::Sender<JamRequest>,
        roster_ui_tx: async_channel::Sender<HostRosterUpdate>,
        host_name: Option<String>,
        host_avatar: Option<String>,
    ) -> Result<Self> {
        let endpoint = Endpoint::builder(presets::N0)
            .alpns(vec![ALPN.to_vec()])
            .bind()
            .await?;
        // The local addresses in the ticket still work if the relay is unavailable.
        let _ = timeout(Duration::from_secs(6), endpoint.online()).await;
        Self::serve(endpoint, commands, roster_ui_tx, host_name, host_avatar)
    }

    fn serve(
        endpoint: Endpoint,
        commands: async_channel::Sender<JamRequest>,
        roster_ui_tx: async_channel::Sender<HostRosterUpdate>,
        host_name: Option<String>,
        host_avatar: Option<String>,
    ) -> Result<Self> {
        let mut token = [0; 16];
        SystemRandom::new()
            .fill(&mut token)
            .map_err(|_| anyhow::anyhow!("No se pudo generar el ticket SPIN"))?;
        let invitation = encode_ticket(endpoint.addr(), &token);
        let room = invitation.clone();
        let listener = endpoint.clone();
        let profile = GuestProfile::sanitized(host_name, host_avatar, &local_display_name());
        let initial_roster = RosterState {
            host_name: profile.name.clone(),
            host_avatar: profile.avatar.clone(),
            participants: vec![SpinParticipant {
                id: "host".into(),
                name: profile.name.clone(),
                avatar: profile.avatar.clone(),
                is_host: true,
            }],
        };
        let (roster_tx, _) = watch::channel(initial_roster);
        let shared = Arc::new(HostShared {
            next_guest_id: AtomicU64::new(0),
            allow_controls: AtomicBool::new(false),
            host_profile: Mutex::new(profile),
            guests: Mutex::new(HashMap::new()),
            roster_tx,
            roster_ui_tx,
        });
        let shared_for_task = Arc::clone(&shared);
        let (sender, receiver) = watch::channel(None);
        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let mut task_shutdown = shutdown_rx.clone();
        let task = runtime().spawn(async move {
            let mut guests = JoinSet::new();
            loop {
                tokio::select! {
                    changed = task_shutdown.changed() => {
                        if changed.is_err() || *task_shutdown.borrow() {
                            break;
                        }
                    }
                    _ = guests.join_next(), if !guests.is_empty() => {}
                    incoming = listener.accept() => {
                        let Some(incoming) = incoming else { break };
                        if guests.len() >= MAX_GUESTS {
                            incoming.refuse();
                            continue;
                        }
                        let state = receiver.clone();
                        let commands = commands.clone();
                        let room = room.clone();
                        let shared = Arc::clone(&shared_for_task);
                        let shutdown = shutdown_rx.clone();
                        guests.spawn(async move {
                            if let Ok(Ok(connection)) = timeout(CONNECT_TIMEOUT, incoming).await {
                                let close_reason = serve_guest(
                                    &connection,
                                    token,
                                    state,
                                    commands,
                                    room,
                                    shared,
                                    shutdown,
                                ).await;
                                match close_reason {
                                    Ok(GuestExit::HostClosed) => {
                                        connection.close(1u32.into(), b"SPIN_HOST_CLOSED");
                                    }
                                    Ok(GuestExit::Kicked) => {
                                        connection.close(2u32.into(), b"SPIN_KICKED");
                                    }
                                    _ => {
                                        connection.close(0u32.into(), b"SPIN");
                                    }
                                }
                            }
                        });
                    }
                }
            }
            while guests.join_next().await.is_some() {}
        });
        Ok(Self {
            invitation,
            sender,
            shared,
            shutdown_tx,
            task: Some(task),
            endpoint,
        })
    }

    pub fn publish(&self, mut payload: RemoteSyncPayload) {
        payload.queue.truncate(MAX_REMOTE_QUEUE_ITEMS);
        self.shared
            .allow_controls
            .store(payload.allow_controls, Ordering::Release);
        self.sender.send_replace(Some(payload));
    }

    pub fn set_allow_controls(&self, allow: bool) {
        self.shared.allow_controls.store(allow, Ordering::Release);
        self.sender.send_modify(|slot| {
            if let Some(payload) = slot {
                payload.allow_controls = allow;
                payload.sent_at_ms = now_ms();
            } else {
                let host_name = self
                    .shared
                    .host_profile
                    .lock()
                    .map(|p| p.name.clone())
                    .unwrap_or_else(|_| local_display_name());
                *slot = Some(RemoteSyncPayload {
                    track: None,
                    position_secs: 0.0,
                    is_playing: false,
                    sent_at_ms: now_ms(),
                    allow_controls: allow,
                    source_name: String::from("SPIN"),
                    host_name,
                    queue: Vec::new(),
                    added_by: HashMap::new(),
                });
            }
        });
    }

    pub fn set_host_profile(&self, name: Option<String>, avatar: Option<String>) {
        let next = GuestProfile::sanitized(name, avatar, &local_display_name());
        let changed = {
            let mut guard = self.shared.host_profile.lock().expect("SPIN host profile");
            if guard.name == next.name && guard.avatar == next.avatar {
                false
            } else {
                *guard = next.clone();
                true
            }
        };
        if changed {
            self.shared.emit_roster(None, None);
            self.sender.send_modify(|slot| {
                if let Some(payload) = slot {
                    payload.host_name = next.name;
                    payload.sent_at_ms = now_ms();
                }
            });
        }
    }

    pub fn guest_count(&self) -> usize {
        self.shared.guest_count()
    }

    pub fn participants(&self) -> Vec<SpinParticipant> {
        self.shared.participants()
    }

    pub fn kick_guest(&self, guest_id: &str) -> bool {
        self.shared.kick_guest(guest_id)
    }

    pub fn shutdown(&self) {
        let _ = self.shutdown_tx.send(true);
    }
}

impl Drop for HostPublisher {
    fn drop(&mut self) {
        let _ = self.shutdown_tx.send(true);
        let task = self.task.take();
        let endpoint = self.endpoint.clone();
        runtime().spawn(async move {
            if let Some(mut task) = task {
                tokio::select! {
                    _ = &mut task => {}
                    _ = tokio::time::sleep(Duration::from_millis(800)) => {
                        task.abort();
                    }
                }
            }
            endpoint.close().await;
        });
    }
}

enum GuestExit {
    Disconnected,
    HostClosed,
    Kicked,
}

struct GuestEntryGuard {
    id: String,
    shared: Arc<HostShared>,
}

impl Drop for GuestEntryGuard {
    fn drop(&mut self) {
        self.shared.remove_guest(&self.id);
    }
}

fn empty_sync_snapshot(shared: &HostShared) -> RemoteSyncPayload {
    let host_name = shared
        .host_profile
        .lock()
        .map(|p| p.name.clone())
        .unwrap_or_else(|_| local_display_name());
    RemoteSyncPayload {
        track: None,
        position_secs: 0.0,
        is_playing: false,
        sent_at_ms: now_ms(),
        allow_controls: shared.allow_controls.load(Ordering::Acquire),
        source_name: String::from("SPIN"),
        host_name,
        queue: Vec::new(),
        added_by: HashMap::new(),
    }
}

async fn finish_guest_with_notice(
    connection: &Connection,
    send: &mut SendStream,
    msg: ServerMessage,
    exit: GuestExit,
) -> Result<GuestExit> {
    let _ = write_frame(send, &msg).await;
    let _ = send.finish();
    tokio::select! {
        _ = connection.closed() => {}
        _ = tokio::time::sleep(Duration::from_millis(350)) => {}
    }
    Ok(exit)
}

async fn serve_guest(
    connection: &Connection,
    token: [u8; 16],
    mut state: watch::Receiver<Option<RemoteSyncPayload>>,
    commands: async_channel::Sender<JamRequest>,
    room: String,
    shared: Arc<HostShared>,
    mut shutdown_rx: watch::Receiver<bool>,
) -> Result<GuestExit> {
    let (mut send, mut recv) = timeout(IO_TIMEOUT, async {
        let (send, mut recv) = connection.accept_bi().await?;
        let mut provided = [0; 16];
        recv.read_exact(&mut provided).await?;
        ensure!(provided == token, "Ticket SPIN inválido");
        Ok::<_, anyhow::Error>((send, recv))
    })
    .await??;

    let (terminate_tx, mut terminate_rx) = oneshot::channel();
    let guest_id = shared.register_guest(terminate_tx);
    let _guest_guard = GuestEntryGuard {
        id: guest_id.clone(),
        shared: Arc::clone(&shared),
    };

    let (direct_tx, mut direct_rx) = mpsc::channel::<ServerMessage>(16);
    let mut roster_rx = shared.roster_tx.subscribe();

    // Send immediate initial roster & sync snapshot so the guest never stalls waiting for playback.
    let initial_roster = roster_rx.borrow_and_update().clone();
    write_frame(
        &mut send,
        &ServerMessage::Roster {
            host_name: initial_roster.host_name,
            host_avatar: initial_roster.host_avatar,
            participants: initial_roster.participants,
        },
    )
    .await?;

    let mut initial_sync = state
        .borrow_and_update()
        .clone()
        .unwrap_or_else(|| empty_sync_snapshot(&shared));
    let mut last_sync = Some(initial_sync.clone());
    initial_sync.position_secs = initial_sync.position_at(now_ms());
    initial_sync.sent_at_ms = now_ms();
    initial_sync.queue.truncate(MAX_REMOTE_QUEUE_ITEMS);
    write_frame(&mut send, &ServerMessage::Sync(Box::new(initial_sync))).await?;

    let state_for_cmds = state.clone();
    let shared_for_cmds = Arc::clone(&shared);
    let guest_id_for_cmds = guest_id.clone();

    if *shutdown_rx.borrow() {
        return finish_guest_with_notice(
            connection,
            &mut send,
            ServerMessage::HostClosed {
                reason: String::from("El anfitrión terminó la sesión SPIN."),
            },
            GuestExit::HostClosed,
        )
        .await;
    }

    tokio::select! {
        result = async {
            let mut sent = Instant::now();
            loop {
                let next_heartbeat = sent + HEARTBEAT_INTERVAL;
                tokio::select! {
                    biased;
                    reason = &mut terminate_rx => {
                        return match reason {
                            Ok(GuestTerminate::Kicked) => {
                                finish_guest_with_notice(
                                    connection,
                                    &mut send,
                                    ServerMessage::Kicked {
                                        reason: String::from("El anfitrión te desconectó de la sesión SPIN."),
                                    },
                                    GuestExit::Kicked,
                                )
                                .await
                            }
                            Ok(GuestTerminate::Replaced) | Err(_) => Ok(GuestExit::Disconnected),
                        };
                    }
                    changed = shutdown_rx.changed() => {
                        if changed.is_err() || *shutdown_rx.borrow() {
                            return finish_guest_with_notice(
                                connection,
                                &mut send,
                                ServerMessage::HostClosed {
                                    reason: String::from("El anfitrión terminó la sesión SPIN."),
                                },
                                GuestExit::HostClosed,
                            )
                            .await;
                        }
                    }
                    changed = state.changed() => {
                        if changed.is_err() {
                            return finish_guest_with_notice(
                                connection,
                                &mut send,
                                ServerMessage::HostClosed {
                                    reason: String::from("El anfitrión terminó la sesión SPIN."),
                                },
                                GuestExit::HostClosed,
                            )
                            .await;
                        }
                        let snapshot = state.borrow_and_update().clone();
                        if let Some(mut snapshot) = snapshot
                            && (state_changed(last_sync.as_ref(), &snapshot) || sent.elapsed() >= HEARTBEAT_INTERVAL)
                        {
                            last_sync = Some(snapshot.clone());
                            snapshot.position_secs = snapshot.position_at(now_ms());
                            snapshot.sent_at_ms = now_ms();
                            snapshot.queue.truncate(MAX_REMOTE_QUEUE_ITEMS);
                            write_frame(&mut send, &ServerMessage::Sync(Box::new(snapshot))).await?;
                            sent = Instant::now();
                        }
                    }
                    _ = tokio::time::sleep_until(next_heartbeat) => {
                        let mut snapshot = state
                            .borrow_and_update()
                            .clone()
                            .unwrap_or_else(|| empty_sync_snapshot(&shared));
                        last_sync = Some(snapshot.clone());
                        snapshot.position_secs = snapshot.position_at(now_ms());
                        snapshot.sent_at_ms = now_ms();
                        snapshot.queue.truncate(MAX_REMOTE_QUEUE_ITEMS);
                        write_frame(&mut send, &ServerMessage::Sync(Box::new(snapshot))).await?;
                        sent = Instant::now();
                    }
                    changed = roster_rx.changed() => {
                        if changed.is_ok() {
                            let r = roster_rx.borrow_and_update().clone();
                            write_frame(
                                &mut send,
                                &ServerMessage::Roster {
                                    host_name: r.host_name,
                                    host_avatar: r.host_avatar,
                                    participants: r.participants,
                                },
                            ).await?;
                        }
                    }
                    Some(msg) = direct_rx.recv() => {
                        write_frame(&mut send, &msg).await?;
                        if matches!(msg, ServerMessage::Sync(_)) {
                            sent = Instant::now();
                        }
                    }
                }
            }
        } => result,
        result = async {
            loop {
                let event = timeout(
                    GUEST_IDLE_TIMEOUT,
                    read_frame::<RemoteGuestEvent>(&mut recv),
                )
                .await??;
                match event {
                    RemoteGuestEvent::Hello {
                        name,
                        avatar,
                        client_id,
                    } => {
                        shared_for_cmds.update_guest_profile(
                            &guest_id_for_cmds,
                            Some(&name),
                            avatar.as_deref(),
                            client_id.as_deref(),
                        );
                    }
                    RemoteGuestEvent::Ping { client_ms } => {
                        let _ = direct_tx
                            .send(ServerMessage::Pong {
                                client_ms,
                                host_ms: now_ms(),
                            })
                            .await;
                    }
                    RemoteGuestEvent::RequestResync => {
                        let mut snapshot = state_for_cmds
                            .borrow()
                            .clone()
                            .unwrap_or_else(|| empty_sync_snapshot(&shared_for_cmds));
                        snapshot.position_secs = snapshot.position_at(now_ms());
                        snapshot.sent_at_ms = now_ms();
                        snapshot.queue.truncate(MAX_REMOTE_QUEUE_ITEMS);
                        let _ = direct_tx.send(ServerMessage::Sync(Box::new(snapshot))).await;
                    }
                    RemoteGuestEvent::AddTrack(mut track) => {
                        track.is_music = false;
                        let guest_name = shared_for_cmds.guest_name(&guest_id_for_cmds);
                        commands.try_send(JamRequest {
                            source: JamSource::Remote(room.clone()),
                            command: JamCommand::AddTrack {
                                video_id: track.id.clone(),
                                guest_name,
                                track: Some(Box::new(track)),
                            },
                        })?;
                        tokio::time::sleep(Duration::from_millis(120)).await;
                    }
                    RemoteGuestEvent::AddTrackNamed {
                        mut track,
                        guest_name,
                    } => {
                        track.is_music = false;
                        let name = sanitize_name(guest_name.as_deref())
                            .unwrap_or_else(|| shared_for_cmds.guest_name(&guest_id_for_cmds));
                        commands.try_send(JamRequest {
                            source: JamSource::Remote(room.clone()),
                            command: JamCommand::AddTrack {
                                video_id: track.id.clone(),
                                guest_name: name,
                                track: Some(Box::new(track)),
                            },
                        })?;
                        tokio::time::sleep(Duration::from_millis(120)).await;
                    }
                    RemoteGuestEvent::Control(action) => {
                        let allowed = shared_for_cmds.allow_controls.load(Ordering::Acquire);
                        if !allowed {
                            tokio::time::sleep(Duration::from_millis(120)).await;
                            continue;
                        }
                        let command = match action.as_str() {
                            "play_pause" => JamCommand::TogglePlayPause,
                            "next" => JamCommand::NextTrack,
                            "prev" => JamCommand::PrevTrack,
                            _ => bail!("Control SPIN inválido"),
                        };
                        commands.try_send(JamRequest {
                            source: JamSource::Remote(room.clone()),
                            command,
                        })?;
                        tokio::time::sleep(Duration::from_millis(120)).await;
                    }
                    RemoteGuestEvent::Seek { position_secs } => {
                        if !position_secs.is_finite() || position_secs < 0.0 {
                            continue;
                        }
                        if !shared_for_cmds.allow_controls.load(Ordering::Acquire) {
                            tokio::time::sleep(Duration::from_millis(120)).await;
                            continue;
                        }
                        commands.try_send(JamRequest {
                            source: JamSource::Remote(room.clone()),
                            command: JamCommand::Seek(position_secs),
                        })?;
                        tokio::time::sleep(Duration::from_millis(120)).await;
                    }
                    RemoteGuestEvent::MoveQueue { from, to } => {
                        if from == 0 || to == 0 || from == to {
                            continue;
                        }
                        if !shared_for_cmds.allow_controls.load(Ordering::Acquire) {
                            tokio::time::sleep(Duration::from_millis(120)).await;
                            continue;
                        }
                        commands.try_send(JamRequest {
                            source: JamSource::Remote(room.clone()),
                            command: JamCommand::MoveTrack {
                                from,
                                to,
                                relative: true,
                            },
                        })?;
                        tokio::time::sleep(Duration::from_millis(120)).await;
                    }
                }
            }
        } => result.map(|()| GuestExit::Disconnected),
    }
}

pub struct GuestSession {
    _stop: oneshot::Sender<()>,
    events: async_channel::Sender<RemoteGuestEvent>,
    connected: Arc<AtomicBool>,
    profile: Arc<Mutex<GuestProfile>>,
}

impl GuestSession {
    pub fn send(&self, event: RemoteGuestEvent) -> bool {
        self.connected.load(Ordering::Acquire) && self.events.try_send(event).is_ok()
    }

    pub fn update_profile(&self, name: Option<String>, avatar: Option<String>) {
        let clean = GuestProfile::sanitized(name, avatar, &local_display_name());
        if let Ok(mut guard) = self.profile.lock() {
            *guard = clean.clone();
        }
        let _ = self.send(RemoteGuestEvent::Hello {
            name: clean.name,
            avatar: clean.avatar,
            client_id: Some(local_client_id()),
        });
    }

    pub fn request_resync(&self) -> bool {
        self.send(RemoteGuestEvent::RequestResync)
    }
}

async fn emit_event(
    ui_tx: &async_channel::Sender<RemoteUpdate>,
    target: &str,
    event: RemoteEvent,
) -> Result<()> {
    ui_tx
        .send(RemoteUpdate {
            target: target.into(),
            event,
        })
        .await
        .map_err(|_| anyhow::anyhow!("SPIN UI channel closed"))
}

enum RoomExit {
    Disconnected,
    ClosedByRemote,
}

async fn receive_room(
    connection: &Connection,
    token: &[u8; 16],
    events: &async_channel::Receiver<RemoteGuestEvent>,
    target: &str,
    ui_tx: &async_channel::Sender<RemoteUpdate>,
    connected: &AtomicBool,
    profile: &Arc<Mutex<GuestProfile>>,
) -> Result<RoomExit> {
    let (mut send, mut recv) = timeout(IO_TIMEOUT, connection.open_bi()).await??;
    timeout(IO_TIMEOUT, send.write_all(token)).await??;

    let current_profile = profile.lock().map(|p| p.clone()).unwrap_or_default();
    write_frame(
        &mut send,
        &RemoteGuestEvent::Hello {
            name: current_profile.name,
            avatar: current_profile.avatar,
            client_id: Some(local_client_id()),
        },
    )
    .await?;
    write_frame(
        &mut send,
        &RemoteGuestEvent::Ping {
            client_ms: now_ms(),
        },
    )
    .await?;

    let mut clock_offset_ms: Option<i64> = None;
    let mut rtt_ms: u32 = 0;
    let mut ping_interval = tokio::time::interval(PING_INTERVAL);
    ping_interval.tick().await;

    loop {
        tokio::select! {
            _ = ping_interval.tick() => {
                write_frame(&mut send, &RemoteGuestEvent::Ping { client_ms: now_ms() }).await?;
            }
            msg_res = timeout(READ_IDLE_TIMEOUT, read_frame::<ServerMessage>(&mut recv)) => {
                let msg = msg_res??;
                match msg {
                    ServerMessage::Pong { client_ms, host_ms } => {
                        let recv_ms = now_ms();
                        let sample_rtt = recv_ms.saturating_sub(client_ms);
                        rtt_ms = sample_rtt.min(u32::MAX as u64) as u32;
                        let half_rtt = (sample_rtt / 2) as i64;
                        clock_offset_ms = Some((host_ms as i64 + half_rtt) - (recv_ms as i64));
                    }
                    ServerMessage::Roster { host_name, host_avatar, participants } => {
                        connected.store(true, Ordering::Release);
                        emit_event(
                            ui_tx,
                            target,
                            RemoteEvent::Roster {
                                host_name,
                                host_avatar,
                                participants,
                            },
                        ).await?;
                    }
                    ServerMessage::Sync(mut payload) => {
                        ensure!(
                            payload.position_secs.is_finite() && payload.position_secs >= 0.0,
                            "Posición SPIN inválida"
                        );
                        let local_now = now_ms();
                        let transit_ms = if let Some(offset) = clock_offset_ms {
                            ((local_now as i64 + offset) - payload.sent_at_ms as i64)
                                .clamp(0, 5000) as u64
                        } else {
                            (rtt_ms / 2).min(1500) as u64
                        };
                        if payload.is_playing {
                            payload.position_secs += transit_ms as f64 / 1000.0;
                        }
                        // Use the receiver's clock from here onward for local interpolation.
                        payload.sent_at_ms = local_now;
                        connected.store(true, Ordering::Release);
                        emit_event(
                            ui_tx,
                            target,
                            RemoteEvent::Sync { payload, rtt_ms },
                        ).await?;
                    }
                    ServerMessage::HostClosed { reason } => {
                        connected.store(false, Ordering::Release);
                        emit_event(
                            ui_tx,
                            target,
                            RemoteEvent::Closed {
                                reason,
                                kicked: false,
                            },
                        ).await?;
                        return Ok(RoomExit::ClosedByRemote);
                    }
                    ServerMessage::Kicked { reason } => {
                        connected.store(false, Ordering::Release);
                        emit_event(
                            ui_tx,
                            target,
                            RemoteEvent::Closed {
                                reason,
                                kicked: true,
                            },
                        ).await?;
                        return Ok(RoomExit::ClosedByRemote);
                    }
                }
            }
            ev = events.recv() => {
                let Ok(event) = ev else { break };
                write_frame(&mut send, &event).await?;
            }
        }
    }
    Ok(RoomExit::Disconnected)
}

pub fn start_guest_sync(
    target: String,
    profile: GuestProfile,
    ui_tx: async_channel::Sender<RemoteUpdate>,
) -> GuestSession {
    let (sender, events) = async_channel::bounded(16);
    let is_lan = target.starts_with("http://") || target.starts_with("https://");
    let connected = Arc::new(AtomicBool::new(is_lan));
    let ready = connected.clone();
    let profile_arc = Arc::new(Mutex::new(profile));
    let profile_for_task = Arc::clone(&profile_arc);
    let (stop, stopped) = oneshot::channel();
    runtime().spawn(async move {
        if is_lan {
            tokio::select! {
                _ = stopped => {}
                _ = poll_lan(&target, &ui_tx) => {}
                _ = async {
                    while let Ok(event) = events.recv().await {
                        if publish_lan(&target, event).await.is_err() {
                            let _ = emit_event(
                                &ui_tx,
                                &target,
                                RemoteEvent::Error {
                                    message: "SPIN: el anfitrión local rechazó el comando.".into(),
                                },
                            )
                            .await;
                        }
                    }
                } => {}
            }
            return;
        }
        let Ok((addr, token)) = parse_ticket(&target) else {
            return;
        };
        let Ok(endpoint) = Endpoint::bind(presets::N0).await else {
            let _ = emit_event(
                &ui_tx,
                &target,
                RemoteEvent::Error {
                    message: "SPIN: no se pudo iniciar la conexión P2P.".into(),
                },
            )
            .await;
            return;
        };
        tokio::select! {
            _ = stopped => {}
            _ = async {
                let _ = emit_event(
                    &ui_tx,
                    &target,
                    RemoteEvent::Status {
                        status: "connecting",
                        attempt: 1,
                        message: None,
                    },
                )
                .await;
                let _ = timeout(Duration::from_secs(5), endpoint.online()).await;

                let mut attempt: u32 = 0;
                let mut backoff_secs: u64 = 1;
                let mut notified_lost = false;
                loop {
                    attempt = attempt.saturating_add(1);
                    if let Ok(Ok(connection)) = timeout(CONNECT_TIMEOUT, endpoint.connect(addr.clone(), ALPN)).await {
                        while events.try_recv().is_ok() {}
                        let exit = receive_room(
                            &connection,
                            &token,
                            &events,
                            &target,
                            &ui_tx,
                            &ready,
                            &profile_for_task,
                        )
                        .await;
                        let close_reason = connection.close_reason();
                        connection.close(0u32.into(), b"SPIN");
                        if matches!(exit, Ok(RoomExit::ClosedByRemote)) {
                            break;
                        }
                        if let Some(iroh::endpoint::ConnectionError::ApplicationClosed(ac)) = close_reason {
                            let code_bytes = ac.reason.as_ref();
                            if code_bytes == b"SPIN_HOST_CLOSED" || code_bytes == b"SPIN_KICKED" {
                                let kicked = code_bytes == b"SPIN_KICKED";
                                let _ = emit_event(
                                    &ui_tx,
                                    &target,
                                    RemoteEvent::Closed {
                                        reason: if kicked {
                                            String::from("El anfitrión te desconectó de la sesión SPIN.")
                                        } else {
                                            String::from("El anfitrión terminó la sesión SPIN.")
                                        },
                                        kicked,
                                    },
                                )
                                .await;
                                break;
                            }
                        }
                        if ready.swap(false, Ordering::AcqRel) {
                            attempt = 0;
                            backoff_secs = 1;
                            notified_lost = false;
                        }
                    }
                    let _ = emit_event(
                        &ui_tx,
                        &target,
                        RemoteEvent::Status {
                            status: "reconnecting",
                            attempt,
                            message: if !notified_lost && attempt >= 2 {
                                notified_lost = true;
                                Some("SPIN: reconectando con la sala…".into())
                            } else {
                                None
                            },
                        },
                    )
                    .await;
                    tokio::time::sleep(Duration::from_secs(backoff_secs)).await;
                    backoff_secs = (backoff_secs * 2).min(8);
                }
            } => {}
        }
        endpoint.close().await;
    });
    GuestSession {
        _stop: stop,
        events: sender,
        connected,
        profile: profile_arc,
    }
}

async fn publish_lan(target: &str, event: RemoteGuestEvent) -> Result<()> {
    let (path, body) = match event {
        RemoteGuestEvent::AddTrack(track) => ("/api/queue/add", serde_json::json!({"id":track.id})),
        RemoteGuestEvent::AddTrackNamed { track, guest_name } => (
            "/api/queue/add",
            serde_json::json!({"id": track.id, "guest": guest_name.unwrap_or_default()}),
        ),
        RemoteGuestEvent::Control(action) => ("/api/control", serde_json::json!({"action":action})),
        RemoteGuestEvent::MoveQueue { from, to } => (
            "/api/queue/move",
            serde_json::json!({"from": from, "to": to}),
        ),
        RemoteGuestEvent::Hello { .. }
        | RemoteGuestEvent::Ping { .. }
        | RemoteGuestEvent::RequestResync
        | RemoteGuestEvent::Seek { .. } => return Ok(()),
    };
    client()
        .post(format!("{target}{path}"))
        .timeout(IO_TIMEOUT)
        .json(&body)
        .send()
        .await?
        .error_for_status()?;
    Ok(())
}

async fn poll_lan(target: &str, ui_tx: &async_channel::Sender<RemoteUpdate>) {
    #[derive(Deserialize)]
    struct LocalStateResp {
        allow_controls: bool,
        is_playing: bool,
        position_secs: f64,
        #[serde(default)]
        host_name: String,
        now_playing: Option<crate::jam::JamTrackInfo>,
    }
    let mut reported = false;
    loop {
        let result: anyhow::Result<RemoteSyncPayload> = async {
            let st = client()
                .get(format!("{target}/api/state"))
                .timeout(IO_TIMEOUT)
                .send()
                .await?
                .error_for_status()?
                .json::<LocalStateResp>()
                .await?;
            let track = st.now_playing.map(|n| Track {
                id: n.id,
                title: n.title,
                artist: n.artist,
                artist_id: None,
                album: n.album,
                album_id: None,
                duration_secs: n.duration_secs,
                view_count: None,
                cover_url: n.cover_url.clone(),
                cover_large_url: n.cover_url,
                is_music: false,
                is_video: false,
            });
            Ok(RemoteSyncPayload {
                track,
                position_secs: st.position_secs,
                is_playing: st.is_playing,
                sent_at_ms: now_ms(),
                allow_controls: st.allow_controls,
                source_name: String::from("SPIN"),
                host_name: st.host_name,
                queue: Vec::new(),
                added_by: HashMap::new(),
            })
        }
        .await;
        match result {
            Ok(payload) => {
                if emit_event(
                    ui_tx,
                    target,
                    RemoteEvent::Sync {
                        payload: Box::new(payload),
                        rtt_ms: 0,
                    },
                )
                .await
                .is_err()
                {
                    break;
                }
                reported = false;
                tokio::time::sleep(Duration::from_millis(1500)).await;
            }
            Err(_) => {
                if !reported {
                    let _ = emit_event(
                        ui_tx,
                        target,
                        RemoteEvent::Error {
                            message: "SPIN: no se pudo consultar el anfitrión local.".into(),
                        },
                    )
                    .await;
                    reported = true;
                }
                tokio::time::sleep(Duration::from_secs(3)).await;
            }
        }
    }
}

pub fn ticket_qr_svg(ticket: &str) -> Option<String> {
    Some(
        qrcode::QrCode::new(ticket)
            .ok()?
            .render::<qrcode::render::svg::Color>()
            .min_dimensions(220, 220)
            .build(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn ticket_authorizes_state_roster_and_commands_until_host_closes() -> Result<()> {
        timeout(Duration::from_secs(20), async {
            let host = Endpoint::builder(presets::Minimal)
                .relay_mode(iroh::RelayMode::Disabled)
                .alpns(vec![ALPN.to_vec()])
                .bind()
                .await?;
            let addr = EndpointAddr::new(host.id()).with_ip_addr(std::net::SocketAddr::from((
                [127, 0, 0, 1],
                host.bound_sockets()[0].port(),
            )));
            let (commands, requests) = async_channel::bounded(8);
            let (roster_tx, roster_rx) = async_channel::unbounded();
            let host = HostPublisher::serve(
                host,
                commands,
                roster_tx,
                Some("HostOne".into()),
                None,
            )?;
            let (_, token) = parse_ticket(&host.invitation).unwrap();
            let previous = format!(
                "{}.{}",
                EndpointTicket::new(addr.clone()).encode_string(),
                URL_SAFE_NO_PAD.encode(token)
            );
            let compact = encode_ticket(addr.clone(), &token);
            assert!(compact.len() < previous.len());
            assert_eq!(parse_ticket(&previous).unwrap(), (addr.clone(), token));
            assert_eq!(parse_ticket(&compact).unwrap(), (addr, token));
            let ticket = format!("GYRO-{compact}");
            let code = normalize_room_code(&ticket).unwrap();
            assert!(normalize_room_code("GYRO-8492").is_err());
            assert!(ticket_qr_svg(&ticket).is_some());

            let (addr, token) = parse_ticket(&code).unwrap();
            let guest = Endpoint::builder(presets::Minimal)
                .relay_mode(iroh::RelayMode::Disabled)
                .bind()
                .await?;
            let wrong_connection = guest.connect(addr.clone(), ALPN).await?;
            let (mut send, mut recv) = wrong_connection.open_bi().await?;
            let mut wrong_token = token;
            wrong_token[0] ^= 1;
            send.write_all(&wrong_token).await?;
            assert!(read_frame::<ServerMessage>(&mut recv).await.is_err());
            assert!(requests.is_empty());

            let connection = guest.connect(addr, ALPN).await?;
            let (mut send, mut recv) = connection.open_bi().await?;
            send.write_all(&token).await?;

            // Immediate initial Roster + empty Sync even before host.publish()
            let first = read_frame::<ServerMessage>(&mut recv).await?;
            assert!(matches!(first, ServerMessage::Roster { ref host_name, .. } if host_name == "HostOne"));
            let second = read_frame::<ServerMessage>(&mut recv).await?;
            assert!(matches!(second, ServerMessage::Sync(ref p) if p.track.is_none() && !p.allow_controls));
            assert_eq!(host.guest_count(), 1);

            // Hello updates roster and triggers HostRosterUpdate
            write_frame(
                &mut send,
                &RemoteGuestEvent::Hello {
                    name: "Ana".into(),
                    avatar: Some("data:image/webp;base64,AAAA".into()),
                    client_id: Some("test-client-ana".into()),
                },
            )
            .await?;
            let roster_msg = read_frame::<ServerMessage>(&mut recv).await?;
            assert!(matches!(
                roster_msg,
                ServerMessage::Roster { ref participants, .. }
                    if participants.iter().any(|p| p.name == "Ana" && !p.is_host)
            ));
            let mut got_joined = false;
            while let Ok(ev) = roster_rx.try_recv() {
                if ev.joined.as_deref() == Some("Ana") {
                    got_joined = true;
                }
            }
            assert!(got_joined);

            // Ping / Pong
            write_frame(&mut send, &RemoteGuestEvent::Ping { client_ms: 12345 }).await?;
            let pong = read_frame::<ServerMessage>(&mut recv).await?;
            assert!(matches!(pong, ServerMessage::Pong { client_ms: 12345, .. }));

            let sample_track = Track {
                id: "dQw4w9WgXcQ".into(),
                title: "Song A".into(),
                artist: "Artist A".into(),
                artist_id: None,
                album: None,
                album_id: None,
                duration_secs: Some(212),
                view_count: None,
                cover_url: Some("https://lh3.googleusercontent.com/cover=w256-h256".into()),
                cover_large_url: None,
                is_music: true,
                is_video: false,
            };
            let mut snapshot = RemoteSyncPayload {
                track: Some(sample_track.clone()),
                position_secs: 21.0,
                is_playing: false,
                sent_at_ms: now_ms(),
                allow_controls: false,
                source_name: "Test".into(),
                host_name: "HostOne".into(),
                queue: vec![sample_track.clone()],
                added_by: HashMap::new(),
            };
            host.publish(snapshot.clone());
            let received = match read_frame::<ServerMessage>(&mut recv).await? {
                ServerMessage::Sync(p) => p,
                other => bail!("Expected Sync, got {other:?}"),
            };
            assert_eq!(received.position_secs, 21.0);
            assert!(!received.allow_controls);
            assert_eq!(received.queue.len(), 1);

            // Controls & Seek are ignored while allow_controls is false, but AddTrackNamed succeeds.
            write_frame(&mut send, &RemoteGuestEvent::Control("next".into())).await?;
            write_frame(&mut send, &RemoteGuestEvent::Seek { position_secs: 42.0 }).await?;
            write_frame(
                &mut send,
                &RemoteGuestEvent::AddTrackNamed {
                    track: sample_track.clone(),
                    guest_name: Some("Ana".into()),
                },
            )
            .await?;
            let add_req = requests.recv().await?;
            assert!(matches!(
                add_req.command,
                JamCommand::AddTrack {
                    ref video_id,
                    ref guest_name,
                    track: Some(ref track),
                } if video_id == "dQw4w9WgXcQ" && guest_name == "Ana" && track.title == sample_track.title && !track.is_music
            ));

            // Enabling allow_controls immediately updates guests and unlocks remote controls, seek, and move_queue.
            host.set_allow_controls(true);
            let updated = match read_frame::<ServerMessage>(&mut recv).await? {
                ServerMessage::Sync(p) => p,
                other => bail!("Expected Sync, got {other:?}"),
            };
            assert!(updated.allow_controls);

            snapshot.position_secs = 35.0;
            snapshot.allow_controls = true;
            host.publish(snapshot);
            let received = match read_frame::<ServerMessage>(&mut recv).await? {
                ServerMessage::Sync(p) => p,
                other => bail!("Expected Sync, got {other:?}"),
            };
            assert_eq!(received.position_secs, 35.0);

            write_frame(&mut send, &RemoteGuestEvent::Control("next".into())).await?;
            assert!(matches!(requests.recv().await?.command, JamCommand::NextTrack));

            write_frame(&mut send, &RemoteGuestEvent::Seek { position_secs: 77.5 }).await?;
            assert!(matches!(
                requests.recv().await?.command,
                JamCommand::Seek(pos) if (pos - 77.5).abs() < 0.01
            ));

            write_frame(&mut send, &RemoteGuestEvent::MoveQueue { from: 2, to: 1 }).await?;
            assert!(matches!(
                requests.recv().await?.command,
                JamCommand::MoveTrack { from: 2, to: 1, relative: true }
            ));

            // RequestResync triggers immediate Sync
            write_frame(&mut send, &RemoteGuestEvent::RequestResync).await?;
            let resynced = read_frame::<ServerMessage>(&mut recv).await?;
            assert!(matches!(resynced, ServerMessage::Sync(_)));

            // Kick guest sends ServerMessage::Kicked
            let guest_id = host
                .participants()
                .into_iter()
                .find(|p| !p.is_host)
                .map(|p| p.id)
                .unwrap();
            assert!(host.kick_guest(&guest_id));
            let kicked_msg = read_frame::<ServerMessage>(&mut recv).await?;
            assert!(matches!(kicked_msg, ServerMessage::Kicked { .. }));

            drop(host);
            connection.closed().await;
            guest.close().await;
            Ok::<_, anyhow::Error>(())
        })
        .await?
    }

    #[tokio::test]
    async fn host_shutdown_notifies_guests_cleanly() -> Result<()> {
        timeout(Duration::from_secs(15), async {
            let host_ep = Endpoint::builder(presets::Minimal)
                .relay_mode(iroh::RelayMode::Disabled)
                .alpns(vec![ALPN.to_vec()])
                .bind()
                .await?;
            let addr = EndpointAddr::new(host_ep.id()).with_ip_addr(std::net::SocketAddr::from((
                [127, 0, 0, 1],
                host_ep.bound_sockets()[0].port(),
            )));
            let (commands, _) = async_channel::bounded(4);
            let (roster_tx, _) = async_channel::unbounded();
            let host = HostPublisher::serve(host_ep, commands, roster_tx, None, None)?;
            let (_, token) = parse_ticket(&host.invitation).unwrap();

            let guest = Endpoint::builder(presets::Minimal)
                .relay_mode(iroh::RelayMode::Disabled)
                .bind()
                .await?;
            let conn = guest.connect(addr, ALPN).await?;
            let (mut send, mut recv) = conn.open_bi().await?;
            send.write_all(&token).await?;
            let _ = read_frame::<ServerMessage>(&mut recv).await?;
            let _ = read_frame::<ServerMessage>(&mut recv).await?;

            drop(host);
            let closed_msg = read_frame::<ServerMessage>(&mut recv).await?;
            assert!(matches!(closed_msg, ServerMessage::HostClosed { .. }));

            guest.close().await;
            Ok::<_, anyhow::Error>(())
        })
        .await?
    }

    #[tokio::test]
    async fn reconnecting_guest_with_same_client_id_replaces_stale_entry_without_duplicating()
    -> Result<()> {
        timeout(Duration::from_secs(15), async {
            let host_ep = Endpoint::builder(presets::Minimal)
                .relay_mode(iroh::RelayMode::Disabled)
                .alpns(vec![ALPN.to_vec()])
                .bind()
                .await?;
            let addr = EndpointAddr::new(host_ep.id()).with_ip_addr(std::net::SocketAddr::from((
                [127, 0, 0, 1],
                host_ep.bound_sockets()[0].port(),
            )));
            let (commands, _) = async_channel::bounded(4);
            let (roster_tx, _) = async_channel::unbounded();
            let host = HostPublisher::serve(
                host_ep,
                commands,
                roster_tx,
                Some("Host".into()),
                None,
            )?;
            let (_, token) = parse_ticket(&host.invitation).unwrap();

            let guest1 = Endpoint::builder(presets::Minimal)
                .relay_mode(iroh::RelayMode::Disabled)
                .bind()
                .await?;
            let conn1 = guest1.connect(addr.clone(), ALPN).await?;
            let (mut send1, mut recv1) = conn1.open_bi().await?;
            send1.write_all(&token).await?;
            let _ = read_frame::<ServerMessage>(&mut recv1).await?;
            let _ = read_frame::<ServerMessage>(&mut recv1).await?;
            write_frame(
                &mut send1,
                &RemoteGuestEvent::Hello {
                    name: "Brayan".into(),
                    avatar: None,
                    client_id: Some("device-brayan-01".into()),
                },
            )
            .await?;
            let _ = read_frame::<ServerMessage>(&mut recv1).await?;
            assert_eq!(host.guest_count(), 1);

            // Second connection from the same device before the first one closes
            let guest2 = Endpoint::builder(presets::Minimal)
                .relay_mode(iroh::RelayMode::Disabled)
                .bind()
                .await?;
            let conn2 = guest2.connect(addr, ALPN).await?;
            let (mut send2, mut recv2) = conn2.open_bi().await?;
            send2.write_all(&token).await?;
            let _ = read_frame::<ServerMessage>(&mut recv2).await?;
            let _ = read_frame::<ServerMessage>(&mut recv2).await?;
            write_frame(
                &mut send2,
                &RemoteGuestEvent::Hello {
                    name: "Brayan".into(),
                    avatar: None,
                    client_id: Some("device-brayan-01".into()),
                },
            )
            .await?;
            let roster_msg = read_frame::<ServerMessage>(&mut recv2).await?;
            assert!(matches!(
                roster_msg,
                ServerMessage::Roster { ref participants, .. }
                    if participants.len() == 2
                        && participants.iter().filter(|p| p.name == "Brayan").count() == 1
            ));
            assert_eq!(host.guest_count(), 1);

            drop(host);
            guest1.close().await;
            guest2.close().await;
            Ok::<_, anyhow::Error>(())
        })
        .await?
    }

    #[test]
    fn normalize_room_code_accepts_gyro_and_legacy_deep_links() {
        let endpoint_id = iroh::SecretKey::from_bytes(&[7u8; 32]).public();
        let addr = EndpointAddr::new(endpoint_id);
        let code = encode_ticket(addr, &[3u8; 16]);
        assert_eq!(normalize_room_code(&format!("gyro://spin/GYRO-{code}")).unwrap(), code);
        assert_eq!(normalize_room_code(&format!("GYRO://SPIN/GYRO-{code}")).unwrap(), code);
        assert_eq!(normalize_room_code(&format!("gyrotube://spin/GYRO-{code}")).unwrap(), code);
    }
}
