use chrono::{DateTime, Utc};
use serde::{Deserialize, Deserializer};
use sourcetify_core::{
    Album, AlbumSummary, Artist, ArtistSummary, AudioBackendKind, AudioQuality, DeviceInfo,
    DeviceType, ImageAsset, Paginated, PlaybackState, Playlist, RepeatMode, SearchResults,
    SourcetifyError, Track, UserProfile,
};

fn default_true() -> bool {
    true
}

/// Deserializes `null` as an empty `Vec<T>` without requiring `T: Default`.
fn deserialize_null_vec<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    T: Deserialize<'de>,
    D: Deserializer<'de>,
{
    Ok(Option::<Vec<T>>::deserialize(deserializer)?.unwrap_or_default())
}

// ============================================================================
// Spotify API Error Mapping
// ============================================================================

#[derive(Debug, Deserialize)]
struct SpotifyErrorEnvelope {
    error: SpotifyErrorBody,
}

#[derive(Debug, Deserialize)]
struct SpotifyErrorBody {
    #[serde(default)]
    status: Option<u16>,
    message: String,
    #[serde(default)]
    reason: Option<String>,
}

/// Maps a non-2xx Spotify Web API HTTP response into a structured [`SourcetifyError`].
#[must_use]
pub fn map_http_error(status: u16, body: &str, retry_after_secs: Option<u64>) -> SourcetifyError {
    if status == 429 {
        return SourcetifyError::RateLimited {
            retry_after_secs: retry_after_secs.unwrap_or(1),
        };
    }

    let parsed = serde_json::from_str::<SpotifyErrorEnvelope>(body).ok();
    let (api_status, message, reason) = match parsed {
        Some(env) => (
            env.error.status.unwrap_or(status),
            env.error.message,
            env.error.reason,
        ),
        None => {
            let trimmed = body.trim();
            let msg = if trimmed.is_empty() {
                format!("HTTP {status} from Spotify Web API")
            } else {
                trimmed.to_string()
            };
            (status, msg, None)
        }
    };

    if status == 401 {
        return SourcetifyError::Unauthorized(message);
    }

    let is_no_active_device = reason
        .as_deref()
        .is_some_and(|r| r.eq_ignore_ascii_case("NO_ACTIVE_DEVICE"))
        || (status == 404 && message.to_ascii_lowercase().contains("no active device"));
    if is_no_active_device {
        return SourcetifyError::NoActiveDevice;
    }

    if status == 404 {
        return SourcetifyError::NotFound(message);
    }

    SourcetifyError::Api {
        status: api_status,
        message,
    }
}

// ============================================================================
// Raw Spotify Web API JSON DTOs
// ============================================================================

#[derive(Debug, Deserialize)]
pub struct SpotifyImage {
    pub url: String,
    #[serde(default)]
    pub width: Option<u32>,
    #[serde(default)]
    pub height: Option<u32>,
}

