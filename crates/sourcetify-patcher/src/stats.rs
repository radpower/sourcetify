use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::config::sourcetify_data_dir;
use crate::fs_util::{replace_file_atomic, unique_tmp_path};
use crate::{PatcherError, Result};

const MAX_RECENT_PLAYS: usize = 500;
const DEDUP_WINDOW_SECS: u64 = 90;

/// Single local track play entry stored privately on disk.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrackPlay {
    pub title: String,
    pub artist: String,
    pub played_at_epoch_secs: u64,
}

/// Aggregated local listening statistics returned to the Sourcetify Studio UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ListeningStats {
    pub total_plays: u64,
    pub plays_today: u64,
    pub current_title: Option<String>,
    pub current_artist: Option<String>,
    pub top_artists: Vec<(String, u32)>,
    pub top_tracks: Vec<(String, u32)>,
    pub recent: Vec<TrackPlay>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct StoredStats {
    total_plays: u64,
    recent: Vec<TrackPlay>,
}

/// Returns `%LOCALAPPDATA%\Sourcetify\stats.json`.
pub fn default_stats_path() -> Result<PathBuf> {
    Ok(sourcetify_data_dir()?.join("stats.json"))
}

fn now_epoch_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn read_stored(path: &Path) -> StoredStats {
    if !path.is_file() {
        return StoredStats::default();
    }
    let Ok(raw) = std::fs::read_to_string(path) else {
        return StoredStats::default();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

fn write_stored(path: &Path, stored: &StoredStats) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(stored)
        .map_err(|e| PatcherError::ConfigError(format!("failed to serialize stats: {e}")))?;
    let tmp = unique_tmp_path(path, "stats");
    if let Err(err) = std::fs::write(&tmp, json.as_bytes()) {
        let _ = std::fs::remove_file(&tmp);
        return Err(err.into());
    }
    replace_file_atomic(&tmp, path)?;
    Ok(())
}

/// Records a track play locally, deduplicating repeated reports of the same track within 90s.
pub fn record_track_play(path: &Path, title: &str, artist: &str) -> Result<bool> {
    let clean_title = title.trim();
    if clean_title.is_empty() {
        return Ok(false);
    }
    let clean_artist = artist.trim();
    let now = now_epoch_secs();
    let mut stored = read_stored(path);

    if let Some(last) = stored.recent.last()
        && last.title.eq_ignore_ascii_case(clean_title)
        && last.artist.eq_ignore_ascii_case(clean_artist)
        && now.saturating_sub(last.played_at_epoch_secs) < DEDUP_WINDOW_SECS
    {
        return Ok(false);
    }

    stored.total_plays = stored.total_plays.saturating_add(1);
    stored.recent.push(TrackPlay {
        title: clean_title.chars().take(120).collect(),
        artist: clean_artist.chars().take(120).collect(),
        played_at_epoch_secs: now,
    });
    if stored.recent.len() > MAX_RECENT_PLAYS {
        let drop_n = stored.recent.len() - MAX_RECENT_PLAYS;
        stored.recent.drain(0..drop_n);
    }

    write_stored(path, &stored)?;
    Ok(true)
}

/// Loads aggregated private listening stats from `path`.
#[must_use]
pub fn load_listening_stats(path: &Path) -> ListeningStats {
    let stored = read_stored(path);
    let now = now_epoch_secs();
    let day_start = now - (now % 86_400);

    let mut artist_counts: HashMap<String, u32> = HashMap::new();
    let mut track_counts: HashMap<String, u32> = HashMap::new();
    let mut plays_today = 0u64;

    for play in &stored.recent {
        if play.played_at_epoch_secs >= day_start {
            plays_today = plays_today.saturating_add(1);
        }
        if !play.artist.is_empty() {
            *artist_counts.entry(play.artist.clone()).or_insert(0) += 1;
        }
        let key = if play.artist.is_empty() {
            play.title.clone()
        } else {
            format!("{} — {}", play.title, play.artist)
        };
        *track_counts.entry(key).or_insert(0) += 1;
    }

    let mut top_artists: Vec<(String, u32)> = artist_counts.into_iter().collect();
    top_artists.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    top_artists.truncate(5);

    let mut top_tracks: Vec<(String, u32)> = track_counts.into_iter().collect();
    top_tracks.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    top_tracks.truncate(5);

    let last = stored.recent.last();
    let mut recent_desc = stored.recent.clone();
    recent_desc.reverse();
    recent_desc.truncate(12);

    ListeningStats {
        total_plays: stored.total_plays,
        plays_today,
        current_title: last.map(|l| l.title.clone()),
        current_artist: last.map(|l| l.artist.clone()),
        top_artists,
        top_tracks,
        recent: recent_desc,
    }
}

/// Clears all local listening history at `path`.
pub fn clear_listening_stats(path: &Path) -> Result<()> {
    if path.exists() {
        std::fs::remove_file(path)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_deduplicates_aggregates_and_clears_stats() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("stats.json");

        assert!(record_track_play(&path, "Song A", "Artist 1").expect("record 1"));
        // Duplicate within 90s is ignored.
        assert!(!record_track_play(&path, "Song A", "Artist 1").expect("dedup"));
        assert!(record_track_play(&path, "Song B", "Artist 1").expect("record 2"));
        assert!(record_track_play(&path, "Song C", "Artist 2").expect("record 3"));

        let stats = load_listening_stats(&path);
        assert_eq!(stats.total_plays, 3);
        assert_eq!(stats.plays_today, 3);
        assert_eq!(stats.top_artists[0].0, "Artist 1");
        assert_eq!(stats.top_artists[0].1, 2);
        assert_eq!(stats.current_title.as_deref(), Some("Song C"));

        clear_listening_stats(&path).expect("clear");
        assert_eq!(load_listening_stats(&path).total_plays, 0);
    }
}
