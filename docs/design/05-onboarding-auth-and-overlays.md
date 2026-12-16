# Sourcetify Onboarding, Auth, Settings & Overlays Specification

> **Target crate / modules**: `crates/sourcetify-ui/src/modals/` (`wizard.rs`, `auth.rs`, `settings.rs`, `command_palette.rs`, `context_menu.rs`, `shortcuts.rs`, `toasts.rs`, `debug_hud.rs`)
> **UI stack**: `iced 0.14` (`wgpu` backend, `canvas`, `svg`, `advanced`)
> **Design tokens**: Strictly conforms to [01-tokens-and-theme.md](./01-tokens-and-theme.md) (`Palette`, `Typography`, `Fonts`, `Spacing`, `Layout`, `Radius`, `Elevation`, `IconId`, `IconSize`, `Motion`)
> **Core contracts**: `crates/sourcetify-core` (`UiCommand`, `CoreEvent`, `NotificationLevel`, `SourcetifyError`, `AppSettings`, `AudioBackendKind`, `AudioQuality`, `UserProfile`, `DeviceInfo`, `try_send_command`)
> **Performance contract**: 120 FPS (`8.33 ms` total frame budget; `update() <= 0.50 ms`, `view() <= 2.50 ms`, `wgpu <= 3.50 ms`; see [PERFORMANCE_BUDGET.md](../PERFORMANCE_BUDGET.md))

---

## 1. Global Overlay Stack & 120fps State Architecture

All modals, popovers, command palette, context menus, toast notifications, and the optional debug HUD render above the base desktop shell via a single root `iced::widget::stack!` in `sourcetify-ui`.

### 1.1 Z-Order Layering Contract

| Z-Index | Layer | Surface Token | Shadow Token | Interaction & Dismissal |
| :--- | :--- | :--- | :--- | :--- |
| **L0–L4** | Base Desktop Shell (Titlebar, Sidebar, Viewport, Player Bar, Right Drawer) | `Palette::BG_CANVAS` / `BG_SURFACE` / `BG_ELEVATED` | `Elevation::NONE` | Disabled via `mouse_area` absorption when a L5 modal scrim is active |
| **L5a** | **Performance Debug HUD** (`AppSettings::show_fps_hud`) | `Palette::BG_OVERLAY` | `Elevation::NONE` | Non-interactive click-through; pinned top-right below `Layout::TITLEBAR_HEIGHT` |
| **L5b** | **Toast Notification Stack** | `Palette::BG_OVERLAY` | `Elevation::OVERLAY_SHADOW` | Interactive action CTA & dismiss `X`; hover pauses auto-dismiss timer |
| **L5c** | **Right-Click Context Menus & Popovers** | `Palette::BG_OVERLAY` | `Elevation::OVERLAY_SHADOW` | Transparent click-outside catcher; `Esc` or outside press closes |
| **L5d** | **Command Palette (`Ctrl+K`) & Scrimmed Modals** (BYOA Wizard, PKCE Auth, Settings, Shortcuts) | `Palette::SCRIM_MODAL` backdrop + `Palette::BG_OVERLAY` card | `Elevation::OVERLAY_SHADOW` | Scrim click closes non-blocking modals; `Esc` closes active overlay; `Tab` cycles within modal |

### 1.2 Mutual-Exclusion Overlay State Machine

```rust
pub enum ActiveModal {
    None,
    OnboardingWizard(WizardState),
    PkceLogin(AuthModalState),
    Settings {
        tab: SettingsTab,
        state: SettingsModalState,
    },
    CommandPalette(CommandPaletteState),
    ShortcutsCheatSheet,
}

pub struct OverlayManager {
    pub active_modal: ActiveModal,
    pub context_menu: Option<ContextMenuState>,
    pub toasts: Vec<ToastItem>, // Strictly capped at MAX_VISIBLE_TOASTS = 3
    pub modal_anim: AnimatedProgress, // 0.0 -> 1.0 over Motion::DURATION_MAX (180 ms)
}
```

**Priority & Dismissal Rules**:
1. Opening any `ActiveModal` automatically clears any open `context_menu`.
2. Right-clicking inside a track table opens `context_menu` without closing an underlying base view; pressing `Esc` closes `context_menu` first if open, otherwise closes `active_modal`.
3. `ActiveModal::OnboardingWizard` cannot be accidentally dismissed by clicking `Palette::SCRIM_MODAL` during initial mandatory setup (`AppSettings.client_id.is_none()`), preventing users from landing in an unconfigured empty shell. When opened later from **Settings -> Account -> Update Client ID**, clicking the scrim or pressing `Esc` dismisses it and returns to Settings.

### 1.3 120fps `wgpu` Overlay Rendering Rules

- **Zero Backdrop Blur Shaders**: The dimming scrim uses solid `Palette::SCRIM_MODAL` behind modals and Command Palette—never a multi-pass Gaussian blur.
- **On-Demand `window::frames()` Subscription**:
  - Overlay animations (`modal_anim`, toast slide-in, PKCE browser-wait progress ring) subscribe to `iced::window::frames()` **only** while `t < 1.0` (`<= Motion::DURATION_MAX` = `180 ms`) or while `AuthModalState::WaitingForCallback` / `AppSettings::show_fps_hud` is active.
  - Once settled, `window::frames()` unsubscribes (`0%` idle GPU).
- **Motion Curves**:
  - Modal & Command Palette entrance: `Motion::DURATION_MAX` (`180 ms`) using `Motion::ease_out_expo(t)` for backdrop alpha (`0.0 -> 1.0`) and card scale (`0.97 -> 1.0`).
  - Context menu & popover appear: `Motion::DURATION_FAST` (`120 ms`) using `Motion::ease_out_cubic(t)`.
  - Toast slide-in / dismiss: `Motion::DURATION_BASE` (`160 ms`) using `Motion::ease_out_expo(t)`.
  - **Reduced Motion**: If Windows `SPI_GETCLIENTAREAANIMATION` is disabled or a reduced-motion preference is active, `modal_anim` snaps immediately to `t = 1.0`.
- **Non-Blocking I/O**: All overlay mutations dispatch `UiCommand` via `try_send_command(&cmd_tx, cmd)` in `< 0.50 ms` on the UI thread; SQLite queries, TOML settings writes, cache clearing, and PKCE HTTP callbacks execute on background Tokio tasks.

---

## 2. First-Run BYOA Spotify Setup Wizard

Because Sourcetify is 100% open-source with zero embedded Spotify `client_secret`, first-time users configure their own free Spotify Developer App (**Bring Your Own App / BYOA**).

### 2.1 Trigger Conditions

