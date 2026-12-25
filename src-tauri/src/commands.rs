//! Tauri v2 IPC commands bridging the Superino React frontend with
//! `sourcetify-patcher` and `sourcetify-updater`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use sourcetify_patcher::{
    ALL_BUTTON_STYLES, ALL_DEBLOAT_FLAGS, ALL_DENSITIES, ALL_EXTENSIONS, ALL_FONT_FAMILIES,
    ALL_MOTION_PROFILES, ALL_PFP_FRAMES, ALL_PLAYER_BAR_STYLES, ALL_THEMES, BackupManifest,
    ElementStyleMeta, ExtensionMeta, ListeningStats, MotionProfileMeta, PatchApplyResult,
    PatcherConfig, PluginDiagnostic, SaveUserExtensionInput, SavedProfile, SpotifyDetection,
    SpotifyHealth, SpotifyInstallStatus, ThemeMeta, UserExtensionInfo, audit_user_extension,
    clear_listening_stats as clear_stats_file, clear_spotify_cache as clear_cache_files,
    default_backup_dir, default_config_path, default_profiles_path, default_stats_path,
    default_user_extensions_dir, delete_profile as delete_saved_profile,
    get_spotify_health as query_spotify_health, list_profiles as list_saved_profiles, load_config,
    load_default_config, load_listening_stats, read_backup_manifest,
    save_config as save_patcher_config, save_default_config, save_profile as save_saved_profile,
};
use sourcetify_updater::{
    DEFAULT_GITHUB_REPO, UpdateInfo, UpdateStatus, check_latest_release,
    download_update as dl_update, launch_installer,
};
use tauri::{AppHandle, Emitter, State};
use tracing::{info, warn};

use crate::audio_eq::{AudioBridgeStatus, AudioEqBridge};
use crate::hotkeys::{
    GlobalHotkeyManager, VK_MEDIA_NEXT_TRACK, VK_MEDIA_PLAY_PAUSE, VK_MEDIA_PREV_TRACK,
    send_media_key,
};
use crate::startup::set_start_with_windows;

/// Shared runtime state serializing file writes, audio bridge lifecycle, hotkeys, and tray exit flag.
#[derive(Clone, Default)]
pub struct AppRuntimeState {
    io_lock: Arc<Mutex<()>>,
    verified_installer: Arc<Mutex<Option<PathBuf>>>,
    pub audio_bridge: Arc<AudioEqBridge>,
    pub hotkeys: GlobalHotkeyManager,
    pub quitting: Arc<AtomicBool>,
}

impl AppRuntimeState {
    pub(crate) fn lock_io(&self) -> std::sync::MutexGuard<'_, ()> {
        lock_unpoisoned(&self.io_lock)
    }
}

fn lock_unpoisoned<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Name of the Tauri event emitted while downloading an update installer.
pub const UPDATE_PROGRESS_EVENT: &str = "update-progress";

/// Static catalog metadata exported by `sourcetify-patcher`.
#[derive(Debug, Clone, Serialize)]
pub struct CatalogSnapshot {
    pub themes: Vec<ThemeMeta>,
    pub extensions: Vec<ExtensionMeta>,
    pub motion_profiles: Vec<MotionProfileMeta>,
    pub player_bar_styles: Vec<ElementStyleMeta>,
    pub button_styles: Vec<ElementStyleMeta>,
    pub pfp_frames: Vec<ElementStyleMeta>,
    pub font_families: Vec<ElementStyleMeta>,
    pub densities: Vec<ElementStyleMeta>,
    pub debloat_flags: Vec<ElementStyleMeta>,
}

impl CatalogSnapshot {
    #[must_use]
    pub fn current() -> Self {
        Self {
            themes: ALL_THEMES.to_vec(),
            extensions: ALL_EXTENSIONS.to_vec(),
            motion_profiles: ALL_MOTION_PROFILES.to_vec(),
            player_bar_styles: ALL_PLAYER_BAR_STYLES.to_vec(),
            button_styles: ALL_BUTTON_STYLES.to_vec(),
            pfp_frames: ALL_PFP_FRAMES.to_vec(),
            font_families: ALL_FONT_FAMILIES.to_vec(),
            densities: ALL_DENSITIES.to_vec(),
            debloat_flags: ALL_DEBLOAT_FLAGS.to_vec(),
        }
    }
}

/// Complete system snapshot loaded on app boot and after mutating operations.
#[derive(Debug, Clone, Serialize)]
pub struct SystemState {
    pub app_version: String,
    pub github_repo: String,
    pub config: PatcherConfig,
    pub detection: SpotifyDetection,
    pub backup: Option<BackupManifest>,
    pub catalog: CatalogSnapshot,
    pub user_extensions: Vec<UserExtensionInfo>,
    pub plugin_diagnostics: HashMap<String, Vec<PluginDiagnostic>>,
}

/// Result returned to the UI after applying a Sourcetify patch.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchResult {
    pub detection: SpotifyDetection,
    pub backup_manifest: BackupManifest,
    pub patched_sha256: String,
    pub developer_mode_enabled: bool,
    #[serde(default)]
    pub spotify_restarted: bool,
    #[serde(default)]
    pub warnings: Vec<String>,
}

impl From<PatchApplyResult> for PatchResult {
    fn from(res: PatchApplyResult) -> Self {
        Self {
            detection: res.detection,
            backup_manifest: res.backup_manifest,
            patched_sha256: res.patched_sha256,
            developer_mode_enabled: res.developer_mode_enabled,
            spotify_restarted: false,
            warnings: res.warnings,
        }
    }
}

