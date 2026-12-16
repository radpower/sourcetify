use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};
use std::time::Duration;

use async_trait::async_trait;
use sourcetify_core::{
    AudioBackendKind, AudioEngine, AudioQuality, CORE_EVENT_CHANNEL_CAPACITY, CoreEvent,
    DeviceInfo, NotificationLevel, PlaybackState, RepeatMode, Result, SourcetifyError, SpotifyApi,
    Track, UI_COMMAND_CHANNEL_CAPACITY,
};
use tokio::sync::{broadcast, mpsc, oneshot};
use tokio::time::Instant;
use tracing::{debug, warn};

use crate::connect_backend::ConnectBackend;
use crate::librespot_backend::{LibrespotBackend, LibrespotConfig, NativePlaybackAdapter};
use crate::state::{
    NextOutcome, PlaybackSnapshot, PreviousOutcome, QueueState, build_playback_state,
};

/// URI prefix identifying offline 10k-track Stress Demo tracks and contexts.
pub const DEMO_URI_PREFIX: &str = "sourcetify:demo:";

/// Returns `true` when `uri` belongs to the offline Stress Demo library.
#[must_use]
pub fn is_demo_uri(uri: &str) -> bool {
    uri.starts_with(DEMO_URI_PREFIX)
}

enum EngineCommand {
    PlayTrack {
        track: Track,
        context_uri: Option<String>,
        reply: oneshot::Sender<Result<()>>,
    },
    PlayTracks {
        tracks: Vec<Track>,
        start_index: usize,
        context_uri: Option<String>,
        reply: oneshot::Sender<Result<()>>,
    },
    PlayContext {
        context_uri: String,
        offset_index: Option<u32>,
        reply: oneshot::Sender<Result<()>>,
    },
    Pause {
        reply: oneshot::Sender<Result<()>>,
    },
    Resume {
        reply: oneshot::Sender<Result<()>>,
    },
    Next {
        reply: oneshot::Sender<Result<()>>,
    },
    Previous {
        reply: oneshot::Sender<Result<()>>,
    },
    Seek {
        position_ms: u64,
        reply: oneshot::Sender<Result<()>>,
    },
    SetVolume {
        volume_percent: u8,
        reply: oneshot::Sender<Result<()>>,
    },
    SetMuted {
        muted: bool,
        reply: oneshot::Sender<Result<()>>,
    },
    SetShuffle {
        shuffle: bool,
        reply: oneshot::Sender<Result<()>>,
    },
    SetRepeat {
        repeat: RepeatMode,
        reply: oneshot::Sender<Result<()>>,
    },
    AddToQueue {
        track: Track,
        reply: oneshot::Sender<Result<()>>,
    },
    SwitchBackend {
        backend: AudioBackendKind,
        reply: oneshot::Sender<Result<()>>,
    },
    SetQuality {
        quality: AudioQuality,
        reply: oneshot::Sender<Result<()>>,
    },
    SyncRemoteState {
        quiet_errors: bool,
        reply: oneshot::Sender<Result<()>>,
    },
    RefreshDevices {
        reply: oneshot::Sender<Result<Vec<DeviceInfo>>>,
    },
    TransferPlayback {
        device_id: String,
        force_play: bool,
        reply: oneshot::Sender<Result<()>>,
    },
    SetDemoMode {
        enabled: bool,
        reply: oneshot::Sender<Result<()>>,
    },
    SetNativeAccessToken {
        token: Option<String>,
        reply: oneshot::Sender<Result<()>>,
    },
    Shutdown {
        reply: oneshot::Sender<Result<()>>,
    },
}

/// Handle returned by [`SourcetifyAudioEngine::spawn_connect_poller`].
///
/// Dropping or calling [`ConnectPollerHandle::stop`] aborts the background Connect polling task.
pub struct ConnectPollerHandle {
    handle: tokio::task::JoinHandle<()>,
}

impl ConnectPollerHandle {
    /// Stops the periodic Spotify Connect state poller immediately.
    pub fn stop(self) {
        self.handle.abort();
    }
}

impl Drop for ConnectPollerHandle {
    fn drop(&mut self) {
        self.handle.abort();
    }
}

/// Non-blocking [`AudioEngine`] implementation running on a dedicated Tokio actor task.
///
/// UI threads interact via `current_state()`, `interpolated_position_ms()`, and
/// `subscribe_events()` without blocking on I/O, audio decoding, or HTTP requests.
pub struct SourcetifyAudioEngine {
    cmd_tx: mpsc::Sender<EngineCommand>,
    event_tx: broadcast::Sender<CoreEvent>,
    snapshot: Arc<RwLock<PlaybackSnapshot>>,
    demo_mode: Arc<AtomicBool>,
}

impl SourcetifyAudioEngine {
    /// Creates a new audio engine with its own [`CoreEvent`] broadcast channel.
    ///
    /// Must be called inside a Tokio runtime context.
    #[must_use]
    pub fn new(
        api: Option<Arc<dyn SpotifyApi>>,
        config: LibrespotConfig,
        preferred_backend: AudioBackendKind,
    ) -> Self {
        let (event_tx, _) = broadcast::channel(CORE_EVENT_CHANNEL_CAPACITY);
        Self::with_event_sender(api, config, preferred_backend, event_tx)
    }

    /// Creates a new audio engine wired to a shared [`CoreEvent`] broadcast bus.
    ///
    /// Must be called inside a Tokio runtime context.
    #[must_use]
    pub fn with_event_sender(
        api: Option<Arc<dyn SpotifyApi>>,
        config: LibrespotConfig,
        preferred_backend: AudioBackendKind,
        event_tx: broadcast::Sender<CoreEvent>,
    ) -> Self {
        let native = Box::new(LibrespotBackend::new(config.clone()));
        Self::with_adapters(api, native, config, preferred_backend, event_tx)
    }

    /// Creates an audio engine with an explicit [`NativePlaybackAdapter`] (used for testing
    /// DRM fallbacks or custom native sinks).
    ///
    /// Must be called inside a Tokio runtime context.
    #[must_use]
    pub fn with_adapters(
        api: Option<Arc<dyn SpotifyApi>>,
        native: Box<dyn NativePlaybackAdapter>,
        config: LibrespotConfig,
        preferred_backend: AudioBackendKind,
        event_tx: broadcast::Sender<CoreEvent>,
    ) -> Self {
        let initial_backend = resolve_initial_backend(preferred_backend, native.is_compiled());
        let snapshot = Arc::new(RwLock::new(PlaybackSnapshot::new(
            initial_backend,
            config.quality,
        )));
        let demo_mode = Arc::new(AtomicBool::new(false));
        let (cmd_tx, cmd_rx) = mpsc::channel(UI_COMMAND_CHANNEL_CAPACITY);

        let actor = EngineActor::new(
            api,
            native,
            config,
            preferred_backend,
            initial_backend,
            Arc::clone(&snapshot),
            Arc::clone(&demo_mode),
            event_tx.clone(),
        );
        tokio::spawn(actor.run(cmd_rx));

        Self {
            cmd_tx,
            event_tx,
            snapshot,
            demo_mode,
        }
    }

    /// Enables or disables offline demo playback mode (used by the 10,000-track Stress Demo).
    pub async fn enable_demo_mode(&self, enabled: bool) -> Result<()> {
        self.demo_mode.store(enabled, Ordering::Relaxed);
        self.request(|reply| EngineCommand::SetDemoMode { enabled, reply })
            .await
    }

    /// Returns `true` if offline demo playback mode is currently enabled.
    #[must_use]
    pub fn is_demo_mode(&self) -> bool {
        self.demo_mode.load(Ordering::Relaxed)
    }

    /// Supplies or clears the OAuth access token for optional native `librespot` playback.
    pub async fn set_native_access_token(&self, token: Option<String>) -> Result<()> {
        self.request(|reply| EngineCommand::SetNativeAccessToken { token, reply })
            .await
    }

