use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::backup::{BackupManifest, compute_file_sha256, read_backup_manifest};
use crate::config::default_backup_dir;
use crate::spa::{is_spa_patched, read_spa_manifest_version};

/// Availability status of Spotify Desktop on the system.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpotifyInstallStatus {
    FoundOfficial,
    MicrosoftStoreUnsupported,
    NotFound,
}

/// Current patch state of `Apps\xpui.spa`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PatchStatus {
    Stock,
    Patched,
    NeedsRepatch,
}

/// Complete detection report returned to the Tauri IPC layer and frontend dashboard.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpotifyDetection {
    pub status: SpotifyInstallStatus,
    pub install_dir: Option<PathBuf>,
    pub prefs_path: Option<PathBuf>,
    pub xpui_spa_path: Option<PathBuf>,
    pub spotify_exe_path: Option<PathBuf>,
    pub version: Option<String>,
    pub xpui_sha256: Option<String>,
    pub patch_status: PatchStatus,
    pub store_package_path: Option<PathBuf>,
}

fn is_windows_apps_store_path(path: &Path) -> bool {
    let lower = path.to_string_lossy().to_ascii_lowercase();
    lower.contains("windowsapps") && lower.contains("spotifyab")
}

fn normalize_install_dir(candidate: &Path) -> PathBuf {
    if candidate.is_file()
        && candidate
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.eq_ignore_ascii_case("Spotify.exe"))
    {
        return candidate
            .parent()
            .map_or_else(|| candidate.to_path_buf(), Path::to_path_buf);
    }
    candidate.to_path_buf()
}

fn has_valid_xpui_spa(install_dir: &Path) -> Option<PathBuf> {
    let spa = install_dir.join("Apps").join("xpui.spa");
    if spa.is_file() { Some(spa) } else { None }
}

fn resolve_prefs_path(
    install_dir: &Path,
    default_appdata_spotify: Option<&Path>,
) -> Option<PathBuf> {
    let local_prefs = install_dir.join("prefs");
    if local_prefs.is_file() {
        return Some(local_prefs);
    }
    if let Some(appdata) = default_appdata_spotify {
        let appdata_prefs = appdata.join("prefs");
        if appdata_prefs.is_file() {
            return Some(appdata_prefs);
        }
        if appdata.is_dir() {
            return Some(appdata_prefs);
        }
    }
    Some(local_prefs)
}

fn read_version_fallback(
    install_dir: &Path,
    xpui_spa: &Path,
    reg_version: Option<&str>,
) -> Option<String> {
    if let Some(ver) = read_spa_manifest_version(xpui_spa) {
        return Some(ver);
    }
    let version_txt = install_dir.join("version.txt");
    if let Ok(raw) = std::fs::read_to_string(version_txt) {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }
    reg_version.map(str::to_string)
}

fn classify_patch_status(
    xpui_spa: &Path,
    xpui_sha256: Option<&str>,
    backup_manifest: Option<&BackupManifest>,
) -> PatchStatus {
    if is_spa_patched(xpui_spa).unwrap_or(false) {
        return PatchStatus::Patched;
    }

    if let Some(_current) = xpui_sha256
        && let Some(manifest) = backup_manifest
        && manifest.patched_xpui_sha256.is_some()
    {
        // A prior patch was recorded, and Spotify replaced xpui.spa with a stock build.
        return PatchStatus::NeedsRepatch;
    }

    PatchStatus::Stock
}

