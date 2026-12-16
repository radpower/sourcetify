# Sourcetify Design Tokens, Visual Identity & 120fps Motion System

> **Target crate / module**: `crates/sourcetify-ui/src/tokens.rs` (Phase 2/3 implementation)
> **UI stack**: `iced 0.14` (`wgpu` backend, `canvas`, `svg`, `image`, `advanced`)
> **Performance contract**: 120 FPS (`8.33 ms` total frame budget; `update() <= 0.50 ms`, `view() <= 2.50 ms`, `wgpu <= 3.50 ms`; see [PERFORMANCE_BUDGET.md](../PERFORMANCE_BUDGET.md))

---

## 1. Visual Identity & Brand Differentiation

Sourcetify's visual language is **"Obsidian & Mint Precision"**:
- **Ergonomic Familiarity**: Spatial layout, persistent bottom player bar, collapsible sidebar, and dark-mode contrast ergonomics feel immediately intuitive to desktop music-streaming users.
- **Original & Non-Infringing Identity**: Instead of Spotify's warm charcoal (`#121212`) and Kelly green (`#1DB954`), Sourcetify uses cool obsidian-slate surface layering (`#090B0E` -> `#0E1116` -> `#141820`), razor-sharp `1px` translucent hairlines (`rgba(255,255,255,0.06..0.16)`), tabular monospace telemetry, and a vibrant electric emerald-mint accent (`#10D98B`).
- **Native Desktop Craft**: Designed for Windows 11 (`x86_64-pc-windows-msvc`), crisp at 100%–200% DPI scaling, zero Chromium/CEF softness, and zero full-surface blur overhead.

---

## 2. Color System & Surface Elevation Hierarchy

Depth in Sourcetify is communicated through **controlled surface luminance stepping + 1px structural hairlines**, not heavy drop shadows.

### 2.1 Surface Hierarchy (`Palette`)

| Elevation Level | Rust Constant (`Palette::*`) | Hex / RGBA | Usage |
| :--- | :--- | :--- | :--- |
| **L0 — Canvas** | `BG_CANVAS` | `#090B0E` | Window backdrop, custom titlebar base, main scroll viewport base |
| **L1 — Shell Surface** | `BG_SURFACE` | `#0E1116` | Left sidebar, right drawer, persistent 90px player bar, opaque sticky headers |
| **L2 — Elevated Card** | `BG_ELEVATED` | `#141820` | Home shelf cards, artist cards, settings panels, text input fields, search bar |
| **L3 — Hover / Popover** | `BG_ELEVATED_HOVER` | `#1B202B` | Card hover, virtualized track row hover, secondary button hover, inactive pill hover |
| **L4 — Active / Pressed** | `BG_ELEVATED_ACTIVE` | `#232A38` | Pressed controls, active playing track row fill, selected tab/filter chip |
| **L5 — Floating Overlay** | `BG_OVERLAY` | `#161B24` | Modals, Command Palette (`Ctrl+K`), right-click context menus, Connect device popover, tooltips |
| **Sticky Glass Header** | `BG_STICKY_HEADER` | `rgba(14, 17, 22, 0.94)` | Scrolled sticky view header (high-alpha tint; **no** backdrop blur shader) |
| **Modal Scrim** | `SCRIM_MODAL` | `rgba(5, 7, 10, 0.74)` | Dimming backdrop behind modals & Command Palette |
| **Header Gradient End** | `SCRIM_GRADIENT_END` | `#090B0E` (`BG_CANVAS`) | Bottom stop of cached dominant-color hero gradients |

### 2.2 Text Hierarchy (`Palette`)

Contrast ratios are tuned against `BG_CANVAS` (`#090B0E`) and `BG_ELEVATED` (`#141820`) to comfortably exceed WCAG AA (`>= 4.5:1` for body text):

| Role | Rust Constant (`Palette::*`) | Hex / RGBA | Usage |
| :--- | :--- | :--- | :--- |
| **Primary Text** | `TEXT_PRIMARY` | `#F3F6FA` | Track titles, active nav items, modal headings, hero titles |
| **Secondary Text** | `TEXT_SECONDARY` | `#A0AAB8` | Artist names, album columns, secondary metadata, inactive nav items |
| **Muted Text** | `TEXT_MUTED` | `#667080` | Table column headers, placeholders, disabled text, `00:00` idle timestamps |
| **Inverse / On-Accent** | `TEXT_ON_ACCENT` | `#06130D` | Text & icons rendered on solid `ACCENT_PRIMARY` buttons (high contrast dark ink) |

### 2.3 Hairline Borders & Dividers (`Palette`)