#[cfg(windows)]
fn is_spotify_running() -> bool {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let Ok(output) = Command::new("tasklist")
        .args(["/FI", "IMAGENAME eq Spotify.exe", "/NH", "/FO", "CSV"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    else {
        return false;
    };
    let stdout = String::from_utf8_lossy(&output.stdout).to_ascii_lowercase();
    stdout.contains("\"spotify.exe\"")
}

#[cfg(not(windows))]
fn is_spotify_running() -> bool {
    false
}

/// Stops Spotify Desktop if running so `xpui.spa` can be updated cleanly without file locks.
/// Returns `true` if Spotify was running and should be relaunched immediately after patching.
fn stop_spotify_if_running() -> bool {
    if !is_spotify_running() {
        return false;
    }

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let _ = Command::new("taskkill")
            .args(["/IM", "Spotify.exe", "/F", "/T"])
            .creation_flags(CREATE_NO_WINDOW)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();

        for _ in 0..25 {
            if !is_spotify_running() {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        std::thread::sleep(Duration::from_millis(200));
    }

    true
}

fn spawn_spotify_detached(det: &SpotifyDetection) -> Result<(), String> {
    if let Some(exe) = det.spotify_exe_path.as_ref().filter(|p| p.is_file()) {
        let mut cmd = Command::new(exe);
        let low_ram = load_default_config()
            .map(|c| c.low_ram_launch_flags)
            .unwrap_or(false);
        if low_ram {
            cmd.args([
                "--renderer-process-limit=2",
                "--js-flags=--max-old-space-size=256",
                "--disable-background-networking",
                "--disable-breakpad",
                "--disk-cache-size=104857600",
                "--media-cache-size=67108864",
            ]);
        }
        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const DETACHED_PROCESS: u32 = 0x0000_0008;
            const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
            cmd.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
        }
        cmd.spawn()
            .map_err(|e| format!("failed to launch {}: {e}", exe.display()))?;
        return Ok(());
    }

    open::that("spotify:").map_err(|e| format!("failed to open Spotify: {e}"))
}

pub(crate) fn stop_spotify_if_running_public() -> bool {
    stop_spotify_if_running()
}

pub(crate) fn spawn_spotify_public(det: &SpotifyDetection) -> Result<(), String> {
    spawn_spotify_detached(det)
}

pub(crate) fn launch_spotify_detached_public() -> Result<(), String> {
    let custom = load_default_config()
        .ok()
        .and_then(|c| normalize_optional_path(c.custom_spotify_path));
    let det = sourcetify_patcher::detect_spotify(custom.as_deref().map(Path::new));
    spawn_spotify_detached(&det)
}

pub(crate) fn repatch_blocking(runtime: &AppRuntimeState) -> Result<PatchResult, String> {
    let _guard = runtime.lock_io();
    let cfg = load_default_config().map_err(|e| e.to_string())?;
    let custom = normalize_optional_path(cfg.custom_spotify_path.clone());
    let pre_det = sourcetify_patcher::detect_spotify(custom.as_deref().map(Path::new));
    match pre_det.status {
        SpotifyInstallStatus::FoundOfficial => {}
        SpotifyInstallStatus::MicrosoftStoreUnsupported => {
            return Err(
                "Microsoft Store Spotify is sandboxed and unsupported; install official Spotify Desktop"
                    .to_string(),
            );
        }
        SpotifyInstallStatus::NotFound => {
            return Err("Spotify Desktop installation not found".to_string());
        }
    }
    let was_running = stop_spotify_if_running();
    let res = match sourcetify_patcher::apply_patch(&cfg) {
        Ok(r) => r,
        Err(err) => {
            if was_running {
                let _ = spawn_spotify_detached(&pre_det);
            }
            return Err(err.to_string());
        }
    };
    let spotify_restarted = if was_running {
        spawn_spotify_detached(&res.detection).is_ok()
    } else {
        false
    };
    let mut result = PatchResult::from(res);
    result.spotify_restarted = spotify_restarted;
    Ok(result)
}

/// Progress payload emitted on [`UPDATE_PROGRESS_EVENT`] (`"update-progress"`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateProgressEvent {
    pub version: String,
    pub asset_name: String,
    pub progress_percent: u8,
}

pub(crate) fn build_system_state_sync() -> Result<SystemState, String> {
    let config_path = default_config_path().map_err(|e| e.to_string())?;
    let ext_dir = default_user_extensions_dir().map_err(|e| e.to_string())?;
    let backup_dir = default_backup_dir().ok();
    build_system_state_with(&config_path, &ext_dir, backup_dir.as_deref())
}

pub(crate) fn build_system_state_with(
    config_path: &Path,
    ext_dir: &Path,
    backup_dir: Option<&Path>,
) -> Result<SystemState, String> {
    let config = load_config(config_path).map_err(|e| e.to_string())?;
    let custom = config
        .custom_spotify_path
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(Path::new);
    let detection = sourcetify_patcher::detect_spotify(custom);
    let backup = backup_dir.and_then(read_backup_manifest);
    let user_extensions =
        sourcetify_patcher::list_user_extensions(ext_dir).map_err(|e| e.to_string())?;
    let plugin_diagnostics = user_extensions
        .iter()
        .filter_map(|ext| {
            let diags = audit_user_extension(ext);
            if diags.is_empty() {
                None
            } else {
                Some((ext.id.clone(), diags))
            }
        })
        .collect();

    Ok(SystemState {
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        github_repo: DEFAULT_GITHUB_REPO.to_string(),
        config,
        detection,
        backup,
        catalog: CatalogSnapshot::current(),
        user_extensions,
        plugin_diagnostics,
    })
}

pub(crate) fn normalize_optional_path(raw: Option<String>) -> Option<String> {
    raw.map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

pub(crate) fn updates_download_dir() -> PathBuf {
    dirs::data_local_dir()
        .or_else(dirs::cache_dir)
        .unwrap_or_else(std::env::temp_dir)
        .join("Sourcetify")
        .join("updates")
}

/// Returns the current Sourcetify configuration, Spotify detection, backup manifest, and catalog.
#[tauri::command]
pub async fn get_system_state() -> Result<SystemState, String> {
    tokio::task::spawn_blocking(build_system_state_sync)
        .await
        .map_err(|e| format!("failed to query system state: {e}"))?
}

/// Re-runs Spotify Desktop installation detection (optionally using a custom path).
#[tauri::command]
pub async fn detect_spotify(custom_path: Option<String>) -> Result<SpotifyDetection, String> {
    let normalized = normalize_optional_path(custom_path);
    tokio::task::spawn_blocking(move || {
        sourcetify_patcher::detect_spotify(normalized.as_deref().map(Path::new))
    })
    .await
    .map_err(|e| format!("Spotify detection task failed: {e}"))
}

/// Saves or clears `config.custom_spotify_path` and returns the refreshed [`SystemState`].
#[tauri::command]
pub async fn set_custom_spotify_path(
    runtime: State<'_, AppRuntimeState>,
    path: Option<String>,
) -> Result<SystemState, String> {
    let normalized = normalize_optional_path(path);
    let io_lock = Arc::clone(&runtime.io_lock);
    tokio::task::spawn_blocking(move || {
        let _guard = lock_unpoisoned(&io_lock);
        let mut config = load_default_config().map_err(|e| e.to_string())?;
        config.custom_spotify_path = normalized;
        save_default_config(&config).map_err(|e| e.to_string())?;
        build_system_state_sync()
    })
    .await
    .map_err(|e| format!("failed to update custom Spotify path: {e}"))?
}

/// Persists [`PatcherConfig`] to `%LOCALAPPDATA%\Sourcetify\config.json` and syncs native toggles.
#[tauri::command]
pub async fn save_config(
    runtime: State<'_, AppRuntimeState>,
    config: PatcherConfig,
) -> Result<PatcherConfig, String> {
    let io_lock = Arc::clone(&runtime.io_lock);
    let audio_bridge = Arc::clone(&runtime.audio_bridge);
    let hotkeys = runtime.hotkeys.clone();
    tokio::task::spawn_blocking(move || {
        let _guard = lock_unpoisoned(&io_lock);
        save_default_config(&config).map_err(|e| e.to_string())?;
        audio_bridge.set_enabled(config.audio_eq_bridge);
        hotkeys.set_enabled(config.global_hotkeys);
        if let Err(err) = set_start_with_windows(config.start_with_windows) {
            warn!(%err, "Failed to update Windows startup registry entry");
        }
        Ok(config)
    })
    .await
    .map_err(|e| format!("failed to save configuration: {e}"))?
}

/// Saves optional `config`, patches Spotify Desktop (`Apps\xpui.spa` + `prefs`),
/// and automatically restarts Spotify if it was already running.
#[tauri::command]
pub async fn apply_patch(
    runtime: State<'_, AppRuntimeState>,
    config: Option<PatcherConfig>,
) -> Result<PatchResult, String> {
    let io_lock = Arc::clone(&runtime.io_lock);
    tokio::task::spawn_blocking(move || {
        let _guard = lock_unpoisoned(&io_lock);
        let cfg = match config {
            Some(c) => {
                save_default_config(&c).map_err(|e| e.to_string())?;
                c
            }
            None => load_default_config().map_err(|e| e.to_string())?,
        };
        let custom = normalize_optional_path(cfg.custom_spotify_path.clone());
        let pre_det = sourcetify_patcher::detect_spotify(custom.as_deref().map(Path::new));
        match pre_det.status {
            SpotifyInstallStatus::FoundOfficial => {}
            SpotifyInstallStatus::MicrosoftStoreUnsupported => {
                return Err(
                    "Microsoft Store Spotify is sandboxed and unsupported; install official Spotify Desktop"
                        .to_string(),
                );
            }
            SpotifyInstallStatus::NotFound => {
                return Err("Spotify Desktop installation not found".to_string());
            }
        }
        let was_running = stop_spotify_if_running();
        let res = match sourcetify_patcher::apply_patch(&cfg) {
            Ok(r) => r,
            Err(err) => {
                if was_running && let Err(relaunch_err) = spawn_spotify_detached(&pre_det) {
                    warn!(%relaunch_err, "Patch failed and Spotify could not be relaunched");
                }
                return Err(err.to_string());
            }
        };
        let mut spotify_restarted = false;
        if was_running {
            match spawn_spotify_detached(&res.detection) {
                Ok(()) => {
                    spotify_restarted = true;
                }
                Err(err) => {
                    warn!(%err, "Patch applied, but failed to relaunch Spotify automatically");
                }
            }
        }
        info!(
            patched_sha256 = %res.patched_sha256,
            dev_mode = res.developer_mode_enabled,
            spotify_restarted,
            warnings_count = res.warnings.len(),
            "Applied Sourcetify patch to Spotify Desktop"
        );
        let mut result = PatchResult::from(res);
        result.spotify_restarted = spotify_restarted;
        Ok(result)
    })
    .await
    .map_err(|e| format!("patch task failed: {e}"))?
}

/// Restores the SHA-256 verified stock `Apps\xpui.spa` and `prefs` files,
/// automatically restarting Spotify if it was already running.
#[tauri::command]
pub async fn restore_stock(runtime: State<'_, AppRuntimeState>) -> Result<SystemState, String> {
    let io_lock = Arc::clone(&runtime.io_lock);
    tokio::task::spawn_blocking(move || {
        let _guard = lock_unpoisoned(&io_lock);
        let cfg = load_default_config().map_err(|e| e.to_string())?;
        let custom = normalize_optional_path(cfg.custom_spotify_path);
        let pre_det = sourcetify_patcher::detect_spotify(custom.as_deref().map(Path::new));
        match pre_det.status {
            SpotifyInstallStatus::FoundOfficial => {}
            SpotifyInstallStatus::MicrosoftStoreUnsupported => {
                return Err(
                    "Microsoft Store Spotify is sandboxed and unsupported; install official Spotify Desktop"
                        .to_string(),
                );
            }
            SpotifyInstallStatus::NotFound => {
                return Err("Spotify Desktop installation not found".to_string());
            }
        }
        let backup_dir = default_backup_dir().map_err(|e| e.to_string())?;
        if read_backup_manifest(&backup_dir).is_none()
            || !backup_dir.join("xpui.spa.stock").is_file()
        {
            return Err("no stock backup manifest found to restore from".to_string());
        }
        let was_running = stop_spotify_if_running();
        let det = match sourcetify_patcher::restore_stock(custom.as_deref().map(Path::new)) {
            Ok(d) => d,
            Err(err) => {
                if was_running && let Err(relaunch_err) = spawn_spotify_detached(&pre_det) {
                    warn!(%relaunch_err, "Restore failed and Spotify could not be relaunched");
                }
                return Err(err.to_string());
            }
        };
        if was_running && let Err(err) = spawn_spotify_detached(&det) {
            warn!(%err, "Stock Spotify restored, but failed to relaunch Spotify automatically");
        }
        info!("Restored stock Spotify Desktop files from backup");
        build_system_state_sync()
    })
    .await
    .map_err(|e| format!("restore task failed: {e}"))?
}

/// Launches the official Spotify Desktop executable (or falls back to the `spotify:` protocol URI).
#[tauri::command]
pub async fn launch_spotify() -> Result<(), String> {
    tokio::task::spawn_blocking(|| {
        let cfg = load_default_config().map_err(|e| e.to_string())?;
        let custom = normalize_optional_path(cfg.custom_spotify_path);
        let det = sourcetify_patcher::detect_spotify(custom.as_deref().map(Path::new));
        spawn_spotify_detached(&det)
    })
    .await
    .map_err(|e| format!("launch Spotify task failed: {e}"))?
}

/// Opens an `http://` or `https://` URL in the user's default system browser.
#[tauri::command]
pub async fn open_external_url(url: String) -> Result<(), String> {
    let trimmed = url.trim().to_string();
    let after_scheme = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
        .ok_or_else(|| String::from("only http:// and https:// URLs can be opened externally"))?;
    if after_scheme.is_empty()
        || after_scheme.starts_with('/')
        || trimmed
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || matches!(c, '"' | '\''))
    {
        return Err(String::from("invalid external URL"));
    }
    tokio::task::spawn_blocking(move || {
        open::that(&trimmed).map_err(|e| format!("failed to open external URL: {e}"))
    })
    .await
    .map_err(|e| format!("open_external_url task failed: {e}"))?
}

/// Validates that `candidate` matches a previously verified download inside `updates_dir`.
pub(crate) fn verify_installer_path(
    expected: Option<&Path>,
    candidate: &Path,
    updates_dir: &Path,
) -> Result<PathBuf, String> {
    let expected_path =
        expected.ok_or_else(|| String::from("no verified update installer has been downloaded"))?;
    let is_exe = candidate
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("exe"));
    if !is_exe {
        return Err(String::from("update installer must be a .exe executable"));
    }
    let canon_dir = std::fs::canonicalize(updates_dir)
        .map_err(|e| format!("updates directory unavailable: {e}"))?;
    let canon_expected = std::fs::canonicalize(expected_path)
        .map_err(|e| format!("verified installer missing: {e}"))?;
    let canon_candidate =
        std::fs::canonicalize(candidate).map_err(|e| format!("installer path unavailable: {e}"))?;

    if !canon_candidate.starts_with(&canon_dir) || canon_candidate != canon_expected {
        return Err(String::from(
            "refusing to launch unverified or unexpected installer path",
        ));
    }
    Ok(canon_candidate)
}

