# Sourcetify Desktop Shell & Navigation Specification

> **Target crate / modules**: `crates/sourcetify-ui/src/shell.rs`, `crates/sourcetify-ui/src/titlebar.rs`, `crates/sourcetify-ui/src/sidebar.rs`, `crates/sourcetify-ui/src/drawer.rs`, `crates/sourcetify-ui/src/navigation.rs` (Phase 2/3 implementation)  
> **UI stack**: `iced 0.14` (`wgpu` backend, `canvas`, `svg`, `image`, `advanced`) on Windows 11 (`x86_64-pc-windows-msvc`)  
> **Design token contract**: [01-tokens-and-theme.md](./01-tokens-and-theme.md)  
> **Performance contract**: `<= 8.33 ms` total frame budget (`120 FPS`), `update() <= 0.50 ms`, `view() <= 2.50 ms`, `wgpu <= 3.50 ms` ([PERFORMANCE_BUDGET.md](../PERFORMANCE_BUDGET.md))

---

## 1. Shell Spatial Architecture & Window Setup

Sourcetify uses a 4-region borderless desktop shell engineered so **sidebar collapses, drawer toggles, sticky header transitions, and 120fps scrolling never trigger sibling-pane layout thrashing or UI-thread I/O**.

```text
+-----------------------------------------------------------------------------------------------+
|  Custom Titlebar (Layout::TITLEBAR_HEIGHT = 40.0)                                             |
|  [Logo] [<] [>]   |=========== Quick Search / Command (Ctrl+K) ===========|   [User] [-][□][×] |
+-----------------+-------------------------------------------------------+---------------------+
| Left Sidebar    | Main Viewport (Length::Fill)                          | Right Drawer        |
| (260.0 / 72.0)  |  +-------------------------------------------------+  | (0.0 or 320.0)      |
|                 |  | Sticky Header Overlay (64.0, stack Layer 1)     |  |                     |
| [Home]          |  +-------------------------------------------------+  | [Queue|Now|Lyrics]  |
| [Search]        |  | Scrollable Route Content (stack Layer 0)        |  |                     |
|                 |  | (Home / Search / Playlist / Album / Artist)     |  | Track / Lyric /     |
| Library [+] [<] |  |                                                 |  | Artwork Inspector   |
| [All][Playlists]|  |                                                 |  |                     |
| Virtualized     |  |                                                 |  |                     |
| Playlist List   |  |                                                 |  |                     |
| (44.0/row)      |  |                                                 |  |                     |
+-----------------+-------------------------------------------------------+---------------------+
|  Persistent Bottom Player Bar (Layout::PLAYER_BAR_HEIGHT = 90.0) — see 03-player-bar...md     |
+-----------------------------------------------------------------------------------------------+
```

### 1.1 Root `iced 0.14` Window Configuration

In `crates/sourcetify-app/src/main.rs`, the desktop window launches borderless (`decorations: false`) with hardware-aligned sizing and `wgpu` presentation:

```rust
iced::window::Settings {
    size: Size::new(1280.0, 800.0),
    min_size: Some(Size::new(960.0, 640.0)),
    decorations: false,
    transparent: false, // Opaque L0 surface (Palette::BG_CANVAS); avoids compositor alpha penalty
    resizable: true,
    ..Default::default()
}
```

- **Opaque Window Surface**: `transparent: false` ensures Windows 11 DWM can use DirectFlip / hardware swapchain presentation at 120Hz without extra desktop-composition alpha blending.
- **Root Shell Composition**:
  1. Outer `column![]` of `Length::Fill` × `Length::Fill` on `Palette::BG_CANVAS`.
  2. Top: `Titlebar` fixed at `Length::Fixed(Layout::TITLEBAR_HEIGHT)` (`40.0`).
  3. Top hairline divider: `1.0px` horizontal `rule` / `container` filled with `Palette::BORDER_SUBTLE`.
  4. Middle: `row![]` (`Length::Fill` height) containing `Sidebar` -> `1.0px` `Palette::BORDER_SUBTLE` vertical divider -> `MainViewport` (`Length::Fill` width) -> optional (`1.0px` `Palette::BORDER_SUBTLE` + docked `RightDrawer`).
  5. Bottom hairline divider: `1.0px` horizontal fill `Palette::BORDER_SUBTLE`.
  6. Bottom: `PlayerBar` fixed at `Length::Fixed(Layout::PLAYER_BAR_HEIGHT)` (`90.0`).
  7. Root `stack![]` wraps the entire shell so Level 5 overlays (Compact-mode Right Drawer overlay, Command Palette `Ctrl+K`, Modals, Context Menus, Toasts) render cleanly above all shell panes without altering shell grid geometry.

### 1.2 On-Demand 120fps Animation Loop

Per [01-tokens-and-theme.md](./01-tokens-and-theme.md), `SourcetifyShell::subscription()` subscribes to `iced::window::frames()` **only** when a shell transition or playback/HUD timer is active:

```rust
pub fn has_active_shell_animations(&self) -> bool {
    self.sidebar_anim.is_running()
        || self.drawer_anim.is_running()
        || self.sticky_header_anim.is_running()
        || self.history_button_flash.is_running()
}
```

When all `Motion::DURATION_BASE` (`160 ms`) transitions reach `t = 1.0` and playback is paused, `iced` unsubscribes from frame ticks (`0%` idle CPU/GPU).

