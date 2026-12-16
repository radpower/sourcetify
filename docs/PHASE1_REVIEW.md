# Sourcetify Phase 1 Code Review, Architecture & 120fps Performance Audit

> **Reviewer**: `reviewer` (Phase 1 Code Review, Architecture & 120fps Performance Analyst)  
> **Workspace**: `d:\Gemini Projects\Sourcetify` (`x86_64-pc-windows-msvc`, `edition = "2024"`, `resolver = "3"`)  
> **Verdict**: **PASSED (Ready for Phase 2)** — All 51 offline workspace unit tests pass, `RUSTFLAGS="-D warnings" cargo check --workspace --all-targets` passes with zero Rust compiler warnings, all design specs (`01`–`05`) are token- and keymap-aligned for 120fps `iced 0.14` (`wgpu`), and OAuth2 PKCE (`S256`) security checks pass.  
> **Toolchain Caveat**: `cargo-clippy.exe` (and `rustfmt`) are not installed on the local `stable-x86_64-pc-windows-msvc` toolchain; see Section 5.

---

## 1. Architecture & Cross-Crate Trait Compatibility Audit

Audited [`docs/ARCHITECTURE.md`](ARCHITECTURE.md) and [`crates/sourcetify-core`](../crates/sourcetify-core/src/lib.rs) (`models.rs`, `events.rs`, `error.rs`, `traits.rs`) against all 4 backend crates and the UI/app stubs:

| Contract (`sourcetify-core`) | Implementing / Consuming Crates | Compatibility & Findings |
| --- | --- | --- |
| **`AuthProvider`** | Implemented by `sourcetify_auth::SpotifyAuthProvider` (`crates/sourcetify-auth/src/lib.rs`); consumed as `Arc<dyn AuthProvider>` by `sourcetify_api::SpotifyWebApiClient` (`crates/sourcetify-api/src/client.rs`). | **Compatible.** `SpotifyWebApiClient` transparently retrieves tokens via `get_valid_access_token()` and retries once on HTTP `401` via `refresh_access_token()`. |
| **`SpotifyApi`** | Implemented by `sourcetify_api::SpotifyWebApiClient`; consumed as `Arc<dyn SpotifyApi>` by `sourcetify_audio::ConnectBackend` (`crates/sourcetify-audio/src/connect_backend.rs`). | **Compatible.** All profile, playlist, saved track, search, album, artist, device, and Connect playback control methods match trait signatures cleanly. |
| **`AudioEngine`** | Implemented by `sourcetify_audio::SourcetifyAudioEngine` (`crates/sourcetify-audio/src/engine.rs`). | **Compatible.** Runs on a dedicated non-blocking Tokio actor task (`mpsc` + `oneshot`), maintains an `RwLock<PlaybackSnapshot>` for lock-light `current_state()` and `interpolated_position_ms()`, broadcasts `CoreEvent::{TrackChanged, QueueUpdated, PlaybackStateChanged, DevicesUpdated, BackendFallback, Notification, Error}`, and handles `SourcetifyError::AudioKeyDrmBlocked` fallback to Spotify Connect. |
| **`CacheStore`** | Implemented by `sourcetify_cache::SourcetifyCache` (`crates/sourcetify-cache/src/lib.rs`). | **Compatible.** Implements all 15 async methods over `SqliteCache` (`WAL` mode via `spawn_blocking`), `ImageCache` (bounded RAM LRU + disk + off-thread `extract_dominant_rgb`), and `SettingsStore` (atomic TOML/JSON via `dirs`). |
| **`UiCommand` / `CoreEvent`** | Defined in `crates/sourcetify-core/src/events.rs` (`UI_COMMAND_CHANNEL_CAPACITY = 256`, `CORE_EVENT_CHANNEL_CAPACITY = 512`, `try_send_command()`). | **Compatible.** Zero-copy `Arc<[u8]>` artwork payloads (`CoreEvent::ArtworkReady`) and non-blocking `try_send` dispatch guarantee the UI thread never blocks on I/O. |
| **`SourcetifyError`** | Defined in `crates/sourcetify-core/src/error.rs` (`Clone`, `PartialEq`, `Eq`, `thiserror::Error`). | **Compatible.** Includes `AudioKeyDrmBlocked`, `RateLimited { retry_after_secs }`, `Unauthorized`, `NoActiveDevice`, `BackendUnavailable`, `CancelledOrTimeout`, `Network`, `Api`, `Cache`, `Config`, `NotFound`, `Channel`, `Io`, `Internal`. |