/// Queries GitHub Releases (`radpower/sourcetify`) for a newer Sourcetify version.
#[tauri::command]
pub async fn check_for_updates() -> Result<UpdateStatus, String> {
    check_latest_release(env!("CARGO_PKG_VERSION"), DEFAULT_GITHUB_REPO)
        .await
        .map_err(|e| e.to_string())
}

/// Downloads the selected update asset, emits `"update-progress"` events, and verifies SHA-256.
#[tauri::command]
pub async fn download_update(
    app: AppHandle,
    runtime: State<'_, AppRuntimeState>,
    info: UpdateInfo,
) -> Result<UpdateStatus, String> {
    let dest_dir = updates_download_dir();
    let app_handle = app.clone();
    let version = info.version.clone();
    let asset_name = info.asset_name.clone();

    let path = dl_update(&info, &dest_dir, move |progress_percent| {
        let payload = UpdateProgressEvent {
            version: version.clone(),
            asset_name: asset_name.clone(),
            progress_percent,
        };
        if let Err(err) = app_handle.emit(UPDATE_PROGRESS_EVENT, payload) {
            warn!(%err, "Failed to emit update-progress event");
        }
    })
    .await
    .map_err(|e| e.to_string())?;

    let verified_path = std::fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
    *lock_unpoisoned(&runtime.verified_installer) = Some(verified_path);

    Ok(UpdateStatus::ReadyToInstall {
        info,
        installer_path: path.display().to_string(),
    })
}