- **Automatic Cold-Start Launch**: Triggered on startup when `CoreEvent::SettingsLoaded(settings)` reports `settings.client_id.is_none()`.
- **Re-Entry Path**: Accessible anytime from **Settings -> Account -> Update Client ID** or from the PKCE Login modal's **"Edit Client ID"** action.

### 2.2 Container Layout & Visual Anatomy

- **Width**: `Layout::MODAL_WIDTH_MD` (`560.0 px`), centered vertically and horizontally inside `Palette::SCRIM_MODAL`.
- **Container Surface**: `Palette::BG_OVERLAY`, `Radius::border(Palette::BORDER_STRONG, 1.0, Radius::XL)`, `Elevation::OVERLAY_SHADOW`, internal padding `Spacing::MODAL_PADDING` (`24.0 px`).
- **Header**:
  - Top row: Brand mint emblem (`IconId::Waveform`, `IconSize::XL`, `Palette::ACCENT_PRIMARY`) + title `"Connect Your Spotify Developer App"` (`Typography::TITLE_PAGE`, `Palette::TEXT_PRIMARY`).
  - Step progress pills (`Spacing::SM` gap): `1. Create App` · `2. Redirect URI & Client ID` · `3. Sign In`.
    - Active step pill: `Palette::ACCENT_SUBTLE` fill, `Palette::ACCENT_PRIMARY` text (`Typography::CAPTION`), `Radius::PILL`.
    - Completed step pill: `IconId::Check` (`IconSize::XS`, `Palette::SEMANTIC_SUCCESS`) + `Palette::TEXT_SECONDARY`.
    - Pending step pill: `Palette::BG_ELEVATED` fill, `Palette::TEXT_MUTED`.

### 2.3 Persistent Spotify Premium Requirement Notice

Displayed prominently at the top of Step 1 (and summarized on Step 3) as a non-collapsible callout card:
- **Container**: `Palette::SEMANTIC_INFO_SUBTLE` fill, `Radius::border(Palette::SEMANTIC_INFO, 1.0, Radius::LG)`, `Spacing::CARD_PADDING` (`12.0 px`).
- **Icon**: `IconId::Info` (`IconSize::MD`, `Palette::SEMANTIC_INFO`).
- **Copy**:
  - Heading (`Typography::BODY_PRIMARY`, `Palette::TEXT_PRIMARY`): `"Spotify Premium Required for Playback"`
  - Body (`Typography::BODY_SECONDARY`, `Palette::TEXT_SECONDARY`): `"Spotify restricts audio streaming (both native WASAPI and Spotify Connect control) to Premium accounts. Free accounts can still sign in to browse playlists, search, and manage their library."`

### 2.4 Step-by-Step Guided Flow

#### Step 1 — Create a Free Spotify Developer App
- **Instruction List** (`Spacing::MD` vertical gap between numbered step badges):
  1. `"Open the Spotify Developer Dashboard and sign in with your Spotify account."`
     - Inline action button: `"Open Developer Dashboard"` (`IconId::ExternalLink`, `IconSize::SM`), styled with `Palette::BG_ELEVATED`, `Radius::border(Palette::BORDER_DEFAULT, 1.0, Radius::SM)`, hover `Palette::BG_ELEVATED_HOVER`. Opens `https://developer.spotify.com/dashboard` via OS shell launcher off the UI thread.
  2. `"Click 'Create app' and give it any name (e.g. Sourcetify) and short description."`
  3. `"Under 'Which API/SDKs are you planning to use?', check 'Web API'."`
- **Footer**:
  - Secondary hint (`Typography::CAPTION`, `Palette::TEXT_MUTED`): `"No Client Secret is ever needed — Sourcetify uses OAuth 2.0 PKCE."`
  - Primary CTA (`Palette::ACCENT_PRIMARY`, `Palette::TEXT_ON_ACCENT`, `Radius::PILL`): `"Next: Redirect URI"` + `IconId::ChevronRight` (`IconSize::SM`).

#### Step 2 — Copy Redirect URI & Validate Client ID
1. **One-Click Copy Redirect URI Card**:
   - Label (`Typography::CAPTION`, `Palette::TEXT_SECONDARY`): `"Paste this exact Redirect URI into your Spotify App settings, then click Add & Save:"`
   - Copy Box (`Palette::BG_ELEVATED`, `Radius::border(Palette::BORDER_DEFAULT, 1.0, Radius::SM)`, `Spacing::MD` horizontal padding, `40.0 px` height):
     - Left text: Exact literal `http://127.0.0.1:8888/callback` rendered in `Typography::MONO_HUD` (`Palette::TEXT_PRIMARY`).
     - Right button: `"Copy"` with `IconId::Copy` (`IconSize::SM`).
     - **Copied Feedback State**: On click, writes `http://127.0.0.1:8888/callback` to system clipboard via `iced::clipboard::write` and switches the button label/icon in-place (fixed width to prevent layout jitter) to `IconId::Check` + `"Copied!"` in `Palette::SEMANTIC_SUCCESS` for `1500 ms` (using a lightweight timer task, no `window::frames()` required).
   - **Loopback Warning Note** (`Typography::CAPTION`, `Palette::TEXT_MUTED`): `"Important: Use 127.0.0.1 — Spotify rejects 'localhost' loopback URIs."`

2. **Client ID Input & Real-Time Format Validation**:
   - Label (`Typography::CAPTION`, `Palette::TEXT_SECONDARY`): `"Spotify Client ID (from your app's Basic Information / Settings page)"`
   - `text_input` (`Typography::MONO_HUD`, placeholder `"32-character hexadecimal Client ID"`, `Palette::BG_ELEVATED`, `Radius::SM`, padding `Spacing::MD`):
     - Automatically trims leading/trailing ASCII whitespace on input change.
     - Border state:
       - Idle: `Palette::BORDER_DEFAULT` (`1.0 px`)
       - Focused: `Palette::BORDER_FOCUS` (`2.0 px`)
       - Valid (`is_valid_client_id`): `Palette::SEMANTIC_SUCCESS` (`1.0 px`)
       - Invalid non-empty (after blur or submit attempt, or >32 chars / non-hex character): `Palette::SEMANTIC_ERROR` (`1.5 px`)
   - **Validation Rule** (mirrors `sourcetify-auth` `ClientId` validator):
     - `trimmed.len() == 32 && trimmed.bytes().all(|b| b.is_ascii_hexdigit())`
   - **Inline Status Row** (fixed `20.0 px` minimum height so toggling validation state causes **zero vertical reflow**):
     - Empty: `Palette::TEXT_MUTED` (`Typography::CAPTION`) `"No Client Secret required."`
     - Invalid character / wrong length: `IconId::AlertCircle` (`IconSize::XS`, `Palette::SEMANTIC_ERROR`) + `"Must be exactly 32 hexadecimal characters (0–9, a–f). Do not paste your Client Secret."` (`Palette::SEMANTIC_ERROR`).
     - Valid: `IconId::CheckCircle` (`IconSize::XS`, `Palette::SEMANTIC_SUCCESS`) + `"Client ID format verified."` (`Palette::SEMANTIC_SUCCESS`).

