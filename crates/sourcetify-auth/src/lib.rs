//! BYOA OAuth2 PKCE (`S256`) authentication, loopback callback listener, and
//! atomic local token persistence for **Sourcetify**.

pub mod callback_server;
pub mod config;
pub mod pkce;
pub mod token_store;

use std::sync::RwLock as StdRwLock;
use std::time::Duration;

use async_trait::async_trait;
use chrono::{Duration as ChronoDuration, Utc};
use reqwest::header::CONTENT_TYPE;
use serde::Deserialize;
use sourcetify_core::{AuthProvider, AuthTokens, PkceChallenge, Result, SourcetifyError};
use tokio::sync::{Mutex, RwLock, watch};
use url::form_urlencoded;

use crate::callback_server::listen_for_callback_cancellable;
pub use crate::config::{AuthConfig, ClientId};
use crate::pkce::create_pkce_challenge;
use crate::token_store::FileTokenStore;

pub use callback_server::{CallbackOutcome, CallbackResult};
pub use config::{
    AuthConfig as SpotifyAuthConfig, ClientId as SpotifyClientId, DEFAULT_CALLBACK_PATH,
    DEFAULT_REDIRECT_URI, DEFAULT_SCOPES, RedirectTarget, SPOTIFY_AUTHORIZE_URL, SPOTIFY_TOKEN_URL,
    validate_redirect_uri,
};
pub use token_store::FileTokenStore as TokenStore;

/// HTTP client timeout for Spotify `/api/token` requests.
const TOKEN_HTTP_TIMEOUT_SECS: u64 = 20;

/// Spotify OAuth2 PKCE implementation of [`AuthProvider`].
///
/// Never embeds a `client_secret`, validates CSRF `state` on `127.0.0.1:8888/callback`,
/// supports cooperative login cancellation, serializes concurrent token refreshes, and
/// persists tokens atomically.
pub struct SpotifyAuthProvider {
    config: StdRwLock<AuthConfig>,
    http: reqwest::Client,
    token_store: FileTokenStore,
    cached_tokens: RwLock<Option<AuthTokens>>,
    refresh_lock: Mutex<()>,
    cancel_tx: watch::Sender<bool>,
}

impl SpotifyAuthProvider {
    /// Constructs a new provider from [`AuthConfig`].
    ///
    /// Validates `redirect_uri` (and `client_id` if already supplied) eagerly.
    pub fn new(config: AuthConfig) -> Result<Self> {
        let _ = config.validated_redirect_target()?;
        if config.client_id.is_some() {
            let _ = config.validated_client_id()?;
        }

        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(TOKEN_HTTP_TIMEOUT_SECS))
            .build()
            .map_err(|err| {
                SourcetifyError::Internal(format!("Failed to build auth HTTP client: {err}"))
            })?;

        let token_store = FileTokenStore::new(config.resolved_token_store_path());
        let (cancel_tx, _) = watch::channel(false);

