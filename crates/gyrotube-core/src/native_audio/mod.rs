mod deck;
pub mod dsp;
mod progressive_reader;

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use serde::Serialize;

use crate::audio_streamer::NativeStreamSource;
use deck::Deck;
pub use dsp::NativeEqConfig;

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum NativeAudioEvent {
    Tick {
        position_secs: f64,
        duration_secs: f64,
    },
    PlayState {
        playing: bool,
    },
    Ended,
    CrossfadeTrigger,
    Error {
        message: String,
    },
}

const PLAY_FADE_IN_SECS: f32 = 0.16;
const PAUSE_FADE_OUT_SECS: f32 = 0.18;

#[cfg(target_os = "windows")]
mod win_prio {
    use std::ffi::c_void;

    type AvSetMmThreadCharacteristicsWFn =
        unsafe extern "system" fn(*const u16, *mut u32) -> *mut c_void;
    type AvRevertMmThreadCharacteristicsFn = unsafe extern "system" fn(*mut c_void) -> i32;

    const THREAD_PRIORITY_ABOVE_NORMAL: i32 = 1;
    const THREAD_PRIORITY_TIME_CRITICAL: i32 = 15;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThread() -> *mut c_void;
        fn SetThreadPriority(thread: *mut c_void, priority: i32) -> i32;
        fn LoadLibraryA(lp_lib_file_name: *const u8) -> *mut c_void;
        fn GetProcAddress(h_module: *mut c_void, lp_proc_name: *const u8) -> *mut c_void;
    }

    pub(super) struct WindowsAudioPriorityGuard {
        avrt_handle: *mut c_void,
        revert_fn: Option<AvRevertMmThreadCharacteristicsFn>,
    }

    unsafe impl Send for WindowsAudioPriorityGuard {}

    impl Drop for WindowsAudioPriorityGuard {
        fn drop(&mut self) {
            if !self.avrt_handle.is_null()
                && let Some(revert) = self.revert_fn
            {
                unsafe {
                    let _ = revert(self.avrt_handle);
                }
            }
        }
    }

    pub(super) fn promote_audio_callback_thread() -> WindowsAudioPriorityGuard {
        let mut avrt_handle = std::ptr::null_mut();
        let mut revert_fn: Option<AvRevertMmThreadCharacteristicsFn> = None;
        unsafe {
            let avrt = LoadLibraryA(c"avrt.dll".as_ptr().cast::<u8>());
            if !avrt.is_null() {
                let set_sym = GetProcAddress(avrt, c"AvSetMmThreadCharacteristicsW".as_ptr().cast::<u8>());
                let rev_sym = GetProcAddress(avrt, c"AvRevertMmThreadCharacteristics".as_ptr().cast::<u8>());
                if !set_sym.is_null() && !rev_sym.is_null() {
                    let set_fn: AvSetMmThreadCharacteristicsWFn = std::mem::transmute(set_sym);
                    let rev_fn: AvRevertMmThreadCharacteristicsFn = std::mem::transmute(rev_sym);
                    let task_name: [u16; 10] = [
                        b'P' as u16,
                        b'r' as u16,
                        b'o' as u16,
                        b' ' as u16,
                        b'A' as u16,
                        b'u' as u16,
                        b'd' as u16,
                        b'i' as u16,
                        b'o' as u16,
                        0,
                    ];
                    let mut task_index = 0u32;
                    let handle = set_fn(task_name.as_ptr(), &mut task_index);
                    if !handle.is_null() {
                        avrt_handle = handle;
                        revert_fn = Some(rev_fn);
                    }
                }
            }
            let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL);
        }
        WindowsAudioPriorityGuard {
            avrt_handle,
            revert_fn,
        }
    }

    pub(super) fn promote_decoder_thread_priority() {
        unsafe {
            let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL);
        }
    }
}

#[cfg(target_os = "windows")]
pub(crate) fn promote_decoder_thread_priority() {
    win_prio::promote_decoder_thread_priority();
}

struct CrossfadeState {
    ready: bool,
    requested_secs: f64,
    frames_elapsed: u64,
    total_frames: u64,
    fast_ramp_active: bool,
}

enum RenderCmd {
    Load {
        deck: Arc<Deck>,
        use_crossfade: bool,
        start_paused: bool,
        crossfade_secs: f64,
    },
    Play,
    Pause,
    Stop,
    SetVolume(f32),
    SetCrossfadeSecs(f64),
    SetEq(NativeEqConfig),
}

struct AudioRenderState {
    active_deck: Option<Arc<Deck>>,
    outgoing_deck: Option<Arc<Deck>>,
    crossfade: Option<CrossfadeState>,
    crossfade_secs: f64,
    target_volume: f32,
    current_volume: f32,
    play_fade_gain: f32,
    play_fade_target: f32,
    pausing: bool,
    dsp: dsp::DspChain,
    eq_config: NativeEqConfig,
    output_rate: u32,
    cmd_rx: std::sync::mpsc::Receiver<RenderCmd>,
    retire_tx: std::sync::mpsc::Sender<Arc<Deck>>,
    pausing_flag: Arc<AtomicBool>,
}

impl AudioRenderState {
    fn retire(&self, deck: Arc<Deck>) {
        deck.stop();
        let _ = self.retire_tx.send(deck);
    }

    fn drain_cmds(&mut self) {
        while let Ok(cmd) = self.cmd_rx.try_recv() {
            self.apply_cmd(cmd);
        }
    }

