use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use reqwest::header::{AUTHORIZATION, HeaderMap, RETRY_AFTER};
use reqwest::{Client, Method, StatusCode};
use serde::Serialize;
use serde::de::DeserializeOwned;
use sourcetify_core::{
    Album, AlbumSummary, Artist, AuthProvider, DeviceInfo, Paginated, PlaybackState, Playlist,
    RepeatMode, Result, SearchResults, SourcetifyError, SpotifyApi, Track, UserProfile,
};
use tracing::{debug, warn};
use url::Url;

use crate::endpoints::{self, DEFAULT_BASE_URL, MAX_TRACK_BATCH_SIZE};

/// Maximum permitted artwork download size (5 MiB).
pub const MAX_ARTWORK_BYTES: usize = 5 * 1024 * 1024;

const ARTWORK_TIMEOUT_SECS: u64 = 10;
const PLAYLIST_PAGE_LIMIT: u32 = 50;
const PLAYLIST_TRACK_PAGE_LIMIT: u32 = 100;
const MAX_CONSECUTIVE_EMPTY_PAGES: usize = 5;
use crate::mapping::{
    SpotifyAlbum, SpotifyAlbumSummary, SpotifyArtist, SpotifyDevicesResponse, SpotifyPaging,
    SpotifyPlaybackState, SpotifyPlaylist, SpotifyPlaylistTrackItem, SpotifySavedTrackItem,
    SpotifySearchResponse, SpotifyTopTracksResponse, SpotifyUserProfile, map_http_error,
};

/// Configuration for HTTP 429 rate-limit backoff and HTTP 401 refresh behavior.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryConfig {
    /// Maximum number of retries performed on HTTP 429 responses.
    pub max_rate_limit_retries: u32,
    /// Upper bound (in seconds) on a single `Retry-After` sleep before failing with [`SourcetifyError::RateLimited`].
    pub max_retry_after_secs: u64,
    /// Whether to automatically invoke [`AuthProvider::refresh_access_token`] and retry once on HTTP 401.
    pub retry_on_401: bool,
}

impl Default for RetryConfig {
    fn default() -> Self {
        Self {
            max_rate_limit_retries: 3,
            max_retry_after_secs: 30,
            retry_on_401: true,
        }
    }
}

/// Parses an HTTP `Retry-After` header into whole seconds.
///
/// Supports both integer delta-seconds (e.g. `"5"`) and RFC 2822 HTTP-date strings.
#[must_use]
pub fn parse_retry_after_secs(headers: &HeaderMap) -> Option<u64> {
    let raw = headers.get(RETRY_AFTER)?.to_str().ok()?.trim();
    if let Ok(secs) = raw.parse::<u64>() {
        return Some(secs);
    }
    if let Ok(target) = DateTime::parse_from_rfc2822(raw) {
        let delta = target.with_timezone(&Utc) - Utc::now();
        return Some(delta.num_seconds().max(0) as u64);
    }
    None
}

#[derive(Serialize)]
struct TrackIdsBody<'a> {
    ids: &'a [String],
}

#[derive(Serialize)]
struct PlayOffsetBody {
    position: u32,
}

#[derive(Serialize)]
struct PlayRequestBody<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    context_uri: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    uris: Option<&'a [String]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    offset: Option<PlayOffsetBody>,
    #[serde(skip_serializing_if = "Option::is_none")]
    position_ms: Option<u64>,
}

#[derive(Serialize)]
struct TransferPlaybackBody<'a> {
    device_ids: [&'a str; 1],
    play: bool,
}

/// Asynchronous Spotify Web API client implementing [`SpotifyApi`].
pub struct SpotifyWebApiClient {
    http: Client,
    auth: Arc<dyn AuthProvider>,
    base_url: String,
    retry_config: RetryConfig,
}

impl SpotifyWebApiClient {
    /// Creates a new client targeting `https://api.spotify.com/v1` with default timeouts and retry policy.
    pub fn new(auth: Arc<dyn AuthProvider>) -> Result<Self> {
        let http = Client::builder()
            .timeout(Duration::from_secs(15))
            .user_agent("Sourcetify/0.1")
            .build()
            .map_err(|err| SourcetifyError::Network(err.to_string()))?;
        Ok(Self {
            http,
            auth,
            base_url: String::from(DEFAULT_BASE_URL),
            retry_config: RetryConfig::default(),
        })
    }

