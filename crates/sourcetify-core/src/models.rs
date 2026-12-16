use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::sync::Arc;

/// Standard Spotify image asset with optional pixel dimensions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImageAsset {
    pub url: String,
    #[serde(default)]
    pub width: Option<u32>,
    #[serde(default)]
    pub height: Option<u32>,
}

/// Lightweight artist reference embedded inside tracks and albums.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtistSummary {
    pub id: String,
    pub uri: String,
    pub name: String,
}

/// Full artist profile returned by `/artists/{id}` or search endpoints.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Artist {
    pub id: String,
    pub uri: String,
    pub name: String,
    #[serde(default)]
    pub images: Vec<ImageAsset>,
    #[serde(default)]
    pub genres: Vec<String>,
    #[serde(default)]
    pub followers: Option<u64>,
    #[serde(default)]
    pub popularity: Option<u8>,
}

impl Artist {
    /// Returns the preferred primary artwork URL, if available.
    #[must_use]
    pub fn artwork_url(&self) -> Option<&str> {
        self.images.first().map(|img| img.url.as_str())
    }

    /// Converts this full artist DTO into a lightweight [`ArtistSummary`].
    #[must_use]
    pub fn to_summary(&self) -> ArtistSummary {
        ArtistSummary {
            id: self.id.clone(),
            uri: self.uri.clone(),
            name: self.name.clone(),
        }
    }
}

/// Lightweight album reference embedded inside tracks and search results.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlbumSummary {
    pub id: String,
    pub uri: String,
    pub name: String,
    #[serde(default)]
    pub images: Vec<ImageAsset>,
    #[serde(default)]
    pub release_date: Option<String>,
    #[serde(default)]
    pub artists: Vec<ArtistSummary>,
}

impl AlbumSummary {
    /// Returns the preferred album cover URL, if available.
    #[must_use]
    pub fn artwork_url(&self) -> Option<&str> {
        self.images.first().map(|img| img.url.as_str())
    }
}

/// Full album DTO with track listing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Album {
    pub id: String,
    pub uri: String,
    pub name: String,
    #[serde(default)]
    pub album_type: Option<String>,
    #[serde(default)]
    pub artists: Vec<ArtistSummary>,
    #[serde(default)]
    pub images: Vec<ImageAsset>,
    #[serde(default)]
    pub release_date: Option<String>,
    #[serde(default)]
    pub total_tracks: u32,
    #[serde(default)]
    pub tracks: Vec<Track>,
}

impl Album {
    /// Returns the preferred album cover URL, if available.
    #[must_use]
    pub fn artwork_url(&self) -> Option<&str> {
        self.images.first().map(|img| img.url.as_str())
    }

    /// Converts this full album DTO into a lightweight [`AlbumSummary`].
    #[must_use]
    pub fn to_summary(&self) -> AlbumSummary {
        AlbumSummary {
            id: self.id.clone(),
            uri: self.uri.clone(),
            name: self.name.clone(),
            images: self.images.clone(),
            release_date: self.release_date.clone(),
            artists: self.artists.clone(),
        }
    }
}

/// Core track DTO used in virtualized track tables, queues, and playback state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Track {
    pub id: String,
    pub uri: String,
    pub name: String,
    #[serde(default)]
    pub artists: Vec<ArtistSummary>,
    #[serde(default)]
    pub album: Option<AlbumSummary>,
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
    #[serde(default)]
    pub added_at: Option<DateTime<Utc>>,
}

const fn default_true() -> bool {
    true
}

impl Track {
    /// Formats comma-separated artist names for compact UI rendering.
    #[must_use]
    pub fn artists_display(&self) -> String {
        if self.artists.is_empty() {
            return String::from("Unknown Artist");
        }
        self.artists
            .iter()
            .map(|a| a.name.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Returns the primary artist name, if present.
    #[must_use]
    pub fn primary_artist_name(&self) -> &str {
        self.artists
            .first()
            .map(|a| a.name.as_str())
            .unwrap_or("Unknown Artist")
    }

    /// Returns the track's album artwork URL, if available.
    #[must_use]
    pub fn artwork_url(&self) -> Option<&str> {
        self.album.as_ref().and_then(AlbumSummary::artwork_url)
    }
}

/// Playlist metadata DTO.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Playlist {
    pub id: String,
    pub uri: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    pub owner_id: String,
    #[serde(default)]
    pub owner_display_name: Option<String>,
    #[serde(default)]
    pub images: Vec<ImageAsset>,
    #[serde(default)]
    pub total_tracks: u32,
    #[serde(default)]
    pub is_public: Option<bool>,
    #[serde(default)]
    pub is_collaborative: bool,
    #[serde(default)]
    pub snapshot_id: Option<String>,
}

impl Playlist {
    /// Returns the preferred playlist cover URL, if available.
    #[must_use]
    pub fn artwork_url(&self) -> Option<&str> {
        self.images.first().map(|img| img.url.as_str())
    }
}

/// Generic paginated slice returned by Web API and SQLite cache queries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Paginated<T> {
    pub items: Vec<T>,
    pub total: u32,
    pub limit: u32,
    pub offset: u32,
    pub has_next: bool,
}

