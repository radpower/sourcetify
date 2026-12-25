//! Native Rust Liquid Glass Spotify Premium player (`sourcetify-player`).

pub mod auth;
pub mod dsp;
pub mod engine;
pub mod spotify_api;
pub mod vibrancy;

use tauri::{Manager, State};
use tracing_subscriber::EnvFilter;

use crate::auth::{AuthManager, AuthStartInfo, AuthStatus};
use crate::dsp::EqState;
use crate::engine::{PlaybackSnapshot, PlayerEngine};
use crate::spotify_api::{HomeFeed, LyricsResult, TrackItem};

#[derive(Clone, Default)]
struct PlayerRuntime {
    auth: AuthManager,
    engine: PlayerEngine,
}

#[tauri::command]
fn player_get_auth_status(runtime: State<'_, PlayerRuntime>) -> AuthStatus {
    runtime.auth.status()
}

#[tauri::command]
async fn player_start_oauth(
    runtime: State<'_, PlayerRuntime>,
    client_id: String,
) -> Result<AuthStartInfo, String> {
    let info = runtime.auth.begin_pkce(&client_id)?;
    let _ = open::that(&info.authorize_url);

    // Spawn automatic loopback callback listener so the user doesn't have to paste the code manually.
    let auth = runtime.auth.clone();
    let engine = runtime.engine.clone();
    tokio::spawn(async move {
        if let Ok(token) = auth.wait_for_loopback_callback().await {
            let _ = engine.connect_with_access_token(token).await;
        }
    });

    Ok(info)
}

#[tauri::command]
async fn player_submit_auth_code(
    runtime: State<'_, PlayerRuntime>,
    code_or_url: String,
) -> Result<AuthStatus, String> {
    let token = runtime.auth.exchange_manual_code(&code_or_url).await?;
    let _ = runtime.engine.connect_with_access_token(token).await;
    Ok(runtime.auth.status())
}

#[tauri::command]
fn player_start_zeroconf(
    runtime: State<'_, PlayerRuntime>,
    client_id: Option<String>,
) -> Result<(), String> {
    runtime
        .engine
        .start_zeroconf_discovery(client_id.unwrap_or_default())
}

#[tauri::command]
fn player_sign_out(runtime: State<'_, PlayerRuntime>) -> Result<AuthStatus, String> {
    runtime.engine.disconnect();
    runtime.auth.sign_out()?;
    Ok(runtime.auth.status())
}

#[tauri::command]
async fn player_get_home_feed(runtime: State<'_, PlayerRuntime>) -> Result<HomeFeed, String> {
    let token = runtime.auth.get_valid_access_token().await?;
    if !runtime.engine.snapshot().session_ready {
        let _ = runtime
            .engine
            .connect_with_access_token(token.clone())
            .await;
    }
    spotify_api::fetch_home_feed(&token).await
}

#[tauri::command]
async fn player_search(
    runtime: State<'_, PlayerRuntime>,
    query: String,
) -> Result<Vec<TrackItem>, String> {
    let token = runtime.auth.get_valid_access_token().await?;
    spotify_api::search_tracks(&token, &query).await
}

#[tauri::command]
async fn player_get_liked(runtime: State<'_, PlayerRuntime>) -> Result<Vec<TrackItem>, String> {
    let token = runtime.auth.get_valid_access_token().await?;
    spotify_api::fetch_liked_tracks(&token).await
}

#[tauri::command]
async fn player_get_playlist(
    runtime: State<'_, PlayerRuntime>,
    playlist_id: String,
) -> Result<Vec<TrackItem>, String> {
    let token = runtime.auth.get_valid_access_token().await?;
    spotify_api::fetch_playlist_tracks(&token, &playlist_id).await
}

#[tauri::command]
async fn player_get_lyrics(
    title: String,
    artist: String,
    duration_sec: u64,
) -> Result<LyricsResult, String> {
    spotify_api::fetch_synced_lyrics(&title, &artist, duration_sec).await
}

