//! Pure-Rust Spicetify-style Spotify Desktop patcher, backup manager,
//! and theme/extension generator for **Sourcetify**.

pub mod backup;
pub mod catalog;
pub mod config;
pub mod detect;
mod fs_util;
pub mod optimize;
pub mod prefs;
pub mod profiles;
pub mod spa;
pub mod stats;
pub mod user_ext;

use std::path::Path;

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use backup::{
    BackupManifest, compute_file_sha256, ensure_stock_backup, read_backup_manifest,
    record_patched_sha256, restore_stock_files,
};
pub use catalog::{
    ALL_BUTTON_STYLES, ALL_DEBLOAT_FLAGS, ALL_DENSITIES, ALL_EXTENSIONS, ALL_FONT_FAMILIES,
    ALL_MOTION_PROFILES, ALL_PFP_FRAMES, ALL_PLAYER_BAR_STYLES, ALL_THEMES, ElementStyleMeta,
    ExtensionMeta, MotionProfileMeta, ThemeMeta, embedded_font_asset, generate_customization_css,
    generate_extensions_js, generate_extensions_js_with_plugins, generate_perf_css,
    generate_theme_css, generate_theme_css_with_custom, generate_user_extensions_css,
    generate_user_plugin_js,
};
pub use config::{
    CustomThemePalette, DEFAULT_BUTTON_STYLE, DEFAULT_FONT_FAMILY, DEFAULT_MOTION_PROFILE,
    DEFAULT_PFP_FRAME_STYLE, DEFAULT_PLAYER_BAR_STYLE, DEFAULT_THEME_ID, DEFAULT_TRACKLIST_DENSITY,
    PatcherConfig, default_backup_dir, default_config_path, default_enabled_extensions,
    load_config, load_default_config, save_config, save_default_config, sourcetify_data_dir,
};
pub use detect::{
    PatchStatus, SpotifyDetection, SpotifyInstallStatus, detect_spotify,
    detect_spotify_with_candidates,
};
pub use optimize::{
    SpotifyHealth, clear_spotify_cache, clear_spotify_cache_dir, get_spotify_health,
    measure_dir_bytes, spotify_local_data_dir,
};
pub use prefs::{
    is_developer_mode_enabled, read_hardware_acceleration, read_storage_limit_mb,
    set_developer_mode, set_hardware_acceleration, set_storage_limit_mb,
};
pub use profiles::{
    SavedProfile, default_profiles_path, delete_profile, list_profiles, save_profile,
};
pub use spa::{
    SOURCETIFY_END_MARKER, SOURCETIFY_START_MARKER, is_spa_patched, patch_index_html,
    patch_index_html_with_plugins, patch_spa, patch_spa_with_assets, patch_spa_with_config,
    patch_spa_with_config_and_plugins, read_spa_manifest_version, strip_index_html,
};
pub use stats::{
    ListeningStats, TrackPlay, clear_listening_stats, default_stats_path, load_listening_stats,
    record_track_play,
};
pub use user_ext::{
    MAX_PLUGIN_FILE_BYTES, MAX_ZIP_EXTRACTED_BYTES, PluginDiagnostic, SaveUserExtensionInput,
    UserExtensionInfo, UserExtensionManifest, audit_user_extension, default_user_extensions_dir,
    delete_user_extension, import_user_extension_bytes, list_user_extensions,
    load_enabled_user_extensions, resolve_safe_entry, save_user_extension, validate_extension_id,
};

/// Patcher result alias.
pub type Result<T> = std::result::Result<T, PatcherError>;

/// Errors returned by `sourcetify-patcher`.
#[derive(Debug, Error)]
pub enum PatcherError {
    #[error("Spotify Desktop installation not found")]
    SpotifyNotFound,
    #[error(
        "Microsoft Store Spotify is sandboxed and unsupported; install official Spotify Desktop"
    )]
    MicrosoftStoreUnsupported,
    #[error("invalid Spotify installation directory: {0}")]
    InvalidSpotifyPath(String),
    #[error("backup missing or integrity verification failed: {0}")]
    BackupError(String),
    #[error("SPA archive error: {0}")]
    SpaError(String),
    #[error("configuration error: {0}")]
    ConfigError(String),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

