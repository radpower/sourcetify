//! Non-blocking background Tokio runtime actor for **Sourcetify**.
//!
//! Owns the backend service graph (`SourcetifyCache`, `SpotifyAuthProvider`,
//! `SpotifyWebApiClient`, and `SourcetifyAudioEngine`) and bridges
//! [`UiCommand`] -> [`CoreEvent`] without ever blocking the `iced` UI thread.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

use sourcetify_api::SpotifyWebApiClient;
use sourcetify_audio::{ConnectPollerHandle, LibrespotConfig, SourcetifyAudioEngine};
use sourcetify_auth::{SpotifyAuthConfig as AuthConfig, SpotifyAuthProvider};
use sourcetify_cache::{SourcetifyCache, StoragePaths};
use sourcetify_core::models::{UpdateInfo, UpdateStatus};
use sourcetify_core::{
    AppSettings, AudioEngine, AuthProvider, CacheStore, CoreEvent, NotificationLevel,
    SourcetifyError, SpotifyApi, UiCommand,
};
use tokio::sync::{Mutex, Notify, Semaphore, broadcast, mpsc};
use tokio::task::JoinHandle;
use tracing::{debug, info, warn};

use crate::demo;

const ARTWORK_FETCH_CONCURRENCY: usize = 8;
const REMOTE_SEARCH_DEBOUNCE_MS: u64 = 120;
const CONNECT_POLL_INTERVAL_SECS: u64 = 3;

/// Handle to the background Tokio runtime hosting all Sourcetify backend actors.
pub struct BackendRuntimeHandle {
    join_handle: Option<JoinHandle<()>>,
    tokio_runtime: Option<tokio::runtime::Runtime>,
    exit_notify: Arc<Notify>,
}

impl BackendRuntimeHandle {
    /// Returns the signal notified when the runtime initiates application exit (e.g. after launching an update installer).
    #[must_use]
    pub fn exit_notify(&self) -> Arc<Notify> {
        Arc::clone(&self.exit_notify)
    }

    /// Gracefully awaits the background actor loop on application exit.
    pub fn shutdown(mut self) {
        if let Some(rt) = self.tokio_runtime.take() {
            if let Some(handle) = self.join_handle.take() {
                let _ = rt
                    .block_on(async { tokio::time::timeout(Duration::from_secs(2), handle).await });
            }
            rt.shutdown_timeout(Duration::from_secs(1));
        }
    }
}

/// Starts a dedicated multi-threaded Tokio runtime and spawns the Sourcetify backend actor.
pub fn start_backend_runtime(
    cmd_rx: mpsc::Receiver<UiCommand>,
    evt_tx: broadcast::Sender<CoreEvent>,
) -> std::io::Result<BackendRuntimeHandle> {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .thread_name("sourcetify-rt")
        .enable_all()
        .build()?;

    let exit_notify = Arc::new(Notify::new());
    let join_handle = rt.spawn(run_actor(cmd_rx, evt_tx, None, Arc::clone(&exit_notify)));

    Ok(BackendRuntimeHandle {
        join_handle: Some(join_handle),
        tokio_runtime: Some(rt),
        exit_notify,
    })
}

/// Runs the backend actor loop with optional custom [`StoragePaths`] (used in tests).
pub async fn run_actor(
    mut cmd_rx: mpsc::Receiver<UiCommand>,
    evt_tx: broadcast::Sender<CoreEvent>,
    paths_override: Option<StoragePaths>,
    exit_notify: Arc<Notify>,
) {
    let is_production = paths_override.is_none();
    let paths = paths_override.unwrap_or_else(StoragePaths::default_paths);
    let cache = match SourcetifyCache::open(paths) {
        Ok(cache) => Arc::new(cache),
        Err(err) => {
            warn!(%err, "Failed to open default Sourcetify cache; falling back to temp dir");
            let fallback_dir = std::env::temp_dir().join("sourcetify-fallback-cache");
            match SourcetifyCache::open(StoragePaths::in_dir(fallback_dir)) {
                Ok(cache) => Arc::new(cache),
                Err(fallback_err) => {
                    emit(&evt_tx, CoreEvent::Error(fallback_err));
                    return;
                }
            }
        }
    };

    let settings = match cache.load_settings().await {
        Ok(s) => s,
        Err(err) => {
            emit(&evt_tx, CoreEvent::Error(err));
            AppSettings::default()
        }
    };
    emit(&evt_tx, CoreEvent::SettingsLoaded(settings.clone()));

    let auth = match build_auth_provider(&settings, &evt_tx) {
        Ok(provider) => Arc::new(provider),
        Err(err) => {
            emit(&evt_tx, CoreEvent::Error(err));
            return;
        }
    };

    let api = match SpotifyWebApiClient::new(Arc::clone(&auth) as Arc<dyn AuthProvider>) {
        Ok(client) => Arc::new(client),
        Err(err) => {
            emit(&evt_tx, CoreEvent::Error(err));
            return;
        }
    };

    let librespot_cfg = LibrespotConfig::from(&settings);
    let engine = Arc::new(SourcetifyAudioEngine::with_event_sender(
        Some(Arc::clone(&api) as Arc<dyn SpotifyApi>),
        librespot_cfg,
        settings.preferred_backend,
        evt_tx.clone(),
    ));

    let _connect_poller: ConnectPollerHandle =
        engine.spawn_connect_poller(Duration::from_secs(CONNECT_POLL_INTERVAL_SECS));

    let auto_check_updates = settings.auto_check_updates && is_production;

    let ctx = Arc::new(RuntimeContext {
        cache,
        auth,
        api,
        engine,
        evt_tx: evt_tx.clone(),
        settings: Mutex::new(settings),
        search_generation: AtomicU64::new(0),
        artwork_semaphore: Semaphore::new(ARTWORK_FETCH_CONCURRENCY),
        artwork_in_flight: Mutex::new(HashSet::new()),
        login_task: Mutex::new(None),
        demo_loaded: AtomicBool::new(false),
        exit_notify,
    });

    // Startup restore: serve local cached playlists immediately and validate persisted OAuth tokens.
    spawn_startup_restore(Arc::clone(&ctx));
    if auto_check_updates {
        spawn_startup_update_check(Arc::clone(&ctx));
    }

    while let Some(cmd) = cmd_rx.recv().await {
        if matches!(cmd, UiCommand::Shutdown) {
            info!("Shutting down Sourcetify backend runtime");
            ctx.auth.cancel_login();
            if let Some(handle) = ctx.login_task.lock().await.take() {
                handle.abort();
            }
            if let Err(err) = ctx.engine.shutdown().await {
                debug!(%err, "Audio engine shutdown returned error");
            }
            break;
        }
        dispatch_command(Arc::clone(&ctx), cmd).await;
    }
}

