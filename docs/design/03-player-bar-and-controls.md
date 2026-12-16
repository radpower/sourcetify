# Sourcetify Player Bar & Audio Controls Specification

> **Target crate / modules**: `crates/sourcetify-ui/src/components/player_bar.rs`, `seekbar.rs`, `volume_slider.rs`, `connect_popover.rs` (Phase 2/3 implementation)
> **UI stack**: `iced 0.14` (`wgpu` backend, `canvas`, `svg`, `image`, `advanced`)
> **Token contract**: [01-tokens-and-theme.md](./01-tokens-and-theme.md) (`Palette`, `Typography`, `Fonts`, `Spacing`, `Layout`, `Radius`, `Elevation`, `IconId`, `IconSize`, `Motion`)
> **Backend contract**: [`crates/sourcetify-core`](../../crates/sourcetify-core/src/models.rs) (`PlaybackState`, `Track`, `RepeatMode`, `AudioQuality`, `AudioBackendKind`, `DeviceInfo`, `UiCommand`, `CoreEvent`)
> **Performance contract**: 120 FPS (`<= 8.33 ms` frame budget; zero UI-thread I/O; zero per-frame allocations; see [PERFORMANCE_BUDGET.md](../PERFORMANCE_BUDGET.md))

---

## 1. Persistent Player Bar Layout & Surface Contract

The persistent bottom player bar remains anchored across all authenticated application routes (`Home`, `Search`, `Playlist`, `Album`, `Artist`, `Library`) at a fixed height of **`Layout::PLAYER_BAR_HEIGHT` (`90.0 px`)**.

### 1.1 Surface, Border & Elevation
- **Container Height**: `Length::Fixed(Layout::PLAYER_BAR_HEIGHT)` (`90.0 px`), full window width (`Length::Fill`).
- **Background Fill**: `Palette::BG_SURFACE` (`#0E1116`, L1 surface).
- **Top Structural Hairline**: `1.0 px` top border in `Palette::BORDER_SUBTLE` (`rgba(255, 255, 255, 0.06)`).
- **Drop Shadow**: `Elevation::NONE` on the bar itself. Only floating overlays spawned from the bar (Expanded Artwork Preview, Scrub Timestamp Tooltip, Volume Readout Tooltip, and the Spotify Connect Device Picker Popover) use L5 styling: `Palette::BG_OVERLAY`, `Radius::border(Palette::BORDER_STRONG, 1.0, ...)`, and `Elevation::OVERLAY_SHADOW`.
- **Backdrop Blurs**: **None**. Zero blur shaders are permitted.
- **Horizontal Padding**: `Spacing::BASE` (`16.0 px`) left and right; vertically centered content with `Spacing::MD` (`12.0 px`) inter-zone gap.

### 1.2 Three-Zone Spatial Architecture

```text
+----------------------------------------------------------------------------------------------------------+
| 1px Palette::BORDER_SUBTLE                                                                               |
| +-------------------------------+  +----------------------------------+  +-----------------------------+ |
| | [56x56] Track Title        ♡  |  |        🔀   ⏮   [ ▶ ]   ⏭   🔁    |  | 🎤  ☰  🔊Connect  [Badge]   | |
| |  Cover  Artist 1, Artist 2    |  | 01:42 [========●-----------] 03:58|  |     🔇 [======●---]         | |
| +-------------------------------+  +----------------------------------+  +-----------------------------+ |
|  LEFT (~30%, min 240px)             CENTER (~40%, max 640px)              RIGHT (~30%, min 260px)        |
+----------------------------------------------------------------------------------------------------------+
```

| Zone | Width Rule (`iced` Layout) | Alignment | Primary Contents |
| :--- | :--- | :--- | :--- |
| **Left — Now Playing** | `Length::FillPortion(3)`, min `240.0 px` | Left-aligned, vertically centered | `56x56` artwork (+ hover expand preview), track title, clickable artist links, Like/Save heart toggle |
| **Center — Transport & Seek** | `Length::FillPortion(4)`, `max_width(640.0)` | Center-aligned column, `Spacing::XS` (`4.0 px`) vertical gap | 5-button transport row + 120fps locally-interpolated seekbar with flanking timestamps |
| **Right — Utilities & Output** | `Length::FillPortion(3)`, min `260.0 px` | Right-aligned row, `Spacing::SM` (`8.0 px`) / `Spacing::MD` (`12.0 px`) gaps | Lyrics toggle, Queue drawer toggle, Connect picker trigger, Audio quality/backend badge, Mute + Volume slider |

### 1.3 Responsive Narrow Breakpoints & Idle State

- **Wide (`>= 1200.0 px`)**: Full `30% / 40% / 30%` balance; Audio Quality/Backend badge displays full text (`OGG 320k · WASAPI` or `Connect · <Device>`).
- **Compact (`900.0 px .. 1199.0 px`)**: Center max-width compresses fluidly down to `380.0 px`; Connect device name in the badge truncates cleanly with ellipsis (`max_width(130.0)`); track title and artist row clip with single-line ellipsis (`wrapping(text::Wrapping::None)` + `shaping` truncation) without overlapping center transport buttons.
- **Very Narrow (`< 900.0 px`)**: Volume slider compresses from `104.0 px` to `76.0 px`; quality badge collapses to concise tier/backend label (`320k · WASAPI` or `Connect`) with full text preserved on hover tooltip.
- **Idle / No Track Loaded (`PlaybackState::current_track == None`)**:
  - Left zone renders a `56x56` `Palette::BG_ELEVATED` placeholder box (`Radius::MD`) with a centered `IconId::Waveform` (`IconSize::LG`, `Palette::TEXT_MUTED`) and `"Nothing playing"` (`Typography::BODY_SECONDARY`, `Palette::TEXT_MUTED`). Heart toggle is hidden/disabled.
  - Center zone renders transport controls in disabled muted state (`Palette::TEXT_MUTED`, Play CTA dimmed to `Palette::BG_ELEVATED` with `Palette::TEXT_MUTED` glyph) and `00:00` / `00:00` timestamps (`Typography::MONO_TIMESTAMP`, `Palette::TEXT_MUTED`) on an inert `Palette::SEEKBAR_TRACK` rail.
  - Right zone keeps Queue, Connect Device Picker, Quality/Backend badge, and Volume controls interactive so the user can pick a Connect device or pre-adjust volume before pressing play.