---

## 2. Custom Sleek Windows 11 Titlebar

The custom titlebar replaces the native Win32 caption bar in a fixed `Layout::TITLEBAR_HEIGHT` (`40.0`) strip using `Palette::BG_CANVAS`.

### 2.1 Spatial Zones & Alignment

```text
|<--- Left (Fixed/Shrink) --->|<------ Drag / Center Trigger (Fill) ------>|<--- Right (Shrink) --->|
[Brand Mark] [ < ] [ > ]       [drag]  [ 🔍 Search or run command... Ctrl+K ]  [drag]  [Profile Pill] [-][□][×]
```

| Zone | Contents | Dimensions & Tokens | Behavior |
| :--- | :--- | :--- | :--- |
| **Brand Anchor** | Compact Sourcetify mint mark (`20×20` SVG) + optional `"Sourcetify"` label (`Typography::CAPTION`, `Palette::TEXT_SECONDARY`) | Left padding `Spacing::MD` (`12.0`); label hidden when `width < 1120.0` | Clicking navigates to `ShellRoute::Home`; double-click disabled on icon |
| **History Controls** | `IconId::ChevronLeft` & `IconId::ChevronRight` (`IconSize::LG` = `20.0`) inside `28×28` hit targets (`Radius::SM` = `6.0`) | Gap `Spacing::XS` (`4.0`); left margin `Spacing::SM` (`8.0`) | Enabled: `Palette::TEXT_PRIMARY`, hover `Palette::BG_ELEVATED_HOVER`; Disabled: `Palette::TEXT_MUTED` at `0.45` alpha, non-interactive |
| **Drag & Snap Strip (Left & Right of Trigger)** | `mouse_area` wrapping flexible `Space` (`Length::FillPortion(1)`) on both sides of the command trigger | Minimum `32.0px` draggable dead-zone guaranteed on both sides | `on_press` dispatches `iced::window::drag(window_id)`; `on_double_click` dispatches `iced::window::toggle_maximize(window_id)` |
| **Command / Search Trigger Pill** | `IconId::Search` (`IconSize::SM` = `16.0`), `"Search songs, artists, or commands..."` (`Typography::BODY_SECONDARY`, `Palette::TEXT_MUTED`), right-aligned `Ctrl+K` keycap (`Typography::MICRO`, `Palette::BG_SURFACE`, `Radius::XS`, `BORDER_SUBTLE`) | Width `clamp(260.0..=420.0)` (`Length::FillPortion(2)` capped at `420.0`), height `28.0`, `Palette::BG_ELEVATED`, `Radius::PILL` (`9999.0`), `1.0px` `Palette::BORDER_DEFAULT` (`Palette::BORDER_STRONG` on hover) | Clicking opens the `Ctrl+K` Command Palette (`05-onboarding-auth-and-overlays.md`). Never an inline editable input in the titlebar so drag/double-click targets stay unambiguous |
| **Profile / Auth Pill** | Authenticated: `22×22` circular avatar (`Radius::PILL`) or monogram badge (`Palette::ACCENT_SUBTLE` + `Palette::ACCENT_PRIMARY`) + truncated display name (`Typography::CAPTION`, max `110.0px`) + `IconId::ChevronDown` (`IconSize::XS`). Unauthenticated: `"Sign In"` pill (`Palette::ACCENT_SUBTLE`, `Palette::ACCENT_PRIMARY`) | Height `28.0`, horizontal padding `Spacing::SM` (`8.0`), `Palette::BG_ELEVATED`, `Radius::PILL`, `1.0px` `Palette::BORDER_SUBTLE` | Opens Level 5 account popover (`Profile`, `Settings`, `Audio Status`, `Sign Out`) or triggers BYOA Login Wizard |
| **Windows 11 Caption Buttons** | Three buttons: Minimize (`IconId::WindowMinimize`), Maximize/Restore (`IconId::WindowMaximize` / `IconId::WindowRestore`), Close (`IconId::WindowClose`) (`IconSize::SM` = `16.0`) | **Exact Windows 11 caption geometry**: `46.0px` wide × `40.0px` (`Layout::TITLEBAR_HEIGHT`) tall each (`138.0px` total), `Radius::NONE` (`0.0`) flush to top-right window edge | Minimize/Maximize hover: `Palette::BG_ELEVATED_HOVER`, `Palette::TEXT_PRIMARY`. Close hover: `Palette::WINDOW_CLOSE_HOVER` fill + `Palette::TEXT_PRIMARY` icon. Transition duration: `Motion::DURATION_MICRO` (`80 ms`) |

### 2.2 Windows 11 Snap & Borderless Window Ergonomics

- **Drag & Maximize**: Clicking and dragging any non-interactive region of the `40.0px` titlebar invokes `iced::window::drag(id)` (which calls Win32 `ReleaseCapture` + `WM_NCLBUTTONDOWN / HTCAPTION` under `winit`), automatically enabling Windows 11 Aero Snap when dragged to screen edges/corners.
- **Double-Click Maximize/Restore**: Double-clicking the drag zone calls `iced::window::toggle_maximize(id)` and flips `is_maximized: bool` (tracked via `window::resize_events` / `window::maximized` query) so `WindowMaximize` swaps cleanly to `WindowRestore`.
- **Win11 Snap Layouts Hint**: In Phase 4 (optional Win32 `WM_NCHITTEST` `HTMAXBUTTON` hook if exposed by `winit`), hovering the Maximize button can surface native Windows 11 Snap Layouts; in Phases 1–3, standard `iced::window` drag + maximize + `Win+Arrow` OS shortcuts work out of the box with zero `unsafe` Win32 code.
- **No Titlebar Backdrop Blur**: Uses solid `Palette::BG_CANVAS` with a `1.0px` `Palette::BORDER_SUBTLE` bottom hairline for razor-sharp separation at 120Hz.