impl<T> Paginated<T> {
    /// Creates an empty paginated response.
    #[must_use]
    pub fn empty(limit: u32, offset: u32) -> Self {
        Self {
            items: Vec::new(),
            total: 0,
            limit,
            offset,
            has_next: false,
        }
    }
}

/// Repeat mode matching Spotify playback semantics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum RepeatMode {
    #[default]
    Off,
    Context,
    Track,
}

impl RepeatMode {
    /// Cycles `Off -> Context -> Track -> Off`.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Off => Self::Context,
            Self::Context => Self::Track,
            Self::Track => Self::Off,
        }
    }

    /// Returns the Spotify Web API query parameter representation.
    #[must_use]
    pub const fn as_spotify_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Context => "context",
            Self::Track => "track",
        }
    }
}

/// Audio quality tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum AudioQuality {
    /// 96 kbps Ogg Vorbis.
    Low96,
    /// 160 kbps Ogg Vorbis.
    Normal160,
    /// 320 kbps Ogg Vorbis (Spotify Premium standard high quality).
    #[default]
    High320,
    /// Lossless FLAC (Spotify Connect / official desktop when PlayPlay DRM blocks `librespot`).
    LosslessFlac,
}

impl AudioQuality {
    /// Returns a concise human-readable quality badge label.
    #[must_use]
    pub const fn badge_label(self) -> &'static str {
        match self {
            Self::Low96 => "OGG 96k",
            Self::Normal160 => "OGG 160k",
            Self::High320 => "OGG 320k",
            Self::LosslessFlac => "FLAC Lossless",
        }
    }
}

/// Active audio output / control backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum AudioBackendKind {
    /// Automatically choose native `librespot` when available, falling back to Connect on DRM errors.
    #[default]
    Auto,
    /// Native Rust `librespot` playback over WASAPI / rodio.
    LibrespotNative,
    /// Remote control of an active Spotify Connect device via Web API.
    SpotifyConnect,
}

impl AudioBackendKind {
    /// Returns a concise label for the player bar badge.
    #[must_use]
    pub const fn display_label(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::LibrespotNative => "Native WASAPI",
            Self::SpotifyConnect => "Connect",
        }
    }
}

/// Spotify Connect device form factor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum DeviceType {
    Computer,
    Smartphone,
    Speaker,
    Tv,
    Avr,
    Stb,
    AudioDongle,
    GameConsole,
    CastVideo,
    CastAudio,
    Automobile,
    #[default]
    Unknown,
}

/// Spotify Connect device metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub device_type: DeviceType,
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

/// Snapshot of current playback state emitted by the audio engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaybackState {
    pub is_playing: bool,
    pub current_track: Option<Track>,
    pub progress_ms: u64,
    pub duration_ms: u64,
    pub shuffle: bool,
    pub repeat: RepeatMode,
    pub volume_percent: u8,
    pub muted: bool,
    pub active_device: Option<DeviceInfo>,
    pub backend: AudioBackendKind,
    pub quality: AudioQuality,
    pub context_uri: Option<String>,
    /// UTC epoch milliseconds when `progress_ms` was sampled, for 120fps local clock interpolation.
    pub sampled_at_ms: i64,
}

impl Default for PlaybackState {
    fn default() -> Self {
        Self {
            is_playing: false,
            current_track: None,
            progress_ms: 0,
            duration_ms: 0,
            shuffle: false,
            repeat: RepeatMode::Off,
            volume_percent: 80,
            muted: false,
            active_device: None,
            backend: AudioBackendKind::Auto,
            quality: AudioQuality::High320,
            context_uri: None,
            sampled_at_ms: 0,
        }
    }
}

/// Authenticated Spotify user profile (`/me`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserProfile {
    pub id: String,
    #[serde(default)]
    pub display_name: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub country: Option<String>,
    #[serde(default)]
    pub product: Option<String>,
    #[serde(default)]
    pub images: Vec<ImageAsset>,
    pub uri: String,
}

impl UserProfile {
    /// Returns `true` if the user's Spotify account tier is Premium.
    #[must_use]
    pub fn is_premium(&self) -> bool {
        self.product
            .as_deref()
            .is_some_and(|p| p.eq_ignore_ascii_case("premium"))
    }

    /// Returns the best user-facing name for UI pills.
    #[must_use]
    pub fn display_label(&self) -> &str {
        self.display_name.as_deref().unwrap_or(self.id.as_str())
    }
}

/// Aggregated search payload (either instant local SQLite cache or live Web API).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SearchResults {
    pub query: String,
    #[serde(default)]
    pub tracks: Vec<Track>,
    #[serde(default)]
    pub albums: Vec<AlbumSummary>,
    #[serde(default)]
    pub artists: Vec<Artist>,
    #[serde(default)]
    pub playlists: Vec<Playlist>,
    /// `true` when produced from local SQLite cache before live Web API results arrive.
    #[serde(default)]
    pub is_local_cache: bool,
}

