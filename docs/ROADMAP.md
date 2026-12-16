# Sourcetify Product & Engineering Roadmap

This roadmap defines Sourcetify's four-phase path from pure-Rust workspace foundations to a polished, 120fps `wgpu` desktop Spotify client for Windows 11.

---

## Guiding Principles

1. **Zero Browser Overhead**: 100% Rust (`iced 0.14` + `wgpu`), targeting **<= 8.33 ms** frame times (120fps) and **<= 80 MB** idle memory.
2. **Non-Blocking UI Guarantee**: No network I/O, disk I/O, SQLite queries, or image decoding on the render thread.
3. **BYOA & Zero Embedded Secrets**: Users register their own Spotify Developer App (`http://127.0.0.1:8888/callback`) and authenticate via OAuth 2.0 Authorization Code + PKCE (`S256`).
4. **Honest Playback Posture**: Native playback via `librespot` targets 320 kbps Ogg Vorbis; tracks blocked by proprietary PlayPlay DRM (including Lossless FLAC) automatically fall back to Spotify Connect.

---

## Phase 1: Architecture, Backend Foundations, Design System & Tooling

**Goal:** Establish the 7-crate Rust workspace, shared async contracts, tested offline/mockable backend crates, performance budget, and complete `iced 0.14` UI design specifications.

### Milestones
- **M1.1 — Workspace & Tooling**: Cargo workspace (`edition = "2024"`), lint/format rules, performance budget, and minimal runnable `sourcetify-ui` / `sourcetify-app` window stubs.
- **M1.2 — Core Contracts & Architecture**: Domain DTOs, `SourcetifyError`, `UiCommand`/`CoreEvent` message architecture, and async traits in `sourcetify-core`.
- **M1.3 — Backend Crates Implemented & Unit-Tested**:
  - `sourcetify-auth`: PKCE (`S256`), CSRF `state`, TCP loopback server on `127.0.0.1:8888/callback`, token store & refresh.
  - `sourcetify-api`: Async Spotify Web API client, pagination, DTO mapping, `429 Retry-After` backoff, `401` refresh hook.
  - `sourcetify-audio`: Non-blocking `AudioEngine` runtime, 120fps `interpolated_position_ms()` clock, queue/shuffle/repeat state machine, Spotify Connect backend, feature-gated `native-librespot` adapter with `AudioKeyDrmBlocked` fallback.
  - `sourcetify-cache`: Bundled SQLite (WAL mode) library cache + sub-millisecond search, bounded LRU + disk artwork cache, off-thread dominant-color extractor, TOML/JSON settings store.
- **M1.4 — Complete Design System**: Five 120fps-focused specs covering tokens/motion, desktop shell, player bar, virtualized views, and onboarding/modals.
- **M1.5 — Phase 1 Audit**: Cross-crate trait compatibility, security review, and full workspace compile/test/clippy verification.

### Deliverables
- `README.md`, `docs/ROADMAP.md`, `docs/PHASES.md`, `docs/ARCHITECTURE.md`, `docs/PERFORMANCE_BUDGET.md`
- `docs/design/01-tokens-and-theme.md` through `docs/design/05-onboarding-auth-and-overlays.md`
- Root `Cargo.toml`, `.gitignore`, `rustfmt.toml`, `clippy.toml`
- All 7 workspace crates under `crates/`
- `docs/PHASE1_REVIEW.md`

### Exit Criteria
- `cargo test --workspace` passes 100% with zero skipped or failing tests (offline/mocked, no live network required).
- `cargo clippy --workspace --all-targets` reports zero errors and resolves all actionable warnings.
- `sourcetify-app` launches a minimal `iced 0.14` (`wgpu`) window cleanly on Windows.
- All design docs share consistent Rust token names from `01-tokens-and-theme.md` and respect the 8.33 ms / 120fps frame budget.

---

## Phase 2: Real Auth & Audio Proof-of-Concept + Live Validation

**Goal:** Connect the Phase 1 backend crates to live Spotify services and local audio hardware, proving end-to-end BYOA authentication, Web API sync, native Ogg Vorbis playback, and DRM fallback before building the full UI.

### Milestones
- **M2.1 — Live BYOA OAuth PKCE Validation**: End-to-end sign-in against Spotify Accounts using a real user-created Client ID and `http://127.0.0.1:8888/callback`, verifying token persistence and automatic refresh across expiry.
- **M2.2 — Live Web API & SQLite Sync PoC**: Real pagination sync for `/me`, `/me/playlists`, `/playlists/{id}/tracks`, `/me/tracks`, and `/search` into `sourcetify-cache` WAL SQLite with rate-limit telemetry.
- **M2.3 — `native-librespot` Windows Build & WASAPI Playback PoC**: Enable `native-librespot` on Windows MSVC, document required build prerequisites (e.g., `protoc`/C toolchain if needed), and validate 320 kbps Ogg Vorbis local playback, seek, volume, and gapless/next transitions.
- **M2.4 — PlayPlay DRM & Connect Fallback Verification**: Validate real-world handling of `SourcetifyError::AudioKeyDrmBlocked` and seamless automatic switchover to Spotify Connect device playback without crashing or stalling the engine loop.
- **M2.5 — Runtime Orchestrator Wiring**: Wire `UiCommand` / `CoreEvent` channels inside `sourcetify-app` with a minimal headless/debug harness or thin test shell.