/// Platform-agnostic detection engine tested directly with `tempfile` fixtures.
#[must_use]
pub fn detect_spotify_with_candidates(
    custom_path: Option<&Path>,
    official_candidates: &[PathBuf],
    store_candidates: &[PathBuf],
    default_appdata_spotify: Option<&Path>,
    registry_version: Option<&str>,
    backup_manifest: Option<&BackupManifest>,
) -> SpotifyDetection {
    // 1. Check explicit custom path first if provided.
    if let Some(raw_custom) = custom_path.filter(|p| !p.as_os_str().is_empty()) {
        let norm = normalize_install_dir(raw_custom);
        if is_windows_apps_store_path(&norm) {
            return SpotifyDetection {
                status: SpotifyInstallStatus::MicrosoftStoreUnsupported,
                install_dir: None,
                prefs_path: None,
                xpui_spa_path: None,
                spotify_exe_path: None,
                version: None,
                xpui_sha256: None,
                patch_status: PatchStatus::Stock,
                store_package_path: Some(norm),
            };
        }
        if let Some(xpui_spa) = has_valid_xpui_spa(&norm) {
            let exe = norm.join("Spotify.exe");
            let spotify_exe_path = exe.is_file().then_some(exe);
            let prefs_path = resolve_prefs_path(&norm, default_appdata_spotify);
            let xpui_sha256 = compute_file_sha256(&xpui_spa).ok();
            let version = read_version_fallback(&norm, &xpui_spa, registry_version);
            let patch_status =
                classify_patch_status(&xpui_spa, xpui_sha256.as_deref(), backup_manifest);
            return SpotifyDetection {
                status: SpotifyInstallStatus::FoundOfficial,
                install_dir: Some(norm),
                prefs_path,
                xpui_spa_path: Some(xpui_spa),
                spotify_exe_path,
                version,
                xpui_sha256,
                patch_status,
                store_package_path: None,
            };
        }
        return SpotifyDetection {
            status: SpotifyInstallStatus::NotFound,
            install_dir: None,
            prefs_path: None,
            xpui_spa_path: None,
            spotify_exe_path: None,
            version: None,
            xpui_sha256: None,
            patch_status: PatchStatus::Stock,
            store_package_path: None,
        };
    }

    // 2. Scan standard official desktop candidate directories.
    for candidate in official_candidates {
        let norm = normalize_install_dir(candidate);
        if is_windows_apps_store_path(&norm) {
            continue;
        }
        if let Some(xpui_spa) = has_valid_xpui_spa(&norm) {
            let exe = norm.join("Spotify.exe");
            let spotify_exe_path = exe.is_file().then_some(exe);
            let prefs_path = resolve_prefs_path(&norm, default_appdata_spotify);
            let xpui_sha256 = compute_file_sha256(&xpui_spa).ok();
            let version = read_version_fallback(&norm, &xpui_spa, registry_version);
            let patch_status =
                classify_patch_status(&xpui_spa, xpui_sha256.as_deref(), backup_manifest);
            return SpotifyDetection {
                status: SpotifyInstallStatus::FoundOfficial,
                install_dir: Some(norm),
                prefs_path,
                xpui_spa_path: Some(xpui_spa),
                spotify_exe_path,
                version,
                xpui_sha256,
                patch_status,
                store_package_path: None,
            };
        }
    }

    // 3. Check for sandboxed Microsoft Store Spotify installations.
    if let Some(store_dir) = store_candidates.iter().find(|p| p.exists()) {
        return SpotifyDetection {
            status: SpotifyInstallStatus::MicrosoftStoreUnsupported,
            install_dir: None,
            prefs_path: None,
            xpui_spa_path: None,
            spotify_exe_path: None,
            version: None,
            xpui_sha256: None,
            patch_status: PatchStatus::Stock,
            store_package_path: Some(store_dir.clone()),
        };
    }

    SpotifyDetection {
        status: SpotifyInstallStatus::NotFound,
        install_dir: None,
        prefs_path: None,
        xpui_spa_path: None,
        spotify_exe_path: None,
        version: None,
        xpui_sha256: None,
        patch_status: PatchStatus::Stock,
        store_package_path: None,
    }
}

#[cfg(windows)]
fn split_reg_string_value(rest: &str) -> Option<String> {
    rest.split_once("REG_EXPAND_SZ")
        .or_else(|| rest.split_once("REG_SZ"))
        .map(|(_, val)| expand_windows_env_vars(val.trim()))
}

#[cfg(windows)]
fn expand_windows_env_vars(input: &str) -> String {
    let mut out = input.to_string();
    for var in [
        "APPDATA",
        "LOCALAPPDATA",
        "USERPROFILE",
        "ProgramFiles",
        "ProgramFiles(x86)",
    ] {
        let token = format!("%{var}%");
        if out
            .to_ascii_lowercase()
            .contains(&token.to_ascii_lowercase())
            && let Ok(val) = std::env::var(var)
        {
            let lower_out = out.to_ascii_lowercase();
            let lower_tok = token.to_ascii_lowercase();
            let mut replaced = String::with_capacity(out.len());
            let mut cursor = 0;
            while let Some(pos) = lower_out[cursor..].find(&lower_tok) {
                replaced.push_str(&out[cursor..cursor + pos]);
                replaced.push_str(&val);
                cursor += pos + token.len();
            }
            replaced.push_str(&out[cursor..]);
            out = replaced;
        }
    }
    out
}