struct RuntimeContext {
    cache: Arc<SourcetifyCache>,
    auth: Arc<SpotifyAuthProvider>,
    api: Arc<SpotifyWebApiClient>,
    engine: Arc<SourcetifyAudioEngine>,
    evt_tx: broadcast::Sender<CoreEvent>,
    settings: Mutex<AppSettings>,
    search_generation: AtomicU64,
    artwork_semaphore: Semaphore,
    artwork_in_flight: Mutex<HashSet<String>>,
    login_task: Mutex<Option<JoinHandle<()>>>,
    demo_loaded: AtomicBool,
    exit_notify: Arc<Notify>,
}

fn build_auth_provider(
    settings: &AppSettings,
    evt_tx: &broadcast::Sender<CoreEvent>,
) -> sourcetify_core::Result<SpotifyAuthProvider> {
    let mut auth_cfg = AuthConfig {
        client_id: settings.client_id.clone(),
        redirect_uri: settings.redirect_uri.clone(),
        ..AuthConfig::default()
    };

    if let Err(err) = auth_cfg.validated_redirect_target() {
        warn!(%err, "Invalid redirect_uri in settings; resetting to default loopback");
        emit(evt_tx, CoreEvent::Error(err));
        auth_cfg.redirect_uri = AuthConfig::default().redirect_uri;
    }

    match SpotifyAuthProvider::new(auth_cfg.clone()) {
        Ok(provider) => Ok(provider),
        Err(err) => {
            warn!(%err, "Invalid saved BYOA Client ID; clearing so onboarding can reconfigure");
            emit(evt_tx, CoreEvent::Error(err));
            auth_cfg.client_id = None;
            SpotifyAuthProvider::new(auth_cfg)
        }
    }
}

fn spawn_startup_restore(ctx: Arc<RuntimeContext>) {
    tokio::spawn(async move {
        if let Ok(cached_playlists) = ctx.cache.get_playlists().await
            && !cached_playlists.is_empty()
        {
            emit(&ctx.evt_tx, CoreEvent::PlaylistsLoaded(cached_playlists));
        }

        match ctx.auth.current_tokens().await {
            Ok(Some(_tokens)) => match ctx.api.me().await {
                Ok(profile) => {
                    if let Ok(token) = ctx.auth.get_valid_access_token().await {
                        let _ = ctx.engine.set_native_access_token(Some(token)).await;
                    }
                    emit(
                        &ctx.evt_tx,
                        CoreEvent::AuthStateChanged {
                            authenticated: true,
                            profile: Some(profile),
                        },
                    );
                    let _ = ctx.engine.poll_remote_state_quiet().await;
                }
                Err(SourcetifyError::Unauthorized(msg)) => {
                    debug!(%msg, "Persisted OAuth session expired or revoked");
                    emit(
                        &ctx.evt_tx,
                        CoreEvent::AuthStateChanged {
                            authenticated: false,
                            profile: None,
                        },
                    );
                }
                Err(err) => {
                    // Network may be offline at boot; allow local-first library browsing.
                    debug!(%err, "Startup /me check failed; continuing in local-first mode");
                    emit(
                        &ctx.evt_tx,
                        CoreEvent::AuthStateChanged {
                            authenticated: true,
                            profile: None,
                        },
                    );
                }
            },
            Ok(None) => {
                emit(
                    &ctx.evt_tx,
                    CoreEvent::AuthStateChanged {
                        authenticated: false,
                        profile: None,
                    },
                );
            }
            Err(err) => {
                emit(&ctx.evt_tx, CoreEvent::Error(err));
                emit(
                    &ctx.evt_tx,
                    CoreEvent::AuthStateChanged {
                        authenticated: false,
                        profile: None,
                    },
                );
            }
        }
    });
}

