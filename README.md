<p align="center">
  <img src="assets/logo/sourcetify-logo.svg" alt="Sourcetify Logo" width="420" />
</p>

<p align="center">
  <strong>Sourcetify v0.7.1 — Pure-Rust Spotify Patcher, Live WASAPI Spectrum EQ, Optimizer &amp; 120Hz Tauri v2 Studio for Windows.</strong>
</p>

<p align="center">
  <a href="https://github.com/radpower/sourcetify/releases/latest">
    <img src="https://img.shields.io/github/v/release/radpower/sourcetify?style=flat-square&amp;color=7fe3c4&amp;labelColor=0a0a0d&amp;label=release" alt="Latest Release" />
  </a>
  <img src="https://img.shields.io/badge/platform-Windows%2011-0a0a0d?style=flat-square&amp;logo=windows&amp;logoColor=7fe3c4" alt="Windows 11" />
  <img src="https://img.shields.io/badge/stack-Tauri%20v2%20%2B%20Rust%20%2B%20React%2019-0a0a0d?style=flat-square&amp;logo=rust&amp;logoColor=7fe3c4" alt="Tauri v2 + Rust + React 19" />
  <img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-0a0a0d?style=flat-square" alt="License" />
</p>

<p align="center">
  <a href="https://github.com/radpower/sourcetify">GitHub Repository</a> ·
  <a href="https://github.com/radpower/sourcetify/releases/latest">Download (<code>Sourcetify-Setup.exe</code>)</a> ·
  <a href="https://github.com/radpower/sourcetify/issues">Issues</a> ·
  <a href="docs/ARCHITECTURE.md">Architecture</a> ·
  <a href="docs/COMMUNITY_EXTENSIONS.md">Extensions SDK</a>
</p>

<p align="center">
  <img src="assets/screenshots/sourcetify-dashboard.png" alt="Sourcetify v0.7.1 Studio Dashboard" width="100%" />
</p>

Sourcetify transforms the official Windows Spotify Desktop client (`v1.3.13+`) with **14 curated themes + custom theme builder**, a **Progressive Seekbar Spectrum EQ** driven by real-time Windows WASAPI loopback FFT audio capture, a **Spotify Health &amp; Cache Optimizer**, **23 built-in extensions**, a **Floating OLED Mini-Player**, and **SHA-256 verified backup/restore** — all controlled from a zero-bloat **Tauri v2 + React + Tailwind v4 Studio** powered by a pure-Rust `.spa` patcher (`sourcetify-patcher`).

