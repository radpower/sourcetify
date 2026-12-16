# Sourcetify Phase 2 Code Review, 120fps Audit & Build Verification

> **Reviewer**: `reviewer` (Phase 2 Code Review, Architecture & 120fps Performance Analyst)  
> **Workspace**: `d:\Gemini Projects\Sourcetify` (`x86_64-pc-windows-msvc`, `edition = "2024"`, `resolver = "3"`)  
> **Verdict**: **PASSED (Ready for Phase 3 / Live PoC)** — All **61** offline workspace unit tests pass (`1` opt-in `#[ignore]` live smoke test), `RUSTFLAGS="-D warnings" cargo check --workspace --all-targets` exits `0`, `cargo clippy --workspace --all-targets -- -D warnings` exits `0` with zero warnings, and `cargo build -p sourcetify-app` succeeds cleanly.

---

## 1. `crates/sourcetify-ui` Audit (120fps, Zero UI-Thread I/O & `O(visible)` Virtualization)

Audited all modules in [`crates/sourcetify-ui/src/`](../crates/sourcetify-ui/src/lib.rs) (`lib.rs`, `state.rs`, `tokens.rs`, `icons.rs`, `layout.rs`, `player_bar.rs`, `views.rs`, `modals.rs`):

| Area | Audited Behavior | Verdict |
| --- | --- | --- |
| **Zero UI-Thread I/O** | All backend work dispatches exclusively via `try_send_command(&self.cmd_tx, UiCommand::...)` (`lib.rs:1188`). No `std::fs`, `reqwest`, `rusqlite`, or image byte decoding occurs inside `update()` or `view()`. External URL launch (`spawn_open_url`, `lib.rs:1195`) runs on `tokio::task::spawn_blocking`. | **Pass** |
| **On-Demand `window::frames()`** | `SourcetifyShell::needs_frame_ticks()` (`lib.rs:59-82`) returns `true` **only** while `(seek.is_playing && seek.duration_ms > 0)`, `seek.is_scrubbing`, `is_dragging_volume`, `settings.show_fps_hud`, active heart micro-animation (`< 140 ms`), active PKCE spinner (`LaunchingBrowser` / `WaitingForCallback` / `ExchangingToken`), or active artwork fade (`< 180 ms` when `!reduced_motion`). Main app subscription (`main.rs:188-193`) detaches `window::frames()` whenever `needs_frame_ticks()` is `false`. | **Pass** |
| **`O(visible)` Virtualized Lists** | Both the sidebar playlist list (`layout.rs:699-733`, fixed `SIDEBAR_PLAYLIST_ROW_HEIGHT = 44.0`, `VIRTUAL_OVERSCAN_ROWS = 6`) and main track table (`views.rs:55-88` & `1695-1726`, fixed `TRACK_ROW_HEIGHT = 52.0`, `VIRTUAL_OVERSCAN_ROWS = 6`) slice `[start_idx..end_idx]` with `Space` top/bottom spacers and pre-formatted `CachedTrackRow` strings (`state.rs:136-178`). Verified by `views::tests::visible_slice_handles_ten_thousand_rows_in_constant_window`. | **Pass** |
| **GPU & Seekbar Precision** | `icons.rs` caches all 47 `svg::Handle`s in a `OnceLock` (`COUNT = 47`). `SeekClockState` (`state.rs:366-490`) uses monotonic `Instant` anchoring, `< 250 ms` drift deadband, `400 ms` post-seek anti-snapback guard, and integer-second-gated `MM:SS` string updates. `ArtworkCache` (`state.rs:192-261`) is bounded to `MAX_UI_ARTWORK_CACHE = 128`. `views.rs` uses `clamp_dominant_tint` linear gradients with zero backdrop blur shaders. | **Pass** |
| **Clippy & Formatting Cleanliness** | Earlier Phase 2 review findings (`state.rs` `Handle::from_bytes` & `SystemTime` fix, `layout.rs` `AudioBackendKind::Auto` & `active_device` fix, `tokens.rs` `double_must_use`, `modals.rs` `map_identity`) were resolved and verified with `-D warnings`. | **Pass** |

---

## 2. `crates/sourcetify-app` Audit (`runtime.rs` & `main.rs`)