/// Launches the verified downloaded installer detached with `--update` and exits Sourcetify cleanly.
#[tauri::command]
pub async fn install_update(
    app: AppHandle,
    runtime: State<'_, AppRuntimeState>,
    installer_path: String,
) -> Result<(), String> {
    let expected = lock_unpoisoned(&runtime.verified_installer).clone();
    let candidate = PathBuf::from(&installer_path);
    let updates_dir = updates_download_dir();
    let verified = verify_installer_path(expected.as_deref(), &candidate, &updates_dir)?;

    tokio::task::spawn_blocking(move || launch_installer(&verified))
        .await
        .map_err(|e| format!("installer launch task failed: {e}"))?
        .map_err(|e| e.to_string())?;

    info!("Update installer launched; exiting Sourcetify so installer can update files");
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(150)).await;
        app.exit(0);
    });

    Ok(())
}

/// Returns the compiled Sourcetify Studio version (`0.5.0`).
#[tauri::command]
pub fn get_app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

pub(crate) fn save_user_extension_with(
    config_path: &Path,
    ext_dir: &Path,
    backup_dir: Option<&Path>,
    input: &SaveUserExtensionInput,
) -> Result<SystemState, String> {
    let saved =
        sourcetify_patcher::save_user_extension(ext_dir, input).map_err(|e| e.to_string())?;
    let mut cfg = load_config(config_path).map_err(|e| e.to_string())?;
    if !cfg.enabled_user_extensions.iter().any(|id| id == &saved.id) {
        cfg.enabled_user_extensions.push(saved.id);
        save_patcher_config(config_path, &cfg).map_err(|e| e.to_string())?;
    }
    build_system_state_with(config_path, ext_dir, backup_dir)
}

