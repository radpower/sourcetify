use std::collections::VecDeque;
use std::time::Instant;

use chrono::Utc;
use rand::Rng;
use rand::seq::SliceRandom;
use sourcetify_core::{
    AudioBackendKind, AudioQuality, DeviceInfo, PlaybackState, RepeatMode, Result, SourcetifyError,
    Track,
};

/// Pressing "previous" past this elapsed position restarts the active track at 0 ms.
pub const PREVIOUS_RESTART_THRESHOLD_MS: u64 = 3_000;

/// Maximum number of recently played tracks retained for backwards navigation.
pub const MAX_HISTORY_LEN: usize = 200;

/// Computes a smooth 120fps playback position in milliseconds from a [`PlaybackState`]
/// snapshot and a caller-supplied UTC epoch timestamp (`now_epoch_ms`).
///
/// When `state.is_playing` is `false` or `state.sampled_at_ms <= 0`, the stored
/// `progress_ms` is returned without advancing. Results are clamped to `duration_ms`
/// whenever `duration_ms > 0`.
#[must_use]
pub fn interpolate_position_ms(state: &PlaybackState, now_epoch_ms: i64) -> u64 {
    let clamp = |pos: u64| -> u64 {
        if state.duration_ms > 0 {
            pos.min(state.duration_ms)
        } else {
            pos
        }
    };

    if !state.is_playing || state.sampled_at_ms <= 0 {
        return clamp(state.progress_ms);
    }

    let elapsed_ms = now_epoch_ms.saturating_sub(state.sampled_at_ms).max(0) as u64;
    clamp(state.progress_ms.saturating_add(elapsed_ms))
}

/// Thread-safe snapshot holding the latest [`PlaybackState`] and monotonic sampling instant.
#[derive(Debug, Clone, Default)]
pub struct PlaybackSnapshot {
    state: PlaybackState,
    sampled_instant: Option<Instant>,
}

impl PlaybackSnapshot {
    /// Creates a new snapshot initialized with a preferred backend and quality.
    #[must_use]
    pub fn new(backend: AudioBackendKind, quality: AudioQuality) -> Self {
        let state = PlaybackState {
            backend,
            quality,
            ..PlaybackState::default()
        };
        Self {
            state,
            sampled_instant: None,
        }
    }

    /// Returns a cloned [`PlaybackState`] with `sampled_at_ms` stamped when active.
    #[must_use]
    pub fn state(&self) -> PlaybackState {
        self.state.clone()
    }

    /// Updates the snapshot and stamps both `sampled_at_ms` and monotonic `Instant`.
    pub fn update(&mut self, mut next: PlaybackState) {
        let now_ms = Utc::now().timestamp_millis();
        if next.sampled_at_ms <= 0 {
            next.sampled_at_ms = now_ms;
        }
        self.sampled_instant = if next.is_playing {
            Some(Instant::now())
        } else {
            None
        };
        self.state = next;
    }

    /// Computes locally interpolated playback progress (ms) using monotonic clock delta
    /// when available, falling back to `sampled_at_ms` epoch math.
    #[must_use]
    pub fn interpolated_position_ms(&self) -> u64 {
        if !self.state.is_playing {
            return interpolate_position_ms(&self.state, Utc::now().timestamp_millis());
        }

        if let Some(sampled_at) = self.sampled_instant {
            let elapsed_ms = sampled_at.elapsed().as_millis().min(u128::from(u64::MAX)) as u64;
            let raw = self.state.progress_ms.saturating_add(elapsed_ms);
            return if self.state.duration_ms > 0 {
                raw.min(self.state.duration_ms)
            } else {
                raw
            };
        }

        interpolate_position_ms(&self.state, Utc::now().timestamp_millis())
    }
}

/// Outcome of advancing to the next track in [`QueueState`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NextOutcome {
    /// Play this track from `0` ms.
    Track(Box<Track>),
    /// Playback reached the end of the queue/context with `RepeatMode::Off`.
    EndOfQueue,
}

/// Outcome of stepping backward in [`QueueState`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PreviousOutcome {
    /// Restart the active track from `0` ms (past threshold or at start of context).
    RestartTrack(Box<Track>),
    /// Switch to the previous track from history or context.
    Track(Box<Track>),
    /// No track is active or available in history.
    Noop,
}