### Minor Phase 2/3 Integration Notes (Non-Blocking)
1. **Inherent `SourcetifyAudioEngine` Connect Methods**: `refresh_devices()` and `transfer_playback()` are exposed as inherent methods on `SourcetifyAudioEngine` (and on `SpotifyApi`), while `AudioEngine` trait covers playback/queue/backend/quality controls. Phase 2 `sourcetify-app` orchestrator wiring can invoke them directly on `SourcetifyAudioEngine` or route via `SpotifyApi`.
2. **`UiCommand::PlayContext`**: `UiCommand::PlayContext { context_uri, offset_index }` is defined in `sourcetify-core/src/events.rs`; in Phase 2, `sourcetify-app` should resolve context tracks (for native `librespot`) or call `SpotifyApi::play(..., Some(context_uri), ...)` (for Connect).
3. **Future `AppSettings` Fields**: Design docs (`01`, `02`, `05`) reference `reduced_motion` and `pinned_playlist_ids` persistence for Phase 2/3. Because `AppSettings` uses `#[serde(default)]`, adding these fields later remains backwards-compatible with Phase 1 TOML/JSON files.
4. **Cargo Manifest Unused Workspace Dependencies**: Root `Cargo.toml` defines `bytes`, `http-body-util`, `sourcetify-auth`, `sourcetify-api`, `sourcetify-audio`, and `sourcetify-cache` in `[workspace.dependencies]`, producing 6 benign Cargo manifest warnings until `sourcetify-app` wires the backend crates in Phase 2 (or `bytes`/`http-body-util` are pruned if unused).

---

## 2. Design System, Token Consistency & 120fps `iced 0.14` Audit

Audited all 5 specs in `docs/design/`:
- [`01-tokens-and-theme.md`](design/01-tokens-and-theme.md)
- [`02-shell-and-navigation.md`](design/02-shell-and-navigation.md)
- [`03-player-bar-and-controls.md`](design/03-player-bar-and-controls.md)
- [`04-views-and-virtual-lists.md`](design/04-views-and-virtual-lists.md)
- [`05-onboarding-auth-and-overlays.md`](design/05-onboarding-auth-and-overlays.md)

### Findings
1. **Canonical Rust Token Consistency**:
   - All downstream specs (`02`–`05`) strictly adopt the `Palette::*`, `Fonts::*`, `Typography::*`, `Spacing::*`, `Layout::*`, `Radius::*`, `Elevation::*`, `IconId::*`, `IconSize::*`, and `Motion::*` symbols defined in `01-tokens-and-theme.md` §7.
   - Zero raw hex literals appear in `02`–`05`.
   - Shared dimensions match globally: `TITLEBAR_HEIGHT = 40.0`, `PLAYER_BAR_HEIGHT = 90.0`, `SIDEBAR_WIDTH_EXPANDED = 260.0`, `SIDEBAR_WIDTH_COLLAPSED = 72.0`, `RIGHT_DRAWER_WIDTH = 320.0`, `STICKY_HEADER_HEIGHT = 64.0`, `TRACK_ROW_HEIGHT = 52.0`, `SIDEBAR_PLAYLIST_ROW_HEIGHT = 44.0`, `VIRTUAL_OVERSCAN_ROWS = 6`, `SCROLLBAR_WIDTH = 8.0`.
   - *Cross-review fix applied*: A keyboard shortcut discrepancy between `02-shell-and-navigation.md` and `05-onboarding-auth-and-overlays.md` (`Q`, `L`, `Ctrl+Shift+L`, `Ctrl+L` vs `Ctrl+F`, `F1`/`Ctrl+/`/`?`) was flagged during review and reconciled by `design-layout` and `design-modals` so both specs now match 100%.