3. **Step 2 Footer**:
   - Left: `"Back"` secondary button (`IconId::ChevronLeft`, returns to Step 1).
   - Right: `"Save & Continue"` primary button (`Palette::ACCENT_PRIMARY`, `Palette::TEXT_ON_ACCENT`, `Radius::PILL`). Disabled (`Palette::BG_ELEVATED_ACTIVE` fill, `Palette::TEXT_MUTED` label) until `is_valid_client_id == true`.
   - On click: dispatches `UiCommand::SetClientId(trimmed_client_id)` and transitions to **Step 3 (PKCE Sign In)**.

#### Step 3 — Sign In with Spotify (Embedded PKCE Auth State)
- Shares the exact `AuthModalState` state machine specified in Section 3 below, embedded cleanly inside the Step 3 body so first-run users finish setup and authentication in one continuous modal without modal-stack flicker.

---

## 3. OAuth2 PKCE Login Flow & State Machine

Used both in **BYOA Wizard Step 3** and as standalone `ActiveModal::PkceLogin(AuthModalState)` when an existing user signs in, refreshes an expired session (`SourcetifyError::Unauthorized`), or switches accounts.

### 3.1 Security & Protocol Guarantees

- **PKCE `S256` Only**: `sourcetify-auth` generates a high-entropy `code_verifier`, `S256` `code_challenge`, and random CSRF `state` token before emitting `CoreEvent::LoginChallengeReady { authorize_url }`.
- **Loopback Listener**: `sourcetify-auth` binds `127.0.0.1:8888` only for the active login attempt, validates `state`, and closes the socket immediately upon callback receipt, cancellation (`UiCommand::CancelLogin`), or timeout.

### 3.2 `AuthModalState` UI States

```rust
pub enum AuthModalState {
    Ready {
        masked_client_id: String, // e.g. "4f8c••••a3b4"
    },
    LaunchingBrowser,
    WaitingForCallback {
        authorize_url: String,
        elapsed_secs: u64,
        elapsed_label: String, // Change-gated "00:14" formatted only when elapsed_secs changes
        copied_url: bool,
    },
    ExchangingToken,
    Success {
        profile: UserProfile,
    },
    Failed {
        reason: AuthFailureKind,
        message: String,
    },
}
```

#### State 1 — `Ready`
- Displays configured masked Client ID pill (`Palette::BG_ELEVATED`, `Typography::MONO_HUD`) + `"Change Client ID"` subtle link button (switches to Wizard Step 2).
- Concise requested permissions summary (`Typography::CAPTION`, `Palette::TEXT_SECONDARY`):
  - `"Playback control, Connect devices, saved tracks, playlists, and profile info."`
- Primary CTA: `"Continue in Browser"` (`IconId::ExternalLink`, `Palette::ACCENT_PRIMARY`, `Palette::TEXT_ON_ACCENT`, `Radius::PILL`).
- On click: transitions to `LaunchingBrowser` and dispatches `UiCommand::StartLogin`.

#### State 2 — `LaunchingBrowser` & `WaitingForCallback`
- Upon receiving `CoreEvent::LoginChallengeReady { authorize_url }`, UI opens `authorize_url` in the default browser (off-UI-thread spawn) and enters `WaitingForCallback`.
- **Visual Treatment**:
  - Centered `48.0 px` circular progress ring drawn via `iced::widget::canvas::Cache` (`Palette::ACCENT_PRIMARY` arc over `Palette::SEEKBAR_TRACK` ring, animated smoothly at `120fps` via `window::frames()`).
  - Heading (`Typography::TITLE_SECTION`, `Palette::TEXT_PRIMARY`): `"Waiting for Spotify authorization…"`
  - Description (`Typography::BODY_SECONDARY`, `Palette::TEXT_SECONDARY`): `"Approve Sourcetify in your browser tab. Listening on http://127.0.0.1:8888/callback."`
  - Elapsed counter (`Typography::MONO_TIMESTAMP`, `Palette::TEXT_MUTED`): `"Elapsed: 00:14 · Times out after 02:00"` (string rebuilt only once per second).
- **Recovery & Cancel Controls** (`Spacing::SM` horizontal row):
  - `"Open Browser Again"` (`IconId::ExternalLink`, `Palette::BG_ELEVATED`, hover `Palette::BG_ELEVATED_HOVER`) — re-launches `authorize_url` if the browser window was closed or blocked.
  - `"Copy Login URL"` (`IconId::Copy` -> `IconId::Check` `"Copied"` in `Palette::SEMANTIC_SUCCESS`) — lets the user paste into a specific browser profile.
  - `"Cancel"` (`IconId::X`, `Palette::BG_ELEVATED`, hover `Palette::BG_ELEVATED_HOVER`) — dispatches `UiCommand::CancelLogin`, stops `window::frames()`, and transitions back to `Ready` (or closes modal if not first-run).

#### State 3 — `ExchangingToken`
- Triggered when the loopback server receives the code and validates `state` (or during `auth` token exchange + `/v1/me` fetch).
- Displays `"Verifying PKCE session and loading profile…"` (`Typography::BODY_PRIMARY`) with the active progress ring. Cancel remains available (`UiCommand::CancelLogin`).

#### State 4 — `Success`
- Triggered by `CoreEvent::AuthStateChanged { authenticated: true, profile: Some(profile) }`.
- Displays user card (`Palette::BG_ELEVATED`, `Radius::LG`):
  - `IconId::CheckCircle` (`IconSize::XL`, `Palette::SEMANTIC_SUCCESS`) + `profile.display_label()` (`Typography::TITLE_CARD`).
  - Account tier pill:
    - If `profile.is_premium()`: `"Spotify Premium"` (`Palette::ACCENT_SUBTLE` fill, `Palette::ACCENT_PRIMARY` text, `Radius::PILL`).
    - If `!profile.is_premium()`: `"Spotify Free"` (`Palette::SEMANTIC_WARNING_SUBTLE` fill, `Palette::SEMANTIC_WARNING` text, `Radius::PILL`) + inline warning banner: `"Playback requires Spotify Premium. You can still browse your library and search."`
- Primary CTA: `"Start Listening"` (`Palette::ACCENT_PRIMARY`, `Radius::PILL`) — closes modal immediately (or auto-closes after `900 ms` if Premium).

