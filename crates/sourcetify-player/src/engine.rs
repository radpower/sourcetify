//! Native `librespot` 0.8.0 audio playback engine with inline `DspSink`
//! (10-band Spline Biquad EQ + Underwater Effect + live 24-band PCM FFT)
//! and Zeroconf Spotify Connect discovery fallback.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use librespot_core::authentication::Credentials;
use librespot_core::config::SessionConfig;
use librespot_core::session::Session;
use librespot_core::spotify_uri::SpotifyUri;
use librespot_discovery::{DeviceType, Discovery};
use librespot_playback::audio_backend::{self, Sink, SinkResult};
use librespot_playback::config::{AudioFormat, PlayerConfig};
use librespot_playback::convert::Converter;
use librespot_playback::decoder::AudioPacket;
use librespot_playback::mixer::softmixer::SoftMixer;
use librespot_playback::mixer::{Mixer, MixerConfig};
use librespot_playback::player::{Player, PlayerEvent};
use serde::{Deserialize, Serialize};
use tracing::{info, warn};

use crate::dsp::{DEFAULT_SAMPLE_RATE, DspHandle, DspProcessor};
use crate::spotify_api::TrackItem;

const ZEROCONF_DEVICE_NAME: &str = "Sourcetify Player";

struct DspSink {
    inner: Box<dyn Sink>,
    dsp: DspProcessor,
}

impl Sink for DspSink {
    fn start(&mut self) -> SinkResult<()> {
        self.inner.start()
    }

    fn stop(&mut self) -> SinkResult<()> {
        self.inner.stop()
    }

    fn write(&mut self, packet: AudioPacket, converter: &mut Converter) -> SinkResult<()> {
        match packet {
            AudioPacket::Samples(mut samples) => {
                self.dsp.process_stereo_f64(&mut samples);
                self.inner.write(AudioPacket::Samples(samples), converter)
            }
            other => self.inner.write(other, converter),
        }
    }
}

/// Real-time playback & visualizer snapshot polled by the Liquid Glass React UI.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaybackSnapshot {
    pub session_ready: bool,
    pub discovery_active: bool,
    pub device_name: String,
    pub current_track: Option<TrackItem>,
    pub queue_index: usize,
    pub queue_len: usize,
    pub playing: bool,
    pub loading: bool,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub volume: u8,
    pub shuffle: bool,
    pub repeat: bool,
    pub bars24: [f32; 24],
    pub last_error: Option<String>,
}

struct EngineInner {
    session: Option<Session>,
    player: Option<Arc<Player>>,
    mixer: Option<Arc<SoftMixer>>,
    queue: Vec<TrackItem>,
    queue_index: usize,
    playing: bool,
    loading: bool,
    position_ms: u64,
    position_updated_at: Option<Instant>,
    duration_ms: u64,
    volume: u8,
    shuffle: bool,
    repeat: bool,
    discovery_active: bool,
    last_error: Option<String>,
}

impl Default for EngineInner {
    fn default() -> Self {
        Self {
            session: None,
            player: None,
            mixer: None,
            queue: Vec::new(),
            queue_index: 0,
            playing: false,
            loading: false,
            position_ms: 0,
            position_updated_at: None,
            duration_ms: 0,
            volume: 75,
            shuffle: false,
            repeat: false,
            discovery_active: false,
            last_error: None,
        }
    }
}

#[derive(Clone)]
pub struct PlayerEngine {
    inner: Arc<Mutex<EngineInner>>,
    pub dsp: DspHandle,
}