    fn apply_cmd(&mut self, cmd: RenderCmd) {
        match cmd {
            RenderCmd::Load {
                deck,
                use_crossfade,
                start_paused,
                crossfade_secs,
            } => {
                if let Some(old_out) = self.outgoing_deck.take() {
                    self.retire(old_out);
                }
                self.crossfade_secs = crossfade_secs;
                let outgoing_playable = self
                    .active_deck
                    .as_ref()
                    .is_some_and(|d| d.is_playing() && !d.is_finished());
                if use_crossfade && crossfade_secs > 0.2 && !start_paused && outgoing_playable {
                    self.outgoing_deck = self.active_deck.take();
                    self.crossfade = Some(CrossfadeState {
                        ready: false,
                        requested_secs: crossfade_secs,
                        frames_elapsed: 0,
                        total_frames: 0,
                        fast_ramp_active: false,
                    });
                    self.play_fade_gain = 1.0;
                    self.play_fade_target = 1.0;
                } else {
                    if let Some(old_active) = self.active_deck.take() {
                        self.retire(old_active);
                    }
                    self.crossfade = None;
                    self.play_fade_gain = 0.0;
                    self.play_fade_target = if start_paused { 0.0 } else { 1.0 };
                }
                self.active_deck = Some(deck);
                self.pausing = false;
                self.pausing_flag.store(false, Ordering::Relaxed);
            }
            RenderCmd::Play => {
                if let Some(ref deck) = self.active_deck {
                    if !deck.is_playing() && !self.pausing {
                        self.play_fade_gain = 0.0;
                    }
                    self.pausing = false;
                    self.pausing_flag.store(false, Ordering::Relaxed);
                    self.play_fade_target = 1.0;
                    deck.set_playing(true);
                    if self.crossfade.is_some()
                        && let Some(ref out_deck) = self.outgoing_deck
                    {
                        out_deck.set_playing(true);
                    }
                }
            }
            RenderCmd::Pause => {
                if let Some(ref deck) = self.active_deck {
                    if deck.is_playing() && !self.pausing {
                        self.pausing = true;
                        self.pausing_flag.store(true, Ordering::Relaxed);
                        self.play_fade_target = 0.0;
                    } else if !deck.is_playing() {
                        self.pausing = false;
                        self.pausing_flag.store(false, Ordering::Relaxed);
                        self.play_fade_gain = 0.0;
                        self.play_fade_target = 0.0;
                    }
                }
            }
            RenderCmd::Stop => {
                if let Some(d) = self.active_deck.take() {
                    self.retire(d);
                }
                if let Some(d) = self.outgoing_deck.take() {
                    self.retire(d);
                }
                self.crossfade = None;
                self.pausing = false;
                self.pausing_flag.store(false, Ordering::Relaxed);
                self.play_fade_gain = 0.0;
                self.play_fade_target = 0.0;
            }
            RenderCmd::SetVolume(vol) => {
                self.target_volume = vol.clamp(0.0, 1.0);
            }
            RenderCmd::SetCrossfadeSecs(secs) => {
                self.crossfade_secs = secs.clamp(0.0, 10.0);
            }
            RenderCmd::SetEq(cfg) => {
                self.eq_config = cfg;
                self.dsp.update_config(cfg);
            }
        }
    }

