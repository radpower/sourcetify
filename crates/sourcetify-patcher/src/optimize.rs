use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::Result;
use crate::prefs::{read_hardware_acceleration, read_storage_limit_mb};

/// Live RAM, process, disk cache, and `prefs` snapshot for Spotify Desktop.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpotifyHealth {
    pub running: bool,
    pub process_count: u32,
    pub ram_mb: u64,
    pub cache_bytes: u64,
    pub storage_bytes: u64,
    pub cache_limit_mb: Option<u32>,
    pub hardware_acceleration: Option<bool>,
}

/// Returns `%LOCALAPPDATA%\Spotify` on Windows (or platform local data dir).
#[must_use]
pub fn spotify_local_data_dir() -> Option<PathBuf> {
    dirs::data_local_dir().map(|base| base.join("Spotify"))
}

/// Recursively sums regular file sizes inside `path`, ignoring inaccessible entries.
#[must_use]
pub fn measure_dir_bytes(path: &Path) -> u64 {
    if !path.is_dir() {
        return 0;
    }
    let mut total = 0u64;
    let Ok(entries) = std::fs::read_dir(path) else {
        return 0;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if meta.is_file() {
            total = total.saturating_add(meta.len());
        } else if meta.is_dir() {
            total = total.saturating_add(measure_dir_bytes(&p));
        }
    }
    total
}

fn cache_subdirs(local_spotify_dir: &Path) -> [PathBuf; 3] {
    [
        local_spotify_dir.join("Browser").join("Cache"),
        local_spotify_dir.join("Browser").join("Code Cache"),
        local_spotify_dir.join("Browser").join("GPUCache"),
    ]
}

fn remove_dir_contents(dir: &Path) -> u64 {
    if !dir.is_dir() {
        return 0;
    }
    let mut freed = 0u64;
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if meta.is_file() {
            let len = meta.len();
            if std::fs::remove_file(&p).is_ok() {
                freed = freed.saturating_add(len);
            }
        } else if meta.is_dir() {
            freed = freed.saturating_add(remove_dir_contents(&p));
            let _ = std::fs::remove_dir(&p);
        }
    }
    freed
}

/// Safely removes Spotify's temporary disk cache & media storage contents inside `local_spotify_dir`.
/// Never touches `Users/`, `prefs`, or login credentials. Returns bytes freed.
pub fn clear_spotify_cache_dir(local_spotify_dir: &Path) -> u64 {
    let mut freed = 0u64;
    freed = freed.saturating_add(remove_dir_contents(&local_spotify_dir.join("Storage")));
    for sub in cache_subdirs(local_spotify_dir) {
        freed = freed.saturating_add(remove_dir_contents(&sub));
    }
    freed
}

/// Clears `%LOCALAPPDATA%\Spotify` cache and storage contents safely.
pub fn clear_spotify_cache() -> Result<u64> {
    let Some(dir) = spotify_local_data_dir() else {
        return Ok(0);
    };
    Ok(clear_spotify_cache_dir(&dir))
}

fn parse_tasklist_csv_line_kb(line: &str) -> Option<u64> {
    let trimmed = line.trim();
    let lower = trimmed.to_ascii_lowercase();
    if !lower.starts_with("\"spotify.exe\"") {
        return None;
    }
    // CSV fields: "Image Name","PID","Session Name","Session#","Mem Usage"
    let mem_col = trimmed.trim_matches('"').rsplit("\",\"").next()?;
    let digits: String = mem_col.chars().filter(char::is_ascii_digit).collect();
    digits.parse::<u64>().ok()
}

#[cfg(windows)]
fn query_spotify_processes() -> (u32, u64) {
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let Ok(output) = Command::new("tasklist")
        .args(["/FI", "IMAGENAME eq Spotify.exe", "/FO", "CSV", "/NH"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    else {
        return (0, 0);
    };
    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut count = 0u32;
    let mut total_kb = 0u64;
    for line in stdout.lines() {
        if let Some(kb) = parse_tasklist_csv_line_kb(line) {
            count += 1;
            total_kb = total_kb.saturating_add(kb);
        }
    }
    (count, total_kb / 1024)
}

#[cfg(not(windows))]
fn query_spotify_processes() -> (u32, u64) {
    (0, 0)
}

/// Queries live Spotify Desktop RAM, process count, disk cache/storage size, and `prefs` tuning values.
#[must_use]
pub fn get_spotify_health(prefs_path: Option<&Path>) -> SpotifyHealth {
    let (process_count, ram_mb) = query_spotify_processes();
    let (cache_bytes, storage_bytes) = if let Some(dir) = spotify_local_data_dir() {
        let cache = cache_subdirs(&dir)
            .iter()
            .map(|p| measure_dir_bytes(p))
            .sum();
        let storage = measure_dir_bytes(&dir.join("Storage"));
        (cache, storage)
    } else {
        (0, 0)
    };
    let cache_limit_mb = prefs_path.and_then(|p| read_storage_limit_mb(p).ok().flatten());
    let hardware_acceleration =
        prefs_path.and_then(|p| read_hardware_acceleration(p).ok().flatten());

    SpotifyHealth {
        running: process_count > 0,
        process_count,
        ram_mb,
        cache_bytes,
        storage_bytes,
        cache_limit_mb,
        hardware_acceleration,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measures_and_clears_cache_without_touching_users_or_prefs() {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path();

        let storage = root.join("Storage");
        let cache = root.join("Browser").join("Cache");
        let users = root.join("Users");
        std::fs::create_dir_all(&storage).expect("storage");
        std::fs::create_dir_all(&cache).expect("cache");
        std::fs::create_dir_all(&users).expect("users");

        std::fs::write(storage.join("a.bin"), vec![1u8; 2048]).expect("write a");
        std::fs::write(cache.join("b.bin"), vec![2u8; 1024]).expect("write b");
        std::fs::write(users.join("profile.bnk"), vec![3u8; 128]).expect("write user");
        std::fs::write(root.join("prefs"), b"audio.volume=80\n").expect("write prefs");

        assert_eq!(measure_dir_bytes(&storage), 2048);
        assert_eq!(measure_dir_bytes(&cache), 1024);

        let freed = clear_spotify_cache_dir(root);
        assert_eq!(freed, 3072);
        assert_eq!(measure_dir_bytes(&storage), 0);
        assert_eq!(measure_dir_bytes(&cache), 0);
        // Must never delete user data or prefs.
        assert!(users.join("profile.bnk").is_file());
        assert!(root.join("prefs").is_file());
    }

    #[test]
    fn parses_tasklist_csv_memory_with_locale_separators() {
        let us = r#""Spotify.exe","12345","Console","1","142,856 K""#;
        let eu_dot = r#""Spotify.exe","12345","Console","1","142.856 K""#;
        let eu_space = "\"Spotify.exe\",\"12345\",\"Console\",\"1\",\"142\u{00A0}856 K\"";
        let other = r#""chrome.exe","999","Console","1","250,000 K""#;

        assert_eq!(parse_tasklist_csv_line_kb(us), Some(142_856));
        assert_eq!(parse_tasklist_csv_line_kb(eu_dot), Some(142_856));
        assert_eq!(parse_tasklist_csv_line_kb(eu_space), Some(142_856));
        assert_eq!(parse_tasklist_csv_line_kb(other), None);
    }
}