---

## 3. Collapsible Left Sidebar

The left sidebar occupies `Palette::BG_SURFACE` (L1) and smoothly animates between `Layout::SIDEBAR_WIDTH_EXPANDED` (`260.0`) and `Layout::SIDEBAR_WIDTH_COLLAPSED` (`72.0`).

### 3.1 Sidebar Structure (`Expanded` State — `260.0px`)

```text
+-----------------------------------+  <- width = Layout::SIDEBAR_WIDTH_EXPANDED (260.0)
| Primary Navigation                |
|  [🏠] Home                        |  <- 38px row, Radius::SM, active accent indicator bar
|  [🔍] Search                      |
|-----------------------------------|  <- 1px Palette::BORDER_SUBTLE
| [📚] Your Library     [+]   [|<]  |  <- Header row: Library + Create Playlist + Collapse
| [All] [Playlists] [Pinned]        |  <- Horizontal filter chips (Radius::PILL)
| [🔍 Filter playlists...]          |  <- Compact inline local filter (<1ms SQLite/in-mem)
|-----------------------------------|
| Virtualized Playlist List         |  <- Length::Fill scrollable; O(1) slice
|  [Art 32×32] Liked Songs     📌   |  <- Fixed Layout::SIDEBAR_PLAYLIST_ROW_HEIGHT (44.0)
|  [Art 32×32] Late Night Rust 📌   |
|  [Art 32×32] Release Radar        |
|  ... (1,000+ playlists at 120fps) |
+-----------------------------------+
```

#### A. Primary Navigation Items
- **Items**:
  1. `Home` (`IconId::Home`, `ShellRoute::Home`)
  2. `Search` (`IconId::Search`, `ShellRoute::Search { query: String::new() }`)
- **Row Anatomy**: Height `38.0px`, horizontal margin `Spacing::SM` (`8.0`), internal padding `Spacing::MD` (`12.0`), `Radius::SM` (`6.0`).
- **Active State**:
  - Background: `Palette::BG_ELEVATED_ACTIVE` (or subtle `Palette::ACCENT_SUBTLE` when keyboard-focused).
  - Left `3.0px × 18.0px` pill indicator bar in `Palette::ACCENT_PRIMARY` (`Radius::PILL`).
  - Icon & text: `Palette::TEXT_PRIMARY`, `Typography::BODY_PRIMARY` (`14.0px`, Medium).
- **Inactive State**:
  - Icon & text: `Palette::TEXT_SECONDARY`; hover fills `Palette::BG_ELEVATED_HOVER` (`Motion::DURATION_MICRO` = `80 ms`).

#### B. Library Header & Actions
- **Row**: Height `40.0px`, padding `Spacing::SM` (`8.0`) horizontal.
- **Left**: `IconId::Library` (`IconSize::MD` = `18.0`) + `"Your Library"` (`Typography::TITLE_CARD`, `Palette::TEXT_SECONDARY`).
- **Right Actions**:
  - **Create Playlist (`IconId::Plus`)**: `28×28` icon button (`Radius::PILL`, hover `Palette::BG_ELEVATED_HOVER`). Opens inline quick-create input or Create Playlist modal (`05-onboarding-auth-and-overlays.md`).
  - **Collapse Toggle (`IconId::SidebarCollapse`)**: `28×28` icon button (`Radius::PILL`, tooltip `"Collapse sidebar (Ctrl+B)"`).

#### C. Library Filter Pills & Instant Filter Input
- **Filter Pills (`SidebarFilter`)**: `All`, `Playlists`, `Pinned` (plus `Albums` / `Artists` when synced in Phase 3, scrollable horizontally or wrapped into at most 1 row of `28.0px` pills).
  - Active pill: `Palette::ACCENT_SUBTLE` fill, `Palette::ACCENT_PRIMARY` text, `1.0px` `Palette::ACCENT_RING` border, `Radius::PILL`, `Typography::CAPTION`.
  - Inactive pill: `Palette::BG_ELEVATED` fill, `Palette::TEXT_SECONDARY` text, `1.0px` `Palette::BORDER_DEFAULT` border; hover `Palette::BG_ELEVATED_HOVER`.
- **Inline Local Filter Input**: `32.0px` tall `text_input` (`Palette::BG_ELEVATED`, `1.0px` `Palette::BORDER_DEFAULT`, `Radius::SM`, `Typography::BODY_SECONDARY`), placeholder `"Filter playlists..."` with `IconId::Filter` (`IconSize::SM`) and clear `IconId::X` button when non-empty. Filters `Vec<Playlist>` in-memory in `< 0.2 ms` on every keystroke without touching the network.