#### State 5 — `Failed` (Error / Timeout / Access Denied / Port Conflict)
- Triggered by `CoreEvent::Error(SourcetifyError::Auth(msg) | SourcetifyError::CancelledOrTimeout(msg) | SourcetifyError::Config(msg))`.
- **Error Banner** (`Palette::SEMANTIC_ERROR_SUBTLE` fill, `Radius::border(Palette::SEMANTIC_ERROR, 1.0, Radius::LG)`):
  - `IconId::AlertCircle` (`IconSize::MD`, `Palette::SEMANTIC_ERROR`).
  - Actionable diagnostic copy mapped by failure cause:
    - **Port `8888` in use**: `"Could not bind http://127.0.0.1:8888/callback — another application is using port 8888. Close it and retry."`
    - **Access denied / cancelled in browser**: `"Spotify authorization was cancelled in your browser."`
    - **CSRF `state` mismatch**: `"Security check failed (OAuth state mismatch). Please start a fresh login."`
    - **Timeout**: `"Login timed out waiting for the browser callback."`
    - **Invalid Client ID**: `"Spotify rejected this Client ID. Verify it in the Developer Dashboard."`
- **Action Row**:
  - `"Retry Sign In"` (`IconId::RefreshCw`, `Palette::ACCENT_PRIMARY`, `Palette::TEXT_ON_ACCENT`, `Radius::PILL`) -> dispatches `UiCommand::StartLogin`.
  - `"Edit Client ID"` (`Palette::BG_ELEVATED`) -> opens BYOA Wizard Step 2.
  - `"Dismiss"` (`Palette::BG_ELEVATED`) -> closes modal if re-authenticating.

---

## 4. Settings Modal (`Layout::MODAL_WIDTH_MD`)

### 4.1 Shell & Navigation Structure

- **Dimensions**: `Layout::MODAL_WIDTH_MD` (`560.0 px`) wide, max height `min(640.0 px, viewport_height - 96.0 px)`, `Palette::BG_OVERLAY`, `Radius::border(Palette::BORDER_STRONG, 1.0, Radius::XL)`, `Elevation::OVERLAY_SHADOW`.
- **Header**:
  - Title `"Settings"` (`Typography::TITLE_SECTION`, `IconId::Settings` `IconSize::MD`) + Close `X` button (`IconId::X`, `IconSize::SM`, `32.0 x 32.0 px`, `Radius::SM`).
- **Segmented Category Bar** (`Palette::BG_ELEVATED`, `Radius::MD`, `Spacing::XS` internal padding):
  - 4 equal-width tabs: `Audio Engine` | `Display & Perf` | `Cache` | `Account`
  - Selected tab: `Palette::BG_ELEVATED_ACTIVE` fill, `Palette::TEXT_PRIMARY`, `Radius::SM`.
  - Unselected tab: transparent fill, `Palette::TEXT_SECONDARY`, hover `Palette::BG_ELEVATED_HOVER`.
- **Scrollable Body**: `scrollable` with `Layout::SCROLLBAR_WIDTH` (`8.0 px`), `Elevation::NONE` on all inner cards, `Spacing::BASE` (`16.0 px`) vertical gap between setting groups.
- **Persistence Model**: Every control updates `AppSettings` and dispatches `UiCommand::UpdateSettings(settings)` immediately (instant apply, zero "Forgot to click Save" state).

### 4.2 Tab 1 — Audio Engine

Maps directly to `AppSettings` fields (`preferred_backend`, `output_device`, `audio_quality`, `volume_normalization`):

1. **Audio Backend Selector** (`AppSettings::preferred_backend: AudioBackendKind`):
   - Rendered as 3 stacked selectable radio cards (`Palette::BG_ELEVATED`, `Radius::LG`, `Spacing::MD` padding; selected card uses `Palette::ACCENT_SUBTLE` fill + `Radius::border(Palette::ACCENT_PRIMARY, 1.0, Radius::LG)`):
     - **`Auto` (`AudioBackendKind::Auto`)** — Badge `"Recommended"` (`Palette::ACCENT_SUBTLE`, `Palette::ACCENT_PRIMARY`).
       - Description (`Typography::BODY_SECONDARY`): `"Uses native Rust librespot (WASAPI) when available and automatically falls back to Spotify Connect if a track hits PlayPlay DRM."`
     - **`Native WASAPI` (`AudioBackendKind::LibrespotNative`)**
       - Description: `"Direct local playback via Windows WASAPI / rodio. Lowest latency; supports up to OGG 320k."`
       - **Build Feature Note**: If the binary was built without the `native-librespot` Cargo feature (or `SourcetifyError::BackendUnavailable` was reported), display an inline status pill (`Palette::SEMANTIC_WARNING_SUBTLE`, `Palette::SEMANTIC_WARNING`, `IconId::AlertTriangle` `IconSize::XS`): `"Native librespot disabled in this build — Connect fallback active."`
     - **`Spotify Connect` (`AudioBackendKind::SpotifyConnect`)** — Badge `"Connect"` (`Palette::CONNECT_ACTIVE_SUBTLE`, `Palette::CONNECT_ACTIVE`).
       - Description: `"Controls playback on an active Spotify Connect device (Official Desktop, speaker, or lossless FLAC hardware)."`
   - On select: updates `AppSettings.preferred_backend` and dispatches `UiCommand::SetAudioBackend(kind)` + `UiCommand::UpdateSettings(settings)`.

2. **WASAPI Output Device** (`AppSettings::output_device: Option<String>`):
   - Row with label `"Output Device"` (`Typography::BODY_PRIMARY`) + subtitle `"Windows WASAPI endpoint for native playback"` (`Typography::CAPTION`, `Palette::TEXT_MUTED`).
   - Right control cluster: `pick_list` (`Palette::BG_ELEVATED`, `Radius::border(Palette::BORDER_DEFAULT, 1.0, Radius::SM)`) listing `"System Default"` (`None`) plus enumerated WASAPI devices, paired with a `Refresh` icon button (`IconId::RefreshCw`, `IconSize::SM`).
   - When `preferred_backend == AudioBackendKind::SpotifyConnect`, control is dimmed (`Palette::TEXT_MUTED`) with helper caption: `"Output device is managed by your active Spotify Connect target."`

3. **Audio Quality / Bitrate** (`AppSettings::audio_quality: AudioQuality`):
   - `pick_list` or 4-segment selector mapping to `AudioQuality`:
     - `AudioQuality::Low96` -> `"OGG 96k (Data Saver)"`
     - `AudioQuality::Normal160` -> `"OGG 160k (Standard)"`
     - `AudioQuality::High320` -> `"OGG 320k (Very High)"` (Default)
     - `AudioQuality::LosslessFlac` -> `"FLAC Lossless (Connect Only)"`
   - Dispatches `UiCommand::SetAudioQuality(quality)` + `UiCommand::UpdateSettings(settings)`.
   - If `LosslessFlac` is chosen while `preferred_backend == LibrespotNative`, show inline `Palette::SEMANTIC_INFO` hint (`IconId::Info` `IconSize::XS`): `"Native librespot streams up to 320 kbps Ogg Vorbis; Lossless FLAC requires Spotify Connect."`

