//! Tauri v2 IPC commands bridging the Superino React frontend with
//! `sourcetify-patcher` and `sourcetify-updater`.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use sourcetify_patcher::{
    ALL_BUTTON_STYLES, ALL_EXTENSIONS, ALL_MOTION_PROFILES, ALL_PFP_FRAMES, ALL_PLAYER_BAR_STYLES,
    ALL_PROFILE_BANNERS, ALL_THEMES, BackupManifest, ElementStyleMeta, ExtensionMeta,
    MotionProfileMeta, PatchApplyResult, PatcherConfig, SaveUserExtensionInput, SpotifyDetection,
    ThemeMeta, UserExtensionInfo, default_backup_dir, default_config_path,
    default_user_extensions_dir, load_config, load_default_config, read_backup_manifest,
    save_config as save_patcher_config, save_default_config,
};
use sourcetify_updater::{
    DEFAULT_GITHUB_REPO, UpdateInfo, UpdateStatus, check_latest_release,
    download_update as dl_update, launch_installer,
};
use tauri::{AppHandle, Emitter};
use tracing::{info, warn};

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
    pub profile_banners: Vec<ElementStyleMeta>,
    pub pfp_frames: Vec<ElementStyleMeta>,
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
            profile_banners: ALL_PROFILE_BANNERS.to_vec(),
            pfp_frames: ALL_PFP_FRAMES.to_vec(),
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
}

impl From<PatchApplyResult> for PatchResult {
    fn from(res: PatchApplyResult) -> Self {
        Self {
            detection: res.detection,
            backup_manifest: res.backup_manifest,
            patched_sha256: res.patched_sha256,
            developer_mode_enabled: res.developer_mode_enabled,
            spotify_restarted: false,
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

    Ok(SystemState {
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        github_repo: DEFAULT_GITHUB_REPO.to_string(),
        config,
        detection,
        backup,
        catalog: CatalogSnapshot::current(),
        user_extensions,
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
pub async fn set_custom_spotify_path(path: Option<String>) -> Result<SystemState, String> {
    let normalized = normalize_optional_path(path);
    tokio::task::spawn_blocking(move || {
        let mut config = load_default_config().map_err(|e| e.to_string())?;
        config.custom_spotify_path = normalized;
        save_default_config(&config).map_err(|e| e.to_string())?;
        build_system_state_sync()
    })
    .await
    .map_err(|e| format!("failed to update custom Spotify path: {e}"))?
}

/// Persists [`PatcherConfig`] to `%LOCALAPPDATA%\Sourcetify\config.json`.
#[tauri::command]
pub async fn save_config(config: PatcherConfig) -> Result<PatcherConfig, String> {
    tokio::task::spawn_blocking(move || {
        save_default_config(&config).map_err(|e| e.to_string())?;
        Ok(config)
    })
    .await
    .map_err(|e| format!("failed to save configuration: {e}"))?
}

/// Saves optional `config`, patches Spotify Desktop (`Apps\xpui.spa` + `prefs`),
/// and automatically restarts Spotify if it was already running.
#[tauri::command]
pub async fn apply_patch(config: Option<PatcherConfig>) -> Result<PatchResult, String> {
    tokio::task::spawn_blocking(move || {
        let cfg = match config {
            Some(c) => {
                save_default_config(&c).map_err(|e| e.to_string())?;
                c
            }
            None => load_default_config().map_err(|e| e.to_string())?,
        };
        let was_running = stop_spotify_if_running();
        let res = sourcetify_patcher::apply_patch(&cfg).map_err(|e| e.to_string())?;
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
pub async fn restore_stock() -> Result<SystemState, String> {
    tokio::task::spawn_blocking(move || {
        let cfg = load_default_config().map_err(|e| e.to_string())?;
        let custom = normalize_optional_path(cfg.custom_spotify_path);
        let was_running = stop_spotify_if_running();
        let det = sourcetify_patcher::restore_stock(custom.as_deref().map(Path::new))
            .map_err(|e| e.to_string())?;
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
    if !(trimmed.starts_with("https://") || trimmed.starts_with("http://")) {
        return Err(String::from(
            "only http:// and https:// URLs can be opened externally",
        ));
    }
    tokio::task::spawn_blocking(move || {
        open::that(&trimmed).map_err(|e| format!("failed to open external URL: {e}"))
    })
    .await
    .map_err(|e| format!("open_external_url task failed: {e}"))?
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
pub async fn download_update(app: AppHandle, info: UpdateInfo) -> Result<UpdateStatus, String> {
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

    Ok(UpdateStatus::ReadyToInstall {
        info,
        installer_path: path.display().to_string(),
    })
}

/// Launches the downloaded installer detached with `--update` and exits Sourcetify cleanly.
#[tauri::command]
pub async fn install_update(app: AppHandle, installer_path: String) -> Result<(), String> {
    let path = PathBuf::from(&installer_path);
    tokio::task::spawn_blocking(move || launch_installer(&path))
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
pub async fn save_user_extension(input: SaveUserExtensionInput) -> Result<SystemState, String> {
    tokio::task::spawn_blocking(move || {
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
    file_name: String,
    bytes: Vec<u8>,
) -> Result<SystemState, String> {
    tokio::task::spawn_blocking(move || {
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
pub async fn delete_user_extension(id: String) -> Result<SystemState, String> {
    tokio::task::spawn_blocking(move || {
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
        assert_eq!(cat.themes.len(), 14);
        assert_eq!(cat.extensions.len(), 14);
        assert_eq!(cat.motion_profiles.len(), 3);
        assert_eq!(cat.player_bar_styles.len(), 12);
        assert_eq!(cat.button_styles.len(), 7);
        assert_eq!(cat.profile_banners.len(), 10);
        assert_eq!(cat.pfp_frames.len(), 10);
    }

    #[test]
    fn app_version_is_v050_and_matches_cargo_package() {
        assert_eq!(get_app_version(), "0.5.3");
        assert_eq!(get_app_version(), env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn system_state_and_user_extension_lifecycle_auto_enables_and_cleans_up() {
        let root = TempRoot::new("user_ext");
        let cfg_path = root.0.join("config.json");
        let ext_dir = root.0.join("extensions");

        let initial = build_system_state_with(&cfg_path, &ext_dir, None).expect("initial state");
        assert_eq!(initial.app_version, "0.5.3");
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
}