Audited [`crates/sourcetify-app/src/runtime.rs`](../crates/sourcetify-app/src/runtime.rs) and [`crates/sourcetify-app/src/main.rs`](../crates/sourcetify-app/src/main.rs):

- **Race-Free Channel Bootstrap**: `main.rs:29-41` calls `create_core_channels()` and `evt_tx.subscribe()` **before** spawning `runtime::start_backend_runtime(...)`, guaranteeing initial `SettingsLoaded`, `PlaylistsLoaded`, and `AuthStateChanged` events are never missed.
- **Non-Blocking UI -> Runtime Dispatch**: `SourcetifyShell` enqueues all commands via `try_send_command`; `main.rs:60,156` dispatches `UiCommand::Shutdown` via `try_send_command` on window close / exit and shuts down the Tokio runtime cleanly (`BackendRuntimeHandle::shutdown`).
- **PKCE Cancellation & Browser Launch**: `StartLogin` (`runtime.rs:581-649`) cancels any prior login, emits `CoreEvent::LoginChallengeReady`, launches the system browser via `spawn_blocking(move || open::that(&authorize_url))` (avoiding shell metacharacter issues on `&` query parameters), and runs `complete_pkce_login` in a tracked task aborted cleanly on `CancelLogin` / `Logout` / `Shutdown`.
- **Local-First Cache -> Background API Sync**:
  - `spawn_startup_restore` (`runtime.rs:195-258`) emits cached SQLite playlists immediately and validates tokens via `api.me()` while keeping offline local browsing functional on network failure.
  - `handle_load_playlists`, `handle_load_playlist_tracks`, `handle_load_liked_tracks`, and `handle_load_album` emit cached SQLite data first before updating from `SpotifyWebApiClient`.
  - `handle_search` (`runtime.rs:830-852`) runs `< 1 ms` `cache.search_local`, then applies a `120 ms` debounce + `search_generation` sequence guard before calling `api.search`.
  - `handle_request_artwork` (`runtime.rs:854-910`) deduplicates concurrent requests (`artwork_in_flight`), bounds fetches (`Semaphore(8)`), checks `cache.get_artwork`, downloads via `api.fetch_artwork_bytes` (5 MiB cap, no auth header), computes dominant RGB off-thread in `cache.put_artwork`, and broadcasts `CoreEvent::ArtworkReady`.
- **Connect Polling & DRM Fallback**: `SourcetifyAudioEngine::spawn_connect_poller` runs at 3s intervals (`CONNECT_POLL_INTERVAL_SECS = 3`) only when `SpotifyConnect` is active, backs off on `RateLimited`, and `SourcetifyAudioEngine` automatically falls back to `SpotifyConnect` on `SourcetifyError::AudioKeyDrmBlocked`.
- **Global Keyboard Shortcuts**: `main.rs:196-404` maps `Escape`, `F1`/`Ctrl+/`/`?`, `Ctrl+K`, `Ctrl+L`/`/`, `Ctrl+Shift+L`, `Ctrl+B`, `Ctrl+J`/`Ctrl+Shift+Q`, `Ctrl+Shift+D`, `Ctrl+,`, `Alt+Left/Right`, `Ctrl+Left/Right/Up/Down`, and single-key `Space`/`M`/`S`/`R`/`L`/`Q`/`Arrow*`/`Enter` guarded by `!captured_by_widget`.

---

## 3. Documentation & Backend Hardening Audit

- **Docs**: Audited [`docs/PHASES.md`](PHASES.md) and [`docs/LIVE_POC_GUIDE.md`](LIVE_POC_GUIDE.md). *(Cross-review fix verified)*: `docs/LIVE_POC_GUIDE.md` was updated to reference `SOURCETIFY_TEST_ACCESS_TOKEN`, matching [`crates/sourcetify-api/tests/live_smoke.rs`](../crates/sourcetify-api/tests/live_smoke.rs).
- **Backend Hardening**:
  - `sourcetify-auth` (`crates/sourcetify-auth`): concurrent `JoinSet` loopback listener ignores non-GET/empty preconnect probes, returns explicit `AddrInUse` error on port `8888`, and implements cooperative `cancel_login()` (`tokio::sync::watch`).
  - `sourcetify-api` (`crates/sourcetify-api`): implements `fetch_artwork_bytes` (5 MiB limit, 10s timeout, `http`/`https` validation, no auth header), `all_my_playlists`, and opt-in `#[ignore]` `tests/live_smoke.rs`.
  - `sourcetify-audio` (`crates/sourcetify-audio`): implements `play_context`, `poll_remote_state_quiet`, and `spawn_connect_poller`.
  - `sourcetify-cache` (`crates/sourcetify-cache`): persists `reduced_motion` and `pinned_playlist_ids` cleanly in `AppSettings`.