    /// Starts playing a Spotify context URI (playlist, album, or artist) via Spotify Connect.
    pub async fn play_context(&self, context_uri: String, offset_index: Option<u32>) -> Result<()> {
        self.request(|reply| EngineCommand::PlayContext {
            context_uri,
            offset_index,
            reply,
        })
        .await
    }

    /// Queries available Spotify Connect devices and broadcasts [`CoreEvent::DevicesUpdated`].
    pub async fn refresh_devices(&self) -> Result<Vec<DeviceInfo>> {
        self.request(|reply| EngineCommand::RefreshDevices { reply })
            .await
    }

    /// Transfers active Spotify Connect playback to `device_id`.
    pub async fn transfer_playback(&self, device_id: String, force_play: bool) -> Result<()> {
        self.request(|reply| EngineCommand::TransferPlayback {
            device_id,
            force_play,
            reply,
        })
        .await
    }

    /// Reconciles remote Spotify Connect state without broadcasting [`CoreEvent::Error`]
    /// on transient errors such as [`SourcetifyError::NoActiveDevice`].
    pub async fn poll_remote_state_quiet(&self) -> Result<()> {
        self.request(|reply| EngineCommand::SyncRemoteState {
            quiet_errors: true,
            reply,
        })
        .await
    }

    /// Spawns a periodic background task that polls Spotify Connect playback state
    /// whenever [`AudioBackendKind::SpotifyConnect`] is active.
    #[must_use]
    pub fn spawn_connect_poller(self: &Arc<Self>, interval: Duration) -> ConnectPollerHandle {
        let engine = Arc::clone(self);
        let period = interval.max(Duration::from_millis(250));
        let handle = tokio::spawn(async move {
            let mut ticker = tokio::time::interval(period);
            ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            loop {
                ticker.tick().await;
                if engine.is_demo_mode()
                    || engine.active_backend() != AudioBackendKind::SpotifyConnect
                {
                    continue;
                }
                match engine.poll_remote_state_quiet().await {
                    Ok(()) => {}
                    Err(SourcetifyError::RateLimited { retry_after_secs }) => {
                        tokio::time::sleep(Duration::from_secs(retry_after_secs.max(1))).await;
                    }
                    Err(SourcetifyError::Channel(_)) => break,
                    Err(err) => {
                        debug!(%err, "Background Connect state poll skipped");
                    }
                }
            }
        });
        ConnectPollerHandle { handle }
    }

    async fn request<T, F>(&self, build: F) -> Result<T>
    where
        F: FnOnce(oneshot::Sender<Result<T>>) -> EngineCommand,
    {
        let (tx, rx) = oneshot::channel();
        self.cmd_tx
            .send(build(tx))
            .await
            .map_err(|_| SourcetifyError::Channel("Audio engine actor is shut down".into()))?;
        rx.await
            .map_err(|_| SourcetifyError::Channel("Audio engine dropped command reply".into()))?
    }
}

#[async_trait]
impl AudioEngine for SourcetifyAudioEngine {
    fn subscribe_events(&self) -> broadcast::Receiver<CoreEvent> {
        self.event_tx.subscribe()
    }

    fn active_backend(&self) -> AudioBackendKind {
        self.snapshot
            .read()
            .map(|guard| guard.state().backend)
            .unwrap_or(AudioBackendKind::SpotifyConnect)
    }

    fn current_state(&self) -> PlaybackState {
        self.snapshot
            .read()
            .map(|guard| guard.state())
            .unwrap_or_default()
    }

    fn interpolated_position_ms(&self) -> u64 {
        self.snapshot
            .read()
            .map(|guard| guard.interpolated_position_ms())
            .unwrap_or(0)
    }

    async fn play_track(&self, track: Track, context_uri: Option<String>) -> Result<()> {
        self.request(|reply| EngineCommand::PlayTrack {
            track,
            context_uri,
            reply,
        })
        .await
    }

    async fn play_tracks(
        &self,
        tracks: Vec<Track>,
        start_index: usize,
        context_uri: Option<String>,
    ) -> Result<()> {
        self.request(|reply| EngineCommand::PlayTracks {
            tracks,
            start_index,
            context_uri,
            reply,
        })
        .await
    }

    async fn pause(&self) -> Result<()> {
        self.request(|reply| EngineCommand::Pause { reply }).await
    }

    async fn resume(&self) -> Result<()> {
        self.request(|reply| EngineCommand::Resume { reply }).await
    }

    async fn next(&self) -> Result<()> {
        self.request(|reply| EngineCommand::Next { reply }).await
    }

    async fn previous(&self) -> Result<()> {
        self.request(|reply| EngineCommand::Previous { reply })
            .await
    }

    async fn seek(&self, position_ms: u64) -> Result<()> {
        self.request(|reply| EngineCommand::Seek { position_ms, reply })
            .await
    }

    async fn set_volume(&self, volume_percent: u8) -> Result<()> {
        self.request(|reply| EngineCommand::SetVolume {
            volume_percent,
            reply,
        })
        .await
    }

    async fn set_muted(&self, muted: bool) -> Result<()> {
        self.request(|reply| EngineCommand::SetMuted { muted, reply })
            .await
    }

    async fn set_shuffle(&self, shuffle: bool) -> Result<()> {
        self.request(|reply| EngineCommand::SetShuffle { shuffle, reply })
            .await
    }

    async fn set_repeat(&self, repeat: RepeatMode) -> Result<()> {
        self.request(|reply| EngineCommand::SetRepeat { repeat, reply })
            .await
    }

    async fn add_to_queue(&self, track: Track) -> Result<()> {
        self.request(|reply| EngineCommand::AddToQueue { track, reply })
            .await
    }

    async fn switch_backend(&self, backend: AudioBackendKind) -> Result<()> {
        self.request(|reply| EngineCommand::SwitchBackend { backend, reply })
            .await
    }

    async fn set_quality(&self, quality: AudioQuality) -> Result<()> {
        self.request(|reply| EngineCommand::SetQuality { quality, reply })
            .await
    }

    async fn sync_remote_state(&self) -> Result<()> {
        self.request(|reply| EngineCommand::SyncRemoteState {
            quiet_errors: false,
            reply,
        })
        .await
    }

    async fn shutdown(&self) -> Result<()> {
        self.request(|reply| EngineCommand::Shutdown { reply })
            .await
    }
}

fn resolve_initial_backend(preferred: AudioBackendKind, native_compiled: bool) -> AudioBackendKind {
    match preferred {
        AudioBackendKind::Auto => {
            if native_compiled {
                AudioBackendKind::LibrespotNative
            } else {
                AudioBackendKind::SpotifyConnect
            }
        }
        AudioBackendKind::LibrespotNative => AudioBackendKind::LibrespotNative,
        AudioBackendKind::SpotifyConnect => AudioBackendKind::SpotifyConnect,
    }
}

struct EngineActor {
    queue: QueueState,
    connect: Option<ConnectBackend>,
    native: Box<dyn NativePlaybackAdapter>,
    preferred_backend: AudioBackendKind,
    active_backend: AudioBackendKind,
    quality: AudioQuality,
    is_playing: bool,
    progress_ms: u64,
    volume_percent: u8,
    muted: bool,
    track_deadline: Option<Instant>,
    snapshot: Arc<RwLock<PlaybackSnapshot>>,
    demo_mode: Arc<AtomicBool>,
    event_tx: broadcast::Sender<CoreEvent>,
}