| Role | Rust Constant (`Palette::*`) | RGBA | Usage |
| :--- | :--- | :--- | :--- |
| **Subtle Hairline** | `BORDER_SUBTLE` | `rgba(255, 255, 255, 0.06)` | Shell region dividers (sidebar/player/drawer), subtle card outlines |
| **Default Hairline** | `BORDER_DEFAULT` | `rgba(255, 255, 255, 0.10)` | Text inputs, inactive filter pills, button outlines, table header divider |
| **Strong Hairline** | `BORDER_STRONG` | `rgba(255, 255, 255, 0.16)` | Level 5 floating overlays (modals, context menus, Command Palette) |
| **Focus Ring** | `BORDER_FOCUS` | `rgba(16, 217, 139, 0.85)` | Keyboard focus ring (`2.0px` stroke) for Tab/arrow navigation accessibility |

### 2.4 Accent & Semantic Colors (`Palette`)

| Role | Rust Constant (`Palette::*`) | Hex / RGBA | Usage |
| :--- | :--- | :--- | :--- |
| **Primary Accent** | `ACCENT_PRIMARY` | `#10D98B` | Primary Play CTA, active seekbar fill, active Heart/Like icon, active nav indicator |
| **Accent Hover** | `ACCENT_HOVER` | `#2EE8A0` | Hover state for primary buttons & scrubbed seekbar thumb |
| **Accent Pressed** | `ACCENT_PRESSED` | `#0BB875` | Active/pressed state for primary buttons |
| **Accent Subtle Wash** | `ACCENT_SUBTLE` | `rgba(16, 217, 139, 0.14)` | Selected pill/chip fill, active playback row subtle tint, selected Command Palette item |
| **Accent Ring / Glow** | `ACCENT_RING` | `rgba(16, 217, 139, 0.28)` | Active Connect badge halo, subtle active button highlight |
| **Success** | `SEMANTIC_SUCCESS` | `#10D98B` | OAuth login verified, audio healthy, playlist saved |
| **Warning / DRM Fallback** | `SEMANTIC_WARNING` | `#F5B731` | HTTP 429 rate-limit backoff notice, `AudioKeyDrmBlocked` fallback toast/badge |
| **Warning Wash** | `SEMANTIC_WARNING_SUBTLE` | `rgba(245, 183, 49, 0.14)` | Warning banner / toast background wash |
| **Error / Danger** | `SEMANTIC_ERROR` | `#F05252` | Auth error, invalid Client ID, failed network action, window Close hover |
| **Error Wash** | `SEMANTIC_ERROR_SUBTLE` | `rgba(240, 82, 82, 0.14)` | Error banner / toast background wash |
| **Info** | `SEMANTIC_INFO` | `#4EA8FF` | Sync progress, informational callouts, keyboard shortcut hint badges |
| **Info Wash** | `SEMANTIC_INFO_SUBTLE` | `rgba(78, 168, 255, 0.14)` | Info banner / toast background wash |
| **Connect Active** | `CONNECT_ACTIVE` | `#18E299` | Active Spotify Connect device indicator dot, bar accent, and device pill text |
| **Connect Wash** | `CONNECT_ACTIVE_SUBTLE` | `rgba(24, 226, 153, 0.16)` | Player bar Connect status pill background when streaming via Connect |
| **Seekbar Track** | `SEEKBAR_TRACK` | `rgba(255, 255, 255, 0.14)` | Unplayed rail of seekbar and volume slider |
| **Window Close Hover** | `WINDOW_CLOSE_HOVER` | `#E81123` | Windows 11 native convention hover fill for the titlebar close button |

### 2.5 Dominant-Color Header Tint Formula (Off-UI-Thread Extracted RGB)

`sourcetify-cache` extracts `[u8; 3]` dominant RGB off the UI thread. To prevent blindingly bright or muddy neon headers from hurting text contrast:
1. Convert `[u8; 3]` to linear luminance / HSL and clamp saturation to `<= 0.65` and luminance to `0.18..=0.45` (`clamp_dominant_tint([u8; 3]) -> Color`).
2. Render a cached vertical `gradient::Linear` inside `canvas::Cache` from `Color { a: 0.42, ..clamped }` at top (`y = 0.0`) -> `Color { a: 0.14, ..clamped }` at `0.55` -> `Palette::BG_CANVAS` (`#090B0E`) at `1.0`.
3. Never compute pixel histograms or gradients in `view()`; only `canvas::Cache::clear()` when the active album/playlist ID changes.

---

## 3. Typography System (`Fonts`, `Typography`)

### 3.1 Font Families (Windows 11 + Cross-Platform Fallback)