impl From<SpotifyImage> for ImageAsset {
    fn from(img: SpotifyImage) -> Self {
        Self {
            url: img.url,
            width: img.width,
            height: img.height,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct SpotifyUserProfile {
    pub id: String,
    #[serde(default)]
    pub display_name: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub country: Option<String>,
    #[serde(default)]
    pub product: Option<String>,
    #[serde(default, deserialize_with = "deserialize_null_vec")]
    pub images: Vec<SpotifyImage>,
    pub uri: String,
}

impl From<SpotifyUserProfile> for UserProfile {
    fn from(dto: SpotifyUserProfile) -> Self {
        Self {
            id: dto.id,
            display_name: dto.display_name,
            email: dto.email,
            country: dto.country,
            product: dto.product,
            images: dto.images.into_iter().map(Into::into).collect(),
            uri: dto.uri,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct SpotifyArtistSummary {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub uri: Option<String>,
    pub name: String,
}

impl From<SpotifyArtistSummary> for ArtistSummary {
    fn from(dto: SpotifyArtistSummary) -> Self {
        Self {
            id: dto.id.unwrap_or_default(),
            uri: dto.uri.unwrap_or_default(),
            name: dto.name,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct SpotifyFollowers {
    #[serde(default)]
    pub total: Option<u64>,
}

#[derive(Debug, Deserialize)]
pub struct SpotifyArtist {
    pub id: String,
    pub uri: String,
    pub name: String,
    #[serde(default, deserialize_with = "deserialize_null_vec")]
    pub images: Vec<SpotifyImage>,
    #[serde(default, deserialize_with = "deserialize_null_vec")]
    pub genres: Vec<String>,
    #[serde(default)]
    pub followers: Option<SpotifyFollowers>,
    #[serde(default)]
    pub popularity: Option<u8>,
}

impl From<SpotifyArtist> for Artist {
    fn from(dto: SpotifyArtist) -> Self {
        Self {
            id: dto.id,
            uri: dto.uri,
            name: dto.name,
            images: dto.images.into_iter().map(Into::into).collect(),
            genres: dto.genres,
            followers: dto.followers.and_then(|f| f.total),
            popularity: dto.popularity,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct SpotifyAlbumSummary {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub uri: Option<String>,
    pub name: String,
    #[serde(default, deserialize_with = "deserialize_null_vec")]
    pub images: Vec<SpotifyImage>,
    #[serde(default)]
    pub release_date: Option<String>,
    #[serde(default, deserialize_with = "deserialize_null_vec")]
    pub artists: Vec<SpotifyArtistSummary>,
}

impl From<SpotifyAlbumSummary> for AlbumSummary {
    fn from(dto: SpotifyAlbumSummary) -> Self {
        Self {
            id: dto.id.unwrap_or_default(),
            uri: dto.uri.unwrap_or_default(),
            name: dto.name,
            images: dto.images.into_iter().map(Into::into).collect(),
            release_date: dto.release_date,
            artists: dto.artists.into_iter().map(Into::into).collect(),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct SpotifyTrack {
    #[serde(default)]
    pub id: Option<String>,
    pub uri: String,
    pub name: String,
    #[serde(default, deserialize_with = "deserialize_null_vec")]
    pub artists: Vec<SpotifyArtistSummary>,
    #[serde(default)]
    pub album: Option<SpotifyAlbumSummary>,
    #[serde(default)]
    pub duration_ms: u64,
    #[serde(default)]
    pub track_number: u32,
    #[serde(default)]
    pub disc_number: u32,
    #[serde(default)]
    pub explicit: bool,
    #[serde(default = "default_true")]
    pub is_playable: bool,
    #[serde(default)]
    pub is_local: bool,
    #[serde(default)]
    pub popularity: Option<u8>,
}

impl SpotifyTrack {
    #[must_use]
    pub fn into_track(self, added_at: Option<DateTime<Utc>>) -> Track {
        Track {
            id: self.id.unwrap_or_else(|| self.uri.clone()),
            uri: self.uri,
            name: self.name,
            artists: self.artists.into_iter().map(Into::into).collect(),
            album: self.album.map(Into::into),
            duration_ms: self.duration_ms,
            track_number: self.track_number,
            disc_number: self.disc_number,
            explicit: self.explicit,
            is_playable: self.is_playable,
            is_local: self.is_local,
            popularity: self.popularity,
            added_at,
        }
    }
}

impl From<SpotifyTrack> for Track {
    fn from(dto: SpotifyTrack) -> Self {
        dto.into_track(None)
    }
}

#[derive(Debug, Deserialize)]
pub struct SpotifyAlbum {
    pub id: String,
    pub uri: String,
    pub name: String,
    #[serde(default)]
    pub album_type: Option<String>,
    #[serde(default, deserialize_with = "deserialize_null_vec")]
    pub artists: Vec<SpotifyArtistSummary>,
    #[serde(default, deserialize_with = "deserialize_null_vec")]
    pub images: Vec<SpotifyImage>,
    #[serde(default)]
    pub release_date: Option<String>,
    #[serde(default)]
    pub total_tracks: u32,
    #[serde(default)]
    pub tracks: Option<SpotifyPaging<SpotifyTrack>>,
}

impl From<SpotifyAlbum> for Album {
    fn from(dto: SpotifyAlbum) -> Self {
        let artists: Vec<ArtistSummary> = dto.artists.into_iter().map(Into::into).collect();
        let images: Vec<ImageAsset> = dto.images.into_iter().map(Into::into).collect();
        let summary = AlbumSummary {
            id: dto.id.clone(),
            uri: dto.uri.clone(),
            name: dto.name.clone(),
            images: images.clone(),
            release_date: dto.release_date.clone(),
            artists: artists.clone(),
        };

        let tracks = dto
            .tracks
            .map(|page| {
                page.items
                    .into_iter()
                    .flatten()
                    .map(|item| {
                        let mut track = item.into_track(None);
                        if track.album.is_none() {
                            track.album = Some(summary.clone());
                        }
                        track
                    })
                    .collect()
            })
            .unwrap_or_default();

        Self {
            id: dto.id,
            uri: dto.uri,
            name: dto.name,
            album_type: dto.album_type,
            artists,
            images,
            release_date: dto.release_date,
            total_tracks: dto.total_tracks,
            tracks,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct SpotifyPlaylistOwner {
    pub id: String,
    #[serde(default)]
    pub display_name: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SpotifyPlaylistTracksRef {
    #[serde(default)]
    pub total: u32,
}

#[derive(Debug, Deserialize)]
pub struct SpotifyPlaylist {
    pub id: String,
    pub uri: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    pub owner: SpotifyPlaylistOwner,
    #[serde(default, deserialize_with = "deserialize_null_vec")]
    pub images: Vec<SpotifyImage>,
    #[serde(default)]
    pub tracks: Option<SpotifyPlaylistTracksRef>,
    #[serde(default)]
    pub public: Option<bool>,
    #[serde(default)]
    pub collaborative: bool,
    #[serde(default)]
    pub snapshot_id: Option<String>,
}

impl From<SpotifyPlaylist> for Playlist {
    fn from(dto: SpotifyPlaylist) -> Self {
        Self {
            id: dto.id,
            uri: dto.uri,
            name: dto.name,
            description: dto.description,
            owner_id: dto.owner.id,
            owner_display_name: dto.owner.display_name,
            images: dto.images.into_iter().map(Into::into).collect(),
            total_tracks: dto.tracks.map_or(0, |t| t.total),
            is_public: dto.public,
            is_collaborative: dto.collaborative,
            snapshot_id: dto.snapshot_id,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(bound(deserialize = "T: Deserialize<'de>"))]
pub struct SpotifyPaging<T> {
    #[serde(default, deserialize_with = "deserialize_null_vec")]
    pub items: Vec<Option<T>>,
    #[serde(default)]
    pub total: u32,
    #[serde(default)]
    pub limit: u32,
    #[serde(default)]
    pub offset: u32,
    #[serde(default)]
    pub next: Option<String>,
}

impl<T> SpotifyPaging<T> {
    #[must_use]
    pub fn into_paginated<U>(self, mut map_item: impl FnMut(T) -> Option<U>) -> Paginated<U> {
        let items = self
            .items
            .into_iter()
            .flatten()
            .filter_map(&mut map_item)
            .collect();
        let has_next = self.next.is_some();
        Paginated {
            items,
            total: self.total,
            limit: self.limit,
            offset: self.offset,
            has_next,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct SpotifyPlaylistTrackItem {
    #[serde(default)]
    pub added_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub track: Option<serde_json::Value>,
}

impl SpotifyPlaylistTrackItem {
    #[must_use]
    pub fn into_track(self) -> Option<Track> {
        let value = self.track?;
        if value.is_null() {
            return None;
        }
        // Skip non-track items such as podcast episodes if Spotify includes them in a playlist.
        if let Some(kind) = value.get("type").and_then(serde_json::Value::as_str)
            && kind != "track"
        {
            return None;
        }
        match serde_json::from_value::<SpotifyTrack>(value) {
            Ok(track) => Some(track.into_track(self.added_at)),
            Err(err) => {
                tracing::debug!(error = %err, "skipping unparseable playlist item");
                None
            }
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct SpotifySavedTrackItem {
    #[serde(default)]
    pub added_at: Option<DateTime<Utc>>,
    pub track: SpotifyTrack,
}

impl From<SpotifySavedTrackItem> for Track {
    fn from(dto: SpotifySavedTrackItem) -> Self {
        dto.track.into_track(dto.added_at)
    }
}

#[derive(Debug, Deserialize)]
pub struct SpotifyTopTracksResponse {
    #[serde(default, deserialize_with = "deserialize_null_vec")]
    pub tracks: Vec<SpotifyTrack>,
}

#[derive(Debug, Deserialize)]
pub struct SpotifySearchResponse {
    #[serde(default)]
    pub tracks: Option<SpotifyPaging<SpotifyTrack>>,
    #[serde(default)]
    pub albums: Option<SpotifyPaging<SpotifyAlbumSummary>>,
    #[serde(default)]
    pub artists: Option<SpotifyPaging<SpotifyArtist>>,
    #[serde(default)]
    pub playlists: Option<SpotifyPaging<SpotifyPlaylist>>,
}

impl SpotifySearchResponse {
    #[must_use]
    pub fn into_search_results(self, query: String) -> SearchResults {
        SearchResults {
            query,
            tracks: self
                .tracks
                .map(|p| p.items.into_iter().flatten().map(Into::into).collect())
                .unwrap_or_default(),
            albums: self
                .albums
                .map(|p| p.items.into_iter().flatten().map(Into::into).collect())
                .unwrap_or_default(),
            artists: self
                .artists
                .map(|p| p.items.into_iter().flatten().map(Into::into).collect())
                .unwrap_or_default(),
            playlists: self
                .playlists
                .map(|p| p.items.into_iter().flatten().map(Into::into).collect())
                .unwrap_or_default(),
            is_local_cache: false,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct SpotifyDevicesResponse {
    #[serde(default, deserialize_with = "deserialize_null_vec")]
    pub devices: Vec<SpotifyDevice>,
}

#[derive(Debug, Deserialize)]
pub struct SpotifyDevice {
    #[serde(default)]
    pub id: Option<String>,
    pub name: String,
    #[serde(rename = "type", default)]
    pub device_type: Option<String>,
    #[serde(default)]
    pub is_active: bool,
    #[serde(default)]
    pub is_private_session: bool,
    #[serde(default)]
    pub is_restricted: bool,
    #[serde(default)]
    pub volume_percent: Option<u8>,
    #[serde(default = "default_true")]
    pub supports_volume: bool,
}

impl From<SpotifyDevice> for DeviceInfo {
    fn from(dto: SpotifyDevice) -> Self {
        Self {
            id: dto.id.unwrap_or_default(),
            name: dto.name,
            device_type: parse_device_type(dto.device_type.as_deref()),
            is_active: dto.is_active,
            is_private_session: dto.is_private_session,
            is_restricted: dto.is_restricted,
            volume_percent: dto.volume_percent,
            supports_volume: dto.supports_volume,
        }
    }
}

#[must_use]
pub fn parse_device_type(raw: Option<&str>) -> DeviceType {
    match raw.map(str::to_ascii_lowercase).as_deref() {
        Some("computer") => DeviceType::Computer,
        Some("smartphone") => DeviceType::Smartphone,
        Some("speaker") => DeviceType::Speaker,
        Some("tv") => DeviceType::Tv,
        Some("avr") => DeviceType::Avr,
        Some("stb") => DeviceType::Stb,
        Some("audiodongle" | "audio_dongle") => DeviceType::AudioDongle,
        Some("gameconsole" | "game_console") => DeviceType::GameConsole,
        Some("castvideo" | "cast_video") => DeviceType::CastVideo,
        Some("castaudio" | "cast_audio") => DeviceType::CastAudio,
        Some("automobile") => DeviceType::Automobile,
        _ => DeviceType::Unknown,
    }
}

#[derive(Debug, Deserialize)]
pub struct SpotifyPlaybackContext {
    pub uri: String,
}

#[derive(Debug, Deserialize)]
pub struct SpotifyPlaybackState {
    #[serde(default)]
    pub device: Option<SpotifyDevice>,
    #[serde(default)]
    pub shuffle_state: bool,
    #[serde(default)]
    pub repeat_state: Option<String>,
    #[serde(default)]
    pub progress_ms: Option<u64>,
    #[serde(default)]
    pub is_playing: bool,
    #[serde(default)]
    pub item: Option<serde_json::Value>,
    #[serde(default)]
    pub context: Option<SpotifyPlaybackContext>,
}

impl From<SpotifyPlaybackState> for PlaybackState {
    fn from(dto: SpotifyPlaybackState) -> Self {
        let active_device = dto.device.map(DeviceInfo::from);
        let volume_percent = active_device
            .as_ref()
            .and_then(|d| d.volume_percent)
            .unwrap_or(100);

        let current_track = dto.item.and_then(|val| {
            if val.is_null() {
                return None;
            }
            if let Some(kind) = val.get("type").and_then(serde_json::Value::as_str)
                && kind != "track"
            {
                return None;
            }
            serde_json::from_value::<SpotifyTrack>(val)
                .ok()
                .map(Track::from)
        });

        let duration_ms = current_track.as_ref().map_or(0, |t| t.duration_ms);
        let repeat = match dto.repeat_state.as_deref() {
            Some("track") => RepeatMode::Track,
            Some("context") => RepeatMode::Context,
            _ => RepeatMode::Off,
        };

        Self {
            is_playing: dto.is_playing,
            current_track,
            progress_ms: dto.progress_ms.unwrap_or(0),
            duration_ms,
            shuffle: dto.shuffle_state,
            repeat,
            volume_percent,
            muted: volume_percent == 0,
            active_device,
            backend: AudioBackendKind::SpotifyConnect,
            quality: AudioQuality::High320,
            context_uri: dto.context.map(|c| c.uri),
            sampled_at_ms: Utc::now().timestamp_millis(),
        }
    }
}