#### D. Virtualized Playlist List (120fps O(1) Rendering)
Users with large Spotify libraries (500–2,000+ playlists) must scroll the sidebar at locked 120Hz with zero stutter:
- **Pinned Entry at Index 0**: `"Liked Songs"` (synthetic pinned item using `IconId::HeartFilled` on an `ACCENT_SUBTLE` `32×32` `Radius::XS` tile) routes to `ShellRoute::LikedSongs`.
- **Fixed Row Height**: Every row in the playlist list uses **exact** `Layout::SIDEBAR_PLAYLIST_ROW_HEIGHT` (`44.0`).
- **Visible Slice Calculation**:
  ```rust
  let total_rows = filtered_playlists.len();
  let first_visible = (sidebar_scroll_y / Layout::SIDEBAR_PLAYLIST_ROW_HEIGHT).floor() as usize;
  let visible_count = (sidebar_viewport_h / Layout::SIDEBAR_PLAYLIST_ROW_HEIGHT).ceil() as usize;
  let start = first_visible.saturating_sub(Layout::VIRTUAL_OVERSCAN_ROWS);
  let end = (first_visible + visible_count + Layout::VIRTUAL_OVERSCAN_ROWS).min(total_rows);

  let top_spacer_h = start as f32 * Layout::SIDEBAR_PLAYLIST_ROW_HEIGHT;
  let bottom_spacer_h = (total_rows - end) as f32 * Layout::SIDEBAR_PLAYLIST_ROW_HEIGHT;
  ```
- **Row Content (`44.0px` height)**:
  - `32×32` album/playlist thumbnail (`Radius::XS` = `4.0`) from `sourcetify-cache` LRU `image::Handle` (or `Palette::BG_ELEVATED` placeholder with `IconId::Library` when artwork is still loading).
  - Two-line truncated metadata (or single-line title + muted subtitle):
    - Line 1: Playlist name (`Typography::BODY_SECONDARY` / `BODY_PRIMARY` when active, `Palette::TEXT_PRIMARY`, single-line ellipsis).
    - Line 2: `"Playlist · <owner>"` (`Typography::MICRO`, `Palette::TEXT_MUTED`).
  - Right edge: Pin icon (`IconId::Pin`, `IconSize::XS` = `14.0`, `Palette::ACCENT_PRIMARY` when pinned; revealed on hover in `Palette::TEXT_MUTED` to allow one-click pin/unpin without opening a menu).
  - Active Playback Indicator: If the playlist matches `current_context_uri` and playback is active, show `IconId::Waveform` (`IconSize::XS`, `Palette::ACCENT_PRIMARY`).
- **Pinning Rules**:
  - `pinned_playlist_ids: HashSet<String>` persisted via `AppSettings` / `CacheStore`.
  - Pinned playlists sort immediately below `Liked Songs` in alphabetical/user-pinned order.
  - Right-click context menu on any playlist row exposes: `Play`, `Pin to top` / `Unpin`, `Copy Spotify Link`, and `Open in Playlist View`.

### 3.2 Smooth Collapse / Expand (`72.0px` <-> `260.0px`)

- **Collapsed Rail (`Layout::SIDEBAR_WIDTH_COLLAPSED = 72.0`)**:
  - Primary nav (`Home`, `Search`) centers `44×44` icon tiles (`Radius::MD`), active tile highlighted with `Palette::ACCENT_SUBTLE` + left `3.0px` `Palette::ACCENT_PRIMARY` indicator.
  - Library header collapses to centered `IconId::SidebarExpand` (`44×44` button, tooltip `"Expand sidebar (Ctrl+B)"`) above a `1.0px` `Palette::BORDER_SUBTLE` divider.
  - Virtualized playlist list continues using the exact same `Layout::SIDEBAR_PLAYLIST_ROW_HEIGHT` (`44.0`) with `44×44` centered `36×36` artwork tiles (`Radius::SM` = `6.0`) and `1.5px` `Palette::ACCENT_PRIMARY` active outline when selected/playing.
  - Hovering any collapsed item renders a clean Level 5 floating tooltip (`Palette::BG_OVERLAY`, `1.0px` `Palette::BORDER_STRONG`, `Elevation::OVERLAY_SHADOW`, `Radius::SM`, appearing after `Motion::DURATION_FAST` = `120 ms`).
- **Zero Text-Wrap Jitter During `160 ms` Animation**:
  - Interpolating width from `260.0` -> `72.0` over `Motion::DURATION_BASE` (`160 ms`, `Motion::ease_out_expo`) would cause text wrapping glitches if labels reflowed at intermediate widths (`210px`, `140px`, etc.).
  - **Solution**: Wrap the sidebar container with `.clip(true)` and switch the inner row widget layout at a single visual threshold (`current_width >= 180.0`): render expanded row text inside a fixed-width inner `container` (`width = SIDEBAR_WIDTH_EXPANDED - 16.0`) clipped by the outer animating container while `current_width >= 180.0`, and switch to centered icon/artwork tiles below `180.0`. Zero text reflow, zero per-frame font line-breaking!

---

## 4. Main Viewport, Sticky Header & Zero-Reflow Stability

The Main Viewport fills all remaining horizontal space (`Length::Fill`) between the Left Sidebar and the Right Drawer on `Palette::BG_CANVAS`.

### 4.1 Route Model & Navigation History

