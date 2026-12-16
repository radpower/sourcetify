use async_trait::async_trait;
use tokio::sync::broadcast;

use crate::error::Result;
use crate::events::CoreEvent;
use crate::models::{
    Album, AlbumSummary, AppSettings, Artist, AudioBackendKind, AudioQuality, AuthTokens,
    CachedArtwork, DeviceInfo, Paginated, PkceChallenge, PlaybackState, Playlist, RepeatMode,
    SearchResults, Track, UserProfile,
};

/// OAuth2 Authorization Code + PKCE (`S256`) provider with BYOA Client ID support.
///
/// Implementations must never embed a Spotify `client_secret` and must validate
/// CSRF `state` on loopback HTTP callbacks (`http://127.0.0.1:8888/callback`).
#[async_trait]
pub trait AuthProvider: Send + Sync {
    /// Returns the configured Spotify Developer Client ID, if any.
    fn client_id(&self) -> Option<String>;

    /// Updates and validates the BYOA Spotify Client ID.
    async fn set_client_id(&self, client_id: String) -> Result<()>;

    /// Generates a fresh PKCE `S256` challenge, CSRF `state`, and Spotify authorize URL.
    async fn begin_pkce_login(&self) -> Result<PkceChallenge>;

    /// Runs the loopback callback listener, validates CSRF `state`, and exchanges the auth code.
    async fn complete_pkce_login(&self, challenge: &PkceChallenge) -> Result<AuthTokens>;

    /// Returns a currently valid access token, transparently refreshing if expired.
    async fn get_valid_access_token(&self) -> Result<String>;

    /// Forces a refresh-token exchange against Spotify's `/api/token` endpoint.
    async fn refresh_access_token(&self) -> Result<AuthTokens>;

    /// Returns persisted tokens if present (may be expired).
    async fn current_tokens(&self) -> Result<Option<AuthTokens>>;

    /// Clears persisted tokens and signs out the local session.
    async fn logout(&self) -> Result<()>;
}

/// Asynchronous Spotify Web API client contract.
#[async_trait]
pub trait SpotifyApi: Send + Sync {
    /// Fetches the current authenticated user's profile (`GET /v1/me`).
    async fn me(&self) -> Result<UserProfile>;

    /// Lists playlists owned or followed by the user (`GET /v1/me/playlists`).
    async fn my_playlists(&self, limit: u32, offset: u32) -> Result<Paginated<Playlist>>;

    /// Fetches paginated tracks inside a playlist (`GET /v1/playlists/{id}/tracks`).
    async fn playlist_tracks(
        &self,
        playlist_id: &str,
        limit: u32,
        offset: u32,
    ) -> Result<Paginated<Track>>;

    /// Fetches paginated liked tracks (`GET /v1/me/tracks`).
    async fn saved_tracks(&self, limit: u32, offset: u32) -> Result<Paginated<Track>>;

    /// Saves one or more track IDs to the user's library (`PUT /v1/me/tracks`).
    async fn save_tracks(&self, track_ids: &[String]) -> Result<()>;

    /// Removes one or more track IDs from the user's library (`DELETE /v1/me/tracks`).
    async fn remove_saved_tracks(&self, track_ids: &[String]) -> Result<()>;

    /// Checks whether track IDs are saved in the user's library (`GET /v1/me/tracks/contains`).
    async fn check_saved_tracks(&self, track_ids: &[String]) -> Result<Vec<bool>>;

    /// Searches tracks, albums, artists, and playlists (`GET /v1/search`).
    async fn search(&self, query: &str, limit: u32, offset: u32) -> Result<SearchResults>;

    /// Fetches full album details and tracks (`GET /v1/albums/{id}`).
    async fn album(&self, album_id: &str) -> Result<Album>;

    /// Fetches artist details (`GET /v1/artists/{id}`).
    async fn artist(&self, artist_id: &str) -> Result<Artist>;