async fn dispatch_command(ctx: Arc<RuntimeContext>, cmd: UiCommand) {
    match cmd {
        // --- Authentication ---
        UiCommand::SetClientId(client_id) => {
            if let Err(err) = ctx.auth.set_client_id(client_id.clone()).await {
                emit(&ctx.evt_tx, CoreEvent::Error(err));
                return;
            }
            let updated = {
                let mut guard = ctx.settings.lock().await;
                guard.client_id = Some(client_id);
                guard.clone()
            };
            if let Err(err) = ctx.cache.save_settings(&updated).await {
                emit(&ctx.evt_tx, CoreEvent::Error(err));
            }
        }
        UiCommand::StartLogin => {
            handle_start_login(ctx).await;
        }
        UiCommand::CancelLogin => {
            ctx.auth.cancel_login();
            if let Some(handle) = ctx.login_task.lock().await.take() {
                handle.abort();
            }
        }
        UiCommand::Logout => {
            ctx.auth.cancel_login();
            if let Some(handle) = ctx.login_task.lock().await.take() {
                handle.abort();
            }
            let _ = ctx.engine.pause().await;
            let _ = ctx.engine.set_native_access_token(None).await;
            if let Err(err) = ctx.auth.logout().await {
                emit(&ctx.evt_tx, CoreEvent::Error(err));
                return;
            }
            emit(
                &ctx.evt_tx,
                CoreEvent::AuthStateChanged {
                    authenticated: false,
                    profile: None,
                },
            );
        }

        // --- Playback & Audio ---
        UiCommand::PlayTrack { track, context_uri } => {
            tokio::spawn(async move {
                if let Err(err) = ctx.engine.play_track(track, context_uri).await {
                    emit(&ctx.evt_tx, CoreEvent::Error(err));
                }
            });
        }
        UiCommand::PlayTracks {
            tracks,
            start_index,
            context_uri,
        } => {
            tokio::spawn(async move {
                if let Err(err) = ctx
                    .engine
                    .play_tracks(tracks, start_index, context_uri)
                    .await
                {
                    emit(&ctx.evt_tx, CoreEvent::Error(err));
                }
            });
        }
        UiCommand::PlayContext {
            context_uri,
            offset_index,
        } => {
            tokio::spawn(async move {
                if let Err(err) = ctx.engine.play_context(context_uri, offset_index).await {
                    emit(&ctx.evt_tx, CoreEvent::Error(err));
                }
            });
        }
        UiCommand::Pause => {
            tokio::spawn(async move {
                if let Err(err) = ctx.engine.pause().await {
                    emit(&ctx.evt_tx, CoreEvent::Error(err));
                }
            });
        }
        UiCommand::Resume => {
            tokio::spawn(async move {
                if let Err(err) = ctx.engine.resume().await {
                    emit(&ctx.evt_tx, CoreEvent::Error(err));
                }
            });
        }
        UiCommand::TogglePlayPause => {
            tokio::spawn(async move {
                let res = if ctx.engine.current_state().is_playing {
                    ctx.engine.pause().await
                } else {
                    ctx.engine.resume().await
                };
                if let Err(err) = res {
                    emit(&ctx.evt_tx, CoreEvent::Error(err));
                }
            });
        }
        UiCommand::NextTrack => {
            tokio::spawn(async move {
                if let Err(err) = ctx.engine.next().await {
                    emit(&ctx.evt_tx, CoreEvent::Error(err));
                }
            });
        }
        UiCommand::PreviousTrack => {
            tokio::spawn(async move {
                if let Err(err) = ctx.engine.previous().await {
                    emit(&ctx.evt_tx, CoreEvent::Error(err));
                }
            });
        }
        UiCommand::SeekMs(position_ms) => {
            tokio::spawn(async move {
                if let Err(err) = ctx.engine.seek(position_ms).await {
                    emit(&ctx.evt_tx, CoreEvent::Error(err));
                }
            });
        }
        UiCommand::SetVolume(volume_percent) => {
            tokio::spawn(async move {
                if let Err(err) = ctx.engine.set_volume(volume_percent).await {
                    emit(&ctx.evt_tx, CoreEvent::Error(err));
                }
            });
        }
        UiCommand::ToggleMute => {
            tokio::spawn(async move {
                let next_muted = !ctx.engine.current_state().muted;
                if let Err(err) = ctx.engine.set_muted(next_muted).await {
                    emit(&ctx.evt_tx, CoreEvent::Error(err));
                }
            });
        }
        UiCommand::SetShuffle(shuffle) => {
            tokio::spawn(async move {
                if let Err(err) = ctx.engine.set_shuffle(shuffle).await {
                    emit(&ctx.evt_tx, CoreEvent::Error(err));
                }
            });
        }
        UiCommand::SetRepeat(mode) => {
            tokio::spawn(async move {
                if let Err(err) = ctx.engine.set_repeat(mode).await {
                    emit(&ctx.evt_tx, CoreEvent::Error(err));
                }
            });
        }
        UiCommand::AddToQueue(track) => {
            tokio::spawn(async move {
                if let Err(err) = ctx.engine.add_to_queue(track).await {
                    emit(&ctx.evt_tx, CoreEvent::Error(err));
                }
            });
        }
        UiCommand::RefreshDevices => {
            tokio::spawn(async move {
                if let Err(err) = ctx.engine.refresh_devices().await {
                    emit(&ctx.evt_tx, CoreEvent::Error(err));
                }
            });
        }
        UiCommand::TransferPlayback {
            device_id,
            force_play,
        } => {
            tokio::spawn(async move {
                if let Err(err) = ctx.engine.transfer_playback(device_id, force_play).await {
                    emit(&ctx.evt_tx, CoreEvent::Error(err));
                }
            });
        }
        UiCommand::SetAudioBackend(backend) => {
            tokio::spawn(async move {
                if let Err(err) = ctx.engine.switch_backend(backend).await {
                    emit(&ctx.evt_tx, CoreEvent::Error(err));
                }
            });
        }
        UiCommand::SetAudioQuality(quality) => {
            tokio::spawn(async move {
                if let Err(err) = ctx.engine.set_quality(quality).await {
                    emit(&ctx.evt_tx, CoreEvent::Error(err));
                }
            });
        }

        // --- Library, Catalog & Instant Search ---
        UiCommand::LoadHome | UiCommand::LoadPlaylists => {
            tokio::spawn(async move {
                handle_load_playlists(&ctx).await;
            });
        }
        UiCommand::LoadPlaylistTracks {
            playlist_id,
            offset,
            limit,
        } => {
            tokio::spawn(async move {
                handle_load_playlist_tracks(&ctx, &playlist_id, offset, limit).await;
            });
        }
        UiCommand::LoadLikedTracks { offset, limit } => {
            tokio::spawn(async move {
                handle_load_liked_tracks(&ctx, offset, limit).await;
            });
        }
        UiCommand::LoadAlbum(album_id) => {
            tokio::spawn(async move {
                handle_load_album(&ctx, &album_id).await;
            });
        }
        UiCommand::LoadArtist(artist_id) => {
            tokio::spawn(async move {
                handle_load_artist(&ctx, &artist_id).await;
            });
        }
        UiCommand::Search { query, limit } => {
            let search_gen = ctx.search_generation.fetch_add(1, Ordering::SeqCst) + 1;
            tokio::spawn(async move {
                handle_search(&ctx, query, limit, search_gen).await;
            });
        }
        UiCommand::SetTrackSaved { track_id, saved } => {
            tokio::spawn(async move {
                let ids = std::slice::from_ref(&track_id);
                let res = if saved {
                    ctx.api.save_tracks(ids).await
                } else {
                    ctx.api.remove_saved_tracks(ids).await
                };
                match res {
                    Ok(()) => {
                        emit(&ctx.evt_tx, CoreEvent::TrackSavedStatus { track_id, saved });
                    }
                    Err(err) => {
                        // Revert optimistic UI heart toggle on failure.
                        emit(
                            &ctx.evt_tx,
                            CoreEvent::TrackSavedStatus {
                                track_id,
                                saved: !saved,
                            },
                        );
                        emit(&ctx.evt_tx, CoreEvent::Error(err));
                    }
                }
            });
        }

        // --- Artwork, Cache & Settings ---
        UiCommand::RequestArtwork { url } => {
            tokio::spawn(async move {
                handle_request_artwork(&ctx, url).await;
            });
        }
        UiCommand::LoadSettings => {
            tokio::spawn(async move {
                match ctx.cache.load_settings().await {
                    Ok(loaded) => {
                        *ctx.settings.lock().await = loaded.clone();
                        emit(&ctx.evt_tx, CoreEvent::SettingsLoaded(loaded));
                    }
                    Err(err) => emit(&ctx.evt_tx, CoreEvent::Error(err)),
                }
            });
        }
        UiCommand::UpdateSettings(new_settings) => {
            tokio::spawn(async move {
                let prev = {
                    let mut guard = ctx.settings.lock().await;
                    let prev = guard.clone();
                    *guard = new_settings.clone();
                    prev
                };

                if let Err(err) = ctx.cache.save_settings(&new_settings).await {
                    emit(&ctx.evt_tx, CoreEvent::Error(err));
                }

                if new_settings.client_id != prev.client_id
                    && let Some(ref cid) = new_settings.client_id
                    && let Err(err) = ctx.auth.set_client_id(cid.clone()).await
                {
                    emit(&ctx.evt_tx, CoreEvent::Error(err));
                }

                if new_settings.preferred_backend != prev.preferred_backend
                    && let Err(err) = ctx
                        .engine
                        .switch_backend(new_settings.preferred_backend)
                        .await
                {
                    emit(&ctx.evt_tx, CoreEvent::Error(err));
                }

                if new_settings.audio_quality != prev.audio_quality
                    && let Err(err) = ctx.engine.set_quality(new_settings.audio_quality).await
                {
                    emit(&ctx.evt_tx, CoreEvent::Error(err));
                }
            });
        }
        UiCommand::ClearCache => {
            tokio::spawn(async move {
                match ctx.cache.clear_cache().await {
                    Ok(()) => emit(&ctx.evt_tx, CoreEvent::CacheCleared),
                    Err(err) => emit(&ctx.evt_tx, CoreEvent::Error(err)),
                }
            });
        }
        UiCommand::OpenExternalUrl(url) => {
            tokio::spawn(async move {
                handle_open_external_url(&ctx, url).await;
            });
        }
        UiCommand::LoadDemoLibrary => {
            tokio::spawn(async move {
                handle_load_demo_library(&ctx).await;
            });
        }
        UiCommand::CheckForUpdates => {
            tokio::spawn(async move {
                handle_check_for_updates(&ctx).await;
            });
        }
        UiCommand::DownloadUpdate(info) => {
            tokio::spawn(async move {
                handle_download_update(&ctx, info).await;
            });
        }
        UiCommand::InstallUpdate(installer_path) => {
            tokio::spawn(async move {
                handle_install_update(&ctx, installer_path).await;
            });
        }
        UiCommand::Shutdown => {}
    }
}

