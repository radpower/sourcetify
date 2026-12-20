use std::fmt::Write as _;
use std::fs::File;
use std::io::Read as _;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::fs_util::{replace_file_atomic, unique_tmp_path};
use crate::spa::is_spa_patched;
use crate::{PatcherError, Result};

const MANIFEST_FILENAME: &str = "manifest.json";
const STOCK_SPA_BACKUP_FILENAME: &str = "xpui.spa.stock";
const STOCK_PREFS_BACKUP_FILENAME: &str = "prefs.stock";

/// Metadata tracking the backed-up stock `Apps\xpui.spa` and `prefs` files.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupManifest {
    pub stock_xpui_sha256: String,
    #[serde(default)]
    pub patched_xpui_sha256: Option<String>,
    #[serde(default)]
    pub spotify_version: Option<String>,
    pub backed_up_at_epoch_secs: u64,
    #[serde(default)]
    pub has_prefs_backup: bool,
}

fn now_epoch_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Computes the lowercase 64-char SHA-256 hex digest of a file on disk.
pub fn compute_file_sha256(path: &Path) -> Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0_u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for b in digest {
        let _ = write!(&mut hex, "{b:02x}");
    }
    Ok(hex)
}

/// Reads the persisted [`BackupManifest`] from `backup_dir`, if present and valid.
#[must_use]
pub fn read_backup_manifest(backup_dir: &Path) -> Option<BackupManifest> {
    let manifest_path = backup_dir.join(MANIFEST_FILENAME);
    let raw = std::fs::read_to_string(manifest_path).ok()?;
    serde_json::from_str(&raw).ok()
}

fn write_manifest(backup_dir: &Path, manifest: &BackupManifest) -> Result<()> {
    let manifest_path = backup_dir.join(MANIFEST_FILENAME);
    let tmp_path = unique_tmp_path(&manifest_path, "manifest");
    let json = serde_json::to_string_pretty(manifest)
        .map_err(|err| PatcherError::BackupError(err.to_string()))?;
    if let Err(err) = std::fs::write(&tmp_path, json.as_bytes()) {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(err.into());
    }
    replace_file_atomic(&tmp_path, &manifest_path)?;
    Ok(())
}

fn copy_atomic_verified(src: &Path, dst: &Path, expected_sha256: &str) -> Result<()> {
    if let Some(parent) = dst.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = unique_tmp_path(dst, "copy");
    if let Err(err) = std::fs::copy(src, &tmp) {
        let _ = std::fs::remove_file(&tmp);
        return Err(err.into());
    }
    let actual_sha = match compute_file_sha256(&tmp) {
        Ok(sha) => sha,
        Err(err) => {
            let _ = std::fs::remove_file(&tmp);
            return Err(err);
        }
    };
    if !actual_sha.eq_ignore_ascii_case(expected_sha256) {
        let _ = std::fs::remove_file(&tmp);
        return Err(PatcherError::BackupError(format!(
            "SHA-256 verification mismatch copying {} to {}",
            src.display(),
            dst.display()
        )));
    }
    replace_file_atomic(&tmp, dst)?;
    Ok(())
}