impl EngineActor {
    #[allow(clippy::too_many_arguments)]
    fn new(
        api: Option<Arc<dyn SpotifyApi>>,
        native: Box<dyn NativePlaybackAdapter>,
        config: LibrespotConfig,
        preferred_backend: AudioBackendKind,
        active_backend: AudioBackendKind,
        snapshot: Arc<RwLock<PlaybackSnapshot>>,
        demo_mode: Arc<AtomicBool>,
        event_tx: broadcast::Sender<CoreEvent>,
    ) -> Self {
        Self {
            queue: QueueState::new(),
            connect: api.map(ConnectBackend::new),
            native,
            preferred_backend,
            active_backend,
            quality: config.quality,
            is_playing: false,
            progress_ms: 0,
            volume_percent: config.initial_volume_percent.min(100),
            muted: false,
            track_deadline: None,
            snapshot,
            demo_mode,
            event_tx,
        }
    }

    async fn run(mut self, mut cmd_rx: mpsc::Receiver<EngineCommand>) {
        loop {
            if let Some(deadline) = self.track_deadline {
                tokio::select! {
                    maybe_cmd = cmd_rx.recv() => {
                        match maybe_cmd {
                            Some(cmd) => {
                                if self.handle_command(cmd).await {
                                    break;
                                }
                            }
                            None => break,
                        }
                    }
                    () = tokio::time::sleep_until(deadline) => {
                        self.track_deadline = None;
                        if let Err(err) = self.handle_next(true).await {
                            warn!(%err, "Auto-advance failed");
                            let _ = self.event_tx.send(CoreEvent::Error(err));
                        }
                    }
                }
            } else {
                match cmd_rx.recv().await {
                    Some(cmd) => {
                        if self.handle_command(cmd).await {
                            break;
                        }
                    }
                    None => break,
                }
            }
        }

        let _ = self.native.stop().await;
    }

    async fn handle_command(&mut self, cmd: EngineCommand) -> bool {
        match cmd {
            EngineCommand::PlayTrack {
                track,
                context_uri,
                reply,
            } => {
                let res = self.handle_play_track(track, context_uri).await;
                self.finish_reply(reply, res);
            }
            EngineCommand::PlayTracks {
                tracks,
                start_index,
                context_uri,
                reply,
            } => {
                let res = self
                    .handle_play_tracks(tracks, start_index, context_uri)
                    .await;
                self.finish_reply(reply, res);
            }
            EngineCommand::PlayContext {
                context_uri,
                offset_index,
                reply,
            } => {
                let res = self.handle_play_context(context_uri, offset_index).await;
                self.finish_reply(reply, res);
            }
            EngineCommand::Pause { reply } => {
                let res = self.handle_pause().await;
                self.finish_reply(reply, res);
            }
            EngineCommand::Resume { reply } => {
                let res = self.handle_resume().await;
                self.finish_reply(reply, res);
            }
            EngineCommand::Next { reply } => {
                let res = self.handle_next(false).await;
                self.finish_reply(reply, res);
            }
            EngineCommand::Previous { reply } => {
                let res = self.handle_previous().await;
                self.finish_reply(reply, res);
            }
            EngineCommand::Seek { position_ms, reply } => {
                let res = self.handle_seek(position_ms).await;
                self.finish_reply(reply, res);
            }
            EngineCommand::SetVolume {
                volume_percent,
                reply,
            } => {
                let res = self.handle_set_volume(volume_percent).await;
                self.finish_reply(reply, res);
            }
            EngineCommand::SetMuted { muted, reply } => {
                let res = self.handle_set_muted(muted).await;
                self.finish_reply(reply, res);
            }
            EngineCommand::SetShuffle { shuffle, reply } => {
                let res = self.handle_set_shuffle(shuffle).await;
                self.finish_reply(reply, res);
            }
            EngineCommand::SetRepeat { repeat, reply } => {
                let res = self.handle_set_repeat(repeat).await;
                self.finish_reply(reply, res);
            }
            EngineCommand::AddToQueue { track, reply } => {
                let res = self.handle_add_to_queue(track).await;
                self.finish_reply(reply, res);
            }
            EngineCommand::SwitchBackend { backend, reply } => {
                let res = self.handle_switch_backend(backend).await;
                self.finish_reply(reply, res);
            }
            EngineCommand::SetQuality { quality, reply } => {
                let res = self.handle_set_quality(quality).await;
                self.finish_reply(reply, res);
            }
            EngineCommand::SyncRemoteState {
                quiet_errors,
                reply,
            } => {
                let res = self.handle_sync_remote_state().await;
                if quiet_errors {
                    let _ = reply.send(res);
                } else {
                    self.finish_reply(reply, res);
                }
            }
            EngineCommand::RefreshDevices { reply } => {
                let res = self.handle_refresh_devices().await;
                self.finish_reply(reply, res);
            }
            EngineCommand::TransferPlayback {
                device_id,
                force_play,
                reply,
            } => {
                let res = self.handle_transfer_playback(&device_id, force_play).await;
                self.finish_reply(reply, res);
            }
            EngineCommand::SetDemoMode { enabled, reply } => {
                self.demo_mode.store(enabled, Ordering::Relaxed);
                if !enabled && self.is_demo_active() {
                    self.is_playing = false;
                    self.track_deadline = None;
                }
                self.publish_state(false, false);
                self.finish_reply(reply, Ok(()));
            }
            EngineCommand::SetNativeAccessToken { token, reply } => {
                self.native.set_access_token(token);
                self.finish_reply(reply, Ok(()));
            }
            EngineCommand::Shutdown { reply } => {
                let res = self.handle_shutdown().await;
                self.finish_reply(reply, res);
                return true;
            }
        }
        false
    }

    fn finish_reply<T>(&self, reply: oneshot::Sender<Result<T>>, res: Result<T>) {
        if let Err(ref err) = res {
            let _ = self.event_tx.send(CoreEvent::Error(err.clone()));
        }
        let _ = reply.send(res);
    }

    async fn handle_play_track(&mut self, track: Track, context_uri: Option<String>) -> Result<()> {
        self.queue.play_track(track.clone(), context_uri.clone());
        self.start_track(&track, 0, context_uri.as_deref(), None)
            .await?;
        self.publish_state(true, true);
        Ok(())
    }

    async fn handle_play_tracks(
        &mut self,
        tracks: Vec<Track>,
        start_index: usize,
        context_uri: Option<String>,
    ) -> Result<()> {
        self.queue
            .play_tracks(tracks.clone(), start_index, context_uri.clone())?;
        let active_track = self
            .queue
            .current_track()
            .cloned()
            .ok_or_else(|| SourcetifyError::Internal("Queue missing current track".into()))?;
        self.start_track(
            &active_track,
            0,
            context_uri.as_deref(),
            Some((&tracks, start_index)),
        )
        .await?;
        self.publish_state(true, true);
        Ok(())
    }

    fn is_demo_playback(&self, track: Option<&Track>, context_uri: Option<&str>) -> bool {
        self.demo_mode.load(Ordering::Relaxed)
            || track.is_some_and(|t| is_demo_uri(&t.uri))
            || context_uri.is_some_and(is_demo_uri)
    }

    fn is_demo_active(&self) -> bool {
        self.is_demo_playback(self.queue.current_track(), self.queue.context_uri())
    }

    async fn handle_play_context(
        &mut self,
        context_uri: String,
        offset_index: Option<u32>,
    ) -> Result<()> {
        if self.is_demo_playback(None, Some(&context_uri)) {
            self.queue.set_context_uri(Some(context_uri));
            self.is_playing = true;
            self.progress_ms = 0;
            if let Some(duration_ms) = self.queue.current_track().map(|t| t.duration_ms) {
                self.schedule_native_deadline(duration_ms, 0);
            }
            self.publish_state(false, false);
            return Ok(());
        }

        if self.active_backend == AudioBackendKind::LibrespotNative {
            let _ = self.native.stop().await;
            self.active_backend = AudioBackendKind::SpotifyConnect;
            self.track_deadline = None;
        }

        let connect = self.connect.as_mut().ok_or_else(|| {
            SourcetifyError::BackendUnavailable(
                "Spotify Connect API client is not configured".into(),
            )
        })?;
        connect.play_context(&context_uri, offset_index).await?;
        self.queue.set_context_uri(Some(context_uri));
        self.is_playing = true;
        self.progress_ms = 0;
        self.track_deadline = None;
        self.publish_state(false, false);
        Ok(())
    }

