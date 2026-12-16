//! Windows System Media Transport Controls (SMTC) integration via `souvlaki`.
//!
//! Anchored to the application's window `HWND`; routes hardware media keys and the Windows
//! volume/media flyout into non-blocking [`UiCommand`] values and mirrors the current track /
//! playback state back to the OS. If SMTC initialization fails (unsupported OS, no HWND, ...)
//! every operation gracefully degrades to a no-op.

use std::ffi::c_void;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use sourcetify_core::{PlaybackState, UiCommand, try_send_command};
use souvlaki::{
    MediaControlEvent, MediaControls, MediaMetadata, MediaPlayback, MediaPosition, PlatformConfig,
    SeekDirection,
};
use tokio::sync::mpsc;
use tracing::{debug, info, warn};

/// Relative seek applied for coarse `Seek(direction)` media-key events.
const COARSE_SEEK_STEP_MS: u64 = 5_000;

/// Maps an OS media-control event to a [`UiCommand`].
///
/// `progress_ms` is the latest known playback position used to resolve relative seeks.
#[must_use]
pub fn map_media_event(event: &MediaControlEvent, progress_ms: u64) -> Option<UiCommand> {
    match event {
        MediaControlEvent::Play => Some(UiCommand::Resume),
        MediaControlEvent::Pause | MediaControlEvent::Stop => Some(UiCommand::Pause),
        MediaControlEvent::Toggle => Some(UiCommand::TogglePlayPause),
        MediaControlEvent::Next => Some(UiCommand::NextTrack),
        MediaControlEvent::Previous => Some(UiCommand::PreviousTrack),
        MediaControlEvent::Seek(direction) => Some(UiCommand::SeekMs(relative_seek(
            progress_ms,
            *direction,
            COARSE_SEEK_STEP_MS,
        ))),
        MediaControlEvent::SeekBy(direction, delta) => Some(UiCommand::SeekMs(relative_seek(
            progress_ms,
            *direction,
            u64::try_from(delta.as_millis()).unwrap_or(u64::MAX),
        ))),
        MediaControlEvent::SetPosition(MediaPosition(position)) => Some(UiCommand::SeekMs(
            u64::try_from(position.as_millis()).unwrap_or(u64::MAX),
        )),
        MediaControlEvent::SetVolume(volume) => {
            let percent = (volume.clamp(0.0, 1.0) * 100.0).round() as u8;
            Some(UiCommand::SetVolume(percent))
        }
        MediaControlEvent::OpenUri(_) | MediaControlEvent::Raise | MediaControlEvent::Quit => None,
    }
}

fn relative_seek(progress_ms: u64, direction: SeekDirection, delta_ms: u64) -> u64 {
    match direction {
        SeekDirection::Forward => progress_ms.saturating_add(delta_ms),
        SeekDirection::Backward => progress_ms.saturating_sub(delta_ms),
    }
}

/// Handle to the OS media controls (SMTC on Windows), degrading to a no-op when unavailable.
pub struct SystemMediaControls {
    inner: Option<MediaControls>,
    progress_ms: Arc<AtomicU64>,
    last_track_id: Option<String>,
}

impl SystemMediaControls {
    /// Returns an inert handle (used before the window exists or when SMTC init failed).
    #[must_use]
    pub fn disabled() -> Self {
        Self {
            inner: None,
            progress_ms: Arc::new(AtomicU64::new(0)),
            last_track_id: None,
        }
    }

    /// Attaches SMTC to the native window handle (`hwnd`), routing media keys into `cmd_tx`.
    ///
    /// Never panics or fails: on any error a warning is logged and a disabled handle is returned.
    #[must_use]
    pub fn attach(hwnd: u64, cmd_tx: mpsc::Sender<UiCommand>) -> Self {
        if !cfg!(windows) || hwnd == 0 {
            debug!("System media controls unavailable (non-Windows platform or missing HWND)");
            return Self::disabled();
        }

        let progress_ms = Arc::new(AtomicU64::new(0));
        let config = PlatformConfig {
            display_name: "Sourcetify",
            dbus_name: "sourcetify",
            hwnd: Some(hwnd as usize as *mut c_void),
        };

        let mut controls = match MediaControls::new(config) {
            Ok(controls) => controls,
            Err(err) => {
                warn!(%err, "Failed to initialize Windows SMTC media controls; media keys disabled");
                return Self::disabled();
            }
        };

        let handler_progress = Arc::clone(&progress_ms);
        let attach_result = controls.attach(move |event| {
            let progress = handler_progress.load(Ordering::Relaxed);
            if let Some(cmd) = map_media_event(&event, progress)
                && let Err(err) = try_send_command(&cmd_tx, cmd)
            {
                debug!(%err, "Dropped media key command (channel backpressure)");
            }
        });
        if let Err(err) = attach_result {
            warn!(%err, "Failed to attach SMTC media key handler; media keys disabled");
            return Self::disabled();
        }

        info!("Windows SMTC media controls attached");
        Self {
            inner: Some(controls),
            progress_ms,
            last_track_id: None,
        }
    }