/// In-memory queue, history, shuffle, and repeat state machine.
#[derive(Debug, Clone, Default)]
pub struct QueueState {
    context_tracks: Vec<Track>,
    play_order: Vec<usize>,
    order_cursor: Option<usize>,
    user_queue: VecDeque<Track>,
    history: Vec<Track>,
    current_track: Option<Track>,
    current_from_user_queue: bool,
    context_uri: Option<String>,
    shuffle: bool,
    repeat: RepeatMode,
}

impl QueueState {
    /// Creates an empty queue state machine.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the currently active track, if any.
    #[must_use]
    pub fn current_track(&self) -> Option<&Track> {
        self.current_track.as_ref()
    }

    /// Returns the active context URI, if any.
    #[must_use]
    pub fn context_uri(&self) -> Option<&str> {
        self.context_uri.as_deref()
    }

    /// Updates the active context URI (for example when starting Connect context playback).
    pub fn set_context_uri(&mut self, context_uri: Option<String>) {
        self.context_uri = context_uri;
    }

    /// Returns `true` if shuffle mode is enabled.
    #[must_use]
    pub const fn shuffle(&self) -> bool {
        self.shuffle
    }

    /// Returns the active [`RepeatMode`].
    #[must_use]
    pub const fn repeat(&self) -> RepeatMode {
        self.repeat
    }

    /// Returns a slice of previously played tracks (oldest to newest).
    #[must_use]
    pub fn history(&self) -> &[Track] {
        &self.history
    }

    /// Starts playing a single track, replacing the active context.
    pub fn play_track(&mut self, track: Track, context_uri: Option<String>) {
        self.push_current_to_history();
        self.context_tracks = vec![track.clone()];
        self.play_order = vec![0];
        self.order_cursor = Some(0);
        self.current_track = Some(track);
        self.current_from_user_queue = false;
        self.context_uri = context_uri;
    }

    /// Starts playing a list of tracks at `start_index`, honoring the current shuffle setting.
    pub fn play_tracks(
        &mut self,
        tracks: Vec<Track>,
        start_index: usize,
        context_uri: Option<String>,
    ) -> Result<()> {
        let mut rng = rand::thread_rng();
        self.play_tracks_with_rng(tracks, start_index, context_uri, &mut rng)
    }

    /// Starts playing a list of tracks using an explicit RNG (useful for deterministic tests).
    pub fn play_tracks_with_rng<R: Rng + ?Sized>(
        &mut self,
        tracks: Vec<Track>,
        start_index: usize,
        context_uri: Option<String>,
        rng: &mut R,
    ) -> Result<()> {
        if tracks.is_empty() {
            return Err(SourcetifyError::Config(
                "Cannot start playback with an empty track list".into(),
            ));
        }
        if start_index >= tracks.len() {
            return Err(SourcetifyError::Config(format!(
                "Track start_index {start_index} out of bounds for {} tracks",
                tracks.len()
            )));
        }

        self.push_current_to_history();
        self.context_tracks = tracks;
        self.context_uri = context_uri;
        self.current_from_user_queue = false;
        self.rebuild_order(Some(start_index), rng);
        self.current_track = self.order_cursor.and_then(|c| {
            self.play_order
                .get(c)
                .and_then(|&idx| self.context_tracks.get(idx))
                .cloned()
        });
        Ok(())
    }

    /// Appends a track to the explicit "Up Next" user queue.
    pub fn add_to_queue(&mut self, track: Track) {
        self.user_queue.push_back(track);
    }

    /// Enables or disables shuffle while keeping the currently playing context track intact.
    pub fn set_shuffle(&mut self, enabled: bool) {
        let mut rng = rand::thread_rng();
        self.set_shuffle_with_rng(enabled, &mut rng);
    }

    /// Enables or disables shuffle using an explicit RNG (useful for deterministic tests).
    pub fn set_shuffle_with_rng<R: Rng + ?Sized>(&mut self, enabled: bool, rng: &mut R) {
        if self.shuffle == enabled {
            return;
        }
        self.shuffle = enabled;
        if self.context_tracks.is_empty() {
            return;
        }

        let current_context_idx = self
            .order_cursor
            .and_then(|cursor| self.play_order.get(cursor).copied());
        self.rebuild_order(current_context_idx, rng);
    }

    /// Sets the repeat mode (`Off`, `Context`, or `Track`).
    pub fn set_repeat(&mut self, mode: RepeatMode) {
        self.repeat = mode;
    }

