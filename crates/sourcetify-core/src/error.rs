use thiserror::Error;

/// Crate-wide convenience result type using [`SourcetifyError`].
pub type Result<T> = std::result::Result<T, SourcetifyError>;

/// Comprehensive, ergonomic error enum shared across all Sourcetify crates.
///
/// Implements `Clone` and `PartialEq` so errors can be safely cloned across
/// `tokio::sync::broadcast` channels (`CoreEvent::Error`) to the 120fps UI thread.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SourcetifyError {
    /// Native `librespot` session could not obtain an audio key due to Spotify PlayPlay DRM.
    /// The audio engine should handle this gracefully by falling back to Spotify Connect.
    #[error("Audio key / PlayPlay DRM blocked for track {track_id:?}: {reason}")]
    AudioKeyDrmBlocked {
        track_id: Option<String>,
        reason: String,
    },

    /// Spotify Web API returned HTTP 429 Too Many Requests.
    #[error("Spotify API rate limited; retry after {retry_after_secs}s")]
    RateLimited { retry_after_secs: u64 },

    /// OAuth access token is missing, invalid, or rejected with HTTP 401.
    #[error("Unauthorized or expired session: {0}")]
    Unauthorized(String),

    /// OAuth2 PKCE, callback server, or token storage failure.
    #[error("Authentication error: {0}")]
    Auth(String),

    /// Network transport failure (DNS, TLS, timeout, connection reset).
    #[error("Network request failed: {0}")]
    Network(String),

    /// Non-2xx Spotify Web API error payload.
    #[error("Spotify Web API error (HTTP {status}): {message}")]
    Api { status: u16, message: String },

    /// JSON/TOML serialization or DTO mapping failure.
    #[error("Serialization error: {0}")]
    Serialization(String),

    /// SQLite, image LRU/disk cache, or settings persistence failure.
    #[error("Cache / storage error: {0}")]
    Cache(String),

    /// Local audio playback or device pipeline failure.
    #[error("Audio engine error: {0}")]
    Audio(String),

    /// Requested audio backend (e.g. `native-librespot` feature disabled) is unavailable.
    #[error("Audio backend unavailable: {0}")]
    BackendUnavailable(String),

    /// No active Spotify Connect device could be found or targeted.
    #[error("No active Spotify Connect device available")]
    NoActiveDevice,

    /// Invalid configuration (e.g. malformed BYOA Client ID or redirect URI).
    #[error("Configuration error: {0}")]
    Config(String),

    /// Requested track, album, artist, or playlist was not found.
    #[error("Resource not found: {0}")]
    NotFound(String),

    /// Non-blocking channel is full or closed, so UI dropped or could not enqueue work.
    #[error("Channel backpressure or closed: {0}")]
    Channel(String),

    /// Operation was cancelled by user or timed out.
    #[error("Operation cancelled or timed out: {0}")]
    CancelledOrTimeout(String),

    /// Underlying filesystem / socket I/O error message.
    #[error("I/O error: {0}")]
    Io(String),

    /// Unexpected internal invariant violation.
    #[error("Internal error: {0}")]
    Internal(String),
}

impl SourcetifyError {
    /// Returns `true` if the error indicates a PlayPlay / AudioKey DRM restriction.
    #[must_use]
    pub fn is_drm_blocked(&self) -> bool {
        matches!(self, Self::AudioKeyDrmBlocked { .. })
    }

    /// Returns `true` if the error is transient and safe to retry after backoff.
    #[must_use]
    pub fn is_retryable(&self) -> bool {
        matches!(self, Self::RateLimited { .. } | Self::Network(_))
    }
}

impl From<std::io::Error> for SourcetifyError {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err.to_string())
    }
}
