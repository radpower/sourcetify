use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::sync::Arc;
use std::time::{Duration, Instant};

use iced::widget::Id;
use iced::widget::image::Handle;
use sourcetify_core::{
    Album, AlbumSummary, AppSettings, Artist, AudioBackendKind, AudioQuality, CoreEvent,
    DeviceInfo, NotificationLevel, PlaybackState, Playlist, SearchResults, ThemeId, Track,
    UpdateInfo, UpdateStatus, UserProfile,
};

use crate::animations::UiAnimations;
use crate::icons::IconId;

/// Maximum cached artwork handles retained on the UI thread for instant 120fps scrolling.
pub const MAX_UI_ARTWORK_CACHE: usize = 128;

/// Maximum concurrent visible toast notifications.
pub const MAX_VISIBLE_TOASTS: usize = 3;

/// Stable widget ID for the Search view input (`Ctrl+L` / `/`).
#[must_use]
pub fn search_input_id() -> Id {
    Id::new("sourcetify-search-input")
}

/// Stable widget ID for the in-playlist / Liked Songs table filter input (`Ctrl+F`).
#[must_use]
pub fn table_filter_input_id() -> Id {
    Id::new("sourcetify-table-filter-input")
}

/// Stable widget ID for the Command Palette input (`Ctrl+K`).
#[must_use]
pub fn command_palette_input_id() -> Id {
    Id::new("sourcetify-command-palette-input")
}

/// Stable widget ID for the main content scrollable container (`GoBack` / `GoForward` restore).
#[must_use]
pub fn main_scrollable_id() -> Id {
    Id::new("sourcetify-main-scrollable")
}

/// Stable widget ID for the virtualized sidebar playlist scrollable container.
#[must_use]
pub fn sidebar_scrollable_id() -> Id {
    Id::new("sourcetify-sidebar-scrollable")
}

/// Action identifier executed by [`PALETTE_COMMANDS`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaletteAction {
    GoHome,
    GoSearch,
    GoLikedSongs,
    TogglePlayPause,
    NextTrack,
    PreviousTrack,
    ToggleQueueDrawer,
    OpenSettings,
    OpenShortcuts,
    ToggleFpsHud,
    LoadDemoLibrary,
    CheckForUpdates,
    SetTheme(ThemeId),
    RefreshDevices,
    SwitchBackendAuto,
    SwitchBackendNative,
    SwitchBackendConnect,
    ClearCache,
}

/// Built-in Command Palette action metadata shared by `modals.rs` and `lib.rs`.
#[derive(Debug, Clone, Copy)]
pub struct PaletteCommand {
    pub label: &'static str,
    pub subtitle: &'static str,
    pub shortcut: &'static str,
    pub icon: IconId,
    pub search_key: &'static str,
    pub action: PaletteAction,
}