    /// Advances playback to the next track.
    ///
    /// When `auto_ended` is `true` and `repeat == RepeatMode::Track`, the active track
    /// repeats from `0` ms. Manual `next()` (`auto_ended == false`) advances past `RepeatMode::Track`
    /// unless there is no other track available.
    pub fn advance_next(&mut self, auto_ended: bool) -> NextOutcome {
        if auto_ended
            && self.repeat == RepeatMode::Track
            && let Some(track) = self.current_track.clone()
        {
            return NextOutcome::Track(Box::new(track));
        }

        if let Some(queued) = self.user_queue.pop_front() {
            self.push_current_to_history();
            self.current_track = Some(queued.clone());
            self.current_from_user_queue = true;
            return NextOutcome::Track(Box::new(queued));
        }

        if self.play_order.is_empty() {
            self.push_current_to_history();
            self.current_track = None;
            self.current_from_user_queue = false;
            return NextOutcome::EndOfQueue;
        }

        let next_cursor = match self.order_cursor {
            Some(cursor) if cursor + 1 < self.play_order.len() => Some(cursor + 1),
            Some(_) if self.repeat == RepeatMode::Context => Some(0),
            None if !self.play_order.is_empty() => Some(0),
            _ => None,
        };

        if let Some(cursor) = next_cursor {
            self.push_current_to_history();
            self.order_cursor = Some(cursor);
            self.current_from_user_queue = false;
            let track = self.context_tracks[self.play_order[cursor]].clone();
            self.current_track = Some(track.clone());
            return NextOutcome::Track(Box::new(track));
        }

        if self.repeat == RepeatMode::Track
            && !auto_ended
            && let Some(track) = self.current_track.clone()
        {
            return NextOutcome::Track(Box::new(track));
        }

        self.push_current_to_history();
        self.order_cursor = None;
        self.current_track = None;
        self.current_from_user_queue = false;
        NextOutcome::EndOfQueue
    }

    /// Steps backward in playback, restarting the active track if `current_position_ms`
    /// exceeds [`PREVIOUS_RESTART_THRESHOLD_MS`].
    pub fn step_previous(&mut self, current_position_ms: u64) -> PreviousOutcome {
        if current_position_ms > PREVIOUS_RESTART_THRESHOLD_MS
            && let Some(track) = self.current_track.clone()
        {
            return PreviousOutcome::RestartTrack(Box::new(track));
        }

        if !self.current_from_user_queue
            && let Some(cursor) = self.order_cursor
        {
            if cursor > 0 {
                let prev_cursor = cursor - 1;
                self.order_cursor = Some(prev_cursor);
                let track = self.context_tracks[self.play_order[prev_cursor]].clone();
                if self.history.last().is_some_and(|h| h.id == track.id) {
                    self.history.pop();
                }
                self.current_track = Some(track.clone());
                self.current_from_user_queue = false;
                return PreviousOutcome::Track(Box::new(track));
            } else if self.repeat == RepeatMode::Context && self.play_order.len() > 1 {
                let last_cursor = self.play_order.len() - 1;
                self.order_cursor = Some(last_cursor);
                let track = self.context_tracks[self.play_order[last_cursor]].clone();
                if self.history.last().is_some_and(|h| h.id == track.id) {
                    self.history.pop();
                }
                self.current_track = Some(track.clone());
                self.current_from_user_queue = false;
                return PreviousOutcome::Track(Box::new(track));
            }
        }

        if let Some(prev) = self.history.pop() {
            self.current_track = Some(prev.clone());
            self.current_from_user_queue = false;
            return PreviousOutcome::Track(Box::new(prev));
        }

        if let Some(track) = self.current_track.clone() {
            return PreviousOutcome::RestartTrack(Box::new(track));
        }

        PreviousOutcome::Noop
    }

    /// Returns the ordered upcoming queue (`user_queue` followed by remaining context tracks).
    #[must_use]
    pub fn upcoming_tracks(&self) -> Vec<Track> {
        let mut upcoming: Vec<Track> = self.user_queue.iter().cloned().collect();
        if self.play_order.is_empty() {
            return upcoming;
        }

        let start = match self.order_cursor {
            Some(cursor) => cursor + 1,
            None => 0,
        };

        for &idx in self.play_order.iter().skip(start) {
            if let Some(track) = self.context_tracks.get(idx) {
                upcoming.push(track.clone());
            }
        }

        if self.repeat == RepeatMode::Context
            && let Some(cursor) = self.order_cursor
        {
            for &idx in self.play_order.iter().take(cursor) {
                if let Some(track) = self.context_tracks.get(idx) {
                    upcoming.push(track.clone());
                }
            }
        }

        upcoming
    }

