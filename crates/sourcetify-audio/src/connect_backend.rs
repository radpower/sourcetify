use std::sync::Arc;

use sourcetify_core::{
    DeviceInfo, PlaybackState, RepeatMode, Result, SourcetifyError, SpotifyApi, Track,
};
use tracing::debug;

/// Spotify Connect remote playback adapter backed by [`SpotifyApi`].
pub struct ConnectBackend {
    api: Arc<dyn SpotifyApi>,
    active_device_id: Option<String>,
    active_device: Option<DeviceInfo>,
    pre_mute_volume: Option<u8>,
}

impl ConnectBackend {
    /// Creates a new Spotify Connect backend wrapping `api`.
    #[must_use]
    pub fn new(api: Arc<dyn SpotifyApi>) -> Self {
        Self {
            api,
            active_device_id: None,
            active_device: None,
            pre_mute_volume: None,
        }
    }

    /// Returns the currently targeted Connect device ID, if known.
    #[must_use]
    pub fn active_device_id(&self) -> Option<&str> {
        self.active_device_id.as_deref()
    }

    /// Returns the cached active [`DeviceInfo`], if known.
    #[must_use]
    pub fn active_device(&self) -> Option<&DeviceInfo> {
        self.active_device.as_ref()
    }

    /// Overrides the target Connect device ID.
    pub fn set_active_device_id(&mut self, device_id: Option<String>) {
        self.active_device_id = device_id;
    }

    /// Refreshes available Spotify Connect devices and updates the cached active device.
    pub async fn refresh_devices(&mut self) -> Result<Vec<DeviceInfo>> {
        let devices = self.api.devices().await?;
        if let Some(active) = devices.iter().find(|d| d.is_active) {
            self.active_device_id = Some(active.id.clone());
            self.active_device = Some(active.clone());
        } else if let Some(current_id) = &self.active_device_id {
            if let Some(found) = devices.iter().find(|d| &d.id == current_id) {
                self.active_device = Some(found.clone());
            }
        }
        Ok(devices)
    }

    /// Transfers playback to `device_id` and sets it as the active target device.
    pub async fn transfer_playback(&mut self, device_id: &str, force_play: bool) -> Result<()> {
        self.api.transfer_playback(device_id, force_play).await?;
        self.active_device_id = Some(device_id.to_owned());
        let _ = self.refresh_devices().await;
        Ok(())
    }

    /// Ensures a Connect device is selected, discovering one via `/me/player/devices` if needed.
    async fn resolve_device_id(&mut self) -> Result<Option<String>> {
        if self.active_device_id.is_some() {
            return Ok(self.active_device_id.clone());
        }

        let devices = self.refresh_devices().await?;
        if let Some(active) = devices.iter().find(|d| d.is_active) {
            self.active_device_id = Some(active.id.clone());
            self.active_device = Some(active.clone());
            return Ok(Some(active.id.clone()));
        }

        if let Some(usable) = devices.iter().find(|d| !d.is_restricted) {
            debug!(
                device_id = %usable.id,
                device_name = %usable.name,
                "Selected fallback Connect device"
            );
            self.active_device_id = Some(usable.id.clone());
            self.active_device = Some(usable.clone());
            return Ok(Some(usable.id.clone()));
        }

        Err(SourcetifyError::NoActiveDevice)
    }

    /// Starts remote playback of a single track.
    pub async fn play_track(
        &mut self,
        track: &Track,
        _context_uri: Option<&str>,
        position_ms: Option<u64>,
    ) -> Result<()> {
        let device_id = self.resolve_device_id().await?;
        let uris = [track.uri.clone()];
        self.api
            .play(device_id.as_deref(), None, Some(&uris), None, position_ms)
            .await
    }

    /// Starts remote playback for a slice of tracks at `start_index`.
    pub async fn play_tracks(
        &mut self,
        tracks: &[Track],
        start_index: usize,
        context_uri: Option<&str>,
    ) -> Result<()> {
        let device_id = self.resolve_device_id().await?;
        if let Some(ctx) = context_uri
            && let Ok(offset) = u32::try_from(start_index)
        {
            return self
                .api
                .play(device_id.as_deref(), Some(ctx), None, Some(offset), Some(0))
                .await;
        }

        let uris: Vec<String> = tracks.iter().map(|t| t.uri.clone()).collect();
        let offset = u32::try_from(start_index).ok();
        self.api
            .play(device_id.as_deref(), None, Some(&uris), offset, Some(0))
            .await
    }