async fn handle_start_login(ctx: Arc<RuntimeContext>) {
    ctx.auth.cancel_login();
    if let Some(prev) = ctx.login_task.lock().await.take() {
        prev.abort();
        let _ = prev.await;
    }

    let challenge = match ctx.auth.begin_pkce_login().await {
        Ok(challenge) => challenge,
        Err(err) => {
            emit(&ctx.evt_tx, CoreEvent::Error(err));
            return;
        }
    };

    let authorize_url = challenge.authorize_url.clone();
    emit(
        &ctx.evt_tx,
        CoreEvent::LoginChallengeReady {
            authorize_url: authorize_url.clone(),
        },
    );

    let evt_tx_browser = ctx.evt_tx.clone();
    tokio::task::spawn_blocking(move || {
        if let Err(err) = open::that(&authorize_url) {
            warn!(%err, "Failed to launch system browser for Spotify OAuth login");
            emit(
                &evt_tx_browser,
                CoreEvent::Notification {
                    level: NotificationLevel::Warning,
                    title: String::from("Open Browser Manually"),
                    message: format!(
                        "Could not open default browser automatically ({err}). Copy the authorize URL from the login dialog."
                    ),
                },
            );
        }
    });

    let ctx_login = Arc::clone(&ctx);
    let task_handle = tokio::spawn(async move {
        match ctx_login.auth.complete_pkce_login(&challenge).await {
            Ok(tokens) => {
                // Signed in: stop forcing global offline demo mode so real playback is not hijacked.
                if ctx_login.demo_loaded.load(Ordering::Relaxed) {
                    let _ = ctx_login.engine.enable_demo_mode(false).await;
                }
                let _ = ctx_login
                    .engine
                    .set_native_access_token(Some(tokens.access_token))
                    .await;
                let profile = ctx_login.api.me().await.ok();
                emit(
                    &ctx_login.evt_tx,
                    CoreEvent::AuthStateChanged {
                        authenticated: true,
                        profile,
                    },
                );
                emit(
                    &ctx_login.evt_tx,
                    CoreEvent::Notification {
                        level: NotificationLevel::Success,
                        title: String::from("Signed In"),
                        message: String::from("Connected to your Spotify account."),
                    },
                );
            }
            Err(err) => {
                emit(&ctx_login.evt_tx, CoreEvent::Error(err));
            }
        }
    });

    *ctx.login_task.lock().await = Some(task_handle);
}

