<p align="center">
  <img src="assets/logo/sourcetify-logo.svg" alt="Sourcetify Logo" width="420" />
</p>

<p align="center">
  <strong>A 100% Rust, 120fps GPU-accelerated desktop Spotify client built with <code>iced</code> + <code>wgpu</code> — zero Chromium, zero CEF, zero Electron.</strong>
</p>

<p align="center">
  <a href="https://github.com/radpower/sourcetify">GitHub Repository</a> ·
  <a href="https://github.com/radpower/sourcetify/releases">Releases (<code>Sourcetify-Setup.exe</code>)</a> ·
  <a href="https://github.com/radpower/sourcetify/issues">Issues</a> ·
  <a href="docs/LIVE_POC_GUIDE.md">Live PoC Guide</a>
</p>

Sourcetify is an open-source, native desktop client focused on instant responsiveness, low memory overhead, and silky 120Hz UI rendering on Windows 11. Every network call, SQLite query, image decode, and audio operation runs off the UI thread so animations, scrolling, and seekbar updates never drop a frame.

---

## Mission & Architecture

Most desktop streaming clients embed a full web browser (Chromium/CEF), consuming hundreds of megabytes of RAM at idle and struggling with input latency or high-refresh-rate rendering. Sourcetify replaces the browser stack entirely with a pure-Rust architecture:

- **120fps GPU-Accelerated UI**: Built on [`iced`](https://iced.rs/) (`0.14`) with the `wgpu` backend, targeting a strict **<= 8.33 ms** frame budget (`120fps`) and **<= 80 MB** idle RAM.
- **Non-Blocking Core**: Strict separation between the synchronous render loop and background Tokio tasks via `UiCommand` and `CoreEvent` channels.
- **Local-First Library & Artwork Cache**: Embedded SQLite (`rusqlite` with WAL mode) and bounded in-memory LRU + disk artwork caching for sub-millisecond filtering across 10,000+ track playlists.
- **Modular Workspace**:
  - `crates/sourcetify-core` — Shared domain models, errors, commands/events, and async traits
  - `crates/sourcetify-auth` — OAuth 2.0 Authorization Code + PKCE (`S256`) and local loopback callback server
  - `crates/sourcetify-api` — Async Spotify Web API client with `429 Retry-After` backoff and `401` token refresh
  - `crates/sourcetify-audio` — Non-blocking playback engine, 120fps seekbar clock interpolation, Spotify Connect backend, and optional `librespot` adapter
  - `crates/sourcetify-cache` — SQLite store, artwork LRU/disk cache, off-thread dominant-color extractor, and user settings
  - `crates/sourcetify-ui` — Design tokens, 6 WCAG-AA themes, 120Hz spring engine, and `iced 0.14` views
  - `crates/sourcetify-updater` — GitHub Releases SemVer auto-updater with SHA-256 verification
  - `crates/sourcetify-installer` — Standalone per-user Windows installer (`Sourcetify-Setup.exe`)
  - `crates/sourcetify-app` — Desktop application entrypoint, SMTC media keys, and runtime wiring

For deeper technical details, see:
- [Architecture](docs/ARCHITECTURE.md)
- [Performance Budget](docs/PERFORMANCE_BUDGET.md)
- [Live PoC Guide](docs/LIVE_POC_GUIDE.md)
- [Roadmap](docs/ROADMAP.md)
- [Phase Plan & Checklist](docs/PHASES.md)
- [Release Checklist](docs/RELEASE_CHECKLIST.md)
- [Design System & UI Specs](docs/design/01-tokens-and-theme.md)

---

## Desktop Features, Themes & Keyboard Shortcuts

- **6 WCAG-AA Verified Themes (`ObsidianEmerald` to `DaylightCrisp`)**: Switch live in **Settings -> Display & Themes** or `Ctrl+K` between **Obsidian Emerald** (default), **AMOLED Pitch**, **Midnight Violet**, **Nord Frost**, **Sunset Ember**, and **Daylight Crisp** (high-contrast light mode), all tested to `>= 4.5:1` WCAG AA contrast.
- **120Hz Spring Motion Engine**: Sub-stepped `240Hz` spring physics (`UiAnimations`) drive sidebar collapse, queue drawer slides, modal entrances, route transitions, toast slides, and tactile play-button pulses at locked 120fps — automatically settling to **0% idle CPU/GPU** when animations complete (`reduced_motion` supported).
- **Windows 11 SMTC & Hardware Media Keys**: Integrates with Windows System Media Transport Controls (`souvlaki`) so hardware media keys (Play/Pause, Next, Previous, Stop, Seek) and the Windows volume/media flyout stay synchronized with playback.
- **10,000-Track Offline 120fps Stress Demo**: Test `O(visible)` virtualized playlist scrolling, `< 1 ms` local SQLite search, and 120fps locally-interpolated seekbar playback immediately from the Home screen, top bar, or `Ctrl+K` Command Palette — no Spotify login required.
- **GitHub Auto-Updater**: Checks [`radpower/sourcetify/releases`](https://github.com/radpower/sourcetify/releases) non-blockingly on startup or from **Settings -> Updates**, verifies SHA-256 checksums, streams download progress, and launches `--update` for seamless in-place upgrades.
- **Keyboard-First Workflow**:
  - `Ctrl+K` — Command Palette (navigation, theme switching, **Check for Updates**, **Load 10,000-Track Stress Demo**, **Toggle FPS / Frame-Time HUD**, playback, settings)
  - `Ctrl+L` or `/` — Jump to & focus Search
  - `Ctrl+F` — Focus inline filter inside the current playlist/album
  - `Ctrl+B` — Toggle left Library sidebar
  - `Ctrl+J` / `Ctrl+Shift+Q` — Toggle Queue drawer (`Ctrl+Shift+L` for Lyrics)
  - `F1` / `Ctrl+/` / `?` — Open full Keyboard Shortcuts cheat sheet

---

## Installation & Updates (Windows 11)

- **Recommended (`Sourcetify-Setup.exe`)**: Download `Sourcetify-Setup.exe` from [GitHub Releases](https://github.com/radpower/sourcetify/releases) and run it. It installs **per-user** into `%LOCALAPPDATA%\Programs\Sourcetify` (zero UAC prompt), creates Start Menu and Desktop shortcuts, registers an uninstaller in Windows Add/Remove Programs, and supports `--silent`, `--update`, and `--uninstall`.
- **Portable Binary**: Download standalone `sourcetify-app.exe` and verify against `SHA256SUMS.txt`.
- **In-App Updates**: Open **Settings -> Updates** (or click the top-bar `Update vX.Y.Z` pill when available) to inspect release notes, download with SHA-256 verification, and **Install & Restart**.

---

## Requirements

- **Spotify Premium Account**: Required by both Spotify's Connect Web API playback endpoints and native `librespot` streaming. Free-tier Spotify accounts cannot use Sourcetify for playback.
- **Your Own Spotify Developer App (BYOA)**: Sourcetify ships **no embedded Client ID or Client Secret** (see setup below).
- **OS & Toolchain (Development Builds)**: Windows 11 (MSVC) with Rust (`edition = "2024"`).

---

## BYOA Spotify Developer Setup

Sourcetify uses a **Bring Your Own App (BYOA)** model with **OAuth 2.0 Authorization Code + PKCE (`S256`)** and cryptographic CSRF `state` verification. Your credentials and tokens never leave your machine except when talking directly to Spotify's official auth and API endpoints.

1. Open the [Spotify Developer Dashboard](https://developer.spotify.com/dashboard) and sign in with your Spotify account.
2. Click **Create app**.
3. Fill in an **App name** (e.g., `Sourcetify Local`) and **App description**.
4. Under **Redirect URIs**, add this exact URI and click **Add**:
   ```text
   http://127.0.0.1:8888/callback
   ```
   > **Important:** Use `127.0.0.1` (not `localhost`) and port `8888` to match Sourcetify's local loopback callback listener.
5. Check **Web API** under APIs used, accept the terms, and click **Save**.
6. Open your new app's **Settings** and copy the **Client ID** (no Client Secret is needed for PKCE).
7. Launch Sourcetify, paste your **Client ID** into the BYOA Setup Wizard, and complete sign-in in your browser. Sourcetify listens momentarily on `http://127.0.0.1:8888/callback` to receive the authorization code and exchange it for tokens.

---

## Honest Audio Quality & Playback Notes

We want to be completely transparent about what open-source Spotify playback can and cannot do today:

- **Native Playback via `librespot` (`320 kbps Ogg Vorbis`)**:
  When built with the optional `native-librespot` feature, Sourcetify streams audio directly to your local output device (e.g., WASAPI on Windows) at up to **320 kbps Ogg Vorbis** — matching Spotify's "Very High" compressed tier.
- **Lossless FLAC & PlayPlay DRM Limitation**:
  Spotify's Lossless FLAC streams — as well as certain newer audio keys on specific accounts or tracks — are protected by Spotify's proprietary **PlayPlay DRM**. Open-source `librespot` cannot decrypt PlayPlay-protected streams without proprietary keys, and Sourcetify does not attempt to bypass DRM.
- **Automatic Spotify Connect Fallback**:
  If native playback encounters a DRM-gated track (`AudioKeyDrmBlocked`), or whenever you prefer remote playback, Sourcetify cleanly falls back to **Spotify Connect** via the Web API. You retain full 120fps browsing, search, queue management, and playback controls targeting any active Spotify Connect device (such as the official desktop/mobile client, smart speaker, or receiver).

---

## Building, Testing & CI (Windows PowerShell)

> **Note:** The optional `native-librespot` feature is disabled by default (`default = []`) so Windows MSVC builds compile quickly without extra native toolchain dependencies; see [docs/LIVE_POC_GUIDE.md](docs/LIVE_POC_GUIDE.md) for `--features native-librespot` details.

If `cargo` is not on your default `PATH`, prepend `%USERPROFILE%\.cargo\bin` first:

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"

# Format, lint, and run all workspace tests (mirrors .github/workflows/ci.yml on windows-latest)
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Build and run the optimized release binary (recommended for 120fps profiling)
cargo build --release -p sourcetify-app
cargo run --release -p sourcetify-app

# Build Sourcetify-Setup.exe + portable binary + SHA256SUMS.txt into dist\
powershell -ExecutionPolicy Bypass -File .\installer\build-installer.ps1
```

An Inno Setup 6 script is also provided at [`installer/sourcetify.iss`](installer/sourcetify.iss) (`iscc .\installer\sourcetify.iss`). GitHub Actions (`.github/workflows/ci.yml` and `.github/workflows/release.yml`) verifies formatting, strict clippy (`-D warnings`), workspace tests, and Windows release artifacts.

---

## Disclaimer & License

Sourcetify is an independent open-source project and is **not affiliated with, endorsed by, or sponsored by Spotify AB**. "Spotify" and related marks are trademarks of Spotify AB.

Dual-licensed under either of:
- [MIT License](LICENSE-MIT)
- [Apache License, Version 2.0](LICENSE-APACHE)

at your option (`MIT OR Apache-2.0` in `Cargo.toml`).
