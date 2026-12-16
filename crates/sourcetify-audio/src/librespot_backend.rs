use std::fmt;

use async_trait::async_trait;
use sourcetify_core::{AppSettings, AudioQuality, Result, SourcetifyError, Track};

#[cfg(feature = "native-librespot")]
use std::sync::Arc;

/// Native OS audio output driver selection for local playback.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NativeAudioDriver {
    /// Windows WASAPI audio output via `rodio` / `cpal`.
    #[default]
    WasapiRodio,
    /// Platform default `rodio` output device.
    RodioDefault,
}

/// WASAPI / rodio output sink configuration hooks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WasapiConfig {
    /// Optional OS endpoint name (e.g. `"Speakers (Realtek High Definition Audio)"`).
    pub output_device: Option<String>,
    /// Whether to request WASAPI exclusive mode when supported.
    pub exclusive_mode: bool,
    /// Target audio ring-buffer duration in milliseconds.
    pub buffer_duration_ms: u32,
    /// Selected native output driver.
    pub driver: NativeAudioDriver,
}

impl Default for WasapiConfig {
    fn default() -> Self {
        Self {
            output_device: None,
            exclusive_mode: false,
            buffer_duration_ms: 200,
            driver: NativeAudioDriver::WasapiRodio,
        }
    }
}

/// Configuration for the optional native `librespot` playback backend.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibrespotConfig {
    /// Device name advertised to Spotify session / Connect.
    pub device_name: String,
    /// Preferred Vorbis / FLAC quality tier (note: `librespot` caps at 320kbps Ogg Vorbis).
    pub quality: AudioQuality,
    /// Enable ReplayGain / loudness normalization.
    pub volume_normalization: bool,
    /// Initial output volume percentage (`0..=100`).
    pub initial_volume_percent: u8,
    /// WASAPI / rodio sink configuration.
    pub wasapi: WasapiConfig,
}

impl Default for LibrespotConfig {
    fn default() -> Self {
        Self {
            device_name: String::from("Sourcetify"),
            quality: AudioQuality::High320,
            volume_normalization: true,
            initial_volume_percent: 80,
            wasapi: WasapiConfig::default(),
        }
    }
}

impl From<&AppSettings> for LibrespotConfig {
    fn from(settings: &AppSettings) -> Self {
        Self {
            device_name: String::from("Sourcetify"),
            quality: settings.audio_quality,
            volume_normalization: settings.volume_normalization,
            initial_volume_percent: 80,
            wasapi: WasapiConfig {
                output_device: settings.output_device.clone(),
                ..WasapiConfig::default()
            },
        }
    }
}

/// Capabilities reported by the compiled native playback adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NativeBackendCapabilities {
    /// `true` when compiled with `native-librespot` (or backed by a test adapter).
    pub compiled: bool,
    /// `true` when WASAPI output device selection is supported.
    pub supports_wasapi_device_selection: bool,
    /// `true` when ReplayGain normalization is supported.
    pub supports_volume_normalization: bool,
    /// Highest quality achievable via native `librespot` (320kbps Ogg Vorbis).
    pub max_quality: AudioQuality,
}

/// Maps raw `librespot` / AudioKey failure messages into typed [`SourcetifyError`] values.
///
/// Any PlayPlay / AudioKey / DRM error maps explicitly to [`SourcetifyError::AudioKeyDrmBlocked`]
/// so the audio engine can automatically fall back to Spotify Connect.
#[must_use]
pub fn classify_librespot_error(track_id: Option<&str>, message: &str) -> SourcetifyError {
    let lower = message.to_ascii_lowercase();
    let is_drm = lower.contains("playplay")
        || lower.contains("audiokey")
        || lower.contains("audio key")
        || lower.contains("drm")
        || lower.contains("key error");

    if is_drm {
        SourcetifyError::AudioKeyDrmBlocked {
            track_id: track_id.map(str::to_owned),
            reason: message.to_owned(),
        }
    } else {
        SourcetifyError::Audio(message.to_owned())
    }
}

/// Structured adapter contract for local `librespot` + WASAPI/rodio playback.
#[async_trait]
pub trait NativePlaybackAdapter: Send + Sync {
    /// Returns `true` if native playback is compiled/ready in this build.
    fn is_compiled(&self) -> bool;

    /// Returns native backend capabilities and quality ceiling.
    fn capabilities(&self) -> NativeBackendCapabilities;

    /// Supplies or clears an OAuth access token for native `librespot` session auth.
    fn set_access_token(&mut self, _token: Option<String>) {}