---

## 2. Left Section — Now Playing Metadata & Like Action

### 2.1 Album Art Thumbnail & Hover Expand Preview

#### Thumbnail (`56.0 x 56.0 px`)
- **Geometry**: `56.0 x 56.0 px` square container (`Radius::MD` = `8.0 px` rounded clip), `1.0 px` inner hairline `Palette::BORDER_SUBTLE`.
- **Loading & Cache Fade-In**:
  - Initially renders `Palette::BG_ELEVATED` (`#141820`) placeholder (`IconId::Waveform`, `IconSize::MD`, `Palette::TEXT_MUTED`) while requesting `UiCommand::RequestArtwork { url }`.
  - When `CoreEvent::ArtworkReady { url, bytes, .. }` arrives (already fetched/cached off-UI-thread by `sourcetify-cache`), UI stores a single `iced::widget::image::Handle::from_bytes(bytes)` in `PlayerBarState` (never decoded in `view()`).
  - Opacity animates `0.0 -> 1.0` over `Motion::DURATION_MAX` (`180 ms`) using `Motion::ease_out_expo` (snaps immediately if `reduced_motion` is enabled).
- **Hover Affordance**: Subtle `1.0 px` border transition (`Palette::BORDER_SUBTLE -> Palette::BORDER_STRONG`) over `Motion::DURATION_MICRO` (`80 ms`) plus an unobtrusive top-right expand chevron hint (`IconId::ChevronDown` rotated 180° / expand indicator, `IconSize::XS`, `Palette::TEXT_PRIMARY` on `SCRIM_MODAL` pill).

#### Hover Expand Preview (Floating L5 Overlay)
Hovering the `56x56` thumbnail for `>= 120 ms` (lightweight hover-intent timestamp check so casual cursor sweeps across the bottom corner do not flicker) reveals an expanded preview card floating **above** the thumbnail without altering the `90.0 px` bar height:
- **Overlay Placement**: Anchored `Spacing::SM` (`8.0 px`) above the top edge of the player bar, left-aligned at `Spacing::BASE` (`16.0 px`).
- **Surface & Shadow**: `Palette::BG_OVERLAY` (`#161B24`), `Radius::border(Palette::BORDER_STRONG, 1.0, Radius::LG)`, `Elevation::OVERLAY_SHADOW`, internal padding `Spacing::SM` (`8.0 px`).
- **Expanded Artwork**: `224.0 x 224.0 px` crisp `iced::widget::image` (`Radius::MD` = `8.0 px`) reusing the **exact same cached `image::Handle`** (zero duplicate decoding or memory copy).
- **Footer Caption**: Album name (`Typography::CAPTION`, `Palette::TEXT_PRIMARY`, single-line ellipsis) + release year if present (`Typography::MICRO`, `Palette::TEXT_MUTED`).
- **Animation**: Scale `0.94 -> 1.0` and opacity `0.0 -> 1.0` over `Motion::DURATION_FAST` (`120 ms`, `Motion::ease_out_cubic`).
- **Interaction & Dismissal**:
  - Clicking the thumbnail or expanded preview dispatches navigation to `Route::Album(album.id)` (or toggles the Now Playing right drawer if no album ID is present on a local file).
  - Dismisses cleanly on cursor exit from both the thumbnail and the preview bounds (with a `80 ms` grace bridge across the `8.0 px` gap) or on `Esc`.

### 2.2 Track Title & Clickable Artist Links

A vertical column (`Spacing::XXS` = `2.0 px` or `Spacing::XS` = `4.0 px` gap, `Length::Fill` with `clip` truncation):

1. **Track Title Row**:
   - Font: `Typography::BODY_PRIMARY` (`14.0 px`, line height `20.0 px`, `Fonts::UI_SANS` Medium).
   - Color: `Palette::TEXT_PRIMARY` (`#F3F6FA`). Hovering turns text underline-accented or shifts to `Palette::ACCENT_HOVER` (`#2EE8A0`) to signal clickability.
   - Click Action: Navigates to `Route::Album(album.id)` (if `track.album` is `Some`), otherwise opens the Now Playing drawer.
   - Explicit Badge (optional, when `track.explicit == true`): Compact `E` tag (`16.0 x 16.0 px`, `Radius::XS`, `Palette::BG_ELEVATED`, `1.0 px` `Palette::BORDER_DEFAULT`, `Typography::MICRO`, `Palette::TEXT_SECONDARY`) inline after title or before artists.
   - Long Titles: Single-line ellipsis truncation (no scrolling marquee in Phase 1/2 to keep idle GPU ticks at `0%` when paused); hovering a clipped title shows a lightweight L5 text tooltip with the full track name.

