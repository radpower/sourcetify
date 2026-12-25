//! OAuth 2.0 Authorization Code + PKCE ("coding authentication") for Spotify.
//!
//! Uses a local loopback callback (`http://127.0.0.1:43821/callback`) with automatic code
//! exchange AND supports pasting either the raw authorization code or the full callback URL.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use url::Url;

pub const OAUTH_REDIRECT_URI: &str = "http://127.0.0.1:43821/callback";
pub const OAUTH_PORT: u16 = 43821;
pub const OAUTH_SCOPES: &str = "streaming user-read-private user-read-email user-library-read user-library-modify user-read-recently-played user-top-read playlist-read-private playlist-read-collaborative";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StoredAuth {
    pub client_id: String,
    pub access_token: Option<String>,
    pub refresh_token: Option<String>,
    pub expires_at_epoch_secs: Option<u64>,
    pub auth_mode: Option<String>,
}

#[derive(Debug, Clone)]
pub struct PendingPkce {
    pub client_id: String,
    pub verifier: String,
    pub state: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct AuthStartInfo {
    pub authorize_url: String,
    pub redirect_uri: String,
    pub state: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct AuthStatus {
    pub connected: bool,
    pub client_id: String,
    pub auth_mode: Option<String>,
    pub awaiting_code: bool,
    pub redirect_uri: String,
    pub has_token: bool,
}

#[derive(Debug, Deserialize)]
struct TokenResponse {
    access_token: String,
    refresh_token: Option<String>,
    expires_in: u64,
}

#[derive(Clone, Default)]
pub struct AuthManager {
    inner: Arc<Mutex<AuthManagerInner>>,
}

#[derive(Default)]
struct AuthManagerInner {
    stored: StoredAuth,
    pending: Option<PendingPkce>,
}

pub fn player_auth_path() -> Result<PathBuf, String> {
    let base = dirs::data_local_dir()
        .ok_or_else(|| "could not resolve local application data directory".to_string())?;
    Ok(base.join("Sourcetify").join("player_auth.json"))
}

fn now_epoch_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Generates a RFC 7636 PKCE `(verifier, S256 challenge)` pair.
pub fn generate_pkce_pair() -> (String, String) {
    let mut verifier_bytes = [0u8; 48];
    rand::rng().fill_bytes(&mut verifier_bytes);
    let verifier = URL_SAFE_NO_PAD.encode(verifier_bytes);
    let challenge = pkce_challenge_from_verifier(&verifier);
    (verifier, challenge)
}

/// Computes the Base64URL-encoded SHA-256 challenge for a PKCE verifier.
pub fn pkce_challenge_from_verifier(verifier: &str) -> String {
    let digest = Sha256::digest(verifier.as_bytes());
    URL_SAFE_NO_PAD.encode(digest)
}

fn generate_state_token() -> String {
    let mut bytes = [0u8; 18];
    rand::rng().fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

/// Builds the official Spotify OAuth 2.0 PKCE authorize URL.
pub fn build_authorize_url(
    client_id: &str,
    challenge: &str,
    state: &str,
) -> Result<String, String> {
    let mut url = Url::parse("https://accounts.spotify.com/authorize")
        .map_err(|e| format!("invalid authorize URL: {e}"))?;
    url.query_pairs_mut()
        .append_pair("client_id", client_id.trim())
        .append_pair("response_type", "code")
        .append_pair("redirect_uri", OAUTH_REDIRECT_URI)
        .append_pair("code_challenge_method", "S256")
        .append_pair("code_challenge", challenge)
        .append_pair("state", state)
        .append_pair("scope", OAUTH_SCOPES);
    Ok(url.to_string())
}

/// Parses either a raw Spotify authorization code OR a full callback URL containing `?code=...`.
pub fn parse_auth_code_input(raw: &str) -> Result<(String, Option<String>), String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("authorization code cannot be empty".into());
    }

    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        let parsed = Url::parse(trimmed).map_err(|e| format!("invalid callback URL: {e}"))?;
        let mut code = None;
        let mut state = None;
        let mut err = None;
        for (k, v) in parsed.query_pairs() {
            match k.as_ref() {
                "code" => code = Some(v.into_owned()),
                "state" => state = Some(v.into_owned()),
                "error" => err = Some(v.into_owned()),
                _ => {}
            }
        }
        if let Some(e) = err {
            return Err(format!("Spotify authorization denied: {e}"));
        }
        let found_code = code
            .ok_or_else(|| "callback URL does not contain a 'code' query parameter".to_string())?;
        return Ok((found_code, state));
    }

