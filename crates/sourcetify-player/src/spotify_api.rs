//! Spotify Web API helper & LRCLIB synced lyrics parser.

use serde::{Deserialize, Serialize};
use url::Url;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackItem {
    pub id: String,
    pub uri: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub cover: Option<String>,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaylistSummary {
    pub id: String,
    pub name: String,
    pub cover: Option<String>,
    pub track_count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProfile {
    pub display_name: String,
    pub email: Option<String>,
    pub product: Option<String>,
    pub avatar: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HomeFeed {
    pub profile: UserProfile,
    pub recently_played: Vec<TrackItem>,
    pub top_tracks: Vec<TrackItem>,
    pub playlists: Vec<PlaylistSummary>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LyricLine {
    pub time_ms: u64,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LyricsResult {
    pub synced: bool,
    pub lines: Vec<LyricLine>,
}

fn pick_image(images: Option<&Vec<serde_json::Value>>) -> Option<String> {
    images?
        .first()
        .and_then(|v| v.get("url"))
        .and_then(|v| v.as_str())
        .map(String::from)
}

fn parse_track_value(v: &serde_json::Value) -> Option<TrackItem> {
    let uri = v.get("uri")?.as_str()?.to_string();
    if !uri.starts_with("spotify:track:") {
        return None;
    }
    let id = v.get("id")?.as_str()?.to_string();
    let title = v.get("name")?.as_str()?.to_string();
    let artist = v
        .get("artists")
        .and_then(|a| a.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.get("name").and_then(|n| n.as_str()))
                .collect::<Vec<_>>()
                .join(", ")
        })
        .unwrap_or_default();
    let album_obj = v.get("album");
    let album = album_obj
        .and_then(|a| a.get("name"))
        .and_then(|n| n.as_str())
        .unwrap_or("")
        .to_string();
    let cover = pick_image(
        album_obj
            .and_then(|a| a.get("images"))
            .and_then(|i| i.as_array()),
    );
    let duration_ms = v.get("duration_ms").and_then(|d| d.as_u64()).unwrap_or(0);

    Some(TrackItem {
        id,
        uri,
        title,
        artist,
        album,
        cover,
        duration_ms,
    })
}

async fn get_json(token: &str, url: &str) -> Result<serde_json::Value, String> {
    let resp = reqwest::Client::new()
        .get(url)
        .bearer_auth(token)
        .send()
        .await
        .map_err(|e| format!("Spotify API request failed: {e}"))?;
    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(format!("Spotify API error ({status}): {body}"));
    }
    resp.json::<serde_json::Value>()
        .await
        .map_err(|e| format!("invalid Spotify API JSON: {e}"))
}

pub async fn fetch_home_feed(token: &str) -> Result<HomeFeed, String> {
    let me = get_json(token, "https://api.spotify.com/v1/me").await?;
    let profile = UserProfile {
        display_name: me
            .get("display_name")
            .and_then(|v| v.as_str())
            .unwrap_or("Spotify Listener")
            .to_string(),
        email: me.get("email").and_then(|v| v.as_str()).map(String::from),
        product: me.get("product").and_then(|v| v.as_str()).map(String::from),
        avatar: pick_image(me.get("images").and_then(|i| i.as_array())),
    };

    let recent_json = get_json(
        token,
        "https://api.spotify.com/v1/me/player/recently-played?limit=12",
    )
    .await
    .ok();
    let recently_played = recent_json
        .and_then(|v| v.get("items").and_then(|i| i.as_array()).cloned())
        .map(|items| {
            items
                .iter()
                .filter_map(|it| it.get("track").and_then(parse_track_value))
                .collect()
        })
        .unwrap_or_default();

    let top_json = get_json(token, "https://api.spotify.com/v1/me/top/tracks?limit=12")
        .await
        .ok();
    let top_tracks = top_json
        .and_then(|v| v.get("items").and_then(|i| i.as_array()).cloned())
        .map(|items| items.iter().filter_map(parse_track_value).collect())
        .unwrap_or_default();

    let pl_json = get_json(token, "https://api.spotify.com/v1/me/playlists?limit=24")
        .await
        .ok();
    let playlists = pl_json
        .and_then(|v| v.get("items").and_then(|i| i.as_array()).cloned())
        .map(|items| {
            items
                .iter()
                .filter_map(|p| {
                    Some(PlaylistSummary {
                        id: p.get("id")?.as_str()?.to_string(),
                        name: p.get("name")?.as_str()?.to_string(),
                        cover: pick_image(p.get("images").and_then(|i| i.as_array())),
                        track_count: p
                            .get("tracks")
                            .and_then(|t| t.get("total"))
                            .and_then(|n| n.as_u64())
                            .unwrap_or(0),
                    })
                })
                .collect()
        })
        .unwrap_or_default();

    Ok(HomeFeed {
        profile,
        recently_played,
        top_tracks,
        playlists,
    })
}

pub async fn search_tracks(token: &str, query: &str) -> Result<Vec<TrackItem>, String> {
    let q = query.trim();
    if q.is_empty() {
        return Ok(Vec::new());
    }
    let mut url = Url::parse("https://api.spotify.com/v1/search").map_err(|e| e.to_string())?;
    url.query_pairs_mut()
        .append_pair("q", q)
        .append_pair("type", "track")
        .append_pair("limit", "20");
    let json = get_json(token, url.as_str()).await?;
    Ok(json
        .get("tracks")
        .and_then(|t| t.get("items"))
        .and_then(|i| i.as_array())
        .map(|items| items.iter().filter_map(parse_track_value).collect())
        .unwrap_or_default())
}

pub async fn fetch_liked_tracks(token: &str) -> Result<Vec<TrackItem>, String> {
    let json = get_json(token, "https://api.spotify.com/v1/me/tracks?limit=50").await?;
    Ok(json
        .get("items")
        .and_then(|i| i.as_array())
        .map(|items| {
            items
                .iter()
                .filter_map(|it| it.get("track").and_then(parse_track_value))
                .collect()
        })
        .unwrap_or_default())
}

pub async fn fetch_playlist_tracks(
    token: &str,
    playlist_id: &str,
) -> Result<Vec<TrackItem>, String> {
    let url = format!(
        "https://api.spotify.com/v1/playlists/{}/tracks?limit=50",
        playlist_id.trim()
    );
    let json = get_json(token, &url).await?;
    Ok(json
        .get("items")
        .and_then(|i| i.as_array())
        .map(|items| {
            items
                .iter()
                .filter_map(|it| it.get("track").and_then(parse_track_value))
                .collect()
        })
        .unwrap_or_default())
}

/// Parses `[mm:ss.xx]` or `[mm:ss.xxx]` LRC lines into sorted `LyricLine` entries.
pub fn parse_lrc(raw: &str) -> Vec<LyricLine> {
    let mut lines = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        let Some(after_open) = trimmed.strip_prefix('[') else {
            continue;
        };
        let Some((ts, text)) = after_open.split_once(']') else {
            continue;
        };
        let Some((min_s, sec_s)) = ts.split_once(':') else {
            continue;
        };
        let Ok(mins) = min_s.trim().parse::<u64>() else {
            continue;
        };
        let (whole_s, frac_s) = sec_s.split_once('.').unwrap_or((sec_s, "0"));
        let Ok(secs) = whole_s.trim().parse::<u64>() else {
            continue;
        };
        let frac_ms = match frac_s.trim().len() {
            1 => frac_s.trim().parse::<u64>().unwrap_or(0) * 100,
            2 => frac_s.trim().parse::<u64>().unwrap_or(0) * 10,
            3.. => frac_s.trim()[..3].parse::<u64>().unwrap_or(0),
            _ => 0,
        };
        let time_ms = mins * 60_000 + secs * 1_000 + frac_ms;
        lines.push(LyricLine {
            time_ms,
            text: text.trim().to_string(),
        });
    }
    lines.sort_by_key(|l| l.time_ms);
    lines
}

pub async fn fetch_synced_lyrics(
    title: &str,
    artist: &str,
    duration_sec: u64,
) -> Result<LyricsResult, String> {
    let mut url = Url::parse("https://lrclib.net/api/get").map_err(|e| e.to_string())?;
    url.query_pairs_mut()
        .append_pair("track_name", title.trim())
        .append_pair("artist_name", artist.trim());
    if duration_sec > 0 {
        url.query_pairs_mut()
            .append_pair("duration", &duration_sec.to_string());
    }

    let resp = reqwest::Client::new()
        .get(url)
        .header("User-Agent", "SourcetifyPlayer/0.8.0")
        .send()
        .await
        .map_err(|e| format!("LRCLIB request failed: {e}"))?;

    if !resp.status().is_success() {
        return Ok(LyricsResult {
            synced: false,
            lines: Vec::new(),
        });
    }

    let json: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| format!("invalid LRCLIB JSON: {e}"))?;

    if let Some(synced) = json.get("syncedLyrics").and_then(|v| v.as_str()) {
        let lines = parse_lrc(synced);
        if !lines.is_empty() {
            return Ok(LyricsResult {
                synced: true,
                lines,
            });
        }
    }

    if let Some(plain) = json.get("plainLyrics").and_then(|v| v.as_str()) {
        let lines = plain
            .lines()
            .map(|t| LyricLine {
                time_ms: 0,
                text: t.to_string(),
            })
            .collect();
        return Ok(LyricsResult {
            synced: false,
            lines,
        });
    }

    Ok(LyricsResult {
        synced: false,
        lines: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_lrc_timestamps_and_sorts() {
        let raw = "[00:12.50] First line\n[01:05.125] Chorus line\n[00:03.2] Intro";
        let lines = parse_lrc(raw);
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0].time_ms, 3_200);
        assert_eq!(lines[0].text, "Intro");
        assert_eq!(lines[1].time_ms, 12_500);
        assert_eq!(lines[2].time_ms, 65_125);
    }
}
