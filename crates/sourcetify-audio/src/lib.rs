//! Non-blocking audio engine, playback queue state machine, 120fps clock
//! interpolation, Spotify Connect backend, and optional native `librespot`
//! backend for **Sourcetify**.

pub mod connect_backend;
pub mod engine;
pub mod librespot_backend;
pub mod state;

// Keeps the `vergen <9.1.0` version pin in Cargo.toml marked as used when
// `native-librespot` is enabled (required so `librespot-core 0.8.0` builds).
#[cfg(feature = "native-librespot")]
use vergen as _;

pub use connect_backend::ConnectBackend;
pub use engine::{ConnectPollerHandle, DEMO_URI_PREFIX, SourcetifyAudioEngine, is_demo_uri};
pub use librespot_backend::{
    LibrespotBackend, LibrespotConfig, NativeAudioDriver, NativeBackendCapabilities,
    NativePlaybackAdapter, WasapiConfig, classify_librespot_error,
};
pub use state::{
    MAX_HISTORY_LEN, NextOutcome, PREVIOUS_RESTART_THRESHOLD_MS, PlaybackSnapshot, PreviousOutcome,
    QueueState, build_playback_state, interpolate_position_ms,
};
