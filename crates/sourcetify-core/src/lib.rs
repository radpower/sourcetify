//! Core domain contracts, non-blocking UI/runtime channels, error types, and
//! asynchronous backend traits for **Sourcetify**.

pub mod error;
pub mod events;
pub mod models;
pub mod traits;

pub use error::{Result, SourcetifyError};
pub use events::{
    CORE_EVENT_CHANNEL_CAPACITY, CoreEvent, FRAME_BUDGET_MS, NotificationLevel,
    UI_COMMAND_CHANNEL_CAPACITY, UiCommand, create_core_channels, try_send_command,
};
pub use models::{
    Album, AlbumSummary, AppSettings, Artist, ArtistSummary, AudioBackendKind, AudioQuality,
    AuthTokens, CachedArtwork, DeviceInfo, DeviceType, ImageAsset, Paginated, PkceChallenge,
    PlaybackState, Playlist, RepeatMode, SearchResults, ThemeId, Track, UpdateInfo, UpdateStatus,
    UserProfile,
};
pub use traits::{AudioEngine, AuthProvider, CacheStore, SpotifyApi};

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Duration, Utc};

    #[test]
    fn error_helpers_and_from_io() {
        let drm = SourcetifyError::AudioKeyDrmBlocked {
            track_id: Some("track123".into()),
            reason: "PlayPlay required".into(),
        };
        assert!(drm.is_drm_blocked());
        assert!(!drm.is_retryable());

        let rate = SourcetifyError::RateLimited {
            retry_after_secs: 5,
        };
        assert!(rate.is_retryable());
        assert!(!rate.is_drm_blocked());

        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "missing");
        let converted: SourcetifyError = io_err.into();
        assert!(matches!(converted, SourcetifyError::Io(_)));
    }

    #[test]
    fn track_and_profile_display_helpers() {
        let track = Track {
            id: "t1".into(),
            uri: "spotify:track:t1".into(),
            name: "Midnight Rust".into(),
            artists: vec![
                ArtistSummary {
                    id: "a1".into(),
                    uri: "spotify:artist:a1".into(),
                    name: "Ferris".into(),
                },
                ArtistSummary {
                    id: "a2".into(),
                    uri: "spotify:artist:a2".into(),
                    name: "Crab".into(),
                },
            ],
            album: Some(AlbumSummary {
                id: "al1".into(),
                uri: "spotify:album:al1".into(),
                name: "Zero Cost".into(),
                images: vec![ImageAsset {
                    url: "https://example.com/art.jpg".into(),
                    width: Some(640),
                    height: Some(640),
                }],
                release_date: Some("2025-01-01".into()),
                artists: vec![],
            }),
            duration_ms: 210_000,
            track_number: 1,
            disc_number: 1,
            explicit: false,
            is_playable: true,
            is_local: false,
            popularity: Some(90),
            added_at: None,
        };

        assert_eq!(track.artists_display(), "Ferris, Crab");
        assert_eq!(track.primary_artist_name(), "Ferris");
        assert_eq!(track.artwork_url(), Some("https://example.com/art.jpg"));

        let profile = UserProfile {
            id: "u1".into(),
            display_name: None,
            email: None,
            country: Some("US".into()),
            product: Some("Premium".into()),
            images: vec![],
            uri: "spotify:user:u1".into(),
        };
        assert!(profile.is_premium());
        assert_eq!(profile.display_label(), "u1");
    }

    #[test]
    fn auth_tokens_expiry_leeway() {
        let fresh = AuthTokens {
            access_token: "abc".into(),
            refresh_token: Some("def".into()),
            token_type: "Bearer".into(),
            expires_at: Utc::now() + Duration::seconds(120),
            scope: vec!["streaming".into()],
        };
        assert!(!fresh.is_expired(30));
        assert!(fresh.is_expired(180));
    }

    #[test]
    fn playback_state_and_settings_serde_roundtrip() {
        let settings = AppSettings::default();
        let json = serde_json::to_string(&settings).expect("serialize settings");
        let parsed: AppSettings = serde_json::from_str(&json).expect("deserialize settings");
        assert_eq!(settings, parsed);
        assert_eq!(RepeatMode::Off.next(), RepeatMode::Context);
        assert_eq!(RepeatMode::Context.next(), RepeatMode::Track);
        assert_eq!(RepeatMode::Track.next(), RepeatMode::Off);
    }

    #[test]
    fn non_blocking_channel_send_and_backpressure() {
        let (tx, mut rx, evt_tx) = create_core_channels();
        let mut evt_rx = evt_tx.subscribe();

        try_send_command(&tx, UiCommand::Pause).expect("send pause command");
        let received = rx.try_recv().expect("receive command");
        assert!(matches!(received, UiCommand::Pause));

        evt_tx
            .send(CoreEvent::CacheCleared)
            .expect("broadcast event");
        let evt = evt_rx.try_recv().expect("receive broadcast event");
        assert!(matches!(evt, CoreEvent::CacheCleared));
    }
}
