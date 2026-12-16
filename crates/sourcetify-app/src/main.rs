//! Sourcetify desktop application entry point.
//!
//! Launches the non-blocking Tokio backend runtime (`runtime::start_backend_runtime`)
//! and hosts [`SourcetifyShell`] inside a 120fps `iced 0.14` (`wgpu`) application.

mod demo;
mod media_controls;
mod runtime;

use std::hash::{Hash, Hasher};
use std::sync::{Arc, Mutex};

use iced::keyboard::{Key, Modifiers, key};
use iced::{Element, Event, Size, Subscription, Task, Theme, event, window};
use sourcetify_core::{CoreEvent, UiCommand, create_core_channels, try_send_command};
use tokio::sync::{Notify, broadcast, mpsc};
use tracing_subscriber::EnvFilter;

use sourcetify_ui::SourcetifyShell;
use sourcetify_ui::state::{ActiveModal, RightDrawerTab, Route, UiMessage};

use crate::media_controls::SystemMediaControls;

fn main() -> iced::Result {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    tracing::info!("Starting Sourcetify desktop client");

    let (cmd_tx, cmd_rx, evt_tx) = create_core_channels();
    // Subscribe before spawning the backend actor so initial SettingsLoaded / AuthStateChanged
    // events are never missed during application boot.
    let initial_rx = evt_tx.subscribe();

    let runtime_handle = runtime::start_backend_runtime(cmd_rx, evt_tx.clone())
        .expect("failed to initialize Tokio backend runtime");

    let event_source = CoreEventSource {
        id: 1,
        evt_tx,
        initial_rx: Arc::new(Mutex::new(Some(initial_rx))),
    };
    let exit_source = ExitSignalSource {
        id: 2,
        notify: runtime_handle.exit_notify(),
    };

    let shutdown_cmd_tx = cmd_tx.clone();
    let app_result = iced::application(
        move || SourcetifyApp::new(cmd_tx.clone(), event_source.clone(), exit_source.clone()),
        SourcetifyApp::update,
        SourcetifyApp::view,
    )
    .title("Sourcetify")
    .theme(SourcetifyApp::theme)
    .subscription(SourcetifyApp::subscription)
    .window(window::Settings {
        size: Size::new(1280.0, 800.0),
        min_size: Some(Size::new(960.0, 640.0)),
        decorations: false,
        icon: load_app_window_icon(),
        ..Default::default()
    })
    .run();

    let _ = try_send_command(&shutdown_cmd_tx, UiCommand::Shutdown);
    runtime_handle.shutdown();

    app_result
}

/// Decodes the embedded 256x256 RGBA PNG logo into an `iced` taskbar & titlebar window icon.
fn load_app_window_icon() -> Option<window::Icon> {
    const LOGO_PNG: &[u8] = include_bytes!("../../../assets/logo/sourcetify-256.png");
    let decoded = image::load_from_memory_with_format(LOGO_PNG, image::ImageFormat::Png).ok()?;
    let rgba = decoded.into_rgba8();
    let (width, height) = rgba.dimensions();
    window::icon::from_rgba(rgba.into_raw(), width, height).ok()
}

#[derive(Clone)]
struct ExitSignalSource {
    id: u64,
    notify: Arc<Notify>,
}

impl Hash for ExitSignalSource {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

fn exit_signal_stream(
    source: &ExitSignalSource,
) -> iced::futures::stream::BoxStream<'static, AppMessage> {
    let notify = Arc::clone(&source.notify);
    Box::pin(iced::stream::channel(1, async move |mut output| {
        use iced::futures::SinkExt as _;
        notify.notified().await;
        let _ = output.send(AppMessage::ExitRequested).await;
    }))
}

#[derive(Clone)]
struct CoreEventSource {
    id: u64,
    evt_tx: broadcast::Sender<CoreEvent>,
    initial_rx: Arc<Mutex<Option<broadcast::Receiver<CoreEvent>>>>,
}

impl Hash for CoreEventSource {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

fn core_event_stream(
    source: &CoreEventSource,
) -> iced::futures::stream::BoxStream<'static, UiMessage> {
    let mut rx = source
        .initial_rx
        .lock()
        .ok()
        .and_then(|mut guard| guard.take())
        .unwrap_or_else(|| source.evt_tx.subscribe());

