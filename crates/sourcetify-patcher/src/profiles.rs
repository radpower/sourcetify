use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::config::{PatcherConfig, sourcetify_data_dir};
use crate::fs_util::{replace_file_atomic, unique_tmp_path};
use crate::user_ext::validate_extension_id;
use crate::{PatcherError, Result};

/// User-saved 1-click Sourcetify configuration profile stored in
/// `%LOCALAPPDATA%\Sourcetify\profiles.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedProfile {
    pub id: String,
    pub name: String,
    pub created_at_epoch_secs: u64,
    pub config: PatcherConfig,
}

/// Returns `%LOCALAPPDATA%\Sourcetify\profiles.json`.
pub fn default_profiles_path() -> Result<PathBuf> {
    Ok(sourcetify_data_dir()?.join("profiles.json"))
}

fn current_epoch_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn slugify_profile_id(name: &str) -> String {
    let mut slug = String::new();
    let mut last_dash = false;
    for ch in name.trim().chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash && !slug.is_empty() {
            slug.push('-');
            last_dash = true;
        }
    }
    let trimmed = slug.trim_matches('-').to_string();
    let bounded: String = trimmed.chars().take(40).collect();
    let clean = bounded.trim_matches('-').to_string();
    if clean.len() < 2 {
        format!("profile-{}", current_epoch_secs() % 1_000_000)
    } else {
        clean
    }
}

fn write_profiles_atomic(path: &Path, profiles: &[SavedProfile]) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(profiles)
        .map_err(|err| PatcherError::ConfigError(format!("failed to serialize profiles: {err}")))?;
    let tmp = unique_tmp_path(path, "profiles");
    if let Err(err) = std::fs::write(&tmp, json.as_bytes()) {
        let _ = std::fs::remove_file(&tmp);
        return Err(err.into());
    }
    replace_file_atomic(&tmp, path)?;
    Ok(())
}

/// Lists all saved profiles from `path`. Returns an empty list if the file does not exist.
pub fn list_profiles(path: &Path) -> Result<Vec<SavedProfile>> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let raw = std::fs::read_to_string(path)?;
    serde_json::from_str(&raw).map_err(|err| {
        PatcherError::ConfigError(format!("failed to parse {}: {err}", path.display()))
    })
}

/// Saves (creates or updates by ID) a named configuration profile in `path`.
pub fn save_profile(
    path: &Path,
    name: &str,
    config: &PatcherConfig,
    existing_id: Option<&str>,
) -> Result<SavedProfile> {
    let trimmed_name = name.trim();
    if trimmed_name.is_empty() {
        return Err(PatcherError::ConfigError(
            "profile name cannot be empty".into(),
        ));
    }
    let mut profiles = list_profiles(path)?;
    let id = match existing_id.map(str::trim).filter(|s| !s.is_empty()) {
        Some(raw_id) => {
            validate_extension_id(raw_id)?;
            raw_id.to_string()
        }
        None => {
            let base = slugify_profile_id(trimmed_name);
            if profiles.iter().any(|p| p.id == base) {
                let mut idx = 2u32;
                loop {
                    let candidate = format!("{base}-{idx}");
                    if candidate.len() <= 48 && !profiles.iter().any(|p| p.id == candidate) {
                        break candidate;
                    }
                    idx += 1;
                }
            } else {
                base
            }
        }
    };

    let saved = SavedProfile {
        id: id.clone(),
        name: trimmed_name.chars().take(64).collect(),
        created_at_epoch_secs: current_epoch_secs(),
        config: config.clone(),
    };

    if let Some(pos) = profiles.iter().position(|p| p.id == id) {
        profiles[pos] = saved.clone();
    } else {
        profiles.push(saved.clone());
    }

    write_profiles_atomic(path, &profiles)?;
    Ok(saved)
}

/// Deletes a saved profile by `id` from `path`.
pub fn delete_profile(path: &Path, id: &str) -> Result<bool> {
    validate_extension_id(id)?;
    let mut profiles = list_profiles(path)?;
    let before = profiles.len();
    profiles.retain(|p| p.id != id);
    if profiles.len() == before {
        return Ok(false);
    }
    write_profiles_atomic(path, &profiles)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_lists_updates_and_deletes_profiles() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("profiles.json");

        assert!(list_profiles(&path).expect("empty").is_empty());

        let mut cfg = PatcherConfig {
            theme_id: "midnight-violet".into(),
            ..PatcherConfig::default()
        };
        let p1 = save_profile(&path, "Night Studio", &cfg, None).expect("save p1");
        assert_eq!(p1.id, "night-studio");

        let p2 = save_profile(&path, "Night Studio", &cfg, None).expect("save p2");
        assert_eq!(p2.id, "night-studio-2");

        cfg.theme_id = "amoled-pitch".into();
        let updated =
            save_profile(&path, "Night Studio Pro", &cfg, Some(&p1.id)).expect("update p1");
        assert_eq!(updated.id, p1.id);
        assert_eq!(updated.name, "Night Studio Pro");
        assert_eq!(updated.config.theme_id, "amoled-pitch");

        let listed = list_profiles(&path).expect("list");
        assert_eq!(listed.len(), 2);

        assert!(delete_profile(&path, &p2.id).expect("delete p2"));
        assert!(!delete_profile(&path, "does-not-exist").expect("delete missing"));
        assert_eq!(list_profiles(&path).expect("list after delete").len(), 1);
    }
}
