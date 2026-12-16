//! Sourcetify GPU-accelerated UI layer (`iced 0.14` + `wgpu`).
//!
//! Strictly enforces the 120fps (`<= 8.33 ms`) non-blocking UI contract:
//! - Zero network, SQLite, disk, or image-decoding work on the UI thread.
//! - Commands are dispatched via [`sourcetify_core::try_send_command`].
//! - `window::frames()` ticks are requested on-demand only when
//!   [`SourcetifyShell::needs_frame_ticks`] returns `true`.

pub mod animations;
pub mod icons;
pub mod layout;
pub mod modals;
pub mod player_bar;
pub mod state;
pub mod themes;
pub mod tokens;
pub mod views;

use std::time::{Duration, Instant};

use iced::{Element, Task, Theme};
use sourcetify_core::{
    AudioBackendKind, CoreEvent, NotificationLevel, SourcetifyError, UiCommand, UpdateStatus,
    try_send_command,
};
use tokio::sync::mpsc;
use tracing::warn;

use state::{
    ActiveModal, AuthUiStage, CachedTrackRow, OnboardingStep, PALETTE_COMMANDS, PaletteAction,
    RightDrawerTab, Route, SettingsTab, SortDirection, ToastAction, TrackSortColumn, UiMessage,
    UiState, format_duration_mm_ss, is_valid_client_id,
};

/// Root `iced 0.14` UI state machine hosting all Sourcetify views and overlays.
#[derive(Debug)]
pub struct SourcetifyShell {
    pub state: UiState,
    cmd_tx: mpsc::Sender<UiCommand>,
}

impl SourcetifyShell {
    /// Creates a new [`SourcetifyShell`] bound to the non-blocking backend command channel.
    #[must_use]
    pub fn new(cmd_tx: mpsc::Sender<UiCommand>) -> Self {
        Self {
            state: UiState::default(),
            cmd_tx,
        }
    }

    /// Returns the active [`iced::Theme`] corresponding to `state.settings.theme`.
    #[must_use]
    pub fn theme(&self) -> Theme {
        themes::iced_theme(self.state.settings.theme)
    }

    /// Returns `true` only while 120Hz frame ticks are actively needed.
    ///
    /// Drops to `false` (0% idle CPU/GPU) when paused and all `<= 180 ms` transitions settle.
    #[must_use]
    pub fn needs_frame_ticks(&self) -> bool {
        let now = Instant::now();
        let active_heart = self
            .state
            .heart_anim_start
            .is_some_and(|t| now.saturating_duration_since(t) < Duration::from_millis(140));
        let active_auth_spinner = matches!(
            self.state.auth_stage,
            AuthUiStage::LaunchingBrowser
                | AuthUiStage::WaitingForCallback { .. }
                | AuthUiStage::ExchangingToken
        );
        let is_playing = self.state.seek.is_playing && self.state.seek.duration_ms > 0;

        is_playing
            || self.state.anim.is_animating(self.state.playback.is_playing)
            || self.state.seek.is_scrubbing
            || self.state.is_dragging_volume
            || self.state.settings.show_fps_hud
            || active_heart
            || active_auth_spinner
            || self
                .state
                .artwork
                .has_active_fades(now, self.state.settings.reduced_motion)
    }

    /// Processes a UI message without blocking the render thread.
    pub fn update(&mut self, msg: UiMessage) -> Task<UiMessage> {
        let task = self.handle_ui_message(msg);
        if let Some(toast_task) = self.drain_toast_timers() {
            Task::batch([task, toast_task])
        } else {
            task
        }
    }

    fn drain_toast_timers(&mut self) -> Option<Task<UiMessage>> {
        if self.state.pending_toast_timers.is_empty() {
            return None;
        }
        let timers = std::mem::take(&mut self.state.pending_toast_timers);
        let tasks = timers.into_iter().map(|(id, dur)| {
            Task::perform(tokio::time::sleep(dur), move |_| {
                UiMessage::DismissToast(id)
            })
        });
        Some(Task::batch(tasks))
    }