    fn render_frames(
        &mut self,
        data: &mut [f32],
        channels: usize,
        active_buf: &mut Vec<f32>,
        outgoing_buf: &mut Vec<f32>,
    ) {
        data.fill(0.0);
        let ch = channels.max(1);
        let frames = data.len() / ch;
        if frames == 0 {
            return;
        }
        let needed = frames * 2;
        if active_buf.len() < needed {
            active_buf.resize(needed, 0.0);
        }
        if outgoing_buf.len() < needed {
            outgoing_buf.resize(needed, 0.0);
        }

        let normalize_on = self.dsp.is_normalize_enabled();
        let active_rg = if normalize_on {
            self.active_deck
                .as_ref()
                .and_then(|d| d.loudness_db())
                .map(dsp::replaygain_linear)
        } else {
            None
        };
        let active_has_rg = active_rg.is_some();
        let active_rg_val = active_rg.unwrap_or(1.0);
        let out_rg_val = if normalize_on {
            self.outgoing_deck
                .as_ref()
                .and_then(|d| d.loudness_db())
                .map(dsp::replaygain_linear)
                .unwrap_or(1.0)
        } else {
            1.0
        };

        let sample_rate = self.output_rate.max(1);
        let min_ready_samples = ((sample_rate as usize / 50).max(256)) * 2;
        let active_playing = self.active_deck.as_ref().is_some_and(|d| d.is_playing());

        let mut finish_crossfade = false;

        if let Some(ref mut cf) = self.crossfade {
            if !cf.ready {
                let active_ready = self.active_deck.as_ref().is_some_and(|d| {
                    d.buffered_samples() >= min_ready_samples || d.is_finished()
                });
                let outgoing_urgent = self.outgoing_deck.as_ref().is_some_and(|d| {
                    d.is_finished() || d.remaining_secs().is_some_and(|rem| rem <= 0.15)
                });
                if active_ready || outgoing_urgent {
                    let eff_secs = match self
                        .outgoing_deck
                        .as_ref()
                        .and_then(|d| d.remaining_secs())
                    {
                        Some(rem) if rem > 0.0 => cf.requested_secs.min(rem).clamp(0.25, 10.0),
                        _ => cf.requested_secs.clamp(0.25, 10.0),
                    };
                    cf.ready = true;
                    cf.total_frames = (eff_secs * sample_rate as f64).round().max(1.0) as u64;
                }
            }

            if !cf.ready {
                let out_frames = self
                    .outgoing_deck
                    .as_ref()
                    .map(|d| d.pull_stereo_raw(&mut outgoing_buf[..needed]))
                    .unwrap_or(0);
                outgoing_buf[out_frames * 2..needed].fill(0.0);
                for f in 0..frames {
                    active_buf[f * 2] = outgoing_buf[f * 2] * out_rg_val;
                    active_buf[f * 2 + 1] = outgoing_buf[f * 2 + 1] * out_rg_val;
                }
            } else {
                let act_frames = self
                    .active_deck
                    .as_ref()
                    .map(|d| d.pull_stereo_raw(&mut active_buf[..needed]))
                    .unwrap_or(0);
                active_buf[act_frames * 2..needed].fill(0.0);

                let out_frames = if cf.fast_ramp_active {
                    0
                } else {
                    self.outgoing_deck
                        .as_ref()
                        .map(|d| d.pull_stereo_raw(&mut outgoing_buf[..needed]))
                        .unwrap_or(0)
                };
                outgoing_buf[out_frames * 2..needed].fill(0.0);

                if !cf.fast_ramp_active
                    && out_frames == 0
                    && self
                        .outgoing_deck
                        .as_ref()
                        .is_none_or(|d| d.is_finished())
                {
                    cf.fast_ramp_active = true;
                    let fast_frames = (0.15 * sample_rate as f64).round().max(1.0) as u64;
                    let p = (cf.frames_elapsed as f64 / cf.total_frames.max(1) as f64)
                        .clamp(0.0, 1.0);
                    if p >= 0.999 {
                        cf.frames_elapsed = cf.total_frames;
                    } else if cf.total_frames.saturating_sub(cf.frames_elapsed) > fast_frames {
                        let new_elapsed = ((p / (1.0 - p)) * fast_frames as f64).round() as u64;
                        cf.frames_elapsed = new_elapsed;
                        cf.total_frames = new_elapsed.saturating_add(fast_frames);
                    }
                }

                let total = cf.total_frames.max(1);
                for f in 0..frames {
                    let p = (cf.frames_elapsed as f32 / total as f32).clamp(0.0, 1.0);
                    let in_g = (p * std::f32::consts::FRAC_PI_2).sin();
                    let out_g = if cf.fast_ramp_active {
                        0.0
                    } else {
                        (p * std::f32::consts::FRAC_PI_2).cos()
                    };
                    let l = active_buf[f * 2] * active_rg_val * in_g
                        + outgoing_buf[f * 2] * out_rg_val * out_g;
                    let r = active_buf[f * 2 + 1] * active_rg_val * in_g
                        + outgoing_buf[f * 2 + 1] * out_rg_val * out_g;
                    active_buf[f * 2] = l;
                    active_buf[f * 2 + 1] = r;
                    if active_playing && cf.frames_elapsed < total {
                        cf.frames_elapsed += 1;
                    }
                }

                if cf.frames_elapsed >= total {
                    finish_crossfade = true;
                }
            }
        } else {
            let act_frames = self
                .active_deck
                .as_ref()
                .map(|d| d.pull_stereo_raw(&mut active_buf[..needed]))
                .unwrap_or(0);
            active_buf[act_frames * 2..needed].fill(0.0);
            if (active_rg_val - 1.0).abs() > 1e-6 {
                for s in &mut active_buf[..act_frames * 2] {
                    *s *= active_rg_val;
                }
            }
        }

        if finish_crossfade {
            if let Some(old) = self.outgoing_deck.take() {
                self.retire(old);
            }
            self.crossfade = None;
        }

        let target_vol = self.target_volume;
        let ramp_step = 1.0 / (sample_rate as f32 * 0.03).max(1.0);
        let fade_target = self.play_fade_target;
        let fade_in_step = 1.0 / (sample_rate as f32 * PLAY_FADE_IN_SECS).max(1.0);
        let fade_out_step = 1.0 / (sample_rate as f32 * PAUSE_FADE_OUT_SECS).max(1.0);

        for f in 0..frames {
            let diff = target_vol - self.current_volume;
            if diff.abs() <= ramp_step {
                self.current_volume = target_vol;
            } else {
                self.current_volume += diff.signum() * ramp_step;
            }

            let fade_diff = fade_target - self.play_fade_gain;
            let fade_step = if fade_diff >= 0.0 {
                fade_in_step
            } else {
                fade_out_step
            };
            if fade_diff.abs() <= fade_step {
                self.play_fade_gain = fade_target;
            } else {
                self.play_fade_gain += fade_diff.signum() * fade_step;
            }
            let fade_mul =
                (self.play_fade_gain.clamp(0.0, 1.0) * std::f32::consts::FRAC_PI_2).sin();

            let vol = self.current_volume * fade_mul;
            let (l, r) = self.dsp.process_stereo_with_replaygain(
                active_buf[f * 2] * vol,
                active_buf[f * 2 + 1] * vol,
                active_has_rg,
            );

            if ch == 1 {
                data[f] = (l + r) * 0.5;
            } else {
                let base = f * ch;
                data[base] = l;
                data[base + 1] = r;
            }
        }

        if self.pausing && self.play_fade_gain <= 0.0001 {
            self.pausing = false;
            self.pausing_flag.store(false, Ordering::Relaxed);
            self.play_fade_gain = 0.0;
            if let Some(ref deck) = self.active_deck {
                deck.set_playing(false);
            }
            if let Some(ref deck) = self.outgoing_deck {
                deck.set_playing(false);
            }
        }
    }
}

