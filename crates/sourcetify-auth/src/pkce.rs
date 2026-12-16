use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use rand::RngCore;
use rand::rngs::OsRng;
use sha2::{Digest, Sha256};
use sourcetify_core::{PkceChallenge, Result, SourcetifyError};
use url::Url;

use crate::config::AuthConfig;

/// Number of CSPRNG bytes for the PKCE `code_verifier` (produces 64 base64url characters).
const VERIFIER_RANDOM_BYTES: usize = 48;

/// Number of CSPRNG bytes for the CSRF `state` token (produces 32 base64url characters).
const STATE_RANDOM_BYTES: usize = 24;

/// Generates a cryptographically random RFC 7636 PKCE `code_verifier`.
#[must_use]
pub fn generate_code_verifier() -> String {
    let mut bytes = [0u8; VERIFIER_RANDOM_BYTES];
    OsRng.fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

/// Generates a cryptographically random CSRF `state` token.
#[must_use]
pub fn generate_state() -> String {
    let mut bytes = [0u8; STATE_RANDOM_BYTES];
    OsRng.fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

/// Derives the RFC 7636 `S256` `code_challenge` from a `code_verifier`.
///
/// `code_challenge = BASE64URL-ENCODE(SHA256(ASCII(code_verifier)))` without padding.
#[must_use]
pub fn derive_s256_challenge(code_verifier: &str) -> String {
    let digest = Sha256::digest(code_verifier.as_bytes());
    URL_SAFE_NO_PAD.encode(digest)
}

/// Builds a Spotify OAuth2 PKCE authorization URL without embedding any client secret.
pub fn build_authorize_url(
    authorize_endpoint: &str,
    client_id: &str,
    redirect_uri: &str,
    scopes: &[String],
    state: &str,
    code_challenge: &str,
) -> Result<String> {
    let mut url = Url::parse(authorize_endpoint).map_err(|err| {
        SourcetifyError::Config(format!(
            "Invalid authorize endpoint URL '{authorize_endpoint}': {err}"
        ))
    })?;

    {
        let mut pairs = url.query_pairs_mut();
        pairs.append_pair("client_id", client_id);
        pairs.append_pair("response_type", "code");
        pairs.append_pair("redirect_uri", redirect_uri);
        pairs.append_pair("code_challenge_method", "S256");
        pairs.append_pair("code_challenge", code_challenge);
        pairs.append_pair("state", state);
        if !scopes.is_empty() {
            pairs.append_pair("scope", &scopes.join(" "));
        }
    }

    Ok(url.into())
}

/// Creates a complete [`PkceChallenge`] from the current [`AuthConfig`].
pub fn create_pkce_challenge(config: &AuthConfig) -> Result<PkceChallenge> {
    let client_id = config.validated_client_id()?;
    let redirect = config.validated_redirect_target()?;

    let code_verifier = generate_code_verifier();
    let code_challenge = derive_s256_challenge(&code_verifier);
    let state = generate_state();
    let authorize_url = build_authorize_url(
        &config.authorize_url,
        client_id.as_str(),
        &redirect.raw,
        &config.scopes,
        &state,
        &code_challenge,
    )?;

    Ok(PkceChallenge {
        code_verifier,
        code_challenge,
        state,
        authorize_url,
    })
}