    /// Reconciles local queue metadata when remote Spotify Connect state changes externally.
    pub fn sync_external_state(
        &mut self,
        track: Option<Track>,
        context_uri: Option<String>,
        shuffle: bool,
        repeat: RepeatMode,
    ) {
        self.shuffle = shuffle;
        self.repeat = repeat;
        if context_uri.is_some() {
            self.context_uri = context_uri;
        }
        if let Some(remote_track) = track {
            let changed = self
                .current_track
                .as_ref()
                .is_none_or(|cur| cur.id != remote_track.id);
            if changed {
                self.push_current_to_history();
                if let Some(pos) = self
                    .play_order
                    .iter()
                    .position(|&idx| self.context_tracks[idx].id == remote_track.id)
                {
                    self.order_cursor = Some(pos);
                    self.current_from_user_queue = false;
                }
                self.current_track = Some(remote_track);
            }
        }
    }

    fn push_current_to_history(&mut self) {
        if let Some(track) = self.current_track.take() {
            if self.history.len() >= MAX_HISTORY_LEN {
                self.history.remove(0);
            }
            self.history.push(track);
        }
    }

    fn rebuild_order<R: Rng + ?Sized>(&mut self, anchor_idx: Option<usize>, rng: &mut R) {
        let len = self.context_tracks.len();
        if len == 0 {
            self.play_order.clear();
            self.order_cursor = None;
            return;
        }

        if !self.shuffle {
            self.play_order = (0..len).collect();
            self.order_cursor = anchor_idx.filter(|&idx| idx < len);
            return;
        }

        let mut indices: Vec<usize> = (0..len).collect();
        if let Some(anchor) = anchor_idx.filter(|&idx| idx < len) {
            indices.retain(|&idx| idx != anchor);
            indices.shuffle(rng);
            let mut order = Vec::with_capacity(len);
            order.push(anchor);
            order.extend(indices);
            self.play_order = order;
            self.order_cursor = Some(0);
        } else {
            indices.shuffle(rng);
            self.play_order = indices;
            self.order_cursor = Some(0);
        }
    }
}