    /// Applies updated WASAPI / normalization / quality configuration.
    async fn configure(&mut self, config: &LibrespotConfig) -> Result<()>;

    /// Loads `track` and begins playback at `position_ms`.
    async fn load_and_play(&mut self, track: &Track, position_ms: u64) -> Result<()>;

    /// Pauses local audio output.
    async fn pause(&mut self) -> Result<()>;

    /// Resumes local audio output.
    async fn resume(&mut self) -> Result<()>;

    /// Seeks local decoder to `position_ms`.
    async fn seek(&mut self, position_ms: u64) -> Result<()>;

    /// Updates local sink volume (`0..=100`) and mute flag.
    async fn set_volume(&mut self, volume_percent: u8, muted: bool) -> Result<()>;

    /// Updates preferred audio bitrate / quality tier.
    async fn set_quality(&mut self, quality: AudioQuality) -> Result<()>;

    /// Stops playback and releases audio sink resources.
    async fn stop(&mut self) -> Result<()>;
}

#[cfg(feature = "native-librespot")]
struct LibrespotRuntime {
    session: librespot::core::Session,
    player: Arc<librespot::playback::player::Player>,
    mixer: Arc<librespot::playback::mixer::softmixer::SoftMixer>,
}

/// Default `librespot` + WASAPI/rodio backend adapter.
///
/// When the `native-librespot` Cargo feature is disabled (`default = []`), this adapter
/// reports `is_compiled() == false` and returns [`SourcetifyError::BackendUnavailable`]
/// so `AudioBackendKind::Auto` transparently routes playback to Spotify Connect.
///
/// # Windows MSVC `native-librespot` Build Status (Phase 3)
///
/// `librespot 0.8.0` (with `rustls-tls-native-roots` and `rodio-backend`) compiles cleanly on
/// Windows MSVC (`rustc 1.100.1`, pure-Rust `protobuf-codegen` with no `protoc` required) once
/// `vergen` is constrained to `>=9.0.0, <9.1.0` in `crates/sourcetify-audio/Cargo.toml` so
/// `librespot-core 0.8.0`'s `vergen-gitcl 1.0.8` build dependency shares `vergen-lib 0.1.6`.
///
/// `native-librespot` remains opt-in (`default = []`) so default workspace builds stay fast and
/// lean, while `--features native-librespot` wires real `librespot` `Session`, `SoftMixer`,
/// `Player`, and `rodio` WASAPI output.
pub struct LibrespotBackend {
    config: LibrespotConfig,
    access_token: Option<String>,
    active_track: Option<Track>,
    is_playing: bool,
    position_ms: u64,
    volume_percent: u8,
    muted: bool,
    #[cfg(feature = "native-librespot")]
    runtime: Option<LibrespotRuntime>,
}

impl fmt::Debug for LibrespotBackend {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LibrespotBackend")
            .field("config", &self.config)
            .field(
                "access_token",
                &self.access_token.as_ref().map(|_| "[REDACTED]"),
            )
            .field("active_track", &self.active_track.as_ref().map(|t| &t.id))
            .field("is_playing", &self.is_playing)
            .field("position_ms", &self.position_ms)
            .field("volume_percent", &self.volume_percent)
            .field("muted", &self.muted)
            .finish()
    }
}

impl LibrespotBackend {
    /// Creates a new `LibrespotBackend` with the supplied WASAPI / quality configuration.
    #[must_use]
    pub fn new(config: LibrespotConfig) -> Self {
        let initial_vol = config.initial_volume_percent.min(100);
        Self {
            config,
            access_token: None,
            active_track: None,
            is_playing: false,
            position_ms: 0,
            volume_percent: initial_vol,
            muted: false,
            #[cfg(feature = "native-librespot")]
            runtime: None,
        }
    }

    /// Returns the active [`LibrespotConfig`].
    #[must_use]
    pub fn config(&self) -> &LibrespotConfig {
        &self.config
    }

    /// Maps Sourcetify's [`AudioQuality`] to `librespot`'s Vorbis bitrate tier.
    #[cfg(feature = "native-librespot")]
    #[must_use]
    pub fn to_librespot_bitrate(quality: AudioQuality) -> librespot::playback::config::Bitrate {
        use librespot::playback::config::Bitrate;
        match quality {
            AudioQuality::Low96 => Bitrate::Bitrate96,
            AudioQuality::Normal160 => Bitrate::Bitrate160,
            // librespot max native Vorbis tier is 320kbps; LosslessFlac requires Connect/PlayPlay.
            AudioQuality::High320 | AudioQuality::LosslessFlac => Bitrate::Bitrate320,
        }
    }

