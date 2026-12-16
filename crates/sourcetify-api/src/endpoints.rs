use sourcetify_core::{RepeatMode, Result, SourcetifyError};
use url::Url;

/// Default Spotify Web API v1 base URL.
pub const DEFAULT_BASE_URL: &str = "https://api.spotify.com/v1";

/// Maximum number of track IDs accepted per `/me/tracks` batch request by Spotify.
pub const MAX_TRACK_BATCH_SIZE: usize = 50;

/// Search resource types requested by [`crate::SpotifyWebApiClient::search`].
pub const DEFAULT_SEARCH_TYPES: &str = "track,album,artist,playlist";

/// Builds a URL from `base_url` by appending literal path segments safely.
fn build_url(base_url: &str, segments: &[&str]) -> Result<Url> {
    let mut url = Url::parse(base_url)
        .map_err(|err| SourcetifyError::Config(format!("invalid Spotify API base URL: {err}")))?;
    {
        let mut path = url
            .path_segments_mut()
            .map_err(|()| SourcetifyError::Config("base URL cannot be a base".into()))?;
        path.pop_if_empty();
        for segment in segments {
            path.push(segment);
        }
    }
    Ok(url)
}

fn append_optional_device(url: &mut Url, device_id: Option<&str>) {
    if let Some(id) = device_id.filter(|id| !id.is_empty()) {
        url.query_pairs_mut().append_pair("device_id", id);
    }
}

pub fn me(base_url: &str) -> Result<Url> {
    build_url(base_url, &["me"])
}

pub fn my_playlists(base_url: &str, limit: u32, offset: u32) -> Result<Url> {
    let mut url = build_url(base_url, &["me", "playlists"])?;
    url.query_pairs_mut()
        .append_pair("limit", &limit.to_string())
        .append_pair("offset", &offset.to_string());
    Ok(url)
}

pub fn playlist_tracks(base_url: &str, playlist_id: &str, limit: u32, offset: u32) -> Result<Url> {
    let mut url = build_url(base_url, &["playlists", playlist_id, "tracks"])?;
    url.query_pairs_mut()
        .append_pair("limit", &limit.to_string())
        .append_pair("offset", &offset.to_string());
    Ok(url)
}

pub fn saved_tracks(base_url: &str, limit: u32, offset: u32) -> Result<Url> {
    let mut url = build_url(base_url, &["me", "tracks"])?;
    url.query_pairs_mut()
        .append_pair("limit", &limit.to_string())
        .append_pair("offset", &offset.to_string());
    Ok(url)
}

pub fn me_tracks(base_url: &str) -> Result<Url> {
    build_url(base_url, &["me", "tracks"])
}

pub fn check_saved_tracks(base_url: &str, track_ids: &[String]) -> Result<Url> {
    let mut url = build_url(base_url, &["me", "tracks", "contains"])?;
    let joined = track_ids.join(",");
    url.query_pairs_mut().append_pair("ids", &joined);
    Ok(url)
}

pub fn search(base_url: &str, query: &str, limit: u32, offset: u32) -> Result<Url> {
    let mut url = build_url(base_url, &["search"])?;
    url.query_pairs_mut()
        .append_pair("q", query)
        .append_pair("type", DEFAULT_SEARCH_TYPES)
        .append_pair("limit", &limit.to_string())
        .append_pair("offset", &offset.to_string());
    Ok(url)
}

pub fn album(base_url: &str, album_id: &str) -> Result<Url> {
    build_url(base_url, &["albums", album_id])
}

pub fn artist(base_url: &str, artist_id: &str) -> Result<Url> {
    build_url(base_url, &["artists", artist_id])
}

pub fn artist_top_tracks(base_url: &str, artist_id: &str, market: Option<&str>) -> Result<Url> {
    let mut url = build_url(base_url, &["artists", artist_id, "top-tracks"])?;
    if let Some(m) = market.filter(|m| !m.is_empty()) {
        url.query_pairs_mut().append_pair("market", m);
    }
    Ok(url)
}

pub fn artist_albums(base_url: &str, artist_id: &str, limit: u32, offset: u32) -> Result<Url> {
    let mut url = build_url(base_url, &["artists", artist_id, "albums"])?;
    url.query_pairs_mut()
        .append_pair("limit", &limit.to_string())
        .append_pair("offset", &offset.to_string());
    Ok(url)
}

pub fn player(base_url: &str) -> Result<Url> {
    build_url(base_url, &["me", "player"])
}

pub fn player_devices(base_url: &str) -> Result<Url> {
    build_url(base_url, &["me", "player", "devices"])
}

pub fn player_play(base_url: &str, device_id: Option<&str>) -> Result<Url> {
    let mut url = build_url(base_url, &["me", "player", "play"])?;
    append_optional_device(&mut url, device_id);
    Ok(url)
}

pub fn player_pause(base_url: &str, device_id: Option<&str>) -> Result<Url> {
    let mut url = build_url(base_url, &["me", "player", "pause"])?;
    append_optional_device(&mut url, device_id);
    Ok(url)
}

pub fn player_next(base_url: &str, device_id: Option<&str>) -> Result<Url> {
    let mut url = build_url(base_url, &["me", "player", "next"])?;
    append_optional_device(&mut url, device_id);
    Ok(url)
}

pub fn player_previous(base_url: &str, device_id: Option<&str>) -> Result<Url> {
    let mut url = build_url(base_url, &["me", "player", "previous"])?;
    append_optional_device(&mut url, device_id);
    Ok(url)
}

pub fn player_seek(base_url: &str, position_ms: u64, device_id: Option<&str>) -> Result<Url> {
    let mut url = build_url(base_url, &["me", "player", "seek"])?;
    url.query_pairs_mut()
        .append_pair("position_ms", &position_ms.to_string());
    append_optional_device(&mut url, device_id);
    Ok(url)
}

pub fn player_volume(base_url: &str, volume_percent: u8, device_id: Option<&str>) -> Result<Url> {
    let mut url = build_url(base_url, &["me", "player", "volume"])?;
    url.query_pairs_mut()
        .append_pair("volume_percent", &volume_percent.min(100).to_string());
    append_optional_device(&mut url, device_id);
    Ok(url)
}

pub fn player_shuffle(base_url: &str, state: bool, device_id: Option<&str>) -> Result<Url> {
    let mut url = build_url(base_url, &["me", "player", "shuffle"])?;
    url.query_pairs_mut()
        .append_pair("state", if state { "true" } else { "false" });
    append_optional_device(&mut url, device_id);
    Ok(url)
}

pub fn player_repeat(base_url: &str, mode: RepeatMode, device_id: Option<&str>) -> Result<Url> {
    let mut url = build_url(base_url, &["me", "player", "repeat"])?;
    url.query_pairs_mut()
        .append_pair("state", mode.as_spotify_str());
    append_optional_device(&mut url, device_id);
    Ok(url)
}

pub fn player_queue(base_url: &str, uri: &str, device_id: Option<&str>) -> Result<Url> {
    let mut url = build_url(base_url, &["me", "player", "queue"])?;
    url.query_pairs_mut().append_pair("uri", uri);
    append_optional_device(&mut url, device_id);
    Ok(url)
}