4. **Volume Normalization** (`AppSettings::volume_normalization: bool`):
   - Toggle switch (`Palette::ACCENT_PRIMARY` active track, `Palette::SEEKBAR_TRACK` inactive track, `Radius::PILL`):
   - Label: `"ReplayGain Volume Normalization"` (`Typography::BODY_PRIMARY`)
   - Subtitle: `"Balance perceived loudness across tracks and albums during native playback."` (`Typography::CAPTION`, `Palette::TEXT_MUTED`)

### 4.3 Tab 2 — Display & Performance

Maps directly to `AppSettings` (`target_120hz`, `show_fps_hud`):

1. **120Hz High-Refresh Frame Pacing** (`AppSettings::target_120hz: bool`):
   - Toggle switch: `"120Hz / VSync Frame Pacing"`
   - Description (`Typography::BODY_SECONDARY`, `Palette::TEXT_SECONDARY`): `"Targets locked 120 FPS (8.33 ms frame budget) during scrolling, seekbar scrubbing, and animations. Drops to 0% GPU when paused and idle."`
   - Live status badge (`Typography::MONO_HUD`): `"Target: 120 Hz · 8.33 ms"` when enabled, `"Target: 60 Hz · 16.67 ms"` when disabled.

2. **FPS & RAM Debug HUD** (`AppSettings::show_fps_hud: bool`):
   - Toggle switch: `"Show FPS & RAM Performance HUD"`
   - Description: `"Pins a lightweight monospace telemetry overlay in the top-right corner (`Ctrl+Shift+D`)."`

3. **Reduced Motion**:
   - Displays current motion status (`"Follows Windows 'Show animations' setting"` or toggle when `reduced_motion` is wired into `AppSettings`), snapping all `Motion` transitions to `t = 1.0`.

#### Performance Debug HUD Overlay Spec (`debug_hud.rs`)
- **Position**: Anchored top-right (`right: Spacing::BASE`, `top: Layout::TITLEBAR_HEIGHT + Spacing::SM`), rendered on Layer `L5a`.
- **Pointer Behavior**: Strictly non-interactive (`iced::widget::mouse_area` passthrough / no click capture) so it never blocks titlebar search, profile pills, or content buttons underneath.
- **Visual Style**:
  - Container: `Palette::BG_OVERLAY` (`0.90` effective contrast over canvas), `Radius::border(Palette::BORDER_DEFAULT, 1.0, Radius::SM)`, `Spacing::SM` horizontal / `Spacing::XS` vertical padding, `Elevation::NONE`.
  - Leading `6.0 px` status dot (`Radius::PILL`):
    - `Palette::SEMANTIC_SUCCESS` when frame time `<= 8.33 ms` (`Motion::FRAME_BUDGET_MS`)
    - `Palette::SEMANTIC_WARNING` when `8.34 ms ..= 16.67 ms`
    - `Palette::SEMANTIC_ERROR` when `> 16.67 ms`
  - Readout (`Typography::MONO_HUD`, `Palette::TEXT_PRIMARY`):
    - Example: `"120.0 FPS · 3.8 ms · 58 MB"`
  - **Zero-Allocation Update Rule**: Frame timing ring buffer updates on `window::frames()`, but the formatted `hud_label: String` and Windows process Working Set (`GetProcessMemoryInfo` / `PrivateWorkingSetSize`) are sampled and re-formatted strictly on a **250 ms** cadence—never per frame.

### 4.4 Tab 3 — Cache Management

Maps directly to `AppSettings::max_cache_mb` and `UiCommand::ClearCache` / `CoreEvent::CacheCleared`:

1. **Disk Cache Usage Card** (`Palette::BG_ELEVATED`, `Radius::LG`, `Spacing::BASE` padding):
   - Top row: `"Disk Cache Footprint"` (`Typography::BODY_PRIMARY`) on left; `Typography::MONO_HUD` readout on right (e.g., `"142 MB / 512 MB"`).
   - Progress bar (`6.0 px` height, `Radius::PILL`, `Palette::SEEKBAR_TRACK` background, `Palette::ACCENT_PRIMARY` fill switching to `Palette::SEMANTIC_WARNING` above `90%` capacity).
   - Sub-caption (`Typography::CAPTION`, `Palette::TEXT_MUTED`): `"Includes SQLite track/playlist metadata (WAL mode) and decoded artwork disk cache."`

2. **Max Disk Cache Limit** (`AppSettings::max_cache_mb: u64`):
   - Preset pill selector (`128 MB`, `256 MB`, `512 MB`, `1024 MB`, `2048 MB`, `4096 MB`) in `Typography::MONO_HUD` (selected pill: `Palette::ACCENT_SUBTLE` + `Palette::ACCENT_PRIMARY`).

3. **Clear Cache Action**:
   - Button: `"Clear Artwork & Metadata Cache"` (`IconId::Trash`, `IconSize::SM`, `Palette::BG_ELEVATED_HOVER`, `Radius::border(Palette::BORDER_DEFAULT, 1.0, Radius::SM)`, hover border `Palette::SEMANTIC_ERROR` + text `Palette::SEMANTIC_ERROR`).
   - While clearing: disables button and shows `"Clearing…"`; on click dispatches `UiCommand::ClearCache`.
   - On `CoreEvent::CacheCleared`: resets disk readout to `"0 MB / {max_cache_mb} MB"` and emits a `Success` toast: `"Artwork & metadata cache cleared. Login and settings preserved."`

### 4.5 Tab 4 — Account & BYOA

- **Profile Card** (`Palette::BG_ELEVATED`, `Radius::LG`):
  - User avatar (`40.0 px` circle `Radius::PILL`, `IconId::User` fallback), `profile.display_label()` (`Typography::TITLE_CARD`), `profile.email` (`Typography::CAPTION`, `Palette::TEXT_SECONDARY`), and Premium/Free badge.
- **BYOA Configuration Row**:
  - Masked Client ID (`Typography::MONO_HUD`, `Palette::TEXT_SECONDARY`) + `"Update Client ID"` button (opens BYOA Wizard Step 2).
  - Redirect URI (`Typography::MONO_HUD`, `Palette::TEXT_MUTED`): `http://127.0.0.1:8888/callback`.
- **Sign Out Button**:
  - `"Sign Out"` (`Palette::SEMANTIC_ERROR_SUBTLE` hover fill, `Palette::SEMANTIC_ERROR` text, `Radius::SM`) -> dispatches `UiCommand::Logout` and closes Settings.