    fn handle_ui_message(&mut self, msg: UiMessage) -> Task<UiMessage> {
        match msg {
            UiMessage::Noop => Task::none(),
            UiMessage::CoreEventReceived(evt) => {
                self.handle_core_event(evt);
                Task::none()
            }
            UiMessage::FrameTick(now) => {
                self.on_frame_tick(now);
                Task::none()
            }
            UiMessage::WindowResized(w, h) => {
                self.state.window_width = w;
                self.state.window_height = h;
                if w < 1120.0 && !self.state.sidebar_collapsed {
                    self.state.sidebar_collapsed = true;
                    self.state.anim.on_sidebar_toggle(true);
                    if self.state.settings.reduced_motion {
                        self.state
                            .anim
                            .tick(0.0, self.state.playback.is_playing, true);
                    }
                }
                Task::none()
            }
            UiMessage::WindowMaximized(max) => {
                self.state.is_maximized = max;
                Task::none()
            }
            UiMessage::WindowDrag => iced::window::oldest().then(|id| {
                if let Some(id) = id {
                    iced::window::drag(id)
                } else {
                    Task::none()
                }
            }),
            UiMessage::WindowMinimize => iced::window::oldest().then(|id| {
                if let Some(id) = id {
                    iced::window::minimize(id, true)
                } else {
                    Task::none()
                }
            }),
            UiMessage::WindowToggleMaximize => iced::window::oldest().then(|id| {
                if let Some(id) = id {
                    iced::window::toggle_maximize(id)
                } else {
                    Task::none()
                }
            }),
            UiMessage::WindowClose => iced::window::oldest().then(|id| {
                if let Some(id) = id {
                    iced::window::close(id)
                } else {
                    Task::none()
                }
            }),

            // --- Navigation & Shell ---
            UiMessage::Navigate(route) => {
                let is_search = route == Route::Search;
                self.navigate_to(route, true);
                let scroll_task = iced::widget::operation::scroll_to(
                    state::main_scrollable_id(),
                    iced::widget::operation::AbsoluteOffset {
                        x: None,
                        y: Some(0.0),
                    },
                );
                if is_search {
                    Task::batch([
                        scroll_task,
                        iced::widget::operation::focus(state::search_input_id()),
                    ])
                } else {
                    scroll_task
                }
            }
            UiMessage::GoBack => {
                if let Some((prev_route, prev_scroll)) = self.state.back_stack.pop() {
                    let cur = (self.state.route.clone(), self.state.main_scroll_y);
                    self.state.scroll_positions.insert(cur.0.clone(), cur.1);
                    self.state.forward_stack.push(cur);
                    let restored = prev_scroll.max(
                        self.state
                            .scroll_positions
                            .get(&prev_route)
                            .copied()
                            .unwrap_or(0.0),
                    );
                    self.navigate_to(prev_route, false);
                    self.state.main_scroll_y = restored;
                    return iced::widget::operation::scroll_to(
                        state::main_scrollable_id(),
                        iced::widget::operation::AbsoluteOffset {
                            x: None,
                            y: Some(restored),
                        },
                    );
                }
                Task::none()
            }
            UiMessage::GoForward => {
                if let Some((next_route, next_scroll)) = self.state.forward_stack.pop() {
                    let cur = (self.state.route.clone(), self.state.main_scroll_y);
                    self.state.scroll_positions.insert(cur.0.clone(), cur.1);
                    self.state.back_stack.push(cur);
                    let restored = next_scroll.max(
                        self.state
                            .scroll_positions
                            .get(&next_route)
                            .copied()
                            .unwrap_or(0.0),
                    );
                    self.navigate_to(next_route, false);
                    self.state.main_scroll_y = restored;
                    return iced::widget::operation::scroll_to(
                        state::main_scrollable_id(),
                        iced::widget::operation::AbsoluteOffset {
                            x: None,
                            y: Some(restored),
                        },
                    );
                }
                Task::none()
            }
            UiMessage::ToggleSidebar => {
                self.state.sidebar_collapsed = !self.state.sidebar_collapsed;
                self.state
                    .anim
                    .on_sidebar_toggle(self.state.sidebar_collapsed);
                if self.state.settings.reduced_motion {
                    self.state
                        .anim
                        .tick(0.0, self.state.playback.is_playing, true);
                }
                Task::none()
            }
            UiMessage::SetLibraryFilter(filter) => {
                self.state.sidebar_filter = filter;
                Task::none()
            }
            UiMessage::SidebarQueryChanged(q) => {
                self.state.sidebar_query = q;
                Task::none()
            }
            UiMessage::SidebarScrolled(y) => {
                self.state.sidebar_scroll_y = y.max(0.0);
                Task::none()
            }
            UiMessage::MainScrolled(y) => {
                let clamped = y.max(0.0);
                self.state.main_scroll_y = clamped;
                self.state
                    .scroll_positions
                    .insert(self.state.route.clone(), clamped);
                Task::none()
            }
            UiMessage::ToggleRightDrawer(tab) => {
                if self.state.right_drawer_open && self.state.right_drawer_tab == tab {
                    self.state.right_drawer_open = false;
                } else {
                    self.state.right_drawer_open = true;
                    self.state.right_drawer_tab = tab;
                }
                self.state
                    .anim
                    .on_right_drawer_toggle(self.state.right_drawer_open);
                if self.state.settings.reduced_motion {
                    self.state
                        .anim
                        .tick(0.0, self.state.playback.is_playing, true);
                }
                Task::none()
            }
            UiMessage::CloseRightDrawer => {
                self.state.right_drawer_open = false;
                self.state.anim.on_right_drawer_toggle(false);
                if self.state.settings.reduced_motion {
                    self.state
                        .anim
                        .tick(0.0, self.state.playback.is_playing, true);
                }
                Task::none()
            }
            UiMessage::TogglePinPlaylist(id) => {
                if let Some(pos) = self
                    .state
                    .settings
                    .pinned_playlist_ids
                    .iter()
                    .position(|p| p == &id)
                {
                    self.state.settings.pinned_playlist_ids.remove(pos);
                } else {
                    self.state.settings.pinned_playlist_ids.push(id);
                }
                self.send_cmd(UiCommand::UpdateSettings(self.state.settings.clone()));
                Task::none()
            }

            // --- Auth & BYOA ---
            UiMessage::ClientIdDraftChanged(raw) => {
                let trimmed = raw.trim().to_owned();
                self.state.client_id_valid = is_valid_client_id(&trimmed);
                self.state.client_id_draft = trimmed;
                Task::none()
            }
            UiMessage::SaveClientId => {
                if self.state.client_id_valid {
                    let id = self.state.client_id_draft.clone();
                    self.state.settings.client_id = Some(id.clone());
                    self.send_cmd(UiCommand::SetClientId(id));
                    self.state.onboarding_step = OnboardingStep::SignIn;
                }
                Task::none()
            }
            UiMessage::OnboardingSetStep(step) => {
                self.state.onboarding_step = step;
                Task::none()
            }
            UiMessage::StartLogin => {
                self.state.auth_stage = AuthUiStage::LaunchingBrowser;
                self.send_cmd(UiCommand::StartLogin);
                Task::none()
            }
            UiMessage::CancelLogin => {
                self.state.auth_stage = AuthUiStage::SignedOut;
                self.send_cmd(UiCommand::CancelLogin);
                Task::none()
            }
            UiMessage::Logout => {
                self.state.authenticated = false;
                self.state.profile = None;
                self.state.auth_stage = AuthUiStage::SignedOut;
                self.state.active_modal = ActiveModal::None;
                self.state.anim.on_modal_changed(false);
                self.send_cmd(UiCommand::Logout);
                Task::none()
            }
            UiMessage::OpenExternalUrl(url) => {
                if url.starts_with("https://") || url.starts_with("http://") {
                    self.send_cmd(UiCommand::OpenExternalUrl(url));
                }
                Task::none()
            }
            UiMessage::CopyText { text, label } => {
                let now = Instant::now();
                if text.contains("127.0.0.1:8888") {
                    self.state.copied_redirect_until = Some(now + Duration::from_millis(1500));
                } else if text.starts_with("https://accounts.spotify.com") {
                    self.state.copied_auth_url_until = Some(now + Duration::from_millis(1500));
                }
                self.state.push_toast(
                    NotificationLevel::Info,
                    "Copied",
                    format!("{label} copied to clipboard."),
                    None,
                );
                iced::clipboard::write(text)
            }

            // --- Playback & Player Bar ---
            UiMessage::PlayTrack { track, context_uri } => {
                self.state.anim.trigger_play_pulse();
                self.send_cmd(UiCommand::PlayTrack { track, context_uri });
                Task::none()
            }
            UiMessage::PlayTracks {
                tracks,
                start_index,
                context_uri,
            } => {
                self.state.anim.trigger_play_pulse();
                self.send_cmd(UiCommand::PlayTracks {
                    tracks,
                    start_index,
                    context_uri,
                });
                Task::none()
            }
            UiMessage::PlayContext {
                context_uri,
                offset_index,
            } => {
                self.state.anim.trigger_play_pulse();
                self.send_cmd(UiCommand::PlayContext {
                    context_uri,
                    offset_index,
                });
                Task::none()
            }
            UiMessage::TogglePlayPause => {
                self.state.anim.trigger_play_pulse();
                self.send_cmd(UiCommand::TogglePlayPause);
                Task::none()
            }
            UiMessage::NextTrack => {
                self.send_cmd(UiCommand::NextTrack);
                Task::none()
            }
            UiMessage::PreviousTrack => {
                self.send_cmd(UiCommand::PreviousTrack);
                Task::none()
            }
            UiMessage::ToggleShuffle => {
                let next = !self.state.playback.shuffle;
                self.state.playback.shuffle = next;
                self.send_cmd(UiCommand::SetShuffle(next));
                Task::none()
            }
            UiMessage::CycleRepeat => {
                let next = self.state.playback.repeat.next();
                self.state.playback.repeat = next;
                self.send_cmd(UiCommand::SetRepeat(next));
                Task::none()
            }
            UiMessage::SeekHover(ms) => {
                self.state.seek.hover_ms = ms;
                self.state.seek.refresh_labels();
                Task::none()
            }
            UiMessage::SeekScrubStart(ms) => {
                self.state.seek.is_scrubbing = true;
                self.state.seek.scrub_preview_ms = ms.min(self.state.seek.duration_ms);
                self.state.seek.refresh_labels();
                Task::none()
            }
            UiMessage::SeekScrubMove(ms) => {
                if self.state.seek.is_scrubbing {
                    self.state.seek.scrub_preview_ms = ms.min(self.state.seek.duration_ms);
                    self.state.seek.refresh_labels();
                }
                Task::none()
            }
            UiMessage::SeekScrubCommit(ms) => {
                let clamped = ms.min(self.state.seek.duration_ms);
                self.state.seek.is_scrubbing = false;
                self.state.seek.anchor_progress_ms = clamped;
                self.state.seek.anchor_instant = Instant::now();
                self.state.seek.seek_guard_until =
                    Some(Instant::now() + Duration::from_millis(400));
                self.state.seek.refresh_labels();
                self.send_cmd(UiCommand::SeekMs(clamped));
                Task::none()
            }
            UiMessage::SeekScrubCancel => {
                self.state.seek.is_scrubbing = false;
                self.state.seek.refresh_labels();
                Task::none()
            }
            UiMessage::SeekRelativeMs(delta_ms) => {
                let cur = self.state.seek.display_position_ms() as i64;
                let target = (cur + delta_ms).clamp(0, self.state.seek.duration_ms as i64) as u64;
                self.state.seek.anchor_progress_ms = target;
                self.state.seek.anchor_instant = Instant::now();
                self.state.seek.seek_guard_until =
                    Some(Instant::now() + Duration::from_millis(400));
                self.state.seek.refresh_labels();
                self.send_cmd(UiCommand::SeekMs(target));
                Task::none()
            }
            UiMessage::ToggleMute => {
                self.state.playback.muted = !self.state.playback.muted;
                self.send_cmd(UiCommand::ToggleMute);
                Task::none()
            }
            UiMessage::VolumeDragStart(vol) | UiMessage::VolumeDragMove(vol) => {
                let clamped = vol.min(100);
                self.state.is_dragging_volume = true;
                self.state.local_volume_percent = clamped;
                self.state.volume_label = format!("{clamped}%");
                self.state.volume_hud_until = Some(Instant::now() + Duration::from_millis(800));
                if self.state.last_volume_dispatch.elapsed() >= Duration::from_millis(16) {
                    self.state.last_volume_dispatch = Instant::now();
                    self.send_cmd(UiCommand::SetVolume(clamped));
                }
                Task::none()
            }
            UiMessage::VolumeDragEnd(vol) => {
                let clamped = vol.min(100);
                self.state.is_dragging_volume = false;
                self.state.local_volume_percent = clamped;
                self.state.playback.volume_percent = clamped;
                self.state.volume_label = format!("{clamped}%");
                self.state.volume_hud_until = Some(Instant::now() + Duration::from_millis(800));
                self.state.last_volume_dispatch = Instant::now();
                self.send_cmd(UiCommand::SetVolume(clamped));
                Task::none()
            }
            UiMessage::VolumeStep(delta) => {
                let next =
                    (self.state.local_volume_percent as i16 + i16::from(delta)).clamp(0, 100) as u8;
                if delta > 0 && self.state.playback.muted {
                    self.state.playback.muted = false;
                    self.send_cmd(UiCommand::ToggleMute);
                }
                self.state.local_volume_percent = next;
                self.state.playback.volume_percent = next;
                self.state.volume_label = format!("{next}%");
                self.state.volume_hud_until = Some(Instant::now() + Duration::from_millis(800));
                self.send_cmd(UiCommand::SetVolume(next));
                Task::none()
            }
            UiMessage::ToggleTrackSaved(track_id) => {
                let currently_saved = self.state.saved_track_ids.contains(&track_id)
                    || (self
                        .state
                        .playback
                        .current_track
                        .as_ref()
                        .is_some_and(|t| t.id == track_id)
                        && self.state.current_track_saved);
                let next_saved = !currently_saved;
                if next_saved {
                    self.state.saved_track_ids.insert(track_id.clone());
                } else {
                    self.state.saved_track_ids.remove(&track_id);
                }
                if self
                    .state
                    .playback
                    .current_track
                    .as_ref()
                    .is_some_and(|t| t.id == track_id)
                {
                    self.state.current_track_saved = next_saved;
                    self.state.heart_anim_start = Some(Instant::now());
                }
                self.send_cmd(UiCommand::SetTrackSaved {
                    track_id,
                    saved: next_saved,
                });
                Task::none()
            }
            UiMessage::AddToQueue(track) => {
                self.state.push_toast(
                    NotificationLevel::Info,
                    "Added to Queue",
                    track.name.clone(),
                    None,
                );
                self.send_cmd(UiCommand::AddToQueue(track));
                Task::none()
            }
            UiMessage::RefreshDevices => {
                self.state.devices_loading = true;
                self.send_cmd(UiCommand::RefreshDevices);
                Task::none()
            }
            UiMessage::TransferPlayback(device_id) => {
                self.send_cmd(UiCommand::TransferPlayback {
                    device_id,
                    force_play: true,
                });
                if self.state.active_modal == ActiveModal::DevicePicker {
                    self.state.active_modal = ActiveModal::None;
                    self.state.anim.on_modal_changed(false);
                }
                Task::none()
            }
            UiMessage::SetAudioBackend(backend) => {
                self.state.settings.preferred_backend = backend;
                self.send_cmd(UiCommand::SetAudioBackend(backend));
                self.send_cmd(UiCommand::UpdateSettings(self.state.settings.clone()));
                Task::none()
            }
            UiMessage::SetAudioQuality(quality) => {
                self.state.settings.audio_quality = quality;
                self.send_cmd(UiCommand::SetAudioQuality(quality));
                self.send_cmd(UiCommand::UpdateSettings(self.state.settings.clone()));
                Task::none()
            }
            UiMessage::ToggleArtworkPreview(open) => {
                self.state.artwork_preview_open = open;
                Task::none()
            }

            // --- Library, Tables & Search ---
            UiMessage::SearchQueryChanged(query) => {
                self.state.search_query = query.clone();
                if query.trim().is_empty() {
                    self.state.search_results = None;
                    self.state.search_track_rows.clear();
                    self.state.rebuild_filtered_indices();
                } else {
                    self.send_cmd(UiCommand::Search { query, limit: 25 });
                }
                Task::none()
            }
            UiMessage::SetSearchCategory(cat) => {
                self.state.search_category = cat;
                Task::none()
            }
            UiMessage::ClearRecentSearch(term) => {
                self.state.recent_searches.retain(|t| t != &term);
                Task::none()
            }
            UiMessage::TableFilterChanged(q) => {
                self.state.table_filter_query = q;
                self.state.rebuild_filtered_indices();
                Task::none()
            }
            UiMessage::ToggleTableSort(col) => {
                if self.state.sort_column == col {
                    self.state.sort_direction = match self.state.sort_direction {
                        SortDirection::Asc => SortDirection::Desc,
                        SortDirection::Desc => {
                            self.state.sort_column = TrackSortColumn::DefaultOrder;
                            SortDirection::Asc
                        }
                    };
                } else {
                    self.state.sort_column = col;
                    self.state.sort_direction = SortDirection::Asc;
                }
                self.state.rebuild_filtered_indices();
                Task::none()
            }
            UiMessage::RowHover(idx) => {
                self.state.hovered_row = idx;
                Task::none()
            }
            UiMessage::RowClick { index, shift, ctrl } => {
                let now = Instant::now();
                let is_double = !shift
                    && !ctrl
                    && self.state.last_row_click.is_some_and(|(prev, ts)| {
                        prev == index
                            && now.saturating_duration_since(ts) <= Duration::from_millis(350)
                    });

                if is_double {
                    self.state.last_row_click = None;
                    return self.update(UiMessage::RowDoubleClick(index));
                }
                self.state.last_row_click = Some((index, now));

                if shift {
                    let anchor = self.state.selection_anchor.unwrap_or(index);
                    let lo = anchor.min(index);
                    let hi = anchor.max(index);
                    self.state.selected_row_indices = (lo..=hi).collect();
                } else if ctrl {
                    if !self.state.selected_row_indices.remove(&index) {
                        self.state.selected_row_indices.insert(index);
                    }
                    self.state.selection_anchor = Some(index);
                } else {
                    self.state.selected_row_indices.clear();
                    self.state.selected_row_indices.insert(index);
                    self.state.selection_anchor = Some(index);
                }
                Task::none()
            }
            UiMessage::RowDoubleClick(filtered_pos) => {
                let rows = self.state.active_collection_rows();
                let tracks: Vec<_> = self
                    .state
                    .filtered_row_indices
                    .iter()
                    .filter_map(|&idx| rows.get(idx).map(|r| r.track.clone()))
                    .collect();
                if !tracks.is_empty() && filtered_pos < tracks.len() {
                    let context_uri = self.current_context_uri();
                    self.send_cmd(UiCommand::PlayTracks {
                        tracks,
                        start_index: filtered_pos,
                        context_uri,
                    });
                }
                Task::none()
            }
            UiMessage::SetDiscographyFilter(filter) => {
                self.state.artist_discography_filter = filter;
                Task::none()
            }
            UiMessage::ToggleArtistShowAllPopular => {
                self.state.artist_show_all_popular = !self.state.artist_show_all_popular;
                Task::none()
            }
            UiMessage::RequestArtwork(url) => {
                if self.state.artwork.mark_pending_if_needed(&url) {
                    self.send_cmd(UiCommand::RequestArtwork { url });
                }
                Task::none()
            }
            UiMessage::LoadPlaylistPage {
                playlist_id,
                offset,
            } => {
                self.send_cmd(UiCommand::LoadPlaylistTracks {
                    playlist_id,
                    offset,
                    limit: 100,
                });
                Task::none()
            }
            UiMessage::LoadLikedPage { offset } => {
                self.send_cmd(UiCommand::LoadLikedTracks { offset, limit: 100 });
                Task::none()
            }
            UiMessage::FocusTableFilter => {
                iced::widget::operation::focus(state::table_filter_input_id())
            }
            UiMessage::LoadDemoLibrary => {
                self.send_cmd(UiCommand::LoadDemoLibrary);
                Task::none()
            }

            // --- Settings, Modals, Command Palette & Toasts ---
            UiMessage::OpenModal(modal) => {
                self.state.context_menu = None;
                let focus_palette = modal == ActiveModal::CommandPalette;
                if modal == ActiveModal::DevicePicker {
                    self.state.devices_loading = true;
                    self.send_cmd(UiCommand::RefreshDevices);
                } else if focus_palette {
                    self.state.command_palette_query.clear();
                    self.state.command_palette_selected = 0;
                }
                self.state.active_modal = modal;
                self.state.anim.on_modal_changed(modal != ActiveModal::None);
                if self.state.settings.reduced_motion {
                    self.state
                        .anim
                        .tick(0.0, self.state.playback.is_playing, true);
                }
                if focus_palette {
                    iced::widget::operation::focus(state::command_palette_input_id())
                } else {
                    Task::none()
                }
            }
            UiMessage::CloseModal => {
                if self.state.active_modal == ActiveModal::Onboarding
                    && self.state.settings.client_id.is_none()
                {
                    return Task::none();
                }
                self.state.active_modal = ActiveModal::None;
                self.state.anim.on_modal_changed(false);
                if self.state.settings.reduced_motion {
                    self.state
                        .anim
                        .tick(0.0, self.state.playback.is_playing, true);
                }
                Task::none()
            }
            UiMessage::SetSettingsTab(tab) => {
                self.state.settings_tab = tab;
                Task::none()
            }
            UiMessage::UpdateSettings(settings) => {
                self.state.settings = settings.clone();
                if self.state.settings.reduced_motion {
                    self.state
                        .anim
                        .tick(0.0, self.state.playback.is_playing, true);
                }
                self.send_cmd(UiCommand::UpdateSettings(settings));
                Task::none()
            }
            UiMessage::SetTheme(theme) => {
                self.state.settings.theme = theme;
                self.send_cmd(UiCommand::UpdateSettings(self.state.settings.clone()));
                Task::none()
            }
            UiMessage::CheckForUpdates => {
                self.state.update_status = UpdateStatus::Checking;
                self.send_cmd(UiCommand::CheckForUpdates);
                Task::none()
            }
            UiMessage::DownloadUpdate(info) => {
                self.state.update_status = UpdateStatus::Downloading {
                    info: info.clone(),
                    progress_percent: 0,
                };
                self.send_cmd(UiCommand::DownloadUpdate(info));
                Task::none()
            }
            UiMessage::InstallUpdate(installer_path) => {
                self.send_cmd(UiCommand::InstallUpdate(installer_path));
                Task::none()
            }
            UiMessage::ClearCache => {
                self.state.clearing_cache = true;
                self.send_cmd(UiCommand::ClearCache);
                Task::none()
            }
            UiMessage::CommandPaletteQueryChanged(q) => {
                self.state.command_palette_query = q.clone();
                self.state.command_palette_selected = 0;
                let trimmed = q.trim();
                if !trimmed.starts_with('>') && trimmed.len() >= 2 {
                    self.send_cmd(UiCommand::Search {
                        query: trimmed.to_owned(),
                        limit: 8,
                    });
                }
                Task::none()
            }
            UiMessage::CommandPaletteMove(delta) => {
                let next = (self.state.command_palette_selected as i32 + delta).max(0) as usize;
                self.state.command_palette_selected = next;
                Task::none()
            }
            UiMessage::CommandPaletteExecute(idx) => self.execute_command_palette_index(idx),
            UiMessage::OpenContextMenu(menu) => {
                self.state.context_menu = Some(menu);
                Task::none()
            }
            UiMessage::CloseContextMenu => {
                self.state.context_menu = None;
                Task::none()
            }
            UiMessage::DismissToast(id) => {
                if self
                    .state
                    .toasts
                    .iter()
                    .find(|t| t.id == id)
                    .is_some_and(|t| t.hovered)
                {
                    return Task::none();
                }
                self.state.toasts.retain(|t| t.id != id);
                self.state.anim.remove_toast(id);
                Task::none()
            }
            UiMessage::ToastHover(id, hovered) => {
                let mut resumed_timer = None;
                if let Some(toast) = self.state.toasts.iter_mut().find(|t| t.id == id) {
                    toast.hovered = hovered;
                    if hovered {
                        toast.expires_at = Instant::now() + Duration::from_secs(5);
                    } else {
                        let delay = Duration::from_secs(2);
                        toast.expires_at = Instant::now() + delay;
                        resumed_timer = Some(Task::perform(tokio::time::sleep(delay), move |_| {
                            UiMessage::DismissToast(id)
                        }));
                    }
                }
                resumed_timer.unwrap_or_else(Task::none)
            }
            UiMessage::TriggerToastAction(action) => match action {
                ToastAction::OpenDevicePicker => {
                    self.update(UiMessage::OpenModal(ActiveModal::DevicePicker))
                }
                ToastAction::OpenAudioSettings => {
                    self.state.settings_tab = SettingsTab::AudioEngine;
                    self.update(UiMessage::OpenModal(ActiveModal::Settings))
                }
                ToastAction::OpenLogin => {
                    self.state.onboarding_step = OnboardingStep::SignIn;
                    self.update(UiMessage::OpenModal(ActiveModal::Onboarding))
                }
                ToastAction::OpenOnboarding => {
                    self.state.onboarding_step = OnboardingStep::RedirectAndClientId;
                    self.update(UiMessage::OpenModal(ActiveModal::Onboarding))
                }
                ToastAction::RefreshDevices => self.update(UiMessage::RefreshDevices),
            },
            UiMessage::EscapePressed => {
                if self.state.seek.is_scrubbing {
                    self.state.seek.is_scrubbing = false;
                } else if self.state.context_menu.is_some() {
                    self.state.context_menu = None;
                } else if self.state.active_modal != ActiveModal::None {
                    return self.handle_ui_message(UiMessage::CloseModal);
                } else if self.state.right_drawer_open {
                    return self.handle_ui_message(UiMessage::CloseRightDrawer);
                }
                Task::none()
            }
        }
    }