> **Looking for the standalone `iced` + `wgpu` native Rust client (`v0.1.0`)?**
> Archived on the [`legacy-native-client`](https://github.com/radpower/sourcetify/tree/legacy-native-client) branch and the [`v0.1.0` release](https://github.com/radpower/sourcetify/releases/tag/v0.1.0). Since **v0.2.0**, Sourcetify patches the official Spotify Desktop client so you keep official playback, Spotify Connect, high-quality audio, and hardware media keys with zero DRM friction.

---

## What's New in v0.7.1

- **Progressive Seekbar Spectrum EQ:** The live spectrum visualizer now sits directly above Spotify's playback seekbar, revealing left-to-right as the song advances — combining live 24-band WASAPI FFT reactivity at the playhead with the recorded contour of the track. The in-app Live Preview matches 1:1.
- **Floating OLED Mini-Player Fix:** Resolved the blank white window issue caused by Tauri v2 percent-encoding `#` in `index.html#/mini-player` and missing `"mini-player"` IPC permissions in `capabilities/default.json`. Opens cleanly on a dark `#060609` surface with immediate playback polling.
- **Accurate Spotify RAM Reporting:** Fixed `tasklist /FO CSV` parsing across locale-specific thousands separators (commas, dots, spaces) so RAM usage reports accurately.

---

## Key Features

### 1. Real-Time Audio & Visual Studio
- **Progressive Seekbar Spectrum EQ:** Live canvas waveform directly above `[data-testid="playback-progressbar"]` powered by a local Windows WASAPI loopback **1024-pt FFT + adaptive AGC** bridge (`127.0.0.1:42913`), with smooth play/pause fallback when idle.
- **24-Band Cinema & Lyrics Visualizer:** Full-width reactive frequency visualizer in Cinema Mode (`F11`) and fullscreen lyrics view.
- **14 Built-In Themes + Custom Theme Builder:** `noir-emerald`, `amoled-pitch`, `midnight-violet`, `nord-frost`, `sunset-ember`, `daylight-crisp`, `spotify-classic`, `catppuccin-mocha`, `dracula-night`, `tokyo-night`, `rose-pine`, `gruvbox-warm`, `cyberpunk-2077`, and `star-wars-sith` — plus full Custom Palette creator and **Custom CSS** injection.
- **Visual Customizer Presets:** **8 Player Bar styles**, **5 Button styles**, **6 PFP Avatar Frames** (conic-gradient rings), **6 Fonts** (including offline embedded `.woff2` Geist, Space Grotesk & Geist Mono), and **3 Tracklist Densities** (`compact`, `default`, `comfortable`).
- **Dynamic Album-Art Accent & Ambient Now-Playing Panel:** Safely extracts vibrant cover colors (CORS-clean probe) and applies a subtle blurred backdrop strictly inside the right Now Playing panel.

### 2. Spotify Performance, Debloat & Privacy
- **Spotify Health & Optimizer Dashboard:** Live process count, RAM usage, disk cache/storage footprint, 1-click **Clear Cache** (never touches `Users/` or `prefs`), **Restart Clean**, and direct `prefs` tuning for storage cache cap and hardware acceleration.
- **Zero-Video & Canvas Blocker:** Mutes, pauses, and hides heavy looping Canvas/video streams to reduce GPU/CPU load and bandwidth.
- **Telemetry Blocker:** Blocks non-essential Spotify analytics/logging endpoints (`event-sender`, `gabo-receiver-service`, `log2.spotify.com`, `pixel.spotify.com`, `adeventtracker.spotify.com`) without touching auth or playback.
- **6 Modular UI Debloat Flags:** Toggle Switch-to-Video, Merch/Concerts, What's New, Friend Activity, Install/Explore Premium pills, and About the Artist independently.
- **Anti-Lag Canvas Engine & 120Hz Motion:** Strips heavy backdrop blurs and drives GPU-composited transitions (`snappy-120hz`, `silky-spring`, `instant`) plus an optional live FPS & frame-time HUD pill.

### 3. Desktop Companion & Power Tools
- **Floating OLED Mini-Player:** Always-on-top compact window with 16-band live WASAPI visualizer, track metadata, and playback controls.

<p align="center">
  <img src="assets/screenshots/sourcetify-mini-player.png" alt="Sourcetify Floating OLED Mini-Player" width="380" />
</p>
- **Global Windows Media Hotkeys:** `Ctrl+Alt+Space` (Play/Pause), `Ctrl+Alt+Left/Right` (Prev/Next), `Ctrl+Alt+M` (Toggle Mini-Player).
- **Command Palette (`Ctrl+K`):** Instant keyboard navigation and actions directly inside Spotify.
- **HD Cover Art Lightbox:** Click the Now Playing cover to inspect full-resolution artwork.
- **Everyday Enhancements:** Volume `%` & fine scroll, Sleep Timer, 1-click Lyrics Copy, Auto-Skip keywords, Quick Copy Track (`Ctrl+Shift+C`), Music-Only Home Focus, and **100% Local Listening Stats**.
- **Saved Profiles & System Tray:** Save/load full visual presets, minimize to System Tray with Startup Minimized option, and rely on the **Auto-Repatch Watcher** after Spotify updates.

### 4. Pure-Rust Patcher & Safety (`crates/sourcetify-patcher`)
- **Spotify `v1.3.13+` Encore & Runtime Override Engine:** Injects `/sourcetify/theme.css`, `/sourcetify/perf.css`, and `/sourcetify/extensions.js` with a debounced `MutationObserver` so lazy chunks never break your theme.
- **SHA-256 Verified Backup & Restore:** Stores verified stock `xpui.spa` and `prefs` backups in `%LOCALAPPDATA%\Sourcetify\backups\`, with 1-click **Restore Stock** and **Backup Bundle (`.zip`)** export.
- **Safe Mode Patch:** Quickly patch with minimal safe defaults if a custom plugin or CSS causes trouble.
- **Microsoft Store Guard:** Automatically detects unsupported sandboxed installs (`WindowsApps\SpotifyAB.*`) and links to the official installer.

### 5. Community Extensions SDK & Conflict Guard
- **In-App Plugin Studio:** Manage drop-in plugins from `%LOCALAPPDATA%\Sourcetify\extensions\` or directly in the **Extensions** tab (`+ New Extension`, `Import .js / .zip`, `Open Folder`).
- **Isolated `window.Sourcetify` SDK:** Exposes `onDomChange`, `getCurrentTrack`, `isPlaying`, `addPlayerWidget`, `injectCss`, and `showToast` inside an error-boundary IIFE.
- **Plugin Conflict Guard:** Statically audits user extensions for layout-breaking selectors (e.g. `[data-testid*="ad"]`, blanket hides, `document.write`, or tight `<50ms` intervals) before patching.
- Full guide: [`docs/COMMUNITY_EXTENSIONS.md`](docs/COMMUNITY_EXTENSIONS.md).

### 6. Windows Installer & GitHub Auto-Updater
- **`Sourcetify-Setup.exe` (`crates/sourcetify-installer`):** Per-user install into `%LOCALAPPDATA%\Programs\Sourcetify` (no UAC prompt), Start Menu & Desktop shortcuts, Add/Remove Programs uninstaller, and `--silent`, `--update`, `--uninstall` modes.
- **GitHub Auto-Updater (`crates/sourcetify-updater`):** SemVer checks against [`radpower/sourcetify/releases`](https://github.com/radpower/sourcetify/releases), streaming progress, SHA-256 verification, and 1-click **Install & Restart**.

---

## Workspace Layout

- `crates/sourcetify-patcher` — Spotify detection, SHA-256 backup/restore, `xpui.spa` patcher, `prefs` tuning, health/cache optimizer, stats, profiles, theme/extension catalog, and Plugin Conflict Guard
- `crates/sourcetify-updater` — GitHub Releases SemVer checker, downloader, SHA-256 verifier, and `--update` launcher
- `crates/sourcetify-installer` — Per-user Windows installer (`Sourcetify-Setup.exe`)
- `src-tauri` (`sourcetify-app`) — Tauri v2 desktop host, WASAPI loopback FFT audio bridge, global hotkeys, system tray, floating Mini-Player, and IPC commands
- `ui/` — React 19 + TypeScript + Vite + Tailwind CSS v4 + Framer Motion Studio frontend

Docs: [Community Extensions SDK](docs/COMMUNITY_EXTENSIONS.md) · [Architecture](docs/ARCHITECTURE.md) · [Release Checklist](docs/RELEASE_CHECKLIST.md)

---

## Installation (Windows 11)

1. Ensure the **official Spotify Desktop** client (not the Microsoft Store version) is installed.
2. Download **`Sourcetify-Setup.exe`** from the [latest GitHub Release](https://github.com/radpower/sourcetify/releases/latest) (or portable `sourcetify-app.exe` and verify against `SHA256SUMS.txt`).
3. Run `Sourcetify-Setup.exe` — installs per-user into `%LOCALAPPDATA%\Programs\Sourcetify` with no administrator prompt.
4. Open **Sourcetify**, pick your theme and tweaks, and click **Apply Patch**.

---

## Building, Testing & CI (Windows PowerShell)

In Windows PowerShell 5.1, use `;` (not `&&`) and `npm.cmd`:

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"

# 1. Build the React + Tailwind v4 Studio frontend
Set-Location ui
npm.cmd ci
npm.cmd run build
Set-Location ..

# 2. Format, lint, and test all Rust crates
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# 3. Build sourcetify-app.exe + Sourcetify-Setup.exe + SHA256SUMS.txt into dist\
powershell -ExecutionPolicy Bypass -File .\installer\build-installer.ps1
```

GitHub Actions ([`.github/workflows/ci.yml`](.github/workflows/ci.yml) and [`.github/workflows/release.yml`](.github/workflows/release.yml)) verifies frontend builds, `rustfmt`, `clippy -D warnings`, Rust tests, and Windows release packaging on every push, PR, and `v*.*.*` tag.

---

## Disclaimer & License

Sourcetify is an independent open-source project and is **not affiliated with, endorsed by, or sponsored by Spotify AB**. "Spotify" and related marks are trademarks of Spotify AB.

Dual-licensed under either of:
- [MIT License](LICENSE-MIT)
- [Apache License, Version 2.0](LICENSE-APACHE)

at your option (`MIT OR Apache-2.0` in `Cargo.toml`).