    /// Starts remote playback of a Spotify context URI (playlist, album, artist, etc.).
    pub async fn play_context(
        &mut self,
        context_uri: &str,
        offset_index: Option<u32>,
    ) -> Result<()> {
        let device_id = self.resolve_device_id().await?;
        self.api
            .play(
                device_id.as_deref(),
                Some(context_uri),
                None,
                offset_index,
                Some(0),
            )
            .await
    }

    /// Pauses Connect playback.
    pub async fn pause(&mut self) -> Result<()> {
        let device_id = self.resolve_device_id().await?;
        self.api.pause(device_id.as_deref()).await
    }

    /// Resumes Connect playback on the active device.
    pub async fn resume(&mut self) -> Result<()> {
        let device_id = self.resolve_device_id().await?;
        self.api
            .play(device_id.as_deref(), None, None, None, None)
            .await
    }

    /// Skips to the next track on Connect.
    pub async fn next(&mut self) -> Result<()> {
        let device_id = self.resolve_device_id().await?;
        self.api.next_track(device_id.as_deref()).await
    }

    /// Returns to the previous track on Connect.
    pub async fn previous(&mut self) -> Result<()> {
        let device_id = self.resolve_device_id().await?;
        self.api.previous_track(device_id.as_deref()).await
    }

    /// Seeks to `position_ms` on Connect.
    pub async fn seek(&mut self, position_ms: u64) -> Result<()> {
        let device_id = self.resolve_device_id().await?;
        self.api.seek(position_ms, device_id.as_deref()).await
    }

    /// Sets volume percentage (`0..=100`) on Connect.
    pub async fn set_volume(&mut self, volume_percent: u8) -> Result<()> {
        let clamped = volume_percent.min(100);
        let device_id = self.resolve_device_id().await?;
        self.api.set_volume(clamped, device_id.as_deref()).await?;
        if clamped > 0 {
            self.pre_mute_volume = Some(clamped);
        }
        Ok(())
    }

    /// Mutes or unmutes Connect output while preserving the previous non-zero volume.
    pub async fn set_muted(&mut self, muted: bool, current_volume: u8) -> Result<u8> {
        let device_id = self.resolve_device_id().await?;
        if muted {
            if current_volume > 0 {
                self.pre_mute_volume = Some(current_volume);
            }
            self.api.set_volume(0, device_id.as_deref()).await?;
            Ok(current_volume)
        } else {
            let restored = self
                .pre_mute_volume
                .unwrap_or(current_volume.max(50))
                .min(100);
            self.api.set_volume(restored, device_id.as_deref()).await?;
            Ok(restored)
        }
    }

    /// Sets shuffle mode on Connect.
    pub async fn set_shuffle(&mut self, shuffle: bool) -> Result<()> {
        let device_id = self.resolve_device_id().await?;
        self.api.set_shuffle(shuffle, device_id.as_deref()).await
    }

    /// Sets repeat mode on Connect.
    pub async fn set_repeat(&mut self, repeat: RepeatMode) -> Result<()> {
        let device_id = self.resolve_device_id().await?;
        self.api.set_repeat(repeat, device_id.as_deref()).await
    }

    /// Appends a track to the Connect playback queue.
    pub async fn add_to_queue(&mut self, track: &Track) -> Result<()> {
        let device_id = self.resolve_device_id().await?;
        self.api
            .add_to_queue(&track.uri, device_id.as_deref())
            .await
    }

    /// Fetches the current remote Connect [`PlaybackState`].
    pub async fn fetch_playback_state(&mut self) -> Result<Option<PlaybackState>> {
        let state = self.api.playback_state().await?;
        if let Some(ref ps) = state
            && let Some(ref device) = ps.active_device
        {
            self.active_device_id = Some(device.id.clone());
            self.active_device = Some(device.clone());
        }
        Ok(state)
    }
}
