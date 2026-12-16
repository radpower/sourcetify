# Sourcetify Content Views & 120fps Virtualized Track Lists

> **Target crate / modules**: `crates/sourcetify-ui/src/views/` (`home.rs`, `search.rs`, `collection.rs`, `artist.rs`) and `crates/sourcetify-ui/src/components/` (`virtual_table.rs`, `artwork.rs`, `header_gradient.rs`)
> **UI stack**: `iced 0.14` (`wgpu` backend, `canvas`, `svg`, `image`, `advanced`)
> **Token contract**: [01-tokens-and-theme.md](./01-tokens-and-theme.md) (`Palette`, `Fonts`, `Typography`, `Spacing`, `Layout`, `Radius`, `Elevation`, `IconId`, `IconSize`, `Motion`)
> **Performance contract**: 120 FPS (`<= 8.33 ms` total frame budget; `update() <= 0.50 ms`, `view() <= 2.50 ms`, `wgpu <= 3.50 ms`; zero UI-thread I/O; see [PERFORMANCE_BUDGET.md](../PERFORMANCE_BUDGET.md) and [ARCHITECTURE.md](../ARCHITECTURE.md))

---

## 1. Scope, Viewport Geometry & Core Data Contract

This specification defines Sourcetify's four primary content screens (**Home**, **Instant Search**, **Playlist / Liked Tracks / Album Detail**, and **Artist**) together with the shared high-craft primitives that power them at a locked **120 FPS**:

1. **120fps Virtualized Track Table** (`10,000+` tracks, fixed `Layout::TRACK_ROW_HEIGHT`, overscan slicing, zero layout reflow on hover/active, multi-select, double-click, and context menu hooks).
2. **Sticky Header Crossfade & Cached Off-UI-Thread Dominant-Color Gradient** (`canvas::Cache`, zero backdrop-blur shaders).
3. **Progressive Album Art Fade-In** (instant placeholder, bounded UI `image::Handle` LRU, deduplicated `UiCommand::RequestArtwork`, 180ms fade only on new loads).
4. **Instant Local-First Search & In-Playlist Filtering** (`< 1 ms` SQLite/in-memory match while live Spotify Web API results stream in asynchronously).

### 1.1 Viewport Boundaries & Route Enum

All content views render inside the central scrollable pane bounded by the shell constants defined in [01-tokens-and-theme.md](./01-tokens-and-theme.md):

- Top inset: `Layout::TITLEBAR_HEIGHT` (`40.0 px`)
- Bottom inset: `Layout::PLAYER_BAR_HEIGHT` (`90.0 px`)
- Left inset: `Layout::SIDEBAR_WIDTH_EXPANDED` (`260.0 px`) or `Layout::SIDEBAR_WIDTH_COLLAPSED` (`72.0 px`)
- Right inset: `0.0 px` or `Layout::RIGHT_DRAWER_WIDTH` (`320.0 px`)
- Viewport backdrop: `Palette::BG_CANVAS`
- Scrollbar width: `Layout::SCROLLBAR_WIDTH` (`8.0 px`, `Radius::PILL` thumb in `Palette::BORDER_STRONG`, transparent track)

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContentRoute {
    Home,
    Search { initial_query: Option<String> },
    LikedTracks,
    Playlist { playlist_id: String },
    Album { album_id: String },
    Artist { artist_id: String },
}
```

### 1.2 Non-Blocking `sourcetify-core` Integration

Every content view communicates exclusively via `sourcetify_core::try_send_command(&cmd_tx, UiCommand::...)` and reacts to `CoreEvent`:

| Screen / Primitive | Dispatched `UiCommand` | Consumed `CoreEvent` |
| --- | --- | --- |
| **Home** | `LoadHome`, `LoadPlaylists`, `PlayContext`, `RequestArtwork` | `PlaylistsLoaded`, `PlaybackStateChanged`, `ArtworkReady` |
| **Instant Search** | `Search { query, limit }`, `PlayTrack`, `PlayTracks`, `SetTrackSaved`, `RequestArtwork` | `SearchResultsReady(SearchResults)`, `TrackSavedStatus`, `ArtworkReady` |
| **Playlist / Liked / Album** | `LoadPlaylistTracks { playlist_id, offset, limit }`, `LoadLikedTracks { offset, limit }`, `LoadAlbum`, `PlayTracks`, `PlayContext`, `SetTrackSaved`, `AddToQueue`, `RequestArtwork` | `PlaylistTracksLoaded`, `LikedTracksLoaded`, `AlbumLoaded`, `TrackSavedStatus`, `PlaybackStateChanged`, `ArtworkReady` |
| **Artist** | `LoadArtist`, `PlayTracks`, `PlayContext`, `SetTrackSaved`, `RequestArtwork` | `ArtistLoaded { artist, top_tracks, albums }`, `TrackSavedStatus`, `ArtworkReady` |

---

## 2. Deep Specification: 120fps Virtualized Track Table

The virtualized track table (`crates/sourcetify-ui/src/components/virtual_table.rs`) is engineered so a **10,000+ track playlist** consumes the exact same `view()` CPU time (~`0.4–0.9 ms`) and `wgpu` draw calls as a 25-track album.

### 2.1 Fixed Geometry & O(1) Visible-Slice Math

- **Row Height**: Every track row has an immutable height of `Layout::TRACK_ROW_HEIGHT` (`52.0 px`).
- **Overscan**: `Layout::VIRTUAL_OVERSCAN_ROWS` (`6` rows above and `6` rows below the visible viewport) prevents blank flashes during rapid `120 Hz` wheel or scrollbar-thumb dragging.
- **Sticky Column Header**: `36.0 px` fixed height immediately above the virtualized rows.

Let `scroll_y` be the `Scrollable` offset (`viewport.absolute_offset().y.max(0.0)`), `table_origin_y` be the fixed Y coordinate where the track rows begin below the hero banner and column header, and `viewport_height` be the scrollable container height:

```rust
pub struct VisibleSlice {
    pub start_idx: usize,
    pub end_idx: usize,
    pub top_spacer_px: f32,
    pub bottom_spacer_px: f32,
}