| Role | Rust Constant (`Fonts::*`) | Primary Font | Windows / System Fallbacks | Purpose |
| :--- | :--- | :--- | :--- | :--- |
| **UI Sans** | `Fonts::UI_SANS` | `"Inter"` | `"Segoe UI Variable Text"`, `"Segoe UI"`, `Font::DEFAULT` | All body copy, track rows, sidebar, buttons, modals |
| **Display Sans** | `Fonts::DISPLAY_SANS` | `"Inter"` | `"Segoe UI Variable Display"`, `"Segoe UI"`, `Font::DEFAULT` | Hero titles (`>= 24px`) |
| **Tabular Mono** | `Fonts::MONO_TABULAR` | `"JetBrains Mono"` | `"Cascadia Mono"`, `"Consolas"`, `Font::MONOSPACE` | Seekbar timestamps, track durations, audio bitrate/sample badges, FPS/RAM HUD, Client ID input |

> **Why Monospace for Timestamps at 120fps**: `iced 0.14` updates the seekbar elapsed timer every second (and smoothly interpolates scrubbing tooltips every `8.33 ms`). Using `Fonts::MONO_TABULAR` guarantees uniform glyph advance widths across `0–9`, preventing horizontal layout jitter in the player bar and track table duration column.

### 3.2 Type Scale (`Typography::*`)

Every `TypeStyle` token defines `(size_px: f32, line_height_px: f32, weight: FontWeightToken)`:

| Token (`Typography::*`) | Size (`px`) | Line Height (`px`) | Weight | Font Family | Usage |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `DISPLAY_HERO` | `36.0` | `42.0` | `Bold` (700) | `DISPLAY_SANS` | Playlist, Album, & Artist hero titles |
| `TITLE_PAGE` | `24.0` | `30.0` | `Bold` (700) | `DISPLAY_SANS` | Home greeting, Search title, Onboarding wizard step header |
| `TITLE_SECTION` | `18.0` | `24.0` | `SemiBold` (600) | `UI_SANS` | Shelf headings, Modal headers, Right drawer active tab header |
| `TITLE_CARD` | `15.0` | `20.0` | `SemiBold` (600) | `UI_SANS` | Card titles, Sticky header title, Command Palette input |
| `BODY_PRIMARY` | `14.0` | `20.0` | `Medium` (500) | `UI_SANS` | Track row title, primary nav items, player bar track title, button labels |
| `BODY_SECONDARY` | `13.0` | `18.0` | `Normal` (400) | `UI_SANS` | Artist/album secondary text, sidebar playlist items, modal descriptions |
| `CAPTION` | `12.0` | `16.0` | `Medium` (500) | `UI_SANS` | Filter pills, player artist links, toast messages, subtitle metadata |
| `MICRO` | `11.0` | `14.0` | `SemiBold` (600) | `UI_SANS` | Table column headers (uppercase), audio badge text, keycap hints (`Ctrl+K`) |
| `MONO_TIMESTAMP` | `11.5` | `14.0` | `Medium` (500) | `MONO_TABULAR` | Player seekbar `02:14` / `03:58`, track table durations, scrub tooltip |
| `MONO_HUD` | `11.0` | `14.0` | `Medium` (500) | `MONO_TABULAR` | `120.0 FPS · 4.2 ms · 58 MB` debug HUD, bitrate (`320k · 44.1kHz`), Client ID |

---

## 4. 8px Spacing Grid, Layout Metrics, Radii & Elevation Rules

### 4.1 Spacing Scale (`Spacing::*`)

All padding, gaps, and margins snap to a **4px sub-grid / 8px base rhythm**:

| Token (`Spacing::*`) | Value (`f32` px) | Common Usage |
| :--- | :--- | :--- |
| `XXS` | `2.0` | Tight icon-text inline gaps, badge micro-padding |
| `XS` | `4.0` | Compact vertical spacing (track title <-> artist subtitle), grid micro-gap |
| `SM` | `8.0` | Button icon-to-label gap, compact list gaps, pill vertical padding |
| `MD` | `12.0` | Sidebar row padding, card internal spacing, player control cluster gap |
| `BASE` | `16.0` | Standard section padding, modal horizontal padding, card grid gap |
| `LG` | `24.0` | Viewport horizontal margin, shelf vertical separation, modal header/footer padding |
| `XL` | `32.0` | Hero header padding, onboarding wizard outer spacing |
| `XXL` | `48.0` | Major empty-state / onboarding vertical breathing room |

### 4.2 Shared Shell & Virtualization Metrics (`Layout::*`)

All design specs MUST reference these exact fixed constants so virtualized list indexing and shell proportions match globally:

| Token (`Layout::*`) | Value (`f32` px) | Purpose |
| :--- | :--- | :--- |
| `TITLEBAR_HEIGHT` | `40.0` | Custom Windows 11 titlebar height |
| `PLAYER_BAR_HEIGHT` | `90.0` | Persistent bottom playback bar height |
| `SIDEBAR_WIDTH_EXPANDED` | `260.0` | Default expanded left navigation & library sidebar |
| `SIDEBAR_WIDTH_COLLAPSED` | `72.0` | Icon-only / compact artwork rail collapsed sidebar |
| `RIGHT_DRAWER_WIDTH` | `320.0` | Collapsible Queue / Now Playing / Lyrics right drawer |
| `STICKY_HEADER_HEIGHT` | `64.0` | Pinned sticky header when Playlist/Album/Artist view scrolls |
| `TRACK_ROW_HEIGHT` | `52.0` | **Fixed** height for O(1) virtualized track table math (`10,000+` rows) |
| `SIDEBAR_PLAYLIST_ROW_HEIGHT` | `44.0` | **Fixed** height for O(1) virtualized sidebar playlist list |
| `VIRTUAL_OVERSCAN_ROWS` | `6` (`usize`) | Extra rows rendered above/below viewport to prevent blank flashes at 120Hz |
| `SCROLLBAR_WIDTH` | `8.0` | Minimalist rounded scrollbar width (`Radius::PILL`) |
| `MODAL_WIDTH_SM` | `440.0` | Confirmation dialogs / quick prompts |
| `MODAL_WIDTH_MD` | `560.0` | BYOA Setup Wizard & Settings modal width |
| `COMMAND_PALETTE_WIDTH` | `600.0` | `Ctrl+K` Command Palette overlay width |

### 4.3 Corner Radii (`Radius::*`)

| Token (`Radius::*`) | Value (`f32` px) | Usage |
| :--- | :--- | :--- |
| `NONE` | `0.0` | Full-bleed edge dividers, Windows 11 window edges |
| `XS` | `4.0` | Small album thumbnails (sidebar/queue), keycap hints, micro badges |
| `SM` | `6.0` | Buttons, inputs, track table row highlight, context menu items |
| `MD` | `8.0` | Player bar album art (56px), shelf artwork, toast notifications |
| `LG` | `12.0` | Home cards, settings panels, popovers, right drawer cards |
| `XL` | `16.0` | Floating modals, BYOA wizard container, Command Palette |
| `PILL` | `9999.0` | Circular Play/Pause CTA, filter chips, avatars, seekbar rails, Connect pill |

### 4.4 Elevation & Shadow Policy (`Elevation`)

To preserve the `<= 3.50 ms` `wgpu` GPU budget at 120fps:
1. **L0–L4 Surfaces (Main UI & Scrollables)**: **Zero drop shadows (`Shadow::default()`)**. Use background luminance stepping (`BG_CANVAS` -> `BG_SURFACE` -> `BG_ELEVATED` -> `BG_ELEVATED_HOVER`) plus `1px` hairline borders (`BORDER_SUBTLE` / `BORDER_DEFAULT`).
2. **L5 Floating Overlays ONLY** (Modals, Command Palette, Context Menus, Popovers, Toasts): May apply a **single** pre-defined `Elevation::OVERLAY_SHADOW`:
   - `color`: `rgba(0, 0, 0, 0.52)`
   - `offset`: `Vector::new(0.0, 12.0)`
   - `blur_radius`: `24.0`

---

## 5. SVG Icon System (`IconId`, `IconSize`)

Sourcetify uses a unified monochrome vector icon set styled after **Lucide / Phosphor** (`24x24` viewBox, `1.75px` stroke width, `stroke-linecap="round"`, `stroke-linejoin="round"`), embedded at compile time via `include_bytes!` as static SVG assets and rendered with `iced::widget::svg::Handle::from_memory(...)`.

### 5.1 Icon Size Tokens (`IconSize::*`)

| Token (`IconSize::*`) | Value (`f32` px) | Usage |
| :--- | :--- | :--- |
| `XS` | `14.0` | Inline status dots/chevrons, audio quality lock/warning icon, badge icon |
| `SM` | `16.0` | Table header sort arrows, small action icons, window controls, search clear |
| `MD` | `18.0` | Sidebar nav icons, player secondary controls (Shuffle, Repeat, Lyrics, Queue, Volume) |
| `LG` | `20.0` | Player Previous/Next, Heart/Like, Connect device button, titlebar Back/Forward |
| `XL` | `24.0` | Primary Play/Pause glyph inside `40px` circular CTA, onboarding step badges |
| `HERO` | `28.0` | Hero Play button (`56px` circle) glyph, empty-state illustration accent |

### 5.2 Canonical `IconId` Registry

All design specs MUST reference these exact `IconId` variants:

- **Navigation & Shell**: `Home`, `Search`, `Library`, `ChevronLeft`, `ChevronRight`, `ChevronDown`, `SidebarCollapse`, `SidebarExpand`, `Plus`, `Pin`, `MoreHorizontal`, `Command`, `Settings`, `User`
- **Window Controls (Windows 11)**: `WindowMinimize`, `WindowMaximize`, `WindowRestore`, `WindowClose`
- **Playback & Audio**: `Play`, `Pause`, `SkipBack`, `SkipForward`, `Shuffle`, `Repeat`, `RepeatOne`, `HeartOutline`, `HeartFilled`, `VolumeHigh`, `VolumeLow`, `VolumeMute`, `SpeakerConnect`, `Lyrics`, `QueueList`, `Waveform`
- **Status & Actions**: `Check`, `CheckCircle`, `AlertTriangle`, `AlertCircle`, `Info`, `Copy`, `ExternalLink`, `RefreshCw`, `Trash`, `Folder`, `Download`, `Filter`, `X`