/// Builds a [`PlaybackState`] snapshot from the queue state and runtime metadata.
#[must_use]
pub fn build_playback_state(
    queue: &QueueState,
    is_playing: bool,
    progress_ms: u64,
    volume_percent: u8,
    muted: bool,
    active_device: Option<DeviceInfo>,
    backend: AudioBackendKind,
    quality: AudioQuality,
) -> PlaybackState {
    let current_track = queue.current_track().cloned();
    let duration_ms = current_track.as_ref().map_or(0, |t| t.duration_ms);
    PlaybackState {
        is_playing: is_playing && current_track.is_some(),
        current_track,
        progress_ms: if duration_ms > 0 {
            progress_ms.min(duration_ms)
        } else {
            progress_ms
        },
        duration_ms,
        shuffle: queue.shuffle(),
        repeat: queue.repeat(),
        volume_percent: volume_percent.min(100),
        muted,
        active_device,
        backend,
        quality,
        context_uri: queue.context_uri().map(str::to_owned),
        sampled_at_ms: Utc::now().timestamp_millis(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    fn sample_track(id: &str, duration_ms: u64) -> Track {
        Track {
            id: id.into(),
            uri: format!("spotify:track:{id}"),
            name: format!("Track {id}"),
            artists: vec![],
            album: None,
            duration_ms,
            track_number: 1,
            disc_number: 1,
            explicit: false,
            is_playable: true,
            is_local: false,
            popularity: None,
            added_at: None,
        }
    }

    #[test]
    fn interpolate_position_advances_when_playing_and_clamps() {
        let state = PlaybackState {
            is_playing: true,
            progress_ms: 10_000,
            duration_ms: 25_000,
            sampled_at_ms: 1_000_000,
            ..PlaybackState::default()
        };

        assert_eq!(interpolate_position_ms(&state, 1_000_000), 10_000);
        assert_eq!(interpolate_position_ms(&state, 1_005_500), 15_500);
        assert_eq!(interpolate_position_ms(&state, 1_030_000), 25_000);
        // Clock skew backwards must never underflow
        assert_eq!(interpolate_position_ms(&state, 999_000), 10_000);
    }

    #[test]
    fn interpolate_position_freezes_when_paused_or_unsampled() {
        let paused = PlaybackState {
            is_playing: false,
            progress_ms: 12_345,
            duration_ms: 60_000,
            sampled_at_ms: 1_000_000,
            ..PlaybackState::default()
        };
        assert_eq!(interpolate_position_ms(&paused, 1_050_000), 12_345);

        let unsampled = PlaybackState {
            is_playing: true,
            progress_ms: 4_000,
            duration_ms: 60_000,
            sampled_at_ms: 0,
            ..PlaybackState::default()
        };
        assert_eq!(interpolate_position_ms(&unsampled, 1_050_000), 4_000);
    }

    #[test]
    fn queue_priority_before_context_and_history_previous() {
        let mut q = QueueState::new();
        let t1 = sample_track("1", 180_000);
        let t2 = sample_track("2", 180_000);
        let t3 = sample_track("3", 180_000);
        let queued = sample_track("q1", 150_000);

        q.play_tracks(vec![t1.clone(), t2.clone(), t3.clone()], 0, None)
            .expect("play tracks");
        q.add_to_queue(queued.clone());

        assert_eq!(
            q.upcoming_tracks()
                .iter()
                .map(|t| t.id.as_str())
                .collect::<Vec<_>>(),
            vec!["q1", "2", "3"]
        );

        // Next plays queued track first without skipping t2
        assert_eq!(
            q.advance_next(false),
            NextOutcome::Track(Box::new(queued.clone()))
        );
        assert_eq!(
            q.advance_next(false),
            NextOutcome::Track(Box::new(t2.clone()))
        );
        assert_eq!(
            q.advance_next(false),
            NextOutcome::Track(Box::new(t3.clone()))
        );
        assert_eq!(q.advance_next(false), NextOutcome::EndOfQueue);

        // Previous restarts if past 3000ms threshold
        q.play_tracks(vec![t1.clone(), t2.clone()], 1, None)
            .expect("play tracks");
        assert_eq!(
            q.step_previous(4_500),
            PreviousOutcome::RestartTrack(Box::new(t2.clone()))
        );
        // Within <= 3000ms steps back to t1
        assert_eq!(q.step_previous(1_500), PreviousOutcome::Track(Box::new(t1)));
    }

    #[test]
    fn repeat_context_and_repeat_track_semantics() {
        let mut q = QueueState::new();
        let t1 = sample_track("1", 100_000);
        let t2 = sample_track("2", 100_000);

        q.play_tracks(vec![t1.clone(), t2.clone()], 0, None)
            .expect("play tracks");

        // RepeatMode::Track repeats on natural end, advances on manual skip
        q.set_repeat(RepeatMode::Track);
        assert_eq!(
            q.advance_next(true),
            NextOutcome::Track(Box::new(t1.clone()))
        );
        assert_eq!(
            q.advance_next(false),
            NextOutcome::Track(Box::new(t2.clone()))
        );

        // RepeatMode::Context wraps forward and backward
        q.set_repeat(RepeatMode::Context);
        assert_eq!(
            q.advance_next(true),
            NextOutcome::Track(Box::new(t1.clone()))
        );
        assert_eq!(q.step_previous(500), PreviousOutcome::Track(Box::new(t2)));
    }

    #[test]
    fn shuffle_preserves_anchor_and_all_tracks() {
        let mut q = QueueState::new();
        let tracks: Vec<Track> = (0..8)
            .map(|i| sample_track(&i.to_string(), 120_000))
            .collect();
        let mut rng = StdRng::seed_from_u64(42);

        q.set_shuffle_with_rng(true, &mut rng);
        q.play_tracks_with_rng(tracks.clone(), 3, None, &mut rng)
            .expect("play shuffled");

        // Selected start_index (track 3) must always start first
        assert_eq!(q.current_track().map(|t| t.id.as_str()), Some("3"));

        let mut seen = vec!["3".to_owned()];
        while let NextOutcome::Track(next) = q.advance_next(true) {
            seen.push(next.id);
        }
        assert_eq!(seen.len(), 8);
        seen.sort();
        assert_eq!(seen, vec!["0", "1", "2", "3", "4", "5", "6", "7"]);

        // Disabling shuffle restores linear context order anchored at current track
        q.play_tracks_with_rng(tracks, 5, None, &mut rng)
            .expect("play shuffled");
        q.set_shuffle_with_rng(false, &mut rng);
        assert_eq!(q.current_track().map(|t| t.id.as_str()), Some("5"));
        assert_eq!(
            q.advance_next(false),
            NextOutcome::Track(Box::new(sample_track("6", 120_000)))
        );
    }
}