    /// Creates a client with a custom `reqwest::Client`, base URL, and retry configuration.
    #[must_use]
    pub fn with_config(
        auth: Arc<dyn AuthProvider>,
        http: Client,
        base_url: impl Into<String>,
        retry_config: RetryConfig,
    ) -> Self {
        Self {
            http,
            auth,
            base_url: base_url.into(),
            retry_config,
        }
    }

    async fn execute_raw(
        &self,
        method: Method,
        url: Url,
        body: Option<&serde_json::Value>,
    ) -> Result<(StatusCode, Vec<u8>)> {
        let mut token = self.auth.get_valid_access_token().await?;
        let mut refreshed_401 = false;
        let mut rate_limit_retries = 0_u32;

        loop {
            let mut req = self
                .http
                .request(method.clone(), url.clone())
                .header(AUTHORIZATION, format!("Bearer {token}"));

            if let Some(json_body) = body {
                req = req.json(json_body);
            }

            let resp = req.send().await.map_err(|err| {
                if err.is_timeout() {
                    SourcetifyError::CancelledOrTimeout(err.to_string())
                } else {
                    SourcetifyError::Network(err.to_string())
                }
            })?;

            let status = resp.status();
            let retry_after = parse_retry_after_secs(resp.headers());
            let bytes = resp
                .bytes()
                .await
                .map_err(|err| SourcetifyError::Network(err.to_string()))?;

            if status.is_success() {
                return Ok((status, bytes.to_vec()));
            }

            if status == StatusCode::UNAUTHORIZED
                && self.retry_config.retry_on_401
                && !refreshed_401
            {
                debug!(url = %url, "Spotify API returned 401; refreshing access token");
                let new_tokens = self.auth.refresh_access_token().await?;
                token = new_tokens.access_token;
                refreshed_401 = true;
                continue;
            }

            if status == StatusCode::TOO_MANY_REQUESTS {
                let wait_secs = retry_after.unwrap_or(1);
                if rate_limit_retries < self.retry_config.max_rate_limit_retries
                    && wait_secs <= self.retry_config.max_retry_after_secs
                {
                    rate_limit_retries += 1;
                    warn!(
                        url = %url,
                        wait_secs,
                        attempt = rate_limit_retries,
                        "Spotify API rate limited (429); backing off"
                    );
                    if wait_secs > 0 {
                        tokio::time::sleep(Duration::from_secs(wait_secs)).await;
                    }
                    continue;
                }
                return Err(SourcetifyError::RateLimited {
                    retry_after_secs: wait_secs,
                });
            }

            let body_text = String::from_utf8_lossy(&bytes);
            return Err(map_http_error(status.as_u16(), &body_text, retry_after));
        }
    }

    async fn get_json<T: DeserializeOwned>(&self, url: Url) -> Result<T> {
        let (_, bytes) = self.execute_raw(Method::GET, url, None).await?;
        serde_json::from_slice(&bytes)
            .map_err(|err| SourcetifyError::Serialization(format!("failed to decode JSON: {err}")))
    }

    async fn send_empty<B: Serialize + Sync>(
        &self,
        method: Method,
        url: Url,
        body: Option<&B>,
    ) -> Result<()> {
        let json_body = match body {
            Some(payload) => Some(
                serde_json::to_value(payload)
                    .map_err(|err| SourcetifyError::Serialization(err.to_string()))?,
            ),
            None => None,
        };
        let _ = self.execute_raw(method, url, json_body.as_ref()).await?;
        Ok(())
    }

