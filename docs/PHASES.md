# Sourcetify Phase Plan & Release History

This document tracks Sourcetify's **completed `v0.1.0` (`iced 0.14`) milestones** (archived on `legacy-native-client`) and the active **`v0.2.0` Spicetify-Style Rust Patcher & Tauri v2 Studio** checklist.

---

## 1. Phase 1 Checklist (`v0.1.0` — Completed, `docs/PHASE1_REVIEW.md`)

- [x] Workspace `Cargo.toml`, `.gitignore`, `rustfmt.toml`, `clippy.toml`, `docs/PERFORMANCE_BUDGET.md`, and initial `iced` stubs
- [x] `README.md`, `docs/ROADMAP.md`, `docs/PHASES.md`, `docs/ARCHITECTURE.md`, and `crates/sourcetify-core` contracts
- [x] `docs/design/01-tokens-and-theme.md` through `05-onboarding-auth-and-overlays.md`
- [x] `sourcetify-auth`, `sourcetify-api`, `sourcetify-audio`, `sourcetify-cache` (51 passing tests)
- [x] `docs/PHASE1_REVIEW.md` signed off

---

## 2. Phase 2 Checklist (`v0.1.0` — Completed, `docs/PHASE2_REVIEW.md`)

- [x] `sourcetify-ui` (`tokens.rs`, `icons.rs`, `layout.rs`, `player_bar.rs`, `views.rs`, `modals.rs`) & `sourcetify-app` (`runtime.rs`, `main.rs`)
- [x] `docs/LIVE_POC_GUIDE.md` aligned with `crates/sourcetify-api/tests/live_smoke.rs`
- [x] `docs/PHASE2_REVIEW.md` signed off (61 passing tests, 0 warnings)

---

## 3. Phase 3 Checklist (`v0.1.0` — Completed, `docs/PHASE3_REVIEW.md`)

- [x] Windows SMTC (`souvlaki`), 10k offline Stress Demo + SQLite benchmark, `--features native-librespot` Windows build fix, `Debug` redaction, `LICENSE-MIT`, `LICENSE-APACHE`, `.github/workflows/ci.yml`, `docs/RELEASE_CHECKLIST.md`
- [x] `docs/PHASE3_REVIEW.md` signed off (89 passing tests, 23.6 MB release `.exe`)

---

## 4. Phase 4 Checklist (`v0.1.0` — Completed, `docs/PHASE4_REVIEW.md` & `legacy-native-client`)

- [x] Windows font fix (`Segoe UI` / `Consolas`), `ThemePalette`, 6 WCAG-AA themes (`themes.rs`), 120Hz spring engine (`animations.rs`)
- [x] Open-Source × Sound-Waves logo assets (`assets/logo/sourcetify-{icon.svg,logo.svg,256.png,.ico}`) & Windows resource embedding (`build.rs`)
- [x] `crates/sourcetify-updater` (GitHub Releases SemVer, SHA-256 verification, detached `--update`) & `crates/sourcetify-installer` (`Sourcetify-Setup.exe`) + `installer/sourcetify.iss`
- [x] `docs/PHASE4_REVIEW.md` signed off (123 passing tests, `.\installer\build-installer.ps1` green)
- [x] Public GitHub repo `radpower/sourcetify` created and `v0.1.0` published (`c48c2a3`)

---

## 5. `v0.2.0` Pivot Checklist: Spicetify-Style Rust Patcher & Tauri v2 Studio

### A. Archive, Scaffold & Docs (`org-build`, `org-roadmap`)
- [x] Archive `v0.1.0` `iced` client on `legacy-native-client` branch and push to `origin/legacy-native-client`
- [x] Remove legacy `iced` crates (`sourcetify-{app,ui,core,api,audio,auth,cache}`), update `.gitignore` (`ui/node_modules/`, `ui/dist/`) & root `Cargo.toml` (`version = "0.2.0"`, `members = ["crates/sourcetify-patcher", "crates/sourcetify-updater", "crates/sourcetify-installer", "src-tauri"]`)
- [x] Scaffold `ui/` (Vite + React 19 + TypeScript + Tailwind v4 + Framer Motion + `@fontsource-variable/*`) and `npm.cmd install`
- [x] Scaffold `src-tauri/` (`Cargo.toml`, `tauri.conf.json`, `capabilities/default.json`, `build.rs`)
- [x] Update `.github/workflows/ci.yml` & `.github/workflows/release.yml` for Node 22 + `ui/` build + Rust checks + `installer/build-installer.ps1`
- [x] Update `installer/sourcetify.iss` to `0.2.0` (`Sourcetify — Spicetify-Style Rust Patcher & Studio`)
- [x] Update `README.md`, `docs/ARCHITECTURE.md`, and `docs/PHASES.md` for `v0.2.0` (including `legacy-native-client` reference)