2. **Clickable Artist Links Row**:
   - Iterates `track.artists: Vec<ArtistSummary>` (`0..track.artists.len()`).
   - Each artist renders as an individual borderless `button` with `Padding::ZERO`, `Typography::CAPTION` (`12.0 px`, line height `16.0 px`, `Fonts::UI_SANS` Medium):
     - Resting color: `Palette::TEXT_SECONDARY` (`#A0AAB8`).
     - Hover color: `Palette::TEXT_PRIMARY` (`#F3F6FA`) + subtle underline indicator (`Motion::DURATION_MICRO`, `80 ms`).
     - Focus state: `2.0 px` `Palette::BORDER_FOCUS` ring (`Radius::XS`).
   - Separators between multiple artists: non-clickable `", "` text span in `Palette::TEXT_MUTED` (`#667080`).
   - Click Action: Dispatches `NavMessage::OpenArtist(artist.id.clone())` (which triggers `UiCommand::LoadArtist(artist.id)`).
   - Overflow safety: If an artist list exceeds available width, truncate cleanly after the visible span with ellipsis rather than wrapping to a second line (keeping the player bar strictly single-deck vertically).

### 2.3 Like / Save Heart Toggle with Micro-Animation

Positioned immediately to the right of the metadata column (`Spacing::SM` = `8.0 px` gap):
- **Hit Target**: `32.0 x 32.0 px` circular/rounded button (`Radius::PILL`), `Elevation::NONE`.
- **Hover Fill**: `Palette::BG_ELEVATED_HOVER` (`#1B202B`) fading over `Motion::DURATION_MICRO` (`80 ms`).
- **Icon Tokens (`IconSize::LG` = `20.0 px`)**:
  - Unsaved (`is_saved == false`): `IconId::HeartOutline`, `Palette::TEXT_SECONDARY` (hover `Palette::TEXT_PRIMARY`).
  - Saved (`is_saved == true`): `IconId::HeartFilled`, `Palette::ACCENT_PRIMARY` (`#10D98B`), hover `Palette::ACCENT_HOVER` (`#2EE8A0`).
- **Optimistic State & Core Reconciliation**:
  1. On click, UI immediately flips `is_saved_local = !is_saved_local` and starts `heart_anim_start = Some(Instant::now())` so feedback is zero-latency.
  2. UI enqueues `try_send_command(cmd_tx, UiCommand::SetTrackSaved { track_id, saved })`.
  3. When `CoreEvent::TrackSavedStatus { track_id, saved }` returns from the backend (either after `save_tracks` / `remove_saved_tracks` or initial `check_saved_tracks` on track change), `PlayerBarState` reconciles `is_saved` if `track_id` matches the active track. If the backend emits `CoreEvent::Error`, revert `is_saved_local` and show a toast.
- **Micro-Animation (`<= 120 ms`)**:
  - Saving (`false -> true`): Scale curve `1.0 -> 1.18 -> 1.0` over `Motion::DURATION_FAST` (`120 ms`) driven by `Motion::ease_out_cubic(t)` (e.g., `t < 0.45`: `lerp_f32(1.0, 1.18, ease_out_cubic(t / 0.45))`; `t >= 0.45`: `lerp_f32(1.18, 1.0, ease_out_cubic((t - 0.45) / 0.55))`).
  - Unsaving (`true -> false`): Subtle press-dip `1.0 -> 0.88 -> 1.0` over `Motion::DURATION_MICRO` (`80 ms`).
  - Reduced Motion: Snaps directly to `1.0` scale with instant color/icon swap.

---

## 3. Center Section — Transport Controls & 120fps Seekbar

The center column stacks two tightly coupled rows with `Spacing::XS` (`4.0 px`) vertical spacing:
1. **Top Row**: Transport control cluster (`40.0 px` tall).
2. **Bottom Row**: Elapsed timestamp + 120fps canvas seekbar + Duration timestamp (`20.0 px` interactive height).

### 3.1 Transport Controls Row

Controls are horizontally centered with `Spacing::MD` (`12.0 px`) between buttons:

| Control | Hit Size | Icon & Size | Resting / Hover / Active Styling | Action (`UiCommand`) |
| :--- | :--- | :--- | :--- | :--- |
| **Shuffle** | `32.0 x 32.0 px`, `Radius::PILL` | `IconId::Shuffle`, `IconSize::MD` (`18.0 px`) | Off: `Palette::TEXT_SECONDARY` (hover `TEXT_PRIMARY`). On: `Palette::ACCENT_PRIMARY` + `4.0 px` dot (`Palette::ACCENT_PRIMARY`) `2.0 px` below glyph | `UiCommand::SetShuffle(!state.shuffle)` |
| **Previous** | `32.0 x 32.0 px`, `Radius::PILL` | `IconId::SkipBack`, `IconSize::LG` (`20.0 px`) | `Palette::TEXT_SECONDARY` -> hover `Palette::TEXT_PRIMARY` on `Palette::BG_ELEVATED_HOVER` | `UiCommand::PreviousTrack` |
| **Play / Pause (Primary CTA)** | `40.0 x 40.0 px`, `Radius::PILL` | `IconId::Play` (when paused) / `IconId::Pause` (when playing), `IconSize::XL` (`24.0 px`) | Fill: `Palette::ACCENT_PRIMARY`, hover `Palette::ACCENT_HOVER`, pressed `Palette::ACCENT_PRESSED`. Glyph: `Palette::TEXT_ON_ACCENT` (`#06130D`). Subtle press scale `1.0 -> 0.94` over `Motion::DURATION_MICRO` (`80 ms`) | `UiCommand::TogglePlayPause` |
| **Next** | `32.0 x 32.0 px`, `Radius::PILL` | `IconId::SkipForward`, `IconSize::LG` (`20.0 px`) | `Palette::TEXT_SECONDARY` -> hover `Palette::TEXT_PRIMARY` on `Palette::BG_ELEVATED_HOVER` | `UiCommand::NextTrack` |
| **Repeat** | `32.0 x 32.0 px`, `Radius::PILL` | `Off`/`Context`: `IconId::Repeat`; `Track`: `IconId::RepeatOne`, `IconSize::MD` (`18.0 px`) | `Off`: `Palette::TEXT_SECONDARY`. `Context` / `Track`: `Palette::ACCENT_PRIMARY` + `4.0 px` active dot below glyph | `UiCommand::SetRepeat(state.repeat.next())` |