    /// Downloads cover artwork bytes from an `http`/`https` URL with a 10s timeout and 5 MiB limit.
    ///
    /// Does not attach Spotify OAuth bearer headers, keeping tokens off CDN/third-party image hosts.
    pub async fn fetch_artwork_bytes(&self, url: &str) -> Result<Vec<u8>> {
        let parsed = Url::parse(url)
            .map_err(|err| SourcetifyError::Config(format!("invalid artwork URL: {err}")))?;
        match parsed.scheme() {
            "http" | "https" => {}
            scheme => {
                return Err(SourcetifyError::Config(format!(
                    "unsupported artwork URL scheme '{scheme}'; expected http or https"
                )));
            }
        }

        let mut resp = self
            .http
            .get(parsed)
            .timeout(Duration::from_secs(ARTWORK_TIMEOUT_SECS))
            .send()
            .await
            .map_err(|err| {
                if err.is_timeout() {
                    SourcetifyError::CancelledOrTimeout(err.to_string())
                } else {
                    SourcetifyError::Network(err.to_string())
                }
            })?;

        let status = resp.status();
        if !status.is_success() {
            let code = status.as_u16();
            if code == 404 {
                return Err(SourcetifyError::NotFound(format!(
                    "artwork not found at {url}"
                )));
            }
            return Err(SourcetifyError::Api {
                status: code,
                message: format!("artwork fetch failed with HTTP {code}"),
            });
        }

        if let Some(len) = resp.content_length()
            && len > MAX_ARTWORK_BYTES as u64
        {
            return Err(SourcetifyError::Network(format!(
                "artwork Content-Length ({len} bytes) exceeds {MAX_ARTWORK_BYTES} byte limit"
            )));
        }

        let initial_cap = resp
            .content_length()
            .and_then(|n| usize::try_from(n).ok())
            .map_or(16 * 1024, |n| n.min(MAX_ARTWORK_BYTES));
        let mut buf = Vec::with_capacity(initial_cap);

        while let Some(chunk) = resp.chunk().await.map_err(|err| {
            if err.is_timeout() {
                SourcetifyError::CancelledOrTimeout(err.to_string())
            } else {
                SourcetifyError::Network(err.to_string())
            }
        })? {
            if buf.len().saturating_add(chunk.len()) > MAX_ARTWORK_BYTES {
                return Err(SourcetifyError::Network(format!(
                    "artwork payload exceeds {MAX_ARTWORK_BYTES} byte limit"
                )));
            }
            buf.extend_from_slice(&chunk);
        }

        Ok(buf)
    }

    /// Paginates through `/v1/me/playlists` until all user playlists have been collected.
    pub async fn all_my_playlists(&self) -> Result<Vec<Playlist>> {
        let mut all = Vec::new();
        let mut offset = 0_u32;

        loop {
            let page = self.my_playlists(PLAYLIST_PAGE_LIMIT, offset).await?;
            let count = u32::try_from(page.items.len()).unwrap_or(u32::MAX);
            let has_next = page.has_next;
            let total = page.total;
            let step = if page.limit > 0 { page.limit } else { count };
            all.extend(page.items);

            if !has_next || step == 0 {
                break;
            }
            offset = offset.saturating_add(step);
            if total > 0 && offset >= total {
                break;
            }
        }

        Ok(all)
    }

    /// Paginates through `/v1/playlists/{id}/tracks` up to `max_tracks` with bounded pages
    /// and automatic HTTP 401 refresh / HTTP 429 `Retry-After` safety.
    pub async fn all_playlist_tracks(
        &self,
        playlist_id: &str,
        max_tracks: usize,
    ) -> Result<Vec<Track>> {
        if max_tracks == 0 {
            return Ok(Vec::new());
        }

        let mut all = Vec::with_capacity(max_tracks.min(PLAYLIST_TRACK_PAGE_LIMIT as usize));
        let mut offset = 0_u32;
        let mut consecutive_empty_pages = 0_usize;
        let max_pages = max_tracks.saturating_add(MAX_CONSECUTIVE_EMPTY_PAGES);

        for _ in 0..max_pages {
            let remaining = max_tracks.saturating_sub(all.len());
            if remaining == 0 {
                break;
            }
            let request_limit = u32::try_from(remaining)
                .unwrap_or(PLAYLIST_TRACK_PAGE_LIMIT)
                .clamp(1, PLAYLIST_TRACK_PAGE_LIMIT);

            let page = self
                .playlist_tracks(playlist_id, request_limit, offset)
                .await?;
            let count = u32::try_from(page.items.len()).unwrap_or(u32::MAX);
            let has_next = page.has_next;
            let total = page.total;
            let step = if page.limit > 0 { page.limit } else { count };

            if page.items.is_empty() {
                consecutive_empty_pages += 1;
            } else {
                consecutive_empty_pages = 0;
                all.extend(page.items);
                if all.len() >= max_tracks {
                    all.truncate(max_tracks);
                    break;
                }
            }

            if !has_next || step == 0 || consecutive_empty_pages >= MAX_CONSECUTIVE_EMPTY_PAGES {
                break;
            }

            offset = offset.saturating_add(step);
            if total > 0 && offset >= total {
                break;
            }
        }

        Ok(all)
    }
}

