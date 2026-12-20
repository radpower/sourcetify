use std::fs::{File, OpenOptions};
use std::io::Write as _;
use std::path::Path;

use crate::Result;
use crate::fs_util::{replace_file_atomic, unique_tmp_path};

const DEV_MODE_KEY: &str = "app.enable-developer-mode";
const STORAGE_SIZE_KEY: &str = "storage.size";
const HW_ACCEL_KEY: &str = "ui.hardware_acceleration";

/// Reads a single `key=value` entry from Spotify's `prefs` file if present.
pub fn read_pref_key(prefs_path: &Path, key: &str) -> Result<Option<String>> {
    if !prefs_path.is_file() {
        return Ok(None);
    }
    let content = std::fs::read_to_string(prefs_path)?;
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some((k, v)) = trimmed.split_once('=')
            && k.trim() == key
        {
            return Ok(Some(v.trim().to_string()));
        }
    }
    Ok(None)
}

/// Idempotently sets or removes a `key=value` entry in Spotify's `prefs` file while preserving
/// existing entries and line ending style. Returns `true` if the file was modified.
pub fn set_pref_key(prefs_path: &Path, key: &str, value: Option<&str>) -> Result<bool> {
    if !prefs_path.exists() && value.is_none() {
        return Ok(false);
    }

    let existing = if prefs_path.is_file() {
        std::fs::read_to_string(prefs_path)?
    } else {
        String::new()
    };

    let newline = if existing.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };

    let mut found = false;
    let mut out_lines: Vec<String> = Vec::new();
    for line in existing.lines() {
        if let Some((k, _)) = line.trim().split_once('=')
            && k.trim() == key
        {
            if let Some(val) = value
                && !found
            {
                out_lines.push(format!("{key}={val}"));
                found = true;
            }
            continue;
        }
        out_lines.push(line.to_string());
    }

    if let Some(val) = value
        && !found
    {
        out_lines.push(format!("{key}={val}"));
    }

    let mut updated = out_lines.join(newline);
    if !updated.is_empty() {
        updated.push_str(newline);
    }

    if updated == existing {
        return Ok(false);
    }

    if let Some(parent) = prefs_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp_path = unique_tmp_path(prefs_path, "prefs");
    let write_res = (|| -> std::io::Result<()> {
        let mut f: File = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp_path)?;
        f.write_all(updated.as_bytes())?;
        f.sync_all()?;
        Ok(())
    })();
    if let Err(err) = write_res {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(err.into());
    }
    replace_file_atomic(&tmp_path, prefs_path)?;
    Ok(true)
}

/// Checks whether `app.enable-developer-mode=true` is currently set in Spotify's `prefs` file.
pub fn is_developer_mode_enabled(prefs_path: &Path) -> Result<bool> {
    Ok(read_pref_key(prefs_path, DEV_MODE_KEY)?.is_some_and(|v| v.eq_ignore_ascii_case("true")))
}

/// Idempotently sets `app.enable-developer-mode` in Spotify's `prefs` file.
pub fn set_developer_mode(prefs_path: &Path, enabled: bool) -> Result<bool> {
    set_pref_key(
        prefs_path,
        DEV_MODE_KEY,
        Some(if enabled { "true" } else { "false" }),
    )
}

/// Reads `storage.size` (in MiB) from Spotify's `prefs` file.
pub fn read_storage_limit_mb(prefs_path: &Path) -> Result<Option<u32>> {
    Ok(read_pref_key(prefs_path, STORAGE_SIZE_KEY)?.and_then(|v| v.parse::<u32>().ok()))
}

/// Sets or clears Spotify's `storage.size=<mb>` cache cap in `prefs`.
pub fn set_storage_limit_mb(prefs_path: &Path, mb: Option<u32>) -> Result<bool> {
    let formatted = mb.map(|n| n.clamp(256, 32_768).to_string());
    set_pref_key(prefs_path, STORAGE_SIZE_KEY, formatted.as_deref())
}

/// Reads `ui.hardware_acceleration` from Spotify's `prefs` file.
pub fn read_hardware_acceleration(prefs_path: &Path) -> Result<Option<bool>> {
    Ok(read_pref_key(prefs_path, HW_ACCEL_KEY)?.and_then(|v| {
        if v.eq_ignore_ascii_case("true") {
            Some(true)
        } else if v.eq_ignore_ascii_case("false") {
            Some(false)
        } else {
            None
        }
    }))
}

/// Sets or clears Spotify's `ui.hardware_acceleration` flag in `prefs`.
pub fn set_hardware_acceleration(prefs_path: &Path, enabled: Option<bool>) -> Result<bool> {
    let val = enabled.map(|b| if b { "true" } else { "false" });
    set_pref_key(prefs_path, HW_ACCEL_KEY, val)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sets_and_toggles_developer_mode_idempotently() {
        let dir = tempfile::tempdir().expect("tempdir");
        let prefs = dir.path().join("prefs");
        std::fs::write(
            &prefs,
            "app.autologin.username=\"ferris\"\r\naudio.volume=85\r\n",
        )
        .expect("write prefs");

        assert!(!is_developer_mode_enabled(&prefs).expect("check false"));
        assert!(set_developer_mode(&prefs, true).expect("enable dev mode"));
        assert!(is_developer_mode_enabled(&prefs).expect("check true"));

        // Second call is idempotent and reports no change.
        assert!(!set_developer_mode(&prefs, true).expect("idempotent"));

        let text = std::fs::read_to_string(&prefs).expect("read prefs");
        assert!(text.contains("app.autologin.username=\"ferris\"\r\n"));
        assert!(text.contains("audio.volume=85\r\n"));
        assert!(text.contains("app.enable-developer-mode=true\r\n"));
    }

    #[test]
    fn sets_and_clears_storage_limit_and_hardware_acceleration() {
        let dir = tempfile::tempdir().expect("tempdir");
        let prefs = dir.path().join("prefs");
        std::fs::write(&prefs, "audio.volume=90\n").expect("write prefs");

        assert!(set_storage_limit_mb(&prefs, Some(1024)).expect("set storage"));
        assert_eq!(read_storage_limit_mb(&prefs).expect("read"), Some(1024));
        assert!(set_hardware_acceleration(&prefs, Some(false)).expect("set hw accel"));
        assert_eq!(
            read_hardware_acceleration(&prefs).expect("read hw"),
            Some(false)
        );

        assert!(set_storage_limit_mb(&prefs, None).expect("clear storage"));
        assert_eq!(read_storage_limit_mb(&prefs).expect("read cleared"), None);
        assert!(set_hardware_acceleration(&prefs, None).expect("clear hw"));
        assert_eq!(
            read_hardware_acceleration(&prefs).expect("read hw cleared"),
            None
        );

        let text = std::fs::read_to_string(&prefs).expect("read prefs");
        assert!(text.contains("audio.volume=90"));
        assert!(!text.contains("storage.size="));
        assert!(!text.contains("ui.hardware_acceleration="));
    }
}