    async fn start_track(
        &mut self,
        track: &Track,
        position_ms: u64,
        context_uri: Option<&str>,
        tracks_override: Option<(&[Track], usize)>,
    ) -> Result<()> {
        if self.is_demo_playback(Some(track), context_uri) {
            self.is_playing = true;
            self.progress_ms = position_ms;
            self.schedule_native_deadline(track.duration_ms, position_ms);
            return Ok(());
        }

        if self.active_backend == AudioBackendKind::LibrespotNative {
            match self.native.load_and_play(track, position_ms).await {
                Ok(()) => {
                    self.is_playing = true;
                    self.progress_ms = position_ms;
                    self.schedule_native_deadline(track.duration_ms, position_ms);
                    return Ok(());
                }
                Err(SourcetifyError::AudioKeyDrmBlocked { reason, .. }) => {
                    return self
                        .fallback_to_connect(
                            reason,
                            track,
                            position_ms,
                            context_uri,
                            tracks_override,
                        )
                        .await;
                }
                Err(SourcetifyError::BackendUnavailable(reason))
                    if self.preferred_backend == AudioBackendKind::Auto =>
                {
                    return self
                        .fallback_to_connect(
                            reason,
                            track,
                            position_ms,
                            context_uri,
                            tracks_override,
                        )
                        .await;
                }
                Err(err) => return Err(err),
            }
        }

        self.start_connect_track(track, position_ms, context_uri, tracks_override)
            .await
    }

    async fn start_connect_track(
        &mut self,
        track: &Track,
        position_ms: u64,
        context_uri: Option<&str>,
        tracks_override: Option<(&[Track], usize)>,
    ) -> Result<()> {
        let connect = self.connect.as_mut().ok_or_else(|| {
            SourcetifyError::BackendUnavailable(
                "Spotify Connect API client is not configured".into(),
            )
        })?;

        if let Some((tracks, start_index)) = tracks_override {
            connect
                .play_tracks(tracks, start_index, context_uri)
                .await?;
        } else {
            connect
                .play_track(track, context_uri, Some(position_ms))
                .await?;
        }

        self.is_playing = true;
        self.progress_ms = position_ms;
        self.track_deadline = None;
        Ok(())
    }

    async fn fallback_to_connect(
        &mut self,
        reason: String,
        track: &Track,
        position_ms: u64,
        context_uri: Option<&str>,
        tracks_override: Option<(&[Track], usize)>,
    ) -> Result<()> {
        warn!(track_id = %track.id, %reason, "Native playback falling back to Spotify Connect");
        let _ = self.native.stop().await;
        self.active_backend = AudioBackendKind::SpotifyConnect;
        self.track_deadline = None;

        let _ = self.event_tx.send(CoreEvent::BackendFallback {
            from: AudioBackendKind::LibrespotNative,
            to: AudioBackendKind::SpotifyConnect,
            reason: reason.clone(),
        });
        let _ = self.event_tx.send(CoreEvent::Notification {
            level: NotificationLevel::Warning,
            title: String::from("Switched to Spotify Connect"),
            message: reason.clone(),
        });

        if self.connect.is_none() {
            return Err(SourcetifyError::AudioKeyDrmBlocked {
                track_id: Some(track.id.clone()),
                reason,
            });
        }

        self.start_connect_track(track, position_ms, context_uri, tracks_override)
            .await
    }

    async fn handle_pause(&mut self) -> Result<()> {
        let elapsed_pos = self.current_interpolated_ms();
        if !self.is_demo_active() {
            match self.active_backend {
                AudioBackendKind::LibrespotNative => self.native.pause().await?,
                AudioBackendKind::SpotifyConnect | AudioBackendKind::Auto => {
                    if let Some(connect) = self.connect.as_mut() {
                        connect.pause().await?;
                    }
                }
            }
        }
        self.progress_ms = elapsed_pos;
        self.is_playing = false;
        self.track_deadline = None;
        self.publish_state(false, false);
        Ok(())
    }

    async fn handle_resume(&mut self) -> Result<()> {
        let track = self
            .queue
            .current_track()
            .cloned()
            .ok_or_else(|| SourcetifyError::NotFound("No active track to resume".into()))?;

        if self.is_demo_playback(Some(&track), self.queue.context_uri()) {
            self.is_playing = true;
            self.schedule_native_deadline(track.duration_ms, self.progress_ms);
            self.publish_state(false, false);
            return Ok(());
        }

        if self.active_backend == AudioBackendKind::LibrespotNative {
            match self.native.resume().await {
                Ok(()) => {
                    self.is_playing = true;
                    self.schedule_native_deadline(track.duration_ms, self.progress_ms);
                    self.publish_state(false, false);
                    return Ok(());
                }
                Err(SourcetifyError::AudioKeyDrmBlocked { reason, .. }) => {
                    let context_uri = self.queue.context_uri().map(str::to_owned);
                    self.fallback_to_connect(
                        reason,
                        &track,
                        self.progress_ms,
                        context_uri.as_deref(),
                        None,
                    )
                    .await?;
                    self.publish_state(false, false);
                    return Ok(());
                }
                Err(err) => return Err(err),
            }
        }

        let connect = self.connect.as_mut().ok_or_else(|| {
            SourcetifyError::BackendUnavailable(
                "Spotify Connect API client is not configured".into(),
            )
        })?;
        connect.resume().await?;
        self.is_playing = true;
        self.track_deadline = None;
        self.publish_state(false, false);
        Ok(())
    }

    async fn handle_next(&mut self, auto_ended: bool) -> Result<()> {
        let outcome = self.queue.advance_next(auto_ended);
        let context_uri = self.queue.context_uri().map(str::to_owned);

        match outcome {
            NextOutcome::Track(track) => {
                if self.is_demo_playback(Some(&track), context_uri.as_deref()) {
                    self.start_track(&track, 0, context_uri.as_deref(), None)
                        .await?;
                } else if !auto_ended && self.active_backend == AudioBackendKind::SpotifyConnect {
                    if let Some(connect) = self.connect.as_mut() {
                        connect.next().await?;
                    }
                    self.is_playing = true;
                    self.progress_ms = 0;
                    self.track_deadline = None;
                } else {
                    self.start_track(&track, 0, context_uri.as_deref(), None)
                        .await?;
                }
                self.publish_state(true, true);
            }
            NextOutcome::EndOfQueue => {
                if !self.is_demo_active() {
                    if self.active_backend == AudioBackendKind::LibrespotNative {
                        let _ = self.native.stop().await;
                    } else if !auto_ended && let Some(connect) = self.connect.as_mut() {
                        let _ = connect.pause().await;
                    }
                }
                self.is_playing = false;
                self.progress_ms = 0;
                self.track_deadline = None;
                self.publish_state(true, true);
            }
        }
        Ok(())
    }