async fn handle_load_playlists(ctx: &RuntimeContext) {
    if let Ok(cached) = ctx.cache.get_playlists().await
        && !cached.is_empty()
    {
        emit(&ctx.evt_tx, CoreEvent::PlaylistsLoaded(cached));
    }

    if ctx.auth.current_tokens().await.ok().flatten().is_none() {
        return;
    }

    match ctx.api.all_my_playlists().await {
        Ok(mut live) => {
            if let Err(err) = ctx.cache.upsert_playlists(&live).await {
                debug!(%err, "Failed to cache playlists");
            }
            // Keep the offline Stress Demo playlist pinned at the top once it was loaded.
            if ctx.demo_loaded.load(Ordering::Relaxed) {
                live.insert(0, demo::demo_playlist());
            }
            emit(&ctx.evt_tx, CoreEvent::PlaylistsLoaded(live));
        }
        Err(err) => emit(&ctx.evt_tx, CoreEvent::Error(err)),
    }
}

/// Generates the deterministic 10,000-track offline Stress Demo, caches it in SQLite, and
/// surfaces it in the sidebar. Playback of `sourcetify:demo:` URIs is handled fully offline by
/// the audio engine.
async fn handle_load_demo_library(ctx: &RuntimeContext) {
    let tracks = tokio::task::spawn_blocking(|| demo::build_demo_tracks(demo::DEMO_TRACK_COUNT))
        .await
        .unwrap_or_default();
    let playlist = demo::demo_playlist();

    if let Err(err) = ctx
        .cache
        .upsert_playlists(std::slice::from_ref(&playlist))
        .await
    {
        emit(&ctx.evt_tx, CoreEvent::Error(err));
        return;
    }
    if let Err(err) = ctx
        .cache
        .upsert_playlist_tracks(demo::DEMO_PLAYLIST_ID, &tracks)
        .await
    {
        emit(&ctx.evt_tx, CoreEvent::Error(err));
        return;
    }
    ctx.demo_loaded.store(true, Ordering::Relaxed);

    // While signed out, force fully-offline demo playback; once signed in, `sourcetify:demo:`
    // URIs are still routed offline by the engine without hijacking real Spotify playback.
    let signed_in = ctx.auth.current_tokens().await.ok().flatten().is_some();
    if let Err(err) = ctx.engine.enable_demo_mode(!signed_in).await {
        debug!(%err, "Failed to toggle audio engine demo mode");
    }

    let mut playlists = ctx.cache.get_playlists().await.unwrap_or_default();
    if !playlists.iter().any(|p| p.id == demo::DEMO_PLAYLIST_ID) {
        playlists.insert(0, playlist);
    }
    emit(&ctx.evt_tx, CoreEvent::PlaylistsLoaded(playlists));
    emit(
        &ctx.evt_tx,
        CoreEvent::Notification {
            level: NotificationLevel::Success,
            title: String::from("Stress Demo Loaded"),
            message: format!(
                "{} offline tracks ready in the sidebar playlist '10,000-Track 120fps Stress Demo'.",
                demo::DEMO_TRACK_COUNT
            ),
        },
    );
}

/// Opens an `http(s)` URL in the default browser without blocking the runtime.
async fn handle_open_external_url(ctx: &RuntimeContext, url: String) {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        debug!(%url, "Ignoring non-http(s) external URL");
        return;
    }
    let evt_tx = ctx.evt_tx.clone();
    let _ = tokio::task::spawn_blocking(move || {
        if let Err(err) = open::that(&url) {
            warn!(%err, "Failed to open external URL in system browser");
            emit(
                &evt_tx,
                CoreEvent::Notification {
                    level: NotificationLevel::Warning,
                    title: String::from("Could Not Open Browser"),
                    message: format!("Open this link manually: {url}"),
                },
            );
        }
    })
    .await;
}

