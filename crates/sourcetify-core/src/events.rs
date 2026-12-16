use std::sync::Arc;

use tokio::sync::{broadcast, mpsc};

use crate::error::{Result, SourcetifyError};
use crate::models::{
    Album, AlbumSummary, AppSettings, Artist, AudioBackendKind, AudioQuality, DeviceInfo,
    Paginated, PlaybackState, Playlist, RepeatMode, SearchResults, Track, UpdateInfo, UpdateStatus,
    UserProfile,
};

/// Bounded capacity for commands pushed from the 120fps UI thread to the async backend runtime.
pub const UI_COMMAND_CHANNEL_CAPACITY: usize = 256;

/// Bounded broadcast capacity for core events streamed from backend tasks to the UI subscription.
pub const CORE_EVENT_CHANNEL_CAPACITY: usize = 512;

/// Target frame duration budget in milliseconds for locked 120fps rendering (`1000 / 120`).
pub const FRAME_BUDGET_MS: f32 = 8.33;

/// Severity level for non-blocking toast notifications surfaced in the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotificationLevel {
    Info,
    Success,
    Warning,
    Error,
}

/// Non-blocking commands dispatched by the `iced` UI thread to the background Tokio runtime.
///
/// The UI thread MUST enqueue commands exclusively via [`try_send_command`] (`mpsc::Sender::try_send`)
/// and NEVER block or `.await` on network, disk, or audio operations inside `update()` or `view()`.
#[derive(Debug, Clone)]
pub enum UiCommand {
    // --- Authentication ---
    SetClientId(String),
    StartLogin,
    CancelLogin,
    Logout,

    // --- Playback & Audio ---
    PlayTrack {
        track: Track,
        context_uri: Option<String>,
    },
    PlayTracks {
        tracks: Vec<Track>,
        start_index: usize,
        context_uri: Option<String>,
    },
    PlayContext {
        context_uri: String,
        offset_index: Option<u32>,
    },
    Pause,
    Resume,
    TogglePlayPause,
    NextTrack,
    PreviousTrack,
    SeekMs(u64),
    SetVolume(u8),
    ToggleMute,
    SetShuffle(bool),
    SetRepeat(RepeatMode),
    AddToQueue(Track),
    RefreshDevices,
    TransferPlayback {
        device_id: String,
        force_play: bool,
    },
    SetAudioBackend(AudioBackendKind),
    SetAudioQuality(AudioQuality),

    // --- Library, Catalog & Instant Search ---
    LoadHome,
    LoadPlaylists,
    LoadPlaylistTracks {
        playlist_id: String,
        offset: u32,
        limit: u32,
    },
    LoadLikedTracks {
        offset: u32,
        limit: u32,
    },
    LoadAlbum(String),
    LoadArtist(String),
    Search {
        query: String,
        limit: u32,
    },
    SetTrackSaved {
        track_id: String,
        saved: bool,
    },

    // --- Artwork, Cache, Settings & Demo ---
    RequestArtwork {
        url: String,
    },
    LoadSettings,
    UpdateSettings(AppSettings),
    ClearCache,
    OpenExternalUrl(String),
    LoadDemoLibrary,

    // --- Auto-Updater ---
    CheckForUpdates,
    DownloadUpdate(UpdateInfo),
    InstallUpdate(String),

    // --- Lifecycle ---
    Shutdown,
}

/// Non-blocking events broadcast by background Tokio workers to the `iced` UI subscription.
///
/// All heavy work (HTTP JSON parsing, SQLite queries, image decoding, dominant-color extraction,
/// and audio decoding) completes off-thread before emitting a [`CoreEvent`].
#[derive(Debug, Clone)]
pub enum CoreEvent {
    // --- Authentication ---
    AuthStateChanged {
        authenticated: bool,
        profile: Option<UserProfile>,
    },
    LoginChallengeReady {
        authorize_url: String,
    },

    // --- Playback & Audio ---
    PlaybackStateChanged(PlaybackState),
    TrackChanged(Option<Track>),
    QueueUpdated(Vec<Track>),
    DevicesUpdated(Vec<DeviceInfo>),
    BackendFallback {
        from: AudioBackendKind,
        to: AudioBackendKind,
        reason: String,
    },

    // --- Library, Catalog & Instant Search ---
    PlaylistsLoaded(Vec<Playlist>),
    PlaylistTracksLoaded {
        playlist_id: String,
        page: Paginated<Track>,
    },
    LikedTracksLoaded(Paginated<Track>),
    AlbumLoaded(Album),
    ArtistLoaded {
        artist: Artist,
        top_tracks: Vec<Track>,
        albums: Vec<AlbumSummary>,
    },
    SearchResultsReady(SearchResults),
    TrackSavedStatus {
        track_id: String,
        saved: bool,
    },

    // --- Artwork, Cache & Settings ---
    ArtworkReady {
        url: String,
        bytes: Arc<[u8]>,
        dominant_rgb: Option<[u8; 3]>,
    },
    SettingsLoaded(AppSettings),
    CacheCleared,

    // --- Auto-Updater ---
    UpdateStatusChanged(UpdateStatus),

    // --- Diagnostics & Toasts ---
    Notification {
        level: NotificationLevel,
        title: String,
        message: String,
    },
    Error(SourcetifyError),
}

/// Creates the bounded non-blocking command/event channel pair connecting UI and backend runtime.
#[must_use]
pub fn create_core_channels() -> (
    mpsc::Sender<UiCommand>,
    mpsc::Receiver<UiCommand>,
    broadcast::Sender<CoreEvent>,
) {
    let (cmd_tx, cmd_rx) = mpsc::channel(UI_COMMAND_CHANNEL_CAPACITY);
    let (evt_tx, _) = broadcast::channel(CORE_EVENT_CHANNEL_CAPACITY);
    (cmd_tx, cmd_rx, evt_tx)
}

/// Attempts to enqueue a [`UiCommand`] without ever blocking the calling (UI) thread.
pub fn try_send_command(tx: &mpsc::Sender<UiCommand>, cmd: UiCommand) -> Result<()> {
    tx.try_send(cmd)
        .map_err(|err| SourcetifyError::Channel(err.to_string()))
}
