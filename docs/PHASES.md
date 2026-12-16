# Sourcetify Phase Plan & Handoff Guide

This document tracks Sourcetify's **completed Phase 1–3 checklists** and the active **Phase 4 release checklist** leading to the public `radpower/sourcetify` `v0.1.0` release.

---

## 1. Phase 1 Checklist (Completed — Verified in `docs/PHASE1_REVIEW.md`)

- [x] Workspace `Cargo.toml`, `.gitignore`, `rustfmt.toml`, `clippy.toml`, `docs/PERFORMANCE_BUDGET.md`, and `sourcetify-ui` / `sourcetify-app` stubs
- [x] `README.md`, `docs/ROADMAP.md`, `docs/PHASES.md`, `docs/ARCHITECTURE.md`, and `crates/sourcetify-core` contracts
- [x] `docs/design/01-tokens-and-theme.md` through `05-onboarding-auth-and-overlays.md`
- [x] `sourcetify-auth`, `sourcetify-api`, `sourcetify-audio`, `sourcetify-cache` implemented (51 passing workspace tests)
- [x] `docs/PHASE1_REVIEW.md` signed off

---

## 2. Phase 2 Checklist (Completed — Verified in `docs/PHASE2_REVIEW.md`)

- [x] Root & crate manifests wired, `clippy`/`rustfmt` installed, `AppSettings` extended (`reduced_motion`, `pinned_playlist_ids`), `SourcetifyShell` & `UiState`/`UiMessage` contracts created
- [x] `docs/LIVE_POC_GUIDE.md` created and aligned with `crates/sourcetify-api/tests/live_smoke.rs` (`SOURCETIFY_TEST_ACCESS_TOKEN`)
- [x] Backend Phase 2 hardening (`sourcetify-auth` probe tolerance + cooperative `cancel_login`, `sourcetify-api` `fetch_artwork_bytes` + `all_my_playlists`, `sourcetify-audio` `play_context` + `spawn_connect_poller`, `sourcetify-cache` settings persistence)
- [x] Full `iced 0.14` (`wgpu`) UI modules (`tokens.rs`, `icons.rs`, `layout.rs`, `player_bar.rs`, `views.rs`, `modals.rs`) and `sourcetify-app` (`runtime.rs`, `main.rs`)
- [x] `docs/PHASE2_REVIEW.md` signed off (61 passing tests, 0 warnings)

---

## 3. Phase 3 Checklist (Completed — Verified in `docs/PHASE3_REVIEW.md`)

### A. Workspace, Licenses & CI (`org-build`, `org-roadmap`)
- [x] Added `souvlaki = "0.8"` (`0.8.3`) to root `Cargo.toml` & `crates/sourcetify-app/Cargo.toml`
- [x] Added `LICENSE-MIT` and `LICENSE-APACHE` at repository root
- [x] Added `.github/workflows/ci.yml` on `windows-latest` (`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo build --release -p sourcetify-app`)
- [x] Updated `docs/PHASES.md`, polished `README.md`, and created `docs/RELEASE_CHECKLIST.md`

### B. Core Redaction, Focus IDs, Scroll Restore & Timer Toasts (`org-arch`)
- [x] Redacted `fmt::Debug` on `AuthTokens` and `PkceChallenge` (`"[REDACTED]"`)
- [x] Added `UiCommand::OpenExternalUrl` and `UiCommand::LoadDemoLibrary`
- [x] Exported stable widget `Id` helpers (`search_input_id()`, `table_filter_input_id()`, `command_palette_input_id()`, `main_scrollable_id()`, `sidebar_scrollable_id()`), `operation::focus`, `scroll_positions` save/restore, one-shot `Task::perform` toast expiry (0% idle wakeup), and `PALETTE_COMMANDS` sync

### C. UI Polish, Focus Rings, Equalizer & Unit Tests (`design-*`)
- [x] `tokens.rs` & `icons.rs`: focus-ring helpers, `equalizer_bar_heights`, WCAG AA contrast tests, and 47 SVG handle tests
- [x] `layout.rs`, `player_bar.rs`, `views.rs`, `modals.rs`: scrollable/focus IDs, `"10k Demo"` CTAs, queue/stream polish, hover seekbar/volume animations + clamping tests, equalizer indicator, SMTC status card, and Command Palette filter tests (17 `sourcetify-ui` tests passing)

### D. Backend Hardening, 10k Demo Mode & Windows SMTC (`be-*`)
- [x] `sourcetify-auth`: `Debug` redaction test, concurrent refresh deduplication test, `examples/login_poc.rs` (13 tests passing)
- [x] `sourcetify-api`: `all_playlist_tracks` bounded pagination + zero bearer-token logging test (16 unit tests passing; 1 `#[ignore]` live smoke test)
- [x] `sourcetify-audio`: resolved `--features native-librespot` `vergen` build issue on Windows MSVC (`librespot 0.8.0` wired under `native-librespot`, 15 tests passing) and implemented offline `sourcetify:demo:` playback mode (16 default tests passing)
- [x] `sourcetify-cache`: 10,000-track SQLite local search benchmark test (16 tests passing)
- [x] `sourcetify-app`: `media_controls.rs` (Windows SMTC via `souvlaki`), `demo.rs` + `runtime.rs` (`open::that`, 10k offline generator, SMTC sync), and `main.rs` shortcut/HWND wiring (6 tests passing)