---

## 5. Command Palette (`Ctrl+K`)

Designed for sub-millisecond keyboard-first navigation, instant playback control, and quick library jumps without touching the mouse.

### 5.1 Geometry & Styling

- **Trigger**: `Ctrl+K` globally (or clicking the Titlebar search/command pill).
- **Placement**: Horizontally centered, `top: Layout::TITLEBAR_HEIGHT + Spacing::XL` (`72.0 px` from top edge).
- **Dimensions**: `Layout::COMMAND_PALETTE_WIDTH` (`600.0 px`) wide, max height `480.0 px`.
- **Surface**: `Palette::BG_OVERLAY`, `Radius::border(Palette::BORDER_STRONG, 1.0, Radius::XL)`, `Elevation::OVERLAY_SHADOW` over `Palette::SCRIM_MODAL`.

### 5.2 Input Bar & Query Modes

- **Header Input Row** (`52.0 px` height, bottom hairline `1.0 px` `Palette::BORDER_SUBTLE`):
  - Leading icon: `IconId::Command` (`IconSize::MD`, `Palette::ACCENT_PRIMARY`) or `IconId::Search` (`Palette::TEXT_MUTED`).
  - Auto-focused `text_input` (`Typography::TITLE_CARD`, `Palette::TEXT_PRIMARY`, placeholder `"Search tracks, playlists, or type > for commands…"`).
  - Trailing keycap badge: `Esc` (`Palette::BG_ELEVATED`, `Radius::border(Palette::BORDER_DEFAULT, 1.0, Radius::XS)`, `Typography::MICRO`, `Palette::TEXT_MUTED`).
- **Prefix Modes**:
  - **Default (no prefix)**: Searches both local commands (scored by prefix/subsequence match in `< 0.2 ms` on UI thread) AND cached playlists/tracks (dispatches debounced `UiCommand::Search { query, limit: 8 }` only when `query.len() >= 2`).
  - **`>` prefix** (e.g., `>settings`, `>wasapi`, `>connect`, `>hud`): Filters exclusively across Sourcetify application commands and settings toggles (`0 ms` local filter, zero Web API calls).

### 5.3 Virtualized / Capped Result List & Row Anatomy

- **Max Rendered Rows**: Capped at `8` visible rows (`44.0 px` fixed height matching `Layout::SIDEBAR_PLAYLIST_ROW_HEIGHT`, `352.0 px` max list height) inside a `scrollable` (`Elevation::NONE`).
- **Category Section Headers** (`24.0 px` height, `Typography::MICRO`, `Palette::TEXT_MUTED`, uppercase): `COMMANDS`, `PLAYLISTS`, `TRACKS`, `DEVICES`.
- **Result Row States**:
  - Default: transparent background, `Spacing::MD` horizontal padding, `Radius::SM`.
  - Hovered: `Palette::BG_ELEVATED_HOVER`.
  - Keyboard Selected (`index == selected_index`): `Palette::ACCENT_SUBTLE` fill + `Radius::border(Palette::ACCENT_RING, 1.0, Radius::SM)`.
  - Row Content:
    - Left: `IconId` (`IconSize::MD`) or `28.0 x 28.0 px` cached artwork thumbnail (`Radius::XS`).
    - Middle: Primary label (`Typography::BODY_PRIMARY`, `Palette::TEXT_PRIMARY`) + optional muted subtitle (`Typography::CAPTION`, `Palette::TEXT_SECONDARY`).
    - Right: Keycap shortcut hint (e.g., `Ctrl+,`, `Space`) in `Typography::MICRO` / `Palette::TEXT_MUTED` or `"Jump"` / `"Play"` affordance on selected row.

### 5.4 Built-In Command Registry

| Command Label | Subtitle / Effect | Shortcut Hint | Dispatched Action |
| :--- | :--- | :--- | :--- |
| `Go to Home` | Navigate to Home feed | — | Route `Home` + close palette |
| `Go to Search` | Focus full Search view | `Ctrl+L` | Route `Search` + focus search input |
| `Filter Current List` | Focus inline playlist/sidebar filter | `Ctrl+F` | Focus inline filter `text_input` |
| `Toggle Queue Drawer` | Open/close Right Drawer on Queue | `Ctrl+Shift+Q` / `Ctrl+J` | Toggle Right Drawer (`Queue`) |
| `Go to Liked Songs` | Open saved tracks | — | Route `LikedSongs` + `UiCommand::LoadLikedTracks` |
| `Open Settings` | Audio, Display & Cache | `Ctrl+,` | Open `ActiveModal::Settings` |
| `Keyboard Shortcuts` | View all hotkeys | `Ctrl+/` | Open `ActiveModal::ShortcutsCheatSheet` |
| `Toggle Play / Pause` | Control active playback | `Space` | `UiCommand::TogglePlayPause` |
| `Next Track` / `Previous Track` | Skip playback | `Ctrl+Right` / `Left` | `UiCommand::NextTrack` / `PreviousTrack` |
| `Toggle Shuffle` / `Cycle Repeat` | Queue playback mode | `S` / `R` | `UiCommand::SetShuffle` / `UiCommand::SetRepeat` |
| `Switch Backend: Auto / Native WASAPI / Connect` | Change audio pipeline | — | `UiCommand::SetAudioBackend(...)` |
| `Refresh Spotify Connect Devices` | Poll available targets | — | `UiCommand::RefreshDevices` |
| `Toggle FPS & RAM Debug HUD` | Show/hide perf overlay | `Ctrl+Shift+D` | Toggle `AppSettings.show_fps_hud` + `UpdateSettings` |
| `Clear Artwork & Metadata Cache` | Free local disk cache | — | `UiCommand::ClearCache` |

### 5.5 Keyboard Interaction Contract

- `ArrowDown` / `ArrowUp` (and `Ctrl+N` / `Ctrl+P`): Moves `selected_index` through flattened selectable rows, adjusting `scrollable` offset by `Layout::SIDEBAR_PLAYLIST_ROW_HEIGHT` (`44.0 px`) so the active row always stays in view.
- `Enter`: Executes the currently highlighted command, opens the selected playlist/album, or dispatches `UiCommand::PlayTrack`, then closes the palette.
- `Esc`: Closes Command Palette and restores keyboard focus to the previously focused widget.

---

## 6. Right-Click Context Menus

Triggered by secondary mouse click (`on_right_press`) on any track row, sidebar playlist, shelf card, or queue item, or via `Shift+F10` / row `IconId::MoreHorizontal` button.

### 6.1 Positioning & Surface Spec