    /// Renders the complete desktop shell, active view, player bar, and Level 5 overlays.
    #[must_use]
    pub fn view(&self) -> Element<'_, UiMessage> {
        let main_content = views::view_main_content(&self.state);
        let player_bar = player_bar::view_player_bar(&self.state);
        let shell = layout::view_shell(&self.state, main_content, player_bar);
        modals::wrap_with_overlays(&self.state, shell)
    }

    /// Integrates an asynchronous [`CoreEvent`] produced by the background Tokio runtime.
    pub fn handle_core_event(&mut self, event: CoreEvent) {
        match event {
            CoreEvent::SettingsLoaded(settings) => {
                let first_run = settings.client_id.is_none();
                if let Some(ref cid) = settings.client_id {
                    self.state.client_id_draft = cid.clone();
                    self.state.client_id_valid = is_valid_client_id(cid);
                }
                self.state.settings = settings;
                self.state.anim.tick(
                    0.0,
                    self.state.playback.is_playing,
                    self.state.settings.reduced_motion,
                );
                if first_run && !self.state.authenticated {
                    self.state.onboarding_step = OnboardingStep::CreateApp;
                    self.state.active_modal = ActiveModal::Onboarding;
                    self.state.anim.on_modal_changed(true);
                }
            }
            CoreEvent::AuthStateChanged {
                authenticated,
                profile,
            } => {
                self.state.authenticated = authenticated;
                self.state.profile = profile;
                if authenticated {
                    self.state.auth_stage = AuthUiStage::SignedIn;
                    if self.state.active_modal == ActiveModal::Onboarding {
                        self.state.active_modal = ActiveModal::None;
                        self.state.anim.on_modal_changed(false);
                    }
                    self.send_cmd(UiCommand::LoadPlaylists);
                    self.send_cmd(UiCommand::RefreshDevices);
                } else {
                    self.state.auth_stage = AuthUiStage::SignedOut;
                }
            }
            CoreEvent::LoginChallengeReady { authorize_url } => {
                self.state.auth_stage = AuthUiStage::WaitingForCallback {
                    authorize_url,
                    started_at: Instant::now(),
                    elapsed_secs: 0,
                    elapsed_label: String::from("00:00"),
                };
            }
            CoreEvent::PlaybackStateChanged(pb) => {
                if self.state.playback.is_playing != pb.is_playing {
                    self.state.anim.trigger_play_pulse();
                }
                self.state.seek.sync_from_playback(&pb);
                if !self.state.is_dragging_volume {
                    self.state.local_volume_percent = pb.volume_percent;
                    self.state.volume_label = format!("{}%", pb.volume_percent);
                }
                if let Some(ref track) = pb.current_track {
                    if let Some(url) = track.artwork_url()
                        && self.state.artwork.mark_pending_if_needed(url)
                    {
                        self.send_cmd(UiCommand::RequestArtwork {
                            url: url.to_owned(),
                        });
                    }
                    self.state.current_track_saved = self.state.saved_track_ids.contains(&track.id);
                }
                self.state.playback = pb;
            }
            CoreEvent::TrackChanged(track) => {
                if let Some(ref t) = track
                    && let Some(url) = t.artwork_url()
                    && self.state.artwork.mark_pending_if_needed(url)
                {
                    self.send_cmd(UiCommand::RequestArtwork {
                        url: url.to_owned(),
                    });
                }
                self.state.playback.current_track = track;
            }
            CoreEvent::QueueUpdated(queue) => {
                self.state.queue = queue;
            }
            CoreEvent::DevicesUpdated(devices) => {
                self.state.devices = devices;
                self.state.devices_loading = false;
            }
            CoreEvent::BackendFallback { from, to, reason } => {
                self.state.backend_fallback_reason = Some(reason.clone());
                self.state.playback.backend = to;
                let action = if self.state.devices.is_empty() {
                    ToastAction::RefreshDevices
                } else {
                    ToastAction::OpenDevicePicker
                };
                self.state.push_toast(
                    NotificationLevel::Warning,
                    "Switched to Spotify Connect",
                    format!("{from:?} -> {to:?}: {reason}"),
                    Some(action),
                );
            }
            CoreEvent::PlaylistsLoaded(playlists) => {
                for pl in &playlists {
                    if let Some(url) = pl.artwork_url()
                        && self.state.artwork.mark_pending_if_needed(url)
                    {
                        self.send_cmd(UiCommand::RequestArtwork {
                            url: url.to_owned(),
                        });
                    }
                }
                self.state.playlists = playlists;
            }
            CoreEvent::PlaylistTracksLoaded { playlist_id, page } => {
                if self.state.route == Route::Playlist(playlist_id.clone()) {
                    if page.offset == 0 {
                        self.state.active_playlist_rows.clear();
                    }
                    let base = self.state.active_playlist_rows.len();
                    for (i, track) in page.items.into_iter().enumerate() {
                        self.state
                            .active_playlist_rows
                            .push(CachedTrackRow::from_track(base + i, track));
                    }
                    self.state.active_playlist_total = page.total;
                    self.state.rebuild_filtered_indices();
                }
            }
            CoreEvent::LikedTracksLoaded(page) => {
                if page.offset == 0 {
                    self.state.liked_rows.clear();
                }
                let base = self.state.liked_rows.len();
                for (i, track) in page.items.into_iter().enumerate() {
                    self.state.saved_track_ids.insert(track.id.clone());
                    self.state
                        .liked_rows
                        .push(CachedTrackRow::from_track(base + i, track));
                }
                self.state.liked_total = page.total;
                if self.state.route == Route::LikedSongs {
                    self.state.rebuild_filtered_indices();
                }
            }
            CoreEvent::AlbumLoaded(album) => {
                if let Some(url) = album.artwork_url()
                    && self.state.artwork.mark_pending_if_needed(url)
                {
                    self.send_cmd(UiCommand::RequestArtwork {
                        url: url.to_owned(),
                    });
                }
                self.state.active_album_rows = album
                    .tracks
                    .iter()
                    .enumerate()
                    .map(|(i, t)| CachedTrackRow::from_track(i, t.clone()))
                    .collect();
                self.state.active_album = Some(album);
                if matches!(self.state.route, Route::Album(_)) {
                    self.state.rebuild_filtered_indices();
                }
            }
            CoreEvent::ArtistLoaded {
                artist,
                top_tracks,
                albums,
            } => {
                if let Some(url) = artist.artwork_url()
                    && self.state.artwork.mark_pending_if_needed(url)
                {
                    self.send_cmd(UiCommand::RequestArtwork {
                        url: url.to_owned(),
                    });
                }
                self.state.active_artist_top_rows = top_tracks
                    .into_iter()
                    .enumerate()
                    .map(|(i, t)| CachedTrackRow::from_track(i, t))
                    .collect();
                self.state.active_artist_albums = albums;
                self.state.active_artist = Some(artist);
                if matches!(self.state.route, Route::Artist(_)) {
                    self.state.rebuild_filtered_indices();
                }
            }
            CoreEvent::SearchResultsReady(results) => {
                if results.query == self.state.search_query
                    || self.state.active_modal == ActiveModal::CommandPalette
                {
                    self.state.search_track_rows = results
                        .tracks
                        .iter()
                        .enumerate()
                        .map(|(i, t)| CachedTrackRow::from_track(i, t.clone()))
                        .collect();
                    self.state.search_results = Some(results);
                    if self.state.route == Route::Search {
                        self.state.rebuild_filtered_indices();
                    }
                }
            }
            CoreEvent::TrackSavedStatus { track_id, saved } => {
                if saved {
                    self.state.saved_track_ids.insert(track_id.clone());
                } else {
                    self.state.saved_track_ids.remove(&track_id);
                }
                if self
                    .state
                    .playback
                    .current_track
                    .as_ref()
                    .is_some_and(|t| t.id == track_id)
                {
                    self.state.current_track_saved = saved;
                }
            }
            CoreEvent::ArtworkReady {
                url,
                bytes,
                dominant_rgb,
            } => {
                self.state.artwork.insert(
                    url,
                    bytes,
                    dominant_rgb,
                    self.state.settings.reduced_motion,
                );
            }
            CoreEvent::CacheCleared => {
                self.state.clearing_cache = false;
                self.state.cache_size_bytes = 0;
                self.state.artwork.clear();
                self.state.push_toast(
                    NotificationLevel::Success,
                    "Cache Cleared",
                    "Artwork and metadata cache reset. Login and settings preserved.",
                    None,
                );
            }
            CoreEvent::UpdateStatusChanged(status) => {
                if let UpdateStatus::ReadyToInstall { ref info, .. } = status {
                    self.state.push_toast(
                        NotificationLevel::Success,
                        "Update Ready to Install",
                        format!("Sourcetify v{} downloaded and verified.", info.version),
                        None,
                    );
                }
                self.state.update_status = status;
            }
            CoreEvent::Notification {
                level,
                title,
                message,
            } => {
                self.state.push_toast(level, title, message, None);
            }
            CoreEvent::Error(err) => {
                self.handle_core_error(err);
            }
        }
    }

    fn handle_core_error(&mut self, err: SourcetifyError) {
        self.state.devices_loading = false;
        self.state.clearing_cache = false;
        match &err {
            SourcetifyError::Auth(msg) | SourcetifyError::CancelledOrTimeout(msg) => {
                self.state.auth_stage = AuthUiStage::Failed(msg.clone());
                self.state.push_toast(
                    NotificationLevel::Error,
                    "Authentication Error",
                    msg.clone(),
                    Some(ToastAction::OpenLogin),
                );
            }
            SourcetifyError::Unauthorized(msg) => {
                self.state.push_toast(
                    NotificationLevel::Error,
                    "Session Expired",
                    msg.clone(),
                    Some(ToastAction::OpenLogin),
                );
            }
            SourcetifyError::Config(msg) => {
                self.state.push_toast(
                    NotificationLevel::Error,
                    "Configuration Invalid",
                    msg.clone(),
                    Some(ToastAction::OpenOnboarding),
                );
            }
            SourcetifyError::NoActiveDevice => {
                self.state.push_toast(
                    NotificationLevel::Warning,
                    "No Active Spotify Connect Device",
                    "Open Spotify on a device or pick a target in Connect.",
                    Some(ToastAction::OpenDevicePicker),
                );
            }
            SourcetifyError::RateLimited { retry_after_secs } => {
                self.state.push_toast(
                    NotificationLevel::Warning,
                    "Spotify API Rate Limited",
                    format!("Retrying automatically in {retry_after_secs}s"),
                    None,
                );
            }
            _ => {
                self.state
                    .push_toast(NotificationLevel::Error, "Error", err.to_string(), None);
            }
        }
    }

    fn on_frame_tick(&mut self, now: Instant) {
        self.state.fps.record_frame(now);
        self.state.seek.refresh_labels();

        let dt = now
            .saturating_duration_since(self.state.last_anim_tick)
            .as_secs_f32()
            .min(0.033);
        self.state.last_anim_tick = now;
        self.state.anim.tick(
            dt,
            self.state.playback.is_playing,
            self.state.settings.reduced_motion,
        );
        self.state.anim_phase = self.state.anim.ambient_phase;

        if let AuthUiStage::WaitingForCallback {
            started_at,
            elapsed_secs,
            elapsed_label,
            ..
        } = &mut self.state.auth_stage
        {
            let secs = now.saturating_duration_since(*started_at).as_secs();
            if secs != *elapsed_secs {
                *elapsed_secs = secs;
                *elapsed_label = format_duration_mm_ss(secs * 1000);
            }
        }
    }

    fn navigate_to(&mut self, route: Route, push_history: bool) {
        if self.state.route == route {
            self.state.main_scroll_y = 0.0;
            return;
        }
        if push_history {
            let entry = (self.state.route.clone(), self.state.main_scroll_y);
            self.state.scroll_positions.insert(entry.0.clone(), entry.1);
            self.state.back_stack.push(entry);
            self.state.forward_stack.clear();
        }
        self.state.route = route.clone();
        self.state.main_scroll_y = 0.0;
        self.state.table_filter_query.clear();
        self.state.selected_row_indices.clear();
        self.state.selection_anchor = None;
        self.state.sort_column = TrackSortColumn::DefaultOrder;
        self.state.sort_direction = SortDirection::Asc;
        self.state.anim.on_route_changed();
        if self.state.settings.reduced_motion {
            self.state
                .anim
                .tick(0.0, self.state.playback.is_playing, true);
        }

        match route {
            Route::Home => self.send_cmd(UiCommand::LoadHome),
            Route::Search => {}
            Route::LikedSongs => {
                self.send_cmd(UiCommand::LoadLikedTracks {
                    offset: 0,
                    limit: 100,
                });
            }
            Route::Playlist(id) => {
                self.state.active_playlist =
                    self.state.playlists.iter().find(|p| p.id == id).cloned();
                self.state.active_playlist_rows.clear();
                self.send_cmd(UiCommand::LoadPlaylistTracks {
                    playlist_id: id,
                    offset: 0,
                    limit: 100,
                });
            }
            Route::Album(id) => {
                self.state.active_album_rows.clear();
                self.send_cmd(UiCommand::LoadAlbum(id));
            }
            Route::Artist(id) => {
                self.state.active_artist_top_rows.clear();
                self.state.active_artist_albums.clear();
                self.send_cmd(UiCommand::LoadArtist(id));
            }
        }
        self.state.rebuild_filtered_indices();
    }

    fn execute_command_palette_index(&mut self, idx: usize) -> Task<UiMessage> {
        let q = self.state.command_palette_query.trim().to_ascii_lowercase();
        let needle = q.trim_start_matches('>').trim();
        let matched = PALETTE_COMMANDS
            .iter()
            .filter(|cmd| needle.is_empty() || cmd.search_key.contains(needle))
            .nth(idx)
            .map(|cmd| cmd.action);

        let mut follow_up = Task::none();
        if let Some(action) = matched {
            match action {
                PaletteAction::GoHome => self.navigate_to(Route::Home, true),
                PaletteAction::GoSearch => {
                    self.navigate_to(Route::Search, true);
                    follow_up = iced::widget::operation::focus(state::search_input_id());
                }
                PaletteAction::GoLikedSongs => self.navigate_to(Route::LikedSongs, true),
                PaletteAction::TogglePlayPause => self.send_cmd(UiCommand::TogglePlayPause),
                PaletteAction::NextTrack => self.send_cmd(UiCommand::NextTrack),
                PaletteAction::PreviousTrack => self.send_cmd(UiCommand::PreviousTrack),
                PaletteAction::ToggleQueueDrawer => {
                    let _ =
                        self.handle_ui_message(UiMessage::ToggleRightDrawer(RightDrawerTab::Queue));
                }
                PaletteAction::OpenSettings => {
                    self.state.active_modal = ActiveModal::Settings;
                    return Task::none();
                }
                PaletteAction::OpenShortcuts => {
                    self.state.active_modal = ActiveModal::Shortcuts;
                    return Task::none();
                }
                PaletteAction::ToggleFpsHud => {
                    self.state.settings.show_fps_hud = !self.state.settings.show_fps_hud;
                    self.send_cmd(UiCommand::UpdateSettings(self.state.settings.clone()));
                }
                PaletteAction::LoadDemoLibrary => {
                    self.send_cmd(UiCommand::LoadDemoLibrary);
                }
                PaletteAction::CheckForUpdates => {
                    self.state.update_status = UpdateStatus::Checking;
                    self.send_cmd(UiCommand::CheckForUpdates);
                }
                PaletteAction::SetTheme(theme) => {
                    self.state.settings.theme = theme;
                    self.send_cmd(UiCommand::UpdateSettings(self.state.settings.clone()));
                }
                PaletteAction::RefreshDevices => self.send_cmd(UiCommand::RefreshDevices),
                PaletteAction::SwitchBackendAuto => {
                    let _ =
                        self.handle_ui_message(UiMessage::SetAudioBackend(AudioBackendKind::Auto));
                }
                PaletteAction::SwitchBackendNative => {
                    let _ = self.handle_ui_message(UiMessage::SetAudioBackend(
                        AudioBackendKind::LibrespotNative,
                    ));
                }
                PaletteAction::SwitchBackendConnect => {
                    let _ = self.handle_ui_message(UiMessage::SetAudioBackend(
                        AudioBackendKind::SpotifyConnect,
                    ));
                }
                PaletteAction::ClearCache => self.send_cmd(UiCommand::ClearCache),
            }
        }
        self.state.active_modal = ActiveModal::None;
        self.state.anim.on_modal_changed(false);
        follow_up
    }

    fn current_context_uri(&self) -> Option<String> {
        match &self.state.route {
            Route::Playlist(id) => Some(format!("spotify:playlist:{id}")),
            Route::Album(id) => Some(format!("spotify:album:{id}")),
            Route::Artist(id) => Some(format!("spotify:artist:{id}")),
            _ => None,
        }
    }

    fn send_cmd(&self, cmd: UiCommand) {
        if let Err(err) = try_send_command(&self.cmd_tx, cmd) {
            warn!("UiCommand drop/backpressure: {err}");
        }
    }
}