/// Summary returned after successfully applying a Sourcetify patch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PatchApplyResult {
    pub detection: SpotifyDetection,
    pub backup_manifest: BackupManifest,
    pub patched_sha256: String,
    pub developer_mode_enabled: bool,
    #[serde(default)]
    pub warnings: Vec<String>,
}

fn require_official_detection(detection: SpotifyDetection) -> Result<SpotifyDetection> {
    match detection.status {
        SpotifyInstallStatus::FoundOfficial => Ok(detection),
        SpotifyInstallStatus::MicrosoftStoreUnsupported => {
            Err(PatcherError::MicrosoftStoreUnsupported)
        }
        SpotifyInstallStatus::NotFound => Err(PatcherError::SpotifyNotFound),
    }
}

/// Applies the configured theme, Anti-Lag/performance CSS, JS extensions, and `prefs`
/// developer mode flag to the detected official Spotify Desktop installation.
pub fn apply_patch(config: &PatcherConfig) -> Result<PatchApplyResult> {
    let custom = config.custom_spotify_path.as_deref().map(Path::new);
    let detection = require_official_detection(detect_spotify(custom))?;
    let backup_dir = default_backup_dir()?;
    apply_patch_to_detection(config, &detection, &backup_dir)
}

/// Applies a Sourcetify patch against an explicit [`SpotifyDetection`] and `backup_dir`.
pub fn apply_patch_to_detection(
    config: &PatcherConfig,
    detection: &SpotifyDetection,
    backup_dir: &Path,
) -> Result<PatchApplyResult> {
    let user_plugins = if config.enabled_user_extensions.is_empty() {
        Vec::new()
    } else {
        default_user_extensions_dir()
            .and_then(|dir| load_enabled_user_extensions(&dir, &config.enabled_user_extensions))
            .unwrap_or_default()
    };
    apply_patch_to_detection_with_plugins(config, detection, backup_dir, &user_plugins)
}

/// Applies a Sourcetify patch against an explicit [`SpotifyDetection`], `backup_dir`, and
/// pre-loaded community extensions slice.
pub fn apply_patch_to_detection_with_plugins(
    config: &PatcherConfig,
    detection: &SpotifyDetection,
    backup_dir: &Path,
    user_plugins: &[UserExtensionInfo],
) -> Result<PatchApplyResult> {
    let xpui_spa = detection.xpui_spa_path.as_deref().ok_or_else(|| {
        PatcherError::InvalidSpotifyPath("Apps\\xpui.spa path missing in detection".into())
    })?;

    ensure_stock_backup(
        backup_dir,
        xpui_spa,
        detection.prefs_path.as_deref(),
        detection.version.as_deref(),
    )?;

    let (patched_sha256, warnings) =
        spa::patch_spa_with_config_and_plugins_ex(xpui_spa, config, user_plugins)?;
    let backup_manifest = record_patched_sha256(backup_dir, &patched_sha256)?;

    let dev_mode = config.enabled_extensions.iter().any(|e| e == "dev-tools");
    if let Some(prefs) = detection.prefs_path.as_deref() {
        set_developer_mode(prefs, dev_mode)?;
        if config.spotify_cache_limit_mb.is_some() {
            set_storage_limit_mb(prefs, config.spotify_cache_limit_mb)?;
        }
        if config.spotify_hardware_acceleration.is_some() {
            set_hardware_acceleration(prefs, config.spotify_hardware_acceleration)?;
        }
    }

    let mut updated_detection = detection.clone();
    updated_detection.xpui_sha256 = Some(patched_sha256.clone());
    updated_detection.patch_status = PatchStatus::Patched;

    Ok(PatchApplyResult {
        detection: updated_detection,
        backup_manifest,
        patched_sha256,
        developer_mode_enabled: dev_mode,
        warnings,
    })
}

/// Restores the SHA-256 verified stock `xpui.spa` and `prefs` for the detected Spotify Desktop.
pub fn restore_stock(custom_path: Option<&Path>) -> Result<SpotifyDetection> {
    let detection = require_official_detection(detect_spotify(custom_path))?;
    let backup_dir = default_backup_dir()?;
    restore_stock_for_detection(&detection, &backup_dir)?;
    Ok(detect_spotify(custom_path))
}

/// Restores stock files for an explicit [`SpotifyDetection`] and `backup_dir`.
pub fn restore_stock_for_detection(detection: &SpotifyDetection, backup_dir: &Path) -> Result<()> {
    let xpui_spa = detection.xpui_spa_path.as_deref().ok_or_else(|| {
        PatcherError::InvalidSpotifyPath("Apps\\xpui.spa path missing in detection".into())
    })?;
    restore_stock_files(backup_dir, xpui_spa, detection.prefs_path.as_deref())
}

