use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::time::Duration;

use sourcetify_core::{Result, SourcetifyError};
use url::{Host, Url};

/// Default loopback OAuth2 redirect URI registered by the user in their Spotify Developer App.
pub const DEFAULT_REDIRECT_URI: &str = "http://127.0.0.1:8888/callback";

/// Default callback path expected on the loopback HTTP listener.
pub const DEFAULT_CALLBACK_PATH: &str = "/callback";

/// Spotify Accounts OAuth2 authorization endpoint.
pub const SPOTIFY_AUTHORIZE_URL: &str = "https://accounts.spotify.com/authorize";

/// Spotify Accounts OAuth2 token exchange/refresh endpoint.
pub const SPOTIFY_TOKEN_URL: &str = "https://accounts.spotify.com/api/token";

/// Default timeout waiting for the browser OAuth2 redirect callback.
pub const DEFAULT_CALLBACK_TIMEOUT_SECS: u64 = 180;

/// Refresh tokens slightly before actual expiry to avoid mid-request 401s.
pub const DEFAULT_TOKEN_REFRESH_LEEWAY_SECS: i64 = 60;

/// Minimum allowed BYOA Spotify Client ID length.
const MIN_CLIENT_ID_LEN: usize = 8;

/// Maximum allowed BYOA Spotify Client ID length.
const MAX_CLIENT_ID_LEN: usize = 64;

/// Default OAuth2 scopes requested by Sourcetify.
pub const DEFAULT_SCOPES: &[&str] = &[
    "user-read-private",
    "user-read-email",
    "user-library-read",
    "user-library-modify",
    "playlist-read-private",
    "playlist-read-collaborative",
    "user-read-playback-state",
    "user-modify-playback-state",
    "user-read-currently-playing",
    "streaming",
];

/// Validated Bring-Your-Own-App (BYOA) Spotify Developer Client ID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientId(String);

impl ClientId {
    /// Validates and normalizes a Spotify Developer Client ID.
    ///
    /// Rejects empty values, whitespace, and URL-unsafe characters so the ID can
    /// never inject extra query parameters into the OAuth authorization URL.
    pub fn parse(raw: impl AsRef<str>) -> Result<Self> {
        let trimmed = raw.as_ref().trim();
        if trimmed.is_empty() {
            return Err(SourcetifyError::Config(
                "Spotify Client ID must not be empty".to_owned(),
            ));
        }
        if trimmed.len() < MIN_CLIENT_ID_LEN || trimmed.len() > MAX_CLIENT_ID_LEN {
            return Err(SourcetifyError::Config(format!(
                "Spotify Client ID must be between {MIN_CLIENT_ID_LEN} and {MAX_CLIENT_ID_LEN} characters"
            )));
        }
        if !trimmed
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return Err(SourcetifyError::Config(
                "Spotify Client ID contains invalid characters (expected ASCII alphanumeric, '-' or '_')"
                    .to_owned(),
            ));
        }
        Ok(Self(trimmed.to_owned()))
    }

    /// Returns the normalized Client ID string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Consumes the wrapper and returns the inner string.
    #[must_use]
    pub fn into_inner(self) -> String {
        self.0
    }
}

/// Validated loopback redirect URI details extracted from [`validate_redirect_uri`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RedirectTarget {
    pub raw: String,
    pub bind_addr: SocketAddr,
    pub path: String,
}