struct TickerState {
    active_deck: Option<Arc<Deck>>,
    crossfade_secs: f64,
    crossfade_fired: bool,
    last_playing_emitted: bool,
    ended_emitted: bool,
}

enum OutputCmd {
    EnsureStarted(std::sync::mpsc::Sender<()>),
    Reopen,
}

pub struct NativeAudioEngine {
    ticker: Arc<Mutex<TickerState>>,
    cmd_tx: Mutex<std::sync::mpsc::Sender<RenderCmd>>,
    output_tx: Mutex<std::sync::mpsc::Sender<OutputCmd>>,
    event_tx: async_channel::Sender<NativeAudioEvent>,
    output_rate: Arc<AtomicU32>,
    pausing_flag: Arc<AtomicBool>,
}

impl NativeAudioEngine {
    pub fn start() -> (Self, async_channel::Receiver<NativeAudioEvent>) {
        let (event_tx, event_rx) = async_channel::unbounded();
        let (output_tx, output_rx) = std::sync::mpsc::channel::<OutputCmd>();
        let (cmd_tx, cmd_rx) = std::sync::mpsc::channel::<RenderCmd>();
        let (retire_tx, retire_rx) = std::sync::mpsc::channel::<Arc<Deck>>();
        let (rate_tx, rate_rx) = std::sync::mpsc::channel::<u32>();

        let output_rate = Arc::new(AtomicU32::new(48000));
        let pausing_flag = Arc::new(AtomicBool::new(false));

        let render_state = Arc::new(Mutex::new(AudioRenderState {
            active_deck: None,
            outgoing_deck: None,
            crossfade: None,
            crossfade_secs: 0.0,
            target_volume: 1.0,
            current_volume: 1.0,
            play_fade_gain: 1.0,
            play_fade_target: 1.0,
            pausing: false,
            dsp: dsp::DspChain::new(48000.0),
            eq_config: NativeEqConfig::default(),
            output_rate: 48000,
            cmd_rx,
            retire_tx,
            pausing_flag: pausing_flag.clone(),
        }));

        let ticker = Arc::new(Mutex::new(TickerState {
            active_deck: None,
            crossfade_secs: 0.0,
            crossfade_fired: false,
            last_playing_emitted: false,
            ended_emitted: false,
        }));

        let render_for_out = render_state.clone();
        let event_for_out = event_tx.clone();
        let rate_for_out = output_rate.clone();
        let output_tx_for_reopen = output_tx.clone();
        let reopen_pending = Arc::new(AtomicBool::new(false));

        let _ = std::thread::Builder::new()
            .name("gyro-cpal-owner".into())
            .spawn(move || {
                let mut active_stream: Option<cpal::Stream> = None;
                let default_rate = probe_default_sample_rate().unwrap_or(48000);
                rate_for_out.store(default_rate, Ordering::Relaxed);
                if let Ok(mut r) = render_for_out.lock() {
                    r.output_rate = default_rate;
                    let cfg = r.dsp.config();
                    r.dsp = dsp::DspChain::new(default_rate as f32);
                    r.dsp.update_config(cfg);
                }
                let _ = rate_tx.send(default_rate);

                while let Ok(cmd) = output_rx.recv() {
                    match cmd {
                        OutputCmd::EnsureStarted(done_tx) => {
                            if active_stream.is_none() {
                                match open_cpal_stream(
                                    render_for_out.clone(),
                                    reopen_pending.clone(),
                                    output_tx_for_reopen.clone(),
                                ) {
                                    Ok((stream, actual_rate)) => {
                                        rate_for_out.store(actual_rate, Ordering::Relaxed);
                                        if let Ok(mut r) = render_for_out.lock()
                                            && r.output_rate != actual_rate
                                        {
                                            r.output_rate = actual_rate;
                                            let cfg = r.eq_config;
                                            r.dsp = dsp::DspChain::new(actual_rate as f32);
                                            r.dsp.update_config(cfg);
                                        }
                                        let _ = stream.play();
                                        active_stream = Some(stream);
                                    }
                                    Err(err) => {
                                        let _ = event_for_out
                                            .try_send(NativeAudioEvent::Error { message: err });
                                    }
                                }
                            }
                            let _ = done_tx.send(());
                        }
                        OutputCmd::Reopen => {
                            drop(active_stream.take());
                            std::thread::sleep(Duration::from_millis(200));
                            reopen_pending.store(false, Ordering::Release);
                            match open_cpal_stream(
                                render_for_out.clone(),
                                reopen_pending.clone(),
                                output_tx_for_reopen.clone(),
                            ) {
                                Ok((stream, actual_rate)) => {
                                    rate_for_out.store(actual_rate, Ordering::Relaxed);
                                    if let Ok(mut r) = render_for_out.lock()
                                        && r.output_rate != actual_rate
                                    {
                                        r.output_rate = actual_rate;
                                        let cfg = r.eq_config;
                                        r.dsp = dsp::DspChain::new(actual_rate as f32);
                                        r.dsp.update_config(cfg);
                                    }
                                    let _ = stream.play();
                                    active_stream = Some(stream);
                                }
                                Err(err) => {
                                    let _ = event_for_out
                                        .try_send(NativeAudioEvent::Error { message: err });
                                }
                            }
                        }
                    }
                }
            });

        let _ = rate_rx.recv_timeout(Duration::from_secs(2));

        let ticker_for_loop = ticker.clone();
        let event_for_tick = event_tx.clone();
        let pausing_for_tick = pausing_flag.clone();
        let _ = std::thread::Builder::new()
            .name("gyro-audio-ticker".into())
            .spawn(move || {
                loop {
                    std::thread::sleep(Duration::from_millis(100));
                    for retired in retire_rx.try_iter() {
                        drop(retired);
                    }

                    let (deck, crossfade_secs, crossfade_fired, last_playing_emitted, ended_emitted) = {
                        let Ok(t) = ticker_for_loop.lock() else {
                            continue;
                        };
                        let Some(deck) = t.active_deck.clone() else {
                            continue;
                        };
                        (
                            deck,
                            t.crossfade_secs,
                            t.crossfade_fired,
                            t.last_playing_emitted,
                            t.ended_emitted,
                        )
                    };

                    if let Some(err) = deck.take_error() {
                        let _ = event_for_tick.try_send(NativeAudioEvent::Error { message: err });
                    }

                    let pausing = pausing_for_tick.load(Ordering::Relaxed);
                    let playing = deck.is_playing() && !pausing;
                    let pos = deck.position_secs();
                    let dur = deck.duration_secs();
                    let finished = deck.is_finished();

                    let mut emit_play_state: Option<bool> = None;
                    let mut emit_crossfade = false;
                    let mut emit_ended = false;

                    if playing != last_playing_emitted {
                        emit_play_state = Some(playing);
                    }
                    let trigger_window = (crossfade_secs + 0.6).min((dur - 1.5).max(crossfade_secs));
                    if crossfade_secs > 0.0
                        && !crossfade_fired
                        && playing
                        && dur > crossfade_secs + 2.0
                        && dur - pos <= trigger_window
                    {
                        emit_crossfade = true;
                    }
                    if finished && !ended_emitted {
                        emit_ended = true;
                        emit_play_state = Some(false);
                    }

                    if (emit_play_state.is_some() || emit_crossfade || emit_ended)
                        && let Ok(mut t) = ticker_for_loop.lock()
                    {
                        if t.active_deck
                            .as_ref()
                            .is_some_and(|d| Arc::ptr_eq(d, &deck))
                        {
                            if let Some(p) = emit_play_state {
                                t.last_playing_emitted = p;
                            }
                            if emit_crossfade {
                                t.crossfade_fired = true;
                            }
                            if emit_ended {
                                t.ended_emitted = true;
                                t.last_playing_emitted = false;
                            }
                        } else {
                            continue;
                        }
                    }

                    if emit_ended {
                        deck.set_playing(false);
                    }
                    if let Some(p) = emit_play_state {
                        let _ = event_for_tick.try_send(NativeAudioEvent::PlayState { playing: p });
                    }
                    if playing && !emit_ended {
                        let _ = event_for_tick.try_send(NativeAudioEvent::Tick {
                            position_secs: pos,
                            duration_secs: dur,
                        });
                    }
                    if emit_crossfade {
                        let _ = event_for_tick.try_send(NativeAudioEvent::CrossfadeTrigger);
                    }
                    if emit_ended {
                        let _ = event_for_tick.try_send(NativeAudioEvent::Ended);
                    }
                }
            });

        (
            Self {
                ticker,
                cmd_tx: Mutex::new(cmd_tx),
                output_tx: Mutex::new(output_tx),
                event_tx,
                output_rate,
                pausing_flag,
            },
            event_rx,
        )
    }