#[inline]
pub fn compute_visible_slice(
    total_rows: usize,
    scroll_y: f32,
    table_origin_y: f32,
    viewport_height: f32,
) -> VisibleSlice {
    if total_rows == 0 {
        return VisibleSlice {
            start_idx: 0,
            end_idx: 0,
            top_spacer_px: 0.0,
            bottom_spacer_px: 0.0,
        };
    }

    let row_h = Layout::TRACK_ROW_HEIGHT; // 52.0 px
    let overscan = Layout::VIRTUAL_OVERSCAN_ROWS; // 6 rows

    let table_scroll_y = (scroll_y - table_origin_y).max(0.0);
    let visible_bottom_y = (scroll_y + viewport_height - table_origin_y).max(0.0);

    let first_visible = (table_scroll_y / row_h).floor() as usize;
    let last_visible = (visible_bottom_y / row_h).ceil() as usize;

    let start_idx = first_visible.saturating_sub(overscan).min(total_rows);
    let end_idx = (last_visible + overscan).min(total_rows);

    VisibleSlice {
        start_idx,
        end_idx,
        top_spacer_px: start_idx as f32 * row_h,
        bottom_spacer_px: (total_rows - end_idx) as f32 * row_h,
    }
}
```

**Complexity & Frame Allocation Budget**:
- At `1440p` (`~1280 px` content viewport height), `last_visible - first_visible` is ~`25` rows; with `2 * Layout::VIRTUAL_OVERSCAN_ROWS` (`12`), `view()` constructs at most **`37` row widgets** regardless of whether `total_rows` is `50` or `50,000`.
- `top_spacer_px` and `bottom_spacer_px` are rendered as single `iced::widget::Space::with_height(...)` nodes, costing zero GPU geometry.

### 2.2 Zero-Allocation Row Display Cache

Formatting track durations, artist strings, and dates inside `view()` would allocate hundreds of `String`s every `8.33 ms` frame. Instead, rows are backed by a pre-computed `CachedTrackRow` built once on `CoreEvent::PlaylistTracksLoaded` / `LikedTracksLoaded` / `AlbumLoaded`:

```rust
pub struct CachedTrackRow {
    pub track: Track,
    pub index_label: String,       // e.g. "1", "42", "10042"
    pub artists_label: String,     // track.artists_display()
    pub album_label: String,       // track.album.as_ref().map(|a| a.name)
    pub added_at_label: String,    // pre-formatted e.g. "2026-10-14" or "—"
    pub duration_label: String,    // pre-formatted "MM:SS" for Typography::MONO_TIMESTAMP
    pub search_haystack: String,   // lowercased "{title}\0{artists}\0{album}" for <1ms local filter
}
```

- **Duration Formatting**: `duration_label` uses `Typography::MONO_TIMESTAMP` (`Fonts::MONO_TABULAR_MEDIUM`, `11.5 px`) so all track durations align cleanly in a right-justified column with zero glyph jitter.
- **Immutability in `view()`**: `view()` borrows `&CachedTrackRow` and passes `&str` slices directly to `text(...)` widgets—zero `format!()` calls per frame.

### 2.3 Column Layout & Responsive Breakpoints

The table header (`36.0 px` height, `1 px` bottom hairline `Palette::BORDER_DEFAULT`, labels in `Typography::MICRO` uppercase `Palette::TEXT_MUTED`) and every `52.0 px` row share identical fixed horizontal column metrics:

| Column | Width Spec | Alignment | Visibility Threshold | Content / Tokens |
| --- | --- | --- | --- | --- |
| **`#` / Play Indicator** | Fixed `44.0 px` | Center | Always | `index_label` (`Typography::MONO_TIMESTAMP`, `Palette::TEXT_MUTED`), swapping in-place to `IconId::Play` / `IconId::Pause` / `IconId::Waveform` |
| **Artwork + Title + Artist** | `Length::FillPortion(5)` | Left | Always | `36.0 × 36.0 px` artwork (`Radius::XS`) + `Spacing::MD` gap + stacked `track.name` (`Typography::BODY_PRIMARY`) & `artists_label` (`Typography::CAPTION`, `Palette::TEXT_SECONDARY`), optional `E` explicit badge (`Radius::XS`, `Palette::BG_ELEVATED_ACTIVE`, `Typography::MICRO`) |
| **Album** | `Length::FillPortion(3)` | Left | `content_width >= 760.0 px` (hidden on Album Detail) | `album_label` (`Typography::BODY_SECONDARY`, `Palette::TEXT_SECONDARY`, single-line ellipsis) |
| **Date Added** | Fixed `120.0 px` | Left | `content_width >= 980.0 px` (Playlist & Liked Tracks only) | `added_at_label` (`Typography::BODY_SECONDARY`, `Palette::TEXT_MUTED`) |
| **Like / Save** | Fixed `36.0 px` | Center | Always | `IconId::HeartFilled` (`Palette::ACCENT_PRIMARY`) when saved; `IconId::HeartOutline` (`Palette::TEXT_SECONDARY`) visible only on row hover/focus |
| **Duration** | Fixed `64.0 px` | Right | Always | `duration_label` (`Typography::MONO_TIMESTAMP`, `Palette::TEXT_SECONDARY`) |
| **More Actions** | Fixed `36.0 px` | Center | Always | `IconId::MoreHorizontal` (`IconSize::SM`, `Palette::TEXT_SECONDARY`) visible only on row hover/focus/selection |