#[cfg(windows)]
fn query_windows_registry_spotify() -> (Option<PathBuf>, Option<String>) {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let keys = [
        r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Spotify",
        r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Spotify",
        r"HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\Spotify",
    ];

    for key in keys {
        let Ok(output) = Command::new("reg")
            .args(["query", key])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        else {
            continue;
        };
        if !output.status.success() {
            continue;
        }
        let stdout = String::from_utf8_lossy(&output.stdout);
        let mut install_loc = None;
        let mut display_icon = None;
        let mut display_version = None;

        for line in stdout.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("InstallLocation")
                && let Some(val) = split_reg_string_value(rest)
            {
                install_loc = Some(PathBuf::from(val));
            } else if let Some(rest) = trimmed.strip_prefix("DisplayIcon")
                && let Some(val) = split_reg_string_value(rest)
            {
                let clean = val.trim().trim_matches('"');
                let exe_path = clean.split(',').next().unwrap_or(clean).trim();
                display_icon = Some(PathBuf::from(exe_path));
            } else if let Some(rest) = trimmed.strip_prefix("DisplayVersion")
                && let Some(val) = split_reg_string_value(rest)
            {
                display_version = Some(val);
            }
        }

        if let Some(loc) = install_loc.or(display_icon) {
            return (Some(normalize_install_dir(&loc)), display_version);
        }
    }

    (None, None)
}

#[cfg(not(windows))]
fn query_windows_registry_spotify() -> (Option<PathBuf>, Option<String>) {
    (None, None)
}

fn find_store_spotify_packages() -> Vec<PathBuf> {
    let mut found = Vec::new();
    if let Some(local_app_data) = dirs::data_local_dir() {
        let packages = local_app_data.join("Packages");
        if let Ok(entries) = std::fs::read_dir(packages) {
            for entry in entries.flatten() {
                let name = entry.file_name();
                if name
                    .to_string_lossy()
                    .to_ascii_lowercase()
                    .starts_with("spotifyab.")
                {
                    found.push(entry.path());
                }
            }
        }
    }
    if let Ok(program_files) = std::env::var("ProgramFiles") {
        let win_apps = PathBuf::from(program_files).join("WindowsApps");
        if let Ok(entries) = std::fs::read_dir(win_apps) {
            for entry in entries.flatten() {
                let name = entry.file_name();
                if name
                    .to_string_lossy()
                    .to_ascii_lowercase()
                    .starts_with("spotifyab.")
                {
                    found.push(entry.path());
                }
            }
        }
    }
    found
}

/// Detects Spotify Desktop on the current Windows host using standard paths, Registry,
/// and optional `custom_path`.
#[must_use]
pub fn detect_spotify(custom_path: Option<&Path>) -> SpotifyDetection {
    let mut official_candidates = Vec::new();
    let appdata_spotify = dirs::config_dir().map(|d| d.join("Spotify"));

    if let Some(ref appdata) = appdata_spotify {
        official_candidates.push(appdata.clone());
    }
    if let Some(local_app_data) = dirs::data_local_dir() {
        official_candidates.push(local_app_data.join("Spotify"));
        official_candidates.push(local_app_data.join("Programs").join("Spotify"));
    }
    let (reg_path, reg_version) = query_windows_registry_spotify();
    if let Some(path) = reg_path {
        official_candidates.push(path);
    }

    let store_candidates = find_store_spotify_packages();
    let backup_manifest = default_backup_dir()
        .ok()
        .and_then(|dir| read_backup_manifest(&dir));

    detect_spotify_with_candidates(
        custom_path,
        &official_candidates,
        &store_candidates,
        appdata_spotify.as_deref(),
        reg_version.as_deref(),
        backup_manifest.as_ref(),
    )
}