```rust
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ShellRoute {
    Home,
    Search { query: String },
    LikedSongs,
    Playlist { id: String },
    Album { id: String },
    Artist { id: String },
}

pub struct HistoryEntry {
    pub route: ShellRoute,
    pub scroll_y: f32,
}

pub struct NavigationHistory {
    pub back_stack: Vec<HistoryEntry>,
    pub current: HistoryEntry,
    pub forward_stack: Vec<HistoryEntry>,
}
```

- **Navigating Forward (`navigate_to(route)`)**: Saves current `scroll_y` onto `back_stack`, clears `forward_stack`, sets `current = HistoryEntry { route, scroll_y: 0.0 }`, and dispatches the appropriate non-blocking `UiCommand` (`LoadHome`, `LoadPlaylistTracks`, `LoadAlbum`, `LoadArtist`, `LoadLikedTracks`, or `Search`) via `try_send_command`.
- **Back / Forward (`go_back()`, `go_forward()`)**: Swaps stacks and emits `iced::widget::operation::scroll_to(MAIN_SCROLLABLE_ID, AbsoluteOffset { x: 0.0, y: entry.scroll_y })` so the user returns to their exact scroll position without re-scrolling.
- **Deduplication**: Navigating to the exact same `ShellRoute` as `current.route` scrolls smoothly to top (`scroll_y = 0.0`) rather than pushing a duplicate history entry.

### 4.2 Sticky Header via `iced::widget::stack` (Zero Reflow)

Content views (Home, Playlist, Album, Artist, Liked Songs, Search) use a two-layer `iced::widget::stack`:

```text
MainViewport (stack)
 ├── Layer 0 (Base): scrollable(id: MAIN_SCROLLABLE_ID)
 │     ├── Hero / Page Header (e.g., 240px–280px with off-thread dominant-color gradient)
 │     ├── Action Toolbar (Play CTA, Shuffle, Filter)
 │     └── Virtualized Track Table / Home Card Grid (Elevation::NONE)
 └── Layer 1 (Top-Pinned Overlay): StickyHeader (height = Layout::STICKY_HEADER_HEIGHT = 64.0)
       └── Shown/faded when scroll_y >= sticky_threshold_y
```

#### Sticky Header Visual & Motion Rules
- **Height**: Fixed `Layout::STICKY_HEADER_HEIGHT` (`64.0`).
- **Surface**: `Palette::BG_STICKY_HEADER` (`rgba(14, 17, 22, 0.94)` high-alpha fill, **strictly zero backdrop blur shader**) + `1.0px` bottom hairline `Palette::BORDER_SUBTLE`.
- **Transition**:
  - When `scroll_y` crosses the view's hero action bar threshold (e.g., `y >= 180.0` on Playlist/Album/Artist views, `y >= 56.0` on Search/Home), `sticky_header_visible` flips to `true` and animates opacity `0.0 -> 1.0` over `Motion::DURATION_BASE` (`160 ms`, `Motion::ease_out_cubic`).
  - When `alpha == 0.0`, the Sticky Header widget is omitted (or replaced with an empty non-interactive `Space::new(0.0, 0.0)`) so pointer events pass directly through to Layer 0.
- **Contents (Playlist / Album / Artist / Liked Songs)**:
  - Left: Compact circular Play/Pause CTA (`40×40`, `Radius::PILL`, `Palette::ACCENT_PRIMARY`, `IconId::Play`/`Pause` in `Palette::TEXT_ON_ACCENT`) + `36×36` artwork thumbnail (`Radius::XS`) + view title (`Typography::TITLE_CARD`, `Palette::TEXT_PRIMARY`, single-line ellipsis).
  - Right: Optional inline `"Filter tracks..."` pill button or track count metadata (`Typography::CAPTION`, `Palette::TEXT_SECONDARY`).
- **Playlist/Album Column Header Pinning**: When scrolling past the track table header in `Playlist` / `Album` / `LikedSongs` (`04-views-and-virtual-lists.md`), the column header (`#`, `Title`, `Album`, `Date Added`, `Duration`) docks cleanly immediately below the `64.0px` sticky header inside Layer 1 so column labels remain visible without shifting Layer 0 virtualized row coordinates.

### 4.3 Zero-Reflow Guarantees at 120fps

1. **Overlay Sticky Header Never Pushes Content**: Because Layer 1 sits in a `stack` over Layer 0, revealing the `64.0px` sticky header never changes Layer 0's `y = 0` origin or `scroll_y` offset.
2. **Pre-Allocated Custom Scrollbar**: Layer 0 `scrollable` uses fixed `Layout::SCROLLBAR_WIDTH` (`8.0`) (`scroller_width: 8.0`, `rail_width: 8.0`, `Radius::PILL`) reserved permanently on the right edge (`Palette::BG_ELEVATED` thumb, `Palette::BG_ELEVATED_HOVER` when dragged). Scrollbars never appear/disappear dynamically and never shift table column widths.
3. **Throttled/Idempotent Scroll Handler**: `on_scroll(|viewport| Message::MainScrolled(viewport.absolute_offset().y))` only updates `self.scroll_y`, updates the virtualized slice `[start..end]`, and checks the boolean threshold `scroll_y >= sticky_threshold_y`. It **never** allocates strings, decodes images, or mutates container dimensions.
4. **Clipped Horizontal Overflow**: All text labels in track rows, sidebar rows, and headers specify explicit single-line truncation / `.clip(true)` so long titles never expand container widths or cause horizontal scrollbars during window resizing.