impl Default for PlayerEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl PlayerEngine {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(EngineInner::default())),
            dsp: DspHandle::new(),
        }
    }

    pub fn snapshot(&self) -> PlaybackSnapshot {
        let bars24 = self.dsp.latest_bars24();
        let Ok(guard) = self.inner.lock() else {
            return PlaybackSnapshot {
                session_ready: false,
                discovery_active: false,
                device_name: ZEROCONF_DEVICE_NAME.to_string(),
                current_track: None,
                queue_index: 0,
                queue_len: 0,
                playing: false,
                loading: false,
                position_ms: 0,
                duration_ms: 0,
                volume: 75,
                shuffle: false,
                repeat: false,
                bars24,
                last_error: Some("engine lock error".into()),
            };
        };

        let interpolated_pos = if guard.playing {
            guard
                .position_updated_at
                .map(|t| {
                    guard
                        .position_ms
                        .saturating_add(t.elapsed().as_millis() as u64)
                })
                .unwrap_or(guard.position_ms)
        } else {
            guard.position_ms
        };
        let duration_ms = guard.duration_ms;
        let current_track = guard.queue.get(guard.queue_index).cloned();

        PlaybackSnapshot {
            session_ready: guard.player.is_some(),
            discovery_active: guard.discovery_active,
            device_name: ZEROCONF_DEVICE_NAME.to_string(),
            current_track,
            queue_index: guard.queue_index,
            queue_len: guard.queue.len(),
            playing: guard.playing,
            loading: guard.loading,
            position_ms: if duration_ms > 0 {
                interpolated_pos.min(duration_ms)
            } else {
                interpolated_pos
            },
            duration_ms,
            volume: guard.volume,
            shuffle: guard.shuffle,
            repeat: guard.repeat,
            bars24,
            last_error: guard.last_error.clone(),
        }
    }

    /// Connects the native `librespot` session using a Spotify OAuth access token.
    pub async fn connect_with_access_token(&self, token: String) -> Result<(), String> {
        let creds = Credentials::with_access_token(token);
        self.connect_with_credentials(creds).await
    }

    /// Connects `librespot` using arbitrary `Credentials` (OAuth token or Zeroconf).
    pub async fn connect_with_credentials(&self, creds: Credentials) -> Result<(), String> {
        let session_cfg = SessionConfig::default();
        let session = Session::new(session_cfg, None);
        session.connect(creds, false).await.map_err(|e| {
            let msg = format!("librespot session failed (Spotify Premium required): {e}");
            if let Ok(mut g) = self.inner.lock() {
                g.last_error = Some(msg.clone());
            }
            msg
        })?;

        let mixer = SoftMixer::open(MixerConfig::default())
            .map_err(|e| format!("failed to open soft mixer: {e}"))?;
        let mixer_arc = Arc::new(mixer);

        let initial_vol = self.inner.lock().map(|g| g.volume).unwrap_or(75);
        mixer_arc.set_volume(percent_to_u16(initial_vol));

        let player_cfg = PlayerConfig {
            position_update_interval: Some(Duration::from_millis(500)),
            ..PlayerConfig::default()
        };

        let dsp_handle = self.dsp.clone();
        let vol_getter = mixer_arc.get_soft_volume();
        let player = Player::new(player_cfg, session.clone(), vol_getter, move || {
            let sink_builder = audio_backend::find(Some("rodio".into()))
                .or_else(|| audio_backend::find(None))
                .expect("rodio audio backend available");
            let inner = sink_builder(None, AudioFormat::F64);
            Box::new(DspSink {
                inner,
                dsp: DspProcessor::new(dsp_handle, DEFAULT_SAMPLE_RATE),
            })
        });

        let mut events = player.get_player_event_channel();
        {
            let mut guard = self
                .inner
                .lock()
                .map_err(|_| "engine lock poisoned".to_string())?;
            guard.session = Some(session);
            guard.player = Some(player);
            guard.mixer = Some(mixer_arc);
            guard.last_error = None;
            guard.discovery_active = false;
        }

        let engine_clone = self.clone();
        tokio::spawn(async move {
            while let Some(ev) = events.recv().await {
                engine_clone.handle_player_event(ev);
            }
        });

        info!("Connected Sourcetify native librespot playback engine");
        Ok(())
    }

    /// Starts LAN Spotify Connect Zeroconf discovery so the phone/desktop Spotify app
    /// can link to `"Sourcetify Player"` without creating a Developer App Client ID.
    pub fn start_zeroconf_discovery(&self, client_id_hint: String) -> Result<(), String> {
        {
            let mut guard = self
                .inner
                .lock()
                .map_err(|_| "engine lock poisoned".to_string())?;
            if guard.discovery_active {
                return Ok(());
            }
            guard.discovery_active = true;
            guard.last_error = None;
        }

        let engine = self.clone();
        let client_id = if client_id_hint.trim().is_empty() {
            String::from("65b708073fc0480ea92a077233ca87bd")
        } else {
            client_id_hint.trim().to_string()
        };
        let device_id = format!("sourcetify-player-{}", std::process::id());

        tokio::spawn(async move {
            let discovery = Discovery::builder(device_id, client_id)
                .name(ZEROCONF_DEVICE_NAME)
                .device_type(DeviceType::Computer)
                .launch();

            let mut disc = match discovery {
                Ok(d) => d,
                Err(err) => {
                    let msg = format!("Zeroconf discovery failed: {err}");
                    warn!("{msg}");
                    if let Ok(mut g) = engine.inner.lock() {
                        g.discovery_active = false;
                        g.last_error = Some(msg);
                    }
                    return;
                }
            };

            info!("Zeroconf Spotify Connect discovery active as '{ZEROCONF_DEVICE_NAME}'");
            let creds = std::future::poll_fn(|cx| {
                use std::pin::Pin;
                <Discovery as futures_core::Stream>::poll_next(Pin::new(&mut disc), cx)
            })
            .await;

            if let Some(c) = creds {
                if let Err(err) = engine.connect_with_credentials(c).await {
                    warn!(%err, "Zeroconf credential connect failed");
                }
            } else if let Ok(mut g) = engine.inner.lock() {
                g.discovery_active = false;
            }
            disc.shutdown().await;
        });

        Ok(())
    }

    pub fn disconnect(&self) {
        if let Ok(mut g) = self.inner.lock() {
            if let Some(p) = g.player.take() {
                p.stop();
            }
            if let Some(s) = g.session.take() {
                s.shutdown();
            }
            g.mixer = None;
            g.playing = false;
            g.loading = false;
            g.position_ms = 0;
            g.position_updated_at = None;
            g.discovery_active = false;
        }
    }

    pub fn play_queue(&self, tracks: Vec<TrackItem>, start_index: usize) -> Result<(), String> {
        if tracks.is_empty() {
            return Err("queue is empty".into());
        }
        let idx = start_index.min(tracks.len() - 1);
        let uri_str = tracks[idx].uri.clone();
        let dur_ms = tracks[idx].duration_ms;

        let player = {
            let mut g = self
                .inner
                .lock()
                .map_err(|_| "engine lock poisoned".to_string())?;
            g.queue = tracks;
            g.queue_index = idx;
            g.duration_ms = dur_ms;
            g.position_ms = 0;
            g.position_updated_at = Some(Instant::now());
            g.loading = true;
            g.last_error = None;
            g.player.clone()
        }
        .ok_or_else(|| "audio engine not connected yet — connect with Spotify first".to_string())?;

        let uri = SpotifyUri::from_uri(&uri_str)
            .map_err(|e| format!("invalid Spotify track URI '{uri_str}': {e}"))?;
        player.load(uri, true, 0);
        Ok(())
    }

    pub fn toggle_pause(&self) -> Result<(), String> {
        let (player, is_playing) = {
            let g = self
                .inner
                .lock()
                .map_err(|_| "engine lock poisoned".to_string())?;
            (g.player.clone(), g.playing)
        };
        let p = player.ok_or_else(|| "not connected".to_string())?;
        if is_playing {
            p.pause();
        } else {
            p.play();
        }
        Ok(())
    }

    pub fn seek_ms(&self, position_ms: u64) -> Result<(), String> {
        let player = {
            let mut g = self
                .inner
                .lock()
                .map_err(|_| "engine lock poisoned".to_string())?;
            g.position_ms = position_ms;
            g.position_updated_at = Some(Instant::now());
            g.player.clone()
        }
        .ok_or_else(|| "not connected".to_string())?;
        player.seek(position_ms.min(u32::MAX as u64) as u32);
        Ok(())
    }

    pub fn set_volume(&self, volume: u8) -> Result<(), String> {
        let clamped = volume.min(100);
        let mut g = self
            .inner
            .lock()
            .map_err(|_| "engine lock poisoned".to_string())?;
        g.volume = clamped;
        if let Some(ref mixer) = g.mixer {
            mixer.set_volume(percent_to_u16(clamped));
        }
        Ok(())
    }

    pub fn set_shuffle(&self, enabled: bool) {
        if let Ok(mut g) = self.inner.lock() {
            g.shuffle = enabled;
        }
    }

    pub fn set_repeat(&self, enabled: bool) {
        if let Ok(mut g) = self.inner.lock() {
            g.repeat = enabled;
        }
    }

    pub fn next_track(&self) -> Result<(), String> {
        let (tracks, next_idx) = {
            let g = self
                .inner
                .lock()
                .map_err(|_| "engine lock poisoned".to_string())?;
            if g.queue.is_empty() {
                return Err("queue is empty".into());
            }
            let idx = if g.repeat {
                g.queue_index
            } else if g.shuffle && g.queue.len() > 1 {
                let mut cand = rand::random::<u32>() as usize % g.queue.len();
                if cand == g.queue_index {
                    cand = (cand + 1) % g.queue.len();
                }
                cand
            } else {
                (g.queue_index + 1) % g.queue.len()
            };
            (g.queue.clone(), idx)
        };
        self.play_queue(tracks, next_idx)
    }

    pub fn prev_track(&self) -> Result<(), String> {
        let (tracks, prev_idx, restart_only) = {
            let g = self
                .inner
                .lock()
                .map_err(|_| "engine lock poisoned".to_string())?;
            if g.queue.is_empty() {
                return Err("queue is empty".into());
            }
            if g.position_ms > 4_000 {
                (Vec::new(), 0, true)
            } else {
                let idx = if g.queue_index == 0 {
                    g.queue.len() - 1
                } else {
                    g.queue_index - 1
                };
                (g.queue.clone(), idx, false)
            }
        };
        if restart_only {
            return self.seek_ms(0);
        }
        self.play_queue(tracks, prev_idx)
    }

    fn handle_player_event(&self, event: PlayerEvent) {
        match event {
            PlayerEvent::Loading { position_ms, .. } => {
                if let Ok(mut g) = self.inner.lock() {
                    g.loading = true;
                    g.position_ms = u64::from(position_ms);
                    g.position_updated_at = Some(Instant::now());
                }
            }
            PlayerEvent::Playing { position_ms, .. } => {
                if let Ok(mut g) = self.inner.lock() {
                    g.loading = false;
                    g.playing = true;
                    g.position_ms = u64::from(position_ms);
                    g.position_updated_at = Some(Instant::now());
                }
            }
            PlayerEvent::Paused { position_ms, .. } => {
                if let Ok(mut g) = self.inner.lock() {
                    g.loading = false;
                    g.playing = false;
                    g.position_ms = u64::from(position_ms);
                    g.position_updated_at = None;
                }
            }
            PlayerEvent::Stopped { .. } => {
                if let Ok(mut g) = self.inner.lock() {
                    g.loading = false;
                    g.playing = false;
                    g.position_updated_at = None;
                }
            }
            PlayerEvent::PositionChanged { position_ms, .. }
            | PlayerEvent::Seeked { position_ms, .. }
            | PlayerEvent::PositionCorrection { position_ms, .. } => {
                if let Ok(mut g) = self.inner.lock() {
                    g.position_ms = u64::from(position_ms);
                    if g.playing {
                        g.position_updated_at = Some(Instant::now());
                    }
                }
            }
            PlayerEvent::TimeToPreloadNextTrack { .. } => {
                if let Ok(g) = self.inner.lock()
                    && g.queue.len() > 1
                    && let Some(ref player) = g.player
                {
                    let next_idx = (g.queue_index + 1) % g.queue.len();
                    if let Ok(uri) = SpotifyUri::from_uri(&g.queue[next_idx].uri) {
                        player.preload(uri);
                    }
                }
            }
            PlayerEvent::EndOfTrack { .. } => {
                let _ = self.next_track();
            }
            PlayerEvent::Unavailable { track_id, .. } => {
                if let Ok(mut g) = self.inner.lock() {
                    g.loading = false;
                    g.last_error = Some(format!("Track unavailable: {track_id}"));
                }
            }
            _ => {}
        }
    }
}

fn percent_to_u16(pct: u8) -> u16 {
    ((u32::from(pct.min(100)) * 65535) / 100) as u16
}