pub(crate) fn import_user_extension_with(
    config_path: &Path,
    ext_dir: &Path,
    backup_dir: Option<&Path>,
    file_name: &str,
    bytes: &[u8],
) -> Result<SystemState, String> {
    let imported = sourcetify_patcher::import_user_extension_bytes(ext_dir, file_name, bytes)
        .map_err(|e| e.to_string())?;
    let mut cfg = load_config(config_path).map_err(|e| e.to_string())?;
    if !cfg
        .enabled_user_extensions
        .iter()
        .any(|id| id == &imported.id)
    {
        cfg.enabled_user_extensions.push(imported.id);
        save_patcher_config(config_path, &cfg).map_err(|e| e.to_string())?;
    }
    build_system_state_with(config_path, ext_dir, backup_dir)
}

pub(crate) fn delete_user_extension_with(
    config_path: &Path,
    ext_dir: &Path,
    backup_dir: Option<&Path>,
    id: &str,
) -> Result<SystemState, String> {
    sourcetify_patcher::delete_user_extension(ext_dir, id).map_err(|e| e.to_string())?;
    let mut cfg = load_config(config_path).map_err(|e| e.to_string())?;
    let before = cfg.enabled_user_extensions.len();
    cfg.enabled_user_extensions.retain(|entry| entry != id);
    if cfg.enabled_user_extensions.len() != before {
        save_patcher_config(config_path, &cfg).map_err(|e| e.to_string())?;
    }
    build_system_state_with(config_path, ext_dir, backup_dir)
}

