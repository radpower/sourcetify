use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use sourcetify_core::{AuthTokens, Result, SourcetifyError};

static TMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Local atomic JSON file store for persisted OAuth2 [`AuthTokens`].
#[derive(Debug, Clone)]
pub struct FileTokenStore {
    path: PathBuf,
}

impl FileTokenStore {
    /// Creates a token store backed by `path`.
    #[must_use]
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// Returns the target file path on disk.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Loads persisted [`AuthTokens`] if the file exists.
    pub async fn load(&self) -> Result<Option<AuthTokens>> {
        let path = self.path.clone();
        tokio::task::spawn_blocking(move || load_sync(&path))
            .await
            .map_err(|err| SourcetifyError::Internal(format!("Token load task failed: {err}")))?
    }

    /// Atomically persists [`AuthTokens`] to disk via a temporary sibling file and rename.
    pub async fn save(&self, tokens: &AuthTokens) -> Result<()> {
        let path = self.path.clone();
        let tokens = tokens.clone();
        tokio::task::spawn_blocking(move || save_sync(&path, &tokens))
            .await
            .map_err(|err| SourcetifyError::Internal(format!("Token save task failed: {err}")))?
    }

    /// Removes persisted tokens from disk if present.
    pub async fn clear(&self) -> Result<()> {
        let path = self.path.clone();
        tokio::task::spawn_blocking(move || clear_sync(&path))
            .await
            .map_err(|err| SourcetifyError::Internal(format!("Token clear task failed: {err}")))?
    }
}

fn load_sync(path: &Path) -> Result<Option<AuthTokens>> {
    match std::fs::read(path) {
        Ok(bytes) => {
            let tokens = serde_json::from_slice::<AuthTokens>(&bytes).map_err(|err| {
                SourcetifyError::Serialization(format!(
                    "Failed to deserialize persisted auth tokens at '{}': {err}",
                    path.display()
                ))
            })?;
            Ok(Some(tokens))
        }
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(SourcetifyError::Io(format!(
            "Failed reading persisted auth tokens at '{}': {err}",
            path.display()
        ))),
    }
}

fn save_sync(path: &Path, tokens: &AuthTokens) -> Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent).map_err(|err| {
            SourcetifyError::Io(format!(
                "Failed creating token directory '{}': {err}",
                parent.display()
            ))
        })?;
    }

    let payload = serde_json::to_vec_pretty(tokens).map_err(|err| {
        SourcetifyError::Serialization(format!("Failed to serialize auth tokens: {err}"))
    })?;

    let seq = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp_name = format!(
        ".{}.tmp.{}.{}",
        path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("auth_tokens.json"),
        std::process::id(),
        seq
    );
    let tmp_path = path.with_file_name(tmp_name);

    let write_result = (|| -> std::io::Result<()> {
        use std::io::Write;
        let mut file = open_private_temp_file(&tmp_path)?;
        file.write_all(&payload)?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&tmp_path, path)?;
        Ok(())
    })();

    if let Err(err) = write_result {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(SourcetifyError::Io(format!(
            "Failed atomically saving auth tokens to '{}': {err}",
            path.display()
        )));
    }

    Ok(())
}

fn clear_sync(path: &Path) -> Result<()> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(SourcetifyError::Io(format!(
            "Failed removing auth tokens at '{}': {err}",
            path.display()
        ))),
    }
}

fn open_private_temp_file(path: &Path) -> std::io::Result<std::fs::File> {
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    opts.open(path)
}
