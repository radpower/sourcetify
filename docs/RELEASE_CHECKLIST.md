# Sourcetify Release Verification Checklist

Use this checklist before cutting any tagged release (e.g. `v0.1.0` on `radpower/sourcetify`) to verify build reproducibility, Windows font/UI rendering, 6-theme WCAG AA compliance, 120Hz spring/memory budgets, BYOA security hygiene, auto-updater flow, and Windows installer packaging.

---

## 1. Automated Code Quality & CI Gate (Windows PowerShell)

Ensure the local workspace matches `.github/workflows/ci.yml` (`windows-latest`):

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
Set-Location "d:\Gemini Projects\Sourcetify"

cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

- [ ] `cargo fmt --all -- --check` exits `0`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` exits `0` with zero warnings
- [ ] `cargo test --workspace` passes 100% (including Windows font safety, 6-theme WCAG AA contrast, 120Hz spring convergence/settlement, `sourcetify-updater` SemVer/SHA-256, `sourcetify-installer`, `Debug` redaction, and 10k-track SQLite search benchmark tests)
- [ ] GitHub Actions CI workflows (`.github/workflows/ci.yml` and `.github/workflows/release.yml`) are green

---

## 2. Windows Font, Brand Icon & 6-Theme Visual Verification

- [ ] **Zero Unbundled Font Fallbacks**: Confirm zero occurrences of `"Inter"`, `"JetBrains Mono"`, `Weight::Semibold`, or `Weight::Medium` in `crates/sourcetify-ui/src/` (Windows uses `Segoe UI` and `Consolas` with `Normal`/`Bold` weights)
- [ ] **Brand Icon & Taskbar Integration**: Confirm `assets/logo/sourcetify-icon.svg`, `sourcetify-logo.svg`, `sourcetify-256.png`, and multi-size `sourcetify.ico` are valid, `IconId::BrandLogo` renders cleanly in the titlebar & onboarding, and Windows taskbar/EXE icon displays the Open-Source × Sound-Waves emblem
- [ ] **All 6 WCAG-AA Themes**: Switch live in **Settings -> Display & Themes** (or `Ctrl+K`) across `ObsidianEmerald`, `AmoledPitch`, `MidnightViolet`, `NordFrost`, `SunsetEmber`, and `DaylightCrisp` (light mode) and confirm crisp readability on titlebar, sidebar, player bar, seekbar, track rows, and modals

---

## 3. Installer & `--release` Binary Build (`dist\`)

Build the optimized release executable and standalone per-user installer:

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
powershell -ExecutionPolicy Bypass -File .\installer\build-installer.ps1
Get-ChildItem dist\ | Select-Object Name, @{Name='SizeMB';Expression={[math]::Round($_.Length / 1MB, 2)}}
Get-Content dist\SHA256SUMS.txt
```

- [ ] `dist\sourcetify-app.exe` exists, launches cleanly from a standalone directory with zero console popups, and its size is recorded
- [ ] `dist\Sourcetify-Setup.exe` exists and installs per-user into `%LOCALAPPDATA%\Programs\Sourcetify` (zero UAC prompt), creating Start Menu + Desktop `.lnk` shortcuts and Add/Remove Programs (`HKCU\...\Uninstall\Sourcetify`)
- [ ] `Sourcetify-Setup.exe --silent`, `--update`, and `--uninstall` behave cleanly without leaving orphan shortcuts or registry keys
- [ ] Optional Inno Setup 6 build (`iscc .\installer\sourcetify.iss`) compiles cleanly when `iscc` is installed
- [ ] `dist\SHA256SUMS.txt` matches `Get-FileHash` for every release artifact

---

## 4. 120fps Spring Engine, Frame-Time & Idle RAM Verification (`docs/PERFORMANCE_BUDGET.md`)

Run `dist\sourcetify-app.exe` (or installed `%LOCALAPPDATA%\Programs\Sourcetify\sourcetify-app.exe`) on a 120Hz+ Windows 11 display:

1. **Idle & Settled-Spring Baseline**:
   - Pause audio, let sidebar/drawer/modal springs settle (`UiAnimations::is_animating(false) == false`), and hide the FPS HUD.
   - Check memory in PowerShell:
     ```powershell
     Get-Process sourcetify-app | Select-Object Name, @{Name='WorkingSetMB';Expression={[math]::Round($_.WorkingSet64 / 1MB, 2)}}, @{Name='PrivateMB';Expression={[math]::Round($_.PrivateMemorySize64 / 1MB, 2)}}
     ```
   - [ ] Idle RAM meets **<= 80 MB** target (`docs/PERFORMANCE_BUDGET.md`)
   - [ ] Idle CPU / GPU utilization drops to ~0% once springs settle (on-demand `iced::window::frames()` detached)
2. **10,000-Track Stress Demo & 120Hz Animations Check**:
   - Open `Ctrl+K` -> **Load 10,000-Track Stress Demo** and **Toggle FPS / Frame-Time HUD**.
   - Play a demo track, toggle the sidebar/queue drawer, scrub the seekbar, rapidly scroll 10,000 rows, and filter via `Ctrl+F`.
   - [ ] HUD reports steady **~120 fps** (**<= 8.33 ms** frame time) during scrolling, spring transitions, play pulse, and seekbar updates

---

## 5. Auto-Updater, Windows SMTC, BYOA & Secret Hygiene Audit

- [ ] **GitHub Auto-Updater**: In **Settings -> Updates**, verify current version (`env!("CARGO_PKG_VERSION")`), `radpower/sourcetify` release check, SHA-256 verification, progress bar, and `--update` relaunch behavior
- [ ] **Windows SMTC Media Keys**: Confirm Play/Pause, Next, Previous hardware keys and the Windows 11 media flyout stay synchronized during playback
- [ ] **Zero Embedded Credentials & Secret Redaction**: Confirm no Spotify `client_id`, `client_secret`, or tokens exist in repo history; `AuthTokens`/`PkceChallenge` `Debug` output prints `"[REDACTED]"`; `sourcetify-auth` enforces `http://127.0.0.1:8888/callback`; and `git status` excludes `dist/`, `target/`, `*.db*`, `tokens.json`, and `.env*`

---

## 6. GitHub Repository & `v0.1.0` Publication

- [ ] Confirm `LICENSE-MIT`, `LICENSE-APACHE`, `README.md`, `docs/LIVE_POC_GUIDE.md`, and `docs/PHASES.md` are up to date on `main`
- [ ] Publish public GitHub repository `https://github.com/radpower/sourcetify` and push `main`
- [ ] Tag `v0.1.0` and publish GitHub Release with:
  - `dist/Sourcetify-Setup.exe`
  - `dist/sourcetify-app.exe`
  - `dist/SHA256SUMS.txt`
- [ ] Release notes document honest audio quality posture (`librespot` 320 kbps Ogg Vorbis vs PlayPlay DRM + Spotify Connect fallback)