/// Lists all community extensions installed under `%LOCALAPPDATA%\Sourcetify\extensions`.
#[tauri::command]
pub async fn list_user_extensions() -> Result<Vec<UserExtensionInfo>, String> {
    tokio::task::spawn_blocking(|| {
        let dir = default_user_extensions_dir().map_err(|e| e.to_string())?;
        sourcetify_patcher::list_user_extensions(&dir).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| format!("failed to list user extensions: {e}"))?
}

/// Creates or updates a community extension, auto-enables it in config, and returns [`SystemState`].
#[tauri::command]
pub async fn save_user_extension(
    runtime: State<'_, AppRuntimeState>,
    input: SaveUserExtensionInput,
) -> Result<SystemState, String> {
    let io_lock = Arc::clone(&runtime.io_lock);
    tokio::task::spawn_blocking(move || {
        let _guard = lock_unpoisoned(&io_lock);
        let config_path = default_config_path().map_err(|e| e.to_string())?;
        let ext_dir = default_user_extensions_dir().map_err(|e| e.to_string())?;
        let backup_dir = default_backup_dir().ok();
        let state =
            save_user_extension_with(&config_path, &ext_dir, backup_dir.as_deref(), &input)?;
        info!(id = %input.id, "Saved and enabled community extension");
        Ok(state)
    })
    .await
    .map_err(|e| format!("failed to save user extension: {e}"))?
}

/// Imports a `.js` or `.zip` community extension bundle, auto-enables it, and returns [`SystemState`].
#[tauri::command]
pub async fn import_user_extension(
    runtime: State<'_, AppRuntimeState>,
    file_name: String,
    bytes: Vec<u8>,
) -> Result<SystemState, String> {
    let io_lock = Arc::clone(&runtime.io_lock);
    tokio::task::spawn_blocking(move || {
        let _guard = lock_unpoisoned(&io_lock);
        let config_path = default_config_path().map_err(|e| e.to_string())?;
        let ext_dir = default_user_extensions_dir().map_err(|e| e.to_string())?;
        let backup_dir = default_backup_dir().ok();
        let state = import_user_extension_with(
            &config_path,
            &ext_dir,
            backup_dir.as_deref(),
            &file_name,
            &bytes,
        )?;
        info!(file_name = %file_name, "Imported community extension");
        Ok(state)
    })
    .await
    .map_err(|e| format!("failed to import user extension: {e}"))?
}

/// Deletes a community extension from disk, removes it from `enabled_user_extensions`, and returns [`SystemState`].
#[tauri::command]
pub async fn delete_user_extension(
    runtime: State<'_, AppRuntimeState>,
    id: String,
) -> Result<SystemState, String> {
    let io_lock = Arc::clone(&runtime.io_lock);
    tokio::task::spawn_blocking(move || {
        let _guard = lock_unpoisoned(&io_lock);
        let config_path = default_config_path().map_err(|e| e.to_string())?;
        let ext_dir = default_user_extensions_dir().map_err(|e| e.to_string())?;
        let backup_dir = default_backup_dir().ok();
        let state = delete_user_extension_with(&config_path, &ext_dir, backup_dir.as_deref(), &id)?;
        info!(id = %id, "Deleted community extension");
        Ok(state)
    })
    .await
    .map_err(|e| format!("failed to delete user extension: {e}"))?
}

/// Ensures `%LOCALAPPDATA%\Sourcetify\extensions` exists and opens it in the OS file explorer.
#[tauri::command]
pub async fn open_user_extensions_folder() -> Result<(), String> {
    tokio::task::spawn_blocking(|| {
        let dir = default_user_extensions_dir().map_err(|e| e.to_string())?;
        std::fs::create_dir_all(&dir)
            .map_err(|e| format!("failed to create {}: {e}", dir.display()))?;
        open::that(&dir).map_err(|e| format!("failed to open {}: {e}", dir.display()))
    })
    .await
    .map_err(|e| format!("failed to open user extensions folder: {e}"))?
}

/// Lists all saved 1-click Sourcetify configuration profiles.
#[tauri::command]
pub async fn list_profiles() -> Result<Vec<SavedProfile>, String> {
    tokio::task::spawn_blocking(|| {
        let path = default_profiles_path().map_err(|e| e.to_string())?;
        list_saved_profiles(&path).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| format!("failed to list profiles: {e}"))?
}

/// Saves or updates a named 1-click configuration profile.
#[tauri::command]
pub async fn save_profile(
    runtime: State<'_, AppRuntimeState>,
    name: String,
    config: PatcherConfig,
    existing_id: Option<String>,
) -> Result<SavedProfile, String> {
    let io_lock = Arc::clone(&runtime.io_lock);
    tokio::task::spawn_blocking(move || {
        let _guard = lock_unpoisoned(&io_lock);
        let path = default_profiles_path().map_err(|e| e.to_string())?;
        save_saved_profile(&path, &name, &config, existing_id.as_deref()).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| format!("failed to save profile: {e}"))?
}

/// Deletes a saved profile by ID.
#[tauri::command]
pub async fn delete_profile(
    runtime: State<'_, AppRuntimeState>,
    id: String,
) -> Result<bool, String> {
    let io_lock = Arc::clone(&runtime.io_lock);
    tokio::task::spawn_blocking(move || {
        let _guard = lock_unpoisoned(&io_lock);
        let path = default_profiles_path().map_err(|e| e.to_string())?;
        delete_saved_profile(&path, &id).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| format!("failed to delete profile: {e}"))?
}

/// Exports the active [`PatcherConfig`] as formatted JSON.
#[tauri::command]
pub async fn export_config_json(config: PatcherConfig) -> Result<String, String> {
    serde_json::to_string_pretty(&config)
        .map_err(|e| format!("failed to serialize config JSON: {e}"))
}

/// Validates and imports a [`PatcherConfig`] JSON document, saving it immediately.
#[tauri::command]
pub async fn import_config_json(
    runtime: State<'_, AppRuntimeState>,
    json: String,
) -> Result<PatcherConfig, String> {
    if json.len() > 512 * 1024 {
        return Err("imported config JSON exceeds 512 KiB limit".to_string());
    }
    let parsed: PatcherConfig =
        serde_json::from_str(&json).map_err(|e| format!("invalid Sourcetify config JSON: {e}"))?;
    let io_lock = Arc::clone(&runtime.io_lock);
    let audio_bridge = Arc::clone(&runtime.audio_bridge);
    tokio::task::spawn_blocking(move || {
        let _guard = lock_unpoisoned(&io_lock);
        save_default_config(&parsed).map_err(|e| e.to_string())?;
        audio_bridge.set_enabled(parsed.audio_eq_bridge);
        Ok(parsed)
    })
    .await
    .map_err(|e| format!("failed to import config: {e}"))?
}

/// Returns live status for the Windows WASAPI audio EQ loopback bridge.
#[tauri::command]
pub fn get_audio_bridge_status(runtime: State<'_, AppRuntimeState>) -> AudioBridgeStatus {
    runtime.audio_bridge.status()
}

/// Returns live Spotify Desktop RAM, process count, disk cache/storage size, and `prefs` limits.
#[tauri::command]
pub async fn get_spotify_health() -> Result<SpotifyHealth, String> {
    tokio::task::spawn_blocking(|| {
        let custom = load_default_config()
            .ok()
            .and_then(|c| normalize_optional_path(c.custom_spotify_path));
        let det = sourcetify_patcher::detect_spotify(custom.as_deref().map(Path::new));
        query_spotify_health(det.prefs_path.as_deref())
    })
    .await
    .map_err(|e| format!("failed to read Spotify health: {e}"))
}

/// Safely clears Spotify Desktop's temporary cache & storage directories (returns freed bytes).
#[tauri::command]
pub async fn clear_spotify_cache() -> Result<u64, String> {
    tokio::task::spawn_blocking(|| clear_cache_files().map_err(|e| e.to_string()))
        .await
        .map_err(|e| format!("failed to clear Spotify cache: {e}"))?
}

/// Cleanly restarts Spotify Desktop to reclaim CEF memory bloat.
#[tauri::command]
pub async fn restart_spotify_clean() -> Result<(), String> {
    tokio::task::spawn_blocking(|| {
        let custom = load_default_config()
            .ok()
            .and_then(|c| normalize_optional_path(c.custom_spotify_path));
        let det = sourcetify_patcher::detect_spotify(custom.as_deref().map(Path::new));
        let _ = stop_spotify_if_running();
        spawn_spotify_detached(&det)
    })
    .await
    .map_err(|e| format!("failed to restart Spotify: {e}"))?
}

/// Trims idle working-set RAM across running Spotify Desktop processes via Win32.
#[tauri::command]
pub async fn trim_spotify_ram() -> Result<crate::ram_trim::RamTrimReport, String> {
    tokio::task::spawn_blocking(crate::ram_trim::trim_spotify_working_set)
        .await
        .map_err(|e| format!("failed to trim Spotify RAM: {e}"))
}

/// Applies the active Sourcetify patch temporarily WITHOUT community JS/CSS plugins (Safe Mode).
#[tauri::command]
pub async fn apply_patch_safe_mode(
    runtime: State<'_, AppRuntimeState>,
) -> Result<PatchResult, String> {
    let io_lock = Arc::clone(&runtime.io_lock);
    tokio::task::spawn_blocking(move || {
        let _guard = lock_unpoisoned(&io_lock);
        let mut cfg = load_default_config().map_err(|e| e.to_string())?;
        cfg.enabled_user_extensions.clear();
        let custom = normalize_optional_path(cfg.custom_spotify_path.clone());
        let pre_det = sourcetify_patcher::detect_spotify(custom.as_deref().map(Path::new));
        if pre_det.status != SpotifyInstallStatus::FoundOfficial {
            return Err("official Spotify Desktop installation not found".into());
        }
        let was_running = stop_spotify_if_running();
        let res = match sourcetify_patcher::apply_patch(&cfg) {
            Ok(r) => r,
            Err(err) => {
                if was_running {
                    let _ = spawn_spotify_detached(&pre_det);
                }
                return Err(err.to_string());
            }
        };
        let spotify_restarted = if was_running {
            spawn_spotify_detached(&res.detection).is_ok()
        } else {
            false
        };
        let mut out = PatchResult::from(res);
        out.spotify_restarted = spotify_restarted;
        Ok(out)
    })
    .await
    .map_err(|e| format!("safe-mode patch failed: {e}"))?
}

/// Exports `config.json`, `profiles.json`, and community `extensions/` as raw `.zip` bytes.
#[tauri::command]
pub async fn export_backup_bundle() -> Result<Vec<u8>, String> {
    tokio::task::spawn_blocking(|| {
        use std::io::{Cursor, Write as _};
        use zip::write::SimpleFileOptions;
        use zip::{CompressionMethod, ZipWriter};

        let mut buf = Cursor::new(Vec::new());
        {
            let mut w = ZipWriter::new(&mut buf);
            let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
            if let Ok(cfg_path) = default_config_path()
                && let Ok(bytes) = std::fs::read(&cfg_path)
            {
                w.start_file("config.json", opts)
                    .map_err(|e| e.to_string())?;
                w.write_all(&bytes).map_err(|e| e.to_string())?;
            }
            if let Ok(prof_path) = default_profiles_path()
                && let Ok(bytes) = std::fs::read(&prof_path)
            {
                w.start_file("profiles.json", opts)
                    .map_err(|e| e.to_string())?;
                w.write_all(&bytes).map_err(|e| e.to_string())?;
            }
            if let Ok(ext_dir) = default_user_extensions_dir()
                && let Ok(exts) = sourcetify_patcher::list_user_extensions(&ext_dir)
                && let Ok(bytes) = serde_json::to_vec_pretty(&exts)
            {
                w.start_file("user_extensions.json", opts)
                    .map_err(|e| e.to_string())?;
                w.write_all(&bytes).map_err(|e| e.to_string())?;
            }
            w.finish().map_err(|e| e.to_string())?;
        }
        Ok(buf.into_inner())
    })
    .await
    .map_err(|e| format!("failed to export backup bundle: {e}"))?
}

/// Validates and restores a Sourcetify backup `.zip` bundle (`config.json`, `profiles.json`, extensions).
#[tauri::command]
pub async fn import_backup_bundle(
    runtime: State<'_, AppRuntimeState>,
    bytes: Vec<u8>,
) -> Result<SystemState, String> {
    if bytes.len() > 8 * 1024 * 1024 {
        return Err("backup bundle exceeds 8 MiB limit".into());
    }
    let io_lock = Arc::clone(&runtime.io_lock);
    tokio::task::spawn_blocking(move || {
        use std::io::{Cursor, Read as _};
        use zip::ZipArchive;

        let _guard = lock_unpoisoned(&io_lock);
        let mut archive =
            ZipArchive::new(Cursor::new(&bytes)).map_err(|e| format!("invalid backup zip: {e}"))?;

        if let Ok(mut entry) = archive.by_name("config.json") {
            let mut raw = String::new();
            entry.read_to_string(&mut raw).map_err(|e| e.to_string())?;
            let cfg: PatcherConfig =
                serde_json::from_str(&raw).map_err(|e| format!("invalid config.json: {e}"))?;
            save_default_config(&cfg).map_err(|e| e.to_string())?;
        }

        if let Ok(mut entry) = archive.by_name("profiles.json") {
            let mut raw = String::new();
            entry.read_to_string(&mut raw).map_err(|e| e.to_string())?;
            let profiles: Vec<SavedProfile> =
                serde_json::from_str(&raw).map_err(|e| format!("invalid profiles.json: {e}"))?;
            let path = default_profiles_path().map_err(|e| e.to_string())?;
            for p in profiles {
                let _ = save_saved_profile(&path, &p.name, &p.config, Some(&p.id));
            }
        }

        if let Ok(mut entry) = archive.by_name("user_extensions.json") {
            let mut raw = String::new();
            entry.read_to_string(&mut raw).map_err(|e| e.to_string())?;
            let exts: Vec<UserExtensionInfo> = serde_json::from_str(&raw)
                .map_err(|e| format!("invalid user_extensions.json: {e}"))?;
            let dir = default_user_extensions_dir().map_err(|e| e.to_string())?;
            for ext in exts {
                let _ = sourcetify_patcher::save_user_extension(
                    &dir,
                    &SaveUserExtensionInput {
                        id: ext.id,
                        name: ext.name,
                        version: ext.version,
                        author: ext.author,
                        description: ext.description,
                        js_code: ext.js_code,
                        css_code: ext.css_code,
                    },
                );
            }
        }

        build_system_state_sync()
    })
    .await
    .map_err(|e| format!("failed to import backup bundle: {e}"))?
}

/// Returns private local listening statistics aggregated from `%LOCALAPPDATA%\Sourcetify\stats.json`.
#[tauri::command]
pub async fn get_listening_stats() -> Result<ListeningStats, String> {
    tokio::task::spawn_blocking(|| {
        let path = default_stats_path().map_err(|e| e.to_string())?;
        Ok(load_listening_stats(&path))
    })
    .await
    .map_err(|e| format!("failed to load listening stats: {e}"))?
}

/// Clears all private local listening statistics.
#[tauri::command]
pub async fn clear_listening_stats() -> Result<(), String> {
    tokio::task::spawn_blocking(|| {
        let path = default_stats_path().map_err(|e| e.to_string())?;
        clear_stats_file(&path).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| format!("failed to clear listening stats: {e}"))?
}

/// Compact payload polled by the always-on-top Floating Mini-Player window.
#[derive(Debug, Clone, Serialize)]
pub struct MiniPlayerSnapshot {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub bands: [f32; 5],
    pub bars24: [f32; 24],
    pub capturing: bool,
}

#[tauri::command]
pub fn get_mini_player_snapshot(runtime: State<'_, AppRuntimeState>) -> MiniPlayerSnapshot {
    let frame = runtime.audio_bridge.latest_frame();
    let track = runtime.audio_bridge.current_track();
    let st = runtime.audio_bridge.status();
    MiniPlayerSnapshot {
        title: track.as_ref().map(|(t, _)| t.clone()),
        artist: track.map(|(_, a)| a),
        bands: frame.bands,
        bars24: frame.bars24,
        capturing: st.capturing,
    }
}

#[tauri::command]
pub fn toggle_mini_player(app: AppHandle) -> Result<bool, String> {
    crate::mini_player::toggle_mini_player(&app)
}

#[tauri::command]
pub fn media_control(action: String) -> Result<(), String> {
    match action.as_str() {
        "playpause" => send_media_key(VK_MEDIA_PLAY_PAUSE),
        "next" => send_media_key(VK_MEDIA_NEXT_TRACK),
        "prev" => send_media_key(VK_MEDIA_PREV_TRACK),
        _ => Err(format!("unknown media action: {action}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_COUNTER: AtomicU64 = AtomicU64::new(1);

    struct TempRoot(PathBuf);

    impl TempRoot {
        fn new(label: &str) -> Self {
            let id = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "sourcetify_cmd_test_{label}_{}_{id}",
                std::process::id()
            ));
            std::fs::create_dir_all(&path).expect("create temp dir");
            Self(path)
        }
    }

    impl Drop for TempRoot {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn catalog_snapshot_exposes_all_v040_catalogs() {
        let cat = CatalogSnapshot::current();
        assert_eq!(cat.themes.len(), 15);
        assert_eq!(cat.extensions.len(), 28);
        assert_eq!(cat.motion_profiles.len(), 3);
        assert_eq!(cat.player_bar_styles.len(), 9);
        assert_eq!(cat.button_styles.len(), 5);
        assert_eq!(cat.pfp_frames.len(), 6);
        assert_eq!(cat.font_families.len(), 6);
        assert_eq!(cat.densities.len(), 3);
        assert_eq!(cat.debloat_flags.len(), 6);
    }

    #[test]
    fn app_version_is_v050_and_matches_cargo_package() {
        assert_eq!(get_app_version(), "0.8.0");
        assert_eq!(get_app_version(), env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn system_state_and_user_extension_lifecycle_auto_enables_and_cleans_up() {
        let root = TempRoot::new("user_ext");
        let cfg_path = root.0.join("config.json");
        let ext_dir = root.0.join("extensions");

        let initial = build_system_state_with(&cfg_path, &ext_dir, None).expect("initial state");
        assert_eq!(initial.app_version, "0.8.0");
        assert!(initial.user_extensions.is_empty());
        assert!(initial.config.enabled_user_extensions.is_empty());

        let saved_state = save_user_extension_with(
            &cfg_path,
            &ext_dir,
            None,
            &SaveUserExtensionInput {
                id: String::from("now-playing-toast"),
                name: String::from("Now Playing Toast"),
                version: String::from("1.0.0"),
                author: String::from("Tester"),
                description: String::from("Shows track toast"),
                js_code: String::from("Sourcetify.showToast('Hello');"),
                css_code: String::from(".toast { color: #7fe3c4; }"),
            },
        )
        .expect("save user extension");
        assert_eq!(saved_state.user_extensions.len(), 1);
        assert_eq!(
            saved_state.config.enabled_user_extensions,
            vec!["now-playing-toast"]
        );

        let js_plugin = b"// @name Quick Ping\n// @author Community\nSourcetify.showToast('Ping');";
        let imported_state =
            import_user_extension_with(&cfg_path, &ext_dir, None, "quick-ping.js", js_plugin)
                .expect("import js plugin");
        assert_eq!(imported_state.user_extensions.len(), 2);
        assert!(
            imported_state
                .config
                .enabled_user_extensions
                .contains(&String::from("quick-ping"))
        );

        let after_delete =
            delete_user_extension_with(&cfg_path, &ext_dir, None, "now-playing-toast")
                .expect("delete user extension");
        assert_eq!(after_delete.user_extensions.len(), 1);
        assert_eq!(
            after_delete.config.enabled_user_extensions,
            vec!["quick-ping"]
        );
    }

    #[test]
    fn normalize_optional_path_trims_and_drops_empty_strings() {
        assert_eq!(normalize_optional_path(None), None);
        assert_eq!(normalize_optional_path(Some("   ".into())), None);
        assert_eq!(
            normalize_optional_path(Some("  C:\\Spotify  ".into())),
            Some("C:\\Spotify".into())
        );
    }

    #[test]
    fn app_version_matches_cargo_package() {
        assert_eq!(get_app_version(), env!("CARGO_PKG_VERSION"));
    }

    #[tokio::test]
    async fn open_external_url_rejects_non_http_schemes() {
        let err = open_external_url("file:///C:/Windows/System32/cmd.exe".into())
            .await
            .expect_err("file:// must be rejected");
        assert!(err.contains("http:// and https://"));
    }

    #[test]
    fn verify_installer_path_allows_only_verified_exe_in_updates_dir() {
        let root = TempRoot::new("verify_installer");
        let updates_dir = root.0.join("updates");
        std::fs::create_dir_all(&updates_dir).expect("create updates dir");
        let good_exe = updates_dir.join("Sourcetify-Setup.exe");
        std::fs::write(&good_exe, b"MZ").expect("write good exe");
        let other_exe = root.0.join("evil.exe");
        std::fs::write(&other_exe, b"MZ").expect("write evil exe");

        assert!(verify_installer_path(Some(&good_exe), &good_exe, &updates_dir).is_ok());
        assert!(verify_installer_path(None, &good_exe, &updates_dir).is_err());
        assert!(verify_installer_path(Some(&good_exe), &other_exe, &updates_dir).is_err());
        assert!(verify_installer_path(Some(&other_exe), &other_exe, &updates_dir).is_err());
    }
}
