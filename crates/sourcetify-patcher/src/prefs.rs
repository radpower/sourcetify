use std::fs::{File, OpenOptions};
use std::io::Write as _;
use std::path::Path;

use crate::Result;
use crate::fs_util::{replace_file_atomic, unique_tmp_path};

const DEV_MODE_KEY: &str = "app.enable-developer-mode";

/// Checks whether `app.enable-developer-mode=true` is currently set in Spotify's `prefs` file.
pub fn is_developer_mode_enabled(prefs_path: &Path) -> Result<bool> {
    if !prefs_path.is_file() {
        return Ok(false);
    }
    let content = std::fs::read_to_string(prefs_path)?;
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some((key, val)) = trimmed.split_once('=')
            && key.trim() == DEV_MODE_KEY
        {
            return Ok(val.trim().eq_ignore_ascii_case("true"));
        }
    }
    Ok(false)
}

/// Idempotently sets `app.enable-developer-mode` in Spotify's `prefs` file while preserving
/// existing entries and line ending style. Returns `true` if the file was modified.
pub fn set_developer_mode(prefs_path: &Path, enabled: bool) -> Result<bool> {
    if !prefs_path.exists() && !enabled {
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
    let target_line = format!("{DEV_MODE_KEY}={}", if enabled { "true" } else { "false" });

    let mut found = false;
    let mut out_lines: Vec<String> = Vec::new();
    for line in existing.lines() {
        if let Some((key, _)) = line.trim().split_once('=')
            && key.trim() == DEV_MODE_KEY
        {
            if !found {
                out_lines.push(target_line.clone());
                found = true;
            }
            continue;
        }
        out_lines.push(line.to_string());
    }

    if !found {
        out_lines.push(target_line);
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
}