- **Optical Alignment**: The `IconId::Play` triangle SVG includes a `+1.5 px` horizontal optical offset inside its `24x24` viewBox so it looks geometrically centered inside the `40x40` `Radius::PILL` circle.
- **Keyboard Focus**: Every transport button supports Tab focus with a `2.0 px` `Palette::BORDER_FOCUS` (`rgba(16, 217, 139, 0.85)`) ring (`Radius::PILL`).

### 3.2 120fps Locally-Interpolated Seekbar Architecture

To achieve locked **120fps (`8.33 ms` per frame)** smooth playhead motion between backend state updates (whether `librespot` native audio ticks or `SpotifyConnect` polling intervals) with **zero jitter** and **zero per-frame heap allocations**, the seekbar uses a monotonic local clock anchor paired with an `iced::widget::canvas::Program`.

#### A. Monotonic Clock Interpolation & Anti-Jitter Rules

```rust
pub struct SeekClockState {
    pub track_id: Option<String>,
    pub is_playing: bool,
    pub duration_ms: u64,
    /// Anchor position synced from PlaybackState or user seek commit.
    pub anchor_progress_ms: u64,
    /// Monotonic local timestamp when `anchor_progress_ms` was captured.
    pub anchor_instant: std::time::Instant,
    /// Timestamp until which stale backend ticks are ignored after a user seek.
    pub seek_guard_until: Option<std::time::Instant>,
    /// Interactive scrubbing state.
    pub is_scrubbing: bool,
    pub scrub_preview_ms: u64,
    pub hover_ms: Option<u64>,
    pub hover_x: f32,
    /// Pre-formatted timestamp strings (rebuilt ONLY on integer-second changes).
    pub elapsed_label: String,
    pub duration_label: String,
    pub hover_label: String,
    last_elapsed_sec: u64,
    last_duration_sec: u64,
    last_hover_sec: u64,
}
```

1. **Monotonic Anchoring (Never Depend on Wall-Clock Drift in `view()`)**:
   - Backend `PlaybackState` carries `progress_ms: u64`, `duration_ms: u64`, `is_playing: bool`, and `sampled_at_ms: i64` (UTC epoch ms).
   - Immediately upon receiving `CoreEvent::PlaybackStateChanged(state)` in `update()`, compute any transit age `(Utc::now().timestamp_millis() - state.sampled_at_ms).max(0) as u64` (only if `state.is_playing && state.sampled_at_ms > 0`), add to `state.progress_ms`, clamp to `state.duration_ms`, and store `anchor_instant = Instant::now()`.
   - During every `8.33 ms` frame, `current_position_ms()` computes pure `Instant::elapsed()` arithmetic:
     ```rust
     pub fn display_position_ms(&self) -> u64 {
         if self.is_scrubbing {
             return self.scrub_preview_ms.min(self.duration_ms);
         }
         if !self.is_playing {
             return self.anchor_progress_ms.min(self.duration_ms);
         }
         let elapsed = self.anchor_instant.elapsed().as_millis() as u64;
         self.anchor_progress_ms.saturating_add(elapsed).min(self.duration_ms)
     }
     ```
2. **Jitter Deadband (`< 250 ms`)**:
   - When `CoreEvent::PlaybackStateChanged` arrives for the **same `track_id`** while `is_playing == true` and `!is_scrubbing`:
     - Compute `drift = (incoming_adjusted_ms as i64 - self.display_position_ms() as i64).abs()`.
     - If `drift < 250`, **do not reset** `anchor_progress_ms` / `anchor_instant` (minor Web API network RTT or audio buffer jitter is absorbed invisibly so the playhead never micro-stutters backward).
     - If `drift >= 250` (external Connect seek, track restart, or pause/resume), snap `anchor_progress_ms` and `anchor_instant` cleanly.
3. **Post-Seek Anti-Snapback Guard (`400 ms`)**:
   - When the user releases the mouse after scrubbing to `target_ms`, the UI immediately sets `anchor_progress_ms = target_ms`, `anchor_instant = Instant::now()`, `seek_guard_until = Some(Instant::now() + Duration::from_millis(400))`, and dispatches `UiCommand::SeekMs(target_ms)`.
   - Any in-flight `PlaybackStateChanged` emitted *before* the backend processed `SeekMs` arriving inside that `400 ms` window (whose `progress_ms` is far from `target_ms`) is ignored, eliminating the classic "seekbar jumps back to old spot for 1 frame before jumping forward" bug.

