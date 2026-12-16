use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::{PatcherError, Result};

/// Default theme ID matching Superino Studio's Noir Emerald palette.
pub const DEFAULT_THEME_ID: &str = "noir-emerald";

/// Default 120Hz motion profile ID.
pub const DEFAULT_MOTION_PROFILE: &str = "snappy-120hz";

/// Returns the default enabled Anti-Lag & Clean UI extensions.
#[must_use]
pub fn default_enabled_extensions() -> Vec<String> {
    vec![
        String::from("anti-lag-canvas"),
        String::from("gpu-120hz-motion"),
        String::from("clean-bloat"),
    ]
}

/// Persisted Sourcetify patcher and studio configuration stored at
/// `%LOCALAPPDATA%\Sourcetify\config.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PatcherConfig {
    pub theme_id: String,
    pub sync_studio_theme: bool,
    pub enabled_extensions: Vec<String>,
    pub motion_profile: String,
    pub custom_css: String,
    pub custom_spotify_path: Option<String>,
    pub auto_repatch: bool,
    pub auto_check_updates: bool,
    pub fps_hud: bool,
    pub reduced_motion: bool,
}

impl Default for PatcherConfig {
    fn default() -> Self {
        Self {
            theme_id: String::from(DEFAULT_THEME_ID),
            sync_studio_theme: true,
            enabled_extensions: default_enabled_extensions(),
            motion_profile: String::from(DEFAULT_MOTION_PROFILE),
            custom_css: String::new(),
            custom_spotify_path: None,
            auto_repatch: true,
            auto_check_updates: true,
            fps_hud: false,
            reduced_motion: false,
        }
    }
}

/// Returns `%LOCALAPPDATA%\Sourcetify` on Windows (or platform local data dir).
pub fn sourcetify_data_dir() -> Result<PathBuf> {
    let base = dirs::data_local_dir().ok_or_else(|| {
        PatcherError::ConfigError("could not resolve local application data directory".into())
    })?;
    Ok(base.join("Sourcetify"))
}

/// Returns the default path to `%LOCALAPPDATA%\Sourcetify\config.json`.
pub fn default_config_path() -> Result<PathBuf> {
    Ok(sourcetify_data_dir()?.join("config.json"))
}

/// Returns the default path to `%LOCALAPPDATA%\Sourcetify\backups`.
pub fn default_backup_dir() -> Result<PathBuf> {
    Ok(sourcetify_data_dir()?.join("backups"))
}

/// Loads [`PatcherConfig`] from `path`, returning [`PatcherConfig::default`] if the file does not exist.
pub fn load_config(path: &Path) -> Result<PatcherConfig> {
    if !path.exists() {
        return Ok(PatcherConfig::default());
    }
    let raw = std::fs::read_to_string(path)?;
    serde_json::from_str(&raw).map_err(|err| {
        PatcherError::ConfigError(format!("failed to parse {}: {err}", path.display()))
    })
}

/// Loads [`PatcherConfig`] from the default `%LOCALAPPDATA%\Sourcetify\config.json` path.
pub fn load_default_config() -> Result<PatcherConfig> {
    let path = default_config_path()?;
    load_config(&path)
}

/// Atomically writes [`PatcherConfig`] as pretty JSON to `path`.
pub fn save_config(path: &Path, config: &PatcherConfig) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(config)
        .map_err(|err| PatcherError::ConfigError(format!("failed to serialize config: {err}")))?;
    let tmp_path = path.with_extension("json.tmp");
    std::fs::write(&tmp_path, json.as_bytes())?;
    if path.exists() {
        let _ = std::fs::remove_file(path);
    }
    std::fs::rename(&tmp_path, path)?;
    Ok(())
}

/// Atomically writes [`PatcherConfig`] to `%LOCALAPPDATA%\Sourcetify\config.json`.
pub fn save_default_config(config: &PatcherConfig) -> Result<()> {
    let path = default_config_path()?;
    save_config(&path, config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_roundtrip_and_partial_defaults() {
        let dir = tempfile::tempdir().expect("tempdir");
        let cfg_path = dir.path().join("Sourcetify").join("config.json");

        // Missing file loads default cleanly.
        let default_loaded = load_config(&cfg_path).expect("load missing");
        assert_eq!(default_loaded, PatcherConfig::default());

        let custom = PatcherConfig {
            theme_id: String::from("midnight-violet"),
            fps_hud: true,
            custom_css: String::from(".Root__nav-bar { border-right: 1px solid #333; }"),
            ..PatcherConfig::default()
        };
        save_config(&cfg_path, &custom).expect("save config");

        let reloaded = load_config(&cfg_path).expect("reload config");
        assert_eq!(reloaded, custom);

        // Partial JSON preserves defaults for omitted fields.
        std::fs::write(&cfg_path, r#"{"theme_id":"nord-frost"}"#).expect("write partial");
        let partial = load_config(&cfg_path).expect("load partial");
        assert_eq!(partial.theme_id, "nord-frost");
        assert!(partial.auto_repatch);
        assert!(partial.sync_studio_theme);
    }
}