/// Canonical built-in Command Palette command list.
pub const PALETTE_COMMANDS: [PaletteCommand; 23] = [
    PaletteCommand {
        label: "Go to Home",
        subtitle: "Navigate to Home feed",
        shortcut: "Alt+H",
        icon: IconId::Home,
        search_key: "go to home",
        action: PaletteAction::GoHome,
    },
    PaletteCommand {
        label: "Go to Search",
        subtitle: "Focus full Search view",
        shortcut: "Ctrl+L",
        icon: IconId::Search,
        search_key: "go to search",
        action: PaletteAction::GoSearch,
    },
    PaletteCommand {
        label: "Go to Liked Songs",
        subtitle: "Open saved tracks",
        shortcut: "",
        icon: IconId::HeartFilled,
        search_key: "go to liked songs",
        action: PaletteAction::GoLikedSongs,
    },
    PaletteCommand {
        label: "Toggle Play / Pause",
        subtitle: "Control active playback",
        shortcut: "Space",
        icon: IconId::Play,
        search_key: "toggle play / pause",
        action: PaletteAction::TogglePlayPause,
    },
    PaletteCommand {
        label: "Next Track",
        subtitle: "Skip to next track",
        shortcut: "Ctrl+Right",
        icon: IconId::SkipForward,
        search_key: "next track",
        action: PaletteAction::NextTrack,
    },
    PaletteCommand {
        label: "Previous Track",
        subtitle: "Return to previous track",
        shortcut: "Ctrl+Left",
        icon: IconId::SkipBack,
        search_key: "previous track",
        action: PaletteAction::PreviousTrack,
    },
    PaletteCommand {
        label: "Toggle Queue Drawer",
        subtitle: "Show or hide Right Drawer on Queue",
        shortcut: "Ctrl+Shift+Q",
        icon: IconId::QueueList,
        search_key: "toggle queue drawer",
        action: PaletteAction::ToggleQueueDrawer,
    },
    PaletteCommand {
        label: "Open Settings",
        subtitle: "Audio engine, themes, updates & cache",
        shortcut: "Ctrl+,",
        icon: IconId::Settings,
        search_key: "open settings themes updates",
        action: PaletteAction::OpenSettings,
    },
    PaletteCommand {
        label: "Keyboard Shortcuts",
        subtitle: "View all global hotkeys",
        shortcut: "Ctrl+/",
        icon: IconId::Command,
        search_key: "keyboard shortcuts",
        action: PaletteAction::OpenShortcuts,
    },
    PaletteCommand {
        label: "Toggle FPS / Frame-Time HUD",
        subtitle: "Show or hide top-bar telemetry",
        shortcut: "Ctrl+Shift+D",
        icon: IconId::Waveform,
        search_key: "toggle fps / frame-time hud ram debug",
        action: PaletteAction::ToggleFpsHud,
    },
    PaletteCommand {
        label: "Load 10,000-Track Stress Demo",
        subtitle: "Benchmark offline 120fps virtualized list & SQLite search",
        shortcut: "",
        icon: IconId::Library,
        search_key: "load 10,000-track stress demo 10k offline",
        action: PaletteAction::LoadDemoLibrary,
    },
    PaletteCommand {
        label: "Check for Updates",
        subtitle: "Check GitHub Releases for a newer Sourcetify version",
        shortcut: "",
        icon: IconId::Download,
        search_key: "check for updates release github",
        action: PaletteAction::CheckForUpdates,
    },
    PaletteCommand {
        label: "Theme: Obsidian Emerald",
        subtitle: "Switch to default dark obsidian & mint theme",
        shortcut: "",
        icon: IconId::Waveform,
        search_key: "theme obsidian emerald dark default",
        action: PaletteAction::SetTheme(ThemeId::ObsidianEmerald),
    },
    PaletteCommand {
        label: "Theme: AMOLED Pitch",
        subtitle: "Switch to true black OLED theme",
        shortcut: "",
        icon: IconId::Waveform,
        search_key: "theme amoled pitch black oled",
        action: PaletteAction::SetTheme(ThemeId::AmoledPitch),
    },
    PaletteCommand {
        label: "Theme: Midnight Violet",
        subtitle: "Switch to deep indigo-violet theme",
        shortcut: "",
        icon: IconId::Waveform,
        search_key: "theme midnight violet purple",
        action: PaletteAction::SetTheme(ThemeId::MidnightViolet),
    },
    PaletteCommand {
        label: "Theme: Nord Frost",
        subtitle: "Switch to arctic slate & cyan theme",
        shortcut: "",
        icon: IconId::Waveform,
        search_key: "theme nord frost blue cyan",
        action: PaletteAction::SetTheme(ThemeId::NordFrost),
    },
    PaletteCommand {
        label: "Theme: Sunset Ember",
        subtitle: "Switch to warm charcoal & amber theme",
        shortcut: "",
        icon: IconId::Waveform,
        search_key: "theme sunset ember warm amber",
        action: PaletteAction::SetTheme(ThemeId::SunsetEmber),
    },
    PaletteCommand {
        label: "Theme: Daylight Crisp",
        subtitle: "Switch to clean high-contrast light theme",
        shortcut: "",
        icon: IconId::Waveform,
        search_key: "theme daylight crisp light mode",
        action: PaletteAction::SetTheme(ThemeId::DaylightCrisp),
    },
    PaletteCommand {
        label: "Refresh Spotify Connect Devices",
        subtitle: "Scan for active Connect targets",
        shortcut: "",
        icon: IconId::SpeakerConnect,
        search_key: "refresh spotify connect devices",
        action: PaletteAction::RefreshDevices,
    },
    PaletteCommand {
        label: "Switch Backend: Auto",
        subtitle: "Native WASAPI with Connect DRM fallback",
        shortcut: "",
        icon: IconId::Waveform,
        search_key: "switch backend: auto",
        action: PaletteAction::SwitchBackendAuto,
    },
    PaletteCommand {
        label: "Switch Backend: Native WASAPI",
        subtitle: "Direct local Rust librespot audio",
        shortcut: "",
        icon: IconId::Waveform,
        search_key: "switch backend: native wasapi",
        action: PaletteAction::SwitchBackendNative,
    },
    PaletteCommand {
        label: "Switch Backend: Spotify Connect",
        subtitle: "Control remote or lossless Connect devices",
        shortcut: "",
        icon: IconId::SpeakerConnect,
        search_key: "switch backend: spotify connect",
        action: PaletteAction::SwitchBackendConnect,
    },
    PaletteCommand {
        label: "Clear Artwork & Metadata Cache",
        subtitle: "Reset disk cache (keeps login & settings)",
        shortcut: "",
        icon: IconId::Trash,
        search_key: "clear artwork & metadata cache",
        action: PaletteAction::ClearCache,
    },
];