    fn send_cmd(&self, cmd: RenderCmd) {
        if let Ok(tx) = self.cmd_tx.lock() {
            let _ = tx.send(cmd);
        }
    }

    fn ensure_output_started(&self, wait: bool) {
        let (done_tx, done_rx) = std::sync::mpsc::channel();
        if let Ok(tx) = self.output_tx.lock() {
            let _ = tx.send(OutputCmd::EnsureStarted(done_tx));
        }
        if wait {
            let _ = done_rx.recv_timeout(Duration::from_secs(2));
        }
    }

    pub fn load(
        &self,
        source: NativeStreamSource,
        start_secs: f64,
        use_crossfade: bool,
        start_paused: bool,
        duration_hint_secs: Option<f64>,
    ) -> Result<(), String> {
        self.ensure_output_started(true);

        let new_deck = Arc::new(Deck::spawn(
            source,
            self.output_rate.clone(),
            start_secs,
            start_paused,
            duration_hint_secs,
        )?);

        let crossfade_secs = {
            let mut t = self
                .ticker
                .lock()
                .map_err(|_| "Audio ticker lock poisoned".to_string())?;
            t.active_deck = Some(new_deck.clone());
            t.crossfade_fired = false;
            t.ended_emitted = false;
            t.last_playing_emitted = !start_paused;
            t.crossfade_secs
        };

        self.pausing_flag.store(false, Ordering::Relaxed);
        self.send_cmd(RenderCmd::Load {
            deck: new_deck,
            use_crossfade,
            start_paused,
            crossfade_secs,
        });
        let _ = self.event_tx.try_send(NativeAudioEvent::PlayState {
            playing: !start_paused,
        });
        Ok(())
    }

    pub fn play(&self) {
        self.ensure_output_started(false);
        let has_deck = if let Ok(mut t) = self.ticker.lock()
            && let Some(deck) = t.active_deck.clone()
        {
            deck.set_playing(true);
            t.ended_emitted = false;
            t.last_playing_emitted = true;
            true
        } else {
            false
        };
        if has_deck {
            self.pausing_flag.store(false, Ordering::Relaxed);
            self.send_cmd(RenderCmd::Play);
            let _ = self
                .event_tx
                .try_send(NativeAudioEvent::PlayState { playing: true });
        }
    }