async fn handle_load_playlist_tracks(
    ctx: &RuntimeContext,
    playlist_id: &str,
    offset: u32,
    limit: u32,
) {
    let mut served_cached = false;
    // Offline playlists (signed out, or the synthetic Stress Demo) are served purely from SQLite.
    let cache_only = playlist_id == demo::DEMO_PLAYLIST_ID
        || ctx.auth.current_tokens().await.ok().flatten().is_none();

    if (offset == 0 || cache_only)
        && let Ok(cached) = ctx
            .cache
            .get_playlist_tracks(playlist_id, limit, offset)
            .await
        && !cached.items.is_empty()
    {
        served_cached = true;
        emit(
            &ctx.evt_tx,
            CoreEvent::PlaylistTracksLoaded {
                playlist_id: playlist_id.to_owned(),
                page: cached,
            },
        );
    }

    if cache_only {
        return;
    }

    match ctx.api.playlist_tracks(playlist_id, limit, offset).await {
        Ok(live) => {
            if offset == 0
                && let Err(err) = ctx
                    .cache
                    .upsert_playlist_tracks(playlist_id, &live.items)
                    .await
            {
                debug!(%err, playlist_id, "Failed to cache playlist tracks");
            }
            emit(
                &ctx.evt_tx,
                CoreEvent::PlaylistTracksLoaded {
                    playlist_id: playlist_id.to_owned(),
                    page: live,
                },
            );
        }
        Err(err) => {
            if offset > 0
                && let Ok(cached) = ctx
                    .cache
                    .get_playlist_tracks(playlist_id, limit, offset)
                    .await
                && !cached.items.is_empty()
            {
                emit(
                    &ctx.evt_tx,
                    CoreEvent::PlaylistTracksLoaded {
                        playlist_id: playlist_id.to_owned(),
                        page: cached,
                    },
                );
                return;
            }
            if !served_cached {
                emit(&ctx.evt_tx, CoreEvent::Error(err));
            }
        }
    }
}

async fn handle_load_liked_tracks(ctx: &RuntimeContext, offset: u32, limit: u32) {
    let mut served_cached = false;
    if offset == 0
        && let Ok(cached) = ctx.cache.get_liked_tracks(limit, 0).await
        && !cached.items.is_empty()
    {
        served_cached = true;
        emit(&ctx.evt_tx, CoreEvent::LikedTracksLoaded(cached));
    }

    if ctx.auth.current_tokens().await.ok().flatten().is_none() {
        return;
    }

    match ctx.api.saved_tracks(limit, offset).await {
        Ok(live) => {
            if offset == 0
                && let Err(err) = ctx.cache.upsert_liked_tracks(&live.items).await
            {
                debug!(%err, "Failed to cache liked tracks");
            }
            emit(&ctx.evt_tx, CoreEvent::LikedTracksLoaded(live));
        }
        Err(err) => {
            if offset > 0
                && let Ok(cached) = ctx.cache.get_liked_tracks(limit, offset).await
                && !cached.items.is_empty()
            {
                emit(&ctx.evt_tx, CoreEvent::LikedTracksLoaded(cached));
                return;
            }
            if !served_cached {
                emit(&ctx.evt_tx, CoreEvent::Error(err));
            }
        }
    }
}

async fn handle_load_album(ctx: &RuntimeContext, album_id: &str) {
    let mut served_cached = false;
    if let Ok(Some(cached)) = ctx.cache.get_album(album_id).await {
        served_cached = true;
        emit(&ctx.evt_tx, CoreEvent::AlbumLoaded(cached));
    }

    if ctx.auth.current_tokens().await.ok().flatten().is_none() {
        return;
    }

    match ctx.api.album(album_id).await {
        Ok(live) => {
            if let Err(err) = ctx.cache.upsert_album(&live).await {
                debug!(%err, album_id, "Failed to cache album");
            }
            emit(&ctx.evt_tx, CoreEvent::AlbumLoaded(live));
        }
        Err(err) => {
            if !served_cached {
                emit(&ctx.evt_tx, CoreEvent::Error(err));
            }
        }
    }
}

async fn handle_load_artist(ctx: &RuntimeContext, artist_id: &str) {
    if ctx.auth.current_tokens().await.ok().flatten().is_none() {
        return;
    }

    let res = tokio::try_join!(
        ctx.api.artist(artist_id),
        ctx.api.artist_top_tracks(artist_id, None),
        ctx.api.artist_albums(artist_id, 50, 0),
    );

    match res {
        Ok((artist, top_tracks, albums)) => {
            emit(
                &ctx.evt_tx,
                CoreEvent::ArtistLoaded {
                    artist,
                    top_tracks,
                    albums: albums.items,
                },
            );
        }
        Err(err) => emit(&ctx.evt_tx, CoreEvent::Error(err)),
    }
}

async fn handle_search(ctx: &RuntimeContext, query: String, limit: u32, generation: u64) {
    if let Ok(local) = ctx.cache.search_local(&query, limit).await {
        emit(&ctx.evt_tx, CoreEvent::SearchResultsReady(local));
    }

    if query.trim().is_empty() || ctx.auth.current_tokens().await.ok().flatten().is_none() {
        return;
    }

    tokio::time::sleep(Duration::from_millis(REMOTE_SEARCH_DEBOUNCE_MS)).await;
    if ctx.search_generation.load(Ordering::SeqCst) != generation {
        return;
    }

    match ctx.api.search(&query, limit, 0).await {
        Ok(live) => {
            if ctx.search_generation.load(Ordering::SeqCst) == generation {
                emit(&ctx.evt_tx, CoreEvent::SearchResultsReady(live));
            }
        }
        Err(err) => debug!(%err, "Remote search failed; local cache results remain visible"),
    }
}

async fn handle_request_artwork(ctx: &RuntimeContext, url: String) {
    {
        let mut guard = ctx.artwork_in_flight.lock().await;
        if !guard.insert(url.clone()) {
            return;
        }
    }

    struct InFlightGuard<'a> {
        set: &'a Mutex<HashSet<String>>,
        url: String,
    }
    impl Drop for InFlightGuard<'_> {
        fn drop(&mut self) {
            if let Ok(mut guard) = self.set.try_lock() {
                guard.remove(&self.url);
            }
        }
    }
    let _in_flight_guard = InFlightGuard {
        set: &ctx.artwork_in_flight,
        url: url.clone(),
    };

    if let Ok(Some(cached)) = ctx.cache.get_artwork(&url).await {
        emit(
            &ctx.evt_tx,
            CoreEvent::ArtworkReady {
                url,
                bytes: cached.bytes,
                dominant_rgb: cached.dominant_rgb,
            },
        );
        return;
    }

    let Ok(_permit) = ctx.artwork_semaphore.acquire().await else {
        return;
    };

    match ctx.api.fetch_artwork_bytes(&url).await {
        Ok(bytes) => match ctx.cache.put_artwork(&url, bytes, None).await {
            Ok(stored) => {
                emit(
                    &ctx.evt_tx,
                    CoreEvent::ArtworkReady {
                        url,
                        bytes: stored.bytes,
                        dominant_rgb: stored.dominant_rgb,
                    },
                );
            }
            Err(err) => debug!(%err, url, "Failed to store fetched artwork"),
        },
        Err(err) => debug!(%err, url, "Failed to fetch artwork bytes"),
    }
}