    // Handle bare query fragments like "code=AQB...&state=..."
    if trimmed.starts_with("code=") || trimmed.starts_with("?code=") {
        let fake = format!(
            "http://127.0.0.1:{OAUTH_PORT}/callback?{}",
            trimmed.trim_start_matches('?')
        );
        return parse_auth_code_input(&fake);
    }

    if trimmed.chars().any(char::is_whitespace) {
        return Err("authorization code must not contain whitespace".into());
    }

    Ok((trimmed.to_string(), None))
}

impl AuthManager {
    pub fn load_from_disk() -> Self {
        let mgr = Self::default();
        if let Ok(path) = player_auth_path()
            && let Ok(raw) = std::fs::read_to_string(&path)
            && let Ok(stored) = serde_json::from_str::<StoredAuth>(&raw)
            && let Ok(mut guard) = mgr.inner.lock()
        {
            guard.stored = stored;
        }
        mgr
    }

    fn save_to_disk(&self) -> Result<(), String> {
        let stored = self
            .inner
            .lock()
            .map_err(|_| "auth mutex poisoned".to_string())?
            .stored
            .clone();
        let path = player_auth_path()?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(&stored).map_err(|e| e.to_string())?;
        std::fs::write(&path, json).map_err(|e| e.to_string())
    }

    pub fn status(&self) -> AuthStatus {
        let Ok(guard) = self.inner.lock() else {
            return AuthStatus {
                connected: false,
                client_id: String::new(),
                auth_mode: None,
                awaiting_code: false,
                redirect_uri: OAUTH_REDIRECT_URI.to_string(),
                has_token: false,
            };
        };
        let has_token = guard
            .stored
            .access_token
            .as_deref()
            .is_some_and(|t| !t.is_empty());
        AuthStatus {
            connected: has_token || guard.stored.auth_mode.as_deref() == Some("zeroconf"),
            client_id: guard.stored.client_id.clone(),
            auth_mode: guard.stored.auth_mode.clone(),
            awaiting_code: guard.pending.is_some(),
            redirect_uri: OAUTH_REDIRECT_URI.to_string(),
            has_token,
        }
    }

    pub fn begin_pkce(&self, client_id: &str) -> Result<AuthStartInfo, String> {
        let cid = client_id.trim();
        if cid.len() < 16 {
            return Err("Please enter a valid Spotify Client ID from Developer Dashboard.".into());
        }
        let (verifier, challenge) = generate_pkce_pair();
        let state = generate_state_token();
        let authorize_url = build_authorize_url(cid, &challenge, &state)?;

        {
            let mut guard = self
                .inner
                .lock()
                .map_err(|_| "auth mutex poisoned".to_string())?;
            guard.stored.client_id = cid.to_string();
            guard.pending = Some(PendingPkce {
                client_id: cid.to_string(),
                verifier,
                state: state.clone(),
            });
        }
        let _ = self.save_to_disk();

        Ok(AuthStartInfo {
            authorize_url,
            redirect_uri: OAUTH_REDIRECT_URI.to_string(),
            state,
        })
    }