2. **120fps (`<= 8.33 ms`) & Zero-Lag Guarantees**:
   - **On-demand frame ticks**: `iced::window::frames()` is subscribed only while playback, seekbar scrubbing, PKCE wait ring, `show_fps_hud`, or `<= 180 ms` transitions are active—dropping to `0%` CPU/GPU when idle.
   - **Virtualization**: Both the sidebar playlist list (`44.0 px` rows) and main track table (`52.0 px` rows) compute visible index slices + `VIRTUAL_OVERSCAN_ROWS` (`6`) with `Space` spacers (`O(visible_rows)` widgets for 10,000+ track playlists) and pre-formatted `CachedTrackRow` strings.
   - **Zero UI-thread I/O & GPU hygiene**: Dominant-color `[u8; 3]` extraction and image decoding run off-thread in `sourcetify-cache`; gradients live in `canvas::Cache`; `Elevation::OVERLAY_SHADOW` is restricted to L5 overlays; zero backdrop-blur shaders are used (`BG_STICKY_HEADER` / `SCRIM_MODAL` alpha surfaces instead); volume drag dispatches are throttled to `<= 16 ms`; seekbar uses monotonic `Instant` anchoring with `< 250 ms` drift deadband and `400 ms` post-seek anti-snapback guard.
3. **`iced 0.14` (`wgpu`) Feasibility**:
   - Verified `iced = "0.14"` (`wgpu`, `tokio`, `image`, `svg`, `canvas`, `advanced`) compiles cleanly in `crates/sourcetify-ui` and `crates/sourcetify-app`.
   - Phase 3 implementation notes: verify `iced::theme::Palette` fields against the exact `iced 0.14.0` struct when implementing `sourcetify_theme()`, and bundle/verify fallback fonts (`Inter` / `JetBrains Mono` vs Windows `Segoe UI Variable` / `Cascadia Mono`) if not installed on target machines.

---

## 3. Organization, Roadmap & Build Config Audit

Audited `org-roadmap` deliverables ([`README.md`](../README.md), [`docs/ROADMAP.md`](ROADMAP.md), [`docs/PHASES.md`](PHASES.md)) and `org-build` deliverables ([`Cargo.toml`](../Cargo.toml), [`.gitignore`](../.gitignore), [`rustfmt.toml`](../rustfmt.toml), [`clippy.toml`](../clippy.toml), [`docs/PERFORMANCE_BUDGET.md`](PERFORMANCE_BUDGET.md), [`crates/sourcetify-ui`](../crates/sourcetify-ui/src/lib.rs), [`crates/sourcetify-app`](../crates/sourcetify-app/src/main.rs)):

- **Repository & Build**: `.git` initialized; `.gitignore` ignores `/target/`, `*.db*`, `*.sqlite*`, `tokens.json`, `credentials.json`, `.env*`. Root `Cargo.toml` configures all 7 workspace members, `edition = "2024"`, `resolver = "3"`, `license = "MIT OR Apache-2.0"`, and `[profile.release]` (`lto = "thin"`, `codegen-units = 1`, `opt-level = 3`, `strip = true`).
- **Performance Budget**: [`docs/PERFORMANCE_BUDGET.md`](PERFORMANCE_BUDGET.md) clearly sets `<= 8.33 ms` frame budget (`update <= 0.50 ms`, `view <= 2.50 ms`, `wgpu <= 3.50 ms`), `<= 80 MB` idle RAM, `<= 400 ms` cold start, bounded LRU limits, Windows MSVC/Cargo `PATH` instructions, and default-off `native-librespot` feature gate.
- **Docs & Licensing**: `README.md`, `docs/ROADMAP.md`, and `docs/PHASES.md` accurately explain BYOA (`http://127.0.0.1:8888/callback`), Spotify Premium requirement, honest 320 kbps Ogg Vorbis (`librespot`) vs PlayPlay DRM Lossless FLAC + Spotify Connect fallback, and concrete Phase 2–4 gates. *(Note: `LICENSE-MIT` and `LICENSE-APACHE` files linked in `README.md` are scheduled for Phase 4 packaging in `docs/PHASES.md` and are not yet present in the repo root.)*

---

## 4. OAuth2 PKCE Security Audit (`crates/sourcetify-auth`)

Audited [`crates/sourcetify-auth/src/`](../crates/sourcetify-auth/src/lib.rs) (`pkce.rs`, `callback_server.rs`, `config.rs`, `token_store.rs`, `lib.rs`):