fn spawn_startup_update_check(ctx: Arc<RuntimeContext>) {
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(2)).await;
        match sourcetify_updater::check_latest_release(
            env!("CARGO_PKG_VERSION"),
            sourcetify_updater::DEFAULT_GITHUB_REPO,
        )
        .await
        {
            Ok(status) => {
                emit(&ctx.evt_tx, CoreEvent::UpdateStatusChanged(status));
            }
            Err(err) => {
                debug!(%err, "Background startup update check skipped");
            }
        }
    });
}

async fn handle_check_for_updates(ctx: &RuntimeContext) {
    emit(
        &ctx.evt_tx,
        CoreEvent::UpdateStatusChanged(UpdateStatus::Checking),
    );
    match sourcetify_updater::check_latest_release(
        env!("CARGO_PKG_VERSION"),
        sourcetify_updater::DEFAULT_GITHUB_REPO,
    )
    .await
    {
        Ok(status) => emit(&ctx.evt_tx, CoreEvent::UpdateStatusChanged(status)),
        Err(err) => {
            emit(
                &ctx.evt_tx,
                CoreEvent::UpdateStatusChanged(UpdateStatus::Error(err.to_string())),
            );
        }
    }
}

async fn handle_download_update(ctx: &RuntimeContext, info: UpdateInfo) {
    emit(
        &ctx.evt_tx,
        CoreEvent::UpdateStatusChanged(UpdateStatus::Downloading {
            info: info.clone(),
            progress_percent: 0,
        }),
    );

    let dest_dir = updates_download_dir();
    let evt_tx = ctx.evt_tx.clone();
    let progress_info = info.clone();
    let res = sourcetify_updater::download_update(&info, &dest_dir, move |progress_percent| {
        emit(
            &evt_tx,
            CoreEvent::UpdateStatusChanged(UpdateStatus::Downloading {
                info: progress_info.clone(),
                progress_percent,
            }),
        );
    })
    .await;

    match res {
        Ok(path) => emit(
            &ctx.evt_tx,
            CoreEvent::UpdateStatusChanged(UpdateStatus::ReadyToInstall {
                info,
                installer_path: path.display().to_string(),
            }),
        ),
        Err(err) => emit(
            &ctx.evt_tx,
            CoreEvent::UpdateStatusChanged(UpdateStatus::Error(err.to_string())),
        ),
    }
}

async fn handle_install_update(ctx: &RuntimeContext, installer_path: String) {
    let path_for_spawn = PathBuf::from(&installer_path);
    let launch_res =
        tokio::task::spawn_blocking(move || sourcetify_updater::launch_installer(&path_for_spawn))
            .await
            .map_err(|err| SourcetifyError::Internal(err.to_string()));

    match launch_res {
        Ok(Ok(())) => {
            emit(
                &ctx.evt_tx,
                CoreEvent::Notification {
                    level: NotificationLevel::Info,
                    title: String::from("Installing Update"),
                    message: String::from(
                        "Sourcetify is closing to apply the update and relaunch...",
                    ),
                },
            );
            ctx.auth.cancel_login();
            if let Some(handle) = ctx.login_task.lock().await.take() {
                handle.abort();
            }
            let _ = ctx.engine.shutdown().await;
            ctx.exit_notify.notify_one();
        }
        Ok(Err(err)) | Err(err) => {
            emit(
                &ctx.evt_tx,
                CoreEvent::UpdateStatusChanged(UpdateStatus::Error(err.to_string())),
            );
        }
    }
}

fn updates_download_dir() -> PathBuf {
    StoragePaths::default_paths()
        .artwork_dir
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("updates")
}

fn emit(evt_tx: &broadcast::Sender<CoreEvent>, event: CoreEvent) {
    // Ignore SendError when no UI subscriber is currently attached.
    let _ = evt_tx.send(event);
}

#[cfg(test)]
mod tests {
    use super::*;
    use sourcetify_core::{AudioBackendKind, create_core_channels, try_send_command};
    use std::path::PathBuf;
    use std::sync::atomic::AtomicU64;

    static TEST_COUNTER: AtomicU64 = AtomicU64::new(1);