**Column Sort Hooks**:
- Clicking `TITLE`, `ALBUM`, `DATE ADDED`, or `DURATION` header cells dispatches `TableMsg::ToggleSort(TrackSortColumn)` with an `IconId::ChevronDown` (`IconSize::XS`, rotated 180° for ascending) in `Palette::ACCENT_PRIMARY`.
- Sorting re-orders `filtered_indices: Vec<usize>` (permutation indices over `all_rows`) in `update()` without moving or cloning `Track` structs.

### 2.4 Zero-Reflow Hover, Active & Unplayable Row States

A critical 120fps invariant is **zero layout reflow when the cursor sweeps across rows**:

1. **Fixed Slot Reservation**:
   - The `#` column (`44.0 px`), `Heart` column (`36.0 px`), and `More` column (`36.0 px`) **always** occupy their exact pixel widths even when idle.
   - On row hover, `HeartOutline` and `MoreHorizontal` transition from `Color::TRANSPARENT` to `Palette::TEXT_SECONDARY` (and `#` swaps to `IconId::Play` `IconSize::SM` in `Palette::TEXT_PRIMARY`) without altering any sibling widget's bounds or triggering text re-wrapping.
2. **Visual State Matrix (`Elevation::NONE` on all rows)**:

| Row State | Row Fill | Border (`Radius::SM`) | Title Color | `#` Slot Content |
| --- | --- | --- | --- | --- |
| **Idle** | `Color::TRANSPARENT` | None | `Palette::TEXT_PRIMARY` | `index_label` (`Palette::TEXT_MUTED`) |
| **Hovered** | `Palette::BG_ELEVATED_HOVER` | None | `Palette::TEXT_PRIMARY` | `IconId::Play` (`Palette::TEXT_PRIMARY`) |
| **Selected (Multi-Select)** | `Palette::BG_ELEVATED_ACTIVE` | `1.0 px` `Palette::BORDER_DEFAULT` | `Palette::TEXT_PRIMARY` | `index_label` or `IconId::Play` on hover |
| **Active Track (Playing)** | `Palette::ACCENT_SUBTLE` | None | `Palette::ACCENT_PRIMARY` | Animated 3-bar equalizer (`canvas::Cache`, `Palette::ACCENT_PRIMARY`); swaps to `IconId::Pause` on hover |
| **Active Track (Paused)** | `Palette::BG_ELEVATED_ACTIVE` | None | `Palette::ACCENT_PRIMARY` | Static `IconId::Waveform` (`Palette::ACCENT_PRIMARY`); swaps to `IconId::Play` on hover |
| **Focused (Keyboard)** | Inherits state fill | `2.0 px` `Palette::BORDER_FOCUS` | Inherits state | Inherits state |
| **Unplayable (`!track.is_playable`)** | `Color::TRANSPARENT` | None | `Palette::TEXT_MUTED` (`0.45` alpha) | `index_label` (`Palette::TEXT_MUTED`); play action disabled |

3. **Active Equalizer Micro-Animation**:
   - Only the single active playing row (if currently inside `start_idx..end_idx`) draws a `14.0 × 14.0 px` 3-bar equalizer inside a `canvas::Cache` driven by the active `window::frames()` subscription—zero cost when paused or scrolled out of view.

### 2.5 Multi-Select, Double-Click, Context Menu & Keyboard Hooks

`VirtualTableState` maintains lightweight selection and pointer state in `update()`:

```rust
pub struct VirtualTableState {
    pub selected_indices: BTreeSet<usize>, // indices into `filtered_indices`
    pub selection_anchor: Option<usize>,
    pub focused_row: Option<usize>,
    pub hovered_row: Option<usize>,
    pub last_click: Option<(usize, Instant)>,
    pub sort: Option<(TrackSortColumn, SortDirection)>,
}
```

- **Single Click (`mouse_area::on_press`)**:
  - **Plain Click**: Clears `selected_indices`, inserts `row_idx`, sets `selection_anchor = Some(row_idx)` and `focused_row = Some(row_idx)`.
  - **`Shift + Click`**: Computes `[min(anchor, row_idx)..=max(anchor, row_idx)]` and replaces `selected_indices` with that contiguous range.
  - **`Ctrl + Click`**: Toggles `row_idx` inside `selected_indices` and updates `selection_anchor = Some(row_idx)`.
- **Double-Click Playback Hook**:
  - Detected deterministically in `update()` when `last_click` matches `(row_idx, prev_time)` within `<= 350 ms` (without `Ctrl`/`Shift` modifiers).
  - Dispatches `UiCommand::PlayTracks { tracks: slice_from_filtered, start_index: row_idx, context_uri }` (or `UiCommand::PlayTrack { track, context_uri: None }` in Search results).
  - Note: Clicking the `#` column Play button triggers playback on a **single click** for immediate accessibility.