/// Ensures a SHA-256 verified stock backup of `xpui.spa` (and `prefs`, if present) exists
/// inside `backup_dir`. Automatically refreshes the stock backup if Spotify updated `xpui.spa`.
pub fn ensure_stock_backup(
    backup_dir: &Path,
    xpui_spa_path: &Path,
    prefs_path: Option<&Path>,
    spotify_version: Option<&str>,
) -> Result<BackupManifest> {
    if !xpui_spa_path.is_file() {
        return Err(PatcherError::BackupError(format!(
            "xpui.spa not found at {}",
            xpui_spa_path.display()
        )));
    }

    std::fs::create_dir_all(backup_dir)?;
    let spa_backup_path = backup_dir.join(STOCK_SPA_BACKUP_FILENAME);
    let prefs_backup_path = backup_dir.join(STOCK_PREFS_BACKUP_FILENAME);

    let current_sha = compute_file_sha256(xpui_spa_path)?;
    let spa_is_patched = is_spa_patched(xpui_spa_path)?;

    if spa_is_patched {
        let existing = read_backup_manifest(backup_dir).ok_or_else(|| {
            PatcherError::BackupError(
                "xpui.spa is already patched but no stock backup manifest was found".into(),
            )
        })?;
        if !spa_backup_path.is_file() {
            return Err(PatcherError::BackupError(
                "stock xpui.spa backup file is missing".into(),
            ));
        }
        let backup_sha = compute_file_sha256(&spa_backup_path)?;
        if backup_sha != existing.stock_xpui_sha256 {
            return Err(PatcherError::BackupError(
                "stock xpui.spa backup failed SHA-256 integrity check".into(),
            ));
        }
        return Ok(existing);
    }

    // Current xpui.spa is stock. Check if we already have an exact verified backup for it.
    if let Some(existing) = read_backup_manifest(backup_dir)
        && existing.stock_xpui_sha256 == current_sha
        && spa_backup_path.is_file()
        && compute_file_sha256(&spa_backup_path).is_ok_and(|sha| sha == current_sha)
    {
        return Ok(existing);
    }

    // Create / refresh stock backup (fresh install or post-Spotify update).
    copy_atomic_verified(xpui_spa_path, &spa_backup_path, &current_sha)?;

    let mut has_prefs_backup = prefs_backup_path.is_file();
    if !has_prefs_backup
        && let Some(prefs) = prefs_path
        && prefs.is_file()
    {
        let prefs_sha = compute_file_sha256(prefs)?;
        copy_atomic_verified(prefs, &prefs_backup_path, &prefs_sha)?;
        has_prefs_backup = true;
    }

    let manifest = BackupManifest {
        stock_xpui_sha256: current_sha,
        patched_xpui_sha256: None,
        spotify_version: spotify_version.map(str::to_string),
        backed_up_at_epoch_secs: now_epoch_secs(),
        has_prefs_backup,
    };
    write_manifest(backup_dir, &manifest)?;
    Ok(manifest)
}

/// Records the SHA-256 of the newly patched `xpui.spa` inside the backup manifest.
pub fn record_patched_sha256(backup_dir: &Path, patched_sha256: &str) -> Result<BackupManifest> {
    let mut manifest = read_backup_manifest(backup_dir).ok_or_else(|| {
        PatcherError::BackupError("cannot record patched hash without stock backup manifest".into())
    })?;
    manifest.patched_xpui_sha256 = Some(patched_sha256.to_string());
    write_manifest(backup_dir, &manifest)?;
    Ok(manifest)
}

/// Restores the SHA-256 verified stock `xpui.spa` (and `prefs`, if backed up) atomically.
pub fn restore_stock_files(
    backup_dir: &Path,
    xpui_spa_path: &Path,
    prefs_path: Option<&Path>,
) -> Result<()> {
    let mut manifest = read_backup_manifest(backup_dir).ok_or_else(|| {
        PatcherError::BackupError("no stock backup manifest found to restore from".into())
    })?;

    let spa_backup_path = backup_dir.join(STOCK_SPA_BACKUP_FILENAME);
    if !spa_backup_path.is_file() {
        return Err(PatcherError::BackupError(format!(
            "stock backup missing at {}",
            spa_backup_path.display()
        )));
    }

    copy_atomic_verified(&spa_backup_path, xpui_spa_path, &manifest.stock_xpui_sha256)?;

    let prefs_backup_path = backup_dir.join(STOCK_PREFS_BACKUP_FILENAME);
    if manifest.has_prefs_backup
        && prefs_backup_path.is_file()
        && let Some(target_prefs) = prefs_path
    {
        let prefs_sha = compute_file_sha256(&prefs_backup_path)?;
        copy_atomic_verified(&prefs_backup_path, target_prefs, &prefs_sha)?;
    }

    manifest.patched_xpui_sha256 = None;
    write_manifest(backup_dir, &manifest)?;
    Ok(())
}