### E. Phase 3 Review Gate (`reviewer`)
- [x] `docs/PHASE3_REVIEW.md` signed off (`cargo fmt --all -- --check`: exit 0; `cargo clippy --workspace --all-targets -- -D warnings`: 0 warnings; `cargo test --workspace`: 89 passed; `target\release\sourcetify-app.exe`: 23.6 MB)

---

## 4. Phase 4 Checklist: Font Fix, 6 Themes, 120Hz Springs, Auto-Updater, Installer & `v0.1.0` Release

### A. Brand Logo, Windows Font Fix & `ThemePalette` (`design-tokens`, `design-themes`, `anim-120hz`)
- [ ] **Windows Font Fix (`crates/sourcetify-ui/src/tokens.rs`)**: replace unbundled `"Inter"` / `"JetBrains Mono"` and `Weight::Semibold` / `Weight::Medium` with Windows `Segoe UI` / `Consolas` (`Weight::Normal` / `Weight::Bold`) + unit test forbidding regressions
- [ ] **`ThemePalette` Contract (`tokens.rs`)**: parameterize style helpers on `&'static ThemePalette` and add `clamp_dominant_tint_for_theme(rgb, is_light)`
- [ ] **Open-Source × Sound-Waves Brand Assets (`assets/logo/`, `icons.rs`)**: create `sourcetify-icon.svg`, `sourcetify-logo.svg`, `sourcetify-256.png`, and multi-size `sourcetify.ico`; update `IconId::BrandLogo`
- [ ] **6 WCAG-AA Themes (`crates/sourcetify-ui/src/themes.rs`)**: `ObsidianEmerald`, `AmoledPitch`, `MidnightViolet`, `NordFrost`, `SunsetEmber`, `DaylightCrisp` (`is_light: true`), with unit tests asserting `>= 4.5:1` contrast across all 6 themes
- [ ] **120Hz Spring Motion Engine (`crates/sourcetify-ui/src/animations.rs`)**: `Spring` (240Hz sub-stepping, `dt <= 0.033s`) and `UiAnimations` (sidebar, drawer, modal, view transition, play pulse, toast slide, ambient phase) settling cleanly to 0% idle CPU/GPU + unit tests

### B. Core Models, UI Wiring & 4 UI Category Modules (`org-arch`, `design-layout`, `design-player`, `design-views`, `design-modals`)
- [ ] `crates/sourcetify-core`: add `ThemeId`, `UpdateInfo`, `UpdateStatus`, `AppSettings::{theme, auto_check_updates}`, `UiCommand::{CheckForUpdates, DownloadUpdate, InstallUpdate}`, and `CoreEvent::UpdateStatusChanged`
- [ ] `crates/sourcetify-ui/src/lib.rs` & `state.rs`: wire `themes` + `animations`, `SourcetifyShell::theme()`, `needs_frame_ticks()` -> `anim.is_animating(is_playing)`, `on_frame_tick`, transition triggers, and theme/update `PALETTE_COMMANDS`
- [ ] `layout.rs`, `player_bar.rs`, `views.rs`, `modals.rs`: migrate 100% to `themes::palette(state.settings.theme)`, wire 120Hz spring values, render `IconId::BrandLogo`, add top-bar `"Update vX.Y.Z"` pill, Settings **Theme Picker gallery** (6 cards with 3-color swatches), and Settings **Updates panel**

### C. Auto-Updater, Windows Installer & Runtime (`be-api`, `be-auth`, `be-cache`)
- [ ] `crates/sourcetify-updater` (`be-api`): `radpower/sourcetify` GitHub Releases checker (`check_latest_release`), SemVer comparison, streaming `download_update` + `verify_sha256`, detached `--update` `launch_installer`, and offline unit tests
- [ ] `crates/sourcetify-installer` & `installer/build-installer.ps1` (`be-auth`): standalone per-user (`%LOCALAPPDATA%\Programs\Sourcetify`, zero UAC) `Sourcetify-Setup.exe` (`embed-app` feature, Start Menu/Desktop `.lnk`, Add/Remove Programs registry, `--silent`/`--update`/`--uninstall`), plus `dist\` build & `dist\SHA256SUMS.txt`
- [ ] `crates/sourcetify-cache` & `crates/sourcetify-app` (`be-cache`): persist `AppSettings::{theme, auto_check_updates}`, wire `sourcetify-updater` in `runtime.rs`, and decode `assets/logo/sourcetify-256.png` via `iced::window::icon::from_rgba` in `main.rs`

### D. Build, Packaging, Docs & GitHub Release (`org-build`, `org-roadmap`, `reviewer`)
- [ ] `.gitignore` (`dist/`), root `Cargo.toml` (`sourcetify-updater`, `sourcetify-installer`, `winresource`), `crates/sourcetify-app/build.rs` (`sourcetify.ico`), `.github/workflows/ci.yml`, and `.github/workflows/release.yml`
- [x] `installer/sourcetify.iss` (Inno Setup 6 per-user script), updated `README.md` (`sourcetify-logo.svg`, `radpower/sourcetify` links, 6 themes, 120Hz springs, installer & updater docs), updated `docs/PHASES.md`, and updated `docs/RELEASE_CHECKLIST.md`
- [ ] `docs/PHASE4_REVIEW.md` signed off (`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `.\installer\build-installer.ps1` producing `dist\sourcetify-app.exe`, `dist\Sourcetify-Setup.exe`, `dist\SHA256SUMS.txt`)
- [ ] Clean git commit, public GitHub repository `radpower/sourcetify` pushed to `main`, and `v0.1.0` GitHub Release published