- **Zero Embedded Secrets / BYOA Compliance**: No `client_secret` is embedded or transmitted anywhere. `ClientId::parse` trims and rejects empty, short/overlong (`< 8` or `> 64`), whitespace, or non-`[A-Za-z0-9_-]` inputs to prevent query-parameter injection.
- **PKCE `S256`**: `generate_code_verifier()` reads 48 bytes from `rand::rngs::OsRng` and encodes with `URL_SAFE_NO_PAD` (64 chars). `derive_s256_challenge()` computes `BASE64URL_NO_PAD(SHA256(verifier))` (verified against the RFC 7636 Appendix B test vector). `code_challenge_method=S256` is always set.
- **CSRF `state` & Loopback Isolation**: `generate_state()` reads 24 CSPRNG bytes from `OsRng`. `validate_redirect_uri()` restricts callbacks strictly to `http://127.0.0.1:<port>/callback` (rejecting `localhost`, remote hosts, `https`, userinfo, queries, fragments, and port `0`). `validate_callback_target()` checks `constant_time_eq(returned_state, expected_state)` prior to code exchange, rejects OAuth `error` responses, escapes HTML error output (`escape_html`), ignores `/favicon.ico`, and enforces a listener deadline (`CancelledOrTimeout`).
- **Token Persistence**: `FileTokenStore` writes via `spawn_blocking` to a temp sibling file (`create_new(true)`, `0o600` on Unix) + `sync_all()` + atomic `rename()`, and `SpotifyAuthProvider` serializes concurrent refreshes behind `tokio::sync::Mutex`.
- *(Minor Phase 2 hardening note)*: On Windows, OS ACLs govern `auth_tokens.json` permissions; Phase 2/4 can optionally add Windows DPAPI encryption at rest if desired, and `await_callback` could ignore unexpected non-GET port probes rather than terminating the wait early.

---

## 5. Workspace Verification Results (Windows PowerShell)

Commands executed after all Phase 1 edits completed:

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
rustc --version
cargo --version
rustup component list --installed
cargo test --workspace
$env:RUSTFLAGS = "-D warnings"; cargo check --workspace --all-targets
cargo clippy --workspace --all-targets
```

### Observed Results
- **Toolchain**: `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)`
- **Installed Components**: `cargo-x86_64-pc-windows-msvc`, `rust-std-x86_64-pc-windows-msvc`, `rustc-x86_64-pc-windows-msvc`
- **`cargo test --workspace`**: **PASSED** (`exit code 0`, **51 passed, 0 failed, 0 ignored**):
  - `sourcetify-core`: **5 passed**, 0 failed (0 doc-tests)
  - `sourcetify-auth`: **9 passed**, 0 failed (0 doc-tests)
  - `sourcetify-api`: **9 passed**, 0 failed (0 doc-tests)
  - `sourcetify-audio`: **13 passed**, 0 failed (0 doc-tests)
  - `sourcetify-cache`: **15 passed**, 0 failed (0 doc-tests)
  - `sourcetify-ui`: 0 tests, 0 failed (0 doc-tests)
  - `sourcetify-app`: 0 tests, 0 failed
- **`RUSTFLAGS="-D warnings" cargo check --workspace --all-targets`**: **PASSED** (`exit code 0`, zero Rust compiler errors or warnings across all 7 crates; 6 Cargo workspace manifest warnings on unused `[workspace.dependencies]` entries noted in Section 1).
- **`cargo clippy --workspace --all-targets`**: **Not available on host toolchain** (`exit code 1`: `error: 'cargo-clippy.exe' is not installed for the toolchain 'stable-x86_64-pc-windows-msvc'. help: run 'rustup component add clippy' to install it`). Recommend running `rustup component add clippy rustfmt` in Phase 2 / CI setup so `clippy.toml` and `rustfmt.toml` are enforced automatically.

---

## 6. Phase 2 Readiness Summary

Phase 1 exit criteria are satisfied (with `clippy` component installation flagged for Phase 2/CI tooling):
1. All 7 workspace crates compile cleanly under `edition = "2024"` and `RUSTFLAGS="-D warnings"`.
2. All 51 offline unit tests across `sourcetify-core`, `sourcetify-auth`, `sourcetify-api`, `sourcetify-audio`, and `sourcetify-cache` pass deterministically without live network access.
3. All 5 design specifications (`docs/design/01`–`05`) are unified on canonical Rust tokens, keybindings, and a strict `<= 8.33 ms` (120fps) `iced 0.14` (`wgpu`) rendering model.
4. Ready to begin **Phase 2** (live BYOA PKCE validation, Web API -> SQLite sync, `--features native-librespot` Windows MSVC PoC + DRM fallback verification, and `sourcetify-app` runtime channel wiring).