    Box::pin(iced::stream::channel(128, async move |mut output| {
        use iced::futures::SinkExt as _;
        loop {
            match rx.recv().await {
                Ok(evt) => {
                    if output
                        .send(UiMessage::CoreEventReceived(evt))
                        .await
                        .is_err()
                    {
                        break;
                    }
                }
                Err(broadcast::error::RecvError::Lagged(skipped)) => {
                    tracing::warn!(skipped, "UI CoreEvent subscription lagged");
                }
                Err(broadcast::error::RecvError::Closed) => break,
            }
        }
    }))
}

struct SourcetifyApp {
    shell: SourcetifyShell,
    cmd_tx: mpsc::Sender<UiCommand>,
    event_source: CoreEventSource,
    exit_source: ExitSignalSource,
    media: SystemMediaControls,
    smtc_attempts: u8,
}

#[derive(Debug, Clone)]
enum AppMessage {
    Ui(Box<UiMessage>),
    /// Native window handle (`HWND` on Windows) used to anchor SMTC media controls.
    MediaWindowHandle(u64),
    /// Emitted when the updater launches the installer and requests clean app termination.
    ExitRequested,
    WindowResized {
        id: window::Id,
        size: Size,
    },
    KeyPressed {
        key: Key,
        modified_key: Key,
        modifiers: Modifiers,
        captured_by_widget: bool,
    },
}

impl AppMessage {
    fn ui(msg: UiMessage) -> Self {
        Self::Ui(Box::new(msg))
    }
}

/// Resolves the oldest window's native handle so SMTC can be anchored to it.
fn request_window_handle() -> Task<AppMessage> {
    window::oldest()
        .then(|id| match id {
            Some(id) => window::raw_id::<AppMessage>(id),
            None => Task::none(),
        })
        .map(AppMessage::MediaWindowHandle)
}

impl SourcetifyApp {
    fn new(
        cmd_tx: mpsc::Sender<UiCommand>,
        event_source: CoreEventSource,
        exit_source: ExitSignalSource,
    ) -> (Self, Task<AppMessage>) {
        let app = Self {
            shell: SourcetifyShell::new(cmd_tx.clone()),
            cmd_tx,
            event_source,
            exit_source,
            media: SystemMediaControls::disabled(),
            smtc_attempts: 1,
        };
        (app, request_window_handle())
    }

    fn theme(&self) -> Theme {
        self.shell.theme()
    }

    fn update(&mut self, msg: AppMessage) -> Task<AppMessage> {
        match msg {
            AppMessage::Ui(ui_msg) => {
                let ui_msg = *ui_msg;
                if matches!(ui_msg, UiMessage::WindowClose) {
                    let _ = try_send_command(&self.cmd_tx, UiCommand::Shutdown);
                }
                if let UiMessage::CoreEventReceived(CoreEvent::PlaybackStateChanged(pb)) = &ui_msg {
                    self.media.update(pb);
                }
                self.shell.update(ui_msg).map(AppMessage::ui)
            }
            AppMessage::MediaWindowHandle(hwnd) => {
                if !self.media.is_active() {
                    self.media = SystemMediaControls::attach(hwnd, self.cmd_tx.clone());
                    self.media.update(&self.shell.state.playback);
                }
                Task::none()
            }
            AppMessage::ExitRequested => iced::exit(),
            AppMessage::WindowResized { id, size } => {
                let resize_task = self
                    .shell
                    .update(UiMessage::WindowResized(size.width, size.height))
                    .map(AppMessage::ui);
                let max_task = window::is_maximized(id)
                    .map(|max| AppMessage::ui(UiMessage::WindowMaximized(max)));
                // The window may not have existed yet at boot; retry SMTC attach once.
                if !self.media.is_active() && self.smtc_attempts < 2 {
                    self.smtc_attempts = 2;
                    return Task::batch([resize_task, max_task, request_window_handle()]);
                }
                Task::batch([resize_task, max_task])
            }
            AppMessage::KeyPressed {
                key,
                modified_key,
                modifiers,
                captured_by_widget,
            } => self.handle_global_key(key, modified_key, modifiers, captured_by_widget),
        }
    }