    /// Fetches an artist's top tracks (`GET /v1/artists/{id}/top-tracks`).
    async fn artist_top_tracks(&self, artist_id: &str, market: Option<&str>) -> Result<Vec<Track>>;

    /// Fetches an artist's albums (`GET /v1/artists/{id}/albums`).
    async fn artist_albums(
        &self,
        artist_id: &str,
        limit: u32,
        offset: u32,
    ) -> Result<Paginated<AlbumSummary>>;

    /// Fetches current Connect playback state (`GET /v1/me/player`).
    async fn playback_state(&self) -> Result<Option<PlaybackState>>;

    /// Lists available Spotify Connect devices (`GET /v1/me/player/devices`).
    async fn devices(&self) -> Result<Vec<DeviceInfo>>;

    /// Starts or resumes Connect playback (`PUT /v1/me/player/play`).
    async fn play(
        &self,
        device_id: Option<&str>,
        context_uri: Option<&str>,
        uris: Option<&[String]>,
        offset_position: Option<u32>,
        position_ms: Option<u64>,
    ) -> Result<()>;

    /// Pauses Connect playback (`PUT /v1/me/player/pause`).
    async fn pause(&self, device_id: Option<&str>) -> Result<()>;

    /// Skips to next track (`POST /v1/me/player/next`).
    async fn next_track(&self, device_id: Option<&str>) -> Result<()>;

    /// Skips to previous track (`POST /v1/me/player/previous`).
    async fn previous_track(&self, device_id: Option<&str>) -> Result<()>;

    /// Seeks playback position in milliseconds (`PUT /v1/me/player/seek`).
    async fn seek(&self, position_ms: u64, device_id: Option<&str>) -> Result<()>;

    /// Sets playback volume percentage `0..=100` (`PUT /v1/me/player/volume`).
    async fn set_volume(&self, volume_percent: u8, device_id: Option<&str>) -> Result<()>;

    /// Transfers playback to another Connect device (`PUT /v1/me/player`).
    async fn transfer_playback(&self, device_id: &str, play: bool) -> Result<()>;

    /// Toggles shuffle state (`PUT /v1/me/player/shuffle`).
    async fn set_shuffle(&self, state: bool, device_id: Option<&str>) -> Result<()>;

    /// Sets repeat mode (`PUT /v1/me/player/repeat`).
    async fn set_repeat(&self, mode: RepeatMode, device_id: Option<&str>) -> Result<()>;

    /// Appends a URI to the active playback queue (`POST /v1/me/player/queue`).
    async fn add_to_queue(&self, uri: &str, device_id: Option<&str>) -> Result<()>;
}

/// Non-blocking audio engine contract bridging native `librespot` and Spotify Connect.
#[async_trait]
pub trait AudioEngine: Send + Sync {
    /// Subscribes to engine-emitted [`CoreEvent`] updates for the UI subscription stream.
    fn subscribe_events(&self) -> broadcast::Receiver<CoreEvent>;

    /// Returns the currently active audio backend.
    fn active_backend(&self) -> AudioBackendKind;

    /// Returns a fast lock-free/short-lock snapshot of playback state.
    fn current_state(&self) -> PlaybackState;

    /// Computes locally-interpolated playback position (ms) for 120fps seekbar smoothness.
    fn interpolated_position_ms(&self) -> u64;

    /// Starts playing a single track, optionally within a playlist/album context URI.
    async fn play_track(&self, track: Track, context_uri: Option<String>) -> Result<()>;

    /// Starts playing a slice of tracks starting at `start_index`.
    async fn play_tracks(
        &self,
        tracks: Vec<Track>,
        start_index: usize,
        context_uri: Option<String>,
    ) -> Result<()>;

    /// Pauses playback.
    async fn pause(&self) -> Result<()>;

    /// Resumes paused playback.
    async fn resume(&self) -> Result<()>;

    /// Advances to the next track in queue/context.
    async fn next(&self) -> Result<()>;