    pub fn pause(&self) {
        let was_playing = if let Ok(mut t) = self.ticker.lock()
            && let Some(deck) = t.active_deck.clone()
        {
            let playing = deck.is_playing();
            t.last_playing_emitted = false;
            Some(playing)
        } else {
            None
        };
        if let Some(playing) = was_playing {
            if playing {
                self.pausing_flag.store(true, Ordering::Relaxed);
            }
            self.send_cmd(RenderCmd::Pause);
            let _ = self
                .event_tx
                .try_send(NativeAudioEvent::PlayState { playing: false });
        }
    }

    pub fn stop(&self) {
        if let Ok(mut t) = self.ticker.lock() {
            t.active_deck = None;
            t.crossfade_fired = false;
            t.last_playing_emitted = false;
            t.ended_emitted = false;
        }
        self.pausing_flag.store(false, Ordering::Relaxed);
        self.send_cmd(RenderCmd::Stop);
    }

    pub fn seek(&self, secs: f64) {
        if let Ok(mut t) = self.ticker.lock()
            && let Some(deck) = t.active_deck.clone()
        {
            deck.seek(secs);
            t.ended_emitted = false;
            t.crossfade_fired = false;
            let dur = deck.duration_secs();
            let _ = self.event_tx.try_send(NativeAudioEvent::Tick {
                position_secs: secs.max(0.0),
                duration_secs: dur,
            });
        }
    }

    pub fn set_volume(&self, volume: f32) {
        self.send_cmd(RenderCmd::SetVolume(volume.clamp(0.0, 1.0)));
    }

    pub fn set_crossfade_secs(&self, secs: f64) {
        let clamped = secs.clamp(0.0, 10.0);
        if let Ok(mut t) = self.ticker.lock() {
            t.crossfade_secs = clamped;
            if clamped > 0.0 {
                t.crossfade_fired = false;
            }
        }
        self.send_cmd(RenderCmd::SetCrossfadeSecs(clamped));
    }

    pub fn set_eq(&self, config: NativeEqConfig) {
        self.send_cmd(RenderCmd::SetEq(config));
    }
}

fn choose_buffer_size(
    supported: cpal::SupportedBufferSize,
    sample_rate: u32,
    is_windows: bool,
) -> cpal::BufferSize {
    if is_windows {
        let target = (sample_rate / 10).clamp(2048, 8192);
        return cpal::BufferSize::Fixed(target);
    }
    match supported {
        cpal::SupportedBufferSize::Range { min, max } => {
            let target = (sample_rate / 24).clamp(1024, 4096);
            cpal::BufferSize::Fixed(target.clamp(min, max))
        }
        cpal::SupportedBufferSize::Unknown => cpal::BufferSize::Default,
    }
}

fn probe_default_sample_rate() -> Option<u32> {
    let host = cpal::default_host();
    let device = host.default_output_device()?;
    let cfg = device.default_output_config().ok()?;
    Some(cfg.sample_rate())
}

fn spawn_cpal_stream(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    channels: usize,
    render_state: Arc<Mutex<AudioRenderState>>,
    reopen_pending: Arc<AtomicBool>,
    output_tx: std::sync::mpsc::Sender<OutputCmd>,
) -> Result<cpal::Stream, cpal::Error> {
    let mut active_buf: Vec<f32> = vec![0.0_f32; 16384 * 2];
    let mut outgoing_buf: Vec<f32> = vec![0.0_f32; 16384 * 2];
    #[cfg(target_os = "windows")]
    let mut prio_guard: Option<win_prio::WindowsAudioPriorityGuard> = None;

    let err_fn = move |err: cpal::Error| {
        eprintln!("[gyro-native-audio] cpal stream error: {err}");
        if !reopen_pending.swap(true, Ordering::AcqRel) {
            let _ = output_tx.send(OutputCmd::Reopen);
        }
    };

    device.build_output_stream(
        config,
        move |data: &mut [f32], _| {
            #[cfg(target_os = "windows")]
            if prio_guard.is_none() {
                prio_guard = Some(win_prio::promote_audio_callback_thread());
            }
            if let Ok(mut state) = render_state.lock() {
                state.drain_cmds();
                state.render_frames(data, channels, &mut active_buf, &mut outgoing_buf);
            } else {
                data.fill(0.0);
            }
        },
        err_fn,
        None,
    )
}

fn open_cpal_stream(
    render_state: Arc<Mutex<AudioRenderState>>,
    reopen_pending: Arc<AtomicBool>,
    output_tx: std::sync::mpsc::Sender<OutputCmd>,
) -> Result<(cpal::Stream, u32), String> {
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .ok_or_else(|| "No se encontró dispositivo de salida de audio".to_string())?;
    let supported = device
        .default_output_config()
        .map_err(|e| format!("No se pudo leer la configuración de audio: {e}"))?;
    let channels = supported.channels() as usize;
    let sample_rate = supported.sample_rate();
    let preferred_buf = choose_buffer_size(
        *supported.buffer_size(),
        sample_rate,
        cfg!(target_os = "windows"),
    );
    let mut config: cpal::StreamConfig = supported.into();
    config.buffer_size = preferred_buf;

    let stream = match spawn_cpal_stream(
        &device,
        config,
        channels,
        render_state.clone(),
        reopen_pending.clone(),
        output_tx.clone(),
    ) {
        Ok(s) => s,
        Err(first_err) => {
            if matches!(preferred_buf, cpal::BufferSize::Default) {
                return Err(format!(
                    "No se pudo abrir el stream de salida de audio: {first_err}"
                ));
            }
            config.buffer_size = cpal::BufferSize::Default;
            spawn_cpal_stream(&device, config, channels, render_state, reopen_pending, output_tx)
                .map_err(|e| format!("No se pudo abrir el stream de salida de audio: {e}"))?
        }
    };

    Ok((stream, sample_rate))
}