        Ok(Self {
            config: StdRwLock::new(config),
            http,
            token_store,
            cached_tokens: RwLock::new(None),
            refresh_lock: Mutex::new(()),
            cancel_tx,
        })
    }

    /// Returns a snapshot of the current [`AuthConfig`].
    #[must_use]
    pub fn config_snapshot(&self) -> AuthConfig {
        self.config
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// Cooperatively cancels any in-flight [`AuthProvider::complete_pkce_login`] wait.
    pub fn cancel_login(&self) {
        let _ = self.cancel_tx.send(true);
    }

    /// Exchanges an authorization `code` and PKCE `code_verifier` at Spotify's token endpoint.
    pub async fn exchange_code(&self, code: &str, code_verifier: &str) -> Result<AuthTokens> {
        let cfg = self.config_snapshot();
        let client_id = cfg.validated_client_id()?;
        let redirect = cfg.validated_redirect_target()?;

        let body = form_urlencoded::Serializer::new(String::new())
            .append_pair("grant_type", "authorization_code")
            .append_pair("code", code)
            .append_pair("redirect_uri", &redirect.raw)
            .append_pair("client_id", client_id.as_str())
            .append_pair("code_verifier", code_verifier)
            .finish();

        let token_resp = self.post_token_request(&cfg.token_url, body).await?;
        let tokens = token_resp.into_auth_tokens(None);

        self.persist_tokens(&tokens).await?;
        Ok(tokens)
    }

    async fn load_or_cached_tokens(&self) -> Result<Option<AuthTokens>> {
        {
            let guard = self.cached_tokens.read().await;
            if let Some(tokens) = guard.as_ref() {
                return Ok(Some(tokens.clone()));
            }
        }

        let loaded = self.token_store.load().await?;
        if let Some(tokens) = &loaded {
            let mut guard = self.cached_tokens.write().await;
            if guard.is_none() {
                *guard = Some(tokens.clone());
            }
        }
        Ok(loaded)
    }

    async fn persist_tokens(&self, tokens: &AuthTokens) -> Result<()> {
        self.token_store.save(tokens).await?;
        let mut guard = self.cached_tokens.write().await;
        *guard = Some(tokens.clone());
        Ok(())
    }

    async fn refresh_locked(&self) -> Result<AuthTokens> {
        let existing = self.load_or_cached_tokens().await?.ok_or_else(|| {
            SourcetifyError::Unauthorized("No persisted OAuth session found".to_owned())
        })?;

        let refresh_token = existing.refresh_token.clone().ok_or_else(|| {
            SourcetifyError::Unauthorized(
                "Access token expired and no refresh_token is available".to_owned(),
            )
        })?;

        let cfg = self.config_snapshot();
        let client_id = cfg.validated_client_id()?;

        let body = form_urlencoded::Serializer::new(String::new())
            .append_pair("grant_type", "refresh_token")
            .append_pair("refresh_token", &refresh_token)
            .append_pair("client_id", client_id.as_str())
            .finish();

        let token_resp = self.post_token_request(&cfg.token_url, body).await?;
        let refreshed = token_resp.into_auth_tokens(Some(&existing));

        self.persist_tokens(&refreshed).await?;
        Ok(refreshed)
    }

    async fn post_token_request(
        &self,
        token_url: &str,
        form_body: String,
    ) -> Result<SpotifyTokenResponse> {
        let response = self
            .http
            .post(token_url)
            .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(form_body)
            .send()
            .await
            .map_err(|err| SourcetifyError::Network(format!("Token request failed: {err}")))?;

        let status = response.status();
        if status.as_u16() == 429 {
            let retry_after_secs = response
                .headers()
                .get("retry-after")
                .and_then(|v| v.to_str().ok())
                .and_then(|s| s.trim().parse::<u64>().ok())
                .unwrap_or(5);
            return Err(SourcetifyError::RateLimited { retry_after_secs });
        }

        let bytes = response.bytes().await.map_err(|err| {
            SourcetifyError::Network(format!("Failed reading token response body: {err}"))
        })?;

        if !status.is_success() {
            return Err(map_token_error(status.as_u16(), &bytes));
        }

        serde_json::from_slice::<SpotifyTokenResponse>(&bytes).map_err(|err| {
            SourcetifyError::Serialization(format!("Invalid Spotify token JSON payload: {err}"))
        })
    }
}

struct ResetCancelOnDrop<'a>(&'a watch::Sender<bool>);

impl Drop for ResetCancelOnDrop<'_> {
    fn drop(&mut self) {
        let _ = self.0.send(false);
    }
}

#[async_trait]
impl AuthProvider for SpotifyAuthProvider {
    fn client_id(&self) -> Option<String> {
        self.config
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .client_id
            .clone()
    }

    async fn set_client_id(&self, client_id: String) -> Result<()> {
        let validated = ClientId::parse(&client_id)?;
        let mut guard = self
            .config
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.client_id = Some(validated.into_inner());
        Ok(())
    }

    async fn begin_pkce_login(&self) -> Result<PkceChallenge> {
        let _ = self.cancel_tx.send(false);
        let cfg = self.config_snapshot();
        create_pkce_challenge(&cfg)
    }

