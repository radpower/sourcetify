# Sourcetify Live Proof-of-Concept (PoC) Guide — Windows 11

This guide walks through setting up your own Spotify Developer App (BYOA), launching Sourcetify on Windows PowerShell, verifying live OAuth PKCE sign-in, playlist sync, local-first search, Spotify Connect playback, and testing the optional `native-librespot` feature.

---

## Prerequisites

1. **Spotify Premium Account**: Required for both Spotify Connect Web API playback control and native `librespot` streaming.
2. **Rust Toolchain on Windows (`x86_64-pc-windows-msvc`)**:
   In Windows PowerShell 5.1, prepend `%USERPROFILE%\.cargo\bin` to `PATH` if `cargo` is not already globally registered (use `;`, never `&&`):
   ```powershell
   $env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
   rustc --version
   cargo --version
   ```
3. **An Active Spotify Connect Device (for Connect testing)**:
   Open the official Spotify desktop, mobile, or web player on any device logged into the same Premium account so Spotify Connect has an active playback target.
4. **Free TCP Port `8888` on `127.0.0.1`**:
   Sourcetify binds `http://127.0.0.1:8888/callback` briefly during OAuth login. Make sure nothing else is listening on port `8888`.

---

## Step 1: Create Your Spotify Developer App (BYOA)

Sourcetify ships **zero embedded Client IDs or Client Secrets**. You authenticate directly with your own free Spotify Developer App using OAuth 2.0 Authorization Code + PKCE (`S256`):