---

## 5. Collapsible Right Drawer (`Queue` / `Now Playing` / `Lyrics`)

The right drawer provides persistent playback context on the right edge of the shell (`Palette::BG_SURFACE`, left `1.0px` `Palette::BORDER_SUBTLE` divider).

### 5.1 Drawer Dimensions & Tab Switcher

- **Width**: `Layout::RIGHT_DRAWER_WIDTH` (`320.0`), animating `0.0 <-> 320.0` over `Motion::DURATION_BASE` (`160 ms`, `Motion::ease_out_expo`) with `.clip(true)` and fixed-width inner content (`320.0px`) so text never wraps during slide-in/out.
- **Top Header (`52.0px` height)**:
  - Segmented control (`Palette::BG_ELEVATED` track, `Radius::MD`, `Spacing::XS` padding) with 3 tabs:
    - `Queue` (`IconId::QueueList`)
    - `Now Playing` (`IconId::Waveform`)
    - `Lyrics` (`IconId::Lyrics`)
  - Active tab pill: `Palette::BG_ELEVATED_ACTIVE` (with `Palette::ACCENT_PRIMARY` text/icon accent), `Radius::SM`, `Motion::DURATION_FAST` (`120 ms`).
  - Far right: Close button (`IconId::X`, `IconSize::SM` = `16.0`, `28×28` hit target, tooltip `"Close panel"`).

### 5.2 Tab Specifications

| Tab | Layout & Contents | Performance & State Notes |
| :--- | :--- | :--- |
| **`Queue`** | 1. **"Now Playing" Card**: Current `Track` (`48×48` artwork `Radius::XS`, title in `Palette::ACCENT_PRIMARY`, artist in `Palette::TEXT_SECONDARY`).<br>2. **"Next Up" Section Header** (`Typography::MICRO` uppercase + `"Clear"` secondary text button when user queue non-empty).<br>3. **Queue List**: Compact `48.0px` fixed-height virtualized rows (`36×36` artwork, title, artist, hover-reveal `Remove` `IconId::X` button, click/double-click to jump). | Driven directly by `CoreEvent::QueueUpdated(Vec<Track>)` & `CoreEvent::TrackChanged`. Renders only visible slice + `Layout::VIRTUAL_OVERSCAN_ROWS` (`6`). |
| **`Now Playing`** | 1. **Large Cover Art**: `272×272` square (`320.0 - 2 * Spacing::LG`), `Radius::MD` (`8.0`), cached `image::Handle` from `sourcetify-cache`.<br>2. **Track Metadata**: Track title (`Typography::TITLE_SECTION`), clickable artist links (`Typography::BODY_SECONDARY`), album link, Like toggle (`IconId::HeartOutline` / `HeartFilled`).<br>3. **Audio Stream Badge**: `Palette::BG_ELEVATED` card (`Radius::LG`, `BORDER_SUBTLE`) displaying backend (`librespot WASAPI` or `Spotify Connect`), quality (`OGG 320k · 44.1kHz`), and active device name in `Typography::MONO_HUD`.<br>4. **Context Card**: Source playlist/album summary + quick `"Go to Artist"` button. | Artwork already decoded off-thread via `CoreEvent::ArtworkReady`; zero `view()` image decoding. |
| **`Lyrics`** | 1. **Header Strip**: Track title + sync status badge (`Synced` / `Unsynced` / `Unavailable` in `Typography::MICRO`).<br>2. **Lyrics Scroll Area**: Centered/left-aligned lyric lines (`Typography::TITLE_CARD` / `TITLE_SECTION`). Active line uses `Palette::TEXT_PRIMARY` + left `Palette::ACCENT_PRIMARY` indicator; upcoming/past lines use `Palette::TEXT_MUTED`.<br>3. **Auto-Scroll Pill**: Floating `"Follow Lyrics"` button appears if the user manually scrolls away.<br>4. **Phase 1/2 Empty State**: Clean centered placeholder (`IconId::Lyrics`, `Palette::TEXT_MUTED`, `"Lyrics unavailable for this track"` + explanation note when Web API lacks public lyrics). | Active line index updates from `interpolated_position_ms()` only when the active line changes (not per frame). |

### 5.3 Mutual Exclusion with Player Bar Toggles

The Queue (`IconId::QueueList`) and Lyrics (`IconId::Lyrics`) buttons in the bottom Player Bar (`03-player-bar-and-controls.md`) share single source-of-truth state on `SourcetifyShell`:
- Clicking `Queue` when closed -> opens Right Drawer on `DrawerTab::Queue`.
- Clicking `Queue` when already open on `DrawerTab::Queue` -> closes Right Drawer (`Motion::DURATION_BASE`).
- Clicking `Lyrics` when open on `DrawerTab::Queue` -> switches active tab to `DrawerTab::Lyrics` without closing/re-opening the drawer.

---

## 6. Responsive Breakpoints & Resize Stability

Window dimensions are constrained to `min_size = 960 × 640` (`crates/sourcetify-app/src/main.rs`) and default to `1280 × 800`. Layout adapts across three deterministic width tiers driven by `window_size.width` from `iced::window::resize_events()`:

| Breakpoint Tier | Window Width (`w`) | Left Sidebar Behavior | Right Drawer Behavior | Main Viewport Width | Titlebar & Content Adaptations |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Compact** | `960.0 .. 1119.0` | **Auto-collapsed** to `SIDEBAR_WIDTH_COLLAPSED` (`72.0`). User can temporarily expand it (`260.0`) as a **floating overlay** (`Elevation::OVERLAY_SHADOW`, `BORDER_STRONG`) inside root `stack` without crushing viewport. | **Overlay mode**: Opens at `RIGHT_DRAWER_WIDTH` (`320.0`) pinned on the right inside root `stack` (`Elevation::OVERLAY_SHADOW` + `1.0px` `Palette::BORDER_STRONG`) over a light scrim or direct edge shadow. | Always `>= 887.0px` (`960 - 72 - 1`), ensuring track tables remain readable. | Titlebar hides `"Sourcetify"` text next to brand mark; Command trigger shrinks to `260.0px`; Home grids use 3–4 columns. |
| **Standard** *(Default `1280×800`)* | `1120.0 .. 1439.0` | **Docked Expanded** (`260.0`) by default; respects explicit user collapse (`72.0`). | **Docked** (`320.0`) when opened. If window width `< 1200.0` while user has expanded sidebar + opens right drawer, sidebar smoothly auto-collapses (`72.0`) so Main Viewport never drops below `640.0px`. | `1019.0px` (drawer closed) or `698.0px` (both docked at `1280px`). | Full titlebar brand label + `360.0px` Command trigger; Home grids use 4–5 columns. |
| **Wide** | `>= 1440.0` | **Docked Expanded** (`260.0`). | **Docked** (`320.0`) simultaneously alongside expanded sidebar (`>= 858.0px` main viewport). | `>= 858.0px` even with both panels open. | Command trigger capped at `420.0px`; Home grids use 6+ columns; Track table displays optional `Album` and `Date Added` columns comfortably. |

### 6.1 Resize Stability Rules (Zero Thrashing at 120Hz)

- **User Intent vs Auto-Collapse Tracking**: Store both `user_sidebar_collapsed: bool` and `auto_collapsed_for_width: bool`. When dragging a window wider from `1080px` -> `1160px`, the sidebar restores cleanly to expanded *unless* the user explicitly collapsed it (`user_sidebar_collapsed == true`).
- **Hysteresis Band (`16.0px`)**: Crossing the Compact/Standard threshold (`1120.0px`) uses a `16.0px` hysteresis band (`collapse <= 1112.0`, `expand >= 1128.0`) so subtle window snapping or DPI rounding around `1120px` never oscillates sidebar state.
- **No Content Height Collapse**: Vertical height is `min_size.height = 640.0`. Subtracting `TITLEBAR_HEIGHT` (`40.0`) and `PLAYER_BAR_HEIGHT` (`90.0`) guarantees at least `510.0px` of vertical workspace height at all times (`~9` visible `52.0px` track rows).

---

## 7. Complete Keyboard & Mouse Navigation Map

Sourcetify attaches a global `iced::keyboard::listen()` subscription in `SourcetifyShell::subscription()`.

### 7.1 Input Focus Safety Rule

> **Critical Guard**: Single-key global shortcuts (`Space`, `M`, `S`, `R`, `L`, `Q`, `/`, `?`) MUST be ignored whenever any `text_input` widget is focused (`is_text_input_focused == true`, e.g., Sidebar filter, Search input, Command Palette, or Settings inputs). Modifier shortcuts (`Ctrl+*`, `Alt+*`, `F11`, `Escape`) remain active as noted below.

### 7.2 Keyboard Shortcuts Table