#[async_trait]
impl SpotifyApi for SpotifyWebApiClient {
    async fn me(&self) -> Result<UserProfile> {
        let url = endpoints::me(&self.base_url)?;
        let dto: SpotifyUserProfile = self.get_json(url).await?;
        Ok(dto.into())
    }

    async fn my_playlists(&self, limit: u32, offset: u32) -> Result<Paginated<Playlist>> {
        let url = endpoints::my_playlists(&self.base_url, limit, offset)?;
        let page: SpotifyPaging<SpotifyPlaylist> = self.get_json(url).await?;
        Ok(page.into_paginated(|p| Some(p.into())))
    }

    async fn playlist_tracks(
        &self,
        playlist_id: &str,
        limit: u32,
        offset: u32,
    ) -> Result<Paginated<Track>> {
        let url = endpoints::playlist_tracks(&self.base_url, playlist_id, limit, offset)?;
        let page: SpotifyPaging<SpotifyPlaylistTrackItem> = self.get_json(url).await?;
        Ok(page.into_paginated(SpotifyPlaylistTrackItem::into_track))
    }

    async fn saved_tracks(&self, limit: u32, offset: u32) -> Result<Paginated<Track>> {
        let url = endpoints::saved_tracks(&self.base_url, limit, offset)?;
        let page: SpotifyPaging<SpotifySavedTrackItem> = self.get_json(url).await?;
        Ok(page.into_paginated(|item| Some(item.into())))
    }

    async fn save_tracks(&self, track_ids: &[String]) -> Result<()> {
        if track_ids.is_empty() {
            return Ok(());
        }
        for chunk in track_ids.chunks(MAX_TRACK_BATCH_SIZE) {
            let url = endpoints::me_tracks(&self.base_url)?;
            let body = TrackIdsBody { ids: chunk };
            self.send_empty(Method::PUT, url, Some(&body)).await?;
        }
        Ok(())
    }

    async fn remove_saved_tracks(&self, track_ids: &[String]) -> Result<()> {
        if track_ids.is_empty() {
            return Ok(());
        }
        for chunk in track_ids.chunks(MAX_TRACK_BATCH_SIZE) {
            let url = endpoints::me_tracks(&self.base_url)?;
            let body = TrackIdsBody { ids: chunk };
            self.send_empty(Method::DELETE, url, Some(&body)).await?;
        }
        Ok(())
    }

    async fn check_saved_tracks(&self, track_ids: &[String]) -> Result<Vec<bool>> {
        if track_ids.is_empty() {
            return Ok(Vec::new());
        }
        let mut results = Vec::with_capacity(track_ids.len());
        for chunk in track_ids.chunks(MAX_TRACK_BATCH_SIZE) {
            let url = endpoints::check_saved_tracks(&self.base_url, chunk)?;
            let batch: Vec<bool> = self.get_json(url).await?;
            results.extend(batch);
        }
        Ok(results)
    }

    async fn search(&self, query: &str, limit: u32, offset: u32) -> Result<SearchResults> {
        let url = endpoints::search(&self.base_url, query, limit, offset)?;
        let dto: SpotifySearchResponse = self.get_json(url).await?;
        Ok(dto.into_search_results(query.to_string()))
    }

    async fn album(&self, album_id: &str) -> Result<Album> {
        let url = endpoints::album(&self.base_url, album_id)?;
        let dto: SpotifyAlbum = self.get_json(url).await?;
        Ok(dto.into())
    }

    async fn artist(&self, artist_id: &str) -> Result<Artist> {
        let url = endpoints::artist(&self.base_url, artist_id)?;
        let dto: SpotifyArtist = self.get_json(url).await?;
        Ok(dto.into())
    }

    async fn artist_top_tracks(&self, artist_id: &str, market: Option<&str>) -> Result<Vec<Track>> {
        let url = endpoints::artist_top_tracks(&self.base_url, artist_id, market)?;
        let dto: SpotifyTopTracksResponse = self.get_json(url).await?;
        Ok(dto.tracks.into_iter().map(Into::into).collect())
    }