- **Viewport Clamping**: Given cursor `(cx, cy)` and menu size `(224.0 px, computed_height)`:
  - `x = cx.min(window_width - 224.0 - Spacing::SM).max(Spacing::SM)`
  - `y = cy.min(window_height - menu_height - Spacing::SM).max(Spacing::SM)`
  - Guarantees menus near the right edge or bottom 90px player bar never clip off-screen.
- **Surface**: `Palette::BG_OVERLAY`, `Radius::border(Palette::BORDER_STRONG, 1.0, Radius::MD)`, `Elevation::OVERLAY_SHADOW`, `Spacing::XS` (`4.0 px`) outer padding.
- **Menu Item Anatomy**:
  - Fixed height `34.0 px`, horizontal padding `Spacing::MD` (`12.0 px`), `Radius::SM`.
  - Hover / keyboard focus fill: `Palette::BG_ELEVATED_HOVER`.
  - Destructive action hover fill (e.g., `"Remove from Queue"`): `Palette::SEMANTIC_ERROR_SUBTLE` with `Palette::SEMANTIC_ERROR` icon & text.
  - Leading icon (`IconSize::SM`, `Palette::TEXT_SECONDARY`) + label (`Typography::BODY_SECONDARY`, `Palette::TEXT_PRIMARY`) + optional right-aligned shortcut hint (`Typography::MICRO`, `Palette::TEXT_MUTED`).
  - Section dividers: `1.0 px` horizontal rule using `Palette::BORDER_SUBTLE` with `Spacing::XS` vertical margin.

### 6.2 Context Menu Presets by Target Entity

#### Track Row / Queue Item Menu
1. `Play Now` (`IconId::Play`, `Enter`) -> `UiCommand::PlayTrack`
2. `Add to Queue` (`IconId::QueueList`, `Q`) -> `UiCommand::AddToQueue`
3. `Save to Liked Songs` / `Remove from Liked Songs` (`IconId::HeartOutline` / `IconId::HeartFilled`, `L`) -> `UiCommand::SetTrackSaved`
4. *Divider*
5. `Go to Album` (`IconId::Library`) -> `UiCommand::LoadAlbum(album.id)` + route to Album view
6. `Go to Artist` (`IconId::User`) -> `UiCommand::LoadArtist(artist.id)` + route to Artist view
7. *Divider*
8. `Copy Spotify Link` (`IconId::Copy`) -> copies `https://open.spotify.com/track/{id}` + `Info` toast `"Track link copied"`
9. `Copy Spotify URI` (`IconId::Copy`) -> copies `track.uri` (`spotify:track:...`) + `Info` toast `"Track URI copied"`

#### Playlist / Album Card & Sidebar Playlist Menu
1. `Play` (`IconId::Play`) -> `UiCommand::PlayContext`
2. `Play Shuffled` (`IconId::Shuffle`) -> `UiCommand::SetShuffle(true)` + `UiCommand::PlayContext`
3. `Pin to Sidebar` / `Unpin from Sidebar` (`IconId::Pin`) -> toggles pinned state
4. *Divider*
5. `Copy Spotify Link` (`IconId::Copy`) -> copies share URL + `Info` toast

---

## 7. Keyboard Shortcuts Cheat Sheet Modal

- **Trigger**: `F1`, `Ctrl+/` globally, `?` (when no `text_input` is focused), or Command Palette -> `"Keyboard Shortcuts"`.
- **Container**: `Layout::MODAL_WIDTH_MD` (`560.0 px`) wide, `Palette::BG_OVERLAY`, `Radius::border(Palette::BORDER_STRONG, 1.0, Radius::XL)`, `Elevation::OVERLAY_SHADOW`, `Spacing::MODAL_PADDING` (`24.0 px`).
- **Layout**: Header (`"Keyboard Shortcuts"`, `Typography::TITLE_SECTION` + Close `X`) above a 2-column grid (`Spacing::LG` column gap, `Spacing::BASE` row gap) of 4 grouped sections (aligned with [02-shell-and-navigation.md](./02-shell-and-navigation.md) §7.2):

| Playback | Navigation & Shell |
| :--- | :--- |
| `Space` *(unfocused)* — Play / Pause | `Ctrl+K` — Command Palette |
| `Ctrl+Right` — Next Track | `Ctrl+L` or `/` *(unfocused)* — Focus Search |
| `Ctrl+Left` — Previous Track | `Ctrl+F` — Filter Current List |
| `Ctrl+Up` / `Ctrl+Down` — Volume ±5% | `Alt+Left` / `Alt+Right` — Back / Forward |
| `M` *(unfocused)* — Toggle Mute | `Ctrl+B` — Toggle Left Sidebar |
| `S` *(unfocused)* — Toggle Shuffle | `Ctrl+Shift+Q` / `Ctrl+J` — Toggle Queue Drawer |
| `R` *(unfocused)* — Cycle Repeat (`Off` -> `Context` -> `Track`) | `Ctrl+Shift+L` — Toggle Lyrics Drawer |
| `L` *(unfocused)* — Save / Remove Track | `Ctrl+,` — Open Settings |

| Track Lists & Menus | Overlays & Diagnostics |
| :--- | :--- |
| `Up` / `Down` — Move Row Selection | `Esc` — Close Modal / Menu |
| `Enter` — Play Selected Track | `F1` / `Ctrl+/` / `?` — Shortcuts Cheat Sheet |
| `Q` *(unfocused)* — Add Selected Track to Queue | `Ctrl+Shift+D` — Toggle FPS & RAM HUD |
| `Shift+F10` — Open Context Menu | |

- **Keycap Visual Token**: Each key token (`Ctrl`, `Space`, `K`) renders as an inline pill with `Palette::BG_ELEVATED` fill, `Radius::border(Palette::BORDER_DEFAULT, 1.0, Radius::XS)`, `Spacing::XS` vertical / `Spacing::SM` horizontal padding, and `Typography::MONO_HUD` (`Palette::TEXT_PRIMARY`). Multi-key chords separate keycaps with `+` in `Palette::TEXT_MUTED`.

---

## 8. Toast Notification System & `AudioKeyDrmBlocked` Fallback UX

### 8.1 Toast Stack Layout & Lifecycle

- **Anchor**: Bottom-right corner of the viewport, `Spacing::BASE` (`16.0 px`) from the right edge and `Layout::PLAYER_BAR_HEIGHT + Spacing::BASE` (`106.0 px`) above the bottom window edge (clear of the 90px player bar).
- **Stack Rules**:
  - Width: `360.0 px` fixed (`Spacing::SM` vertical gap between stacked toasts).
  - Maximum concurrent visible toasts: **`3`**. If a 4th arrives, the oldest auto-dismissing toast is evicted cleanly.
  - Surface: `Palette::BG_OVERLAY`, `Radius::border(Palette::BORDER_STRONG, 1.0, Radius::MD)`, `Elevation::OVERLAY_SHADOW`, `Spacing::MD` padding, plus a `3.0 px` left semantic accent strip.
  - **Hover Pause**: Hovering a toast pauses its auto-dismiss countdown so users never chase a disappearing action button.

