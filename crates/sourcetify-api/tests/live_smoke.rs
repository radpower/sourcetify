use std::sync::Arc;

use async_trait::async_trait;
use sourcetify_api::SpotifyWebApiClient;
use sourcetify_core::{
    AuthProvider, AuthTokens, PkceChallenge, Result, SourcetifyError, SpotifyApi,
};

struct EnvTokenAuth {
    access_token: String,
}

#[async_trait]
impl AuthProvider for EnvTokenAuth {
    fn client_id(&self) -> Option<String> {
        std::env::var("SOURCETIFY_CLIENT_ID").ok()
    }

    async fn set_client_id(&self, _client_id: String) -> Result<()> {
        Ok(())
    }

    async fn begin_pkce_login(&self) -> Result<PkceChallenge> {
        Err(SourcetifyError::Auth(
            "interactive login not supported in live_smoke".into(),
        ))
    }

    async fn complete_pkce_login(&self, _challenge: &PkceChallenge) -> Result<AuthTokens> {
        Err(SourcetifyError::Auth(
            "interactive login not supported in live_smoke".into(),
        ))
    }

    async fn get_valid_access_token(&self) -> Result<String> {
        Ok(self.access_token.clone())
    }

    async fn refresh_access_token(&self) -> Result<AuthTokens> {
        Err(SourcetifyError::Unauthorized(
            "no refresh token configured for live_smoke; supply a fresh SOURCETIFY_TEST_ACCESS_TOKEN"
                .into(),
        ))
    }

    async fn current_tokens(&self) -> Result<Option<AuthTokens>> {
        Ok(None)
    }

    async fn logout(&self) -> Result<()> {
        Ok(())
    }
}

/// Opt-in live Spotify Web API smoke test.
///
/// Run manually with:
/// `$env:SOURCETIFY_TEST_ACCESS_TOKEN="<token>"; cargo test -p sourcetify-api --test live_smoke -- --ignored`
#[tokio::test]
#[ignore = "requires SOURCETIFY_TEST_ACCESS_TOKEN and live Spotify Web API access"]
async fn live_spotify_api_smoke_test() {
    let token = std::env::var("SOURCETIFY_TEST_ACCESS_TOKEN")
        .expect("SOURCETIFY_TEST_ACCESS_TOKEN must be set to run live_smoke");
    let auth = Arc::new(EnvTokenAuth {
        access_token: token,
    });
    let client = SpotifyWebApiClient::new(auth).expect("construct SpotifyWebApiClient");

    let profile = client.me().await.expect("GET /v1/me");
    assert!(!profile.id.is_empty());

    let playlists = client
        .all_my_playlists()
        .await
        .expect("GET /v1/me/playlists");
    let _devices = client.devices().await.expect("GET /v1/me/player/devices");
    let search = client
        .search("daft punk", 5, 0)
        .await
        .expect("GET /v1/search");
    assert!(!search.is_local_cache);

    if let Some(url) = playlists
        .iter()
        .find_map(|p| p.artwork_url())
        .or_else(|| search.tracks.iter().find_map(|t| t.artwork_url()))
    {
        let bytes = client
            .fetch_artwork_bytes(url)
            .await
            .expect("fetch live artwork bytes");
        assert!(!bytes.is_empty());
    }
}