1. Visit the [Spotify Developer Dashboard](https://developer.spotify.com/dashboard) and sign in with your Spotify account.
2. Click **Create app**.
3. Enter:
   - **App name**: e.g. `Sourcetify Local`
   - **App description**: e.g. `Personal 120fps Rust desktop client`
4. Under **Redirect URIs**, enter this exact URL and click **Add**:
   ```text
   http://127.0.0.1:8888/callback
   ```
   > **Important:** Do **not** use `localhost`, `https://`, or a different port. Sourcetify's `sourcetify-auth` config validator strictly enforces `http://127.0.0.1:8888/callback`.
5. Under **Which API/SDKs are you planning to use?**, check **Web API**, accept the Developer Terms of Service, and click **Save**.
6. Open your app's **Settings** page and copy the **Client ID** (32-character alphanumeric string). Leave **Client secret** untouched — PKCE does not require or use a client secret.

---

## Step 2: Build and Launch Sourcetify

From the workspace root (`d:\Gemini Projects\Sourcetify`) in Windows PowerShell 5.1:

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
Set-Location "d:\Gemini Projects\Sourcetify"

# Verify offline unit tests and zero-warning build first
cargo test --workspace
$env:RUSTFLAGS = "-D warnings"; cargo check --workspace --all-targets

# Launch the desktop client (enable debug logs if desired)
$env:RUST_LOG = "sourcetify=debug,info"
cargo run -p sourcetify-app
```

> **Tip:** For maximum 120fps frame-time responsiveness during UI stress testing (e.g., 10,000+ track playlists), run with `--release`:
> ```powershell
> cargo run --release -p sourcetify-app
> ```

---

## Step 3: Verify BYOA OAuth PKCE Login

1. On first launch, Sourcetify opens the **BYOA Setup & Login** modal (you can also open it from the top-bar account pill).
2. Confirm the displayed Redirect URI (`http://127.0.0.1:8888/callback`) matches your Spotify Developer Dashboard entry (use the one-click **Copy** button if needed).
3. Paste your **Client ID** into the input field and click **Sign in with Spotify**.
4. Sourcetify starts the local loopback TCP listener on `127.0.0.1:8888`, generates a CSPRNG `code_verifier` (`S256`) and CSRF `state`, and opens your default browser to Spotify's authorization page.
5. Click **Agree** in your browser.
6. Confirm:
   - Your browser displays Sourcetify's HTML confirmation page (`127.0.0.1:8888/callback`).
   - The desktop app closes the waiting spinner, shows your Spotify profile name in the top-bar account pill, and persists tokens locally via `FileTokenStore`.
7. **Cancellation & Restart Check**:
   - Optionally click **Cancel** while in the browser-waiting state to verify `UiCommand::CancelLogin` aborts the loopback listener cleanly without hanging.
   - Close and relaunch `cargo run -p sourcetify-app`: confirm your session restores automatically from stored tokens without re-opening the browser.

---

## Step 4: Verify Playlist Sync, Search & Connect Playback

1. **Instant Cache + Background API Sync**:
   - Immediately after login, observe playlists populating in the left sidebar and track rows appearing in the main viewport.
   - Relaunch Sourcetify and confirm cached playlists and liked tracks load instantaneously from SQLite (`sourcetify-cache`) before background Web API refresh finishes.
2. **Local-First Search & Virtualized Track Table**:
   - Open Search (`Ctrl+L` or `/`) or filter inside a large playlist (`Ctrl+F`) and type a track/artist name to verify instant local SQLite filtering followed by live Web API results.
   - Scroll rapidly through a large playlist (1,000–10,000+ tracks) and toggle the **FPS / RAM HUD** in **Settings** to observe frame times (`<= 8.33 ms` target at 120Hz).
3. **Spotify Connect Playback**:
   - Click the **Device Picker** icon in the bottom-right of the 90px player bar and select an active Spotify Connect device.
   - Start playback on a track or playlist (`Play`), test `Pause`, `Next`, `Previous`, `Shuffle`, `Repeat`, volume slider / mouse wheel, and drag-scrub the **120fps locally-interpolated seekbar**.
   - Verify playback state, track artwork, dominant-color header tint, and `Connect · <Device>` badge stay synchronized.

---

## Step 5: Opt-In Live Web API Smoke Test (Optional)

`crates/sourcetify-api` includes an opt-in `#[ignore]` live smoke test (`crates/sourcetify-api/tests/live_smoke.rs`) for testing real Spotify Web API responses outside the GUI using an active OAuth access token:

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
$env:SOURCETIFY_TEST_ACCESS_TOKEN = "<your-valid-oauth-access-token>"
cargo test -p sourcetify-api --test live_smoke -- --ignored --nocapture
```

*(Clear `$env:SOURCETIFY_TEST_ACCESS_TOKEN = ""` when finished so tokens do not linger in your shell session.)*

---

## Step 6: Testing `--features native-librespot` (320 kbps Ogg Vorbis vs PlayPlay DRM)

In Phase 1/2, `native-librespot` is **disabled by default** so standard Windows MSVC builds stay fast and dependency-light. To inspect or test native `librespot` compilation on your Windows host:

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"

# 1. Check whether native-librespot compiles on your local Windows MSVC environment
cargo check -p sourcetify-audio --features native-librespot

# 2. If check succeeds, run the desktop app with native-librespot enabled
cargo run -p sourcetify-app --features native-librespot
```

### What to Expect & Audio Quality Behavior
- **Build Prerequisites**: Upstream `librespot` transitive crates may require additional Windows native build tools (such as C++ Build Tools / `protoc` / CMake depending on the `librespot` feature tree). If `cargo check --features native-librespot` reports a missing native build tool, keep using the default build (`cargo run -p sourcetify-app`) with Spotify Connect while tracking the native toolchain prerequisites documented in `crates/sourcetify-audio/src/librespot_backend.rs`.
- **320 kbps Ogg Vorbis**: When `native-librespot` is active and selected in **Settings -> Audio Engine**, Sourcetify streams up to **320 kbps Ogg Vorbis** locally via WASAPI / `rodio`.
- **PlayPlay DRM & Automatic Connect Fallback**: Spotify Lossless FLAC streams and certain DRM-gated audio keys use proprietary **PlayPlay DRM**, which open-source `librespot` cannot decrypt. If a track triggers `SourcetifyError::AudioKeyDrmBlocked`, Sourcetify automatically emits `CoreEvent::BackendFallback`, displays an actionable toast notification, and switches playback to **Spotify Connect** without crashing.

---

## Troubleshooting (Windows PowerShell)

| Symptom | Likely Cause & Fix |
| --- | --- |
| `cargo: The term 'cargo' is not recognized` | Prepend `$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"` in your current PowerShell session. |
| `INVALID_CLIENT: Invalid redirect URI` on Spotify login page | Ensure the Spotify Developer Dashboard Redirect URI is **exact**: `http://127.0.0.1:8888/callback` (not `localhost`, no trailing slash). |
| Port `8888` bind error on Sign In | Another process is using `127.0.0.1:8888`. Find and stop it (`Get-NetTCPConnection -LocalPort 8888`) and retry Sign In. |
| `No active device` when pressing Play in Connect mode | Open Spotify on any device (desktop/mobile/web) once so Spotify registers an active Connect target, then refresh the Device Picker in Sourcetify. |
| Playback fails with HTTP 403 / Premium required | Verify the signed-in Spotify account has an active **Spotify Premium** subscription. |
| `clippy` not found | Run `rustup component add clippy rustfmt` if online, or rely on `$env:RUSTFLAGS = "-D warnings"; cargo check --workspace --all-targets`. |