> **GPU Tip**: Cache `svg::Handle` instances inside a `OnceLock` / static `IconSet` struct on startup rather than creating `svg::Handle::from_memory` inside `view()` every frame. Tint dynamically via `svg::Style { color: Some(color) }`.

---

## 6. 120fps GPU Rendering & Motion Guidelines (`iced 0.14` + `wgpu`)

### 6.1 Motion Timing & Easing (`Motion::*`)

Every interactive transition MUST complete within **`<= 180 ms`** so the desktop app feels instantaneous, crisp, and tactile—never sluggish.

| Token (`Motion::*`) | Duration | Easing Curve | Usage |
| :--- | :--- | :--- | :--- |
| `DURATION_MICRO` | `80 ms` | `ease_out_cubic` | Hover background fade, button press scale (`1.0 -> 0.96`), focus ring appear |
| `DURATION_FAST` | `120 ms` | `ease_out_cubic` | Heart toggle pop, tooltip appear, filter chip switch, seekbar thumb expand |
| `DURATION_BASE` | `160 ms` | `ease_out_expo` | Sidebar collapse/expand, right drawer slide, sticky header crossfade |
| `DURATION_MAX` | `180 ms` | `ease_out_expo` | Modal & Command Palette scale-in (`0.97 -> 1.0`) + scrim fade, artwork cache fade-in |

#### Pure-Rust Animation Math (`crates/sourcetify-ui/src/tokens.rs` / `motion.rs`)
- `ease_out_cubic(t: f32) -> f32`: `let u = 1.0 - t.clamp(0.0, 1.0); 1.0 - u * u * u`
- `ease_out_expo(t: f32) -> f32`: `if t >= 1.0 { 1.0 } else { 1.0 - 2.0_f32.powf(-10.0 * t.clamp(0.0, 1.0)) }`
- `lerp_f32(a: f32, b: f32, t: f32) -> f32`: `a + (b - a) * t`
- `lerp_color(a: Color, b: Color, t: f32) -> Color`: linear channel interpolation in normalized `0.0..=1.0` space.
- **Reduced Motion**: Respect `AppSettings::reduced_motion` (and Windows `SPI_GETCLIENTAREAANIMATION` when queried at startup). When active, all `AnimatedValue` transitions snap immediately to `t = 1.0`.

### 6.2 `iced 0.14` (`wgpu`) 120Hz Rendering Architecture Rules

1. **On-Demand Frame Subscription (0% Idle GPU, Locked 120Hz Active)**:
   - Do **not** run a permanent 120Hz timer when nothing is moving.
   - Subscribe to `iced::window::frames()` **only** when `is_playing || has_active_animations() || is_scrubbing || fps_hud_enabled`.
   - When paused and all transitions settle (`<= 180 ms`), unsubscribe so `iced` returns to zero-wake event-driven rendering (`0%` CPU/GPU idle).
2. **Swapchain Present Mode**:
   - Configure `iced::window::Settings` with `PresentMode::AutoVsync` (or `Mailbox` when 120Hz VSync override is enabled in Settings) on `wgpu` DX12/Vulkan Windows adapter.
3. **Zero Full-Surface Blurs or Multi-Pass Shaders**:
   - Never apply backdrop blur filters behind the titlebar, sidebar, player bar, or modals. Use `BG_STICKY_HEADER` (`rgba(14, 17, 22, 0.94)`) and `SCRIM_MODAL` (`rgba(5, 7, 10, 0.74)`) instead.
4. **Cached `canvas::Cache` for Gradients & Seekbar**:
   - Hero dominant-color gradients, equalizer bars (when active), and static seekbar rails MUST live in `iced::widget::canvas::Cache`.
   - Only call `cache.clear()` when the underlying data changes (e.g., track change, resize across width threshold, or active playback tick for the moving playhead).
5. **Zero-Allocation Frame Loop Rules**:
   - **Pre-format timestamps**: Store `elapsed_label: String` and `duration_label: String` in UI state; re-format **only** when `(position_ms / 1000)` changes (1× per second), never on every `8.33 ms` frame.
   - **Pre-format FPS HUD**: Update the HUD string (`120.0 FPS · 4.2 ms · 58 MB`) on a `250 ms` cadence, not every frame.
   - **Pre-slice Virtual Lists**: Compute `first_visible..last_visible` using `Layout::TRACK_ROW_HEIGHT` (`52.0`) and `Layout::VIRTUAL_OVERSCAN_ROWS` (`6`) before constructing widgets so `view()` builds ~25 rows instead of 10,000+.
   - **Cached Artwork Handles**: Store `iced::widget::image::Handle` in bounded LRU state; never decode PNG/JPEG/WebP bytes on the UI thread.