/// Persisted OAuth2 PKCE tokens.
///
/// Custom `Debug` implementation redacts `access_token` and `refresh_token`
/// so secrets never appear in logs or tracing output.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthTokens {
    pub access_token: String,
    #[serde(default)]
    pub refresh_token: Option<String>,
    pub token_type: String,
    pub expires_at: DateTime<Utc>,
    #[serde(default)]
    pub scope: Vec<String>,
}

impl fmt::Debug for AuthTokens {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AuthTokens")
            .field("access_token", &"[REDACTED]")
            .field(
                "refresh_token",
                &self.refresh_token.as_ref().map(|_| "[REDACTED]"),
            )
            .field("token_type", &self.token_type)
            .field("expires_at", &self.expires_at)
            .field("scope", &self.scope)
            .finish()
    }
}

impl AuthTokens {
    /// Returns `true` if the access token is expired or within `leeway_secs` of expiry.
    #[must_use]
    pub fn is_expired(&self, leeway_secs: i64) -> bool {
        Utc::now() + Duration::seconds(leeway_secs) >= self.expires_at
    }
}

/// PKCE authorization request details returned when starting an interactive login.
///
/// Custom `Debug` implementation redacts `code_verifier` so secrets never
/// appear in logs or tracing output.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PkceChallenge {
    pub code_verifier: String,
    pub code_challenge: String,
    pub state: String,
    pub authorize_url: String,
}

impl fmt::Debug for PkceChallenge {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PkceChallenge")
            .field("code_verifier", &"[REDACTED]")
            .field("code_challenge", &self.code_challenge)
            .field("state", &self.state)
            .field("authorize_url", &self.authorize_url)
            .finish()
    }
}

/// Cached artwork image bytes and optional off-UI-thread dominant RGB color.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CachedArtwork {
    pub url: String,
    pub bytes: Arc<[u8]>,
    pub dominant_rgb: Option<[u8; 3]>,
}

/// Built-in Sourcetify UI color theme presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum ThemeId {
    #[default]
    ObsidianEmerald,
    AmoledPitch,
    MidnightViolet,
    NordFrost,
    SunsetEmber,
    DaylightCrisp,
}

/// Metadata for an available Sourcetify GitHub Release update.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateInfo {
    pub version: String,
    pub tag_name: String,
    pub title: String,
    pub release_notes: String,
    pub asset_name: String,
    pub download_url: String,
    pub asset_size_bytes: u64,
    #[serde(default)]
    pub sha256: Option<String>,
    pub html_url: String,
}

/// Lifecycle state of the built-in GitHub auto-updater.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum UpdateStatus {
    #[default]
    Idle,
    Checking,
    UpToDate {
        checked_at_epoch_secs: u64,
    },
    Available(UpdateInfo),
    Downloading {
        info: UpdateInfo,
        progress_percent: u8,
    },
    ReadyToInstall {
        info: UpdateInfo,
        installer_path: String,
    },
    Error(String),
}

/// Persistent user preferences managed by `sourcetify-cache` and configured in Settings UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    /// User-supplied Spotify Developer App Client ID (BYOA; zero embedded secrets).
    pub client_id: Option<String>,
    /// OAuth loopback redirect URI (defaults to `http://127.0.0.1:8888/callback`).
    pub redirect_uri: String,
    /// Preferred audio backend (`Auto`, `LibrespotNative`, or `SpotifyConnect`).
    pub preferred_backend: AudioBackendKind,
    /// Preferred audio quality tier.
    pub audio_quality: AudioQuality,
    /// Optional OS audio output device name (e.g. WASAPI endpoint).
    pub output_device: Option<String>,
    /// Enable ReplayGain / loudness normalization when supported.
    pub volume_normalization: bool,
    /// Target 120Hz frame pacing / VSync on supported displays.
    pub target_120hz: bool,
    /// Prefer reduced motion / instant transitions instead of springs.
    pub reduced_motion: bool,
    /// Show optional FPS / frame-time / RAM debug HUD overlay.
    pub show_fps_hud: bool,
    /// Maximum disk artwork + SQLite cache size in megabytes.
    pub max_cache_mb: u64,
    /// Pinned playlist IDs shown at the top of the sidebar.
    pub pinned_playlist_ids: Vec<String>,
    /// Selected UI theme preset.
    #[serde(default)]
    pub theme: ThemeId,
    /// Automatically check GitHub Releases for updates on startup.
    #[serde(default = "default_true")]
    pub auto_check_updates: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            client_id: None,
            redirect_uri: String::from("http://127.0.0.1:8888/callback"),
            preferred_backend: AudioBackendKind::Auto,
            audio_quality: AudioQuality::High320,
            output_device: None,
            volume_normalization: true,
            target_120hz: true,
            reduced_motion: false,
            show_fps_hud: false,
            max_cache_mb: 512,
            pinned_playlist_ids: Vec::new(),
            theme: ThemeId::default(),
            auto_check_updates: true,
        }
    }
}
