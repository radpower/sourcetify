<p align="center">
  <img src="assets/logo/sourcetify-logo.svg" alt="Sourcetify Logo" width="420" />
</p>

<p align="center">
  <strong>Sourcetify v0.3.0 — Spicetify-Style Pure-Rust Spotify Patcher, Visual Customizer &amp; 120Hz Tauri v2 Studio for Windows.</strong>
</p>

<p align="center">
  <a href="https://github.com/radpower/sourcetify">GitHub Repository</a> ·
  <a href="https://github.com/radpower/sourcetify/releases">Releases (<code>Sourcetify-Setup.exe</code>)</a> ·
  <a href="https://github.com/radpower/sourcetify/issues">Issues</a> ·
  <a href="docs/ARCHITECTURE.md">Architecture</a>
</p>

Sourcetify transforms the official Windows Spotify Desktop client with **6 curated themes**, a **Visual Customizer Studio** (animated Play Bars, button shapes, profile banners, and PFP avatar frames), **14 Anti-Lag &amp; Visual FX extensions**, and **SHA-256 verified backup/restore** — all controlled from a zero-bloat **Tauri v2 + React + Tailwind v4 Studio** powered by a pure-Rust `.spa` patcher (`sourcetify-patcher`).

> **Looking for the standalone `iced` + `wgpu` native Rust client (`v0.1.0`)?**
> The original standalone `iced` client is archived on the [`legacy-native-client`](https://github.com/radpower/sourcetify/tree/legacy-native-client) branch and the [`v0.1.0` release](https://github.com/radpower/sourcetify/releases/tag/v0.1.0). Since **v0.2.0**, Sourcetify patches the official Spotify Desktop client so you keep official audio playback, Lossless/Very High quality, Spotify Connect, and hardware media keys with zero PlayPlay DRM friction and no Spotify Developer App setup.

---

## Key Features (v0.3.0)

### 1. Pure-Rust Spicetify-Style Patcher (`crates/sourcetify-patcher`)
- **Auto-Detection & Sandbox Guard**: Automatically discovers official Spotify Desktop installations (`%APPDATA%\Spotify`, `%LOCALAPPDATA%\Spotify`, `%LOCALAPPDATA%\Programs\Spotify`, Windows Uninstall Registry, or a user-specified custom path) and detects unsupported Microsoft Store sandbox installs (`WindowsApps\SpotifyAB.*`) with a 1-click link to the official installer.
- **SHA-256 Verified Backup & Restore**: Backs up stock `Apps\xpui.spa` and `prefs` into `%LOCALAPPDATA%\Sourcetify\backups\` with SHA-256 verification and provides 1-click **Restore Stock** to revert byte-for-byte at any time.
- **Idempotent `.spa` Archive Injection**: Safely patches `Apps\xpui.spa` via pure-Rust `zip` handling, injecting `sourcetify/theme.css`, `sourcetify/perf.css`, and `sourcetify/extensions.js` between `<!-- sourcetify:start --> ... <!-- sourcetify:end -->` markers in `index.html`, plus enabling `app.enable-developer-mode=true` in `prefs`.
- **Auto-Repatch Detection**: Compares `xpui.spa` SHA-256 hashes to surface `Stock`, `Patched`, or `NeedsRepatch` after official Spotify client updates.

### 2. Visual Customizer Studio (`Customizer` View)
- **6 Animated Play Bar Styles**: `stock`, `neon-pulse`, `spectrum-eq`, `aurora-sweep`, `vinyl-spin` (spinning album art), and `glass-pill` — all previewed live in `LiveSpotifyPreview`.
- **5 Button & Control Styles**: `stock`, `pill-glow`, `squircle-sharp`, `outline-editorial`, and `tactile-3d`.
- **6 Profile Banners + Custom `https://` Banner URL**: `none`, `emerald-aurora`, `cyber-grid`, `midnight-cosmos`, `sunset-horizon`, and `nordic-mist`, plus strict CSS-injection-safe custom `https://` banner image URLs.
- **6 Animated PFP Avatar Frames**: `none`, `emerald-ring`, `neon-rotate`, `gold-crown`, `holo-prism`, and `pixel-badge`.

### 3. Anti-Lag, 120Hz Motion, 6 Themes & 14 Extensions
- **6 Built-In Themes** (previewed live in `LiveSpotifyPreview` and injected into Spotify):
  - `noir-emerald` — Deep obsidian canvas with vibrant emerald-mint accents
  - `amoled-pitch` — True `#000000` OLED surface with high-contrast green
  - `midnight-violet` — Deep indigo-slate with electric violet & mint highlights
  - `nord-frost` — Arctic slate-blue with frost cyan accents
  - `sunset-ember` — Warm charcoal with amber & coral highlights
  - `daylight-crisp` — Clean high-contrast light mode
  - Plus **Custom CSS** injection and **Sync Studio Theme** toggle.
- **14 Anti-Lag, Visual FX & Power Extensions** (with 1-click **Anti-Lag Pack** & **Visual FX Pack** quick presets):
  - *Anti-Lag & 120Hz*: `anti-lag-canvas`, `gpu-120hz-motion`
  - *Visual FX & Player*: `animated-cover-glow` (Ambient Album Art Aura), `mini-eq-visualizer` (Now-Playing Spectrum Pill), `sleek-progress-tooltip` (Precision Seek & Time Pill), `oled-pure-black-cards` (Zero-Gradient Flat Cards)
  - *Clean UI & Focus*: `clean-bloat`, `compact-sidebar`, `lyrics-focus`, `hide-podcasts-audiobooks` (Music-Only Home Focus), `immersive-fullscreen` (Cinema Now-Playing Mode via `F11`)
  - *Power Tools*: `power-shortcuts`, `copy-track-shortcut` (Quick Copy Track via `Ctrl+Shift+C`), `dev-tools`
- **3 Motion Profiles**: `snappy-120hz`, `silky-spring`, and `instant` (plus `reduced_motion` support).

### 4. Superino-Grade Tauri v2 Studio (`ui/` + `src-tauri/`)
- **Sharp Obsidian Design System**: `#000000` canvas, `#050505` sidebar, `#0a0a0a` cards, `#7fe3c4` mint accent, and bundled `@fontsource-variable/space-grotesk`, `@fontsource-variable/geist`, and `@fontsource-variable/geist-mono` typography.
- **120Hz `framer-motion` Physics & Live `FpsBadge`**: GPU-composited springs (`transform` / `opacity` only), an interactive **120Hz Motion Lab**, and an optional live `requestAnimationFrame` FPS & frame-time (`ms`) HUD pill.
- **Frameless Windows 11 Titlebar**: Custom window controls (`minimize`, `maximize`, `close`, drag region) and responsive Bento workspace (`Dashboard`, `Themes`, `Customizer`, `Extensions`, `120Hz Motion`, `Updates & Settings`).

### 5. Windows Installer & GitHub Auto-Updater
- **`Sourcetify-Setup.exe` (`crates/sourcetify-installer`)**: Per-user installation into `%LOCALAPPDATA%\Programs\Sourcetify` (zero UAC prompt), Start Menu & Desktop shortcuts, Windows Add/Remove Programs uninstaller, and `--silent`, `--update`, and `--uninstall` CLI modes. An Inno Setup 6 script is also provided at [`installer/sourcetify.iss`](installer/sourcetify.iss).
- **GitHub Auto-Updater (`crates/sourcetify-updater`)**: Non-blocking release checks against [`radpower/sourcetify/releases`](https://github.com/radpower/sourcetify/releases), streaming download progress, SHA-256 verification, and 1-click **Install & Restart** (`--update`).

---

## Workspace Layout

- `crates/sourcetify-patcher` — Spotify Desktop auto-detection, Microsoft Store check, SHA-256 backup/restore, `xpui.spa` ZIP patcher, `prefs` editor, theme/extension CSS/JS catalog, and `config.json` persistence
- `crates/sourcetify-updater` — Standalone GitHub Releases SemVer checker, downloader, SHA-256 verifier, and `--update` installer launcher
- `crates/sourcetify-installer` — Standalone per-user Windows installer (`Sourcetify-Setup.exe`)
- `src-tauri` (`sourcetify-app`) — Tauri v2 desktop host and async IPC command layer
- `ui/` — React 19 + TypeScript + Vite + Tailwind CSS v4 + Framer Motion Studio frontend

For technical details, see:
- [Architecture](docs/ARCHITECTURE.md)
- [Phase Plan & Checklist](docs/PHASES.md)
- [Release Checklist](docs/RELEASE_CHECKLIST.md)

---

## Installation (Windows 11)

1. Ensure the **official Spotify Desktop** client (not the Microsoft Store version) is installed.
2. Download **`Sourcetify-Setup.exe`** from [GitHub Releases](https://github.com/radpower/sourcetify/releases) (or download standalone `sourcetify-app.exe` and verify against `SHA256SUMS.txt`).
3. Run `Sourcetify-Setup.exe` — installs per-user into `%LOCALAPPDATA%\Programs\Sourcetify` with zero administrator prompts.
4. Open **Sourcetify**, select your preferred theme and Anti-Lag tweaks, and click **Apply Patch to Spotify**.

---

## Building, Testing & CI (Windows PowerShell)

In Windows PowerShell 5.1, use `;` (not `&&`) and `npm.cmd` (avoiding ExecutionPolicy blocks on `npm.ps1`):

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

GitHub Actions ([`.github/workflows/ci.yml`](.github/workflows/ci.yml) and [`.github/workflows/release.yml`](.github/workflows/release.yml)) verifies the Node 22 frontend build, `rustfmt`, `clippy -D warnings`, Rust workspace tests, and Windows release packaging on every push, pull request, and `v*.*.*` tag.

---

## Disclaimer & License

Sourcetify is an independent open-source project and is **not affiliated with, endorsed by, or sponsored by Spotify AB**. "Spotify" and related marks are trademarks of Spotify AB.

Dual-licensed under either of:
- [MIT License](LICENSE-MIT)
- [Apache License, Version 2.0](LICENSE-APACHE)

at your option (`MIT OR Apache-2.0` in `Cargo.toml`).