/// Active navigation destination in the main viewport.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum Route {
    #[default]
    Home,
    Search,
    LikedSongs,
    Playlist(String),
    Album(String),
    Artist(String),
}

/// Active tab inside the collapsible right drawer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum RightDrawerTab {
    #[default]
    Queue,
    NowPlaying,
    Lyrics,
}

/// Mutually exclusive modal/overlay dialogs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ActiveModal {
    #[default]
    None,
    Onboarding,
    Settings,
    DevicePicker,
    CommandPalette,
    Shortcuts,
}

/// Settings modal tabs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SettingsTab {
    #[default]
    AudioEngine,
    DisplayPerf,
    Cache,
    Account,
}

/// Sidebar library filter pills.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LibraryFilter {
    #[default]
    All,
    Playlists,
    Pinned,
}

/// Search category filter pills.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SearchCategory {
    #[default]
    All,
    Tracks,
    Artists,
    Albums,
    Playlists,
}

/// Artist discography filter pills.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DiscographyFilter {
    #[default]
    All,
    Albums,
    SinglesAndEps,
}

/// Sortable columns in the virtualized track table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TrackSortColumn {
    #[default]
    DefaultOrder,
    Title,
    Album,
    DateAdded,
    Duration,
}

/// Sort direction for the virtualized track table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SortDirection {
    #[default]
    Asc,
    Desc,
}

/// Steps inside the BYOA Spotify setup wizard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum OnboardingStep {
    #[default]
    CreateApp,
    RedirectAndClientId,
    SignIn,
}

/// Interactive OAuth2 PKCE authentication state surfaced in Onboarding & Account views.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum AuthUiStage {
    #[default]
    SignedOut,
    LaunchingBrowser,
    WaitingForCallback {
        authorize_url: String,
        started_at: Instant,
        elapsed_secs: u64,
        elapsed_label: String,
    },
    ExchangingToken,
    SignedIn,
    Failed(String),
}

/// Pre-formatted immutable track row data for zero-allocation 120fps virtualized lists.
#[derive(Debug, Clone)]
pub struct CachedTrackRow {
    pub track: Track,
    pub index_label: String,
    pub artists_label: String,
    pub album_label: String,
    pub added_at_label: String,
    pub duration_label: String,
    pub search_haystack: String,
}

impl CachedTrackRow {
    /// Builds a pre-formatted [`CachedTrackRow`] once off the hot render path.
    #[must_use]
    pub fn from_track(zero_based_index: usize, track: Track) -> Self {
        let index_label = (zero_based_index + 1).to_string();
        let artists_label = track.artists_display();
        let album_label = track
            .album
            .as_ref()
            .map(|a| a.name.clone())
            .unwrap_or_default();
        let added_at_label = track
            .added_at
            .map(|dt| dt.format("%Y-%m-%d").to_string())
            .unwrap_or_else(|| String::from("—"));
        let duration_label = format_duration_mm_ss(track.duration_ms);
        let search_haystack = format!(
            "{}\0{}\0{}",
            track.name.to_ascii_lowercase(),
            artists_label.to_ascii_lowercase(),
            album_label.to_ascii_lowercase()
        );

        Self {
            track,
            index_label,
            artists_label,
            album_label,
            added_at_label,
            duration_label,
            search_haystack,
        }
    }
}

/// Decoded GPU-ready image handle + off-thread dominant RGB color.
#[derive(Debug, Clone)]
pub struct ArtworkEntry {
    pub handle: Handle,
    pub dominant_rgb: Option<[u8; 3]>,
    pub loaded_at: Instant,
    pub skip_fade: bool,
}

/// Bounded UI artwork handle cache preventing redundant `UiCommand::RequestArtwork` calls.
#[derive(Debug, Default)]
pub struct ArtworkCache {
    entries: HashMap<String, ArtworkEntry>,
    order: VecDeque<String>,
    pending: HashSet<String>,
}

impl ArtworkCache {
    /// Returns a cached [`ArtworkEntry`] if already decoded.
    #[must_use]
    pub fn get(&self, url: &str) -> Option<&ArtworkEntry> {
        self.entries.get(url)
    }

    /// Marks `url` as pending fetch if not already cached or in-flight.
    /// Returns `true` when the caller should dispatch `UiCommand::RequestArtwork`.
    pub fn mark_pending_if_needed(&mut self, url: &str) -> bool {
        if url.is_empty() || self.entries.contains_key(url) || self.pending.contains(url) {
            return false;
        }
        self.pending.insert(url.to_owned());
        true
    }