#### B. On-Demand 120Hz Frame Subscription (0% Idle GPU/CPU)
Aligned with [01-tokens-and-theme.md §6.2](./01-tokens-and-theme.md#62-iced-014-wgpu-120hz-rendering-architecture-rules):
- The application subscribes to `iced::window::frames()` **only** when:
  - `seek_clock.is_playing && seek_clock.duration_ms > 0`
  - OR `seek_clock.is_scrubbing`
  - OR `player_bar.has_active_animations()` (heart pop, button press, hover expand, rail thickness hover transition `<= 180 ms`, popover transition, or artwork fade-in).
- When paused and all `<= 180 ms` transitions complete, `iced` receives zero `FrameTick` messages (`0%` CPU/GPU idle).

#### C. Zero-Allocation Pre-Formatted Timestamps
- Flanking readouts use `Typography::MONO_TIMESTAMP` (`11.5 px`, line height `14.0 px`, `Fonts::MONO_TABULAR_MEDIUM`) so digits `0–9` have identical advance widths (zero horizontal jitter).
- Left readout (`elapsed_label`): `Palette::TEXT_SECONDARY` (or `Palette::ACCENT_PRIMARY` while actively scrubbing), minimum fixed width `42.0 px` (`48.0 px` for `>= 1 hour` tracks `H:MM:SS`), right-aligned.
- Right readout (`duration_label`): `Palette::TEXT_MUTED`, minimum fixed width `42.0 px`, left-aligned.
- **String Cache Rule**: `format_mm_ss(ms)` runs **only** when `display_ms / 1000 != last_elapsed_sec` (at most 1× per second during playback, or on scrub second change), never per `8.33 ms` frame.

#### D. `iced::widget::canvas::Program` Visual & Interaction Spec
- **Container & Hit Box**: `Length::Fill` width, `20.0 px` vertical hit box height (centers the visual `4.0 px` / `6.0 px` rail vertically so users have a generous `20 px` mouse target without visual bloat).
- **Rail Visuals**:
  - Resting height: `4.0 px`, `Radius::PILL`.
  - Hover / Scrub height: smoothly expands `4.0 -> 6.0 px` over `Motion::DURATION_FAST` (`120 ms`, `Motion::ease_out_cubic`).
  - Unplayed rail fill: `Palette::SEEKBAR_TRACK` (`rgba(255, 255, 255, 0.14)`).
  - Played progress fill: `Palette::ACCENT_PRIMARY` (`#10D98B`) at rest; `Palette::ACCENT_HOVER` (`#2EE8A0`) when hovered or scrubbing.
- **Thumb Knob**:
  - Resting: `0.0 px` (hidden for clean minimal geometry).
  - Hovered: scales `0.0 -> 12.0 px` diameter (`Radius::PILL`) in `Palette::TEXT_PRIMARY` (`#F3F6FA`) over `Motion::DURATION_FAST` (`120 ms`).
  - Actively Scrubbing: `14.0 px` diameter in `Palette::TEXT_PRIMARY` surrounded by a `20.0 px` soft halo in `Palette::ACCENT_RING` (`rgba(16, 217, 139, 0.28)`).
- **`canvas::Cache` Strategy**:
  - Static unplayed rail geometry sits in `rail_cache: canvas::Cache` (cleared only when bounds width or hover height changes).
  - Dynamic active fill + thumb render directly in `canvas::Program::draw` (2 primitives: 1 rounded rect + 1 circle, `< 0.05 ms` GPU cost) or via a playhead cache cleared only when `playhead_px` shifts by `>= 0.5 px`.
- **Interactive Scrubbing & Hover Timestamp Tooltip**:
  - **Hover (`CursorMoved`)**: Tracks normalized cursor ratio `r = (x / width).clamp(0.0, 1.0)` -> `hover_ms = (r as f64 * duration_ms as f64).round() as u64`. Displays a compact L5 floating tooltip directly above `hover_x` (clamped inside seekbar horizontal bounds):
    - Style: `Palette::BG_OVERLAY`, `Radius::border(Palette::BORDER_STRONG, 1.0, Radius::XS)`, `Elevation::OVERLAY_SHADOW`, padding `[Spacing::XXS, Spacing::SM]` (`2px 8px`).
    - Text: `hover_label` (`Typography::MONO_TIMESTAMP`, `Palette::TEXT_PRIMARY`).
  - **Drag Start (`ButtonPressed(Left)`)**: Sets `is_scrubbing = true`, captures pointer (`event::Status::Captured`) so vertical pointer drift while dragging horizontally continues scrubbing smoothly, and updates `scrub_preview_ms` at 120Hz.
  - **Drag Commit (`ButtonReleased(Left)`)**: Commits `UiCommand::SeekMs(scrub_preview_ms)` via `try_send_command`, activates the `400 ms` anti-snapback guard, and clears `is_scrubbing`.
  - **Drag Cancel (`Esc` or `ButtonPressed(Right)`)**: Aborts scrubbing without emitting `UiCommand::SeekMs`, restoring live `display_position_ms()`.
  - **Keyboard Scrubbing**: When seekbar is focused, `ArrowLeft` / `ArrowRight` seeks `∓5,000 ms` (`Shift + Arrow` seeks `∓15,000 ms`) with `2.0 px` `Palette::BORDER_FOCUS` focus outline.

---

## 4. Right Section — Utility Toggles, Connect Picker, Quality Badge & Volume

Controls are aligned right-to-left with `Spacing::SM` (`8.0 px`) between icon buttons and `Spacing::MD` (`12.0 px`) before the volume cluster.

### 4.1 Lyrics Toggle & Queue Drawer Toggle

| Control | Hit Size | Icon & Size | Active State | Behavior |
| :--- | :--- | :--- | :--- | :--- |
| **Lyrics Toggle** | `32.0 x 32.0 px`, `Radius::PILL` | `IconId::Lyrics`, `IconSize::MD` (`18.0 px`) | `Palette::ACCENT_PRIMARY` + `4.0 px` active dot below glyph when Right Drawer is open on `Lyrics` tab | Opens Right Drawer (`Layout::RIGHT_DRAWER_WIDTH = 320.0 px`) to `Lyrics` tab, or collapses drawer if already active |
| **Queue Toggle** | `32.0 x 32.0 px`, `Radius::PILL` | `IconId::QueueList`, `IconSize::MD` (`18.0 px`) | `Palette::ACCENT_PRIMARY` + `4.0 px` active dot below glyph when Right Drawer is open on `Queue` tab | Opens Right Drawer (`Layout::RIGHT_DRAWER_WIDTH = 320.0 px`) to `Queue` tab, or collapses drawer if already active |

- Resting state: `Palette::TEXT_SECONDARY`, hover `Palette::TEXT_PRIMARY` on `Palette::BG_ELEVATED_HOVER` (`Motion::DURATION_MICRO`, `80 ms`).
- When `current_track == None`, Lyrics toggle is dimmed (`Palette::TEXT_MUTED`), while Queue toggle remains enabled to inspect or manage upcoming items.

### 4.2 Spotify Connect Device Picker Popover

#### Trigger Button
- **Hit Size**: `32.0 x 32.0 px` (`Radius::PILL`), or expands into active pill when integrated with device indicator.
- **Icon**: `IconId::SpeakerConnect`, `IconSize::LG` (`20.0 px`).
- **Color**:
  - Local playback (`AudioBackendKind::LibrespotNative` or local `Auto`): `Palette::TEXT_SECONDARY` (hover `Palette::TEXT_PRIMARY`).
  - Remote Connect active (`AudioBackendKind::SpotifyConnect`): `Palette::CONNECT_ACTIVE` (`#18E299`) with `Palette::CONNECT_ACTIVE_SUBTLE` (`rgba(24, 226, 153, 0.16)`) circular wash and `4.0 px` `Palette::CONNECT_ACTIVE` dot below glyph.
- **Click Action**: Toggles `connect_popover_open` and, on open, immediately enqueues `UiCommand::RefreshDevices` via `try_send_command`.

#### Popover Layout & States (Level 5 Floating Overlay)
- **Anchoring**: Floats `Spacing::SM` (`8.0 px`) above the Connect trigger button, right-aligned to the trigger/right edge (`Spacing::BASE` = `16.0 px` inset from window edge).
- **Dimensions**: Width `300.0 px`, dynamic height up to `360.0 px` (scrollable device list when > 4 devices).
- **Surface & Elevation**: `Palette::BG_OVERLAY` (`#161B24`), `Radius::border(Palette::BORDER_STRONG, 1.0, Radius::LG)`, `Elevation::OVERLAY_SHADOW`, internal padding `Spacing::MD` (`12.0 px`).
- **Motion**: Appears with `0.96 -> 1.0` scale + `0.0 -> 1.0` opacity over `Motion::DURATION_FAST` (`120 ms`, `Motion::ease_out_cubic`).
- **Dismissal**: Transparent click-outside backdrop layer behind the L5 overlay or `Esc` closes the popover cleanly without affecting underlying playback.

```text
+--------------------------------------------+
| Connect to a device                   [↻]  |  <- Typography::TITLE_CARD + RefreshCw
+--------------------------------------------+
| [●] Current output                         |
|     🔊 This Computer (WASAPI)              |  <- AudioBackendKind::LibrespotNative
|     OGG 320k · Low-latency local output    |     or active Connect DeviceInfo
+--------------------------------------------+
| Select another device                      |  <- Typography::MICRO uppercase TEXT_MUTED
|  ┌──────────────────────────────────────┐  |
|  │ 🔊 Living Room Receiver       Active │  |  <- DeviceInfo { is_active: true }
|  │    Speaker · Connect                 │  |     Palette::CONNECT_ACTIVE_SUBTLE
|  └──────────────────────────────────────┘  |
|  │ 🔊 Afonso's iPhone                   │  |  <- Hover: Palette::BG_ELEVATED_HOVER
|  │    Smartphone · Connect              │  |
|  │ 🔊 Studio Monitor (Restricted)       │  |  <- is_restricted: muted, non-clickable
+--------------------------------------------+
```

- **Popover Sections**:
  1. **Header**: `"Connect to a device"` (`Typography::TITLE_CARD`, `Palette::TEXT_PRIMARY`) + Refresh button (`IconId::RefreshCw`, `IconSize::SM`, dispatches `UiCommand::RefreshDevices`) + Close button (`IconId::X`, `IconSize::SM`).
  2. **Local Native Output Row**: Represents local playback (`AudioBackendKind::LibrespotNative`). Clicking switches back to local playback via `UiCommand::SetAudioBackend(AudioBackendKind::LibrespotNative)` (unless `native-librespot` is compiled out/unavailable or DRM-blocked, in which case a subtle `Typography::MICRO` hint in `Palette::SEMANTIC_WARNING` indicates Connect mode is required).
  3. **Remote Connect Devices List (`CoreEvent::DevicesUpdated(Vec<DeviceInfo>)`)**:
     - Each `DeviceInfo` row (`48.0 px` height, `Radius::SM`, horizontal padding `Spacing::SM`):
       - Left icon: `IconId::Waveform` (`Palette::CONNECT_ACTIVE`, `IconSize::MD`) if `device.is_active`, else `IconId::SpeakerConnect` (`Palette::TEXT_SECONDARY`, `IconSize::MD`).
       - Primary label: `device.name` (`Typography::BODY_PRIMARY`, `Palette::CONNECT_ACTIVE` when `is_active`, `Palette::TEXT_PRIMARY` otherwise, `Palette::TEXT_MUTED` when `is_restricted`).
       - Secondary subtitle: Formatted `DeviceType` (`Computer`, `Smartphone`, `Speaker`, `TV`, `AVR`, etc.) + `" · Private session"` (`if is_private_session`) or `" · Restricted"` (`if is_restricted`) in `Typography::MICRO` (`Palette::TEXT_MUTED`).
       - Right indicator: `IconId::Check` (`IconSize::SM`, `Palette::CONNECT_ACTIVE`) on `device.is_active`.
     - Click on an available non-restricted device: Optimistically sets loading indicator, dispatches `UiCommand::TransferPlayback { device_id: device.id, force_play: true }`, and closes popover on confirmation (`PlaybackStateChanged`).
  4. **Empty State**: If `devices.is_empty()` after refresh, displays `IconId::SpeakerConnect` (`IconSize::XL`, `Palette::TEXT_MUTED`) + `"No remote devices found"` (`Typography::BODY_SECONDARY`) + `"Open Spotify on another device on your network to control it via Connect."` (`Typography::CAPTION`, `Palette::TEXT_MUTED`).

### 4.3 Audio Quality & Backend Status Badge

Displays real-time output status derived directly from `PlaybackState.backend`, `PlaybackState.quality`, `PlaybackState.active_device`, and any active `CoreEvent::BackendFallback` notice.

- **Geometry & Typography**:
  - Pill container: `Radius::PILL`, height `24.0 px`, horizontal padding `Spacing::SM` (`8.0 px`), vertical padding `Spacing::XXS` (`2.0 px`), `Spacing::XS` (`4.0 px`) inner icon-to-text gap.
  - Text style: `Typography::MONO_HUD` (`11.0 px`, `Fonts::MONO_TABULAR_MEDIUM`, single-line ellipsis with `max_width(172.0)`).
- **State Variants**:

| State | Label Format | Fill & Border | Text & Icon Color |
| :--- | :--- | :--- | :--- |
| **Native `librespot` (WASAPI)** | `"{quality} · WASAPI"` e.g. `OGG 320k · WASAPI` (`AudioQuality::badge_label()`) | `Palette::BG_ELEVATED`, `1.0 px` `Palette::BORDER_DEFAULT` | `Palette::TEXT_SECONDARY`, subtle `IconId::Waveform` (`IconSize::XS`, `Palette::ACCENT_PRIMARY` while playing) |
| **Spotify Connect Active** | `"Connect · {device_name}"` (or `"{quality} · Connect"` if no device name yet, e.g. `FLAC Lossless · Connect`) | `Palette::CONNECT_ACTIVE_SUBTLE`, `1.0 px` `Palette::ACCENT_RING` | `Palette::CONNECT_ACTIVE`, `IconId::SpeakerConnect` (`IconSize::XS`) |
| **DRM Fallback Active** (`AudioKeyDrmBlocked`) | `"Connect · {device_name}"` (or `"Connect Fallback"`) | `Palette::SEMANTIC_WARNING_SUBTLE`, `1.0 px` `Palette::SEMANTIC_WARNING` (at `0.45` alpha or `BORDER_DEFAULT`) | `Palette::SEMANTIC_WARNING`, `IconId::AlertTriangle` (`IconSize::XS`) |
| **No Active Device / Idle** | `"{quality} · {backend}"` (`AudioBackendKind::display_label()`) | `Palette::BG_ELEVATED`, `1.0 px` `Palette::BORDER_SUBTLE` | `Palette::TEXT_MUTED` |

- **Click & Tooltip Behavior**:
  - Hovering shows a concise L5 tooltip detailing codec/bitrate, backend (`LibrespotNative` vs `SpotifyConnect`), active `DeviceInfo.name`, and (if `BackendFallback` fired) the reason string (`AudioKeyDrmBlocked — switched to Spotify Connect`).
  - Clicking opens either the **Connect Device Picker Popover** (when in Connect/fallback mode) or jumps to **Settings -> Audio Engine** (when in local WASAPI mode).

### 4.4 Smooth Volume Slider, Mute Toggle & Mouse-Wheel Step Support

#### Mute Toggle Button
- **Hit Size**: `32.0 x 32.0 px` (`Radius::PILL`).
- **Dynamic Icon (`IconSize::MD` = `18.0 px`)**:
  - `muted || volume_percent == 0`: `IconId::VolumeMute` (`Palette::TEXT_MUTED`, or `Palette::SEMANTIC_WARNING` when explicitly muted while stored `volume_percent > 0`).
  - `1..=50`: `IconId::VolumeLow` (`Palette::TEXT_SECONDARY`, hover `Palette::TEXT_PRIMARY`).
  - `51..=100`: `IconId::VolumeHigh` (`Palette::TEXT_SECONDARY`, hover `Palette::TEXT_PRIMARY`).
- **Click Action**: Dispatches `UiCommand::ToggleMute` via `try_send_command`. Preserves the underlying `volume_percent` so unmuting restores the exact prior level.

#### Smooth Canvas Volume Slider
- **Dimensions**: Width `104.0 px` (`76.0 px` at `< 900 px` narrow breakpoint), `20.0 px` vertical hit box centering a `4.0 px` (`6.0 px` hover/drag) `Radius::PILL` rail.
- **Visual Tokens**:
  - Background rail: `Palette::SEEKBAR_TRACK`.
  - Active fill: `Palette::ACCENT_PRIMARY` (`Palette::ACCENT_HOVER` when hovered/dragged). When `muted == true`, fill remains rendered at `volume_percent` in `Palette::TEXT_MUTED` so the user retains visual reference of the stored level.
  - Thumb knob: Hidden at rest (`0.0 px`), smoothly scales to `12.0 px` (`14.0 px` while dragging) in `Palette::TEXT_PRIMARY` (`Motion::DURATION_FAST`, `120 ms`).
- **Non-Blocking Drag & Channel Throttling**:
  - While dragging (`is_dragging_volume == true`), `PlayerBarState.local_volume_percent` updates every frame at 120Hz for instant visual response.
  - `UiCommand::SetVolume(vol)` is throttled to at most once every `16 ms` (only when `vol != last_sent_volume`) during dragging, plus a guaranteed final `UiCommand::SetVolume(vol)` on `ButtonReleased(Left)`. This guarantees we never flood `UI_COMMAND_CHANNEL_CAPACITY` (`256`) or Spotify Connect rate limits (`HTTP 429`).
- **Mouse-Wheel Step Support**:
  - Hovering anywhere over the Mute button OR the Volume slider hit region captures `mouse::Event::WheelScrolled { delta }`:
    - Vertical scroll up / down (`ScrollDelta::Lines { y, .. }` or `Pixels { y, .. }`): steps `volume_percent` by **`±5%`** per notch (`±1%` when `Shift` modifier is held), clamped to `0..=100`.
    - If currently `muted == true` and the user scrolls **up** (`+delta`), automatically dispatches `UiCommand::ToggleMute` (unmute) alongside `UiCommand::SetVolume(new_vol)`.
    - Displays a compact L5 percentage pill (`"75%"`, `Typography::MONO_HUD`, `Palette::BG_OVERLAY`, `Radius::XS`, `Elevation::OVERLAY_SHADOW`) centered above the slider thumb for `800 ms` after any wheel step or while dragging.
- **Fixed-Volume Remote Device Handling (`DeviceInfo::supports_volume == false`)**:
  - Slider renders in muted/disabled state (`Palette::TEXT_MUTED` rail, thumb hidden, pointer drag & wheel steps ignored), mute button is disabled, and hovering displays an L5 tooltip: `"Volume is controlled directly on this Connect device"`.

---

## 5. State, Messages & 120fps Performance Contract

### 5.1 Player Bar Component State (`PlayerBarState`)

```rust
pub struct PlayerBarState {
    pub playback: PlaybackState,
    pub seek: SeekClockState,
    pub is_current_track_saved: bool,
    pub artwork_url: Option<String>,
    pub artwork_handle: Option<iced::widget::image::Handle>,
    pub artwork_fade_start: Option<std::time::Instant>,
    pub artwork_preview_hovered: bool,
    pub artwork_preview_open: bool,
    pub heart_anim_start: Option<std::time::Instant>,
    pub heart_anim_saving: bool,
    pub play_press_anim_start: Option<std::time::Instant>,
    pub connect_popover_open: bool,
    pub devices: Vec<DeviceInfo>,
    pub devices_loading: bool,
    pub backend_fallback_reason: Option<String>,
    pub is_dragging_volume: bool,
    pub local_volume_percent: u8,
    pub last_volume_dispatch: std::time::Instant,
    pub volume_hud_until: Option<std::time::Instant>,
    pub volume_label: String, // Pre-formatted "80%" updated only on volume change
}
```

### 5.2 Performance & Channel Compliance Checklist

- [x] **Exact Token Alignment (`01-tokens-and-theme.md`)**:
  - Surfaces & borders: `Palette::BG_SURFACE`, `BG_ELEVATED`, `BG_ELEVATED_HOVER`, `BG_OVERLAY`, `SCRIM_MODAL`, `BORDER_SUBTLE`, `BORDER_DEFAULT`, `BORDER_STRONG`, `BORDER_FOCUS`.
  - Text & accents: `Palette::TEXT_PRIMARY`, `TEXT_SECONDARY`, `TEXT_MUTED`, `TEXT_ON_ACCENT`, `ACCENT_PRIMARY`, `ACCENT_HOVER`, `ACCENT_PRESSED`, `ACCENT_RING`, `CONNECT_ACTIVE`, `CONNECT_ACTIVE_SUBTLE`, `SEEKBAR_TRACK`, `SEMANTIC_WARNING`, `SEMANTIC_WARNING_SUBTLE`.
  - Typography: `Typography::BODY_PRIMARY`, `BODY_SECONDARY`, `CAPTION`, `MICRO`, `TITLE_CARD`, `MONO_TIMESTAMP`, `MONO_HUD`.
  - Layout & spacing: `Layout::PLAYER_BAR_HEIGHT` (`90.0`), `Layout::RIGHT_DRAWER_WIDTH` (`320.0`), `Spacing::{XXS, XS, SM, MD, BASE}`, `Radius::{XS, SM, MD, LG, PILL}`.
  - Elevation: `Elevation::NONE` on the bar and all inline buttons; `Elevation::OVERLAY_SHADOW` strictly on L5 floating overlays (artwork preview, scrub tooltip, volume tooltip, Connect popover).
  - Icons: Strictly canonical `IconId::*` and `IconSize::*` (`XS`, `SM`, `MD`, `LG`, `XL`).
  - Motion: All transitions `<= Motion::DURATION_MAX` (`180 ms`) using `Motion::ease_out_cubic` / `ease_out_expo`, snapping immediately when `reduced_motion` is active.
- [x] **Zero-Jitter 120fps Seekbar**:
  - Monotonic `Instant` anchoring + `< 250 ms` jitter deadband + `400 ms` post-seek anti-snapback guard.
  - Pre-formatted `MONO_TIMESTAMP` strings updated only when integer seconds change (never per `8.33 ms` frame).
  - `window::frames()` subscribed strictly on demand (`is_playing || is_scrubbing || has_active_animations()`), dropping to `0%` CPU/GPU when idle.
- [x] **Non-Blocking Channels**:
  - Every control (`TogglePlayPause`, `SeekMs`, `SetVolume`, `ToggleMute`, `SetShuffle`, `SetRepeat`, `SetTrackSaved`, `RefreshDevices`, `TransferPlayback`) dispatches via `try_send_command` with volume drag throttled (`<= 16 ms`) to protect the `256`-capacity `UiCommand` channel.