#[cfg(test)]
mod tests {
    use std::f32::consts::PI;
    use std::sync::atomic::{AtomicBool, AtomicU32};
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use cpal::{BufferSize, SupportedBufferSize};
    use symphonia::core::checksum::{Crc8Ccitt, Crc16Ansi};
    use symphonia::core::io::Monitor;

    use super::{AudioRenderState, NativeEqConfig, RenderCmd, choose_buffer_size, dsp};
    use crate::audio_streamer::NativeStreamSource;
    use crate::native_audio::deck::Deck;

    fn encode_utf8_u32(v: u32, out: &mut Vec<u8>) {
        if v < 0x80 {
            out.push(v as u8);
        } else if v < 0x800 {
            out.push(0xC0 | ((v >> 6) as u8));
            out.push(0x80 | ((v & 0x3F) as u8));
        } else {
            out.push(0xE0 | ((v >> 12) as u8));
            out.push(0x80 | (((v >> 6) & 0x3F) as u8));
            out.push(0x80 | ((v & 0x3F) as u8));
        }
    }

    fn write_test_flac(path: &std::path::Path, sample_rate: u32, secs: f32, freq_hz: f32) {
        assert_eq!(sample_rate, 48_000);
        let block_size = 1024usize;
        let num_blocks = ((sample_rate as f32 * secs) / block_size as f32)
            .ceil()
            .max(1.0) as usize;
        let total_frames = (num_blocks * block_size) as u64;

        let mut bytes = Vec::with_capacity(42 + num_blocks * (10 + block_size * 4));
        bytes.extend_from_slice(b"fLaC");
        bytes.push(0x80);
        bytes.extend_from_slice(&[0x00, 0x00, 0x22]);
        bytes.extend_from_slice(&(block_size as u16).to_be_bytes());
        bytes.extend_from_slice(&(block_size as u16).to_be_bytes());
        bytes.extend_from_slice(&[0u8; 6]);
        let packed =
            ((sample_rate as u64) << 44) | (1u64 << 41) | (15u64 << 36) | (total_frames & 0xF_FFFF_FFFF);
        bytes.extend_from_slice(&packed.to_be_bytes());
        bytes.extend_from_slice(&[0u8; 16]);

        let mut sample_idx = 0usize;
        for blk in 0..num_blocks {
            let frame_start = bytes.len();
            bytes.push(0xFF);
            bytes.push(0xF8);
            bytes.push(0xAA);
            bytes.push(0x18);
            encode_utf8_u32(blk as u32, &mut bytes);

            let mut crc8 = Crc8Ccitt::new(0);
            crc8.process_buf_bytes(&bytes[frame_start..]);
            bytes.push(crc8.crc());

            let mut ch_samples = Vec::with_capacity(block_size);
            for _ in 0..block_size {
                let s = (0.5
                    * (2.0 * PI * freq_hz * sample_idx as f32 / sample_rate as f32).sin()
                    * 32767.0) as i16;
                ch_samples.push(s);
                sample_idx += 1;
            }

            let mut ch_bytes = Vec::with_capacity(1 + block_size * 2);
            ch_bytes.push(0x02);
            for &s in &ch_samples {
                ch_bytes.extend_from_slice(&s.to_be_bytes());
            }
            bytes.extend_from_slice(&ch_bytes);
            bytes.extend_from_slice(&ch_bytes);

            let mut crc16 = Crc16Ansi::new(0);
            crc16.process_buf_bytes(&bytes[frame_start..]);
            bytes.extend_from_slice(&crc16.crc().to_be_bytes());
        }

        std::fs::write(path, bytes).unwrap();
    }