    fn view(&self) -> Element<'_, AppMessage> {
        self.shell.view().map(AppMessage::ui)
    }

    fn subscription(&self) -> Subscription<AppMessage> {
        let core_events = Subscription::run_with(self.event_source.clone(), core_event_stream)
            .map(AppMessage::ui);

        let exit_signal = Subscription::run_with(self.exit_source.clone(), exit_signal_stream);

        let interaction = event::listen_with(map_runtime_event);

        if self.shell.needs_frame_ticks() {
            let frames = window::frames().map(|at| AppMessage::ui(UiMessage::FrameTick(at)));
            Subscription::batch([core_events, exit_signal, interaction, frames])
        } else {
            Subscription::batch([core_events, exit_signal, interaction])
        }
    }

    fn handle_global_key(
        &mut self,
        key: Key,
        modified_key: Key,
        modifiers: Modifiers,
        captured_by_widget: bool,
    ) -> Task<AppMessage> {
        let ctrl = modifiers.command();
        let shift = modifiers.shift();
        let alt = modifiers.alt();

        // Always-active modal / navigation / modifier shortcuts.
        match key.as_ref() {
            Key::Named(key::Named::Escape) => {
                return self
                    .shell
                    .update(UiMessage::EscapePressed)
                    .map(AppMessage::ui);
            }
            Key::Named(key::Named::F1) if !ctrl && !alt && !shift => {
                return self
                    .shell
                    .update(UiMessage::OpenModal(ActiveModal::Shortcuts))
                    .map(AppMessage::ui);
            }
            Key::Named(key::Named::ArrowLeft) if alt && !ctrl => {
                return self.shell.update(UiMessage::GoBack).map(AppMessage::ui);
            }
            Key::Named(key::Named::ArrowRight) if alt && !ctrl => {
                return self.shell.update(UiMessage::GoForward).map(AppMessage::ui);
            }
            Key::Named(key::Named::ArrowLeft) if ctrl && !alt => {
                return self
                    .shell
                    .update(UiMessage::PreviousTrack)
                    .map(AppMessage::ui);
            }
            Key::Named(key::Named::ArrowRight) if ctrl && !alt => {
                return self.shell.update(UiMessage::NextTrack).map(AppMessage::ui);
            }
            Key::Named(key::Named::ArrowUp) if ctrl && !alt => {
                return self
                    .shell
                    .update(UiMessage::VolumeStep(5))
                    .map(AppMessage::ui);
            }
            Key::Named(key::Named::ArrowDown) if ctrl && !alt => {
                return self
                    .shell
                    .update(UiMessage::VolumeStep(-5))
                    .map(AppMessage::ui);
            }
            Key::Character(ch) if ctrl && !alt => {
                if ch.eq_ignore_ascii_case("k") && !shift {
                    return self
                        .shell
                        .update(UiMessage::OpenModal(ActiveModal::CommandPalette))
                        .map(AppMessage::ui);
                }
                if ch.eq_ignore_ascii_case("l") && !shift {
                    return self
                        .shell
                        .update(UiMessage::Navigate(Route::Search))
                        .map(AppMessage::ui);
                }
                if ch.eq_ignore_ascii_case("f") && !shift {
                    return self
                        .shell
                        .update(UiMessage::FocusTableFilter)
                        .map(AppMessage::ui);
                }
                if ch.eq_ignore_ascii_case("l") && shift {
                    return self
                        .shell
                        .update(UiMessage::ToggleRightDrawer(RightDrawerTab::Lyrics))
                        .map(AppMessage::ui);
                }
                if ch.eq_ignore_ascii_case("b") && !shift {
                    return self
                        .shell
                        .update(UiMessage::ToggleSidebar)
                        .map(AppMessage::ui);
                }
                if (ch.eq_ignore_ascii_case("j") && !shift)
                    || (ch.eq_ignore_ascii_case("q") && shift)
                {
                    return self
                        .shell
                        .update(UiMessage::ToggleRightDrawer(RightDrawerTab::Queue))
                        .map(AppMessage::ui);
                }
                if ch.eq_ignore_ascii_case("d") && shift {
                    let mut updated = self.shell.state.settings.clone();
                    updated.show_fps_hud = !updated.show_fps_hud;
                    return self
                        .shell
                        .update(UiMessage::UpdateSettings(updated))
                        .map(AppMessage::ui);
                }
                if ch == "," && !shift {
                    return self
                        .shell
                        .update(UiMessage::OpenModal(ActiveModal::Settings))
                        .map(AppMessage::ui);
                }
                if ch == "/" {
                    return self
                        .shell
                        .update(UiMessage::OpenModal(ActiveModal::Shortcuts))
                        .map(AppMessage::ui);
                }
            }
            _ => {}
        }

        // Command palette arrow navigation (even while the palette text input has focus).
        if self.shell.state.active_modal == ActiveModal::CommandPalette {
            match key.as_ref() {
                Key::Named(key::Named::ArrowUp) => {
                    return self
                        .shell
                        .update(UiMessage::CommandPaletteMove(-1))
                        .map(AppMessage::ui);
                }
                Key::Named(key::Named::ArrowDown) => {
                    return self
                        .shell
                        .update(UiMessage::CommandPaletteMove(1))
                        .map(AppMessage::ui);
                }
                _ => {}
            }
        }

        // Single-key shortcuts only trigger when no text input or widget captured the key.
        if captured_by_widget || ctrl || alt {
            return Task::none();
        }

        if let Key::Character(ch) = modified_key.as_ref() {
            if ch == "?" {
                return self
                    .shell
                    .update(UiMessage::OpenModal(ActiveModal::Shortcuts))
                    .map(AppMessage::ui);
            }
            if ch == "/" {
                return self
                    .shell
                    .update(UiMessage::Navigate(Route::Search))
                    .map(AppMessage::ui);
            }
        }

        match key.as_ref() {
            Key::Named(key::Named::Space) => self
                .shell
                .update(UiMessage::TogglePlayPause)
                .map(AppMessage::ui),
            Key::Named(key::Named::ArrowLeft) => self
                .shell
                .update(UiMessage::SeekRelativeMs(-5_000))
                .map(AppMessage::ui),
            Key::Named(key::Named::ArrowRight) => self
                .shell
                .update(UiMessage::SeekRelativeMs(5_000))
                .map(AppMessage::ui),
            Key::Named(key::Named::ArrowUp) => self.move_table_selection(-1),
            Key::Named(key::Named::ArrowDown) => self.move_table_selection(1),
            Key::Named(key::Named::Enter) => {
                if let Some(&idx) = self.shell.state.selected_row_indices.iter().next() {
                    self.shell
                        .update(UiMessage::RowDoubleClick(idx))
                        .map(AppMessage::ui)
                } else {
                    Task::none()
                }
            }
            Key::Character(ch) => {
                if ch.eq_ignore_ascii_case("m") {
                    self.shell.update(UiMessage::ToggleMute).map(AppMessage::ui)
                } else if ch.eq_ignore_ascii_case("s") {
                    self.shell
                        .update(UiMessage::ToggleShuffle)
                        .map(AppMessage::ui)
                } else if ch.eq_ignore_ascii_case("r") {
                    self.shell
                        .update(UiMessage::CycleRepeat)
                        .map(AppMessage::ui)
                } else if ch.eq_ignore_ascii_case("l") {
                    if let Some(track) = self.shell.state.playback.current_track.as_ref() {
                        self.shell
                            .update(UiMessage::ToggleTrackSaved(track.id.clone()))
                            .map(AppMessage::ui)
                    } else {
                        Task::none()
                    }
                } else if ch.eq_ignore_ascii_case("q") {
                    if let Some(&vis_idx) = self.shell.state.selected_row_indices.iter().next()
                        && let Some(&row_idx) = self.shell.state.filtered_row_indices.get(vis_idx)
                        && let Some(row) = self.shell.state.active_collection_rows().get(row_idx)
                    {
                        self.shell
                            .update(UiMessage::AddToQueue(row.track.clone()))
                            .map(AppMessage::ui)
                    } else {
                        Task::none()
                    }
                } else {
                    Task::none()
                }
            }
            _ => Task::none(),
        }
    }

    fn move_table_selection(&mut self, delta: i32) -> Task<AppMessage> {
        let len = self.shell.state.filtered_row_indices.len();
        if len == 0 {
            return Task::none();
        }
        let current = self
            .shell
            .state
            .selected_row_indices
            .iter()
            .next()
            .copied()
            .unwrap_or(0);
        let next = (current as i32 + delta).clamp(0, len.saturating_sub(1) as i32) as usize;
        self.shell
            .update(UiMessage::RowClick {
                index: next,
                shift: false,
                ctrl: false,
            })
            .map(AppMessage::ui)
    }
}

fn map_runtime_event(evt: Event, status: event::Status, id: window::Id) -> Option<AppMessage> {
    match evt {
        Event::Window(window::Event::Resized(size)) => Some(AppMessage::WindowResized { id, size }),
        Event::Keyboard(iced::keyboard::Event::KeyPressed {
            key,
            modified_key,
            modifiers,
            ..
        }) => Some(AppMessage::KeyPressed {
            key,
            modified_key,
            modifiers,
            captured_by_widget: status == event::Status::Captured,
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_taskbar_logo_decodes_to_window_icon() {
        assert!(
            load_app_window_icon().is_some(),
            "assets/logo/sourcetify-256.png must decode cleanly into an iced window::Icon"
        );
    }
}