#[cfg(test)]
mod tests {
    use std::io::{Read as _, Write as _};

    use zip::write::SimpleFileOptions;
    use zip::{CompressionMethod, ZipArchive, ZipWriter};

    use super::*;

    fn create_mock_xpui_spa(path: &Path, version: &str, extra_marker: &str) -> Vec<u8> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("create Apps dir");
        }
        {
            let f = std::fs::File::create(path).expect("create xpui.spa");
            let mut zip = ZipWriter::new(f);
            let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

            zip.start_file("index.html", opts)
                .expect("start index.html");
            zip.write_all(
                format!(
                    "<!doctype html><html><head><title>Spotify {extra_marker}</title></head><body><div id=\"main\"></div></body></html>"
                )
                .as_bytes(),
            )
            .expect("write index.html");

            zip.start_file("manifest.json", opts)
                .expect("start manifest.json");
            zip.write_all(format!(r#"{{"version":"{version}"}}"#).as_bytes())
                .expect("write manifest.json");

            zip.start_file("xpui.js", opts).expect("start xpui.js");
            zip.write_all(b"console.log('stock spotify');")
                .expect("write xpui.js");

            zip.finish().expect("finish zip");
        }
        std::fs::read(path).expect("read mock xpui.spa bytes")
    }

    #[test]
    fn full_lifecycle_detect_backup_apply_idempotent_update_and_restore_byte_for_byte() {
        let root = tempfile::tempdir().expect("tempdir");
        let spotify_dir = root.path().join("Spotify");
        let apps_dir = spotify_dir.join("Apps");
        let xpui_path = apps_dir.join("xpui.spa");
        let prefs_path = spotify_dir.join("prefs");
        let exe_path = spotify_dir.join("Spotify.exe");
        let backup_dir = root.path().join("Sourcetify").join("backups");

        std::fs::create_dir_all(&apps_dir).expect("create apps");
        std::fs::write(&exe_path, b"MZ").expect("write mock exe");
        let stock_prefs = "app.autologin.username=\"radpower\"\n";
        std::fs::write(&prefs_path, stock_prefs).expect("write stock prefs");
        let stock_bytes = create_mock_xpui_spa(&xpui_path, "1.2.50.335", "v1");

        // 1. Detect stock installation.
        let det1 = detect_spotify_with_candidates(
            None,
            std::slice::from_ref(&spotify_dir),
            &[],
            Some(&spotify_dir),
            None,
            read_backup_manifest(&backup_dir).as_ref(),
        );
        assert_eq!(det1.status, SpotifyInstallStatus::FoundOfficial);
        assert_eq!(det1.patch_status, PatchStatus::Stock);
        assert_eq!(det1.version.as_deref(), Some("1.2.50.335"));

        // 2. Apply patch with dev-tools enabled.
        let mut enabled_extensions = default_enabled_extensions();
        enabled_extensions.push(String::from("dev-tools"));
        let mut cfg = PatcherConfig {
            theme_id: String::from("midnight-violet"),
            enabled_extensions,
            ..PatcherConfig::default()
        };

        let res1 = apply_patch_to_detection(&cfg, &det1, &backup_dir).expect("apply patch");
        assert_eq!(res1.detection.patch_status, PatchStatus::Patched);
        assert!(res1.developer_mode_enabled);
        assert!(is_developer_mode_enabled(&prefs_path).expect("dev mode enabled"));
        assert!(is_spa_patched(&xpui_path).expect("spa patched"));

        // Inspect injected entries inside patched xpui.spa.
        {
            let f = std::fs::File::open(&xpui_path).expect("open patched spa");
            let mut zip = ZipArchive::new(f).expect("zip archive");
            let mut html = String::new();
            zip.by_name("index.html")
                .expect("index.html")
                .read_to_string(&mut html)
                .expect("read html");
            assert_eq!(html.matches(SOURCETIFY_START_MARKER).count(), 1);
            assert!(html.contains("/sourcetify/theme.css"));

            let mut theme = String::new();
            zip.by_name("sourcetify/theme.css")
                .expect("theme.css")
                .read_to_string(&mut theme)
                .expect("read theme");
            assert!(theme.contains("midnight-violet"));
            assert!(theme.contains(".encore-dark-theme"));
        }

        // 3. Re-apply idempotently with a different theme (no duplicate markers or zip entries).
        cfg.theme_id = String::from("daylight-crisp");
        let det2 = detect_spotify_with_candidates(
            None,
            std::slice::from_ref(&spotify_dir),
            &[],
            Some(&spotify_dir),
            None,
            read_backup_manifest(&backup_dir).as_ref(),
        );
        assert_eq!(det2.patch_status, PatchStatus::Patched);

        let res2 = apply_patch_to_detection(&cfg, &det2, &backup_dir).expect("re-apply patch");
        assert_ne!(res1.patched_sha256, res2.patched_sha256);
        assert_eq!(
            res2.backup_manifest.stock_xpui_sha256,
            res1.backup_manifest.stock_xpui_sha256
        );
        {
            let f = std::fs::File::open(&xpui_path).expect("open re-patched spa");
            let mut zip = ZipArchive::new(f).expect("zip archive");
            let theme_count = (0..zip.len())
                .filter(|&i| zip.by_index(i).expect("entry").name() == "sourcetify/theme.css")
                .count();
            assert_eq!(theme_count, 1, "must not duplicate sourcetify/theme.css");
            let mut html = String::new();
            zip.by_name("index.html")
                .expect("index.html")
                .read_to_string(&mut html)
                .expect("read html");
            assert_eq!(html.matches(SOURCETIFY_START_MARKER).count(), 1);
        }

        // 4. Restore stock byte-for-byte!
        restore_stock_for_detection(&det2, &backup_dir).expect("restore stock");
        let restored_bytes = std::fs::read(&xpui_path).expect("read restored spa");
        assert_eq!(restored_bytes, stock_bytes);
        assert_eq!(
            std::fs::read_to_string(&prefs_path).expect("read restored prefs"),
            stock_prefs
        );

        // 5. Simulate Spotify auto-update overwriting xpui.spa with a new stock version -> NeedsRepatch!
        let _ = apply_patch_to_detection(&cfg, &det1, &backup_dir).expect("re-patch before update");
        let new_stock_bytes = create_mock_xpui_spa(&xpui_path, "1.2.52.100", "v2");
        let det_after_update = detect_spotify_with_candidates(
            None,
            std::slice::from_ref(&spotify_dir),
            &[],
            Some(&spotify_dir),
            None,
            read_backup_manifest(&backup_dir).as_ref(),
        );
        assert_eq!(det_after_update.patch_status, PatchStatus::NeedsRepatch);
        assert_eq!(det_after_update.version.as_deref(), Some("1.2.52.100"));

        // Re-patching after Spotify update refreshes the stock backup to v2!
        let res_after_update =
            apply_patch_to_detection(&cfg, &det_after_update, &backup_dir).expect("repatch v2");
        assert_eq!(
            res_after_update.detection.patch_status,
            PatchStatus::Patched
        );
        restore_stock_for_detection(&res_after_update.detection, &backup_dir)
            .expect("restore v2 stock");
        assert_eq!(
            std::fs::read(&xpui_path).expect("v2 bytes"),
            new_stock_bytes
        );

        // 6. Verify CSP-immune custom banner embedding replaces cleanly on re-patch.
        let png_bytes: Vec<u8> = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 1, 2, 3];
        patch_spa_with_assets(
            &xpui_path,
            "/* theme */",
            "/* perf */",
            "/* js */",
            Some(("sourcetify/custom-banner.png", &png_bytes)),
        )
        .expect("embed png banner");
        {
            let f = std::fs::File::open(&xpui_path).expect("open spa with banner");
            let mut zip = ZipArchive::new(f).expect("zip");
            let mut embedded = Vec::new();
            zip.by_name("sourcetify/custom-banner.png")
                .expect("embedded banner")
                .read_to_end(&mut embedded)
                .expect("read embedded");
            assert_eq!(embedded, png_bytes);
        }
        // Re-patch without banner strips old sourcetify/custom-banner.png cleanly.
        patch_spa(&xpui_path, "/* theme2 */", "/* perf2 */", "/* js2 */").expect("repatch clean");
        {
            let f = std::fs::File::open(&xpui_path).expect("open spa without banner");
            let mut zip = ZipArchive::new(f).expect("zip");
            assert!(zip.by_name("sourcetify/custom-banner.png").is_err());
        }
    }

    #[test]
    fn detects_microsoft_store_sandbox_and_not_found() {
        let root = tempfile::tempdir().expect("tempdir");
        let store_dir = root
            .path()
            .join("Packages")
            .join("SpotifyAB.SpotifyMusic_zpdnekdrzrea0");
        std::fs::create_dir_all(&store_dir).expect("create store dir");

        let det_store = detect_spotify_with_candidates(
            None,
            &[root.path().join("MissingOfficial")],
            std::slice::from_ref(&store_dir),
            None,
            None,
            None,
        );
        assert_eq!(
            det_store.status,
            SpotifyInstallStatus::MicrosoftStoreUnsupported
        );
        assert_eq!(det_store.store_package_path, Some(store_dir));

        let det_none = detect_spotify_with_candidates(
            None,
            &[root.path().join("Missing1")],
            &[root.path().join("MissingStore")],
            None,
            None,
            None,
        );
        assert_eq!(det_none.status, SpotifyInstallStatus::NotFound);
    }

    #[test]
    fn user_extension_save_list_patch_spa_and_delete_lifecycle() {
        let root = tempfile::tempdir().expect("tempdir");
        let ext_dir = root.path().join("extensions");
        let spotify_dir = root.path().join("Spotify");
        let xpui_path = spotify_dir.join("Apps").join("xpui.spa");
        let backup_dir = root.path().join("backups");
        let _ = create_mock_xpui_spa(&xpui_path, "1.3.13.400", "stock");

        let saved = save_user_extension(
            &ext_dir,
            &SaveUserExtensionInput {
                id: "track-toast".into(),
                name: "Track Toast".into(),
                version: "1.0.0".into(),
                author: "community".into(),
                description: "Displays track notifications".into(),
                js_code: "Sourcetify.onDomChange(() => { const t = Sourcetify.getCurrentTrack(); if (t) Sourcetify.showToast(t.title); });".into(),
                css_code: ".track-toast-badge { border: 1px solid #7fe3c4; }".into(),
            },
        )
        .expect("save user extension");
        assert_eq!(saved.id, "track-toast");

        let listed = list_user_extensions(&ext_dir).expect("list");
        assert_eq!(listed.len(), 1);

        let cfg = PatcherConfig {
            enabled_user_extensions: vec![String::from("track-toast")],
            ..PatcherConfig::default()
        };
        let enabled = load_enabled_user_extensions(&ext_dir, &cfg.enabled_user_extensions)
            .expect("load enabled");
        let det = detect_spotify_with_candidates(
            None,
            std::slice::from_ref(&spotify_dir),
            &[],
            Some(&spotify_dir),
            None,
            None,
        );
        let _ = apply_patch_to_detection_with_plugins(&cfg, &det, &backup_dir, &enabled)
            .expect("patch spa with user plugin");

        {
            let f = std::fs::File::open(&xpui_path).expect("open patched spa");
            let mut zip = ZipArchive::new(f).expect("zip");
            let mut theme = String::new();
            zip.by_name("sourcetify/theme.css")
                .expect("theme.css")
                .read_to_string(&mut theme)
                .expect("read theme");
            assert!(theme.contains(".track-toast-badge"));

            let mut html = String::new();
            zip.by_name("index.html")
                .expect("index.html")
                .read_to_string(&mut html)
                .expect("read html");
            assert!(html.contains("/sourcetify/plugins/track-toast.js"));

            let mut js = String::new();
            zip.by_name("sourcetify/extensions.js")
                .expect("extensions.js")
                .read_to_string(&mut js)
                .expect("read js");
            assert!(js.contains("window.__sourcetifyApi"));
            assert!(!js.contains("const __pluginId = \"track-toast\";"));

            let mut plugin_js = String::new();
            zip.by_name("sourcetify/plugins/track-toast.js")
                .expect("plugin js")
                .read_to_string(&mut plugin_js)
                .expect("read plugin js");
            assert!(plugin_js.contains("const __pluginId = \"track-toast\";"));
            assert!(plugin_js.contains("Sourcetify.getCurrentTrack()"));
        }

        delete_user_extension(&ext_dir, "track-toast").expect("delete user ext");
        assert!(
            list_user_extensions(&ext_dir)
                .expect("list after delete")
                .is_empty()
        );
    }
}