---

## 7. Canonical Rust Token Contract (`crates/sourcetify-ui/src/tokens.rs`)

All Phase 1 design documents (`02` through `05`) and Phase 2/3 UI implementations MUST reference these exact Rust module/struct/constant names:

```rust
// crates/sourcetify-ui/src/tokens.rs
use iced::{Border, Color, Font, Padding, Shadow, Theme, Vector, border::Radius as IcedRadius, font, theme};
use std::time::Duration;

const fn rgb8(r: u8, g: u8, b: u8) -> Color {
    Color {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a: 1.0,
    }
}

const fn rgba8(r: u8, g: u8, b: u8, a: f32) -> Color {
    Color {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a,
    }
}

pub struct Palette;

impl Palette {
    // Surface Elevation Hierarchy
    pub const BG_CANVAS: Color = rgb8(9, 11, 14);                 // #090B0E (L0)
    pub const BG_SURFACE: Color = rgb8(14, 17, 22);               // #0E1116 (L1)
    pub const BG_ELEVATED: Color = rgb8(20, 24, 32);              // #141820 (L2)
    pub const BG_ELEVATED_HOVER: Color = rgb8(27, 32, 43);        // #1B202B (L3)
    pub const BG_ELEVATED_ACTIVE: Color = rgb8(35, 42, 56);       // #232A38 (L4)
    pub const BG_OVERLAY: Color = rgb8(22, 27, 36);               // #161B24 (L5)
    pub const BG_STICKY_HEADER: Color = rgba8(14, 17, 22, 0.94);
    pub const SCRIM_MODAL: Color = rgba8(5, 7, 10, 0.74);
    pub const SCRIM_GRADIENT_END: Color = Self::BG_CANVAS;

    // Text Hierarchy
    pub const TEXT_PRIMARY: Color = rgb8(243, 246, 250);          // #F3F6FA
    pub const TEXT_SECONDARY: Color = rgb8(160, 170, 184);        // #A0AAB8
    pub const TEXT_MUTED: Color = rgb8(102, 112, 128);            // #667080
    pub const TEXT_ON_ACCENT: Color = rgb8(6, 19, 13);            // #06130D

    // Hairline Borders
    pub const BORDER_SUBTLE: Color = rgba8(255, 255, 255, 0.06);
    pub const BORDER_DEFAULT: Color = rgba8(255, 255, 255, 0.10);
    pub const BORDER_STRONG: Color = rgba8(255, 255, 255, 0.16);
    pub const BORDER_FOCUS: Color = rgba8(16, 217, 139, 0.85);

    // Primary Accent (Electric Emerald / Mint)
    pub const ACCENT_PRIMARY: Color = rgb8(16, 217, 139);         // #10D98B
    pub const ACCENT_HOVER: Color = rgb8(46, 232, 160);           // #2EE8A0
    pub const ACCENT_PRESSED: Color = rgb8(11, 184, 117);         // #0BB875
    pub const ACCENT_SUBTLE: Color = rgba8(16, 217, 139, 0.14);
    pub const ACCENT_RING: Color = rgba8(16, 217, 139, 0.28);

    // Semantic & Status Colors
    pub const SEMANTIC_SUCCESS: Color = Self::ACCENT_PRIMARY;
    pub const SEMANTIC_WARNING: Color = rgb8(245, 183, 49);       // #F5B731
    pub const SEMANTIC_WARNING_SUBTLE: Color = rgba8(245, 183, 49, 0.14);
    pub const SEMANTIC_ERROR: Color = rgb8(240, 82, 82);          // #F05252
    pub const SEMANTIC_ERROR_SUBTLE: Color = rgba8(240, 82, 82, 0.14);
    pub const SEMANTIC_INFO: Color = rgb8(78, 168, 255);          // #4EA8FF
    pub const SEMANTIC_INFO_SUBTLE: Color = rgba8(78, 168, 255, 0.14);

    // Playback & Platform Specifics
    pub const CONNECT_ACTIVE: Color = rgb8(24, 226, 153);         // #18E299
    pub const CONNECT_ACTIVE_SUBTLE: Color = rgba8(24, 226, 153, 0.16);
    pub const SEEKBAR_TRACK: Color = rgba8(255, 255, 255, 0.14);
    pub const WINDOW_CLOSE_HOVER: Color = rgb8(232, 17, 35);      // #E81123
}

pub struct Fonts;

impl Fonts {
    pub const UI_SANS: Font = Font::with_name("Inter");
    pub const DISPLAY_SANS: Font = Font::with_name("Inter");
    pub const MONO_TABULAR: Font = Font::with_name("JetBrains Mono");

    pub const UI_SANS_SEMIBOLD: Font = Font {
        weight: font::Weight::Semibold,
        ..Self::UI_SANS
    };
    pub const UI_SANS_BOLD: Font = Font {
        weight: font::Weight::Bold,
        ..Self::UI_SANS
    };
    pub const MONO_TABULAR_MEDIUM: Font = Font {
        weight: font::Weight::Medium,
        ..Self::MONO_TABULAR
    };
}

#[derive(Debug, Clone, Copy)]
pub struct TypeStyle {
    pub size: f32,
    pub line_height: f32,
    pub font: Font,
}

pub struct Typography;

impl Typography {
    pub const DISPLAY_HERO: TypeStyle = TypeStyle {
        size: 36.0,
        line_height: 42.0,
        font: Font { weight: font::Weight::Bold, ..Fonts::DISPLAY_SANS },
    };
    pub const TITLE_PAGE: TypeStyle = TypeStyle {
        size: 24.0,
        line_height: 30.0,
        font: Font { weight: font::Weight::Bold, ..Fonts::DISPLAY_SANS },
    };
    pub const TITLE_SECTION: TypeStyle = TypeStyle {
        size: 18.0,
        line_height: 24.0,
        font: Fonts::UI_SANS_SEMIBOLD,
    };
    pub const TITLE_CARD: TypeStyle = TypeStyle {
        size: 15.0,
        line_height: 20.0,
        font: Fonts::UI_SANS_SEMIBOLD,
    };
    pub const BODY_PRIMARY: TypeStyle = TypeStyle {
        size: 14.0,
        line_height: 20.0,
        font: Font { weight: font::Weight::Medium, ..Fonts::UI_SANS },
    };
    pub const BODY_SECONDARY: TypeStyle = TypeStyle {
        size: 13.0,
        line_height: 18.0,
        font: Fonts::UI_SANS,
    };
    pub const CAPTION: TypeStyle = TypeStyle {
        size: 12.0,
        line_height: 16.0,
        font: Font { weight: font::Weight::Medium, ..Fonts::UI_SANS },
    };
    pub const MICRO: TypeStyle = TypeStyle {
        size: 11.0,
        line_height: 14.0,
        font: Fonts::UI_SANS_SEMIBOLD,
    };
    pub const MONO_TIMESTAMP: TypeStyle = TypeStyle {
        size: 11.5,
        line_height: 14.0,
        font: Fonts::MONO_TABULAR_MEDIUM,
    };
    pub const MONO_HUD: TypeStyle = TypeStyle {
        size: 11.0,
        line_height: 14.0,
        font: Fonts::MONO_TABULAR_MEDIUM,
    };
}

pub struct Spacing;

impl Spacing {
    pub const XXS: f32 = 2.0;
    pub const XS: f32 = 4.0;
    pub const SM: f32 = 8.0;
    pub const MD: f32 = 12.0;
    pub const BASE: f32 = 16.0;
    pub const LG: f32 = 24.0;
    pub const XL: f32 = 32.0;
    pub const XXL: f32 = 48.0;

    pub const CARD_PADDING: Padding = Padding::new(Self::MD);
    pub const MODAL_PADDING: Padding = Padding::new(Self::LG);
}

pub struct Layout;

impl Layout {
    pub const TITLEBAR_HEIGHT: f32 = 40.0;
    pub const PLAYER_BAR_HEIGHT: f32 = 90.0;
    pub const SIDEBAR_WIDTH_EXPANDED: f32 = 260.0;
    pub const SIDEBAR_WIDTH_COLLAPSED: f32 = 72.0;
    pub const RIGHT_DRAWER_WIDTH: f32 = 320.0;
    pub const STICKY_HEADER_HEIGHT: f32 = 64.0;
    pub const TRACK_ROW_HEIGHT: f32 = 52.0;
    pub const SIDEBAR_PLAYLIST_ROW_HEIGHT: f32 = 44.0;
    pub const VIRTUAL_OVERSCAN_ROWS: usize = 6;
    pub const SCROLLBAR_WIDTH: f32 = 8.0;
    pub const MODAL_WIDTH_SM: f32 = 440.0;
    pub const MODAL_WIDTH_MD: f32 = 560.0;
    pub const COMMAND_PALETTE_WIDTH: f32 = 600.0;
}

pub struct Radius;

impl Radius {
    pub const NONE: f32 = 0.0;
    pub const XS: f32 = 4.0;
    pub const SM: f32 = 6.0;
    pub const MD: f32 = 8.0;
    pub const LG: f32 = 12.0;
    pub const XL: f32 = 16.0;
    pub const PILL: f32 = 9999.0;

    pub const fn border(color: Color, width: f32, radius: f32) -> Border {
        Border {
            color,
            width,
            radius: IcedRadius {
                top_left: radius,
                top_right: radius,
                bottom_right: radius,
                bottom_left: radius,
            },
        }
    }
}

pub struct Elevation;

impl Elevation {
    pub const NONE: Shadow = Shadow {
        color: Color::TRANSPARENT,
        offset: Vector::ZERO,
        blur_radius: 0.0,
    };

    /// Permitted ONLY on Level 5 floating overlays (modals, menus, popovers, command palette).
    pub const OVERLAY_SHADOW: Shadow = Shadow {
        color: rgba8(0, 0, 0, 0.52),
        offset: Vector::new(0.0, 12.0),
        blur_radius: 24.0,
    };
}

pub struct IconSize;

impl IconSize {
    pub const XS: f32 = 14.0;
    pub const SM: f32 = 16.0;
    pub const MD: f32 = 18.0;
    pub const LG: f32 = 20.0;
    pub const XL: f32 = 24.0;
    pub const HERO: f32 = 28.0;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IconId {
    // Navigation & Shell
    Home,
    Search,
    Library,
    ChevronLeft,
    ChevronRight,
    ChevronDown,
    SidebarCollapse,
    SidebarExpand,
    Plus,
    Pin,
    MoreHorizontal,
    Command,
    Settings,
    User,
    // Window Controls
    WindowMinimize,
    WindowMaximize,
    WindowRestore,
    WindowClose,
    // Playback & Audio
    Play,
    Pause,
    SkipBack,
    SkipForward,
    Shuffle,
    Repeat,
    RepeatOne,
    HeartOutline,
    HeartFilled,
    VolumeHigh,
    VolumeLow,
    VolumeMute,
    SpeakerConnect,
    Lyrics,
    QueueList,
    Waveform,
    // Status & Actions
    Check,
    CheckCircle,
    AlertTriangle,
    AlertCircle,
    Info,
    Copy,
    ExternalLink,
    RefreshCw,
    Trash,
    Folder,
    Download,
    Filter,
    X,
}

pub struct Motion;

impl Motion {
    pub const TARGET_FPS: u16 = 120;
    pub const FRAME_BUDGET_MS: f32 = 8.333;

    pub const DURATION_MICRO: Duration = Duration::from_millis(80);
    pub const DURATION_FAST: Duration = Duration::from_millis(120);
    pub const DURATION_BASE: Duration = Duration::from_millis(160);
    pub const DURATION_MAX: Duration = Duration::from_millis(180);

    #[inline]
    pub fn ease_out_cubic(t: f32) -> f32 {
        let u = 1.0 - t.clamp(0.0, 1.0);
        1.0 - u * u * u
    }

    #[inline]
    pub fn ease_out_expo(t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        if t >= 1.0 { 1.0 } else { 1.0 - 2.0_f32.powf(-10.0 * t) }
    }

    #[inline]
    pub fn lerp_f32(a: f32, b: f32, t: f32) -> f32 {
        a + (b - a) * t.clamp(0.0, 1.0)
    }
}

pub fn sourcetify_theme() -> Theme {
    Theme::custom(
        "Sourcetify Obsidian",
        theme::Palette {
            background: Palette::BG_CANVAS,
            text: Palette::TEXT_PRIMARY,
            primary: Palette::ACCENT_PRIMARY,
            success: Palette::SEMANTIC_SUCCESS,
            warning: Palette::SEMANTIC_WARNING,
            danger: Palette::SEMANTIC_ERROR,
        },
    )
}
```

---

## 8. Design System Checklist for Downstream Specs (`02`–`05`)

Every sibling design spec (`02-shell-and-navigation.md`, `03-player-bar-and-controls.md`, `04-views-and-virtual-lists.md`, `05-onboarding-auth-and-overlays.md`) should verify:
- [ ] All colors use `Palette::*` tokens (zero raw hex literals).
- [ ] All spacings, dimensions, and row heights use `Spacing::*` and `Layout::*` (`TRACK_ROW_HEIGHT = 52.0`, `PLAYER_BAR_HEIGHT = 90.0`, `TITLEBAR_HEIGHT = 40.0`).
- [ ] All icons reference `IconId::*` and `IconSize::*`.
- [ ] All numeric readouts (timestamps, durations, bitrates, FPS/RAM HUD) specify `Typography::MONO_TIMESTAMP` or `Typography::MONO_HUD` with change-gated string formatting.
- [ ] Zero backdrop blur shaders; zero `Shadow` inside scrollable lists (`Elevation::NONE`); `Elevation::OVERLAY_SHADOW` restricted strictly to Level 5 overlays.
- [ ] All transitions are `<= Motion::DURATION_MAX` (`180 ms`) and use `window::frames()` only while active.