    async fn handle_previous(&mut self) -> Result<()> {
        let pos = self.current_interpolated_ms();
        let outcome = self.queue.step_previous(pos);
        let context_uri = self.queue.context_uri().map(str::to_owned);

        match outcome {
            PreviousOutcome::RestartTrack(track) => {
                if self.is_demo_playback(Some(&track), context_uri.as_deref()) {
                    self.progress_ms = 0;
                    if self.is_playing {
                        self.schedule_native_deadline(track.duration_ms, 0);
                    }
                } else if self.active_backend == AudioBackendKind::LibrespotNative {
                    self.native.seek(0).await?;
                    self.progress_ms = 0;
                    if self.is_playing {
                        self.schedule_native_deadline(track.duration_ms, 0);
                    }
                } else if let Some(connect) = self.connect.as_mut() {
                    connect.seek(0).await?;
                    self.progress_ms = 0;
                }
                self.publish_state(false, false);
            }
            PreviousOutcome::Track(track) => {
                if self.is_demo_playback(Some(&track), context_uri.as_deref()) {
                    self.start_track(&track, 0, context_uri.as_deref(), None)
                        .await?;
                } else if self.active_backend == AudioBackendKind::SpotifyConnect {
                    if let Some(connect) = self.connect.as_mut() {
                        connect.previous().await?;
                    }
                    self.is_playing = true;
                    self.progress_ms = 0;
                    self.track_deadline = None;
                } else {
                    self.start_track(&track, 0, context_uri.as_deref(), None)
                        .await?;
                }
                self.publish_state(true, true);
            }
            PreviousOutcome::Noop => {
                if !self.is_demo_active()
                    && self.active_backend == AudioBackendKind::SpotifyConnect
                    && let Some(connect) = self.connect.as_mut()
                {
                    connect.previous().await?;
                }
            }
        }
        Ok(())
    }

    async fn handle_seek(&mut self, position_ms: u64) -> Result<()> {
        let duration_ms = self.queue.current_track().map_or(0, |t| t.duration_ms);
        let clamped = if duration_ms > 0 {
            position_ms.min(duration_ms)
        } else {
            position_ms
        };

        if self.is_demo_active() {
            self.progress_ms = clamped;
            if self.is_playing {
                self.schedule_native_deadline(duration_ms, clamped);
            }
        } else if self.active_backend == AudioBackendKind::LibrespotNative {
            self.native.seek(clamped).await?;
            self.progress_ms = clamped;
            if self.is_playing {
                self.schedule_native_deadline(duration_ms, clamped);
            }
        } else {
            let connect = self.connect.as_mut().ok_or_else(|| {
                SourcetifyError::BackendUnavailable(
                    "Spotify Connect API client is not configured".into(),
                )
            })?;
            connect.seek(clamped).await?;
            self.progress_ms = clamped;
        }

        self.publish_state(false, false);
        Ok(())
    }

    async fn handle_set_volume(&mut self, volume_percent: u8) -> Result<()> {
        let clamped = volume_percent.min(100);
        if !self.is_demo_active() {
            if self.active_backend == AudioBackendKind::LibrespotNative {
                self.native.set_volume(clamped, false).await?;
            } else if let Some(connect) = self.connect.as_mut() {
                connect.set_volume(clamped).await?;
            }
        }

        self.volume_percent = clamped;
        if clamped > 0 {
            self.muted = false;
        }
        self.publish_state(false, false);
        Ok(())
    }

    async fn handle_set_muted(&mut self, muted: bool) -> Result<()> {
        if !self.is_demo_active() {
            if self.active_backend == AudioBackendKind::LibrespotNative {
                self.native.set_volume(self.volume_percent, muted).await?;
            } else if let Some(connect) = self.connect.as_mut() {
                let restored = connect.set_muted(muted, self.volume_percent).await?;
                if !muted {
                    self.volume_percent = restored;
                }
            }
        }

        self.muted = muted;
        self.publish_state(false, false);
        Ok(())
    }

    async fn handle_set_shuffle(&mut self, shuffle: bool) -> Result<()> {
        self.queue.set_shuffle(shuffle);
        if !self.is_demo_active()
            && self.active_backend == AudioBackendKind::SpotifyConnect
            && let Some(connect) = self.connect.as_mut()
        {
            connect.set_shuffle(shuffle).await?;
        }
        self.publish_state(false, true);
        Ok(())
    }

    async fn handle_set_repeat(&mut self, repeat: RepeatMode) -> Result<()> {
        self.queue.set_repeat(repeat);
        if !self.is_demo_active()
            && self.active_backend == AudioBackendKind::SpotifyConnect
            && let Some(connect) = self.connect.as_mut()
        {
            connect.set_repeat(repeat).await?;
        }
        self.publish_state(false, true);
        Ok(())
    }

    async fn handle_add_to_queue(&mut self, track: Track) -> Result<()> {
        self.queue.add_to_queue(track.clone());
        if !self.is_demo_playback(Some(&track), self.queue.context_uri())
            && self.active_backend == AudioBackendKind::SpotifyConnect
            && let Some(connect) = self.connect.as_mut()
        {
            connect.add_to_queue(&track).await?;
        }
        self.publish_state(false, true);
        Ok(())
    }

    async fn handle_switch_backend(&mut self, backend: AudioBackendKind) -> Result<()> {
        match backend {
            AudioBackendKind::LibrespotNative if !self.native.is_compiled() => {
                return Err(SourcetifyError::BackendUnavailable(
                    "native-librespot feature is disabled".into(),
                ));
            }
            AudioBackendKind::SpotifyConnect if self.connect.is_none() => {
                return Err(SourcetifyError::BackendUnavailable(
                    "Spotify Connect API client is not configured".into(),
                ));
            }
            _ => {}
        }

        let next_active = resolve_initial_backend(backend, self.native.is_compiled());
        if self.active_backend == AudioBackendKind::LibrespotNative
            && next_active != AudioBackendKind::LibrespotNative
        {
            let _ = self.native.stop().await;
            self.track_deadline = None;
        }

        self.preferred_backend = backend;
        self.active_backend = next_active;
        debug!(?backend, active = ?self.active_backend, "Switched audio backend");
        self.publish_state(false, false);
        Ok(())
    }

    async fn handle_set_quality(&mut self, quality: AudioQuality) -> Result<()> {
        self.quality = quality;
        self.native.set_quality(quality).await?;
        self.publish_state(false, false);
        Ok(())
    }

    async fn handle_sync_remote_state(&mut self) -> Result<()> {
        let connect = self.connect.as_mut().ok_or_else(|| {
            SourcetifyError::BackendUnavailable(
                "Spotify Connect API client is not configured".into(),
            )
        })?;
        if let Some(remote) = connect.fetch_playback_state().await? {
            let prev_track_id = self.queue.current_track().map(|t| t.id.clone());
            self.queue.sync_external_state(
                remote.current_track.clone(),
                remote.context_uri.clone(),
                remote.shuffle,
                remote.repeat,
            );
            self.is_playing = remote.is_playing;
            self.progress_ms = remote.progress_ms;
            self.volume_percent = remote.volume_percent.min(100);
            self.muted = remote.muted;

            let next_track_id = self.queue.current_track().map(|t| t.id.clone());
            self.publish_state(prev_track_id != next_track_id, true);
        }
        Ok(())
    }

    async fn handle_refresh_devices(&mut self) -> Result<Vec<DeviceInfo>> {
        let connect = self.connect.as_mut().ok_or_else(|| {
            SourcetifyError::BackendUnavailable(
                "Spotify Connect API client is not configured".into(),
            )
        })?;
        let devices = connect.refresh_devices().await?;
        let _ = self
            .event_tx
            .send(CoreEvent::DevicesUpdated(devices.clone()));
        self.publish_state(false, false);
        Ok(devices)
    }

    async fn handle_transfer_playback(&mut self, device_id: &str, force_play: bool) -> Result<()> {
        let connect = self.connect.as_mut().ok_or_else(|| {
            SourcetifyError::BackendUnavailable(
                "Spotify Connect API client is not configured".into(),
            )
        })?;
        connect.transfer_playback(device_id, force_play).await?;
        self.active_backend = AudioBackendKind::SpotifyConnect;
        self.track_deadline = None;
        self.publish_state(false, false);
        Ok(())
    }

    async fn handle_shutdown(&mut self) -> Result<()> {
        self.track_deadline = None;
        self.is_playing = false;
        self.native.stop().await?;
        self.publish_state(false, false);
        Ok(())
    }

