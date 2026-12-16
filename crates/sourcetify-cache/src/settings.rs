//! TOML and JSON persistence for [`AppSettings`] using OS standard directories via `dirs`.

use std::path::{Path, PathBuf};

use sourcetify_core::{AppSettings, Result, SourcetifyError};
use tokio::task;
use tracing::debug;

/// Serialization format used for persisted [`AppSettings`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsFormat {
    Toml,
    Json,
}

impl SettingsFormat {
    /// Infers [`SettingsFormat`] from a file extension (`.json` => JSON, otherwise TOML).
    #[must_use]
    pub fn from_path(path: &Path) -> Self {
        match path.extension().and_then(|ext| ext.to_str()) {
            Some(ext) if ext.eq_ignore_ascii_case("json") => Self::Json,
            _ => Self::Toml,
        }
    }
}

/// Returns the default OS-appropriate path for Sourcetify settings (`<config_dir>/Sourcetify/settings.toml`).
#[must_use]
pub fn default_settings_path() -> PathBuf {
    let base = dirs::config_dir()
        .or_else(dirs::data_local_dir)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("Sourcetify").join("settings.toml")
}

/// Asynchronous atomic TOML/JSON persistence manager for [`AppSettings`].
#[derive(Debug, Clone)]
pub struct SettingsStore {
    path: PathBuf,
    format: SettingsFormat,
}

impl SettingsStore {
    /// Creates a [`SettingsStore`] inferring TOML or JSON from `path`'s extension.
    #[must_use]
    pub fn new(path: impl AsRef<Path>) -> Self {
        let path = path.as_ref().to_path_buf();
        let format = SettingsFormat::from_path(&path);
        Self { path, format }
    }

    /// Creates a [`SettingsStore`] with an explicit serialization format.
    #[must_use]
    pub fn with_format(path: impl AsRef<Path>, format: SettingsFormat) -> Self {
        Self {
            path: path.as_ref().to_path_buf(),
            format,
        }
    }

    /// Creates a [`SettingsStore`] at [`default_settings_path()`].
    #[must_use]
    pub fn default_location() -> Self {
        Self::new(default_settings_path())
    }

    /// Returns the file path backing this settings store.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Returns the active serialization format.
    #[must_use]
    pub const fn format(&self) -> SettingsFormat {
        self.format
    }

    /// Loads persisted [`AppSettings`], returning [`AppSettings::default()`] if no file exists yet.
    pub async fn load(&self) -> Result<AppSettings> {
        let path = self.path.clone();
        let format = self.format;

        task::spawn_blocking(move || load_sync(&path, format))
            .await
            .map_err(|err| SourcetifyError::Cache(format!("Settings load task failed: {err}")))?
    }

    /// Persists [`AppSettings`] atomically to disk.
    pub async fn save(&self, settings: &AppSettings) -> Result<()> {
        let path = self.path.clone();
        let format = self.format;
        let settings = settings.clone();

        task::spawn_blocking(move || save_sync(&path, format, &settings))
            .await
            .map_err(|err| SourcetifyError::Cache(format!("Settings save task failed: {err}")))?
    }
}

fn load_sync(path: &Path, format: SettingsFormat) -> Result<AppSettings> {
    let raw = match std::fs::read_to_string(path) {
        Ok(content) => content,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            return Ok(AppSettings::default());
        }
        Err(err) => {
            return Err(SourcetifyError::Cache(format!(
                "Failed to read settings file {}: {err}",
                path.display()
            )));
        }
    };

    let settings = match format {
        SettingsFormat::Toml => toml::from_str::<AppSettings>(&raw).map_err(|err| {
            SourcetifyError::Serialization(format!(
                "Failed to parse TOML settings {}: {err}",
                path.display()
            ))
        })?,
        SettingsFormat::Json => serde_json::from_str::<AppSettings>(&raw).map_err(|err| {
            SourcetifyError::Serialization(format!(
                "Failed to parse JSON settings {}: {err}",
                path.display()
            ))
        })?,
    };

    Ok(settings)
}