    /// Inserts a newly decoded artwork buffer into the bounded cache.
    pub fn insert(
        &mut self,
        url: String,
        bytes: Arc<[u8]>,
        dominant_rgb: Option<[u8; 3]>,
        skip_fade: bool,
    ) {
        self.pending.remove(&url);
        if !self.entries.contains_key(&url) {
            while self.order.len() >= MAX_UI_ARTWORK_CACHE {
                if let Some(oldest) = self.order.pop_front() {
                    self.entries.remove(&oldest);
                }
            }
            self.order.push_back(url.clone());
        }
        self.entries.insert(
            url,
            ArtworkEntry {
                handle: Handle::from_bytes(bytes.as_ref().to_vec()),
                dominant_rgb,
                loaded_at: Instant::now(),
                skip_fade,
            },
        );
    }

    /// Clears all cached artwork handles (e.g. on user `ClearCache`).
    pub fn clear(&mut self) {
        self.entries.clear();
        self.order.clear();
        self.pending.clear();
    }

    /// Returns `true` if any entry is still animating its 180ms fade-in.
    #[must_use]
    pub fn has_active_fades(&self, now: Instant, reduced_motion: bool) -> bool {
        if reduced_motion {
            return false;
        }
        let fade_window = Duration::from_millis(180);
        self.entries
            .values()
            .any(|e| !e.skip_fade && now.saturating_duration_since(e.loaded_at) < fade_window)
    }
}

/// Change-gated frame rate & frame-time tracker for the optional debug HUD.
#[derive(Debug)]
pub struct FpsTracker {
    last_frame: Option<Instant>,
    last_hud_update: Instant,
    frame_times_ms: VecDeque<f32>,
    pub current_fps: f32,
    pub avg_frame_ms: f32,
    pub ram_mb: u64,
    pub hud_label: String,
}

impl Default for FpsTracker {
    fn default() -> Self {
        let now = Instant::now();
        Self {
            last_frame: None,
            last_hud_update: now,
            frame_times_ms: VecDeque::with_capacity(32),
            current_fps: 0.0,
            avg_frame_ms: 0.0,
            ram_mb: 0,
            hud_label: String::from("0.0 FPS · 0.0 ms"),
        }
    }
}

impl FpsTracker {
    /// Records a frame tick and refreshes `hud_label` at most every 250ms.
    pub fn record_frame(&mut self, now: Instant) {
        if let Some(prev) = self.last_frame {
            let dt_ms = now.saturating_duration_since(prev).as_secs_f32() * 1000.0;
            if dt_ms > 0.0 && dt_ms < 1000.0 {
                if self.frame_times_ms.len() >= 30 {
                    self.frame_times_ms.pop_front();
                }
                self.frame_times_ms.push_back(dt_ms);
            }
        }
        self.last_frame = Some(now);

        if now.saturating_duration_since(self.last_hud_update) >= Duration::from_millis(250)
            && !self.frame_times_ms.is_empty()
        {
            let sum: f32 = self.frame_times_ms.iter().sum();
            let avg = sum / self.frame_times_ms.len() as f32;
            self.avg_frame_ms = avg;
            self.current_fps = if avg > 0.0 { 1000.0 / avg } else { 0.0 };
            self.last_hud_update = now;
            if self.ram_mb > 0 {
                self.hud_label = format!(
                    "{:.1} FPS · {:.1} ms · {} MB",
                    self.current_fps, self.avg_frame_ms, self.ram_mb
                );
            } else {
                self.hud_label =
                    format!("{:.1} FPS · {:.1} ms", self.current_fps, self.avg_frame_ms);
            }
        }
    }
}

/// Interactive action button attached to a toast notification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToastAction {
    OpenDevicePicker,
    OpenAudioSettings,
    OpenLogin,
    OpenOnboarding,
    RefreshDevices,
}

/// Non-blocking toast notification item rendered on Layer 5b.
#[derive(Debug, Clone)]
pub struct ToastItem {
    pub id: u64,
    pub level: NotificationLevel,
    pub title: String,
    pub message: String,
    pub created_at: Instant,
    pub expires_at: Instant,
    pub hovered: bool,
    pub action: Option<ToastAction>,
}

/// Context menu target entity.
#[derive(Debug, Clone)]
pub enum ContextMenuTarget {
    Track(Track),
    Playlist(Playlist),
    Album(AlbumSummary),
}

/// Floating context menu coordinates and target.
#[derive(Debug, Clone)]
pub struct ContextMenuState {
    pub x: f32,
    pub y: f32,
    pub target: ContextMenuTarget,
}