    #[cfg(feature = "native-librespot")]
    fn volume_u16(volume_percent: u8, muted: bool) -> u16 {
        if muted {
            return 0;
        }
        let clamped = u32::from(volume_percent.min(100));
        ((clamped * u32::from(u16::MAX)) / 100) as u16
    }

    #[cfg(feature = "native-librespot")]
    async fn ensure_runtime(&mut self, track_id: Option<&str>) -> Result<&LibrespotRuntime> {
        let needs_rebuild = match &self.runtime {
            Some(rt) => rt.session.is_invalid() || rt.player.is_invalid(),
            None => true,
        };

        if needs_rebuild {
            let token = self.access_token.clone().ok_or_else(|| {
                SourcetifyError::AudioKeyDrmBlocked {
                    track_id: track_id.map(str::to_owned),
                    reason: "No OAuth access token configured for native librespot session; falling back to Spotify Connect"
                        .into(),
                }
            })?;

            use librespot::core::{
                authentication::Credentials, config::SessionConfig, session::Session,
            };
            use librespot::playback::{
                audio_backend,
                config::{AudioFormat, PlayerConfig},
                mixer::{Mixer, MixerConfig, softmixer::SoftMixer},
                player::Player,
            };

            let session = Session::new(SessionConfig::default(), None);
            let creds = Credentials::with_access_token(token);
            session
                .connect(creds, false)
                .await
                .map_err(|err| classify_librespot_error(track_id, &err.to_string()))?;

            let mixer = Arc::new(
                SoftMixer::open(MixerConfig::default())
                    .map_err(|err| SourcetifyError::Audio(err.to_string()))?,
            );
            mixer.set_volume(Self::volume_u16(self.volume_percent, self.muted));

            let sink_builder =
                audio_backend::find(Some(String::from("rodio"))).ok_or_else(|| {
                    SourcetifyError::BackendUnavailable(
                        "librespot rodio audio backend unavailable".into(),
                    )
                })?;

            let device_name = self.config.wasapi.output_device.clone();
            let player_config = PlayerConfig {
                bitrate: Self::to_librespot_bitrate(self.config.quality),
                normalisation: self.config.volume_normalization,
                ..PlayerConfig::default()
            };

            let player = Player::new(
                player_config,
                session.clone(),
                mixer.get_soft_volume(),
                move || sink_builder(device_name, AudioFormat::default()),
            );

            self.runtime = Some(LibrespotRuntime {
                session,
                player,
                mixer,
            });
        }

        self.runtime
            .as_ref()
            .ok_or_else(|| SourcetifyError::Internal("Missing librespot runtime".into()))
    }
}

#[async_trait]
impl NativePlaybackAdapter for LibrespotBackend {
    fn is_compiled(&self) -> bool {
        cfg!(feature = "native-librespot")
    }

    fn capabilities(&self) -> NativeBackendCapabilities {
        NativeBackendCapabilities {
            compiled: cfg!(feature = "native-librespot"),
            supports_wasapi_device_selection: cfg!(feature = "native-librespot"),
            supports_volume_normalization: cfg!(feature = "native-librespot"),
            max_quality: AudioQuality::High320,
        }
    }

    fn set_access_token(&mut self, token: Option<String>) {
        if self.access_token != token {
            self.access_token = token;
            #[cfg(feature = "native-librespot")]
            {
                self.runtime = None;
            }
        }
    }

    async fn configure(&mut self, config: &LibrespotConfig) -> Result<()> {
        self.config = config.clone();
        self.volume_percent = config.initial_volume_percent.min(100);
        #[cfg(feature = "native-librespot")]
        {
            self.runtime = None;
        }
        Ok(())
    }

    #[cfg(feature = "native-librespot")]
    async fn load_and_play(&mut self, track: &Track, position_ms: u64) -> Result<()> {
        if self.config.quality == AudioQuality::LosslessFlac {
            return Err(SourcetifyError::AudioKeyDrmBlocked {
                track_id: Some(track.id.clone()),
                reason: "Lossless FLAC requires PlayPlay DRM; falling back to Spotify Connect"
                    .into(),
            });
        }

        let uri = librespot::core::SpotifyUri::from_uri(&track.uri)
            .map_err(|err| SourcetifyError::Audio(format!("Invalid Spotify track URI: {err}")))?;
        let pos_u32 = u32::try_from(position_ms).unwrap_or(u32::MAX);

        let rt = self.ensure_runtime(Some(&track.id)).await?;
        rt.player.load(uri, true, pos_u32);

        self.active_track = Some(track.clone());
        self.position_ms = position_ms;
        self.is_playing = true;
        Ok(())
    }