#[tauri::command]
fn player_play_queue(
    runtime: State<'_, PlayerRuntime>,
    tracks: Vec<TrackItem>,
    start_index: usize,
) -> Result<(), String> {
    runtime.engine.play_queue(tracks, start_index)
}

#[tauri::command]
fn player_toggle_pause(runtime: State<'_, PlayerRuntime>) -> Result<(), String> {
    runtime.engine.toggle_pause()
}

#[tauri::command]
fn player_next(runtime: State<'_, PlayerRuntime>) -> Result<(), String> {
    runtime.engine.next_track()
}

#[tauri::command]
fn player_prev(runtime: State<'_, PlayerRuntime>) -> Result<(), String> {
    runtime.engine.prev_track()
}

#[tauri::command]
fn player_seek(runtime: State<'_, PlayerRuntime>, position_ms: u64) -> Result<(), String> {
    runtime.engine.seek_ms(position_ms)
}

#[tauri::command]
fn player_set_volume(runtime: State<'_, PlayerRuntime>, volume: u8) -> Result<(), String> {
    runtime.engine.set_volume(volume)
}

#[tauri::command]
fn player_set_shuffle(runtime: State<'_, PlayerRuntime>, enabled: bool) {
    runtime.engine.set_shuffle(enabled);
}

#[tauri::command]
fn player_set_repeat(runtime: State<'_, PlayerRuntime>, enabled: bool) {
    runtime.engine.set_repeat(enabled);
}

#[tauri::command]
fn player_get_snapshot(runtime: State<'_, PlayerRuntime>) -> PlaybackSnapshot {
    runtime.engine.snapshot()
}

#[tauri::command]
fn player_get_eq(runtime: State<'_, PlayerRuntime>) -> EqState {
    runtime.engine.dsp.get_eq()
}

#[tauri::command]
fn player_set_eq(runtime: State<'_, PlayerRuntime>, eq: EqState) -> EqState {
    runtime.engine.dsp.set_eq(eq)
}

#[tauri::command]
fn player_set_backdrop(app: tauri::AppHandle, mode: String) {
    if let Some(win) = app.get_webview_window("main") {
        vibrancy::apply_window_backdrop(&win, &mode);
    }
}

#[tauri::command]
fn player_open_external_url(url: String) -> Result<(), String> {
    let trimmed = url.trim().to_string();
    if !trimmed.starts_with("https://") && !trimmed.starts_with("http://") {
        return Err("only http/https URLs allowed".into());
    }
    open::that(&trimmed).map_err(|e| e.to_string())
}

pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let runtime = PlayerRuntime {
        auth: AuthManager::load_from_disk(),
        engine: PlayerEngine::new(),
    };

    tauri::Builder::default()
        .manage(runtime)
        .setup(|app| {
            let win = tauri::WebviewWindowBuilder::new(
                app,
                "main",
                tauri::WebviewUrl::App("index.html".into()),
            )
            .title("Sourcetify Player")
            .initialization_script("window.__SOURCETIFY_NATIVE_PLAYER__ = true;")
            .inner_size(1180.0, 740.0)
            .min_inner_size(920.0, 620.0)
            .decorations(false)
            .transparent(true)
            .center()
            .build()
            .map_err(|e| format!("failed to build main player window: {e}"))?;
            vibrancy::apply_window_backdrop(&win, "acrylic");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            player_get_auth_status,
            player_start_oauth,
            player_submit_auth_code,
            player_start_zeroconf,
            player_sign_out,
            player_get_home_feed,
            player_search,
            player_get_liked,
            player_get_playlist,
            player_get_lyrics,
            player_play_queue,
            player_toggle_pause,
            player_next,
            player_prev,
            player_seek,
            player_set_volume,
            player_set_shuffle,
            player_set_repeat,
            player_get_snapshot,
            player_get_eq,
            player_set_eq,
            player_set_backdrop,
            player_open_external_url,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Sourcetify Player");
}