- **Right-Click Context Menu Hook (`mouse_area::on_right_press`)**:
  - If `row_idx` is **not** in `selected_indices`, resets selection to `{row_idx}`; if `row_idx` **is** already selected, preserves the full multi-selection so bulk actions apply cleanly.
  - Emits `UiMessage::OpenTrackContextMenu { tracks: selected_tracks, anchor_cursor_pos }` to open the Level 5 floating context menu (`Palette::BG_OVERLAY`, `Palette::BORDER_STRONG`, `Elevation::OVERLAY_SHADOW`; see `05-onboarding-auth-and-overlays.md`):
    - *Play / Play Selected (`N`)*
    - *Add to Queue* (`UiCommand::AddToQueue` per track)
    - *Save to Liked Songs / Remove from Liked* (`UiCommand::SetTrackSaved`)
    - *Go to Artist* (`ContentRoute::Artist`) & *Go to Album* (`ContentRoute::Album`)
    - *Copy Spotify URI*
- **Keyboard Navigation (when table has focus)**:
  - `Up` / `Down`: moves `focused_row` (and auto-scrolls viewport cleanly if `focused_row` approaches edges).
  - `Shift + Up` / `Shift + Down`: extends `selected_indices` from `selection_anchor`.
  - `Ctrl + A`: selects all `filtered_indices`.
  - `Enter`: plays `focused_row` in current context.
  - `Menu` / `Shift + F10`: opens context menu anchored to `focused_row`.
  - `Escape`: clears `selected_indices`.

### 2.6 Incremental Pagination & Zero-Jump Skeleton Rows

For large playlists (`10,000+` tracks) loaded in pages via `UiCommand::LoadPlaylistTracks { playlist_id, offset, limit }` or `UiCommand::LoadLikedTracks { offset, limit }`:

1. **Reserve Total Height Immediately**: Store `total_expected_rows: usize = playlist.total_tracks as usize` so `compute_visible_slice` reserves the full scrollbar height (`total_expected_rows * Layout::TRACK_ROW_HEIGHT`) from frame 1—preventing scrollbar thumb shrinkage while scrolling.
2. **Viewport-Driven Prefetch**: When `end_idx` reaches within `20` rows of an unloaded page (`limit = 100`), `update()` dispatches `UiCommand::LoadPlaylistTracks` (deduplicated via `in_flight_offsets: HashSet<u32>`).
3. **Fixed-Height Skeleton Rows**: Any row index in `start_idx..end_idx` not yet populated renders a `52.0 px` skeleton row containing static `Palette::BG_ELEVATED` rounded bars (`Radius::XS`, `36 × 36 px` art box + `180 px` title bar + `110 px` subtitle bar)—zero shimmer shader required at idle, zero layout shift when `CoreEvent::PlaylistTracksLoaded` hydrates the row.

---

## 3. Sticky Header Transitions & Off-UI-Thread Dominant-Color Gradient

Playlist, Album, and Artist views share a unified hero-to-sticky-header transition (`crates/sourcetify-ui/src/components/header_gradient.rs`).

### 3.1 Off-UI-Thread Dominant-Color Extraction & Clamping

