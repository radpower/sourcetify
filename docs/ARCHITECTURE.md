# Sourcetify Architecture

Sourcetify is a native Windows desktop Spotify client written 100% in Rust, engineered for a locked **120fps (`<= 8.33 ms` frame budget)** GPU-accelerated user interface (`iced 0.14` + `wgpu`) with zero Chromium/CEF overhead.

---

## 1. Core Architectural Invariants

1. **Zero UI-Thread I/O or Blocking Locks**:
   The `iced` UI thread executes only `update()`, `view()`, and GPU submission. Network requests, SQLite queries, file I/O, image decoding, dominant-color extraction, and audio decoding are strictly prohibited on the UI thread.
2. **Bounded Non-Blocking Message Passing**:
   The UI dispatches `UiCommand` values exclusively via `try_send_command` (`tokio::sync::mpsc::Sender::try_send`, capacity `256`) and consumes `CoreEvent` updates via a `tokio::sync::broadcast` stream (capacity `512`) bridged into an `iced::Subscription`.
3. **120fps Local Clock Interpolation**:
   Between backend state ticks (`PlaybackState` snapshots carrying `progress_ms` and `sampled_at_ms`), `AudioEngine::interpolated_position_ms()` computes smooth local playback progress in nanoseconds/milliseconds on the client so the seekbar renders at 120Hz without backend polling.
4. **Local-First Read Path**:
   `CacheStore` (SQLite in WAL mode + bounded in-memory LRU & disk artwork cache) serves instant `<1 ms` track/playlist filtering and search results (`SearchResults { is_local_cache: true }`) before live Spotify Web API responses arrive.
5. **Bring Your Own App (BYOA) & DRM Resilience**:
   No Spotify `client_secret` is ever embedded. Users supply their own Spotify Developer Client ID for OAuth2 PKCE (`S256`). Native `librespot` playback transparently falls back to Spotify Connect on `SourcetifyError::AudioKeyDrmBlocked` (PlayPlay DRM).

---

## 2. Crate Dependency Graph

`sourcetify-core` is the zero-I/O contract crate at the root of the workspace dependency graph. Backend crates depend only on `sourcetify-core` (plus `sourcetify-auth` / `sourcetify-api` where composition traits are injected), keeping compilation parallel and boundaries clean.

```mermaid
flowchart TD
    APP["sourcetify-app (Composition Root & Tokio/iced Bootstrap)"]
    UI["sourcetify-ui (iced 0.14 + wgpu Views, Tokens, Virtual Lists)"]
    AUTH["sourcetify-auth (OAuth2 PKCE S256 & Loopback Server)"]
    API["sourcetify-api (Spotify Web API Client & 429/401 Handling)"]
    AUDIO["sourcetify-audio (AudioEngine, State Machine, Connect & librespot)"]
    CACHE["sourcetify-cache (SQLite WAL, LRU/Disk Artwork, Settings)"]
    CORE["sourcetify-core (DTOs, SourcetifyError, UiCommand/CoreEvent, Traits)"]

    APP --> UI
    APP --> AUTH
    APP --> API
    APP --> AUDIO
    APP --> CACHE
    APP --> CORE

    UI --> CORE
    AUTH --> CORE
    API --> CORE
    AUDIO --> CORE
    CACHE --> CORE
```

| Crate | Responsibility | Key Dependencies |
| --- | --- | --- |
| `sourcetify-core` | Shared DTOs, `SourcetifyError`, `UiCommand`/`CoreEvent`, async traits (`AuthProvider`, `SpotifyApi`, `AudioEngine`, `CacheStore`) | `serde`, `thiserror`, `async-trait`, `chrono`, `tokio` |
| `sourcetify-auth` | BYOA Client ID config, PKCE `S256` + CSRF `state`, `127.0.0.1:8888/callback` TCP listener, token refresh & persistence | `sourcetify-core`, `reqwest`, `sha2`, `base64`, `rand`, `url` |
| `sourcetify-api` | Async Spotify Web API client, DTO mapping, HTTP 429 `Retry-After` backoff, HTTP 401 refresh via `AuthProvider` | `sourcetify-core`, `reqwest`, `serde_json` |
| `sourcetify-audio` | Non-blocking `AudioEngine` runtime, queue/shuffle/repeat state machine, local clock interpolation, Connect backend, optional `native-librespot` feature | `sourcetify-core`, `tokio` (optional `librespot`) |
| `sourcetify-cache` | Bundled SQLite WAL store, instant local search, LRU + disk artwork cache, off-thread `[u8; 3]` dominant-color extraction, TOML/JSON `AppSettings` | `sourcetify-core`, `rusqlite`, `image`, `lru`, `dirs`, `toml` |
| `sourcetify-ui` | Design tokens, virtualized 10k+ track table, 90px player bar, shell, overlays | `sourcetify-core`, `iced 0.14` (`wgpu`) |
| `sourcetify-app` | Binary entrypoint: initializes tracing, Tokio runtime, backend services, channel bridge, and launches `iced` | All workspace crates |

---

## 3. Thread & Channel Model