### 8.2 Semantic Mapping (`NotificationLevel` -> Tokens)

| `NotificationLevel` | Left Accent & Icon Color | Background Wash (Badge) | `IconId` (`IconSize::MD`) | Default Auto-Dismiss |
| :--- | :--- | :--- | :--- | :--- |
| `Info` | `Palette::SEMANTIC_INFO` | `Palette::SEMANTIC_INFO_SUBTLE` | `IconId::Info` | `3500 ms` |
| `Success` | `Palette::SEMANTIC_SUCCESS` | `Palette::ACCENT_SUBTLE` | `IconId::CheckCircle` | `3000 ms` |
| `Warning` | `Palette::SEMANTIC_WARNING` | `Palette::SEMANTIC_WARNING_SUBTLE` | `IconId::AlertTriangle` | `6000 ms` (`8000 ms` if actionable) |
| `Error` | `Palette::SEMANTIC_ERROR` | `Palette::SEMANTIC_ERROR_SUBTLE` | `IconId::AlertCircle` | `7000 ms` |

### 8.3 Special Actionable UX: `librespot` `AudioKeyDrmBlocked` -> Spotify Connect Fallback

Spotify's PlayPlay DRM can block native `librespot` from obtaining an audio key for protected/lossless tracks (`SourcetifyError::AudioKeyDrmBlocked`). When `sourcetify-audio` handles this by falling back to `AudioBackendKind::SpotifyConnect` and emitting `CoreEvent::BackendFallback { from, to, reason }`:

1. **Immediate Non-Blocking Recovery**:
   - The UI never shows a modal error wall that interrupts browsing.
   - Instead, `OverlayManager` pushes a high-clarity **Actionable Warning Toast** (`NotificationLevel::Warning`, `8000 ms` auto-dismiss, paused on hover; deduplicated if multiple tracks trigger fallback within `10 s`):
     - **Left Accent & Icon**: `Palette::SEMANTIC_WARNING` + `IconId::AlertTriangle` (`IconSize::MD`) inside a `Palette::SEMANTIC_WARNING_SUBTLE` `28.0 px` icon badge (`Radius::SM`).
     - **Title** (`Typography::BODY_PRIMARY`, `Palette::TEXT_PRIMARY`): `"Switched to Spotify Connect"`
     - **Message** (`Typography::CAPTION`, `Palette::TEXT_SECONDARY`): `"Native playback was blocked by Spotify PlayPlay DRM for this track. Playback continues via Spotify Connect."`
     - **Action Row** (`Spacing::SM` gap):
       - Primary Toast CTA (`Palette::CONNECT_ACTIVE_SUBTLE` fill, `Palette::CONNECT_ACTIVE` text, `Radius::SM`, `Typography::CAPTION`): `"Pick Device"` -> opens the Player Bar Spotify Connect Device Picker popover and dispatches `UiCommand::RefreshDevices`.
       - Secondary Link (`Palette::TEXT_SECONDARY`, hover `Palette::TEXT_PRIMARY`, `Typography::CAPTION`): `"Audio Settings"` -> opens `ActiveModal::Settings` on `SettingsTab::AudioEngine`.
     - Dismiss button: `IconId::X` (`IconSize::XS`, `Palette::TEXT_MUTED`).

2. **Graceful Sub-Case: Zero Active Connect Devices (`SourcetifyError::NoActiveDevice`)**:
   - If the Connect fallback finds no active Spotify Connect target (`devices.is_empty()` or `PlaybackState.active_device.is_none()`):
     - Toast escalates cleanly with title `"No Active Spotify Connect Device"` and message `"Native playback hit PlayPlay DRM and no Connect target is awake. Open Spotify Desktop or your speaker once, then refresh."`
     - Primary Toast CTA becomes `"Refresh Devices"` (`IconId::RefreshCw`, dispatches `UiCommand::RefreshDevices`).

3. **Player Bar Continuity**:
   - Simultaneously, the Player Bar audio badge updates to `Palette::CONNECT_ACTIVE` (`Connect · <Device>` or `Connect · Select Device` when none active) per `03-player-bar-and-controls.md`, giving the user persistent visibility without modal clutter.

### 8.4 Standard Core Error & Rate-Limit Toasts

| `SourcetifyError` / `CoreEvent` | Level | Title | Actionable CTA |
| :--- | :--- | :--- | :--- |
| `SourcetifyError::RateLimited { retry_after_secs }` | `Warning` | `"Spotify API Rate Limited"` | None (`"Retrying automatically in {retry_after_secs}s"`) |
| `SourcetifyError::Unauthorized(_)` | `Error` | `"Spotify Session Expired"` | `"Sign In"` -> opens `ActiveModal::PkceLogin` |
| `SourcetifyError::Config(_)` | `Error` | `"Configuration Invalid"` | `"Setup Wizard"` -> opens `ActiveModal::OnboardingWizard` |
| `SourcetifyError::Network(_)` | `Warning` | `"Connection Interrupted"` | `"Retry"` -> re-dispatches last safe load command |
| `CoreEvent::CacheCleared` | `Success` | `"Cache Cleared"` | None (`"Artwork and metadata cache reset."`) |

---

## 9. Verification Checklist (Against `01-tokens-and-theme.md`)

- [x] **Color Tokens**: All surfaces, text, borders, accents, and semantics reference `Palette::*` exclusively (zero raw hex literals).
- [x] **Spacing & Layout**: All modal widths (`Layout::MODAL_WIDTH_MD`, `Layout::COMMAND_PALETTE_WIDTH`), shell offsets (`Layout::TITLEBAR_HEIGHT`, `Layout::PLAYER_BAR_HEIGHT`), row heights (`Layout::SIDEBAR_PLAYLIST_ROW_HEIGHT`), and paddings (`Spacing::*`) use canonical tokens.
- [x] **Icons**: Every icon references `IconId::*` and `IconSize::*`.
- [x] **Typography & Formatting**: All numeric timers, bitrates, cache counters, Client ID inputs, Redirect URIs, and Debug HUD readouts use `Typography::MONO_TIMESTAMP` or `Typography::MONO_HUD` with change-gated formatting (`1s` for timers, `250ms` for HUD).
- [x] **120fps `wgpu` Rules**: Zero backdrop blur shaders; `Elevation::NONE` inside scrollables; `Elevation::OVERLAY_SHADOW` restricted to L5 floating overlays; `window::frames()` subscribed only while animations, PKCE waiting ring, or `show_fps_hud` are active; zero UI-thread I/O.