    async fn complete_pkce_login(&self, challenge: &PkceChallenge) -> Result<AuthTokens> {
        let _reset_guard = ResetCancelOnDrop(&self.cancel_tx);
        let cfg = self.config_snapshot();
        let _ = cfg.validated_client_id()?;
        let redirect = cfg.validated_redirect_target()?;
        let cancel_rx = self.cancel_tx.subscribe();

        let callback = listen_for_callback_cancellable(
            redirect.bind_addr,
            &redirect.path,
            &challenge.state,
            cfg.callback_timeout,
            cancel_rx,
        )
        .await?;

        if *self.cancel_tx.borrow() {
            return Err(SourcetifyError::CancelledOrTimeout(
                "Spotify login cancelled".to_owned(),
            ));
        }

        self.exchange_code(&callback.code, &challenge.code_verifier)
            .await
    }

    async fn get_valid_access_token(&self) -> Result<String> {
        let cfg = self.config_snapshot();
        let leeway = cfg.token_refresh_leeway_secs;

        if let Some(tokens) = self.load_or_cached_tokens().await?
            && !tokens.is_expired(leeway)
        {
            return Ok(tokens.access_token);
        }

        let _guard = self.refresh_lock.lock().await;
        if let Some(tokens) = self.load_or_cached_tokens().await?
            && !tokens.is_expired(leeway)
        {
            return Ok(tokens.access_token);
        }

        let refreshed = self.refresh_locked().await?;
        Ok(refreshed.access_token)
    }

    async fn refresh_access_token(&self) -> Result<AuthTokens> {
        let _guard = self.refresh_lock.lock().await;
        self.refresh_locked().await
    }

    async fn current_tokens(&self) -> Result<Option<AuthTokens>> {
        self.load_or_cached_tokens().await
    }

    async fn logout(&self) -> Result<()> {
        self.cancel_login();
        let _guard = self.refresh_lock.lock().await;
        {
            let mut guard = self.cached_tokens.write().await;
            *guard = None;
        }
        let _ = self.cancel_tx.send(false);
        self.token_store.clear().await
    }
}

#[derive(Debug, Deserialize)]
struct SpotifyTokenResponse {
    access_token: String,
    token_type: String,
    #[serde(default)]
    scope: Option<String>,
    expires_in: i64,
    #[serde(default)]
    refresh_token: Option<String>,
}

impl SpotifyTokenResponse {
    fn into_auth_tokens(self, previous: Option<&AuthTokens>) -> AuthTokens {
        let expires_in = self.expires_in.max(0);
        let expires_at = Utc::now() + ChronoDuration::seconds(expires_in);

        let scope = match self.scope {
            Some(raw) => raw
                .split_whitespace()
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect(),
            None => previous.map(|p| p.scope.clone()).unwrap_or_default(),
        };

        let refresh_token = self
            .refresh_token
            .filter(|t| !t.is_empty())
            .or_else(|| previous.and_then(|p| p.refresh_token.clone()));

        AuthTokens {
            access_token: self.access_token,
            refresh_token,
            token_type: self.token_type,
            expires_at,
            scope,
        }
    }
}

#[derive(Debug, Deserialize)]
struct SpotifyTokenErrorBody {
    error: String,
    #[serde(default)]
    error_description: Option<String>,
}