1. **Background Extraction**: When `sourcetify-cache` stores cover art via `CacheStore::put_artwork`, it computes `dominant_rgb: Option<[u8; 3]>` off the UI thread and broadcasts `CoreEvent::ArtworkReady { url, bytes, dominant_rgb }`.
2. **UI-Side Contrast Clamping**: Before building the gradient, the UI converts `dominant_rgb` into a contrast-safe tint using the `clamp_dominant_tint` rule from [01-tokens-and-theme.md §2.5](./01-tokens-and-theme.md#25-dominant-color-header-tint-formula-off-ui-thread-extracted-rgb):
   - Convert `[u8; 3]` to HSL.
   - Clamp saturation `S <= 0.65` and lightness `L in 0.18..=0.45`.
   - Fallback when `dominant_rgb` is `None`: `Palette::BG_ELEVATED`.
3. **Cached `canvas::Cache` Rendering**:
   - The hero backdrop (`~340.0 px` tall gradient band behind the hero banner and top of the table) is rendered by a `canvas::Program` backed by `iced::widget::canvas::Cache`:
     - Stop `0.00`: `Color { a: 0.42 * fade_alpha, ..clamped_tint }`
     - Stop `0.55`: `Color { a: 0.14 * fade_alpha, ..clamped_tint }`
     - Stop `1.00`: `Palette::SCRIM_GRADIENT_END`
   - **Cache Invalidation Rule**: `canvas::Cache::clear()` is called **only** when:
     - Active collection/artist route changes,
     - `dominant_rgb` arrives in `CoreEvent::ArtworkReady`, or
     - During the initial `Motion::DURATION_MAX` (`180 ms`, `Motion::ease_out_expo`) tint fade-in when `dominant_rgb` transitions from `None` to `Some(rgb)`.
   - Once settled, `canvas::Cache` replays cached GPU geometry every frame at near-zero cost, with **zero per-frame pixel histograms or blur shaders**.

### 3.2 Sticky Header Scroll Transition (`Layout::STICKY_HEADER_HEIGHT`)

As the user scrolls a Playlist, Liked Tracks, Album, or Artist view downward:

- **Scroll Band**: Hero collapse begins at `scroll_y = 180.0 px` and completes at `scroll_y = 228.0 px` (a `48.0 px` scroll transition band, or smoothed over `Motion::DURATION_BASE` `160 ms` via `Motion::ease_out_expo` for programmatic scroll jumps).
- **Sticky Header Container**:
  - Height: `Layout::STICKY_HEADER_HEIGHT` (`64.0 px`), pinned at `y = 0` inside the content pane overlay layer (`stack!` widget in `iced 0.14`).
  - Background: `Palette::BG_STICKY_HEADER` (with alpha scaled by transition progress `0.0..=1.0`) — **strictly zero backdrop blur shader** per [01-tokens-and-theme.md §6.2](./01-tokens-and-theme.md#62-iced-014-wgpu-120hz-rendering-architecture-rules).
  - Bottom Divider: `1.0 px` hairline in `Palette::BORDER_SUBTLE` when `sticky_progress >= 0.99`.
  - Contents (all fixed height, zero reflow):
    - `36.0 × 36.0 px` circular Play/Pause CTA (`Palette::ACCENT_PRIMARY` -> hover `Palette::ACCENT_HOVER`, `IconId::Play`/`Pause` `IconSize::MD` in `Palette::TEXT_ON_ACCENT`).
    - Collection/Artist Title (`Typography::TITLE_CARD`, `Palette::TEXT_PRIMARY`, single-line truncated).
    - Right-aligned compact track count (`Typography::MONO_TIMESTAMP`, `Palette::TEXT_MUTED`) + quick filter toggle / inline search pill (`220.0 px` width).
  - When `sticky_progress == 0.0`, the sticky bar is omitted from the overlay stack so pointer events pass directly to the hero banner below.

---

## 4. Progressive Album Art Fade-In & Bounded Artwork Pipeline

Album covers, playlist mosaics, and artist portraits (`crates/sourcetify-ui/src/components/artwork.rs`) follow a strict non-blocking, zero-flicker lifecycle designed for `120 Hz` scrolling.

### 4.1 Bounded UI LRU & Deduplication State

```rust
pub struct UiArtworkEntry {
    pub handle: iced::widget::image::Handle,
    pub dominant_rgb: Option<[u8; 3]>,
    pub loaded_at: Instant,
    pub skip_fade: bool, // true if reduced_motion OR synchronous cache hit
}

pub struct ArtworkPipeline {
    pub lru: lru::LruCache<String, UiArtworkEntry>, // capacity = 128 entries (per PERFORMANCE_BUDGET.md)
    pub pending: HashSet<String>,                   // prevents duplicate UiCommand::RequestArtwork
}
```

### 4.2 Four-Stage Artwork Lifecycle

1. **Frame 0 — Instant Zero-Shift Placeholder**:
   - Every image slot declares explicit `width` and `height` (`36.0 px` in track rows, `56.0 px` in player bar, `160.0–192.0 px` in cards/heroes) with the exact target corner radius (`Radius::XS`, `Radius::MD`, `Radius::PILL`).
   - If `url` is not in `ArtworkPipeline::lru` (or `url` is `None`), render a `Palette::BG_ELEVATED` box with a `1.0 px` `Palette::BORDER_SUBTLE` outline and centered `IconId::Waveform` (`Palette::TEXT_MUTED`, `IconSize::SM` or `IconSize::XL`).
   - If `url` is `Some(u)` and `!pending.contains(u)`, enqueue `try_send_command(UiCommand::RequestArtwork { url })` and insert `u` into `pending`.
2. **Background Thread — Disk / Network / Decode**:
   - `sourcetify-cache` checks its disk/memory LRU first; on miss, fetches bytes via `reqwest`, extracts `dominant_rgb`, persists to disk cache, and emits `CoreEvent::ArtworkReady { url, bytes: Arc<[u8]>, dominant_rgb }`.
   - Zero image decoding or disk I/O ever occurs on the UI thread.
3. **UI `update()` — Stable Handle Creation**:
   - On `CoreEvent::ArtworkReady`, remove `url` from `pending`, construct `image::Handle::from_bytes(bytes)` **once**, and store `UiArtworkEntry` in `ArtworkPipeline::lru`.
   - Keeping the exact `image::Handle` instance inside the LRU ensures `iced`'s `wgpu` renderer retains the uploaded GPU texture across frames rather than re-uploading texture bytes.
4. **Progressive Fade-In (`Motion::DURATION_MAX`, `180 ms`)**:
   - During `180 ms` after `loaded_at`, `window::frames()` drives `t = elapsed / 0.180` -> `alpha = Motion::ease_out_expo(t)`.
   - Rendered cleanly by crossfading/overlaying the placeholder veil or modulating image opacity `0.0 -> 1.0`.
   - **Zero-Flicker Rule**: If `AppSettings::reduced_motion` is active, OR if the artwork was already present in `ArtworkPipeline::lru` when a row entered the virtualized overscan window, `alpha` is immediately `1.0`—preventing distracting fade flashes while scrolling rapidly through cached playlists.

---

## 5. Content Screen Specifications

### 5.1 Home Screen (`views/home.rs`)

Designed for immediate orientation and single-click playback resumption upon cold launch (`<= 400 ms` target).

- **Layout Structure** (outer viewport padding: `Spacing::LG` (`24.0 px`) horizontal, `Spacing::LG` vertical rhythm between sections):
  1. **Header Greeting Row**:
     - Time-aware greeting (`"Good morning"`, `"Good afternoon"`, `"Good evening"`) in `Typography::TITLE_PAGE`, `Palette::TEXT_PRIMARY`.
     - Optional subtle offline/cache status pill (`Radius::PILL`, `Palette::SEMANTIC_INFO_SUBTLE`, `Typography::MICRO`) when displaying cached SQLite playlists before live Web API sync completes.
  2. **Quick-Access Compact Grid ("Jump Back In")**:
     - `6` items (recent playlists / Liked Songs / top albums) arranged in a `3 columns × 2 rows` grid (`>= 960 px` content width) or `2 columns × 3 rows` (`< 960 px`), `Spacing::SM` (`8.0 px`) gap.
     - Each compact card: `64.0 px` fixed height, `Palette::BG_ELEVATED` -> hover `Palette::BG_ELEVATED_HOVER`, `Radius::SM`, `1.0 px` `Palette::BORDER_SUBTLE`, `Elevation::NONE`, left `64.0 × 64.0 px` cover art (`Radius::NONE` flush-clipped to card radius), title (`Typography::BODY_PRIMARY`, max 2 lines), and a right-aligned `36.0 px` circular `Palette::ACCENT_PRIMARY` quick-play button revealed on hover (`Motion::DURATION_MICRO` `80 ms`, `ease_out_cubic`).
  3. **Media Shelves** (*"Your Playlists"*, *"Recently Played"*, *"Saved Albums"*):
     - Section header: `Typography::TITLE_SECTION` (`Palette::TEXT_PRIMARY`) + optional `"Show all"` link (`Typography::CAPTION`, `Palette::TEXT_SECONDARY` -> hover `Palette::TEXT_PRIMARY`).
     - Responsive card grid (`Spacing::BASE` `16.0 px` gap):
       - Column count computed from `content_width`: `((content_width + Spacing::BASE) / (180.0 + Spacing::BASE)).floor().clamp(2.0, 6.0) as usize`.
       - **Shelf Card Anatomy**:
         - Background: `Palette::BG_ELEVATED` -> hover `Palette::BG_ELEVATED_HOVER`, `Radius::LG` (`12.0 px`), padding `Spacing::CARD_PADDING` (`12.0 px`), `1.0 px` `Palette::BORDER_SUBTLE` (hover `Palette::BORDER_DEFAULT`), `Elevation::NONE`.
         - Artwork: `1:1` square (`Radius::MD` `8.0 px` for albums/playlists; `Radius::PILL` for artists) with bottom-right `40.0 px` circular Play CTA (`Palette::ACCENT_PRIMARY`, `IconId::Play` `IconSize::MD` in `Palette::TEXT_ON_ACCENT`) appearing on hover (`80 ms` `ease_out_cubic`).
         - Text stack (`Spacing::XS` `4.0 px` below art): Title (`Typography::TITLE_CARD`, 1 line ellipsis) + Subtitle (`Typography::BODY_SECONDARY`, `Palette::TEXT_SECONDARY`, max 2 lines, e.g. owner or release year).
- **Empty / Cold-Start States**:
  - **Signed out / No Client ID**: Centered `480 px` onboarding callout card (`Palette::BG_ELEVATED`, `Radius::XL`, `Palette::BORDER_DEFAULT`) linking directly to the BYOA Setup Wizard (`05-onboarding-auth-and-overlays.md`).
  - **Loading (first sync)**: Deterministic grid of `Palette::BG_ELEVATED` skeleton cards matching exact shelf dimensions—zero layout jump on `CoreEvent::PlaylistsLoaded`.

---

### 5.2 Instant Search & Local-First Filtering (`views/search.rs`)

Sourcetify guarantees **sub-millisecond local feedback** on every keystroke while asynchronously hydrating full Spotify catalog results.

#### 5.2.1 Local-First Search Pipeline

```text
Keystroke ("daft")
  ├── [t = 0 ms] UI update():
  │     • Updates `query` string immediately (zero input lag)
  │     • Resets `remote_debounce_deadline = now + 180 ms`
  │     • Calls `try_send_command(UiCommand::Search { query, limit: 25 })`
  │       └─► Backend runs `CacheStore::search_local` (SQLite indexed LIKE)
  │       └─► Emits `CoreEvent::SearchResultsReady(SearchResults { is_local_cache: true, .. })` in < 1 ms
  │
  └── [t = 180 ms] Debounce expires (if `query` unchanged):
        └─► Backend executes `SpotifyApi::search(&query, 25, 0)`
        └─► Emits `CoreEvent::SearchResultsReady(SearchResults { is_local_cache: false, .. })`
```

- **Flicker-Free Result Merging**:
  - UI checks `results.query == current_query` before applying any `SearchResultsReady` event, discarding stale out-of-order responses.
  - When `is_local_cache == true`, local SQLite matches render immediately with a subtle `"Local library match"` status chip (`Typography::MICRO`, `Palette::TEXT_MUTED`, `IconId::Filter`).
  - When `is_local_cache == false` arrives, UI merges remote results ahead of or de-duplicated against local matches by canonical `id` (`Track::id`, `Artist::id`, `AlbumSummary::id`, `Playlist::id`) while preserving `hovered_row` / `selected_indices` identity—avoiding visible scroll jumps.

#### 5.2.2 Search Screen Layout

1. **Search Header & Filter Chips**:
   - Pill Search Input (`44.0 px` height, `max-width: 480.0 px`, `Palette::BG_ELEVATED`, `Radius::PILL`, `1.0 px` `Palette::BORDER_DEFAULT`, `2.0 px` `Palette::BORDER_FOCUS` when focused): leading `IconId::Search` (`IconSize::MD`, `Palette::TEXT_MUTED`), `Typography::BODY_PRIMARY` input text, trailing `IconId::X` clear button when non-empty.
   - Category Filter Pills (`All`, `Tracks`, `Artists`, `Albums`, `Playlists`): `32.0 px` height, `Radius::PILL`, `Spacing::SM` gap. Active pill uses `Palette::ACCENT_SUBTLE` fill + `1.0 px` `Palette::ACCENT_PRIMARY` border + `Palette::ACCENT_PRIMARY` text (`Typography::CAPTION`); inactive uses `Palette::BG_ELEVATED` + `Palette::BORDER_DEFAULT` + `Palette::TEXT_SECONDARY`.
2. **Empty Query State (`query.is_empty()`)**:
   - **Recent Searches**: Horizontally wrapping removable chips (`Radius::PILL`, `Palette::BG_ELEVATED`, trailing `IconId::X`).
   - **Quick Browse Categories**: 4-column grid of curated genre/mood tiles (`96.0 px` height, `Radius::LG`, `Palette::BG_ELEVATED` with subtle left accent bar `Palette::ACCENT_PRIMARY`, `Typography::TITLE_CARD`).
3. **Active Results (`All` Tab)**:
   - **Split Hero Band** (`content_width >= 900 px`, `40% / 60%` split; stacked vertically below `900 px`):
     - Left: **Top Result Card** (`Palette::BG_ELEVATED` -> hover `Palette::BG_ELEVATED_HOVER`, `Radius::LG`, `92.0 px` cover art, `Typography::TITLE_PAGE` name, type badge `Radius::PILL`, hover `48.0 px` Play CTA).
     - Right: **Songs** (`4` compact `TRACK_ROW_HEIGHT` `52.0 px` rows reusing the shared `TrackRow` renderer for hover/double-click/heart/context menu parity).
   - **Shelves Below**: **Artists** (circular `Radius::PILL` portraits), **Albums**, and **Playlists** rendered via the shared responsive Shelf Card grid (`Section 5.1`).
   - Selecting the **Tracks** tab switches to the full **Virtualized Track Table** (`Section 2`) so hundreds of cached/remote track hits scroll at 120fps.

#### 5.2.3 Instant In-Playlist / Liked Tracks Filter (`< 0.5 ms` for 10k+ Tracks)

Inside Playlist and Liked Tracks views, the inline **Filter Input** (`240.0 px` width, `34.0 px` height, `Palette::BG_ELEVATED`, `Radius::PILL`, `IconId::Filter` leading icon, `IconId::X` clear button):
- Filters `all_rows: Vec<CachedTrackRow>` synchronously on keystroke by ASCII/Unicode case-insensitive substring check against `row.search_haystack` (`"{title}\0{artists}\0{album}"`), rebuilding `filtered_indices: Vec<usize>` in `< 0.5 ms` for `10,000` rows without cloning any `Track` DTOs.
- Resets `scroll_y` to `table_origin_y` when a new filter narrows below the current scroll offset, and shows `"{matched} of {total}"` (`Typography::MONO_TIMESTAMP`, `Palette::TEXT_MUTED`) beside the input.
- If the playlist is only partially paginated in memory while filtering, concurrently fires `CacheStore::search_local` for instant hits across cached SQLite rows.

---

### 5.3 Playlist, Liked Tracks & Album Detail Screen (`views/collection.rs`)

1. **Hero Banner (`280.0 px` min height, layered over the cached dominant-color `canvas::Cache` gradient from `Section 3.1`)**:
   - **Left Artwork**: `192.0 × 192.0 px` cover (`Radius::MD`, `Palette::BORDER_SUBTLE` 1px frame; Liked Tracks uses a deterministic `Palette::ACCENT_SUBTLE` -> `Palette::BG_ELEVATED` gradient card with centered `IconId::HeartFilled` `IconSize::HERO` in `Palette::ACCENT_PRIMARY`).
   - **Right Metadata Stack**:
     - Eyebrow label (`"PUBLIC PLAYLIST"`, `"LIKED SONGS"`, `"ALBUM"`, `"SINGLE"`, `"EP"`) in `Typography::MICRO` uppercase, `Palette::TEXT_SECONDARY`.
     - Title in `Typography::DISPLAY_HERO` (`36.0 px`, `Palette::TEXT_PRIMARY`, clamping gracefully to 2 lines).
     - Description (optional, playlists only) in `Typography::BODY_SECONDARY`, `Palette::TEXT_SECONDARY`.
     - Metadata row (`Spacing::SM` dot-separated): clickable Owner / Artist links (`Typography::BODY_PRIMARY`, hover underline), release year (`Album`), track count & total duration (`Typography::MONO_TIMESTAMP`, e.g. `1,240 tracks · 74 hr 18 min`).
2. **Action Toolbar (`64.0 px` height, `Spacing::MD` gap)**:
   - **Primary Play / Pause CTA**: `56.0 × 56.0 px` circular button (`Radius::PILL`), `Palette::ACCENT_PRIMARY` -> hover `Palette::ACCENT_HOVER` -> pressed `Palette::ACCENT_PRESSED`, `IconId::Play` / `Pause` (`IconSize::HERO`, `Palette::TEXT_ON_ACCENT`).
   - **Shuffle Toggle**: `36.0 px` icon button (`IconId::Shuffle`, `IconSize::LG`, `Palette::ACCENT_PRIMARY` with subtle active dot when enabled, `Palette::TEXT_SECONDARY` when off).
   - **Save / Follow Toggle**: `IconId::HeartFilled` / `IconId::HeartOutline` (`IconSize::LG`, Album & third-party Playlist only).
   - **More Context Menu**: `IconId::MoreHorizontal` (`IconSize::LG`).
   - **Right-Aligned In-Playlist Filter Input** (Playlist & Liked Tracks; omitted on short Albums).
3. **Track Table Variants**:
   - **Playlist & Liked Tracks**: Full virtualized table (`Section 2`) with `#`, `Title/Artist` (+ `36 px` thumbnail), `Album`, `Date Added`, `Heart`, `Duration`, `More`.
   - **Album Detail**: Uses `album.tracks` with `Album` and `Date Added` columns hidden, `track_number` in the `#` slot, and `36 px` thumbnail omitted on rows (since every track shares the hero album art). Multi-disc albums (`max(disc_number) > 1`) insert a `52.0 px` `Disc {n}` sub-header row (`Typography::TITLE_CARD`, `Palette::TEXT_SECONDARY`, `IconId::Waveform` or disc label) matching `Layout::TRACK_ROW_HEIGHT` so virtual slice indexing remains uniform `O(1)`.

---

### 5.4 Artist Screen (`views/artist.rs`)

Populated from `CoreEvent::ArtistLoaded { artist, top_tracks, albums }`:

1. **Artist Hero Banner**:
   - Layered over the cached `clamp_dominant_tint` gradient (`Section 3.1`) extracted from `artist.artwork_url()`.
   - Left `176.0 × 176.0 px` circular artist portrait (`Radius::PILL`, `1.0 px` `Palette::BORDER_DEFAULT`).
   - Right stack: `"ARTIST"` eyebrow (`Typography::MICRO`), `artist.name` (`Typography::DISPLAY_HERO`), formatted follower count (`Typography::MONO_TIMESTAMP`, e.g. `"4,820,190 followers"`) + up to 3 genre pills (`Radius::PILL`, `Palette::BG_ELEVATED`, `Typography::CAPTION`).
   - Action Bar: `56.0 px` Play CTA (`Palette::ACCENT_PRIMARY`, starts `top_tracks` at index 0), `Follow / Following` pill button (`Radius::PILL`, `1.0 px` `Palette::BORDER_DEFAULT` or `Palette::ACCENT_PRIMARY` when followed), and `IconId::Shuffle`.
2. **Popular Tracks Section**:
   - Section title `"Popular"` (`Typography::TITLE_SECTION`).
   - Renders top `5` tracks from `top_tracks` using the shared `52.0 px` `TrackRow` component (album thumbnail + title + explicit badge + heart + `MONO_TIMESTAMP` duration + more), with a `"See more"` / `"Show less"` ghost button expanding up to `10` tracks.
3. **Discography Grid Section**:
   - Header `"Discography"` (`Typography::TITLE_SECTION`) + filter pills (`All`, `Albums`, `Singles & EPs`) matching `AlbumSummary` metadata.
   - Responsive card grid (`Section 5.1` shelf card anatomy: `Palette::BG_ELEVATED`, `Radius::LG`, `1:1` cover `Radius::MD`, hover quick-play CTA, title in `Typography::TITLE_CARD`, release year in `Typography::CAPTION`). Clicking any album card navigates to `ContentRoute::Album { album_id }`.

---

## 6. 120fps Frame Pacing & Design System Compliance

### 6.1 `window::frames()` Activation Contract

Consistent with [01-tokens-and-theme.md §6.2](./01-tokens-and-theme.md#62-iced-014-wgpu-120hz-rendering-architecture-rules), content views never run a permanent `120 Hz` ticker. `window::frames()` is active **only** while at least one view animation is live:

- An `ArtworkPipeline` entry has `elapsed < Motion::DURATION_MAX` (`180 ms`) and `!entry.skip_fade`.
- A hero dominant-color gradient fade is in progress (`< 180 ms`).
- A sticky header programmatic crossfade is in progress (`< 160 ms`).
- The active playing track equalizer bars are visible (`is_playing && active_row_in_viewport`).
- Once every transition settles (`<= 180 ms`) and playback is paused, the subscription detaches for `0%` idle CPU/GPU utilization.

### 6.2 Section 8 Verification Checklist

- [x] **Color Tokens Only**: All surfaces, borders, text, semantic states, and accents reference `Palette::*` (zero raw hex literals).
- [x] **Spacing & Layout Tokens**: All row heights, gaps, and dimensions reference `Spacing::*` and `Layout::*` (`TRACK_ROW_HEIGHT = 52.0`, `STICKY_HEADER_HEIGHT = 64.0`, `VIRTUAL_OVERSCAN_ROWS = 6`, `SCROLLBAR_WIDTH = 8.0`).
- [x] **Icon Registry**: All glyphs reference `IconId::*` and `IconSize::*`.
- [x] **Tabular Numerics**: Durations, track counts, follower counts, and filter counters specify `Typography::MONO_TIMESTAMP` with pre-formatted strings (`CachedTrackRow`)—zero `format!()` inside `view()`.
- [x] **Zero-Blur & Zero-List-Shadow Policy**: Sticky header uses `Palette::BG_STICKY_HEADER` without blur shaders; all cards and virtualized rows use `Elevation::NONE`; `Elevation::OVERLAY_SHADOW` is reserved exclusively for Level 5 context menus.
- [x] **Motion Bounds**: All view/artwork/sticky transitions complete in `<= Motion::DURATION_MAX` (`180 ms`) via `Motion::ease_out_cubic` / `Motion::ease_out_expo`.