    fn temp_dir(label: &str) -> PathBuf {
        let id = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "sourcetify_rt_test_{label}_{}_{id}",
            std::process::id()
        ))
    }

    #[tokio::test]
    async fn runtime_actor_loads_offline_10k_demo_library_and_pages_tracks() {
        let root = temp_dir("demo");
        let paths = StoragePaths::in_dir(&root);
        let (cmd_tx, cmd_rx, evt_tx) = create_core_channels();
        let mut evt_rx = evt_tx.subscribe();
        let exit_notify = Arc::new(Notify::new());
        let actor_handle = tokio::spawn(run_actor(cmd_rx, evt_tx, Some(paths), exit_notify));

        try_send_command(&cmd_tx, UiCommand::LoadDemoLibrary).unwrap();

        let mut demo_in_sidebar = false;
        let deadline = tokio::time::Instant::now() + Duration::from_secs(20);
        while !demo_in_sidebar && tokio::time::Instant::now() < deadline {
            if let Ok(Ok(CoreEvent::PlaylistsLoaded(playlists))) =
                tokio::time::timeout(Duration::from_millis(500), evt_rx.recv()).await
            {
                demo_in_sidebar = playlists.iter().any(|p| {
                    p.id == demo::DEMO_PLAYLIST_ID
                        && p.total_tracks as usize == demo::DEMO_TRACK_COUNT
                });
            }
        }
        assert!(demo_in_sidebar, "expected demo playlist in PlaylistsLoaded");

        try_send_command(
            &cmd_tx,
            UiCommand::LoadPlaylistTracks {
                playlist_id: demo::DEMO_PLAYLIST_ID.to_owned(),
                offset: 9_950,
                limit: 100,
            },
        )
        .unwrap();

        let mut last_page = None;
        let page_deadline = tokio::time::Instant::now() + Duration::from_secs(5);
        while last_page.is_none() && tokio::time::Instant::now() < page_deadline {
            if let Ok(Ok(CoreEvent::PlaylistTracksLoaded { page, .. })) =
                tokio::time::timeout(Duration::from_millis(500), evt_rx.recv()).await
            {
                last_page = Some(page);
            }
        }
        let page = last_page.expect("expected cached demo page");
        assert_eq!(page.total as usize, demo::DEMO_TRACK_COUNT);
        assert_eq!(page.items.len(), 50);
        assert!(!page.has_next);

        try_send_command(&cmd_tx, UiCommand::Shutdown).unwrap();
        let _ = tokio::time::timeout(Duration::from_secs(3), actor_handle).await;
        let _ = std::fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn runtime_actor_loads_updates_settings_and_shuts_down() {
        let root = temp_dir("lifecycle");
        let paths = StoragePaths::in_dir(&root);
        let (cmd_tx, cmd_rx, evt_tx) = create_core_channels();
        let mut evt_rx = evt_tx.subscribe();

        let exit_notify = Arc::new(Notify::new());
        let actor_handle =
            tokio::spawn(run_actor(cmd_rx, evt_tx, Some(paths.clone()), exit_notify));

        let mut saw_settings = false;
        let mut saw_auth = false;
        let deadline = tokio::time::Instant::now() + Duration::from_secs(3);
        while !(saw_settings && saw_auth) && tokio::time::Instant::now() < deadline {
            if let Ok(Ok(evt)) =
                tokio::time::timeout(Duration::from_millis(500), evt_rx.recv()).await
            {
                match evt {
                    CoreEvent::SettingsLoaded(_) => saw_settings = true,
                    CoreEvent::AuthStateChanged { authenticated, .. } => {
                        assert!(!authenticated);
                        saw_auth = true;
                    }
                    _ => {}
                }
            }
        }
        assert!(saw_settings, "expected startup SettingsLoaded");
        assert!(saw_auth, "expected startup AuthStateChanged");

        let updated = AppSettings {
            preferred_backend: AudioBackendKind::SpotifyConnect,
            reduced_motion: true,
            pinned_playlist_ids: vec!["pl_pin".into()],
            ..AppSettings::default()
        };
        try_send_command(&cmd_tx, UiCommand::UpdateSettings(updated.clone())).unwrap();
        try_send_command(&cmd_tx, UiCommand::ClearCache).unwrap();

        let mut saw_cleared = false;
        let clear_deadline = tokio::time::Instant::now() + Duration::from_secs(3);
        while !saw_cleared && tokio::time::Instant::now() < clear_deadline {
            if let Ok(Ok(CoreEvent::CacheCleared)) =
                tokio::time::timeout(Duration::from_millis(500), evt_rx.recv()).await
            {
                saw_cleared = true;
            }
        }
        assert!(saw_cleared, "expected CacheCleared event");

        try_send_command(&cmd_tx, UiCommand::Shutdown).unwrap();
        tokio::time::timeout(Duration::from_secs(3), actor_handle)
            .await
            .expect("actor shuts down cleanly")
            .expect("actor join ok");

        let cache = SourcetifyCache::open(paths).unwrap();
        assert_eq!(cache.load_settings().await.unwrap(), updated);

        drop(cache);
        let _ = std::fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn runtime_actor_reports_error_when_installer_path_is_missing() {
        let root = temp_dir("missing_installer");
        let paths = StoragePaths::in_dir(&root);
        let (cmd_tx, cmd_rx, evt_tx) = create_core_channels();
        let mut evt_rx = evt_tx.subscribe();
        let exit_notify = Arc::new(Notify::new());

        let actor_handle = tokio::spawn(run_actor(
            cmd_rx,
            evt_tx,
            Some(paths),
            Arc::clone(&exit_notify),
        ));

        let missing = root.join("nonexistent-setup.exe");
        try_send_command(
            &cmd_tx,
            UiCommand::InstallUpdate(missing.display().to_string()),
        )
        .unwrap();

        let mut saw_error = false;
        let deadline = tokio::time::Instant::now() + Duration::from_secs(3);
        while !saw_error && tokio::time::Instant::now() < deadline {
            if let Ok(Ok(CoreEvent::UpdateStatusChanged(UpdateStatus::Error(_)))) =
                tokio::time::timeout(Duration::from_millis(500), evt_rx.recv()).await
            {
                saw_error = true;
            }
        }
        assert!(
            saw_error,
            "expected UpdateStatus::Error for missing installer"
        );

        try_send_command(&cmd_tx, UiCommand::Shutdown).unwrap();
        let _ = tokio::time::timeout(Duration::from_secs(3), actor_handle).await;
        let _ = std::fs::remove_dir_all(root);
    }
}