fn map_token_error(status: u16, body: &[u8]) -> SourcetifyError {
    if let Ok(parsed) = serde_json::from_slice::<SpotifyTokenErrorBody>(body) {
        let detail = parsed
            .error_description
            .filter(|d| !d.is_empty())
            .map(|d| format!("{}: {d}", parsed.error))
            .unwrap_or_else(|| parsed.error.clone());

        if status == 401 || parsed.error == "invalid_grant" {
            return SourcetifyError::Unauthorized(format!("Spotify token rejected ({detail})"));
        }
        return SourcetifyError::Auth(format!(
            "Spotify token endpoint error (HTTP {status}): {detail}"
        ));
    }

    let text = String::from_utf8_lossy(body);
    if status == 401 {
        SourcetifyError::Unauthorized(format!("Spotify token rejected (HTTP 401): {text}"))
    } else {
        SourcetifyError::Auth(format!(
            "Spotify token endpoint error (HTTP {status}): {text}"
        ))
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;
    use tokio::task::JoinSet;
    use url::Url;

    use super::*;
    use crate::callback_server::{
        await_callback, await_callback_cancellable, listen_for_callback,
        parse_callback_request_line, validate_callback_target,
    };
    use crate::config::validate_redirect_uri;
    use crate::pkce::derive_s256_challenge;

    static TEST_DIR_SEQ: AtomicU64 = AtomicU64::new(0);

    struct TempDirGuard {
        path: PathBuf,
    }

    impl TempDirGuard {
        fn new(label: &str) -> Self {
            let seq = TEST_DIR_SEQ.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "sourcetify_auth_test_{label}_{}_{}",
                std::process::id(),
                seq
            ));
            std::fs::create_dir_all(&path).expect("create temp test dir");
            Self { path }
        }

        fn file(&self, name: &str) -> PathBuf {
            self.path.join(name)
        }
    }

    impl Drop for TempDirGuard {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.path);
        }
    }

    #[test]
    fn pkce_s256_matches_rfc7636_appendix_b_vector() {
        // RFC 7636 Appendix B canonical test vector
        let verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
        let expected_challenge = "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM";
        assert_eq!(derive_s256_challenge(verifier), expected_challenge);
    }

    #[test]
    fn pkce_verifier_and_state_are_url_safe_and_unique() {
        let v1 = pkce::generate_code_verifier();
        let v2 = pkce::generate_code_verifier();
        assert_ne!(v1, v2);
        assert!((43..=128).contains(&v1.len()));
        assert!(
            v1.chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        );

        let s1 = pkce::generate_state();
        let s2 = pkce::generate_state();
        assert_ne!(s1, s2);
        assert!(s1.len() >= 24);
    }

    #[test]
    fn client_id_and_redirect_uri_validation() {
        assert!(ClientId::parse("0123456789abcdef0123456789abcdef").is_ok());
        assert!(ClientId::parse("  0123456789abcdef0123456789abcdef  ").is_ok());
        assert!(ClientId::parse("").is_err());
        assert!(ClientId::parse("short").is_err());
        assert!(ClientId::parse("bad?client=id").is_err());
        assert!(ClientId::parse("has spaces inside").is_err());

        let ok = validate_redirect_uri("http://127.0.0.1:8888/callback").expect("valid uri");
        assert_eq!(ok.bind_addr.port(), 8888);
        assert_eq!(ok.path, "/callback");

        assert!(validate_redirect_uri("https://127.0.0.1:8888/callback").is_err());
        assert!(validate_redirect_uri("http://localhost:8888/callback").is_err());
        assert!(validate_redirect_uri("http://example.com:8888/callback").is_err());
        assert!(validate_redirect_uri("http://127.0.0.1/callback").is_err());
        assert!(validate_redirect_uri("http://127.0.0.1:8888/wrong").is_err());
        assert!(validate_redirect_uri("http://127.0.0.1:8888/callback?foo=bar").is_err());
    }

    #[tokio::test]
    async fn begin_pkce_login_generates_expected_authorize_url() {
        let dir = TempDirGuard::new("auth_url");
        let mut cfg = AuthConfig::with_client_id("0123456789abcdef0123456789abcdef").unwrap();
        cfg.token_store_path = Some(dir.file("tokens.json"));

        let provider = SpotifyAuthProvider::new(cfg).expect("create provider");
        let challenge = provider.begin_pkce_login().await.expect("begin login");

        assert_eq!(
            challenge.code_challenge,
            derive_s256_challenge(&challenge.code_verifier)
        );

        let url = Url::parse(&challenge.authorize_url).expect("parse authorize url");
        assert_eq!(url.scheme(), "https");
        assert_eq!(url.host_str(), Some("accounts.spotify.com"));
        assert_eq!(url.path(), "/authorize");

        let params: std::collections::HashMap<_, _> = url.query_pairs().into_owned().collect();
        assert_eq!(
            params.get("client_id").map(String::as_str),
            Some("0123456789abcdef0123456789abcdef")
        );
        assert_eq!(
            params.get("response_type").map(String::as_str),
            Some("code")
        );
        assert_eq!(
            params.get("redirect_uri").map(String::as_str),
            Some(DEFAULT_REDIRECT_URI)
        );
        assert_eq!(
            params.get("code_challenge_method").map(String::as_str),
            Some("S256")
        );
        assert_eq!(
            params.get("code_challenge").map(String::as_str),
            Some(challenge.code_challenge.as_str())
        );
        assert_eq!(
            params.get("state").map(String::as_str),
            Some(challenge.state.as_str())
        );
        assert!(!params.contains_key("client_secret"));
    }

    #[test]
    fn callback_request_line_and_query_parsing() {
        let req = "GET /callback?code=auth_code_123&state=csrf_xyz HTTP/1.1\r\nHost: 127.0.0.1:8888\r\n\r\n";
        let target = parse_callback_request_line(req).expect("parse request line");
        assert_eq!(target, "/callback?code=auth_code_123&state=csrf_xyz");

        let outcome =
            validate_callback_target(&target, "/callback", "csrf_xyz").expect("valid callback");
        assert_eq!(
            outcome,
            CallbackOutcome::Success(CallbackResult {
                code: "auth_code_123".to_owned(),
                state: "csrf_xyz".to_owned(),
            })
        );

        // Favicon should be ignored cleanly so listener stays alive.
        let favicon =
            validate_callback_target("/favicon.ico", "/callback", "csrf_xyz").expect("ignore");
        assert_eq!(
            favicon,
            CallbackOutcome::IgnorePath("/favicon.ico".to_owned())
        );

        // CSRF mismatch must fail.
        let mismatch = validate_callback_target(&target, "/callback", "wrong_state");
        assert!(matches!(mismatch, Err(SourcetifyError::Auth(_))));

        // Access denied error must fail.
        let denied = validate_callback_target(
            "/callback?error=access_denied&state=csrf_xyz",
            "/callback",
            "csrf_xyz",
        );
        assert!(matches!(denied, Err(SourcetifyError::Auth(_))));

        // Non-GET rejected by line parser.
        assert!(parse_callback_request_line("POST /callback HTTP/1.1\r\n\r\n").is_err());
    }

    #[tokio::test]
    async fn loopback_callback_server_ignores_non_get_and_preconnect_probes() {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind ephemeral loopback");
        let addr = listener.local_addr().expect("local addr");

        let server = tokio::spawn(async move {
            await_callback(
                listener,
                "/callback",
                "expected_state_probe",
                Duration::from_secs(5),
            )
            .await
        });

        // 1. Browser speculative preconnect that drops without sending bytes.
        let preconnect = tokio::net::TcpStream::connect(addr)
            .await
            .expect("preconnect");
        drop(preconnect);

        // 2. Non-GET probe (OPTIONS / POST / HEAD) must not abort login.
        let mut post_stream = tokio::net::TcpStream::connect(addr)
            .await
            .expect("connect post probe");
        post_stream
            .write_all(b"POST /callback HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: 0\r\n\r\n")
            .await
            .unwrap();
        let mut post_resp = String::new();
        post_stream.read_to_string(&mut post_resp).await.unwrap();
        assert!(post_resp.starts_with("HTTP/1.1 405 Method Not Allowed"));

        // 3. Garbage non-HTTP probe must not abort login.
        let mut garbage_stream = tokio::net::TcpStream::connect(addr)
            .await
            .expect("connect garbage probe");
        garbage_stream
            .write_all(b"\x16\x03\x01\x00\x05\r\n\r\n")
            .await
            .unwrap();
        let mut garbage_resp = String::new();
        garbage_stream
            .read_to_string(&mut garbage_resp)
            .await
            .unwrap();
        assert!(garbage_resp.starts_with("HTTP/1.1 400 Bad Request"));

        // 4. Browser requesting /favicon.ico must not abort login.
        let mut fav_stream = tokio::net::TcpStream::connect(addr)
            .await
            .expect("connect favicon");
        fav_stream
            .write_all(b"GET /favicon.ico HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n")
            .await
            .unwrap();
        let mut fav_resp = String::new();
        fav_stream.read_to_string(&mut fav_resp).await.unwrap();
        assert!(fav_resp.starts_with("HTTP/1.1 404 Not Found"));

        // 5. Real OAuth2 redirect callback arrives and succeeds.
        let mut cb_stream = tokio::net::TcpStream::connect(addr)
            .await
            .expect("connect callback");
        cb_stream
            .write_all(
                b"GET /callback?code=spotify_code_999&state=expected_state_probe HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n",
            )
            .await
            .unwrap();
        let mut cb_resp = String::new();
        cb_stream.read_to_string(&mut cb_resp).await.unwrap();
        assert!(cb_resp.starts_with("HTTP/1.1 200 OK"));
        assert!(cb_resp.contains("Signed in to Sourcetify"));

        let result = server.await.expect("join server").expect("callback ok");
        assert_eq!(result.code, "spotify_code_999");
        assert_eq!(result.state, "expected_state_probe");
    }

    #[tokio::test]
    async fn loopback_callback_reports_clear_port_in_use_error() {
        let occupied = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind occupied listener");
        let addr = occupied.local_addr().unwrap();

        let err = listen_for_callback(addr, "/callback", "state_123", Duration::from_secs(1))
            .await
            .expect_err("expected port in use error");
        match err {
            SourcetifyError::Auth(msg) => {
                assert!(msg.contains("already in use"), "unexpected msg: {msg}");
                assert!(
                    msg.contains(&addr.port().to_string()),
                    "expected port in msg: {msg}"
                );
            }
            other => panic!("expected SourcetifyError::Auth, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn loopback_callback_server_times_out_gracefully() {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind ephemeral loopback");
        let err = await_callback(
            listener,
            "/callback",
            "state_timeout",
            Duration::from_millis(50),
        )
        .await
        .expect_err("expected timeout");
        assert!(matches!(err, SourcetifyError::CancelledOrTimeout(_)));
    }

    #[tokio::test]
    async fn cooperative_login_cancellation_aborts_loopback_wait_and_allows_retry() {
        let (cancel_tx, cancel_rx) = watch::channel(false);
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind ephemeral loopback");

        let server = tokio::spawn(async move {
            await_callback_cancellable(
                listener,
                "/callback",
                "state_cancel",
                Duration::from_secs(30),
                cancel_rx,
            )
            .await
        });

        tokio::time::sleep(Duration::from_millis(25)).await;
        cancel_tx.send(true).expect("signal cancel");

        let err = server
            .await
            .expect("join cancelled wait")
            .expect_err("expected cancellation");
        assert!(matches!(err, SourcetifyError::CancelledOrTimeout(_)));

        // Also test full SpotifyAuthProvider::cancel_login() with an available ephemeral loopback port.
        let probe = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = probe.local_addr().unwrap().port();
        drop(probe);

        let dir = TempDirGuard::new("provider_cancel");
        let mut cfg = AuthConfig::with_client_id("0123456789abcdef0123456789abcdef").unwrap();
        cfg.redirect_uri = format!("http://127.0.0.1:{port}/callback");
        cfg.callback_timeout = Duration::from_secs(30);
        cfg.token_store_path = Some(dir.file("tokens.json"));

        let provider = Arc::new(SpotifyAuthProvider::new(cfg).unwrap());
        let challenge = provider.begin_pkce_login().await.unwrap();

        let provider_bg = Arc::clone(&provider);
        let challenge_bg = challenge.clone();
        let login_task =
            tokio::spawn(async move { provider_bg.complete_pkce_login(&challenge_bg).await });

        tokio::time::sleep(Duration::from_millis(25)).await;
        provider.cancel_login();

        let err = login_task
            .await
            .expect("join login task")
            .expect_err("expected cancelled login");
        assert!(matches!(err, SourcetifyError::CancelledOrTimeout(_)));

        // Subsequent login starts cleanly uncancelled.
        let next_challenge = provider.begin_pkce_login().await.unwrap();
        assert_ne!(next_challenge.state, challenge.state);
    }

    #[test]
    fn debug_output_redacts_tokens_and_pkce_verifier() {
        let tokens = AuthTokens {
            access_token: "SECRET_ACCESS_abc".to_owned(),
            refresh_token: Some("SECRET_REFRESH_xyz".to_owned()),
            token_type: "Bearer".to_owned(),
            expires_at: Utc::now() + ChronoDuration::seconds(3600),
            scope: vec!["streaming".to_owned()],
        };
        let rendered = format!("{tokens:?} {tokens:#?}");
        assert!(!rendered.contains("SECRET_ACCESS_abc"));
        assert!(!rendered.contains("SECRET_REFRESH_xyz"));
        assert!(rendered.contains("[REDACTED]"));

        let challenge = PkceChallenge {
            code_verifier: "SECRET_VERIFIER_123".to_owned(),
            code_challenge: "challenge".to_owned(),
            state: "state".to_owned(),
            authorize_url: "https://accounts.spotify.com/authorize".to_owned(),
        };
        let rendered = format!("{challenge:?}");
        assert!(!rendered.contains("SECRET_VERIFIER_123"));
        assert!(rendered.contains("[REDACTED]"));
    }

    #[tokio::test]
    async fn token_store_roundtrip_expiry_and_logout() {
        let dir = TempDirGuard::new("token_store");
        let store_path = dir.file("nested/auth_tokens.json");
        let store = FileTokenStore::new(&store_path);

        assert!(store.load().await.expect("load missing").is_none());

        let valid_tokens = AuthTokens {
            access_token: "access_123".to_owned(),
            refresh_token: Some("refresh_456".to_owned()),
            token_type: "Bearer".to_owned(),
            expires_at: Utc::now() + ChronoDuration::seconds(3600),
            scope: vec!["streaming".to_owned(), "user-read-private".to_owned()],
        };
        assert!(!valid_tokens.is_expired(60));

        let nearly_expired = AuthTokens {
            expires_at: Utc::now() + ChronoDuration::seconds(30),
            ..valid_tokens.clone()
        };
        assert!(nearly_expired.is_expired(60));

        store.save(&valid_tokens).await.expect("save tokens");
        let loaded = store
            .load()
            .await
            .expect("load tokens")
            .expect("tokens present");
        assert_eq!(loaded, valid_tokens);

        store.clear().await.expect("clear tokens");
        assert!(store.load().await.expect("load after clear").is_none());
    }

    #[tokio::test]
    async fn token_exchange_and_refresh_against_local_mock_endpoint() {
        let dir = TempDirGuard::new("mock_token_http");
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind mock token server");
        let addr = listener.local_addr().unwrap();

        // Mock server handles 1st POST (authorization_code) and 2nd POST (refresh_token without new refresh_token)
        let mock_server = tokio::spawn(async move {
            let mut bodies = Vec::new();
            for idx in 0..2 {
                let (mut stream, _) = listener.accept().await.unwrap();
                let mut buf = vec![0u8; 4096];
                let n = stream.read(&mut buf).await.unwrap();
                let req = String::from_utf8_lossy(&buf[..n]).into_owned();
                bodies.push(req);

                let json = if idx == 0 {
                    r#"{"access_token":"tok_initial","token_type":"Bearer","scope":"streaming user-read-private","expires_in":3600,"refresh_token":"ref_keep_me"}"#
                } else {
                    r#"{"access_token":"tok_refreshed","token_type":"Bearer","expires_in":3600}"#
                };
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    json.len(),
                    json
                );
                stream.write_all(resp.as_bytes()).await.unwrap();
                stream.flush().await.unwrap();
            }
            bodies
        });

        let mut cfg = AuthConfig::with_client_id("0123456789abcdef0123456789abcdef").unwrap();
        cfg.token_url = format!("http://{addr}/api/token");
        cfg.token_store_path = Some(dir.file("auth_tokens.json"));

        let provider = SpotifyAuthProvider::new(cfg).unwrap();
        let exchanged = provider
            .exchange_code("code_abc", "verifier_xyz")
            .await
            .expect("exchange code");
        assert_eq!(exchanged.access_token, "tok_initial");
        assert_eq!(exchanged.refresh_token.as_deref(), Some("ref_keep_me"));
        assert_eq!(
            exchanged.scope,
            vec!["streaming".to_owned(), "user-read-private".to_owned()]
        );

        let refreshed = provider
            .refresh_access_token()
            .await
            .expect("refresh token");
        assert_eq!(refreshed.access_token, "tok_refreshed");
        // Preserves original refresh_token & scope when omitted in refresh response
        assert_eq!(refreshed.refresh_token.as_deref(), Some("ref_keep_me"));
        assert_eq!(
            refreshed.scope,
            vec!["streaming".to_owned(), "user-read-private".to_owned()]
        );

        let valid = provider
            .get_valid_access_token()
            .await
            .expect("get cached valid token");
        assert_eq!(valid, "tok_refreshed");

        provider.logout().await.expect("logout");
        assert!(provider.current_tokens().await.unwrap().is_none());

        let requests = mock_server.await.unwrap();
        assert!(requests[0].contains("grant_type=authorization_code"));
        assert!(requests[0].contains("code_verifier=verifier_xyz"));
        assert!(!requests[0].contains("client_secret"));
        assert!(requests[1].contains("grant_type=refresh_token"));
        assert!(requests[1].contains("refresh_token=ref_keep_me"));
    }

    #[tokio::test]
    async fn concurrent_get_valid_access_token_deduplicates_refresh() {
        let dir = TempDirGuard::new("concurrent_refresh_dedup");
        let token_path = dir.file("auth_tokens.json");

        // Pre-seed an expired token with a refresh token on disk.
        let expired = AuthTokens {
            access_token: "tok_expired".to_owned(),
            refresh_token: Some("ref_dedup_123".to_owned()),
            token_type: "Bearer".to_owned(),
            expires_at: Utc::now() - ChronoDuration::seconds(120),
            scope: vec!["streaming".to_owned()],
        };
        FileTokenStore::new(&token_path)
            .save(&expired)
            .await
            .expect("seed expired tokens");

        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind mock refresh server");
        let addr = listener.local_addr().unwrap();

        let refresh_count = Arc::new(AtomicUsize::new(0));
        let refresh_count_srv = Arc::clone(&refresh_count);
        let server_task = tokio::spawn(async move {
            while let Ok((mut stream, _)) = listener.accept().await {
                let count_clone = Arc::clone(&refresh_count_srv);
                tokio::spawn(async move {
                    let mut buf = vec![0u8; 4096];
                    let _ = stream.read(&mut buf).await;
                    let n = count_clone.fetch_add(1, Ordering::SeqCst) + 1;
                    // Delay slightly so concurrent callers overlap at refresh_lock.
                    tokio::time::sleep(Duration::from_millis(30)).await;
                    let json = format!(
                        r#"{{"access_token":"tok_fresh_{n}","token_type":"Bearer","expires_in":3600,"refresh_token":"ref_rotated_{n}"}}"#
                    );
                    let resp = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        json.len(),
                        json
                    );
                    let _ = stream.write_all(resp.as_bytes()).await;
                    let _ = stream.flush().await;
                });
            }
        });

        let mut cfg = AuthConfig::with_client_id("0123456789abcdef0123456789abcdef").unwrap();
        cfg.token_url = format!("http://{addr}/api/token");
        cfg.token_store_path = Some(token_path);

        let provider = Arc::new(SpotifyAuthProvider::new(cfg).unwrap());

        let mut waiters = JoinSet::new();
        for _ in 0..8 {
            let p = Arc::clone(&provider);
            waiters.spawn(async move { p.get_valid_access_token().await });
        }

        let mut tokens = Vec::new();
        while let Some(res) = waiters.join_next().await {
            tokens.push(res.expect("join waiter").expect("valid token"));
        }

        server_task.abort();

        assert_eq!(
            refresh_count.load(Ordering::SeqCst),
            1,
            "expected all 8 concurrent callers to share a single refresh POST"
        );
        assert!(tokens.iter().all(|t| t == "tok_fresh_1"));
    }
}
