# Sourcetify v0.2.0 Architecture

Sourcetify **v0.2.0** is a **Spicetify-style pure-Rust Spotify Desktop patcher and 120Hz Tauri v2 Studio** for Windows 11. Rather than re-implementing Spotify audio/DRM playback from scratch, Sourcetify patches the official Spotify Desktop installation safely and reversibly while keeping all playback, Lossless/Very High audio, Spotify Connect, and OS media keys handled by the official client.

> **Historical Note:** The original standalone `iced 0.14` + `wgpu` native Rust client (`v0.1.0`) is preserved on the `legacy-native-client` branch.

---

## 1. Core Architectural Invariants

1. **Idempotent, Reversible Patching (`sourcetify-patcher`)**:
   Every patch run hashes stock `Apps\xpui.spa` and `prefs` with SHA-256, preserves verified backups in `%LOCALAPPDATA%\Sourcetify\backups\`, and injects Sourcetify assets (`sourcetify/theme.css`, `sourcetify/perf.css`, `sourcetify/extensions.js`) using explicit `<!-- sourcetify:start --> ... <!-- sourcetify:end -->` markers in `index.html`. Re-applying or restoring stock is safe and deterministic.
2. **Sandbox Guard (`WindowsApps` Detection)**:
   Microsoft Store sandboxed Spotify installations (`WindowsApps\SpotifyAB.*`) prohibit modifying `xpui.spa`. `detect.rs` explicitly classifies them as `MicrosoftStoreUnsupported` rather than failing midway through file I/O.
3. **120Hz GPU-Composited Studio UI (`ui/`)**:
   All `framer-motion` springs (`SPRING_SNAPPY`, `SPRING_SILKY`, `SPRING_MODAL`) and route transitions animate strictly `transform` and `opacity`. Typography uses locally bundled `@fontsource-variable/*` fonts (`Space Grotesk`, `Geist`, `Geist Mono`) with zero external network font requests, and `FpsBadge` runs `requestAnimationFrame` only while enabled.
4. **Safe Browser Preview Fallback**:
   `ui/src/lib/tauri.ts` detects `window.__TAURI_INTERNALS__` so the Studio UI can run and be inspected in standalone Vite (`npm.cmd run dev`) with mock state and zero uncaught IPC exceptions.
5. **Verified Self-Update & Zero-UAC Install**:
   `sourcetify-updater` validates SemVer releases and SHA-256 checksums from `radpower/sourcetify` before launching `Sourcetify-Setup.exe --update` detached (`sourcetify-installer`), installing per-user under `%LOCALAPPDATA%\Programs\Sourcetify\`.

---

## 2. Workspace & Component Graph

```mermaid
flowchart TD
    UI["ui/ (React 19 + TypeScript + Vite + Tailwind v4 + Framer Motion)"]
    TAURI["src-tauri (sourcetify-app: Tauri v2 Host & IPC Commands)"]
    PATCHER["crates/sourcetify-patcher (Detect, Backup, ZIP Patcher, Prefs, Catalog, Config)"]
    UPDATER["crates/sourcetify-updater (GitHub Releases SemVer, Download, SHA-256, Launcher)"]
    INSTALLER["crates/sourcetify-installer (Sourcetify-Setup.exe Per-User Installer)"]
    SPOTIFY["Official Spotify Desktop (%APPDATA%\\Spotify\\Apps\\xpui.spa & prefs)"]
    APPDATA["%LOCALAPPDATA%\\Sourcetify\\ (config.json & backups\\)"]

    UI <-- "Tauri IPC invoke() & update-progress events" --> TAURI
    TAURI --> PATCHER
    TAURI --> UPDATER
    PATCHER <--> SPOTIFY
    PATCHER <--> APPDATA
    UPDATER -- "detached --update" --> INSTALLER
```

| Component | Responsibility | Key Stack / Modules |
| --- | --- | --- |
| `crates/sourcetify-patcher` | Official/Store detection, SHA-256 backup & `restore_stock`, `xpui.spa` ZIP injection, `prefs` developer-mode toggle, 6-theme + 7-extension + 3-motion CSS/JS catalog, `config.json` persistence | `zip`, `sha2`, `serde`, `serde_json`, `dirs`, `thiserror` (`detect.rs`, `backup.rs`, `spa.rs`, `prefs.rs`, `catalog.rs`, `config.rs`) |
| `crates/sourcetify-updater` | Standalone GitHub Releases checker (`radpower/sourcetify`), SemVer 2.0.0 comparison, streaming download + SHA-256 verification, detached `--update` installer launch | `reqwest` (`rustls-tls`), `sha2`, `serde`, `thiserror` (`github.rs`, `semver.rs`, `installer_launch.rs`, `lib.rs`) |
| `crates/sourcetify-installer` | Zero-UAC per-user `%LOCALAPPDATA%\Programs\Sourcetify` installer (`Sourcetify-Setup.exe`), Start Menu/Desktop `.lnk`, HKCU uninstall registry, `--silent`/`--update`/`--uninstall` | `embed-app` feature, Windows Shell/Registry integration (`main.rs`, `windows_install.rs`) |
| `src-tauri` (`sourcetify-app`) | Frameless Tauri v2 desktop window host, async command handlers, `"update-progress"` event emitter, `open` external URL launcher | `tauri 2`, `tokio`, `sourcetify-patcher`, `sourcetify-updater`, `open` (`main.rs`, `lib.rs`, `commands.rs`) |
| `ui/` | Superino-grade Studio UI (`#000000` / `#050505` / `#0a0a0a` / `#7fe3c4`), 6 theme presets + `LiveSpotifyPreview`, 120Hz Motion Lab + `FpsBadge`, Dashboard, Extensions, Updates & Settings | React 19, TypeScript, Tailwind CSS v4, `framer-motion`, `lucide-react`, `@tauri-apps/api`, `@fontsource-variable/*` |

---

## 3. Tauri v2 IPC & Patcher Flow

1. **Startup & System State (`get_system_state`, `detect_spotify`)**:
   `src-tauri` loads `%LOCALAPPDATA%\Sourcetify\config.json`, probes official Spotify paths & Windows Uninstall registry (`detect.rs`), inspects `xpui.spa` SHA-256 vs stored backup metadata (`Stock`, `Patched`, `NeedsRepatch`), and returns `SystemState` to `ui/`.
2. **Patch Application (`save_config`, `apply_patch`)**:
   - Generates `sourcetify/theme.css` (chosen theme preset + custom CSS), `sourcetify/perf.css` (motion profile + `anti-lag-canvas` / `gpu-120hz-motion` / `clean-bloat` / `compact-sidebar` / `lyrics-focus`), and `sourcetify/extensions.js` (`power-shortcuts`, `dev-tools`).
   - Creates a SHA-256 backup on first patch (or when stock `xpui.spa` updated), updates `index.html` idempotently between `<!-- sourcetify:start --> ... <!-- sourcetify:end -->` markers, writes modified entries back to `xpui.spa`, and enables `app.enable-developer-mode=true` in `prefs`.
3. **Stock Restoration (`restore_stock`)**:
   Restores the SHA-256-verified backup of `xpui.spa` and `prefs` atomically, returning Spotify to its exact factory bytes.
4. **Launch & External Links (`launch_spotify`, `open_external_url`, `set_custom_spotify_path`)**:
   Safely launches `Spotify.exe` or opens validated external URLs (e.g., official Spotify installer or GitHub releases) via `open::that`.

---

## 4. 120Hz Studio UI & Design System

- **Superino Palette & Themes**:
  `ui/src/styles/tokens.css` defines the core obsidian palette (`--canvas: #000000`, `--panel: #050505`, `--surface: #0a0a0a`, `--raised: #171717`, `--accent: #7fe3c4`) plus `[data-theme="..."]` overrides synchronized 1:1 with `sourcetify-patcher`'s 6 presets (`noir-emerald`, `amoled-pitch`, `midnight-violet`, `nord-frost`, `sunset-ember`, `daylight-crisp`).
- **Views (`ui/src/components/`)**:
  - `Titlebar.tsx` (42px custom frameless dragbar, `BrandLogo`, `v0.2.0` pill, update indicator, optional `FpsBadge`, Win11 controls)
  - `Sidebar.tsx` (232px navigation with `framer-motion` `layoutId="sidebar-active"` indicator & live Spotify status badge)
  - `DashboardView.tsx` (Hero patch control card, Microsoft Store warning, Bento stat cards, Recommended Anti-Lag Preset)
  - `ThemesView.tsx` + `LiveSpotifyPreview.tsx` (6 theme Bento grid, interactive mini-Spotify live preview, Custom CSS editor, Sync Studio Theme)
  - `ExtensionsView.tsx` (search/category filtering for 7 extensions + dirty-state sticky Apply bar)
  - `MotionLabView.tsx` (3 motion profiles, Reduced Motion & FPS HUD toggles, interactive 120Hz Spring Physics Playground)
  - `SettingsUpdatesView.tsx` + `ToastStack.tsx` (GitHub auto-updater, SHA-256 backup management, studio preferences, spring notifications)

---

## 5. Auto-Updater & Per-User Installer Flow

1. On startup (when `auto_check_updates` is enabled) or manual `check_for_updates`, `sourcetify-updater` queries `https://api.github.com/repos/radpower/sourcetify/releases/latest`.
2. SemVer comparison (`semver.rs`) selects the Windows installer asset (`Sourcetify-Setup*.exe` preferred) and parses `SHA256SUMS.txt` when present.
3. `download_update` streams to `<asset>.part` while emitting `"update-progress"` Tauri events (`0..=100%`), verifies SHA-256, and atomically renames the installer.
4. `install_update` spawns `Sourcetify-Setup.exe --update` detached and exits `sourcetify-app.exe` so the installer waits for process exit, updates `%LOCALAPPDATA%\Programs\Sourcetify\sourcetify-app.exe`, refreshes shortcuts/registry, and relaunches cleanly.