    pub fn mark_zeroconf_connected(&self) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.stored.auth_mode = Some(String::from("zeroconf"));
            guard.pending = None;
        }
        let _ = self.save_to_disk();
    }

    pub fn sign_out(&self) -> Result<(), String> {
        {
            let mut guard = self
                .inner
                .lock()
                .map_err(|_| "auth mutex poisoned".to_string())?;
            let kept_id = guard.stored.client_id.clone();
            guard.stored = StoredAuth {
                client_id: kept_id,
                ..StoredAuth::default()
            };
            guard.pending = None;
        }
        self.save_to_disk()
    }

    /// Waits for Spotify's redirect callback on `127.0.0.1:43821/callback` and exchanges the code.
    pub async fn wait_for_loopback_callback(&self) -> Result<String, String> {
        let addr = format!("127.0.0.1:{OAUTH_PORT}");
        let listener = TcpListener::bind(&addr)
            .await
            .map_err(|e| format!("could not bind callback listener {addr}: {e}"))?;

        let accepted = tokio::time::timeout(Duration::from_secs(300), listener.accept())
            .await
            .map_err(|_| "OAuth callback timed out after 5 minutes".to_string())?
            .map_err(|e| format!("failed to accept OAuth callback: {e}"))?;

        let (mut socket, _) = accepted;
        let mut buf = vec![0u8; 4096];
        let n = socket
            .read(&mut buf)
            .await
            .map_err(|e| format!("failed to read callback request: {e}"))?;
        let req_text = String::from_utf8_lossy(&buf[..n]);
        let request_line = req_text.lines().next().unwrap_or("");
        let path = request_line.split_whitespace().nth(1).unwrap_or("/");
        let full_url = format!("http://127.0.0.1:{OAUTH_PORT}{path}");

        let result = self.exchange_manual_code(&full_url).await;
        let body = if result.is_ok() {
            "<html><body style='background:#090b10;color:#8cebd0;font-family:Segoe UI,sans-serif;display:flex;align-items:center;justify-content:center;height:100vh;margin:0'><div><h2>Sourcetify Player connected</h2><p style='color:#9aa4b8'>You can close this tab and return to Sourcetify Player.</p></div></body></html>"
        } else {
            "<html><body style='background:#090b10;color:#f27482;font-family:Segoe UI,sans-serif;display:flex;align-items:center;justify-content:center;height:100vh;margin:0'><div><h2>Authorization failed</h2><p style='color:#9aa4b8'>Please check Sourcetify Player for details.</p></div></body></html>"
        };
        let status_line = if result.is_ok() {
            "HTTP/1.1 200 OK"
        } else {
            "HTTP/1.1 400 Bad Request"
        };
        let response = format!(
            "{status_line}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let _ = socket.write_all(response.as_bytes()).await;
        let _ = socket.shutdown().await;

        result
    }

    /// Exchanges either a bare authorization code or full callback URL using the pending PKCE verifier.
    pub async fn exchange_manual_code(&self, raw_input: &str) -> Result<String, String> {
        let (code, returned_state) = parse_auth_code_input(raw_input)?;
        let pending = self
            .inner
            .lock()
            .map_err(|_| "auth mutex poisoned".to_string())?
            .pending
            .clone()
            .ok_or_else(|| {
                "No active OAuth session. Click 'Connect with Spotify' first to generate a PKCE challenge."
                    .to_string()
            })?;

        if let Some(st) = returned_state
            && st != pending.state
        {
            return Err("OAuth state mismatch — possible stale or invalid callback URL.".into());
        }

        let client = reqwest::Client::new();
        let resp = client
            .post("https://accounts.spotify.com/api/token")
            .form(&[
                ("grant_type", "authorization_code"),
                ("code", code.as_str()),
                ("redirect_uri", OAUTH_REDIRECT_URI),
                ("client_id", pending.client_id.as_str()),
                ("code_verifier", pending.verifier.as_str()),
            ])
            .send()
            .await
            .map_err(|e| format!("token exchange request failed: {e}"))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(format!("token exchange failed ({status}): {text}"));
        }

        let tok: TokenResponse = resp
            .json()
            .await
            .map_err(|e| format!("invalid token response JSON: {e}"))?;
        let expires_at = now_epoch_secs().saturating_add(tok.expires_in.saturating_sub(30));

        {
            let mut guard = self
                .inner
                .lock()
                .map_err(|_| "auth mutex poisoned".to_string())?;
            guard.stored.client_id = pending.client_id;
            guard.stored.access_token = Some(tok.access_token.clone());
            if let Some(rt) = tok.refresh_token {
                guard.stored.refresh_token = Some(rt);
            }
            guard.stored.expires_at_epoch_secs = Some(expires_at);
            guard.stored.auth_mode = Some(String::from("oauth_pkce"));
            guard.pending = None;
        }
        self.save_to_disk()?;
        Ok(tok.access_token)
    }

    /// Returns a valid Spotify access token, transparently refreshing it if expired.
    pub async fn get_valid_access_token(&self) -> Result<String, String> {
        let (access, refresh, expires, client_id) = {
            let guard = self
                .inner
                .lock()
                .map_err(|_| "auth mutex poisoned".to_string())?;
            (
                guard.stored.access_token.clone(),
                guard.stored.refresh_token.clone(),
                guard.stored.expires_at_epoch_secs.unwrap_or(0),
                guard.stored.client_id.clone(),
            )
        };

        if let Some(tok) = access.as_deref().filter(|t| !t.is_empty())
            && now_epoch_secs() < expires
        {
            return Ok(tok.to_string());
        }

        let rt = refresh.ok_or_else(|| "not authenticated with Spotify OAuth".to_string())?;
        if client_id.trim().is_empty() {
            return Err("Spotify Client ID missing for token refresh".into());
        }

        let client = reqwest::Client::new();
        let resp = client
            .post("https://accounts.spotify.com/api/token")
            .form(&[
                ("grant_type", "refresh_token"),
                ("refresh_token", rt.as_str()),
                ("client_id", client_id.as_str()),
            ])
            .send()
            .await
            .map_err(|e| format!("token refresh request failed: {e}"))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(format!("token refresh failed ({status}): {text}"));
        }

        let tok: TokenResponse = resp
            .json()
            .await
            .map_err(|e| format!("invalid refresh token JSON: {e}"))?;
        let expires_at = now_epoch_secs().saturating_add(tok.expires_in.saturating_sub(30));

        {
            let mut guard = self
                .inner
                .lock()
                .map_err(|_| "auth mutex poisoned".to_string())?;
            guard.stored.access_token = Some(tok.access_token.clone());
            if let Some(new_rt) = tok.refresh_token {
                guard.stored.refresh_token = Some(new_rt);
            }
            guard.stored.expires_at_epoch_secs = Some(expires_at);
        }
        self.save_to_disk()?;
        Ok(tok.access_token)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pkce_challenge_matches_sha256_url_safe_no_pad() {
        let (verifier, challenge) = generate_pkce_pair();
        assert!(verifier.len() >= 43);
        assert!(!challenge.contains('='));
        assert!(!challenge.contains('+'));
        assert!(!challenge.contains('/'));
        assert_eq!(challenge, pkce_challenge_from_verifier(&verifier));
    }

    #[test]
    fn parses_raw_and_callback_url_auth_codes() {
        let (c1, s1) = parse_auth_code_input("AQD_testCode-123").expect("raw code");
        assert_eq!(c1, "AQD_testCode-123");
        assert_eq!(s1, None);

        let (c2, s2) =
            parse_auth_code_input("http://127.0.0.1:43821/callback?code=XYZ987&state=st42")
                .expect("callback url");
        assert_eq!(c2, "XYZ987");
        assert_eq!(s2.as_deref(), Some("st42"));

        let err = parse_auth_code_input("http://127.0.0.1:43821/callback?error=access_denied")
            .expect_err("denied");
        assert!(err.contains("access_denied"));
    }

    #[test]
    fn builds_valid_spotify_authorize_url() {
        let url = build_authorize_url("0123456789abcdef", "chall123", "state456").expect("url");
        assert!(url.starts_with("https://accounts.spotify.com/authorize?"));
        assert!(url.contains("code_challenge_method=S256"));
        assert!(url.contains("response_type=code"));
        assert!(url.contains("state=state456"));
    }
}