---

## 4. `--features native-librespot` Windows MSVC Status

Evaluated by `be-audio` on this Windows 11 MSVC host (`rustc 1.100.1`, documented in [`crates/sourcetify-audio/src/librespot_backend.rs`](../crates/sourcetify-audio/src/librespot_backend.rs#L158-L176)):
- `cargo check -p sourcetify-audio --features native-librespot` resolves `librespot 0.8.0` via crates.io without requiring a `protoc` binary (`protobuf-codegen`), **but** fails upstream inside `librespot-core v0.8.0` (`build.rs:16:27`) due to a transitive `vergen` / `vergen-lib` version split (`vergen-lib 0.1.6` vs `vergen-lib 9.1.0` pulled by `vergen-gitcl 1.0.8`):
  ```text
  error[E0277]: the trait bound `vergen::feature::build::Build: vergen_lib::entries::Add` is not satisfied
     --> librespot-core-0.8.0\build.rs:16:27
  ```
- Consequently, `native-librespot` remains **disabled by default** (`default = []` in `sourcetify-audio` and `sourcetify-app`) so the default workspace builds cleanly on Windows MSVC and runs playback seamlessly via **Spotify Connect**.

---

## 5. Workspace Verification Output (Windows PowerShell)

Commands run after all Phase 2 edits completed:

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
cargo test --workspace
$env:RUSTFLAGS = "-D warnings"; cargo check --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo build -p sourcetify-app
```

### Observed Results
- **`cargo test --workspace`**: **PASSED** (`exit code 0`, **61 passed, 0 failed, 1 ignored**):
  - `sourcetify-api` (unit): **12 passed**, 0 failed
  - `sourcetify-api` (`tests/live_smoke.rs`): 0 passed, 0 failed, **1 ignored** (`live_spotify_api_smoke_test`)
  - `sourcetify-app`: **1 passed**, 0 failed
  - `sourcetify-audio`: **14 passed**, 0 failed
  - `sourcetify-auth`: **11 passed**, 0 failed
  - `sourcetify-cache`: **15 passed**, 0 failed
  - `sourcetify-core`: **5 passed**, 0 failed
  - `sourcetify-ui`: **3 passed**, 0 failed
  - Doc-tests: 0 tests across all crates, 0 failed
- **`RUSTFLAGS="-D warnings" cargo check --workspace --all-targets`**: **PASSED** (`exit code 0`, 0 warnings, 0 errors across all 7 crates and root manifest).
- **`cargo clippy --workspace --all-targets -- -D warnings`**: **PASSED** (`exit code 0`, 0 clippy warnings, 0 errors across all 7 crates).
- **`cargo build -p sourcetify-app`**: **PASSED** (`exit code 0`).

---

## 6. Minor Phase 3 Polish Notes (Non-Blocking)

1. **Idle Toast Auto-Dismiss**: `toasts.retain` runs inside `on_frame_tick`; when playback is paused and `show_fps_hud == false`, `needs_frame_ticks()` rightly returns `false`, so an informational toast remains visible until the next interaction or `X` click. Phase 3 can add a lightweight one-shot async timer task (`Task::perform`) to expire toasts without waking 120Hz `window::frames()`.
2. **External URL Launcher in `sourcetify-ui`**: `spawn_open_url` in `sourcetify-ui/src/lib.rs` uses `cmd /C start "" <url>` on Windows (fine for `https://developer.spotify.com/dashboard` which has no `&`), whereas `sourcetify-app/src/runtime.rs` uses `open::that`. In Phase 3, route any query-string URLs through `open::that` to avoid `cmd.exe` `&` escaping issues.
3. **Inline Table Filter Shortcut (`Ctrl+F`)**: `main.rs` wires `Ctrl+L` / `/` to Search; Phase 3 should add widget `Id`-based `operation::focus` for `Ctrl+L` (Search input) and `Ctrl+F` (in-playlist filter input) plus `scroll_to` restoration on `GoBack`/`GoForward`.