```mermaid
flowchart LR
    subgraph UIThread["UI Thread (iced 0.14 + wgpu, <= 8.33ms / frame)"]
        View["view() / Virtual List Slice"]
        Update["update(Message)"]
        Sub["CoreEvent Subscription"]
    end

    subgraph Channels["Bounded Lock-Free Channels"]
        CmdCh["mpsc::Sender/Receiver<UiCommand>\nCapacity: 256 (try_send only)"]
        EvtCh["broadcast::Sender/Receiver<CoreEvent>\nCapacity: 512"]
    end

    subgraph TokioRuntime["Multi-Threaded Tokio Runtime"]
        Router["Command Dispatcher Task"]
        AuthTask["AuthProvider (PKCE + 127.0.0.1:8888)"]
        ApiTask["SpotifyApi (reqwest + 429/401)"]
        CacheTask["CacheStore (SQLite Actor + Image Decode)"]
        AudioTask["AudioEngine Loop + Connect Sync"]
    end

    subgraph OSThreads["Dedicated OS Audio Thread (native-librespot)"]
        Wasapi["WASAPI / rodio Sink"]
    end

    Update -- "try_send_command()" --> CmdCh
    CmdCh --> Router
    Router --> AuthTask
    Router --> ApiTask
    Router --> CacheTask
    Router --> AudioTask
    AudioTask <--> Wasapi

    AuthTask --> EvtCh
    ApiTask --> EvtCh
    CacheTask --> EvtCh
    AudioTask --> EvtCh
    EvtCh --> Sub
    Sub --> Update
```

### Channel Rules & Backpressure
- **`UiCommand` (`UI_COMMAND_CHANNEL_CAPACITY = 256`)**:
  Dispatched via `sourcetify_core::try_send_command`. Because `try_send` never blocks or yields to async I/O, rapid scrubbing, volume wheel ticks, and typing into Search never stall the UI frame.
- **`CoreEvent` (`CORE_EVENT_CHANNEL_CAPACITY = 512`)**:
  Broadcast by backend actors whenever state changes, artwork finishes decoding (`Arc<[u8]>` + `dominant_rgb`), or errors occur. The UI `Subscription` drains events cleanly into `iced` `Message`s.
- **Zero-Copy Artwork Sharing**:
  `CoreEvent::ArtworkReady` passes `Arc<[u8]>` rather than cloning raw `Vec<u8>` buffers across subscribers.

---

## 4. Audio Engine & DRM Fallback Flow

1. User triggers playback (`UiCommand::PlayTrack` / `PlayTracks`).
2. `AudioEngine` checks `AppSettings.preferred_backend` (`Auto`, `LibrespotNative`, `SpotifyConnect`):
   - In `Auto` or `LibrespotNative`, if compiled with `native-librespot`, the engine attempts local WASAPI/rodio playback.
   - If Spotify returns a PlayPlay / AudioKey error (`SourcetifyError::AudioKeyDrmBlocked`), or if `native-librespot` is disabled, `AudioEngine` emits `CoreEvent::BackendFallback { from, to, reason }` and transparently delegates playback to `SpotifyConnect` via `SpotifyApi::play`.
3. `PlaybackState` snapshots record `sampled_at_ms = Utc::now().timestamp_millis()`. Whenever `is_playing == true`, `interpolated_position_ms()` adds elapsed wall-clock milliseconds clamped to `duration_ms`, enabling buttery 120fps seekbar animation on a lightweight 8.33ms UI animation tick.

---

## 5. Local-First Search & Virtualized Rendering

1. Every keystroke in the Search bar emits `UiCommand::Search { query, limit }` (with lightweight UI-side debounce for remote requests).
2. The backend immediately queries `CacheStore::search_local` (SQLite indexed `LIKE` queries) and emits `CoreEvent::SearchResultsReady` with `is_local_cache: true` in `<1 ms`.
3. Concurrently, `SpotifyApi::search` fetches fresh remote catalog results and emits a second `CoreEvent::SearchResultsReady` with `is_local_cache: false`.
4. Track tables render only the visible viewport slice + small overscan buffer from `Vec<Track>` using fixed row heights, ensuring constant `O(visible_rows)` layout cost even for 10,000+ track playlists.

---

## 6. OAuth2 PKCE Security Model

- **No Client Secret**: Only the user's BYOA `client_id` is stored in `AppSettings`.
- **PKCE `S256`**: `code_verifier` is generated with a CSPRNG (`rand`), hashed with SHA-256, and base64url-encoded without padding.
- **CSRF `state` Verification**: `sourcetify-auth` generates a random `state` token, binds exclusively to loopback `127.0.0.1:8888`, verifies `returned_state == expected_state` before exchanging the authorization code, and times out cleanly if the user cancels.

---

## 7. `sourcetify-core` Contract Surface

- [`crates/sourcetify-core/src/models.rs`](../crates/sourcetify-core/src/models.rs): `Track`, `Album`, `AlbumSummary`, `Artist`, `ArtistSummary`, `Playlist`, `Paginated<T>`, `PlaybackState`, `AudioQuality`, `RepeatMode`, `DeviceInfo`, `DeviceType`, `UserProfile`, `SearchResults`, `AudioBackendKind`, `AuthTokens`, `PkceChallenge`, `CachedArtwork`, `AppSettings`.
- [`crates/sourcetify-core/src/error.rs`](../crates/sourcetify-core/src/error.rs): `SourcetifyError` (cloneable `thiserror` enum including `AudioKeyDrmBlocked`, `RateLimited { retry_after_secs }`, `Unauthorized`, `Network`, `Cache`, `NoActiveDevice`, etc.) and `Result<T>`.
- [`crates/sourcetify-core/src/events.rs`](../crates/sourcetify-core/src/events.rs): `UiCommand`, `CoreEvent`, `NotificationLevel`, `create_core_channels()`, `try_send_command()`, and capacity/frame budget constants.
- [`crates/sourcetify-core/src/traits.rs`](../crates/sourcetify-core/src/traits.rs): `AuthProvider`, `SpotifyApi`, `AudioEngine`, `CacheStore`.