/// Validates a Spotify OAuth2 loopback redirect URI (defaults to `http://127.0.0.1:8888/callback`).
///
/// Enforces strict loopback-only security rules:
/// - Scheme must be `http`
/// - Host must be explicit IPv4 loopback `127.0.0.1` (not `localhost` or remote hosts)
/// - Explicit non-zero port must be present (default `8888`)
/// - Path must be `/callback`
/// - No username, password, query string, or fragment may be embedded
pub fn validate_redirect_uri(uri: &str) -> Result<RedirectTarget> {
    let trimmed = uri.trim();
    let parsed = Url::parse(trimmed).map_err(|err| {
        SourcetifyError::Config(format!("Invalid redirect URI '{trimmed}': {err}"))
    })?;

    if parsed.scheme() != "http" {
        return Err(SourcetifyError::Config(format!(
            "Redirect URI must use 'http' loopback scheme, got '{}'",
            parsed.scheme()
        )));
    }

    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(SourcetifyError::Config(
            "Redirect URI must not contain userinfo credentials".to_owned(),
        ));
    }

    let ip = match parsed.host() {
        Some(Host::Ipv4(addr)) if addr == Ipv4Addr::LOCALHOST => IpAddr::V4(addr),
        _ => {
            return Err(SourcetifyError::Config(
                "Redirect URI host must be explicit loopback IP 127.0.0.1".to_owned(),
            ));
        }
    };

    let port = parsed.port().ok_or_else(|| {
        SourcetifyError::Config("Redirect URI must specify an explicit port (e.g. 8888)".to_owned())
    })?;
    if port == 0 {
        return Err(SourcetifyError::Config(
            "Redirect URI port must be non-zero".to_owned(),
        ));
    }

    if parsed.path() != DEFAULT_CALLBACK_PATH {
        return Err(SourcetifyError::Config(format!(
            "Redirect URI path must be '{DEFAULT_CALLBACK_PATH}', got '{}'",
            parsed.path()
        )));
    }

    if parsed.query().is_some() || parsed.fragment().is_some() {
        return Err(SourcetifyError::Config(
            "Redirect URI must not contain query parameters or fragments".to_owned(),
        ));
    }

    Ok(RedirectTarget {
        raw: parsed.to_string(),
        bind_addr: SocketAddr::new(ip, port),
        path: parsed.path().to_owned(),
    })
}

/// Configuration for [`crate::SpotifyAuthProvider`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthConfig {
    /// User-supplied Spotify Developer App Client ID (zero embedded secrets).
    pub client_id: Option<String>,
    /// Loopback redirect URI (`http://127.0.0.1:8888/callback`).
    pub redirect_uri: String,
    /// Spotify OAuth2 authorization endpoint.
    pub authorize_url: String,
    /// Spotify OAuth2 token endpoint.
    pub token_url: String,
    /// OAuth2 scopes requested during login.
    pub scopes: Vec<String>,
    /// Maximum time to wait for the loopback callback before timing out.
    pub callback_timeout: Duration,
    /// Seconds before `expires_at` when an access token is considered due for refresh.
    pub token_refresh_leeway_secs: i64,
    /// Path where encrypted/local JSON tokens are stored. Uses OS local data dir when `None`.
    pub token_store_path: Option<PathBuf>,
}

impl Default for AuthConfig {
    fn default() -> Self {
        Self {
            client_id: None,
            redirect_uri: DEFAULT_REDIRECT_URI.to_owned(),
            authorize_url: SPOTIFY_AUTHORIZE_URL.to_owned(),
            token_url: SPOTIFY_TOKEN_URL.to_owned(),
            scopes: DEFAULT_SCOPES.iter().map(|s| (*s).to_owned()).collect(),
            callback_timeout: Duration::from_secs(DEFAULT_CALLBACK_TIMEOUT_SECS),
            token_refresh_leeway_secs: DEFAULT_TOKEN_REFRESH_LEEWAY_SECS,
            token_store_path: None,
        }
    }
}

impl AuthConfig {
    /// Creates a new configuration with an optional pre-populated BYOA Client ID.
    pub fn with_client_id(client_id: impl AsRef<str>) -> Result<Self> {
        let validated = ClientId::parse(client_id)?;
        Ok(Self {
            client_id: Some(validated.into_inner()),
            ..Self::default()
        })
    }

    /// Validates and returns the configured [`ClientId`].
    pub fn validated_client_id(&self) -> Result<ClientId> {
        let raw = self.client_id.as_deref().ok_or_else(|| {
            SourcetifyError::Config(
                "Spotify Client ID is not configured; set your BYOA Client ID first".to_owned(),
            )
        })?;
        ClientId::parse(raw)
    }

    /// Validates and returns the parsed loopback [`RedirectTarget`].
    pub fn validated_redirect_target(&self) -> Result<RedirectTarget> {
        validate_redirect_uri(&self.redirect_uri)
    }

    /// Resolves the persistence file path for OAuth tokens.
    #[must_use]
    pub fn resolved_token_store_path(&self) -> PathBuf {
        if let Some(path) = &self.token_store_path {
            return path.clone();
        }
        default_token_store_path()
    }
}

/// Returns the default OS-appropriate local token persistence path.
#[must_use]
pub fn default_token_store_path() -> PathBuf {
    dirs::data_local_dir()
        .or_else(dirs::config_dir)
        .unwrap_or_else(std::env::temp_dir)
        .join("Sourcetify")
        .join("auth_tokens.json")
}
