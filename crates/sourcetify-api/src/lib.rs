//! Asynchronous Spotify Web API client, DTO mapping, HTTP 429 backoff, and
//! HTTP 401 token refresh handling for **Sourcetify**.

pub mod client;
pub mod endpoints;
pub mod mapping;

pub use client::{MAX_ARTWORK_BYTES, RetryConfig, SpotifyWebApiClient, parse_retry_after_secs};

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use async_trait::async_trait;
    use chrono::{Duration, Utc};
    use reqwest::Client;
    use reqwest::header::{HeaderMap, HeaderValue, RETRY_AFTER};
    use sourcetify_core::{
        AudioBackendKind, AuthProvider, AuthTokens, DeviceType, PkceChallenge, RepeatMode, Result,
        SourcetifyError, SpotifyApi,
    };
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;
    use tokio::sync::Mutex;

    use crate::client::{
        MAX_ARTWORK_BYTES, RetryConfig, SpotifyWebApiClient, parse_retry_after_secs,
    };
    use crate::endpoints;
    use crate::mapping::{
        SpotifyAlbum, SpotifyArtist, SpotifyDevicesResponse, SpotifyPaging, SpotifyPlaybackState,
        SpotifyPlaylist, SpotifyPlaylistTrackItem, SpotifySavedTrackItem, SpotifySearchResponse,
        SpotifyUserProfile, map_http_error,
    };

    // ------------------------------------------------------------------------
    // Mock AuthProvider & Mock HTTP Server
    // ------------------------------------------------------------------------

    struct MockAuth {
        access_token: Mutex<String>,
        refreshed_token: String,
        refresh_calls: AtomicUsize,
        fail_refresh: bool,
    }

    impl MockAuth {
        fn new(initial: &str, refreshed: &str) -> Self {
            Self {
                access_token: Mutex::new(initial.to_string()),
                refreshed_token: refreshed.to_string(),
                refresh_calls: AtomicUsize::new(0),
                fail_refresh: false,
            }
        }
    }

    #[async_trait]
    impl AuthProvider for MockAuth {
        fn client_id(&self) -> Option<String> {
            Some("test-client-id".into())
        }

        async fn set_client_id(&self, _client_id: String) -> Result<()> {
            Ok(())
        }

        async fn begin_pkce_login(&self) -> Result<PkceChallenge> {
            unreachable!("not used in API tests")
        }

        async fn complete_pkce_login(&self, _challenge: &PkceChallenge) -> Result<AuthTokens> {
            unreachable!("not used in API tests")
        }

        async fn get_valid_access_token(&self) -> Result<String> {
            Ok(self.access_token.lock().await.clone())
        }

        async fn refresh_access_token(&self) -> Result<AuthTokens> {
            self.refresh_calls.fetch_add(1, Ordering::SeqCst);
            if self.fail_refresh {
                return Err(SourcetifyError::Unauthorized("refresh failed".into()));
            }
            let mut guard = self.access_token.lock().await;
            *guard = self.refreshed_token.clone();
            Ok(AuthTokens {
                access_token: self.refreshed_token.clone(),
                refresh_token: Some("refresh".into()),
                token_type: "Bearer".into(),
                expires_at: Utc::now() + Duration::hours(1),
                scope: vec![],
            })
        }

        async fn current_tokens(&self) -> Result<Option<AuthTokens>> {
            Ok(None)
        }

        async fn logout(&self) -> Result<()> {
            Ok(())
        }
    }

    #[derive(Clone, Debug)]
    struct RecordedRequest {
        method: String,
        target: String,
        auth_header: Option<String>,
        body: String,
    }

    struct MockResponse {
        status: u16,
        headers: Vec<(String, String)>,
        body: String,
    }

    impl MockResponse {
        fn json(status: u16, body: impl Into<String>) -> Self {
            Self {
                status,
                headers: vec![("Content-Type".into(), "application/json".into())],
                body: body.into(),
            }
        }

        fn empty(status: u16) -> Self {
            Self {
                status,
                headers: Vec::new(),
                body: String::new(),
            }
        }
    }

    async fn spawn_mock_server(
        responses: Vec<MockResponse>,
    ) -> (String, Arc<Mutex<Vec<RecordedRequest>>>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind mock");
        let addr = listener.local_addr().expect("local addr");
        let queue = Arc::new(Mutex::new(VecDeque::from(responses)));
        let recorded = Arc::new(Mutex::new(Vec::new()));
        let recorded_clone = Arc::clone(&recorded);

        tokio::spawn(async move {
            loop {
                let Ok((mut socket, _)) = listener.accept().await else {
                    break;
                };
                let queue = Arc::clone(&queue);
                let recorded = Arc::clone(&recorded_clone);
                tokio::spawn(async move {
                    let mut buf = Vec::new();
                    let mut temp = [0_u8; 4096];
                    let mut header_end = None;
                    let mut content_length = 0_usize;

                    loop {
                        let n = match socket.read(&mut temp).await {
                            Ok(0) | Err(_) => break,
                            Ok(n) => n,
                        };
                        buf.extend_from_slice(&temp[..n]);
                        if header_end.is_none()
                            && let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n")
                        {
                            let end = pos + 4;
                            header_end = Some(end);
                            let header_str = String::from_utf8_lossy(&buf[..end]);
                            for line in header_str.lines() {
                                if let Some((k, v)) = line.split_once(':')
                                    && k.trim().eq_ignore_ascii_case("Content-Length")
                                {
                                    content_length = v.trim().parse().unwrap_or(0);
                                }
                            }
                        }
                        if let Some(end) = header_end
                            && buf.len() >= end + content_length
                        {
                            break;
                        }
                    }

                    let end = header_end.unwrap_or(buf.len());
                    let header_str = String::from_utf8_lossy(&buf[..end]);
                    let mut lines = header_str.lines();
                    let request_line = lines.next().unwrap_or("");
                    let mut parts = request_line.split_whitespace();
                    let method = parts.next().unwrap_or("").to_string();
                    let target = parts.next().unwrap_or("").to_string();
                    let mut auth_header = None;
                    for line in lines {
                        if let Some((k, v)) = line.split_once(':')
                            && k.trim().eq_ignore_ascii_case("Authorization")
                        {
                            auth_header = Some(v.trim().to_string());
                        }
                    }
                    let body = String::from_utf8_lossy(&buf[end..]).to_string();
                    recorded.lock().await.push(RecordedRequest {
                        method,
                        target,
                        auth_header,
                        body,
                    });

                    let resp = queue
                        .lock()
                        .await
                        .pop_front()
                        .unwrap_or_else(|| MockResponse::empty(500));

                    let reason = match resp.status {
                        200 => "OK",
                        204 => "No Content",
                        401 => "Unauthorized",
                        404 => "Not Found",
                        429 => "Too Many Requests",
                        _ => "Error",
                    };

                    let mut raw = format!(
                        "HTTP/1.1 {} {}\r\nContent-Length: {}\r\nConnection: close\r\n",
                        resp.status,
                        reason,
                        resp.body.len()
                    );
                    for (k, v) in &resp.headers {
                        raw.push_str(&format!("{k}: {v}\r\n"));
                    }
                    raw.push_str("\r\n");
                    raw.push_str(&resp.body);
                    let _ = socket.write_all(raw.as_bytes()).await;
                    let _ = socket.shutdown().await;
                });
            }
        });

        (format!("http://{addr}/v1"), recorded)
    }

    // ------------------------------------------------------------------------
    // Unit Tests: Endpoint Construction
    // ------------------------------------------------------------------------

    #[test]
    fn endpoint_url_building_escapes_and_preserves_v1_prefix() {
        let search_url =
            endpoints::search("https://api.spotify.com/v1", "daft punk & friends", 20, 40)
                .expect("search url");
        assert_eq!(search_url.path(), "/v1/search");
        assert!(search_url.as_str().contains("q=daft+punk+%26+friends"));
        assert!(search_url.as_str().contains("limit=20"));
        assert!(search_url.as_str().contains("offset=40"));

        let vol_url = endpoints::player_volume("https://api.spotify.com/v1/", 150, Some("dev 1"))
            .expect("volume url");
        assert_eq!(vol_url.path(), "/v1/me/player/volume");
        assert!(vol_url.as_str().contains("volume_percent=100"));
        assert!(vol_url.as_str().contains("device_id=dev+1"));
    }

    // ------------------------------------------------------------------------
    // Unit Tests: DTO Mapping & Pagination
    // ------------------------------------------------------------------------

    #[test]
    fn maps_user_profile_and_nullable_playlist_fields() {
        let profile_json = r#"{
            "id": "u_42",
            "display_name": "Ferris",
            "email": "ferris@example.com",
            "country": "US",
            "product": "premium",
            "images": [{"url": "https://img/u.jpg", "width": 300, "height": 300}],
            "uri": "spotify:user:u_42"
        }"#;
        let dto: SpotifyUserProfile = serde_json::from_str(profile_json).expect("parse profile");
        let profile: sourcetify_core::UserProfile = dto.into();
        assert_eq!(profile.id, "u_42");
        assert!(profile.is_premium());
        assert_eq!(profile.images.len(), 1);

        let playlists_json = r#"{
            "items": [
                {
                    "id": "pl1",
                    "uri": "spotify:playlist:pl1",
                    "name": "120fps Mix",
                    "description": null,
                    "owner": {"id": "u_42", "display_name": "Ferris"},
                    "images": null,
                    "tracks": {"total": 120},
                    "public": true,
                    "collaborative": false,
                    "snapshot_id": "snap1"
                },
                null
            ],
            "total": 5,
            "limit": 2,
            "offset": 0,
            "next": "https://api.spotify.com/v1/me/playlists?offset=2&limit=2"
        }"#;
        let page: SpotifyPaging<SpotifyPlaylist> =
            serde_json::from_str(playlists_json).expect("parse playlists");
        let mapped: sourcetify_core::Paginated<sourcetify_core::Playlist> =
            page.into_paginated(|p| Some(p.into()));
        assert_eq!(mapped.items.len(), 1);
        assert_eq!(mapped.items[0].total_tracks, 120);
        assert!(mapped.items[0].images.is_empty());
        assert!(mapped.has_next);
        assert_eq!(mapped.total, 5);
    }

    #[test]
    fn maps_playlist_tracks_skipping_episodes_and_null_items() {
        let json = r#"{
            "items": [
                {
                    "added_at": "2025-02-01T12:00:00Z",
                    "track": {
                        "id": "t1",
                        "uri": "spotify:track:t1",
                        "name": "Track One",
                        "type": "track",
                        "artists": [{"id": "a1", "uri": "spotify:artist:a1", "name": "Artist 1"}],
                        "album": {"id": "al1", "uri": "spotify:album:al1", "name": "Album 1", "images": []},
                        "duration_ms": 185000,
                        "track_number": 1,
                        "disc_number": 1,
                        "explicit": false,
                        "is_playable": true,
                        "is_local": false,
                        "popularity": 75
                    }
                },
                {
                    "added_at": "2025-02-02T12:00:00Z",
                    "track": {
                        "id": "ep1",
                        "uri": "spotify:episode:ep1",
                        "name": "Podcast Episode",
                        "type": "episode",
                        "duration_ms": 900000
                    }
                },
                {
                    "added_at": "2025-02-03T12:00:00Z",
                    "track": null
                }
            ],
            "total": 3,
            "limit": 50,
            "offset": 0,
            "next": null
        }"#;

        let page: SpotifyPaging<SpotifyPlaylistTrackItem> =
            serde_json::from_str(json).expect("parse playlist tracks");
        let mapped = page.into_paginated(SpotifyPlaylistTrackItem::into_track);
        assert_eq!(mapped.items.len(), 1);
        assert_eq!(mapped.items[0].id, "t1");
        assert!(mapped.items[0].added_at.is_some());
        assert!(!mapped.has_next);
    }

    #[test]
    fn maps_saved_tracks_album_artist_search_and_playback_state() {
        let saved_json = r#"{
            "items": [{
                "added_at": "2025-01-10T00:00:00Z",
                "track": {
                    "id": null,
                    "uri": "spotify:local:artist:album:song:123",
                    "name": "Local Song",
                    "artists": [{"id": null, "uri": null, "name": "Local Artist"}],
                    "duration_ms": 123000,
                    "is_local": true
                }
            }],
            "total": 1,
            "limit": 20,
            "offset": 0,
            "next": null
        }"#;
        let saved_page: SpotifyPaging<SpotifySavedTrackItem> =
            serde_json::from_str(saved_json).expect("parse saved tracks");
        let saved: sourcetify_core::Paginated<sourcetify_core::Track> =
            saved_page.into_paginated(|i| Some(i.into()));
        assert_eq!(saved.items.len(), 1);
        assert!(saved.items[0].is_local);
        assert_eq!(saved.items[0].id, "spotify:local:artist:album:song:123");

        let album_json = r#"{
            "id": "al9",
            "uri": "spotify:album:al9",
            "name": "Zero Latency",
            "album_type": "album",
            "artists": [{"id": "ar9", "uri": "spotify:artist:ar9", "name": "Rustacean"}],
            "images": [{"url": "https://img/al9.jpg", "width": 640, "height": 640}],
            "release_date": "2025-03-01",
            "total_tracks": 1,
            "tracks": {
                "items": [{
                    "id": "t9",
                    "uri": "spotify:track:t9",
                    "name": "Frame Budget",
                    "artists": [{"id": "ar9", "uri": "spotify:artist:ar9", "name": "Rustacean"}],
                    "duration_ms": 200000,
                    "track_number": 1,
                    "disc_number": 1
                }],
                "total": 1,
                "limit": 50,
                "offset": 0,
                "next": null
            }
        }"#;
        let album: sourcetify_core::Album = serde_json::from_str::<SpotifyAlbum>(album_json)
            .expect("parse album")
            .into();
        assert_eq!(album.tracks.len(), 1);
        assert_eq!(
            album.tracks[0].artwork_url(),
            Some("https://img/al9.jpg"),
            "simplified album tracks inherit parent album artwork"
        );

        let artist_json = r#"{
            "id": "ar9",
            "uri": "spotify:artist:ar9",
            "name": "Rustacean",
            "images": [],
            "genres": ["electronic"],
            "followers": {"total": 42000},
            "popularity": 88
        }"#;
        let artist: sourcetify_core::Artist = serde_json::from_str::<SpotifyArtist>(artist_json)
            .expect("parse artist")
            .into();
        assert_eq!(artist.followers, Some(42_000));
        assert_eq!(artist.popularity, Some(88));

        let search_json = r#"{
            "tracks": {"items": [], "total": 0, "limit": 10, "offset": 0, "next": null},
            "albums": {"items": [{"id": "al9", "uri": "spotify:album:al9", "name": "Zero Latency"}], "total": 1, "limit": 10, "offset": 0, "next": null},
            "artists": null,
            "playlists": null
        }"#;
        let search = serde_json::from_str::<SpotifySearchResponse>(search_json)
            .expect("parse search")
            .into_search_results("zero".into());
        assert_eq!(search.albums.len(), 1);
        assert!(!search.is_local_cache);

        let player_json = r#"{
            "device": {
                "id": "dev1",
                "name": "Workstation",
                "type": "Computer",
                "is_active": true,
                "volume_percent": 65,
                "supports_volume": true
            },
            "shuffle_state": true,
            "repeat_state": "context",
            "progress_ms": 45000,
            "is_playing": true,
            "item": {
                "id": "t9",
                "uri": "spotify:track:t9",
                "name": "Frame Budget",
                "duration_ms": 200000
            },
            "context": {"uri": "spotify:album:al9"}
        }"#;
        let playback: sourcetify_core::PlaybackState =
            serde_json::from_str::<SpotifyPlaybackState>(player_json)
                .expect("parse playback")
                .into();
        assert!(playback.is_playing);
        assert_eq!(playback.repeat, RepeatMode::Context);
        assert_eq!(playback.volume_percent, 65);
        assert!(!playback.muted);
        assert_eq!(playback.backend, AudioBackendKind::SpotifyConnect);
        assert_eq!(playback.duration_ms, 200_000);
        assert_eq!(
            playback.active_device.as_ref().map(|d| d.device_type),
            Some(DeviceType::Computer)
        );
    }

    #[test]
    fn maps_devices_and_http_errors() {
        let devices_json = r#"{
            "devices": [
                {"id": "d1", "name": "Phone", "type": "Smartphone", "is_active": false, "volume_percent": 50},
                {"id": "d2", "name": "Receiver", "type": "AVR", "is_active": true, "volume_percent": null},
                {"id": "d3", "name": "Mystery", "type": "Spaceship", "is_active": false}
            ]
        }"#;
        let devices: Vec<sourcetify_core::DeviceInfo> =
            serde_json::from_str::<SpotifyDevicesResponse>(devices_json)
                .expect("parse devices")
                .devices
                .into_iter()
                .map(Into::into)
                .collect();
        assert_eq!(devices[0].device_type, DeviceType::Smartphone);
        assert_eq!(devices[1].device_type, DeviceType::Avr);
        assert_eq!(devices[2].device_type, DeviceType::Unknown);

        assert_eq!(
            map_http_error(
                401,
                r#"{"error":{"status":401,"message":"The access token expired"}}"#,
                None
            ),
            SourcetifyError::Unauthorized("The access token expired".into())
        );
        assert_eq!(
            map_http_error(
                404,
                r#"{"error":{"status":404,"message":"Player command failed: No active device found","reason":"NO_ACTIVE_DEVICE"}}"#,
                None
            ),
            SourcetifyError::NoActiveDevice
        );
        assert_eq!(
            map_http_error(
                404,
                r#"{"error":{"status":404,"message":"Non existing id"}}"#,
                None
            ),
            SourcetifyError::NotFound("Non existing id".into())
        );
        assert_eq!(
            map_http_error(429, "", Some(12)),
            SourcetifyError::RateLimited {
                retry_after_secs: 12
            }
        );
        assert_eq!(
            map_http_error(503, "Service Unavailable", None),
            SourcetifyError::Api {
                status: 503,
                message: "Service Unavailable".into()
            }
        );
    }

    // ------------------------------------------------------------------------
    // Unit Tests: Retry-After Parsing
    // ------------------------------------------------------------------------

    #[test]
    fn parses_retry_after_header_variants() {
        let mut headers = HeaderMap::new();
        assert_eq!(parse_retry_after_secs(&headers), None);

        headers.insert(RETRY_AFTER, HeaderValue::from_static(" 7 "));
        assert_eq!(parse_retry_after_secs(&headers), Some(7));

        headers.insert(RETRY_AFTER, HeaderValue::from_static("0"));
        assert_eq!(parse_retry_after_secs(&headers), Some(0));

        headers.insert(RETRY_AFTER, HeaderValue::from_static("invalid"));
        assert_eq!(parse_retry_after_secs(&headers), None);

        let future = (Utc::now() + Duration::seconds(10)).to_rfc2822();
        headers.insert(
            RETRY_AFTER,
            HeaderValue::from_str(&future).expect("valid header"),
        );
        let parsed = parse_retry_after_secs(&headers).expect("rfc2822 parsed");
        assert!((8..=11).contains(&parsed));
    }

    // ------------------------------------------------------------------------
    // Async Mock Server Tests: 429 Backoff, 401 Refresh, Playback Controls
    // ------------------------------------------------------------------------

    #[tokio::test]
    async fn retries_on_401_via_auth_provider_refresh() {
        let (base_url, recorded) = spawn_mock_server(vec![
            MockResponse::json(401, r#"{"error":{"status":401,"message":"Expired"}}"#),
            MockResponse::json(
                200,
                r#"{"id":"u1","display_name":"Refreshed","uri":"spotify:user:u1","images":[]}"#,
            ),
        ])
        .await;

        let auth = Arc::new(MockAuth::new("stale-token", "fresh-token"));
        let client = SpotifyWebApiClient::with_config(
            auth.clone(),
            Client::new(),
            base_url,
            RetryConfig::default(),
        );

        let me = client.me().await.expect("me succeeds after refresh");
        assert_eq!(me.display_name.as_deref(), Some("Refreshed"));
        assert_eq!(auth.refresh_calls.load(Ordering::SeqCst), 1);

        let reqs = recorded.lock().await;
        assert_eq!(reqs.len(), 2);
        assert_eq!(reqs[0].auth_header.as_deref(), Some("Bearer stale-token"));
        assert_eq!(reqs[1].auth_header.as_deref(), Some("Bearer fresh-token"));
    }

    #[tokio::test]
    async fn handles_429_retry_and_exhaustion() {
        // Case 1: 429 with Retry-After: 0 retries and succeeds.
        let (base_url, recorded) = spawn_mock_server(vec![
            MockResponse {
                status: 429,
                headers: vec![("Retry-After".into(), "0".into())],
                body: String::new(),
            },
            MockResponse::json(
                200,
                r#"{"id":"u1","display_name":"After429","uri":"spotify:user:u1","images":[]}"#,
            ),
        ])
        .await;
        let auth = Arc::new(MockAuth::new("tok", "tok"));
        let client = SpotifyWebApiClient::with_config(
            auth.clone(),
            Client::new(),
            base_url,
            RetryConfig::default(),
        );
        let me = client.me().await.expect("succeeds after 429 retry");
        assert_eq!(me.display_name.as_deref(), Some("After429"));
        assert_eq!(recorded.lock().await.len(), 2);

        // Case 2: Retry-After exceeds max_retry_after_secs -> fails immediately with RateLimited.
        let (base_url_2, _) = spawn_mock_server(vec![MockResponse {
            status: 429,
            headers: vec![("Retry-After".into(), "42".into())],
            body: String::new(),
        }])
        .await;
        let client_2 = SpotifyWebApiClient::with_config(
            auth,
            Client::new(),
            base_url_2,
            RetryConfig {
                max_rate_limit_retries: 2,
                max_retry_after_secs: 10,
                retry_on_401: true,
            },
        );
        let err = client_2
            .me()
            .await
            .expect_err("should fail with RateLimited");
        assert_eq!(
            err,
            SourcetifyError::RateLimited {
                retry_after_secs: 42
            }
        );
    }

    #[tokio::test]
    async fn handles_204_playback_state_connect_controls_and_batching() {
        let (base_url, recorded) = spawn_mock_server(vec![
            MockResponse::empty(204),
            MockResponse::empty(204),
            MockResponse::empty(204),
            MockResponse::empty(204),
            MockResponse::json(200, "[true,false]"),
        ])
        .await;

        let auth = Arc::new(MockAuth::new("tok", "tok"));
        let client =
            SpotifyWebApiClient::with_config(auth, Client::new(), base_url, RetryConfig::default());

        assert!(
            client
                .playback_state()
                .await
                .expect("204 playback")
                .is_none()
        );
        client
            .play(
                Some("dev1"),
                Some("spotify:album:1"),
                None,
                Some(2),
                Some(1000),
            )
            .await
            .expect("play");
        client
            .transfer_playback("dev2", true)
            .await
            .expect("transfer");
        client
            .set_repeat(RepeatMode::Track, Some("dev2"))
            .await
            .expect("repeat");
        let saved = client
            .check_saved_tracks(&["t1".into(), "t2".into()])
            .await
            .expect("check saved");
        assert_eq!(saved, vec![true, false]);

        let reqs = recorded.lock().await;
        assert_eq!(reqs.len(), 5);
        assert_eq!(reqs[0].method, "GET");
        assert_eq!(reqs[0].target, "/v1/me/player");
        assert_eq!(reqs[1].method, "PUT");
        assert_eq!(reqs[1].target, "/v1/me/player/play?device_id=dev1");
        assert!(reqs[1].body.contains("\"position\":2"));
        assert_eq!(reqs[2].method, "PUT");
        assert_eq!(reqs[2].target, "/v1/me/player");
        assert!(reqs[2].body.contains("\"device_ids\":[\"dev2\"]"));
        assert_eq!(
            reqs[3].target,
            "/v1/me/player/repeat?state=track&device_id=dev2"
        );
        assert_eq!(reqs[4].target, "/v1/me/tracks/contains?ids=t1%2Ct2");
    }

    #[tokio::test]
    async fn fetch_artwork_bytes_validates_scheme_and_downloads_without_auth() {
        let auth = Arc::new(MockAuth::new("secret-token", "secret-token"));
        let (base_url, recorded) = spawn_mock_server(vec![
            MockResponse {
                status: 200,
                headers: vec![("Content-Type".into(), "image/png".into())],
                body: "PNGDATA".into(),
            },
            MockResponse::empty(404),
        ])
        .await;

        let client = SpotifyWebApiClient::with_config(
            auth,
            Client::new(),
            base_url.clone(),
            RetryConfig::default(),
        );

        for invalid in [
            "",
            "not a url",
            "file:///C:/Windows/win.ini",
            "ftp://example.com/cover.jpg",
            "data:image/png;base64,AAAA",
        ] {
            let err = client
                .fetch_artwork_bytes(invalid)
                .await
                .expect_err("invalid or non-http scheme must fail");
            assert!(
                matches!(err, SourcetifyError::Config(_)),
                "expected Config error for {invalid:?}, got {err:?}"
            );
        }

        let img_url = format!("{base_url}/cover.png");
        let bytes = client
            .fetch_artwork_bytes(&img_url)
            .await
            .expect("valid image download");
        assert_eq!(bytes, b"PNGDATA");

        let err_404 = client
            .fetch_artwork_bytes(&img_url)
            .await
            .expect_err("404 artwork");
        assert!(matches!(err_404, SourcetifyError::NotFound(_)));

        let reqs = recorded.lock().await;
        assert_eq!(reqs.len(), 2);
        assert!(
            reqs[0].auth_header.is_none(),
            "artwork requests must never send Spotify OAuth bearer token"
        );
    }

    #[tokio::test]
    async fn fetch_artwork_bytes_enforces_5mb_cap_on_header_and_stream() {
        let auth = Arc::new(MockAuth::new("tok", "tok"));

        // Case 1: Content-Length header exceeds MAX_ARTWORK_BYTES (early rejection).
        let listener_hdr = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr_hdr = listener_hdr.local_addr().expect("addr");
        tokio::spawn(async move {
            if let Ok((mut sock, _)) = listener_hdr.accept().await {
                let mut tmp = [0_u8; 1024];
                let _ = sock.read(&mut tmp).await;
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    MAX_ARTWORK_BYTES + 1
                );
                let _ = sock.write_all(resp.as_bytes()).await;
            }
        });

        let client = SpotifyWebApiClient::with_config(
            auth.clone(),
            Client::new(),
            format!("http://{addr_hdr}/v1"),
            RetryConfig::default(),
        );
        let err = client
            .fetch_artwork_bytes(&format!("http://{addr_hdr}/oversized.jpg"))
            .await
            .expect_err("Content-Length > 5 MiB must fail");
        assert!(matches!(err, SourcetifyError::Network(_)));

        // Case 2: No Content-Length (HTTP/1.0 stream) exceeding MAX_ARTWORK_BYTES.
        let listener_stream = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr_stream = listener_stream.local_addr().expect("addr");
        tokio::spawn(async move {
            if let Ok((mut sock, _)) = listener_stream.accept().await {
                let mut tmp = [0_u8; 1024];
                let _ = sock.read(&mut tmp).await;
                let _ = sock
                    .write_all(b"HTTP/1.0 200 OK\r\nContent-Type: image/jpeg\r\n\r\n")
                    .await;
                let chunk = vec![0xAB_u8; 64 * 1024];
                let total_chunks = (MAX_ARTWORK_BYTES / chunk.len()) + 2;
                for _ in 0..total_chunks {
                    if sock.write_all(&chunk).await.is_err() {
                        break;
                    }
                }
            }
        });

        let err_stream = client
            .fetch_artwork_bytes(&format!("http://{addr_stream}/stream.jpg"))
            .await
            .expect_err("streaming body > 5 MiB must fail");
        assert!(matches!(err_stream, SourcetifyError::Network(_)));
    }

    #[tokio::test]
    async fn all_my_playlists_paginates_until_exhausted() {
        let page_0 = r#"{
            "items": [
                {"id":"p1","uri":"spotify:playlist:p1","name":"One","owner":{"id":"u1"},"images":[],"tracks":{"total":1}},
                {"id":"p2","uri":"spotify:playlist:p2","name":"Two","owner":{"id":"u1"},"images":[],"tracks":{"total":2}}
            ],
            "total": 5,
            "limit": 2,
            "offset": 0,
            "next": "https://api.spotify.com/v1/me/playlists?offset=2&limit=2"
        }"#;
        let page_1 = r#"{
            "items": [
                {"id":"p3","uri":"spotify:playlist:p3","name":"Three","owner":{"id":"u1"},"images":[],"tracks":{"total":3}},
                {"id":"p4","uri":"spotify:playlist:p4","name":"Four","owner":{"id":"u1"},"images":[],"tracks":{"total":4}}
            ],
            "total": 5,
            "limit": 2,
            "offset": 2,
            "next": "https://api.spotify.com/v1/me/playlists?offset=4&limit=2"
        }"#;
        let page_2 = r#"{
            "items": [
                {"id":"p5","uri":"spotify:playlist:p5","name":"Five","owner":{"id":"u1"},"images":[],"tracks":{"total":5}}
            ],
            "total": 5,
            "limit": 2,
            "offset": 4,
            "next": null
        }"#;

        let (base_url, recorded) = spawn_mock_server(vec![
            MockResponse::json(200, page_0),
            MockResponse::json(200, page_1),
            MockResponse::json(200, page_2),
        ])
        .await;

        let auth = Arc::new(MockAuth::new("tok", "tok"));
        let client =
            SpotifyWebApiClient::with_config(auth, Client::new(), base_url, RetryConfig::default());

        let all = client.all_my_playlists().await.expect("all playlists");
        let ids: Vec<&str> = all.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(ids, vec!["p1", "p2", "p3", "p4", "p5"]);

        let reqs = recorded.lock().await;
        assert_eq!(reqs.len(), 3);
        assert_eq!(reqs[0].target, "/v1/me/playlists?limit=50&offset=0");
        assert_eq!(reqs[1].target, "/v1/me/playlists?limit=50&offset=2");
        assert_eq!(reqs[2].target, "/v1/me/playlists?limit=50&offset=4");
    }

    #[tokio::test]
    async fn all_playlist_tracks_paginates_respects_max_tracks_and_handles_episodes() {
        let page_0 = r#"{
            "items": [
                {"added_at":"2025-01-01T00:00:00Z","track":{"id":"t1","uri":"spotify:track:t1","name":"One","type":"track","duration_ms":1000}},
                {"added_at":"2025-01-01T00:00:00Z","track":{"id":"ep1","uri":"spotify:episode:ep1","name":"Ep","type":"episode","duration_ms":5000}}
            ],
            "total": 5,
            "limit": 2,
            "offset": 0,
            "next": "https://api.spotify.com/v1/playlists/pl1/tracks?offset=2&limit=2"
        }"#;
        let page_1 = r#"{
            "items": [
                {"added_at":"2025-01-01T00:00:00Z","track":{"id":"t2","uri":"spotify:track:t2","name":"Two","type":"track","duration_ms":1000}},
                {"added_at":"2025-01-01T00:00:00Z","track":{"id":"t3","uri":"spotify:track:t3","name":"Three","type":"track","duration_ms":1000}}
            ],
            "total": 5,
            "limit": 2,
            "offset": 2,
            "next": "https://api.spotify.com/v1/playlists/pl1/tracks?offset=4&limit=2"
        }"#;
        let page_2 = r#"{
            "items": [
                {"added_at":"2025-01-01T00:00:00Z","track":{"id":"t4","uri":"spotify:track:t4","name":"Four","type":"track","duration_ms":1000}}
            ],
            "total": 5,
            "limit": 2,
            "offset": 4,
            "next": null
        }"#;

        let (base_url, recorded) = spawn_mock_server(vec![
            MockResponse::json(200, page_0),
            MockResponse::json(200, page_1),
            MockResponse::json(200, page_2),
        ])
        .await;

        let auth = Arc::new(MockAuth::new("tok", "tok"));
        let client = SpotifyWebApiClient::with_config(
            auth.clone(),
            Client::new(),
            base_url,
            RetryConfig::default(),
        );

        // Zero max_tracks short-circuits with zero HTTP requests.
        assert!(
            client
                .all_playlist_tracks("pl1", 0)
                .await
                .expect("empty max_tracks")
                .is_empty()
        );
        assert!(recorded.lock().await.is_empty());

        let tracks = client
            .all_playlist_tracks("pl1", 10)
            .await
            .expect("sync playlist tracks");
        let ids: Vec<&str> = tracks.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(ids, vec!["t1", "t2", "t3", "t4"]);

        let reqs = recorded.lock().await;
        assert_eq!(reqs.len(), 3);
        assert_eq!(reqs[0].target, "/v1/playlists/pl1/tracks?limit=10&offset=0");
        assert_eq!(reqs[1].target, "/v1/playlists/pl1/tracks?limit=9&offset=2");
        assert_eq!(reqs[2].target, "/v1/playlists/pl1/tracks?limit=7&offset=4");

        // Bounded max_tracks stops early after reaching the limit.
        let (base_url_2, recorded_2) = spawn_mock_server(vec![
            MockResponse::json(200, page_0),
            MockResponse::json(200, page_1),
        ])
        .await;
        let client_2 = SpotifyWebApiClient::with_config(
            auth,
            Client::new(),
            base_url_2,
            RetryConfig::default(),
        );
        let capped = client_2
            .all_playlist_tracks("pl1", 2)
            .await
            .expect("capped sync");
        let capped_ids: Vec<&str> = capped.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(capped_ids, vec!["t1", "t2"]);
        assert_eq!(recorded_2.lock().await.len(), 2);
    }

    #[tokio::test]
    async fn all_playlist_tracks_handles_401_refresh_and_429_retry_mid_sync() {
        let page_0 = r#"{
            "items": [
                {"track":{"id":"t1","uri":"spotify:track:t1","name":"One","type":"track","duration_ms":1000}}
            ],
            "total": 2,
            "limit": 1,
            "offset": 0,
            "next": "https://api.spotify.com/v1/playlists/pl1/tracks?offset=1&limit=1"
        }"#;
        let page_1 = r#"{
            "items": [
                {"track":{"id":"t2","uri":"spotify:track:t2","name":"Two","type":"track","duration_ms":1000}}
            ],
            "total": 2,
            "limit": 1,
            "offset": 1,
            "next": null
        }"#;

        let (base_url, recorded) = spawn_mock_server(vec![
            MockResponse::json(200, page_0),
            MockResponse::json(401, r#"{"error":{"status":401,"message":"Expired"}}"#),
            MockResponse {
                status: 429,
                headers: vec![("Retry-After".into(), "0".into())],
                body: String::new(),
            },
            MockResponse::json(200, page_1),
        ])
        .await;

        let auth = Arc::new(MockAuth::new("old-tok", "new-tok"));
        let client = SpotifyWebApiClient::with_config(
            auth.clone(),
            Client::new(),
            base_url,
            RetryConfig::default(),
        );

        let tracks = client
            .all_playlist_tracks("pl1", 50)
            .await
            .expect("mid-sync 401+429 recovery");
        let ids: Vec<&str> = tracks.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(ids, vec!["t1", "t2"]);
        assert_eq!(auth.refresh_calls.load(Ordering::SeqCst), 1);

        let reqs = recorded.lock().await;
        assert_eq!(reqs.len(), 4);
        assert_eq!(reqs[0].auth_header.as_deref(), Some("Bearer old-tok"));
        assert_eq!(reqs[1].auth_header.as_deref(), Some("Bearer old-tok"));
        assert_eq!(reqs[2].auth_header.as_deref(), Some("Bearer new-tok"));
        assert_eq!(reqs[3].auth_header.as_deref(), Some("Bearer new-tok"));
    }

    #[tokio::test]
    async fn handles_repeated_401_and_refresh_failure_without_looping() {
        // Case 1: Two consecutive 401s must refresh once then return Unauthorized.
        let (base_url_1, recorded_1) = spawn_mock_server(vec![
            MockResponse::json(401, r#"{"error":{"status":401,"message":"Stale"}}"#),
            MockResponse::json(401, r#"{"error":{"status":401,"message":"Still invalid"}}"#),
        ])
        .await;
        let auth_1 = Arc::new(MockAuth::new("t0", "t1"));
        let client_1 = SpotifyWebApiClient::with_config(
            auth_1.clone(),
            Client::new(),
            base_url_1,
            RetryConfig::default(),
        );
        let err_1 = client_1.me().await.expect_err("second 401 fails");
        assert_eq!(err_1, SourcetifyError::Unauthorized("Still invalid".into()));
        assert_eq!(auth_1.refresh_calls.load(Ordering::SeqCst), 1);
        assert_eq!(recorded_1.lock().await.len(), 2);

        // Case 2: Refresh hook failure propagates cleanly without retrying API call.
        let (base_url_2, recorded_2) = spawn_mock_server(vec![MockResponse::json(
            401,
            r#"{"error":{"status":401,"message":"Stale"}}"#,
        )])
        .await;
        let mut auth_2 = MockAuth::new("t0", "t1");
        auth_2.fail_refresh = true;
        let auth_2 = Arc::new(auth_2);
        let client_2 = SpotifyWebApiClient::with_config(
            auth_2.clone(),
            Client::new(),
            base_url_2,
            RetryConfig::default(),
        );
        let err_2 = client_2.me().await.expect_err("refresh failure fails");
        assert_eq!(
            err_2,
            SourcetifyError::Unauthorized("refresh failed".into())
        );
        assert_eq!(auth_2.refresh_calls.load(Ordering::SeqCst), 1);
        assert_eq!(recorded_2.lock().await.len(), 1);
    }

    #[test]
    fn zero_bearer_token_logging_during_api_calls_and_errors() {
        use std::fmt;
        use std::sync::Mutex as StdMutex;
        use tracing::field::{Field, Visit};
        use tracing::{Event, Metadata, Subscriber, span};

        struct TraceCapture {
            logs: Arc<StdMutex<Vec<String>>>,
        }

        struct StringVisitor(String);
        impl Visit for StringVisitor {
            fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
                self.0.push_str(&format!(" {}={:?}", field.name(), value));
            }
        }

        impl Subscriber for TraceCapture {
            fn enabled(&self, _metadata: &Metadata<'_>) -> bool {
                true
            }
            fn new_span(&self, _span: &span::Attributes<'_>) -> span::Id {
                span::Id::from_u64(1)
            }
            fn record(&self, _span: &span::Id, _values: &span::Record<'_>) {}
            fn record_follows_from(&self, _span: &span::Id, _follows: &span::Id) {}
            fn event(&self, event: &Event<'_>) {
                let mut visitor = StringVisitor(event.metadata().target().to_string());
                event.record(&mut visitor);
                self.logs.lock().expect("lock logs").push(visitor.0);
            }
            fn enter(&self, _span: &span::Id) {}
            fn exit(&self, _span: &span::Id) {}
        }

        let logs = Arc::new(StdMutex::new(Vec::new()));
        let subscriber = TraceCapture {
            logs: Arc::clone(&logs),
        };
        let stale_secret = "SUPER_SECRET_STALE_BEARER_TOKEN_123";
        let fresh_secret = "SUPER_SECRET_FRESH_BEARER_TOKEN_456";

        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("build current_thread runtime");

        tracing::subscriber::with_default(subscriber, || {
            tracing::callsite::rebuild_interest_cache();
            rt.block_on(async {
                let (base_url, _) = spawn_mock_server(vec![
                    MockResponse::json(401, r#"{"error":{"status":401,"message":"Expired"}}"#),
                    MockResponse {
                        status: 429,
                        headers: vec![("Retry-After".into(), "0".into())],
                        body: String::new(),
                    },
                    MockResponse::json(
                        200,
                        r#"{"id":"u1","display_name":"Ok","uri":"spotify:user:u1","images":[]}"#,
                    ),
                ])
                .await;

                let auth = Arc::new(MockAuth::new(stale_secret, fresh_secret));
                let client = SpotifyWebApiClient::with_config(
                    auth,
                    Client::new(),
                    base_url,
                    RetryConfig::default(),
                );
                let _ = client.me().await.expect("succeeds after 401 and 429");
            });
        });

        let captured = logs.lock().expect("lock logs");
        assert!(
            captured.iter().any(|line| line.contains("sourcetify_api")),
            "expected sourcetify_api trace events to be captured: {captured:?}"
        );
        for line in captured.iter() {
            assert!(
                !line.contains(stale_secret) && !line.contains(fresh_secret),
                "bearer token leaked into trace log: {line}"
            );
        }
    }
}