| Category | Shortcut | Action | `UiCommand` / Shell State Effect |
| :--- | :--- | :--- | :--- |
| **Playback** | `Space` *(unfocused)* | Play / Pause | `UiCommand::TogglePlayPause` |
| **Playback** | `Ctrl + Right` / `MediaTrackNext` | Next track | `UiCommand::NextTrack` |
| **Playback** | `Ctrl + Left` / `MediaTrackPrevious` | Previous track | `UiCommand::PreviousTrack` |
| **Playback** | `Shift + Right` / `Shift + Left` | Seek `+5s` / `-5s` | `UiCommand::SeekMs(...)` |
| **Playback** | `Ctrl + Up` / `Ctrl + Down` | Volume `+5%` / `-5%` | `UiCommand::SetVolume(...)` |
| **Playback** | `M` *(unfocused)* | Toggle Mute | `UiCommand::ToggleMute` |
| **Playback** | `S` *(unfocused)* | Toggle Shuffle | `UiCommand::SetShuffle(!shuffle)` |
| **Playback** | `R` *(unfocused)* | Cycle Repeat (`Off -> Context -> Track`) | `UiCommand::SetRepeat(repeat.next())` |
| **Playback** | `L` *(unfocused)* | Save / Remove Current Track | `UiCommand::SetTrackSaved { track_id, saved }` |
| **Playback** | `Q` *(unfocused)* | Add Selected Track to Queue | `UiCommand::AddToQueue(track)` |
| **Navigation** | `Alt + Left` / `Mouse XButton1` | History Back | `NavigationHistory::go_back()` |
| **Navigation** | `Alt + Right` / `Mouse XButton2` | History Forward | `NavigationHistory::go_forward()` |
| **Navigation** | `Ctrl + K` | Open / Toggle Command Palette | Opens Command Palette overlay (`05-onboarding...md`) |
| **Navigation** | `Ctrl + L` or `/` *(unfocused)* | Focus Search | Navigates to `ShellRoute::Search` & calls `operation::focus(SEARCH_INPUT_ID)` |
| **Navigation** | `Ctrl + F` | Filter Current List | Focuses inline filter input on Playlist/Sidebar (`operation::focus`) |
| **Navigation** | `Alt + H` | Go Home | `navigate_to(ShellRoute::Home)` |
| **Shell Panels** | `Ctrl + B` or `Ctrl + \` | Toggle Left Sidebar | Flips `user_sidebar_collapsed` (`Motion::DURATION_BASE`) |
| **Shell Panels** | `Ctrl + J` or `Ctrl + Shift + Q` | Toggle Right Drawer (Queue) | Opens/closes Right Drawer on `DrawerTab::Queue` |
| **Shell Panels** | `Ctrl + Shift + L` | Toggle Lyrics Drawer | Opens/closes Right Drawer on `DrawerTab::Lyrics` |
| **Shell Panels** | `Ctrl + 1` / `2` / `3` | Switch Right Drawer Tab | Opens Drawer on `Queue` / `Now Playing` / `Lyrics` |
| **Overlays & App** | `Ctrl + ,` | Open Settings Modal | Opens Settings overlay (`05-onboarding...md`) |
| **Overlays & App** | `Ctrl + N` | Create New Playlist | Opens Create Playlist prompt |
| **Overlays & App** | `F1`, `Ctrl + /`, or `?` *(unfocused)* | Keyboard Shortcuts Cheat Sheet | Opens Shortcuts overlay (`05-onboarding...md`) |
| **Overlays & App** | `F11` | Toggle Fullscreen | `iced::window::change_mode(...)` |
| **Overlays & App** | `Escape` | Dismiss Top Layer | Closes active Context Menu -> Modal -> Command Palette -> clears Search/Selection |

### 7.3 Focus Traversal & Virtual List Keyboard Navigation

- **Focus Ring Token**: Keyboard-focused interactive controls render a crisp `2.0px` ring using `Palette::BORDER_FOCUS` (`Radius` matched to the control, e.g., `Radius::SM`, `Radius::PILL`). Mouse clicks do not leave sticky focus rings unless keyboard traversal (`Tab` / `Arrow`) begins (`focus_visible: bool`).
- **Tab Order**: `Titlebar (History -> Command Trigger -> Profile -> Window Controls)` -> `Left Sidebar (Home -> Search -> Library Actions -> Filter Pills -> Playlist List)` -> `Main Viewport (Sticky/Hero Actions -> Track Table)` -> `Right Drawer (Tabs -> Content)` -> `Bottom Player Bar`.
- **Virtual List Arrow Navigation (Sidebar Playlists & Main Track Table)**:
  - `ArrowUp` / `ArrowDown` moves `focused_index` by `±1` and calls `scroll_to` only if the newly focused row falls outside `[first_visible..last_visible]`.
  - `PageUp` / `PageDown` jumps by `visible_count` rows.
  - `Home` / `End` jumps to index `0` or `len - 1`.
  - `Enter` opens the highlighted playlist (in Sidebar) or plays the highlighted track (in Track Table).

---

## 8. Design System & 120fps Verification Checklist

- [x] **Exact Token Compliance**: All colors reference `Palette::*`, spacings reference `Spacing::*`, shell dimensions reference `Layout::*` (`TITLEBAR_HEIGHT = 40.0`, `PLAYER_BAR_HEIGHT = 90.0`, `SIDEBAR_WIDTH_EXPANDED = 260.0`, `SIDEBAR_WIDTH_COLLAPSED = 72.0`, `RIGHT_DRAWER_WIDTH = 320.0`, `STICKY_HEADER_HEIGHT = 64.0`, `SIDEBAR_PLAYLIST_ROW_HEIGHT = 44.0`, `VIRTUAL_OVERSCAN_ROWS = 6`, `SCROLLBAR_WIDTH = 8.0`), radii reference `Radius::*`, and icons reference `IconId::*` + `IconSize::*` from [01-tokens-and-theme.md](./01-tokens-and-theme.md).
- [x] **Zero Raw Hex Literals**: Zero hardcoded color hex strings; all surfaces and borders use `Palette::*`.
- [x] **Zero Backdrop Blur / Zero Scrollable Shadows**: Sticky header uses `Palette::BG_STICKY_HEADER`; scrollable lists use `Elevation::NONE`; `Elevation::OVERLAY_SHADOW` is restricted exclusively to Level 5 overlays (Compact-mode overlay drawer, tooltips, popovers, modals).
- [x] **Motion <= 180 ms & On-Demand `window::frames()`**: Sidebar/drawer/sticky transitions run in `Motion::DURATION_BASE` (`160 ms`) with `Motion::ease_out_expo` / `ease_out_cubic`, subscribing to `iced::window::frames()` only while active.
- [x] **Zero-Reflow Layout Stability**: Sticky header sits in `iced::widget::stack` Layer 1; sidebar/drawer animations clip fixed-width inner containers (`.clip(true)`); playlist virtualization runs in O(1) per frame; resize breakpoints include a `16.0px` hysteresis band.