    /// Returns `true` when OS media controls are attached and active.
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.inner.is_some()
    }

    /// Mirrors a [`PlaybackState`] snapshot (track metadata + play/pause + position) to the OS.
    pub fn update(&mut self, pb: &PlaybackState) {
        self.progress_ms.store(pb.progress_ms, Ordering::Relaxed);
        let Some(controls) = self.inner.as_mut() else {
            return;
        };

        let current_id = pb.current_track.as_ref().map(|t| t.id.as_str());
        if current_id != self.last_track_id.as_deref() {
            self.last_track_id = current_id.map(str::to_owned);
            if let Some(track) = pb.current_track.as_ref() {
                let artists = track.artists_display();
                let album_name = track.album.as_ref().map(|a| a.name.as_str());
                let cover_url = track.artwork_url().filter(|u| u.starts_with("https://"));
                let metadata = MediaMetadata {
                    title: Some(track.name.as_str()),
                    artist: Some(artists.as_str()),
                    album: album_name,
                    cover_url,
                    duration: Some(Duration::from_millis(track.duration_ms)),
                };
                if let Err(err) = controls.set_metadata(metadata) {
                    debug!(%err, "SMTC set_metadata failed");
                }
            }
        }

        let progress = Some(MediaPosition(Duration::from_millis(pb.progress_ms)));
        let playback = match (&pb.current_track, pb.is_playing) {
            (None, _) => MediaPlayback::Stopped,
            (Some(_), true) => MediaPlayback::Playing { progress },
            (Some(_), false) => MediaPlayback::Paused { progress },
        };
        if let Err(err) = controls.set_playback(playback) {
            debug!(%err, "SMTC set_playback failed");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn media_keys_map_to_ui_commands() {
        assert!(matches!(
            map_media_event(&MediaControlEvent::Play, 0),
            Some(UiCommand::Resume)
        ));
        assert!(matches!(
            map_media_event(&MediaControlEvent::Pause, 0),
            Some(UiCommand::Pause)
        ));
        assert!(matches!(
            map_media_event(&MediaControlEvent::Stop, 0),
            Some(UiCommand::Pause)
        ));
        assert!(matches!(
            map_media_event(&MediaControlEvent::Toggle, 0),
            Some(UiCommand::TogglePlayPause)
        ));
        assert!(matches!(
            map_media_event(&MediaControlEvent::Next, 0),
            Some(UiCommand::NextTrack)
        ));
        assert!(matches!(
            map_media_event(&MediaControlEvent::Previous, 0),
            Some(UiCommand::PreviousTrack)
        ));
        assert!(map_media_event(&MediaControlEvent::Quit, 0).is_none());
    }

    #[test]
    fn seek_and_volume_events_are_resolved_and_clamped() {
        let seek_fwd = map_media_event(&MediaControlEvent::Seek(SeekDirection::Forward), 10_000);
        assert!(matches!(seek_fwd, Some(UiCommand::SeekMs(15_000))));

        let seek_back_clamped =
            map_media_event(&MediaControlEvent::Seek(SeekDirection::Backward), 2_000);
        assert!(matches!(seek_back_clamped, Some(UiCommand::SeekMs(0))));

        let seek_by = map_media_event(
            &MediaControlEvent::SeekBy(SeekDirection::Forward, Duration::from_secs(30)),
            1_000,
        );
        assert!(matches!(seek_by, Some(UiCommand::SeekMs(31_000))));

        let set_pos = map_media_event(
            &MediaControlEvent::SetPosition(MediaPosition(Duration::from_millis(42_500))),
            0,
        );
        assert!(matches!(set_pos, Some(UiCommand::SeekMs(42_500))));

        assert!(matches!(
            map_media_event(&MediaControlEvent::SetVolume(2.5), 0),
            Some(UiCommand::SetVolume(100))
        ));
        assert!(matches!(
            map_media_event(&MediaControlEvent::SetVolume(0.5), 0),
            Some(UiCommand::SetVolume(50))
        ));
    }

    #[test]
    fn disabled_controls_are_a_safe_no_op() {
        let mut controls = SystemMediaControls::disabled();
        assert!(!controls.is_active());
        let state = PlaybackState {
            progress_ms: 1234,
            ..PlaybackState::default()
        };
        controls.update(&state);
        assert_eq!(controls.progress_ms.load(Ordering::Relaxed), 1234);

        let (tx, _rx) = mpsc::channel(1);
        assert!(!SystemMediaControls::attach(0, tx).is_active());
    }
}