### Deliverables
- Verified Windows build recipe for `--features native-librespot`
- Live integration / smoke-test harness (opt-in `#[ignore]` or manual CLI runner requiring user Client ID)
- Validated token storage security & refresh lifecycle report
- Measured audio-engine latency, seek accuracy, and Connect fallback telemetry

### Exit Criteria
- A user with Spotify Premium and a BYOA Client ID can log in, sync playlists/liked tracks to SQLite, and play/pause/seek audio via both **Spotify Connect** and **`native-librespot` (320 kbps Ogg Vorbis)**.
- Encountering a PlayPlay/DRM-restricted track cleanly triggers `AudioKeyDrmBlocked` and falls back to Spotify Connect with an actionable `CoreEvent` notification.
- Zero UI-thread blocking during initial library sync or artwork fetching.

---

## Phase 3: Full `iced 0.14` (`wgpu`) 120fps Desktop UI Buildout

**Goal:** Implement the complete desktop experience in `crates/sourcetify-ui` and `crates/sourcetify-app` strictly following `docs/design/01`–`05` and the 8.33 ms frame budget.

### Milestones
- **M3.1 — Theme, Tokens & Custom Windows Shell**: Implement `tokens.rs` (`01-tokens-and-theme.md`), custom Windows 11 titlebar with snap/drag and history navigation, collapsible left sidebar with virtualized playlist list, and collapsible right drawer (Queue / Now Playing / Lyrics).
- **M3.2 — Virtualized Views & Local-First Search**: Implement Home, Instant Search (`< 1 ms` SQLite filtering + async Web API merge), Playlist/Album Detail with sticky header and off-thread dominant-color gradient, Artist screen, and **10,000+ row virtualized track table** with overscan buffer.
- **M3.3 — Persistent Player Bar & 120fps Seekbar**: Implement the 90px bottom player bar with hover art preview, like toggle, transport controls, Connect device picker, audio quality/backend badge (`OGG 320k · WASAPI` / `Connect · <Device>`), volume wheel control, and 120fps locally-interpolated seekbar.
- **M3.4 — Onboarding, Settings, Command Palette & Overlays**: Implement the BYOA Setup Wizard, PKCE browser-waiting/retry states, Settings modal (audio backend, output device, 120Hz/VSync toggle, FPS/RAM debug HUD, cache limits), `Ctrl+K` Command Palette, context menus, and DRM-fallback toasts.

### Deliverables
- Complete `crates/sourcetify-ui` component and view hierarchy
- Full `crates/sourcetify-app` application state machine wired to `sourcetify-core` traits
- Automated UI state tests and layout/virtualization stress benchmarks (10,000+ track fixtures)

### Exit Criteria
- Every screen and overlay specified in `docs/design/01`–`05` is functional and visually matches the token system.
- Scrolling a 10,000-track playlist, scrubbing the seekbar, and opening overlays maintain **<= 8.33 ms** frame times (120fps) on target Windows 11 GPU hardware.
- Progressive artwork fade-in and dominant-color background transitions occur with zero frame drops.

---

## Phase 4: Windows Integration, Profiling, Hardening & Release

**Goal:** Harden the client for daily-driver use on Windows 11, validate GPU/RAM budgets under real workloads, and ship the `v0.1.0` public release.

### Milestones
- **M4.1 — Windows System Integration**: Windows System Media Transport Controls (SMTC) & hardware media keys (Play/Pause/Next/Prev), rich taskbar/window icon metadata, and optional minimize-to-tray behavior.
- **M4.2 — GPU, Frame-Time & Memory Profiling**: Profile `wgpu` draw calls, GPU memory, idle/active RAM (`<= 80 MB` idle target), and p99 frame times across 120Hz monitors; optimize any hotspots or texture upload spikes.
- **M4.3 — Accessibility, Keyboard & Resilience Audit**: Full keyboard navigation verification, HiDPI scaling checks (100%–200% Windows display scaling), offline/network-drop recovery, and graceful shutdown/cache flush.
- **M4.4 — Packaging, CI/CD & `v0.1.0` Release**: GitHub Actions CI for `cargo test`, `cargo clippy`, `rustfmt`, Windows MSI/NSIS installer + portable ZIP builds, release notes, and public `v0.1.0` tag.

### Deliverables
- Windows SMTC & media-key integration
- Profiling report comparing measured p50/p99 frame times and idle/active RAM against `docs/PERFORMANCE_BUDGET.md`
- Signed/checksummed Windows installer and portable release artifacts
- `CHANGELOG.md` and `v0.1.0` GitHub release

### Exit Criteria
- Measured p99 frame time **<= 8.33 ms** during active scrolling and playback animations on 120Hz Windows 11.
- Idle RAM **<= 80 MB** (excluding optional cached artwork within user-configured bounds).
- Hardware media keys and Windows media overlay reflect track metadata and control playback reliably.
- Clean fresh-install experience from download -> BYOA Setup Wizard -> playback with zero manual terminal steps.