fn save_sync(path: &Path, format: SettingsFormat, settings: &AppSettings) -> Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent).map_err(|err| {
            SourcetifyError::Cache(format!(
                "Failed to create settings directory {}: {err}",
                parent.display()
            ))
        })?;
    }

    let serialized = match format {
        SettingsFormat::Toml => toml::to_string_pretty(settings).map_err(|err| {
            SourcetifyError::Serialization(format!("Failed to serialize TOML settings: {err}"))
        })?,
        SettingsFormat::Json => serde_json::to_string_pretty(settings).map_err(|err| {
            SourcetifyError::Serialization(format!("Failed to serialize JSON settings: {err}"))
        })?,
    };

    let file_name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("settings");
    let tmp_path = path.with_file_name(format!("{file_name}.tmp"));

    std::fs::write(&tmp_path, serialized).map_err(|err| {
        SourcetifyError::Cache(format!(
            "Failed to write temp settings file {}: {err}",
            tmp_path.display()
        ))
    })?;

    std::fs::rename(&tmp_path, path).map_err(|err| {
        let _ = std::fs::remove_file(&tmp_path);
        SourcetifyError::Cache(format!(
            "Failed to atomically replace settings file {}: {err}",
            path.display()
        ))
    })?;

    debug!(path = %path.display(), ?format, "Saved Sourcetify settings");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sourcetify_core::models::ThemeId;
    use sourcetify_core::{AudioBackendKind, AudioQuality};
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_COUNTER: AtomicU64 = AtomicU64::new(1);

    fn temp_settings_path(filename: &str) -> PathBuf {
        let id = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir()
            .join(format!(
                "sourcetify_settings_test_{}_{id}",
                std::process::id()
            ))
            .join(filename)
    }

    #[test]
    fn default_settings_path_resolves() {
        let path = default_settings_path();
        assert!(path.ends_with(Path::new("Sourcetify").join("settings.toml")));
    }

    #[tokio::test]
    async fn missing_settings_file_returns_defaults() {
        let path = temp_settings_path("missing.toml");
        let store = SettingsStore::new(&path);
        let loaded = store.load().await.unwrap();
        assert_eq!(loaded, AppSettings::default());
    }

    #[tokio::test]
    async fn toml_and_json_settings_roundtrip() {
        let custom = AppSettings {
            client_id: Some("abc123clientid".into()),
            redirect_uri: "http://127.0.0.1:8888/callback".into(),
            preferred_backend: AudioBackendKind::LibrespotNative,
            audio_quality: AudioQuality::LosslessFlac,
            output_device: Some("Speakers (Realtek High Definition Audio)".into()),
            volume_normalization: false,
            target_120hz: false,
            reduced_motion: true,
            show_fps_hud: true,
            max_cache_mb: 1024,
            pinned_playlist_ids: vec!["pl_pinned_1".into(), "pl_pinned_2".into()],
            theme: ThemeId::NordFrost,
            auto_check_updates: false,
        };

        for filename in ["settings.toml", "settings.json"] {
            let path = temp_settings_path(filename);
            let parent = path.parent().unwrap().to_path_buf();
            let store = SettingsStore::new(&path);

            store.save(&custom).await.unwrap();
            let loaded = store.load().await.unwrap();
            assert_eq!(loaded, custom);

            let _ = std::fs::remove_dir_all(parent);
        }
    }

    #[tokio::test]
    async fn partial_toml_uses_defaults_for_missing_fields() {
        let path = temp_settings_path("partial.toml");
        let parent = path.parent().unwrap().to_path_buf();
        std::fs::create_dir_all(&parent).unwrap();
        std::fs::write(
            &path,
            r#"
client_id = "my_byoa_client_id"
target_120hz = false
"#,
        )
        .unwrap();

        let store = SettingsStore::new(&path);
        let loaded = store.load().await.unwrap();
        assert_eq!(loaded.client_id.as_deref(), Some("my_byoa_client_id"));
        assert!(!loaded.target_120hz);
        assert!(!loaded.reduced_motion);
        assert!(loaded.pinned_playlist_ids.is_empty());
        assert_eq!(loaded.theme, ThemeId::ObsidianEmerald);
        assert!(loaded.auto_check_updates);
        assert_eq!(loaded.max_cache_mb, AppSettings::default().max_cache_mb);
        assert_eq!(
            loaded.preferred_backend,
            AppSettings::default().preferred_backend
        );

        let _ = std::fs::remove_dir_all(parent);
    }
}