    #[cfg(not(feature = "native-librespot"))]
    async fn load_and_play(&mut self, _track: &Track, _position_ms: u64) -> Result<()> {
        Err(SourcetifyError::BackendUnavailable(
            "native-librespot Cargo feature is disabled".into(),
        ))
    }

    #[cfg(feature = "native-librespot")]
    async fn pause(&mut self) -> Result<()> {
        if let Some(ref rt) = self.runtime {
            rt.player.pause();
        }
        self.is_playing = false;
        Ok(())
    }

    #[cfg(not(feature = "native-librespot"))]
    async fn pause(&mut self) -> Result<()> {
        Err(SourcetifyError::BackendUnavailable(
            "native-librespot Cargo feature is disabled".into(),
        ))
    }

    #[cfg(feature = "native-librespot")]
    async fn resume(&mut self) -> Result<()> {
        if self.active_track.is_none() {
            return Err(SourcetifyError::Audio("No active native track".into()));
        }
        if let Some(ref rt) = self.runtime {
            rt.player.play();
        }
        self.is_playing = true;
        Ok(())
    }

    #[cfg(not(feature = "native-librespot"))]
    async fn resume(&mut self) -> Result<()> {
        Err(SourcetifyError::BackendUnavailable(
            "native-librespot Cargo feature is disabled".into(),
        ))
    }

    #[cfg(feature = "native-librespot")]
    async fn seek(&mut self, position_ms: u64) -> Result<()> {
        if let Some(ref rt) = self.runtime {
            let pos_u32 = u32::try_from(position_ms).unwrap_or(u32::MAX);
            rt.player.seek(pos_u32);
        }
        self.position_ms = position_ms;
        Ok(())
    }

    #[cfg(not(feature = "native-librespot"))]
    async fn seek(&mut self, _position_ms: u64) -> Result<()> {
        Err(SourcetifyError::BackendUnavailable(
            "native-librespot Cargo feature is disabled".into(),
        ))
    }

    async fn set_volume(&mut self, volume_percent: u8, muted: bool) -> Result<()> {
        self.volume_percent = volume_percent.min(100);
        self.muted = muted;
        #[cfg(feature = "native-librespot")]
        if let Some(ref rt) = self.runtime {
            use librespot::playback::mixer::Mixer;
            rt.mixer
                .set_volume(Self::volume_u16(self.volume_percent, self.muted));
        }
        Ok(())
    }

    async fn set_quality(&mut self, quality: AudioQuality) -> Result<()> {
        self.config.quality = quality;
        Ok(())
    }

    async fn stop(&mut self) -> Result<()> {
        #[cfg(feature = "native-librespot")]
        if let Some(ref rt) = self.runtime {
            rt.player.stop();
        }
        self.is_playing = false;
        self.active_track = None;
        self.position_ms = 0;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_drm_errors_explicitly() {
        let err1 = classify_librespot_error(Some("t1"), "AudioKey timeout / PlayPlay required");
        assert!(matches!(
            err1,
            SourcetifyError::AudioKeyDrmBlocked {
                track_id: Some(ref id),
                ..
            } if id == "t1"
        ));

        let err2 = classify_librespot_error(Some("t2"), "DRM channel error");
        assert!(err2.is_drm_blocked());

        let err3 = classify_librespot_error(None, "WASAPI endpoint disconnected");
        assert!(matches!(err3, SourcetifyError::Audio(_)));
    }

    #[test]
    fn config_maps_app_settings_wasapi_hooks() {
        let settings = AppSettings {
            audio_quality: AudioQuality::Normal160,
            output_device: Some("Headphones (WASAPI)".into()),
            volume_normalization: false,
            ..AppSettings::default()
        };

        let cfg = LibrespotConfig::from(&settings);
        assert_eq!(cfg.quality, AudioQuality::Normal160);
        assert_eq!(
            cfg.wasapi.output_device.as_deref(),
            Some("Headphones (WASAPI)")
        );
        assert!(!cfg.volume_normalization);
        assert_eq!(cfg.wasapi.driver, NativeAudioDriver::WasapiRodio);
    }

    #[test]
    fn debug_redacts_native_access_token() {
        let mut backend = LibrespotBackend::new(LibrespotConfig::default());
        backend.set_access_token(Some(String::from("super_secret_oauth_token")));
        let rendered = format!("{backend:?}");
        assert!(!rendered.contains("super_secret_oauth_token"));
        assert!(rendered.contains("[REDACTED]"));
    }
}