    async fn artist_albums(
        &self,
        artist_id: &str,
        limit: u32,
        offset: u32,
    ) -> Result<Paginated<AlbumSummary>> {
        let url = endpoints::artist_albums(&self.base_url, artist_id, limit, offset)?;
        let page: SpotifyPaging<SpotifyAlbumSummary> = self.get_json(url).await?;
        Ok(page.into_paginated(|a| Some(a.into())))
    }

    async fn playback_state(&self) -> Result<Option<PlaybackState>> {
        let url = endpoints::player(&self.base_url)?;
        let (status, bytes) = self.execute_raw(Method::GET, url, None).await?;
        if status == StatusCode::NO_CONTENT || bytes.is_empty() {
            return Ok(None);
        }
        let dto: SpotifyPlaybackState = serde_json::from_slice(&bytes).map_err(|err| {
            SourcetifyError::Serialization(format!("failed to decode playback state: {err}"))
        })?;
        Ok(Some(dto.into()))
    }

    async fn devices(&self) -> Result<Vec<DeviceInfo>> {
        let url = endpoints::player_devices(&self.base_url)?;
        let dto: SpotifyDevicesResponse = self.get_json(url).await?;
        Ok(dto.devices.into_iter().map(Into::into).collect())
    }

    async fn play(
        &self,
        device_id: Option<&str>,
        context_uri: Option<&str>,
        uris: Option<&[String]>,
        offset_position: Option<u32>,
        position_ms: Option<u64>,
    ) -> Result<()> {
        let url = endpoints::player_play(&self.base_url, device_id)?;
        let has_body = context_uri.is_some()
            || uris.is_some()
            || offset_position.is_some()
            || position_ms.is_some();

        if has_body {
            let body = PlayRequestBody {
                context_uri,
                uris,
                offset: offset_position.map(|position| PlayOffsetBody { position }),
                position_ms,
            };
            self.send_empty(Method::PUT, url, Some(&body)).await
        } else {
            self.send_empty::<serde_json::Value>(Method::PUT, url, None)
                .await
        }
    }

    async fn pause(&self, device_id: Option<&str>) -> Result<()> {
        let url = endpoints::player_pause(&self.base_url, device_id)?;
        self.send_empty::<serde_json::Value>(Method::PUT, url, None)
            .await
    }

    async fn next_track(&self, device_id: Option<&str>) -> Result<()> {
        let url = endpoints::player_next(&self.base_url, device_id)?;
        self.send_empty::<serde_json::Value>(Method::POST, url, None)
            .await
    }

    async fn previous_track(&self, device_id: Option<&str>) -> Result<()> {
        let url = endpoints::player_previous(&self.base_url, device_id)?;
        self.send_empty::<serde_json::Value>(Method::POST, url, None)
            .await
    }

    async fn seek(&self, position_ms: u64, device_id: Option<&str>) -> Result<()> {
        let url = endpoints::player_seek(&self.base_url, position_ms, device_id)?;
        self.send_empty::<serde_json::Value>(Method::PUT, url, None)
            .await
    }

    async fn set_volume(&self, volume_percent: u8, device_id: Option<&str>) -> Result<()> {
        let url = endpoints::player_volume(&self.base_url, volume_percent, device_id)?;
        self.send_empty::<serde_json::Value>(Method::PUT, url, None)
            .await
    }

    async fn transfer_playback(&self, device_id: &str, play: bool) -> Result<()> {
        let url = endpoints::player(&self.base_url)?;
        let body = TransferPlaybackBody {
            device_ids: [device_id],
            play,
        };
        self.send_empty(Method::PUT, url, Some(&body)).await
    }

    async fn set_shuffle(&self, state: bool, device_id: Option<&str>) -> Result<()> {
        let url = endpoints::player_shuffle(&self.base_url, state, device_id)?;
        self.send_empty::<serde_json::Value>(Method::PUT, url, None)
            .await
    }

    async fn set_repeat(&self, mode: RepeatMode, device_id: Option<&str>) -> Result<()> {
        let url = endpoints::player_repeat(&self.base_url, mode, device_id)?;
        self.send_empty::<serde_json::Value>(Method::PUT, url, None)
            .await
    }

    async fn add_to_queue(&self, uri: &str, device_id: Option<&str>) -> Result<()> {
        let url = endpoints::player_queue(&self.base_url, uri, device_id)?;
        self.send_empty::<serde_json::Value>(Method::POST, url, None)
            .await
    }
}