    fn current_interpolated_ms(&self) -> u64 {
        self.snapshot
            .read()
            .map(|guard| guard.interpolated_position_ms())
            .unwrap_or(self.progress_ms)
    }

    fn schedule_native_deadline(&mut self, duration_ms: u64, position_ms: u64) {
        if duration_ms > position_ms {
            let remaining = Duration::from_millis(duration_ms - position_ms);
            self.track_deadline = Some(Instant::now() + remaining);
        } else {
            self.track_deadline = None;
        }
    }

    fn publish_state(&self, emit_track: bool, emit_queue: bool) {
        let active_device = self
            .connect
            .as_ref()
            .and_then(|c| c.active_device().cloned());
        let state = build_playback_state(
            &self.queue,
            self.is_playing,
            self.progress_ms,
            self.volume_percent,
            self.muted,
            active_device,
            self.active_backend,
            self.quality,
        );

        if let Ok(mut guard) = self.snapshot.write() {
            guard.update(state.clone());
        }

        if emit_track {
            let _ = self
                .event_tx
                .send(CoreEvent::TrackChanged(state.current_track.clone()));
        }
        if emit_queue {
            let _ = self
                .event_tx
                .send(CoreEvent::QueueUpdated(self.queue.upcoming_tracks()));
        }
        let _ = self.event_tx.send(CoreEvent::PlaybackStateChanged(state));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sourcetify_core::{
        Album, AlbumSummary, Artist, ArtistSummary, DeviceType, Paginated, Playlist, SearchResults,
        UserProfile,
    };
    use std::sync::Mutex;

    use crate::librespot_backend::NativeBackendCapabilities;

    fn make_track(id: &str, duration_ms: u64) -> Track {
        Track {
            id: id.into(),
            uri: format!("spotify:track:{id}"),
            name: format!("Track {id}"),
            artists: vec![ArtistSummary {
                id: "a1".into(),
                uri: "spotify:artist:a1".into(),
                name: "Artist".into(),
            }],
            album: None,
            duration_ms,
            track_number: 1,
            disc_number: 1,
            explicit: false,
            is_playable: true,
            is_local: false,
            popularity: None,
            added_at: None,
        }
    }

    #[derive(Default)]
    struct ApiCallLog {
        played_uris: Vec<Vec<String>>,
        played_context: Vec<Option<String>>,
        paused: usize,
        resumed: usize,
        nexts: usize,
        prevs: usize,
        seeks: Vec<u64>,
        volumes: Vec<u8>,
        shuffles: Vec<bool>,
        repeats: Vec<RepeatMode>,
        queued: Vec<String>,
        transferred: Vec<(String, bool)>,
    }

    struct MockSpotifyApi {
        log: Mutex<ApiCallLog>,
        devices: Mutex<Vec<DeviceInfo>>,
        remote_state: Mutex<Option<PlaybackState>>,
    }

    impl MockSpotifyApi {
        fn new() -> Self {
            Self {
                log: Mutex::new(ApiCallLog::default()),
                devices: Mutex::new(vec![DeviceInfo {
                    id: "dev-1".into(),
                    name: "Desktop Speaker".into(),
                    device_type: DeviceType::Speaker,
                    is_active: true,
                    is_private_session: false,
                    is_restricted: false,
                    volume_percent: Some(70),
                    supports_volume: true,
                }]),
                remote_state: Mutex::new(None),
            }
        }
    }

    #[async_trait]
    impl SpotifyApi for MockSpotifyApi {
        async fn me(&self) -> Result<UserProfile> {
            unreachable!()
        }
        async fn my_playlists(&self, _limit: u32, _offset: u32) -> Result<Paginated<Playlist>> {
            unreachable!()
        }
        async fn playlist_tracks(
            &self,
            _playlist_id: &str,
            _limit: u32,
            _offset: u32,
        ) -> Result<Paginated<Track>> {
            unreachable!()
        }
        async fn saved_tracks(&self, _limit: u32, _offset: u32) -> Result<Paginated<Track>> {
            unreachable!()
        }
        async fn save_tracks(&self, _track_ids: &[String]) -> Result<()> {
            unreachable!()
        }
        async fn remove_saved_tracks(&self, _track_ids: &[String]) -> Result<()> {
            unreachable!()
        }
        async fn check_saved_tracks(&self, _track_ids: &[String]) -> Result<Vec<bool>> {
            unreachable!()
        }
        async fn search(&self, _query: &str, _limit: u32, _offset: u32) -> Result<SearchResults> {
            unreachable!()
        }
        async fn album(&self, _album_id: &str) -> Result<Album> {
            unreachable!()
        }
        async fn artist(&self, _artist_id: &str) -> Result<Artist> {
            unreachable!()
        }
        async fn artist_top_tracks(
            &self,
            _artist_id: &str,
            _market: Option<&str>,
        ) -> Result<Vec<Track>> {
            unreachable!()
        }
        async fn artist_albums(
            &self,
            _artist_id: &str,
            _limit: u32,
            _offset: u32,
        ) -> Result<Paginated<AlbumSummary>> {
            unreachable!()
        }

        async fn playback_state(&self) -> Result<Option<PlaybackState>> {
            Ok(self.remote_state.lock().unwrap().clone())
        }

        async fn devices(&self) -> Result<Vec<DeviceInfo>> {
            Ok(self.devices.lock().unwrap().clone())
        }

        async fn play(
            &self,
            _device_id: Option<&str>,
            context_uri: Option<&str>,
            uris: Option<&[String]>,
            _offset_position: Option<u32>,
            _position_ms: Option<u64>,
        ) -> Result<()> {
            let mut log = self.log.lock().unwrap();
            if let Some(u) = uris {
                log.played_uris.push(u.to_vec());
            } else if context_uri.is_none() {
                log.resumed += 1;
            }
            log.played_context.push(context_uri.map(str::to_owned));
            Ok(())
        }

        async fn pause(&self, _device_id: Option<&str>) -> Result<()> {
            self.log.lock().unwrap().paused += 1;
            Ok(())
        }

        async fn next_track(&self, _device_id: Option<&str>) -> Result<()> {
            self.log.lock().unwrap().nexts += 1;
            Ok(())
        }

        async fn previous_track(&self, _device_id: Option<&str>) -> Result<()> {
            self.log.lock().unwrap().prevs += 1;
            Ok(())
        }

        async fn seek(&self, position_ms: u64, _device_id: Option<&str>) -> Result<()> {
            self.log.lock().unwrap().seeks.push(position_ms);
            Ok(())
        }

        async fn set_volume(&self, volume_percent: u8, _device_id: Option<&str>) -> Result<()> {
            self.log.lock().unwrap().volumes.push(volume_percent);
            Ok(())
        }

        async fn transfer_playback(&self, device_id: &str, play: bool) -> Result<()> {
            self.log
                .lock()
                .unwrap()
                .transferred
                .push((device_id.to_owned(), play));
            Ok(())
        }

        async fn set_shuffle(&self, state: bool, _device_id: Option<&str>) -> Result<()> {
            self.log.lock().unwrap().shuffles.push(state);
            Ok(())
        }

        async fn set_repeat(&self, mode: RepeatMode, _device_id: Option<&str>) -> Result<()> {
            self.log.lock().unwrap().repeats.push(mode);
            Ok(())
        }

        async fn add_to_queue(&self, uri: &str, _device_id: Option<&str>) -> Result<()> {
            self.log.lock().unwrap().queued.push(uri.to_owned());
            Ok(())
        }
    }

    struct MockNativeAdapter {
        fail_with_drm: bool,
        played: Arc<Mutex<Vec<String>>>,
        stopped: Arc<Mutex<usize>>,
    }

    #[async_trait]
    impl NativePlaybackAdapter for MockNativeAdapter {
        fn is_compiled(&self) -> bool {
            true
        }

        fn capabilities(&self) -> NativeBackendCapabilities {
            NativeBackendCapabilities {
                compiled: true,
                supports_wasapi_device_selection: true,
                supports_volume_normalization: true,
                max_quality: AudioQuality::High320,
            }
        }

        async fn configure(&mut self, _config: &LibrespotConfig) -> Result<()> {
            Ok(())
        }

        async fn load_and_play(&mut self, track: &Track, _position_ms: u64) -> Result<()> {
            if self.fail_with_drm {
                return Err(SourcetifyError::AudioKeyDrmBlocked {
                    track_id: Some(track.id.clone()),
                    reason: "PlayPlay AudioKey blocked".into(),
                });
            }
            self.played.lock().unwrap().push(track.id.clone());
            Ok(())
        }

        async fn pause(&mut self) -> Result<()> {
            Ok(())
        }

        async fn resume(&mut self) -> Result<()> {
            Ok(())
        }

        async fn seek(&mut self, _position_ms: u64) -> Result<()> {
            Ok(())
        }

        async fn set_volume(&mut self, _volume_percent: u8, _muted: bool) -> Result<()> {
            Ok(())
        }

        async fn set_quality(&mut self, _quality: AudioQuality) -> Result<()> {
            Ok(())
        }

        async fn stop(&mut self) -> Result<()> {
            *self.stopped.lock().unwrap() += 1;
            Ok(())
        }
    }

    #[tokio::test]
    async fn drm_blocked_falls_back_to_spotify_connect_and_emits_event() {
        let api = Arc::new(MockSpotifyApi::new());
        let stopped = Arc::new(Mutex::new(0));
        let native = Box::new(MockNativeAdapter {
            fail_with_drm: true,
            played: Arc::new(Mutex::new(Vec::new())),
            stopped: Arc::clone(&stopped),
        });
        let (evt_tx, _) = broadcast::channel(64);
        let engine = SourcetifyAudioEngine::with_adapters(
            Some(api.clone()),
            native,
            LibrespotConfig::default(),
            AudioBackendKind::Auto,
            evt_tx,
        );
        let mut rx = engine.subscribe_events();
        assert_eq!(engine.active_backend(), AudioBackendKind::LibrespotNative);

        let track = make_track("drm-track", 180_000);
        engine
            .play_track(track.clone(), None)
            .await
            .expect("DRM fallback should succeed via Connect");

        assert_eq!(engine.active_backend(), AudioBackendKind::SpotifyConnect);
        assert_eq!(api.log.lock().unwrap().played_uris, vec![vec![track.uri]]);
        assert!(*stopped.lock().unwrap() >= 1);

        let mut saw_fallback = false;
        while let Ok(evt) = rx.try_recv() {
            if let CoreEvent::BackendFallback { from, to, reason } = evt {
                assert_eq!(from, AudioBackendKind::LibrespotNative);
                assert_eq!(to, AudioBackendKind::SpotifyConnect);
                assert!(reason.contains("PlayPlay"));
                saw_fallback = true;
            }
        }
        assert!(saw_fallback, "expected CoreEvent::BackendFallback");

        engine.shutdown().await.expect("shutdown");
    }

    #[tokio::test]
    async fn connect_backend_delegates_all_controls_and_syncs() {
        let api = Arc::new(MockSpotifyApi::new());
        let engine = SourcetifyAudioEngine::new(
            Some(api.clone()),
            LibrespotConfig::default(),
            AudioBackendKind::SpotifyConnect,
        );

        let t1 = make_track("t1", 200_000);
        let t2 = make_track("t2", 210_000);
        engine
            .play_tracks(
                vec![t1.clone(), t2.clone()],
                0,
                Some("spotify:playlist:p1".into()),
            )
            .await
            .expect("play_tracks");
        engine.pause().await.expect("pause");
        engine.resume().await.expect("resume");
        engine.next().await.expect("next");
        engine.previous().await.expect("previous");
        engine.seek(42_000).await.expect("seek");
        engine.set_volume(65).await.expect("volume");
        engine.set_muted(true).await.expect("mute");
        engine.set_muted(false).await.expect("unmute");
        engine.set_shuffle(true).await.expect("shuffle");
        engine
            .set_repeat(RepeatMode::Context)
            .await
            .expect("repeat");
        engine.add_to_queue(t2.clone()).await.expect("add_to_queue");
        engine
            .transfer_playback("dev-2".into(), true)
            .await
            .expect("transfer");

        {
            let log = api.log.lock().unwrap();
            assert_eq!(log.paused, 1);
            assert_eq!(log.resumed, 1);
            assert_eq!(log.nexts, 1);
            assert_eq!(log.prevs, 1);
            assert_eq!(log.seeks, vec![42_000]);
            assert_eq!(log.volumes, vec![65, 0, 65]);
            assert_eq!(log.shuffles, vec![true]);
            assert_eq!(log.repeats, vec![RepeatMode::Context]);
            assert_eq!(log.queued, vec![t2.uri.clone()]);
            assert_eq!(log.transferred, vec![("dev-2".into(), true)]);
        }

        engine
            .play_context("spotify:album:alb1".into(), Some(2))
            .await
            .expect("play_context");
        assert_eq!(
            api.log.lock().unwrap().played_context.last().cloned(),
            Some(Some("spotify:album:alb1".into()))
        );
        assert_eq!(
            engine.current_state().context_uri.as_deref(),
            Some("spotify:album:alb1")
        );

        // Remote sync reconciliation
        *api.remote_state.lock().unwrap() = Some(PlaybackState {
            is_playing: true,
            current_track: Some(t2.clone()),
            progress_ms: 15_000,
            duration_ms: 210_000,
            shuffle: false,
            repeat: RepeatMode::Track,
            volume_percent: 55,
            muted: false,
            active_device: None,
            backend: AudioBackendKind::SpotifyConnect,
            quality: AudioQuality::LosslessFlac,
            context_uri: None,
            sampled_at_ms: 1,
        });
        engine.sync_remote_state().await.expect("sync");
        let st = engine.current_state();
        assert_eq!(st.current_track.as_ref().map(|t| t.id.as_str()), Some("t2"));
        assert_eq!(st.repeat, RepeatMode::Track);
        assert!(!st.shuffle);
        assert_eq!(st.volume_percent, 55);

        engine.shutdown().await.expect("shutdown");
    }

    #[tokio::test]
    async fn local_position_interpolation_advances_in_realtime() {
        let played = Arc::new(Mutex::new(Vec::new()));
        let native = Box::new(MockNativeAdapter {
            fail_with_drm: false,
            played,
            stopped: Arc::new(Mutex::new(0)),
        });
        let (evt_tx, _) = broadcast::channel(32);
        let engine = SourcetifyAudioEngine::with_adapters(
            None,
            native,
            LibrespotConfig::default(),
            AudioBackendKind::LibrespotNative,
            evt_tx,
        );

        engine
            .play_track(make_track("t-interp", 120_000), None)
            .await
            .expect("play");
        tokio::time::sleep(Duration::from_millis(35)).await;
        let pos1 = engine.interpolated_position_ms();
        assert!(pos1 >= 20, "expected interpolated pos >= 20ms, got {pos1}");

        engine.pause().await.expect("pause");
        let paused_pos = engine.interpolated_position_ms();
        tokio::time::sleep(Duration::from_millis(25)).await;
        assert_eq!(engine.interpolated_position_ms(), paused_pos);

        engine.shutdown().await.expect("shutdown");
    }

    #[cfg(not(feature = "native-librespot"))]
    #[tokio::test]
    async fn explicit_librespot_without_feature_returns_backend_unavailable() {
        let engine = SourcetifyAudioEngine::new(
            None,
            LibrespotConfig::default(),
            AudioBackendKind::LibrespotNative,
        );

        let err = engine
            .play_track(make_track("t1", 10_000), None)
            .await
            .expect_err("default feature disabled should return BackendUnavailable");
        assert!(matches!(err, SourcetifyError::BackendUnavailable(_)));

        engine.shutdown().await.expect("shutdown");
    }

    #[cfg(not(feature = "native-librespot"))]
    #[tokio::test]
    async fn auto_backend_uses_connect_when_native_disabled_and_errors_without_device() {
        let api = Arc::new(MockSpotifyApi::new());
        let engine = SourcetifyAudioEngine::new(
            Some(api.clone()),
            LibrespotConfig::default(),
            AudioBackendKind::Auto,
        );
        assert_eq!(engine.active_backend(), AudioBackendKind::SpotifyConnect);

        let track = make_track("auto-1", 120_000);
        engine
            .play_track(track.clone(), None)
            .await
            .expect("play via auto connect");
        assert_eq!(api.log.lock().unwrap().played_uris, vec![vec![track.uri]]);
        engine.shutdown().await.expect("shutdown");

        // No active devices -> NoActiveDevice
        let empty_api = Arc::new(MockSpotifyApi::new());
        empty_api.devices.lock().unwrap().clear();
        let engine_no_dev = SourcetifyAudioEngine::new(
            Some(empty_api),
            LibrespotConfig::default(),
            AudioBackendKind::Auto,
        );
        let err = engine_no_dev
            .play_track(make_track("no-dev", 10_000), None)
            .await
            .expect_err("expected NoActiveDevice");
        assert!(matches!(err, SourcetifyError::NoActiveDevice));
        engine_no_dev.shutdown().await.expect("shutdown");
    }

    #[cfg(feature = "native-librespot")]
    #[tokio::test]
    async fn native_librespot_without_token_falls_back_to_connect() {
        let api = Arc::new(MockSpotifyApi::new());
        let engine = SourcetifyAudioEngine::new(
            Some(api.clone()),
            LibrespotConfig::default(),
            AudioBackendKind::Auto,
        );
        assert_eq!(engine.active_backend(), AudioBackendKind::LibrespotNative);

        let track = make_track("4uLU6hMCjMI75M1A2tKUQC", 120_000);
        engine
            .play_track(track.clone(), None)
            .await
            .expect("missing native token should fall back to Connect");
        assert_eq!(engine.active_backend(), AudioBackendKind::SpotifyConnect);
        assert_eq!(api.log.lock().unwrap().played_uris, vec![vec![track.uri]]);

        engine.shutdown().await.expect("shutdown");
    }

    #[tokio::test]
    async fn native_track_deadline_auto_advances_and_repeats() {
        let played = Arc::new(Mutex::new(Vec::new()));
        let native = Box::new(MockNativeAdapter {
            fail_with_drm: false,
            played: Arc::clone(&played),
            stopped: Arc::new(Mutex::new(0)),
        });
        let (evt_tx, _) = broadcast::channel(32);
        let engine = SourcetifyAudioEngine::with_adapters(
            None,
            native,
            LibrespotConfig::default(),
            AudioBackendKind::LibrespotNative,
            evt_tx,
        );

        let t1 = make_track("short-1", 30);
        let t2 = make_track("short-2", 5_000);
        engine
            .play_tracks(vec![t1, t2], 0, None)
            .await
            .expect("play tracks");

        tokio::time::sleep(Duration::from_millis(75)).await;
        assert_eq!(
            engine.current_state().current_track.map(|t| t.id),
            Some("short-2".into())
        );
        assert_eq!(
            played.lock().unwrap().as_slice(),
            &["short-1".to_owned(), "short-2".to_owned()]
        );

        engine.shutdown().await.expect("shutdown");
    }

    #[tokio::test]
    async fn connect_poller_updates_state_periodically_without_error_spam() {
        let api = Arc::new(MockSpotifyApi::new());
        let remote_track = make_track("polled-1", 190_000);
        *api.remote_state.lock().unwrap() = Some(PlaybackState {
            is_playing: true,
            current_track: Some(remote_track),
            progress_ms: 8_000,
            duration_ms: 190_000,
            shuffle: true,
            repeat: RepeatMode::Context,
            volume_percent: 80,
            muted: false,
            active_device: None,
            backend: AudioBackendKind::SpotifyConnect,
            quality: AudioQuality::High320,
            context_uri: Some("spotify:playlist:poll".into()),
            sampled_at_ms: 1,
        });

        let engine = Arc::new(SourcetifyAudioEngine::new(
            Some(api),
            LibrespotConfig::default(),
            AudioBackendKind::SpotifyConnect,
        ));
        let poller = engine.spawn_connect_poller(Duration::from_millis(250));

        tokio::time::sleep(Duration::from_millis(60)).await;
        assert_eq!(
            engine.current_state().current_track.map(|t| t.id),
            Some("polled-1".into())
        );

        poller.stop();
        engine.shutdown().await.expect("shutdown");
    }

    #[tokio::test]
    async fn offline_demo_mode_and_demo_uris_play_without_credentials() {
        let engine =
            SourcetifyAudioEngine::new(None, LibrespotConfig::default(), AudioBackendKind::Auto);

        let mut d1 = make_track("demo-1", 120_000);
        d1.uri = format!("{DEMO_URI_PREFIX}track:1");
        let mut d2 = make_track("demo-2", 90_000);
        d2.uri = format!("{DEMO_URI_PREFIX}track:2");
        let mut d3 = make_track("demo-3", 60_000);
        d3.uri = format!("{DEMO_URI_PREFIX}track:3");

        // Works automatically via `sourcetify:demo:` URI even before enable_demo_mode(true)
        engine
            .play_tracks(
                vec![d1.clone(), d2.clone(), d3.clone()],
                0,
                Some(format!("{DEMO_URI_PREFIX}playlist:stress10k")),
            )
            .await
            .expect("demo play_tracks");
        assert!(engine.current_state().is_playing);
        assert_eq!(
            engine.current_state().current_track.map(|t| t.id),
            Some("demo-1".into())
        );

        tokio::time::sleep(Duration::from_millis(30)).await;
        assert!(engine.interpolated_position_ms() >= 15);

        engine.seek(45_000).await.expect("demo seek");
        assert!(engine.interpolated_position_ms() >= 45_000);

        engine.pause().await.expect("demo pause");
        assert!(!engine.current_state().is_playing);
        engine.resume().await.expect("demo resume");
        assert!(engine.current_state().is_playing);

        engine.set_volume(42).await.expect("demo volume");
        engine.set_muted(true).await.expect("demo mute");
        assert_eq!(engine.current_state().volume_percent, 42);
        assert!(engine.current_state().muted);

        engine.set_shuffle(true).await.expect("demo shuffle");
        engine
            .set_repeat(RepeatMode::Context)
            .await
            .expect("demo repeat");
        assert!(engine.current_state().shuffle);
        assert_eq!(engine.current_state().repeat, RepeatMode::Context);

        engine.next().await.expect("demo next");
        assert_ne!(
            engine.current_state().current_track.map(|t| t.id),
            Some("demo-1".into())
        );

        // Also test explicit `enable_demo_mode(true)` with normal URIs
        engine.enable_demo_mode(true).await.expect("enable demo");
        assert!(engine.is_demo_mode());
        let standard = make_track("std-1", 40);
        let standard2 = make_track("std-2", 5_000);
        engine
            .play_tracks(vec![standard, standard2], 0, None)
            .await
            .expect("play standard tracks under demo_mode");

        // Auto-advances on track duration deadline
        tokio::time::sleep(Duration::from_millis(80)).await;
        assert_eq!(
            engine.current_state().current_track.map(|t| t.id),
            Some("std-2".into())
        );

        engine.shutdown().await.expect("shutdown");
    }
}