### B. Pure-Rust Patcher, Standalone Updater, Installer & Tauri IPC (`be-api`, `be-cache`, `be-auth`)
- [ ] `crates/sourcetify-patcher`:
  - `detect.rs` (official Spotify auto-detect + `WindowsApps\SpotifyAB.*` Store sandbox detection + `xpui.spa` SHA-256 + `Stock`/`Patched`/`NeedsRepatch`)
  - `backup.rs` (SHA-256 verified backup in `%LOCALAPPDATA%\Sourcetify\backups\` + atomic `restore_stock()`)
  - `spa.rs` (pure-Rust `zip` patcher injecting `sourcetify/theme.css`, `sourcetify/perf.css`, `sourcetify/extensions.js`, idempotent `<!-- sourcetify:start --> ... <!-- sourcetify:end -->`)
  - `prefs.rs` (`app.enable-developer-mode=true`), `catalog.rs` (6 themes, 7 extensions/Anti-Lag tweaks, 3 motion profiles, custom CSS), `config.rs` (`%LOCALAPPDATA%\Sourcetify\config.json`), and offline `tempfile` mock `xpui.spa` tests
- [ ] `crates/sourcetify-updater`: decouple from `sourcetify-core` (standalone `UpdateInfo`, `UpdateStatus`, `UpdaterError` with `serde`), verify `cargo test -p sourcetify-updater`
- [ ] `src-tauri/src/{main.rs, lib.rs, commands.rs}`: Tauri v2 IPC (`get_system_state`, `detect_spotify`, `set_custom_spotify_path`, `save_config`, `apply_patch`, `restore_stock`, `launch_spotify`, `open_external_url`, `check_for_updates`, `download_update` + `"update-progress"` event, `install_update`, `get_app_version`)
- [ ] `crates/sourcetify-installer` & `installer/build-installer.ps1`: update banner to `v0.2.0`, build `ui/` (`npm.cmd run build`) -> `cargo build --release -p sourcetify-app` -> `cargo build --release -p sourcetify-installer --features embed-app` -> `dist\` + `dist\SHA256SUMS.txt`

### C. Superino-Grade 120Hz Frontend (`design-tokens`, `design-themes`, `anim-120hz`, `design-layout`, `design-views`, `design-modals`)
- [ ] `ui/src/styles/{tokens.css, global.css}`, `BrandLogo.tsx`, `ui/public/favicon.svg`: bundled `@fontsource-variable/*` fonts, `#000000`/`#050505`/`#0a0a0a`/`#7fe3c4` Superino tokens + 6 `[data-theme]` palettes
- [ ] `ui/src/themes/presets.ts`, `ThemesView.tsx`, `LiveSpotifyPreview.tsx`: 6 themes, interactive mini-Spotify preview, Custom CSS editor, `Sync Studio Theme`, `Apply Theme to Spotify`
- [ ] `ui/src/motion/springs.ts`, `MotionLabView.tsx`, `FpsBadge.tsx`: GPU-composited `framer-motion` springs (`transform`/`opacity`), rolling `requestAnimationFrame` `FpsBadge`, and interactive 120Hz Spring Physics Playground
- [ ] `ui/src/{main.tsx, App.tsx, lib/tauri.ts}`, `Titlebar.tsx`, `Sidebar.tsx`: Tauri IPC + safe browser fallback, 42px frameless titlebar, 232px sidebar with `layoutId="sidebar-active"`, `AnimatePresence` route transitions
- [ ] `DashboardView.tsx`, `ExtensionsView.tsx`, `SettingsUpdatesView.tsx`, `ToastStack.tsx`: Bento dashboard + Store warning + Anti-Lag preset, 7 extension cards + sticky Apply bar, GitHub Auto-Updater + SHA-256 backups, and spring toast stack

### D. `v0.2.0` Review Gate & GitHub Release (`reviewer`, `org-build`)
- [ ] `Set-Location ui; npm.cmd run build`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and `.\installer\build-installer.ps1` all exit `0`
- [ ] `docs/V020_REVIEW.md` signed off (`[ready-for-github-v020]`)
- [ ] Clean commit on `main`, pushed to `origin main`, and `v0.2.0` GitHub Release published with `dist/Sourcetify-Setup.exe`, `dist/sourcetify-app.exe`, and `dist/SHA256SUMS.txt`