    /// Returns to the previous track (or restarts the current track past threshold).
    async fn previous(&self) -> Result<()>;

    /// Seeks to `position_ms` in the active track.
    async fn seek(&self, position_ms: u64) -> Result<()>;

    /// Sets output volume (`0..=100`).
    async fn set_volume(&self, volume_percent: u8) -> Result<()>;

    /// Sets mute state while preserving the underlying volume level.
    async fn set_muted(&self, muted: bool) -> Result<()>;

    /// Enables or disables queue shuffling.
    async fn set_shuffle(&self, shuffle: bool) -> Result<()>;

    /// Sets repeat mode (`Off`, `Context`, `Track`).
    async fn set_repeat(&self, repeat: RepeatMode) -> Result<()>;

    /// Appends a track to the upcoming queue.
    async fn add_to_queue(&self, track: Track) -> Result<()>;

    /// Switches active audio backend (`Auto`, `LibrespotNative`, `SpotifyConnect`).
    async fn switch_backend(&self, backend: AudioBackendKind) -> Result<()>;

    /// Updates preferred audio quality tier.
    async fn set_quality(&self, quality: AudioQuality) -> Result<()>;

    /// Polls or reconciles state with remote Spotify Connect when active.
    async fn sync_remote_state(&self) -> Result<()>;

    /// Gracefully stops playback tasks and releases audio device handles.
    async fn shutdown(&self) -> Result<()>;
}

/// Persistent local-first SQLite metadata cache, artwork LRU/disk cache, and settings store.
#[async_trait]
pub trait CacheStore: Send + Sync {
    /// Upserts user playlists into local SQLite storage.
    async fn upsert_playlists(&self, playlists: &[Playlist]) -> Result<()>;

    /// Reads cached playlists from local SQLite storage.
    async fn get_playlists(&self) -> Result<Vec<Playlist>>;

    /// Upserts ordered playlist track rows into local SQLite storage.
    async fn upsert_playlist_tracks(&self, playlist_id: &str, tracks: &[Track]) -> Result<()>;

    /// Reads paginated cached tracks for a playlist.
    async fn get_playlist_tracks(
        &self,
        playlist_id: &str,
        limit: u32,
        offset: u32,
    ) -> Result<Paginated<Track>>;

    /// Upserts user liked tracks into local SQLite storage.
    async fn upsert_liked_tracks(&self, tracks: &[Track]) -> Result<()>;

    /// Reads paginated cached liked tracks.
    async fn get_liked_tracks(&self, limit: u32, offset: u32) -> Result<Paginated<Track>>;

    /// Upserts an album and its tracks into local SQLite storage.
    async fn upsert_album(&self, album: &Album) -> Result<()>;

    /// Reads a cached album by Spotify ID.
    async fn get_album(&self, album_id: &str) -> Result<Option<Album>>;

    /// Performs instant (<1ms) local-first search across cached tracks, albums, and playlists.
    async fn search_local(&self, query: &str, limit: u32) -> Result<SearchResults>;

    /// Looks up cached artwork bytes and dominant RGB color from in-memory LRU or disk.
    async fn get_artwork(&self, url: &str) -> Result<Option<CachedArtwork>>;

    /// Stores artwork bytes and computes/caches dominant RGB color off the UI thread.
    async fn put_artwork(
        &self,
        url: &str,
        bytes: Vec<u8>,
        dominant_rgb: Option<[u8; 3]>,
    ) -> Result<CachedArtwork>;

    /// Loads persisted [`AppSettings`], returning defaults if no file exists yet.
    async fn load_settings(&self) -> Result<AppSettings>;

    /// Persists [`AppSettings`] atomically to disk.
    async fn save_settings(&self, settings: &AppSettings) -> Result<()>;

    /// Clears cached metadata and disk/memory artwork (preserving user settings & auth).
    async fn clear_cache(&self) -> Result<()>;

    /// Returns total disk cache footprint in bytes.
    async fn cache_size_bytes(&self) -> Result<u64>;
}