/// Monotonic 120fps seekbar clock interpolation & pre-formatted timestamp cache.
#[derive(Debug)]
pub struct SeekClockState {
    pub track_id: Option<String>,
    pub is_playing: bool,
    pub duration_ms: u64,
    pub anchor_progress_ms: u64,
    pub anchor_instant: Instant,
    pub seek_guard_until: Option<Instant>,
    pub is_scrubbing: bool,
    pub scrub_preview_ms: u64,
    pub hover_ms: Option<u64>,
    pub elapsed_label: String,
    pub duration_label: String,
    pub hover_label: String,
    last_elapsed_sec: u64,
    last_duration_sec: u64,
    last_hover_sec: u64,
}

impl Default for SeekClockState {
    fn default() -> Self {
        Self {
            track_id: None,
            is_playing: false,
            duration_ms: 0,
            anchor_progress_ms: 0,
            anchor_instant: Instant::now(),
            seek_guard_until: None,
            is_scrubbing: false,
            scrub_preview_ms: 0,
            hover_ms: None,
            elapsed_label: String::from("00:00"),
            duration_label: String::from("00:00"),
            hover_label: String::from("00:00"),
            last_elapsed_sec: 0,
            last_duration_sec: 0,
            last_hover_sec: 0,
        }
    }
}

impl SeekClockState {
    /// Returns the locally interpolated playhead position in milliseconds.
    #[must_use]
    pub fn display_position_ms(&self) -> u64 {
        if self.is_scrubbing {
            return self.scrub_preview_ms.min(self.duration_ms);
        }
        if !self.is_playing {
            return self.anchor_progress_ms.min(self.duration_ms);
        }
        let elapsed = self.anchor_instant.elapsed().as_millis() as u64;
        self.anchor_progress_ms
            .saturating_add(elapsed)
            .min(self.duration_ms)
    }

    /// Synchronizes monotonic clock state from a backend [`PlaybackState`] snapshot.
    pub fn sync_from_playback(&mut self, state: &PlaybackState) {
        let now = Instant::now();
        let incoming_track_id = state.current_track.as_ref().map(|t| t.id.clone());
        let same_track = self.track_id == incoming_track_id;

        if same_track
            && let Some(guard_until) = self.seek_guard_until
            && now < guard_until
        {
            let diff = (state.progress_ms as i64 - self.anchor_progress_ms as i64).abs();
            if diff > 500 {
                // Ignore stale pre-seek snapshot inside the 400ms anti-snapback guard.
                return;
            }
            self.seek_guard_until = None;
        }

        let transit_ms = if state.is_playing && state.sampled_at_ms > 0 {
            let now_ms = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_millis() as i64);
            (now_ms - state.sampled_at_ms).max(0) as u64
        } else {
            0
        };
        let adjusted_ms = state
            .progress_ms
            .saturating_add(transit_ms)
            .min(state.duration_ms);

        let should_snap = !same_track
            || self.is_playing != state.is_playing
            || self.duration_ms != state.duration_ms
            || (!self.is_scrubbing
                && (adjusted_ms as i64 - self.display_position_ms() as i64).abs() >= 250);

        self.track_id = incoming_track_id;
        self.is_playing = state.is_playing;
        self.duration_ms = state.duration_ms;

        if should_snap {
            self.anchor_progress_ms = adjusted_ms;
            self.anchor_instant = now;
        }
        self.refresh_labels();
    }

    /// Updates pre-formatted timestamp strings ONLY when integer seconds change.
    pub fn refresh_labels(&mut self) {
        let pos_ms = self.display_position_ms();
        let elapsed_sec = pos_ms / 1000;
        if elapsed_sec != self.last_elapsed_sec {
            self.last_elapsed_sec = elapsed_sec;
            self.elapsed_label = format_duration_mm_ss(pos_ms);
        }

        let dur_sec = self.duration_ms / 1000;
        if dur_sec != self.last_duration_sec {
            self.last_duration_sec = dur_sec;
            self.duration_label = format_duration_mm_ss(self.duration_ms);
        }

        if let Some(hover) = self.hover_ms {
            let hover_sec = hover / 1000;
            if hover_sec != self.last_hover_sec {
                self.last_hover_sec = hover_sec;
                self.hover_label = format_duration_mm_ss(hover);
            }
        }
    }
}

/// Formats milliseconds as `MM:SS` (or `H:MM:SS` when >= 1 hour).
#[must_use]
pub fn format_duration_mm_ss(ms: u64) -> String {
    let total_secs = ms / 1000;
    let hours = total_secs / 3600;
    let mins = (total_secs % 3600) / 60;
    let secs = total_secs % 60;
    if hours > 0 {
        format!("{hours}:{mins:02}:{secs:02}")
    } else {
        format!("{mins:02}:{secs:02}")
    }
}