    fn wait_for_deck_samples(deck: &Deck, min_samples: usize) {
        let deadline = Instant::now() + Duration::from_secs(3);
        while deck.buffered_samples() < min_samples && !deck.is_finished() && Instant::now() < deadline
        {
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    fn make_render_state(
        rate: u32,
    ) -> (
        AudioRenderState,
        std::sync::mpsc::Sender<RenderCmd>,
        std::sync::mpsc::Receiver<Arc<Deck>>,
    ) {
        let (cmd_tx, cmd_rx) = std::sync::mpsc::channel();
        let (retire_tx, retire_rx) = std::sync::mpsc::channel();
        let state = AudioRenderState {
            active_deck: None,
            outgoing_deck: None,
            crossfade: None,
            crossfade_secs: 0.0,
            target_volume: 1.0,
            current_volume: 1.0,
            play_fade_gain: 1.0,
            play_fade_target: 1.0,
            pausing: false,
            dsp: dsp::DspChain::new(rate as f32),
            eq_config: NativeEqConfig::default(),
            output_rate: rate,
            cmd_rx,
            retire_tx,
            pausing_flag: Arc::new(AtomicBool::new(false)),
        };
        (state, cmd_tx, retire_rx)
    }

    #[test]
    fn windows_buffer_size_uses_100ms_cushion_even_when_wasapi_reports_single_period() {
        let chosen = choose_buffer_size(
            SupportedBufferSize::Range { min: 480, max: 480 },
            48_000,
            true,
        );
        assert_eq!(chosen, BufferSize::Fixed(4800));
    }

    #[test]
    fn non_windows_buffer_size_respects_supported_range() {
        let chosen = choose_buffer_size(
            SupportedBufferSize::Range {
                min: 256,
                max: 4096,
            },
            48_000,
            false,
        );
        assert_eq!(chosen, BufferSize::Fixed(2000));
        assert_eq!(
            choose_buffer_size(SupportedBufferSize::Unknown, 48_000, false),
            BufferSize::Default
        );
    }

    #[test]
    fn crossfade_waits_for_incoming_audio_then_ramps_smoothly_per_frame() {
        let dir = tempfile::tempdir().unwrap();
        let flac_a = dir.path().join("a.flac");
        let flac_b = dir.path().join("b.flac");
        write_test_flac(&flac_a, 48_000, 3.0, 220.0);
        write_test_flac(&flac_b, 48_000, 3.0, 660.0);

        let rate = Arc::new(AtomicU32::new(48_000));
        let deck_a = Arc::new(
            Deck::spawn(
                NativeStreamSource {
                    file_path: flac_a,
                    extension: "flac".into(),
                    progress_rx: None,
                    loudness_db: None,
                },
                rate.clone(),
                0.0,
                false,
                Some(3.0),
            )
            .unwrap(),
        );
        wait_for_deck_samples(&deck_a, 4800);
        assert!(deck_a.take_error().is_none());

        let (mut state, cmd_tx, _retire_rx) = make_render_state(48_000);
        cmd_tx
            .send(RenderCmd::Load {
                deck: deck_a.clone(),
                use_crossfade: false,
                start_paused: false,
                crossfade_secs: 1.0,
            })
            .unwrap();
        state.drain_cmds();

        let mut active_buf = vec![0.0_f32; 4096];
        let mut outgoing_buf = vec![0.0_f32; 4096];
        let mut out = vec![0.0_f32; 2048];
        state.render_frames(&mut out, 2, &mut active_buf, &mut outgoing_buf);

        let deck_b = Arc::new(
            Deck::spawn(
                NativeStreamSource {
                    file_path: flac_b,
                    extension: "flac".into(),
                    progress_rx: None,
                    loudness_db: None,
                },
                rate,
                0.0,
                false,
                Some(3.0),
            )
            .unwrap(),
        );
        wait_for_deck_samples(&deck_b, 4800);
        assert!(deck_b.take_error().is_none());

        cmd_tx
            .send(RenderCmd::Load {
                deck: deck_b.clone(),
                use_crossfade: true,
                start_paused: false,
                crossfade_secs: 1.0,
            })
            .unwrap();
        state.drain_cmds();
        assert!(state.crossfade.is_some());

        let mut rms_values = Vec::new();
        for _ in 0..60 {
            state.render_frames(&mut out, 2, &mut active_buf, &mut outgoing_buf);
            let sum_sq: f32 = out.iter().map(|s| s * s).sum();
            rms_values.push((sum_sq / out.len() as f32).sqrt());
        }
        assert!(state.crossfade.is_none());
        assert!(state.outgoing_deck.is_none());
        assert!(
            rms_values.iter().all(|&r| r > 0.15),
            "expected continuous audio without silence dip during crossfade: {rms_values:?}"
        );
    }

    #[test]
    fn crossfade_pauses_cleanly_and_skips_when_outgoing_already_finished() {
        let dir = tempfile::tempdir().unwrap();
        let flac_a = dir.path().join("a.flac");
        let flac_b = dir.path().join("b.flac");
        write_test_flac(&flac_a, 48_000, 0.1, 220.0);
        write_test_flac(&flac_b, 48_000, 2.0, 440.0);

        let rate = Arc::new(AtomicU32::new(48_000));
        let deck_a = Arc::new(
            Deck::spawn(
                NativeStreamSource {
                    file_path: flac_a,
                    extension: "flac".into(),
                    progress_rx: None,
                    loudness_db: None,
                },
                rate.clone(),
                0.0,
                false,
                Some(0.1),
            )
            .unwrap(),
        );
        wait_for_deck_samples(&deck_a, 4800);
        assert!(deck_a.take_error().is_none());

        let (mut state, cmd_tx, _retire_rx) = make_render_state(48_000);
        cmd_tx
            .send(RenderCmd::Load {
                deck: deck_a.clone(),
                use_crossfade: false,
                start_paused: false,
                crossfade_secs: 1.0,
            })
            .unwrap();
        state.drain_cmds();

        let mut active_buf = vec![0.0_f32; 4096];
        let mut outgoing_buf = vec![0.0_f32; 4096];
        let mut out = vec![0.0_f32; 4096];
        for _ in 0..10 {
            state.render_frames(&mut out, 2, &mut active_buf, &mut outgoing_buf);
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(deck_a.is_finished());

        let deck_b = Arc::new(
            Deck::spawn(
                NativeStreamSource {
                    file_path: flac_b,
                    extension: "flac".into(),
                    progress_rx: None,
                    loudness_db: None,
                },
                rate,
                0.0,
                false,
                Some(2.0),
            )
            .unwrap(),
        );
        wait_for_deck_samples(&deck_b, 4800);
        assert!(deck_b.take_error().is_none());

        cmd_tx
            .send(RenderCmd::Load {
                deck: deck_b.clone(),
                use_crossfade: true,
                start_paused: false,
                crossfade_secs: 2.0,
            })
            .unwrap();
        state.drain_cmds();
        assert!(
            state.crossfade.is_none(),
            "finished outgoing deck should not trigger a silent crossfade"
        );

        cmd_tx.send(RenderCmd::Pause).unwrap();
        state.drain_cmds();
        for _ in 0..20 {
            state.render_frames(&mut out, 2, &mut active_buf, &mut outgoing_buf);
        }
        assert!(!deck_b.is_playing());
    }
}