/// Validates a 32-character hexadecimal Spotify Client ID.
#[must_use]
pub fn is_valid_client_id(raw: &str) -> bool {
    let trimmed = raw.trim();
    trimmed.len() == 32 && trimmed.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Canonical root UI state owned by [`crate::SourcetifyShell`].
#[derive(Debug)]
pub struct UiState {
    // --- Window & Shell Layout ---
    pub window_width: f32,
    pub window_height: f32,
    pub is_maximized: bool,
    pub sidebar_collapsed: bool,
    pub sidebar_filter: LibraryFilter,
    pub sidebar_query: String,
    pub sidebar_scroll_y: f32,
    pub right_drawer_open: bool,
    pub right_drawer_tab: RightDrawerTab,
    pub main_scroll_y: f32,

    // --- Navigation ---
    pub route: Route,
    pub back_stack: Vec<(Route, f32)>,
    pub forward_stack: Vec<(Route, f32)>,
    pub scroll_positions: HashMap<Route, f32>,

    // --- Auth, BYOA & Settings ---
    pub settings: AppSettings,
    pub authenticated: bool,
    pub profile: Option<UserProfile>,
    pub auth_stage: AuthUiStage,
    pub onboarding_step: OnboardingStep,
    pub client_id_draft: String,
    pub client_id_valid: bool,
    pub copied_redirect_until: Option<Instant>,
    pub copied_auth_url_until: Option<Instant>,
    pub cache_size_bytes: u64,
    pub clearing_cache: bool,

    // --- Playback & Player Bar ---
    pub playback: PlaybackState,
    pub seek: SeekClockState,
    pub queue: Vec<Track>,
    pub devices: Vec<DeviceInfo>,
    pub devices_loading: bool,
    pub current_track_saved: bool,
    pub heart_anim_start: Option<Instant>,
    pub artwork_preview_open: bool,
    pub backend_fallback_reason: Option<String>,
    pub local_volume_percent: u8,
    pub is_dragging_volume: bool,
    pub last_volume_dispatch: Instant,
    pub volume_hud_until: Option<Instant>,
    pub volume_label: String,

    // --- Library, Collection, Search & Artist Data ---
    pub playlists: Vec<Playlist>,
    pub active_playlist: Option<Playlist>,
    pub active_playlist_rows: Vec<CachedTrackRow>,
    pub active_playlist_total: u32,
    pub liked_rows: Vec<CachedTrackRow>,
    pub liked_total: u32,
    pub active_album: Option<Album>,
    pub active_album_rows: Vec<CachedTrackRow>,
    pub active_artist: Option<Artist>,
    pub active_artist_top_rows: Vec<CachedTrackRow>,
    pub active_artist_albums: Vec<AlbumSummary>,
    pub artist_discography_filter: DiscographyFilter,
    pub artist_show_all_popular: bool,
    pub table_filter_query: String,
    pub filtered_row_indices: Vec<usize>,
    pub selected_row_indices: BTreeSet<usize>,
    pub selection_anchor: Option<usize>,
    pub hovered_row: Option<usize>,
    pub last_row_click: Option<(usize, Instant)>,
    pub sort_column: TrackSortColumn,
    pub sort_direction: SortDirection,
    pub search_query: String,
    pub search_category: SearchCategory,
    pub search_results: Option<SearchResults>,
    pub search_track_rows: Vec<CachedTrackRow>,
    pub recent_searches: Vec<String>,
    pub saved_track_ids: HashSet<String>,

    // --- Artwork Handle LRU ---
    pub artwork: ArtworkCache,

    // --- Overlays, Modals, Command Palette, Toasts & Telemetry ---
    pub active_modal: ActiveModal,
    pub settings_tab: SettingsTab,
    pub command_palette_query: String,
    pub command_palette_selected: usize,
    pub context_menu: Option<ContextMenuState>,
    pub toasts: Vec<ToastItem>,
    pub pending_toast_timers: Vec<(u64, Duration)>,
    pub next_toast_id: u64,
    pub fps: FpsTracker,
    pub anim: UiAnimations,
    pub update_status: UpdateStatus,
    pub anim_phase: f32,
    pub last_anim_tick: Instant,
}

impl Default for UiState {
    fn default() -> Self {
        let now = Instant::now();
        Self {
            window_width: 1280.0,
            window_height: 800.0,
            is_maximized: false,
            sidebar_collapsed: false,
            sidebar_filter: LibraryFilter::All,
            sidebar_query: String::new(),
            sidebar_scroll_y: 0.0,
            right_drawer_open: false,
            right_drawer_tab: RightDrawerTab::Queue,
            main_scroll_y: 0.0,

            route: Route::Home,
            back_stack: Vec::new(),
            forward_stack: Vec::new(),
            scroll_positions: HashMap::new(),

            settings: AppSettings::default(),
            authenticated: false,
            profile: None,
            auth_stage: AuthUiStage::SignedOut,
            onboarding_step: OnboardingStep::CreateApp,
            client_id_draft: String::new(),
            client_id_valid: false,
            copied_redirect_until: None,
            copied_auth_url_until: None,
            cache_size_bytes: 0,
            clearing_cache: false,

            playback: PlaybackState::default(),
            seek: SeekClockState::default(),
            queue: Vec::new(),
            devices: Vec::new(),
            devices_loading: false,
            current_track_saved: false,
            heart_anim_start: None,
            artwork_preview_open: false,
            backend_fallback_reason: None,
            local_volume_percent: 80,
            is_dragging_volume: false,
            last_volume_dispatch: now,
            volume_hud_until: None,
            volume_label: String::from("80%"),

            playlists: Vec::new(),
            active_playlist: None,
            active_playlist_rows: Vec::new(),
            active_playlist_total: 0,
            liked_rows: Vec::new(),
            liked_total: 0,
            active_album: None,
            active_album_rows: Vec::new(),
            active_artist: None,
            active_artist_top_rows: Vec::new(),
            active_artist_albums: Vec::new(),
            artist_discography_filter: DiscographyFilter::All,
            artist_show_all_popular: false,
            table_filter_query: String::new(),
            filtered_row_indices: Vec::new(),
            selected_row_indices: BTreeSet::new(),
            selection_anchor: None,
            hovered_row: None,
            last_row_click: None,
            sort_column: TrackSortColumn::DefaultOrder,
            sort_direction: SortDirection::Asc,
            search_query: String::new(),
            search_category: SearchCategory::All,
            search_results: None,
            search_track_rows: Vec::new(),
            recent_searches: Vec::new(),
            saved_track_ids: HashSet::new(),

            artwork: ArtworkCache::default(),

            active_modal: ActiveModal::None,
            settings_tab: SettingsTab::AudioEngine,
            command_palette_query: String::new(),
            command_palette_selected: 0,
            context_menu: None,
            toasts: Vec::new(),
            pending_toast_timers: Vec::new(),
            next_toast_id: 1,
            fps: FpsTracker::default(),
            anim: UiAnimations::default(),
            update_status: UpdateStatus::default(),
            anim_phase: 0.0,
            last_anim_tick: now,
        }
    }
}

impl UiState {
    /// Returns the track rows slice corresponding to the active collection route.
    #[must_use]
    pub fn active_collection_rows(&self) -> &[CachedTrackRow] {
        match &self.route {
            Route::LikedSongs => &self.liked_rows,
            Route::Playlist(_) => &self.active_playlist_rows,
            Route::Album(_) => &self.active_album_rows,
            Route::Artist(_) => &self.active_artist_top_rows,
            Route::Search => &self.search_track_rows,
            Route::Home => &[],
        }
    }

    /// Rebuilds `filtered_row_indices` in `< 0.5 ms` without cloning [`Track`] structs.
    pub fn rebuild_filtered_indices(&mut self) {
        let query = self.table_filter_query.trim().to_ascii_lowercase();
        let rows = self.active_collection_rows();
        let mut indices: Vec<usize> = if query.is_empty() {
            (0..rows.len()).collect()
        } else {
            rows.iter()
                .enumerate()
                .filter(|(_, row)| row.search_haystack.contains(&query))
                .map(|(idx, _)| idx)
                .collect()
        };

        if self.sort_column != TrackSortColumn::DefaultOrder {
            let dir = self.sort_direction;
            indices.sort_by(|&a, &b| {
                let ra = &rows[a];
                let rb = &rows[b];
                let ord = match self.sort_column {
                    TrackSortColumn::DefaultOrder => a.cmp(&b),
                    TrackSortColumn::Title => ra
                        .track
                        .name
                        .to_ascii_lowercase()
                        .cmp(&rb.track.name.to_ascii_lowercase()),
                    TrackSortColumn::Album => ra
                        .album_label
                        .to_ascii_lowercase()
                        .cmp(&rb.album_label.to_ascii_lowercase()),
                    TrackSortColumn::DateAdded => ra.track.added_at.cmp(&rb.track.added_at),
                    TrackSortColumn::Duration => ra.track.duration_ms.cmp(&rb.track.duration_ms),
                };
                match dir {
                    SortDirection::Asc => ord,
                    SortDirection::Desc => ord.reverse(),
                }
            });
        }

        self.filtered_row_indices = indices;
    }

    /// Pushes a bounded toast notification (evicting the oldest if at `MAX_VISIBLE_TOASTS`).
    pub fn push_toast(
        &mut self,
        level: NotificationLevel,
        title: impl Into<String>,
        message: impl Into<String>,
        action: Option<ToastAction>,
    ) {
        let now = Instant::now();
        let ttl_secs = match level {
            NotificationLevel::Info => 4,
            NotificationLevel::Success => 3,
            NotificationLevel::Warning => 7,
            NotificationLevel::Error => 7,
        };
        let ttl = Duration::from_secs(ttl_secs);
        if self.toasts.len() >= MAX_VISIBLE_TOASTS {
            let evicted = self.toasts.remove(0);
            self.anim.remove_toast(evicted.id);
        }
        let id = self.next_toast_id;
        self.next_toast_id = self.next_toast_id.saturating_add(1);
        self.toasts.push(ToastItem {
            id,
            level,
            title: title.into(),
            message: message.into(),
            created_at: now,
            expires_at: now + ttl,
            hovered: false,
            action,
        });
        self.anim.register_toast(id);
        self.pending_toast_timers.push((id, ttl));
    }
}

/// Top-level message enum routed through [`crate::SourcetifyShell::update`].
#[derive(Debug, Clone)]
pub enum UiMessage {
    // --- Runtime & Window Lifecycle ---
    Noop,
    CoreEventReceived(CoreEvent),
    FrameTick(Instant),
    WindowResized(f32, f32),
    WindowMaximized(bool),
    WindowDrag,
    WindowMinimize,
    WindowToggleMaximize,
    WindowClose,

    // --- Navigation & Shell ---
    Navigate(Route),
    GoBack,
    GoForward,
    ToggleSidebar,
    SetLibraryFilter(LibraryFilter),
    SidebarQueryChanged(String),
    SidebarScrolled(f32),
    MainScrolled(f32),
    ToggleRightDrawer(RightDrawerTab),
    CloseRightDrawer,
    TogglePinPlaylist(String),

    // --- Auth & BYOA Onboarding ---
    ClientIdDraftChanged(String),
    SaveClientId,
    OnboardingSetStep(OnboardingStep),
    StartLogin,
    CancelLogin,
    Logout,
    OpenExternalUrl(String),
    CopyText {
        text: String,
        label: String,
    },

    // --- Playback & Player Bar ---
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
    TogglePlayPause,
    NextTrack,
    PreviousTrack,
    ToggleShuffle,
    CycleRepeat,
    SeekHover(Option<u64>),
    SeekScrubStart(u64),
    SeekScrubMove(u64),
    SeekScrubCommit(u64),
    SeekScrubCancel,
    SeekRelativeMs(i64),
    ToggleMute,
    VolumeDragStart(u8),
    VolumeDragMove(u8),
    VolumeDragEnd(u8),
    VolumeStep(i8),
    ToggleTrackSaved(String),
    AddToQueue(Track),
    RefreshDevices,
    TransferPlayback(String),
    SetAudioBackend(AudioBackendKind),
    SetAudioQuality(AudioQuality),
    ToggleArtworkPreview(bool),

    // --- Library, Virtual Tables & Search ---
    SearchQueryChanged(String),
    SetSearchCategory(SearchCategory),
    ClearRecentSearch(String),
    TableFilterChanged(String),
    ToggleTableSort(TrackSortColumn),
    RowHover(Option<usize>),
    RowClick {
        index: usize,
        shift: bool,
        ctrl: bool,
    },
    RowDoubleClick(usize),
    SetDiscographyFilter(DiscographyFilter),
    ToggleArtistShowAllPopular,
    RequestArtwork(String),
    LoadPlaylistPage {
        playlist_id: String,
        offset: u32,
    },
    LoadLikedPage {
        offset: u32,
    },
    FocusTableFilter,
    LoadDemoLibrary,

    // --- Settings, Overlays, Command Palette & Toasts ---
    OpenModal(ActiveModal),
    CloseModal,
    SetSettingsTab(SettingsTab),
    UpdateSettings(AppSettings),
    SetTheme(ThemeId),
    CheckForUpdates,
    DownloadUpdate(UpdateInfo),
    InstallUpdate(String),
    ClearCache,
    CommandPaletteQueryChanged(String),
    CommandPaletteMove(i32),
    CommandPaletteExecute(usize),
    OpenContextMenu(ContextMenuState),
    CloseContextMenu,
    DismissToast(u64),
    ToastHover(u64, bool),
    TriggerToastAction(ToastAction),
    EscapePressed,
}
