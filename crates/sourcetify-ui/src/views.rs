//! Primary content screens (`Home`, `Instant Search`, `Playlist`/`Liked`/`Album`, `Artist`)
//! and the 120fps O(visible) virtualized track table for `iced 0.14` (`wgpu`).
//!
//! Strictly adheres to `docs/design/04-views-and-virtual-lists.md`,
//! `docs/design/01-tokens-and-theme.md`, and Phase 4 themeability / 120Hz springs:
//! - Themeable across all 6 presets (`themes::palette(state.settings.theme)`), including light mode.
//! - Zero UI-thread I/O or image decoding (`ArtworkCache` holds pre-decoded `Handle`s).
//! - Fixed `Layout::TRACK_ROW_HEIGHT` (`52.0 px`) + `Layout::VIRTUAL_OVERSCAN_ROWS` (`6`)
//!   for constant-time rendering of `10,000+` track playlists.
//! - Zero layout reflow on row hover/selection/active playback.
//! - Zero backdrop blur shaders; cached off-thread dominant-color linear gradients.

use std::f32::consts::PI;

use iced::alignment::{Horizontal, Vertical};
use iced::gradient::Linear;
use iced::widget::{
    Column, Row, Space, button, column, container, image, mouse_area, row, scrollable, stack, text,
    text_input,
};
use iced::{Background, Border, Color, ContentFit, Element, Gradient, Length, Padding, Radians};
use sourcetify_core::{AlbumSummary, Artist, Playlist, Track};

use crate::icons::{self, IconId, IconSize};
use crate::state::{
    ActiveModal, CachedTrackRow, ContextMenuState, ContextMenuTarget, DiscographyFilter, Route,
    SearchCategory, SortDirection, TrackSortColumn, UiMessage, UiState, format_duration_mm_ss,
    main_scrollable_id, search_input_id, table_filter_input_id,
};
use crate::themes;
use crate::tokens::{
    self, Elevation, Layout, Motion, Radius, Spacing, ThemePalette, Typography,
    clamp_dominant_tint_for_theme,
};

/// Sticky header transition threshold (vertical scroll offset in px).
const STICKY_HERO_THRESHOLD_Y: f32 = 188.0;
const HERO_BANNER_HEIGHT: f32 = 264.0;
const TABLE_HEADER_HEIGHT: f32 = 36.0;
const ARTIST_HERO_HEIGHT: f32 = 248.0;
const VIEW_ENTRANCE_SLIDE_PX: f32 = 12.0;

/// Visible slice bounds for O(1) virtualized track tables.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VisibleSlice {
    pub start_idx: usize,
    pub end_idx: usize,
    pub top_spacer_px: f32,
    pub bottom_spacer_px: f32,
}

/// Computes the visible row slice plus `Layout::VIRTUAL_OVERSCAN_ROWS` above and below.
#[must_use]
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

    let row_h = Layout::TRACK_ROW_HEIGHT;
    let overscan = Layout::VIRTUAL_OVERSCAN_ROWS;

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
        bottom_spacer_px: (total_rows.saturating_sub(end_idx)) as f32 * row_h,
    }
}

/// Computes the subtle 120Hz top slide offset (`VIEW_ENTRANCE_SLIDE_PX -> 0.0`) from `view_transition`.
#[must_use]
pub fn view_transition_top_inset(view_transition: f32, reduced_motion: bool) -> f32 {
    if reduced_motion {
        return 0.0;
    }
    let progress = view_transition.clamp(0.0, 1.0);
    ((1.0 - progress) * VIEW_ENTRANCE_SLIDE_PX).max(0.0)
}

/// Renders the active main content route inside the desktop shell.
#[must_use]
pub fn view_main_content<'a>(state: &'a UiState) -> Element<'a, UiMessage> {
    let p = themes::palette(state.settings.theme);
    let cw = estimate_content_width(state);
    let vh = estimate_viewport_height(state);
    let entrance_offset = view_transition_top_inset(
        state.anim.view_transition.value,
        state.settings.reduced_motion,
    );

    match &state.route {
        Route::Home => wrap_scrollable(p, entrance_offset, view_home(state, p, cw), None),
        Route::Search => wrap_scrollable(p, entrance_offset, view_search(state, p, cw, vh), None),
        Route::LikedSongs => view_liked_songs(state, p, entrance_offset, cw, vh),
        Route::Playlist(playlist_id) => {
            view_playlist(state, p, entrance_offset, playlist_id, cw, vh)
        }
        Route::Album(album_id) => view_album(state, p, entrance_offset, album_id, cw, vh),
        Route::Artist(artist_id) => view_artist(state, p, entrance_offset, artist_id, cw),
    }
}

fn estimate_content_width(state: &UiState) -> f32 {
    let sidebar_w = if state.window_width < 1120.0 || state.sidebar_collapsed {
        Layout::SIDEBAR_WIDTH_COLLAPSED
    } else {
        Layout::SIDEBAR_WIDTH_EXPANDED
    };
    let drawer_w = if state.right_drawer_open && state.window_width >= 1120.0 {
        Layout::RIGHT_DRAWER_WIDTH
    } else {
        0.0
    };
    (state.window_width - sidebar_w - drawer_w).max(400.0)
}

fn estimate_viewport_height(state: &UiState) -> f32 {
    (state.window_height - Layout::TITLEBAR_HEIGHT - Layout::PLAYER_BAR_HEIGHT).max(240.0)
}

fn grid_columns_for_width(content_width: f32) -> usize {
    let usable = (content_width - Spacing::LG * 2.0).max(320.0);
    let cols = ((usable + Spacing::BASE) / (178.0 + Spacing::BASE)).floor() as usize;
    cols.clamp(2, 6)
}

fn wrap_scrollable<'a>(
    p: &'static ThemePalette,
    entrance_top_inset: f32,
    inner: Element<'a, UiMessage>,
    sticky_overlay: Option<Element<'a, UiMessage>>,
) -> Element<'a, UiMessage> {
    let scroll = scrollable(
        container(inner)
            .width(Length::Fill)
            .padding(Padding::new(0.0).top(entrance_top_inset))
            .style(tokens::canvas_container(p)),
    )
    .id(main_scrollable_id())
    .width(Length::Fill)
    .height(Length::Fill)
    .direction(scrollable::Direction::Vertical(
        scrollable::Scrollbar::new()
            .width(Layout::SCROLLBAR_WIDTH)
            .scroller_width(Layout::SCROLLBAR_WIDTH),
    ))
    .style(tokens::thin_scrollable(p))
    .on_scroll(|vp| UiMessage::MainScrolled(vp.absolute_offset().y));

    if let Some(overlay) = sticky_overlay {
        stack![scroll, overlay]
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    } else {
        container(scroll)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(tokens::canvas_container(p))
            .into()
    }
}

// ============================================================================
// Progressive Album Art Component (Bounded LRU + Instant Placeholder + 180ms Fade)
// ============================================================================

fn artwork_box<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
    url: Option<&'a str>,
    size: f32,
    radius: f32,
    placeholder_icon: IconId,
    icon_size: f32,
) -> Element<'a, UiMessage> {
    if let Some(entry) = url.and_then(|u| state.artwork.get(u)) {
        let alpha = if entry.skip_fade || state.settings.reduced_motion {
            1.0
        } else {
            let t = entry.loaded_at.elapsed().as_secs_f32() / Motion::DURATION_MAX.as_secs_f32();
            Motion::ease_out_expo(t)
        };

        let img = image(entry.handle.clone())
            .width(Length::Fixed(size))
            .height(Length::Fixed(size))
            .content_fit(ContentFit::Cover)
            .opacity(alpha);

        let frame = container(img)
            .width(Length::Fixed(size))
            .height(Length::Fixed(size))
            .clip(true)
            .style(tokens::artwork_placeholder_container(p, radius));

        if alpha < 0.99 {
            let veil_alpha = (1.0 - alpha).clamp(0.0, 1.0);
            let veil = container(Space::new().width(Length::Fill).height(Length::Fill))
                .width(Length::Fixed(size))
                .height(Length::Fixed(size))
                .style(move |_theme| container::Style {
                    background: Some(Background::Color(Color {
                        a: veil_alpha,
                        ..p.bg_elevated
                    })),
                    border: Radius::border(p.border_subtle, 1.0, radius),
                    ..Default::default()
                });
            return stack![frame, veil]
                .width(Length::Fixed(size))
                .height(Length::Fixed(size))
                .into();
        }
        return frame.into();
    }

    container(icons::icon(placeholder_icon, icon_size, p.text_muted))
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
        .style(tokens::artwork_placeholder_container(p, radius))
        .into()
}

fn dominant_tint_for_url(state: &UiState, p: &'static ThemePalette, url: Option<&str>) -> Color {
    url.and_then(|u| state.artwork.get(u))
        .and_then(|e| e.dominant_rgb)
        .map_or(p.bg_elevated, |rgb| {
            clamp_dominant_tint_for_theme(rgb, p.is_light)
        })
}

fn hero_gradient_style(
    p: &'static ThemePalette,
    tint: Color,
) -> impl Fn(&iced::Theme) -> container::Style {
    let (top_alpha, mid_alpha) = if p.is_light {
        (0.58, 0.24)
    } else {
        (0.42, 0.14)
    };
    let top = Color {
        a: top_alpha,
        ..tint
    };
    let mid = Color {
        a: mid_alpha,
        ..tint
    };
    let end = p.bg_canvas;
    move |_theme| {
        let grad = Linear::new(Radians(PI))
            .add_stop(0.0, top)
            .add_stop(0.55, mid)
            .add_stop(1.0, end);
        container::Style {
            background: Some(Background::Gradient(Gradient::Linear(grad))),
            text_color: Some(p.text_primary),
            border: Border::default(),
            shadow: Elevation::NONE,
            snap: true,
        }
    }
}

// ============================================================================
// Home Screen
// ============================================================================

fn view_home<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
    content_width: f32,
) -> Element<'a, UiMessage> {
    let mut col = Column::new()
        .spacing(Spacing::LG)
        .padding(Padding {
            top: Spacing::LG,
            right: Spacing::LG,
            bottom: Spacing::XXL,
            left: Spacing::LG,
        })
        .width(Length::Fill);

    // Greeting & sync status pill
    let greeting = if let Some(profile) = &state.profile {
        format!("Welcome back, {}", profile.display_label())
    } else {
        String::from("Welcome to Sourcetify")
    };

    let mut header_row = Row::new()
        .align_y(Vertical::Center)
        .spacing(Spacing::MD)
        .push(
            Typography::text(greeting, Typography::TITLE_PAGE)
                .color(p.text_primary)
                .width(Length::Fill),
        );

    if !state.authenticated {
        header_row = header_row.push(
            button(
                row![
                    icons::icon(IconId::User, IconSize::XS, p.text_on_accent),
                    Typography::text("Connect Spotify", Typography::CAPTION)
                        .color(p.text_on_accent),
                ]
                .spacing(Spacing::XS)
                .align_y(Vertical::Center),
            )
            .padding([Spacing::XS + 2.0, Spacing::MD])
            .style(tokens::primary_accent_button(p))
            .on_press(UiMessage::OpenModal(ActiveModal::Onboarding)),
        );
    } else if !state.playlists.is_empty() {
        header_row = header_row.push(
            container(
                row![
                    icons::icon(IconId::Waveform, IconSize::XS, p.accent_primary),
                    Typography::text("120Hz Native Engine", Typography::MICRO)
                        .color(p.accent_primary),
                ]
                .spacing(Spacing::XS)
                .align_y(Vertical::Center),
            )
            .padding([Spacing::XS, Spacing::SM + 2.0])
            .style(tokens::pill_accent_container(p)),
        );
    }

    col = col.push(header_row);

    // Unauthenticated / Cold-Start onboarding & 10k Stress Demo CTAs
    if !state.authenticated && state.playlists.is_empty() {
        let onboarding_card = container(
            column![
                row![
                    icons::icon(IconId::User, IconSize::XL, p.accent_primary),
                    Typography::text("Connect Spotify (BYOA)", Typography::TITLE_SECTION)
                        .color(p.text_primary),
                ]
                .spacing(Spacing::SM)
                .align_y(Vertical::Center),
                Typography::text(
                    "Configure your Spotify Developer Client ID (BYOA OAuth PKCE) to sync playlists, search your local library in <1ms, and stream over native WASAPI or Spotify Connect.",
                    Typography::BODY_SECONDARY,
                )
                .color(p.text_secondary),
                row![
                    button(
                        Typography::text("Connect Spotify (BYOA)", Typography::BODY_PRIMARY)
                            .color(p.text_on_accent)
                    )
                    .padding([Spacing::SM + 2.0, Spacing::BASE])
                    .style(tokens::primary_accent_button(p))
                    .on_press(UiMessage::OpenModal(ActiveModal::Onboarding)),
                    button(
                        Typography::text("Browse Local Search", Typography::BODY_PRIMARY)
                            .color(p.text_primary)
                    )
                    .padding([Spacing::SM + 2.0, Spacing::BASE])
                    .style(tokens::secondary_button(p))
                    .on_press(UiMessage::Navigate(Route::Search)),
                ]
                .spacing(Spacing::SM),
            ]
            .spacing(Spacing::MD),
        )
        .padding(Spacing::LG)
        .width(Length::Fill)
        .style(tokens::card_container(p));

        let demo_card = container(
            column![
                row![
                    icons::icon(IconId::Waveform, IconSize::XL, p.accent_primary),
                    Typography::text("10,000-Track 120fps Stress Demo", Typography::TITLE_SECTION)
                        .color(p.text_primary),
                ]
                .spacing(Spacing::SM)
                .align_y(Vertical::Center),
                Typography::text(
                    "Benchmark Sourcetify offline with 10,000 indexed SQLite tracks, instant <1ms search, virtualized O(visible) scrolling, and locally interpolated 120Hz playback.",
                    Typography::BODY_SECONDARY,
                )
                .color(p.text_secondary),
                button(
                    row![
                        icons::icon(IconId::Play, IconSize::SM, p.text_primary),
                        Typography::text(
                            "Launch 10,000-Track 120fps Stress Demo",
                            Typography::BODY_PRIMARY
                        )
                        .color(p.text_primary),
                    ]
                    .spacing(Spacing::SM)
                    .align_y(Vertical::Center),
                )
                .padding([Spacing::SM + 2.0, Spacing::BASE])
                .style(tokens::focus_secondary_button(p, false))
                .on_press(UiMessage::LoadDemoLibrary),
            ]
            .spacing(Spacing::MD),
        )
        .padding(Spacing::LG)
        .width(Length::Fill)
        .style(tokens::card_container(p));

        if content_width >= 900.0 {
            col = col.push(
                row![
                    container(onboarding_card).width(Length::FillPortion(1)),
                    container(demo_card).width(Length::FillPortion(1)),
                ]
                .spacing(Spacing::BASE),
            );
        } else {
            col = col.push(onboarding_card).push(demo_card);
        }
        return col.into();
    }

    // Quick-Access "Jump Back In" compact grid (up to 6 items)
    col =
        col.push(Typography::text("Jump Back In", Typography::TITLE_SECTION).color(p.text_primary));
    let quick_cols = if content_width >= 960.0 { 3 } else { 2 };
    let mut quick_items: Vec<Element<'a, UiMessage>> = Vec::with_capacity(6);

    // Slot 0: Liked Songs quick tile
    quick_items.push(quick_access_liked_tile(state, p));
    for pl in state.playlists.iter().take(5) {
        quick_items.push(quick_access_playlist_tile(state, p, pl));
    }
    col = col.push(render_grid(quick_items, quick_cols, Spacing::SM));

    // Your Playlists Shelf
    if !state.playlists.is_empty() {
        let shelf_cols = grid_columns_for_width(content_width);
        col = col.push(
            row![
                Typography::text("Your Playlists", Typography::TITLE_SECTION)
                    .color(p.text_primary)
                    .width(Length::Fill),
                Typography::text(
                    format!("{} playlists", state.playlists.len()),
                    Typography::MONO_TIMESTAMP,
                )
                .color(p.text_muted),
            ]
            .align_y(Vertical::Center),
        );

        let cards: Vec<Element<'a, UiMessage>> = state
            .playlists
            .iter()
            .take(shelf_cols * 3)
            .map(|pl| playlist_shelf_card(state, p, pl))
            .collect();
        col = col.push(render_grid(cards, shelf_cols, Spacing::BASE));
    } else {
        // Loading skeleton grid when authenticated but playlists still syncing
        let shelf_cols = grid_columns_for_width(content_width);
        let skeletons: Vec<Element<'a, UiMessage>> =
            (0..shelf_cols).map(|_| shelf_card_skeleton(p)).collect();
        col = col.push(render_grid(skeletons, shelf_cols, Spacing::BASE));
    }

    col.into()
}

fn quick_access_liked_tile<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
) -> Element<'a, UiMessage> {
    let subtitle = if state.liked_total > 0 {
        format!("{} liked tracks", state.liked_total)
    } else {
        String::from("Saved library")
    };

    let art = container(icons::icon(
        IconId::HeartFilled,
        IconSize::XL,
        p.accent_primary,
    ))
    .width(Length::Fixed(64.0))
    .height(Length::Fixed(64.0))
    .align_x(Horizontal::Center)
    .align_y(Vertical::Center)
    .style(tokens::pill_accent_container(p));

    let tile_body = row![
        art,
        column![
            Typography::text("Liked Songs", Typography::BODY_PRIMARY).color(p.text_primary),
            Typography::text(subtitle, Typography::CAPTION).color(p.text_secondary),
        ]
        .spacing(Spacing::XXS)
        .width(Length::Fill),
    ]
    .spacing(Spacing::MD)
    .align_y(Vertical::Center);

    button(tile_body)
        .padding(Padding::new(0.0).right(Spacing::MD))
        .width(Length::Fill)
        .height(Length::Fixed(64.0))
        .style(tokens::nav_item_button(p, state.route == Route::LikedSongs))
        .on_press(UiMessage::Navigate(Route::LikedSongs))
        .into()
}

fn quick_access_playlist_tile<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
    playlist: &'a Playlist,
) -> Element<'a, UiMessage> {
    let art = artwork_box(
        state,
        p,
        playlist.artwork_url(),
        64.0,
        Radius::XS,
        IconId::Library,
        IconSize::LG,
    );
    let uri = playlist.uri.clone();
    let id = playlist.id.clone();
    let is_active_context = state
        .playback
        .context_uri
        .as_deref()
        .is_some_and(|c| c == playlist.uri);

    let play_btn = button(icons::icon(
        if is_active_context && state.playback.is_playing {
            IconId::Pause
        } else {
            IconId::Play
        },
        IconSize::SM,
        p.text_on_accent,
    ))
    .width(Length::Fixed(34.0))
    .height(Length::Fixed(34.0))
    .style(tokens::primary_accent_button(p))
    .on_press(UiMessage::PlayContext {
        context_uri: uri,
        offset_index: Some(0),
    });

    let inner = container(
        row![
            art,
            Typography::text(&playlist.name, Typography::BODY_PRIMARY)
                .color(if is_active_context {
                    p.accent_primary
                } else {
                    p.text_primary
                })
                .wrapping(text::Wrapping::None)
                .width(Length::Fill),
            play_btn,
        ]
        .spacing(Spacing::MD)
        .align_y(Vertical::Center),
    )
    .padding(Padding::new(0.0).right(Spacing::SM))
    .width(Length::Fill)
    .height(Length::Fixed(64.0))
    .clip(true)
    .style(tokens::card_container(p));

    mouse_area(inner)
        .on_press(UiMessage::Navigate(Route::Playlist(id)))
        .on_right_press(UiMessage::OpenContextMenu(ContextMenuState {
            x: 0.0,
            y: 0.0,
            target: ContextMenuTarget::Playlist(playlist.clone()),
        }))
        .into()
}

fn playlist_shelf_card<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
    playlist: &'a Playlist,
) -> Element<'a, UiMessage> {
    let owner = playlist
        .owner_display_name
        .as_deref()
        .unwrap_or(&playlist.owner_id);
    let subtitle = format!("By {owner} · {} tracks", playlist.total_tracks);
    let art = artwork_box(
        state,
        p,
        playlist.artwork_url(),
        148.0,
        Radius::MD,
        IconId::Library,
        IconSize::HERO,
    );

    let play_btn = button(icons::icon(IconId::Play, IconSize::MD, p.text_on_accent))
        .width(Length::Fixed(38.0))
        .height(Length::Fixed(38.0))
        .style(tokens::primary_accent_button(p))
        .on_press(UiMessage::PlayContext {
            context_uri: playlist.uri.clone(),
            offset_index: Some(0),
        });

    let art_stack = stack![
        art,
        container(play_btn)
            .width(Length::Fixed(148.0))
            .height(Length::Fixed(148.0))
            .padding(Spacing::SM)
            .align_x(Horizontal::Right)
            .align_y(Vertical::Bottom),
    ];

    let card = container(
        column![
            art_stack,
            column![
                Typography::text(&playlist.name, Typography::TITLE_CARD)
                    .color(p.text_primary)
                    .wrapping(text::Wrapping::None),
                Typography::text(subtitle, Typography::BODY_SECONDARY)
                    .color(p.text_secondary)
                    .wrapping(text::Wrapping::None),
            ]
            .spacing(Spacing::XS)
            .width(Length::Fill)
            .clip(true),
        ]
        .spacing(Spacing::SM)
        .align_x(Horizontal::Center),
    )
    .padding(Spacing::CARD_PADDING)
    .width(Length::Fill)
    .clip(true)
    .style(tokens::card_container(p));

    mouse_area(card)
        .on_press(UiMessage::Navigate(Route::Playlist(playlist.id.clone())))
        .on_right_press(UiMessage::OpenContextMenu(ContextMenuState {
            x: 0.0,
            y: 0.0,
            target: ContextMenuTarget::Playlist(playlist.clone()),
        }))
        .into()
}

fn album_shelf_card<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
    album: &'a AlbumSummary,
) -> Element<'a, UiMessage> {
    let year = album
        .release_date
        .as_deref()
        .and_then(|d| d.get(..4))
        .unwrap_or("Album");
    let artist = album
        .artists
        .first()
        .map(|a| a.name.as_str())
        .unwrap_or("Various Artists");
    let subtitle = format!("{year} · {artist}");

    let art = artwork_box(
        state,
        p,
        album.artwork_url(),
        148.0,
        Radius::MD,
        IconId::Waveform,
        IconSize::HERO,
    );

    let play_btn = button(icons::icon(IconId::Play, IconSize::MD, p.text_on_accent))
        .width(Length::Fixed(38.0))
        .height(Length::Fixed(38.0))
        .style(tokens::primary_accent_button(p))
        .on_press(UiMessage::PlayContext {
            context_uri: album.uri.clone(),
            offset_index: Some(0),
        });

    let art_stack = stack![
        art,
        container(play_btn)
            .width(Length::Fixed(148.0))
            .height(Length::Fixed(148.0))
            .padding(Spacing::SM)
            .align_x(Horizontal::Right)
            .align_y(Vertical::Bottom),
    ];

    let card = container(
        column![
            art_stack,
            column![
                Typography::text(&album.name, Typography::TITLE_CARD)
                    .color(p.text_primary)
                    .wrapping(text::Wrapping::None),
                Typography::text(subtitle, Typography::BODY_SECONDARY)
                    .color(p.text_secondary)
                    .wrapping(text::Wrapping::None),
            ]
            .spacing(Spacing::XS)
            .width(Length::Fill)
            .clip(true),
        ]
        .spacing(Spacing::SM)
        .align_x(Horizontal::Center),
    )
    .padding(Spacing::CARD_PADDING)
    .width(Length::Fill)
    .clip(true)
    .style(tokens::card_container(p));

    mouse_area(card)
        .on_press(UiMessage::Navigate(Route::Album(album.id.clone())))
        .on_right_press(UiMessage::OpenContextMenu(ContextMenuState {
            x: 0.0,
            y: 0.0,
            target: ContextMenuTarget::Album(album.clone()),
        }))
        .into()
}

fn artist_shelf_card<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
    artist: &'a Artist,
) -> Element<'a, UiMessage> {
    let art = artwork_box(
        state,
        p,
        artist.artwork_url(),
        148.0,
        Radius::PILL,
        IconId::User,
        IconSize::HERO,
    );
    let subtitle = artist
        .genres
        .first()
        .map(String::as_str)
        .unwrap_or("Artist");

    let card = container(
        column![
            art,
            column![
                Typography::text(&artist.name, Typography::TITLE_CARD)
                    .color(p.text_primary)
                    .wrapping(text::Wrapping::None),
                Typography::text(subtitle, Typography::BODY_SECONDARY)
                    .color(p.text_secondary)
                    .wrapping(text::Wrapping::None),
            ]
            .spacing(Spacing::XS)
            .width(Length::Fill)
            .clip(true),
        ]
        .spacing(Spacing::SM)
        .align_x(Horizontal::Center),
    )
    .padding(Spacing::CARD_PADDING)
    .width(Length::Fill)
    .clip(true)
    .style(tokens::card_container(p));

    mouse_area(card)
        .on_press(UiMessage::Navigate(Route::Artist(artist.id.clone())))
        .into()
}

fn shelf_card_skeleton<'a>(p: &'static ThemePalette) -> Element<'a, UiMessage> {
    container(
        column![
            container(Space::new().width(Length::Fill).height(Length::Fill))
                .width(Length::Fixed(148.0))
                .height(Length::Fixed(148.0))
                .style(tokens::artwork_placeholder_container(p, Radius::MD)),
            container(Space::new().width(Length::Fill).height(Length::Fill))
                .width(Length::Fixed(120.0))
                .height(Length::Fixed(14.0))
                .style(tokens::artwork_placeholder_container(p, Radius::XS)),
            container(Space::new().width(Length::Fill).height(Length::Fill))
                .width(Length::Fixed(84.0))
                .height(Length::Fixed(12.0))
                .style(tokens::artwork_placeholder_container(p, Radius::XS)),
        ]
        .spacing(Spacing::SM),
    )
    .padding(Spacing::CARD_PADDING)
    .width(Length::Fill)
    .style(tokens::card_container(p))
    .into()
}

fn render_grid<'a>(
    items: Vec<Element<'a, UiMessage>>,
    columns: usize,
    gap: f32,
) -> Element<'a, UiMessage> {
    let cols = columns.max(1);
    let mut outer = Column::new().spacing(gap).width(Length::Fill);
    let mut iter = items.into_iter().peekable();
    while iter.peek().is_some() {
        let mut r = Row::new().spacing(gap).width(Length::Fill);
        for _ in 0..cols {
            if let Some(item) = iter.next() {
                r = r.push(container(item).width(Length::FillPortion(1)));
            } else {
                r = r.push(Space::new().width(Length::FillPortion(1)));
            }
        }
        outer = outer.push(r);
    }
    outer.into()
}

// ============================================================================
// Instant Search Screen (Local-First <1ms SQLite + Async Web API Stream)
// ============================================================================

fn view_search<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
    content_width: f32,
    viewport_height: f32,
) -> Element<'a, UiMessage> {
    let mut col = Column::new()
        .spacing(Spacing::LG)
        .padding(Padding {
            top: Spacing::LG,
            right: Spacing::LG,
            bottom: Spacing::XXL,
            left: Spacing::LG,
        })
        .width(Length::Fill);

    // Search Input Row
    let mut search_bar = Row::new()
        .spacing(Spacing::SM)
        .align_y(Vertical::Center)
        .push(
            text_input(
                "Search tracks, artists, albums, or playlists...",
                &state.search_query,
            )
            .id(search_input_id())
            .on_input(UiMessage::SearchQueryChanged)
            .padding([Spacing::SM + 2.0, Spacing::BASE])
            .size(Typography::BODY_PRIMARY.size)
            .width(Length::Fixed(440.0))
            .style(tokens::dark_text_input(p)),
        );

    if !state.search_query.is_empty() {
        search_bar = search_bar.push(
            button(icons::icon(IconId::X, IconSize::SM, p.text_secondary))
                .padding(Spacing::SM)
                .style(tokens::ghost_icon_button(p))
                .on_press(UiMessage::SearchQueryChanged(String::new())),
        );
    }

    if let Some(results) = &state.search_results
        && results.is_local_cache
    {
        search_bar = search_bar.push(
            container(
                row![
                    icons::icon(IconId::Filter, IconSize::XS, p.accent_primary),
                    Typography::text(
                        "Instant local match · Syncing catalog...",
                        Typography::MICRO
                    )
                    .color(p.accent_primary),
                ]
                .spacing(Spacing::XS)
                .align_y(Vertical::Center),
            )
            .padding([Spacing::XS, Spacing::SM + 2.0])
            .style(tokens::pill_accent_container(p)),
        );
    }

    col = col.push(
        column![
            Typography::text("Search", Typography::TITLE_PAGE).color(p.text_primary),
            search_bar,
        ]
        .spacing(Spacing::MD),
    );

    if state.search_query.trim().is_empty() {
        // Recent Searches
        if !state.recent_searches.is_empty() {
            col = col.push(
                Typography::text("Recent Searches", Typography::TITLE_SECTION)
                    .color(p.text_primary),
            );
            let mut chips = Row::new().spacing(Spacing::SM);
            for term in state.recent_searches.iter().take(6) {
                chips = chips.push(
                    row![
                        button(Typography::text(term, Typography::CAPTION))
                            .padding([Spacing::XS + 2.0, Spacing::MD])
                            .style(tokens::pill_filter_button(p, false))
                            .on_press(UiMessage::SearchQueryChanged(term.clone())),
                        button(icons::icon(IconId::X, IconSize::XS, p.text_muted))
                            .padding(Spacing::XS)
                            .style(tokens::ghost_icon_button(p))
                            .on_press(UiMessage::ClearRecentSearch(term.clone())),
                    ]
                    .spacing(Spacing::XXS)
                    .align_y(Vertical::Center),
                );
            }
            col = col.push(chips);
        }

        // Browse Genres / Quick Discovery Tiles
        col = col.push(
            Typography::text("Browse Categories", Typography::TITLE_SECTION).color(p.text_primary),
        );
        let categories = [
            "Electronic",
            "Indie & Alt",
            "Hip-Hop",
            "Ambient Focus",
            "Jazz",
            "Synthwave",
            "Acoustic",
            "Rock Classics",
        ];
        let tile_cols = if content_width >= 920.0 { 4 } else { 2 };
        let tiles: Vec<Element<'a, UiMessage>> = categories
            .into_iter()
            .map(|cat| {
                button(
                    container(
                        row![
                            container(Space::new().width(Length::Fixed(4.0)).height(Length::Fill))
                                .style(tokens::pill_accent_container(p)),
                            Typography::text(cat, Typography::TITLE_CARD).color(p.text_primary),
                        ]
                        .spacing(Spacing::MD)
                        .align_y(Vertical::Center),
                    )
                    .height(Length::Fixed(72.0))
                    .width(Length::Fill)
                    .padding(Spacing::SM),
                )
                .width(Length::Fill)
                .style(tokens::secondary_button(p))
                .on_press(UiMessage::SearchQueryChanged(cat.to_owned()))
                .into()
            })
            .collect();
        col = col.push(render_grid(tiles, tile_cols, Spacing::BASE));
        return col.into();
    }

    // Category filter pills
    let cats = [
        (SearchCategory::All, "All"),
        (SearchCategory::Tracks, "Tracks"),
        (SearchCategory::Artists, "Artists"),
        (SearchCategory::Albums, "Albums"),
        (SearchCategory::Playlists, "Playlists"),
    ];
    let mut cat_row = Row::new().spacing(Spacing::SM);
    for (cat, label) in cats {
        cat_row = cat_row.push(
            button(Typography::text(label, Typography::CAPTION))
                .padding([Spacing::XS + 2.0, Spacing::MD])
                .style(tokens::pill_filter_button(p, state.search_category == cat))
                .on_press(UiMessage::SetSearchCategory(cat)),
        );
    }
    col = col.push(cat_row);

    let Some(results) = &state.search_results else {
        col = col.push(
            Typography::text(
                "Searching local SQLite & Spotify catalog...",
                Typography::BODY_SECONDARY,
            )
            .color(p.text_muted),
        );
        return col.into();
    };

    if results.tracks.is_empty()
        && results.artists.is_empty()
        && results.albums.is_empty()
        && results.playlists.is_empty()
    {
        col = col.push(
            container(
                column![
                    icons::icon(IconId::Search, IconSize::XL, p.text_muted),
                    Typography::text(
                        format!("No results for \"{}\"", state.search_query),
                        Typography::TITLE_CARD,
                    )
                    .color(p.text_primary),
                    Typography::text(
                        "Check spelling or try another keyword.",
                        Typography::BODY_SECONDARY,
                    )
                    .color(p.text_secondary),
                ]
                .spacing(Spacing::SM)
                .align_x(Horizontal::Center),
            )
            .width(Length::Fill)
            .padding(Spacing::XL)
            .align_x(Horizontal::Center)
            .style(tokens::card_container(p)),
        );
        return col.into();
    }

    let shelf_cols = grid_columns_for_width(content_width);
    match state.search_category {
        SearchCategory::All => {
            // Top Result + Top 4 Tracks Split
            let top_result = view_search_top_result(state, p, results);
            let mut songs_col = Column::new()
                .spacing(Spacing::XS)
                .push(Typography::text("Songs", Typography::TITLE_SECTION).color(p.text_primary));
            for (pos, cached_row) in state.search_track_rows.iter().take(4).enumerate() {
                songs_col = songs_col.push(track_row_widget(
                    state,
                    p,
                    pos,
                    cached_row,
                    false,
                    false,
                    true,
                    content_width,
                ));
            }

            if content_width >= 900.0 {
                col = col.push(
                    row![
                        container(top_result).width(Length::FillPortion(2)),
                        container(songs_col).width(Length::FillPortion(3)),
                    ]
                    .spacing(Spacing::LG),
                );
            } else {
                col = col.push(top_result).push(songs_col);
            }

            if !results.artists.is_empty() {
                col = col.push(
                    Typography::text("Artists", Typography::TITLE_SECTION).color(p.text_primary),
                );
                let cards: Vec<_> = results
                    .artists
                    .iter()
                    .take(shelf_cols)
                    .map(|a| artist_shelf_card(state, p, a))
                    .collect();
                col = col.push(render_grid(cards, shelf_cols, Spacing::BASE));
            }
            if !results.albums.is_empty() {
                col = col.push(
                    Typography::text("Albums", Typography::TITLE_SECTION).color(p.text_primary),
                );
                let cards: Vec<_> = results
                    .albums
                    .iter()
                    .take(shelf_cols)
                    .map(|a| album_shelf_card(state, p, a))
                    .collect();
                col = col.push(render_grid(cards, shelf_cols, Spacing::BASE));
            }
            if !results.playlists.is_empty() {
                col = col.push(
                    Typography::text("Playlists", Typography::TITLE_SECTION).color(p.text_primary),
                );
                let cards: Vec<_> = results
                    .playlists
                    .iter()
                    .take(shelf_cols)
                    .map(|pl| playlist_shelf_card(state, p, pl))
                    .collect();
                col = col.push(render_grid(cards, shelf_cols, Spacing::BASE));
            }
        }
        SearchCategory::Tracks => {
            col = col.push(view_virtual_track_table(
                state,
                p,
                &state.search_track_rows,
                state.search_track_rows.len() as u32,
                TableVariant::Search,
                190.0,
                content_width,
                viewport_height,
                None,
            ));
        }
        SearchCategory::Artists => {
            let cards: Vec<_> = results
                .artists
                .iter()
                .map(|a| artist_shelf_card(state, p, a))
                .collect();
            col = col.push(render_grid(cards, shelf_cols, Spacing::BASE));
        }
        SearchCategory::Albums => {
            let cards: Vec<_> = results
                .albums
                .iter()
                .map(|a| album_shelf_card(state, p, a))
                .collect();
            col = col.push(render_grid(cards, shelf_cols, Spacing::BASE));
        }
        SearchCategory::Playlists => {
            let cards: Vec<_> = results
                .playlists
                .iter()
                .map(|pl| playlist_shelf_card(state, p, pl))
                .collect();
            col = col.push(render_grid(cards, shelf_cols, Spacing::BASE));
        }
    }

    col.into()
}

fn view_search_top_result<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
    results: &'a sourcetify_core::SearchResults,
) -> Element<'a, UiMessage> {
    let section_title =
        Typography::text("Top Result", Typography::TITLE_SECTION).color(p.text_primary);

    let card: Element<'a, UiMessage> = if let Some(artist) = results.artists.first() {
        let art = artwork_box(
            state,
            p,
            artist.artwork_url(),
            92.0,
            Radius::PILL,
            IconId::User,
            IconSize::XL,
        );
        mouse_area(
            container(
                column![
                    art,
                    Typography::text(&artist.name, Typography::TITLE_PAGE).color(p.text_primary),
                    container(
                        Typography::text("ARTIST", Typography::MICRO).color(p.text_secondary)
                    )
                    .padding([Spacing::XXS + 1.0, Spacing::SM])
                    .style(tokens::pill_neutral_container(p)),
                ]
                .spacing(Spacing::MD),
            )
            .padding(Spacing::LG)
            .width(Length::Fill)
            .style(tokens::card_container(p)),
        )
        .on_press(UiMessage::Navigate(Route::Artist(artist.id.clone())))
        .into()
    } else if let Some(track) = results.tracks.first() {
        let art = artwork_box(
            state,
            p,
            track.artwork_url(),
            92.0,
            Radius::MD,
            IconId::Waveform,
            IconSize::XL,
        );
        mouse_area(
            container(
                column![
                    art,
                    Typography::text(&track.name, Typography::TITLE_PAGE).color(p.text_primary),
                    row![
                        Typography::text(track.artists_display(), Typography::BODY_SECONDARY)
                            .color(p.text_secondary),
                        container(
                            Typography::text("SONG", Typography::MICRO).color(p.accent_primary)
                        )
                        .padding([Spacing::XXS + 1.0, Spacing::SM])
                        .style(tokens::pill_accent_container(p)),
                    ]
                    .spacing(Spacing::SM)
                    .align_y(Vertical::Center),
                ]
                .spacing(Spacing::MD),
            )
            .padding(Spacing::LG)
            .width(Length::Fill)
            .style(tokens::card_container(p)),
        )
        .on_press(UiMessage::PlayTrack {
            track: track.clone(),
            context_uri: None,
        })
        .into()
    } else {
        container(Space::new().height(Length::Fixed(160.0)))
            .width(Length::Fill)
            .style(tokens::card_container(p))
            .into()
    };

    column![section_title, card].spacing(Spacing::MD).into()
}

// ============================================================================
// Playlist, Liked Songs & Album Detail Screens
// ============================================================================

fn view_playlist<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
    entrance_top_inset: f32,
    playlist_id: &'a str,
    content_width: f32,
    viewport_height: f32,
) -> Element<'a, UiMessage> {
    let playlist = state
        .active_playlist
        .as_ref()
        .filter(|pl| pl.id == playlist_id)
        .or_else(|| state.playlists.iter().find(|pl| pl.id == playlist_id));

    let title = playlist.map_or("Playlist", |pl| pl.name.as_str());
    let art_url = playlist.and_then(Playlist::artwork_url);
    let tint = dominant_tint_for_url(state, p, art_url);
    let context_uri = Some(format!("spotify:playlist:{playlist_id}"));
    let total_tracks = playlist.map_or(state.active_playlist_total, |pl| pl.total_tracks);
    let total_ms: u64 = state
        .active_playlist_rows
        .iter()
        .map(|r| r.track.duration_ms)
        .sum();
    let owner = playlist
        .and_then(|pl| {
            pl.owner_display_name
                .as_deref()
                .or(Some(pl.owner_id.as_str()))
        })
        .unwrap_or("Spotify");
    let subtitle = format!(
        "{owner} · {total_tracks} tracks · {}",
        format_duration_mm_ss(total_ms)
    );
    let description = playlist.and_then(|pl| pl.description.as_deref());

    let hero = view_collection_hero(
        state,
        p,
        CollectionHeroSpec {
            eyebrow: "PLAYLIST",
            title,
            description,
            subtitle,
            artwork_url: art_url,
            is_liked_songs: false,
            tint,
            context_uri: context_uri.clone(),
            show_filter: true,
        },
        &state.active_playlist_rows,
    );

    let next_offset = if state.active_playlist_rows.len() < state.active_playlist_total as usize {
        Some(UiMessage::LoadPlaylistPage {
            playlist_id: playlist_id.to_owned(),
            offset: state.active_playlist_rows.len() as u32,
        })
    } else {
        None
    };

    let table = view_virtual_track_table(
        state,
        p,
        &state.active_playlist_rows,
        state.active_playlist_total,
        TableVariant::Playlist,
        HERO_BANNER_HEIGHT + 68.0 + Spacing::MD,
        content_width,
        viewport_height,
        next_offset,
    );

    let body = column![hero, table]
        .spacing(Spacing::MD)
        .width(Length::Fill);
    let sticky = sticky_header_overlay(state, p, title, art_url, false, total_tracks, context_uri);
    wrap_scrollable(p, entrance_top_inset, body.into(), sticky)
}

fn view_liked_songs<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
    entrance_top_inset: f32,
    content_width: f32,
    viewport_height: f32,
) -> Element<'a, UiMessage> {
    let total_tracks = state.liked_total.max(state.liked_rows.len() as u32);
    let total_ms: u64 = state.liked_rows.iter().map(|r| r.track.duration_ms).sum();
    let subtitle = format!(
        "{total_tracks} saved tracks · {}",
        format_duration_mm_ss(total_ms)
    );

    let hero = view_collection_hero(
        state,
        p,
        CollectionHeroSpec {
            eyebrow: "LIBRARY",
            title: "Liked Songs",
            description: None,
            subtitle,
            artwork_url: None,
            is_liked_songs: true,
            tint: p.accent_pressed,
            context_uri: None,
            show_filter: true,
        },
        &state.liked_rows,
    );

    let next_offset = if state.liked_rows.len() < state.liked_total as usize {
        Some(UiMessage::LoadLikedPage {
            offset: state.liked_rows.len() as u32,
        })
    } else {
        None
    };

    let table = view_virtual_track_table(
        state,
        p,
        &state.liked_rows,
        total_tracks,
        TableVariant::LikedSongs,
        HERO_BANNER_HEIGHT + 68.0 + Spacing::MD,
        content_width,
        viewport_height,
        next_offset,
    );

    let body = column![hero, table]
        .spacing(Spacing::MD)
        .width(Length::Fill);
    let sticky = sticky_header_overlay(state, p, "Liked Songs", None, true, total_tracks, None);
    wrap_scrollable(p, entrance_top_inset, body.into(), sticky)
}

fn view_album<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
    entrance_top_inset: f32,
    album_id: &'a str,
    content_width: f32,
    viewport_height: f32,
) -> Element<'a, UiMessage> {
    let album = state.active_album.as_ref().filter(|a| a.id == album_id);
    let title = album.map_or("Loading Album...", |a| a.name.as_str());
    let art_url = album.and_then(|a| a.artwork_url());
    let tint = dominant_tint_for_url(state, p, art_url);
    let context_uri = Some(format!("spotify:album:{album_id}"));
    let artist_line = album
        .map(|a| {
            a.artists
                .iter()
                .map(|ar| ar.name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        })
        .unwrap_or_else(|| String::from("Album"));
    let year = album
        .and_then(|a| a.release_date.as_deref())
        .and_then(|d| d.get(..4))
        .unwrap_or("—");
    let total_tracks = album.map_or(state.active_album_rows.len() as u32, |a| a.total_tracks);
    let total_ms: u64 = state
        .active_album_rows
        .iter()
        .map(|r| r.track.duration_ms)
        .sum();
    let subtitle = format!(
        "{artist_line} · {year} · {total_tracks} tracks · {}",
        format_duration_mm_ss(total_ms)
    );

    let hero = view_collection_hero(
        state,
        p,
        CollectionHeroSpec {
            eyebrow: "ALBUM",
            title,
            description: None,
            subtitle,
            artwork_url: art_url,
            is_liked_songs: false,
            tint,
            context_uri: context_uri.clone(),
            show_filter: false,
        },
        &state.active_album_rows,
    );

    let table = view_virtual_track_table(
        state,
        p,
        &state.active_album_rows,
        state.active_album_rows.len() as u32,
        TableVariant::Album,
        HERO_BANNER_HEIGHT + 68.0 + Spacing::MD,
        content_width,
        viewport_height,
        None,
    );

    let body = column![hero, table]
        .spacing(Spacing::MD)
        .width(Length::Fill);
    let sticky = sticky_header_overlay(state, p, title, art_url, false, total_tracks, context_uri);
    wrap_scrollable(p, entrance_top_inset, body.into(), sticky)
}

struct CollectionHeroSpec<'a> {
    eyebrow: &'a str,
    title: &'a str,
    description: Option<&'a str>,
    subtitle: String,
    artwork_url: Option<&'a str>,
    is_liked_songs: bool,
    tint: Color,
    context_uri: Option<String>,
    show_filter: bool,
}

fn view_collection_hero<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
    spec: CollectionHeroSpec<'a>,
    rows: &'a [CachedTrackRow],
) -> Element<'a, UiMessage> {
    let cover: Element<'a, UiMessage> = if spec.is_liked_songs {
        container(icons::icon(
            IconId::HeartFilled,
            IconSize::HERO,
            p.accent_primary,
        ))
        .width(Length::Fixed(192.0))
        .height(Length::Fixed(192.0))
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
        .style(tokens::pill_accent_container(p))
        .into()
    } else {
        artwork_box(
            state,
            p,
            spec.artwork_url,
            192.0,
            Radius::MD,
            IconId::Library,
            IconSize::HERO,
        )
    };

    let mut meta = Column::new()
        .spacing(Spacing::SM)
        .width(Length::Fill)
        .push(Typography::text(spec.eyebrow, Typography::MICRO).color(p.text_secondary))
        .push(Typography::text(spec.title, Typography::DISPLAY_HERO).color(p.text_primary));

    if let Some(desc) = spec.description
        && !desc.trim().is_empty()
    {
        meta =
            meta.push(Typography::text(desc, Typography::BODY_SECONDARY).color(p.text_secondary));
    }
    meta = meta
        .push(Typography::text(spec.subtitle, Typography::MONO_TIMESTAMP).color(p.text_secondary));

    let hero_card = container(
        row![cover, meta]
            .spacing(Spacing::LG)
            .align_y(Vertical::Bottom),
    )
    .padding(Padding {
        top: Spacing::XL,
        right: Spacing::LG,
        bottom: Spacing::LG,
        left: Spacing::LG,
    })
    .width(Length::Fill)
    .height(Length::Fixed(HERO_BANNER_HEIGHT))
    .style(hero_gradient_style(p, spec.tint));

    // Action Toolbar
    let is_this_context_playing = spec.context_uri.is_some()
        && state.playback.context_uri == spec.context_uri
        && state.playback.is_playing;

    let play_action = if is_this_context_playing {
        UiMessage::TogglePlayPause
    } else if let Some(ctx) = spec.context_uri {
        UiMessage::PlayContext {
            context_uri: ctx,
            offset_index: Some(0),
        }
    } else if !rows.is_empty() {
        UiMessage::PlayTracks {
            tracks: rows.iter().map(|r| r.track.clone()).collect(),
            start_index: 0,
            context_uri: None,
        }
    } else {
        UiMessage::Noop
    };

    let mut toolbar = Row::new()
        .height(Length::Fixed(68.0))
        .spacing(Spacing::MD)
        .padding([Spacing::SM, Spacing::LG])
        .align_y(Vertical::Center)
        .push(
            button(icons::icon(
                if is_this_context_playing {
                    IconId::Pause
                } else {
                    IconId::Play
                },
                IconSize::HERO,
                p.text_on_accent,
            ))
            .width(Length::Fixed(52.0))
            .height(Length::Fixed(52.0))
            .style(tokens::primary_accent_button(p))
            .on_press(play_action),
        )
        .push(
            button(icons::icon(
                IconId::Shuffle,
                IconSize::LG,
                if state.playback.shuffle {
                    p.accent_primary
                } else {
                    p.text_secondary
                },
            ))
            .padding(Spacing::SM)
            .style(tokens::ghost_icon_button(p))
            .on_press(UiMessage::ToggleShuffle),
        );

    if spec.show_filter {
        toolbar = toolbar.push(Space::new().width(Length::Fill));
        toolbar = toolbar.push(
            text_input("Filter in list...", &state.table_filter_query)
                .id(table_filter_input_id())
                .on_input(UiMessage::TableFilterChanged)
                .padding([Spacing::XS + 2.0, Spacing::MD])
                .size(Typography::BODY_SECONDARY.size)
                .width(Length::Fixed(220.0))
                .style(tokens::dark_text_input(p)),
        );
        if !state.table_filter_query.is_empty() {
            toolbar = toolbar.push(
                Typography::text(
                    format!("{} / {}", state.filtered_row_indices.len(), rows.len()),
                    Typography::MONO_TIMESTAMP,
                )
                .color(p.text_muted),
            );
            toolbar = toolbar.push(
                button(icons::icon(IconId::X, IconSize::SM, p.text_secondary))
                    .padding(Spacing::XS)
                    .style(tokens::ghost_icon_button(p))
                    .on_press(UiMessage::TableFilterChanged(String::new())),
            );
        }
    }

    column![hero_card, toolbar].width(Length::Fill).into()
}

fn sticky_header_overlay<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
    title: &'a str,
    artwork_url: Option<&'a str>,
    is_liked_songs: bool,
    total_tracks: u32,
    context_uri: Option<String>,
) -> Option<Element<'a, UiMessage>> {
    if state.main_scroll_y < STICKY_HERO_THRESHOLD_Y {
        return None;
    }

    let is_this_context_playing = context_uri.is_some()
        && state.playback.context_uri == context_uri
        && state.playback.is_playing;

    let play_msg = if is_this_context_playing {
        UiMessage::TogglePlayPause
    } else if let Some(ctx) = context_uri {
        UiMessage::PlayContext {
            context_uri: ctx,
            offset_index: Some(0),
        }
    } else {
        let rows = state.active_collection_rows();
        if rows.is_empty() {
            UiMessage::Noop
        } else {
            UiMessage::PlayTracks {
                tracks: rows.iter().map(|r| r.track.clone()).collect(),
                start_index: 0,
                context_uri: None,
            }
        }
    };

    let thumb: Element<'a, UiMessage> = if is_liked_songs {
        container(icons::icon(
            IconId::HeartFilled,
            IconSize::MD,
            p.accent_primary,
        ))
        .width(Length::Fixed(36.0))
        .height(Length::Fixed(36.0))
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
        .style(tokens::pill_accent_container(p))
        .into()
    } else {
        artwork_box(
            state,
            p,
            artwork_url,
            36.0,
            Radius::XS,
            IconId::Library,
            IconSize::SM,
        )
    };

    let bar = container(
        row![
            button(icons::icon(
                if is_this_context_playing {
                    IconId::Pause
                } else {
                    IconId::Play
                },
                IconSize::MD,
                p.text_on_accent,
            ))
            .width(Length::Fixed(38.0))
            .height(Length::Fixed(38.0))
            .style(tokens::primary_accent_button(p))
            .on_press(play_msg),
            thumb,
            Typography::text(title, Typography::TITLE_CARD)
                .color(p.text_primary)
                .wrapping(text::Wrapping::None)
                .width(Length::Fill),
            Typography::text(format!("{total_tracks} tracks"), Typography::MONO_TIMESTAMP)
                .color(p.text_muted),
        ]
        .spacing(Spacing::MD)
        .align_y(Vertical::Center),
    )
    .width(Length::Fill)
    .height(Length::Fixed(Layout::STICKY_HEADER_HEIGHT))
    .padding([0.0, Spacing::LG])
    .align_y(Vertical::Center)
    .style(tokens::sticky_header_container(p));

    Some(bar.into())
}

// ============================================================================
// 120fps Virtualized Track Table
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TableVariant {
    Playlist,
    LikedSongs,
    Album,
    Search,
}

#[allow(clippy::too_many_arguments)]
fn view_virtual_track_table<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
    rows: &'a [CachedTrackRow],
    total_expected: u32,
    variant: TableVariant,
    table_origin_y: f32,
    content_width: f32,
    viewport_height: f32,
    next_page_msg: Option<UiMessage>,
) -> Element<'a, UiMessage> {
    let show_album = variant != TableVariant::Album && content_width >= 760.0;
    let show_date_added = matches!(variant, TableVariant::Playlist | TableVariant::LikedSongs)
        && content_width >= 980.0;
    let show_row_art = variant != TableVariant::Album;

    let mut table = Column::new()
        .padding([0.0, Spacing::LG])
        .width(Length::Fill);

    // Table Header (36px)
    table = table.push(track_table_header(state, p, show_album, show_date_added));

    let filtering = !state.table_filter_query.trim().is_empty();
    let total_rows =
        if filtering || variant == TableVariant::Album || variant == TableVariant::Search {
            state.filtered_row_indices.len()
        } else {
            state
                .filtered_row_indices
                .len()
                .max(total_expected as usize)
        };

    if total_rows == 0 {
        let empty_msg = if filtering {
            "No tracks match your filter."
        } else {
            "No tracks loaded yet."
        };
        table = table.push(
            container(Typography::text(empty_msg, Typography::BODY_SECONDARY).color(p.text_muted))
                .padding(Spacing::XL)
                .width(Length::Fill)
                .align_x(Horizontal::Center),
        );
        return table.into();
    }

    let slice = compute_visible_slice(
        total_rows,
        state.main_scroll_y,
        table_origin_y + TABLE_HEADER_HEIGHT,
        viewport_height,
    );

    if slice.top_spacer_px > 0.0 {
        table = table.push(Space::new().height(Length::Fixed(slice.top_spacer_px)));
    }

    for pos in slice.start_idx..slice.end_idx {
        if let Some(&raw_idx) = state.filtered_row_indices.get(pos)
            && let Some(cached_row) = rows.get(raw_idx)
        {
            table = table.push(track_row_widget(
                state,
                p,
                pos,
                cached_row,
                show_album,
                show_date_added,
                show_row_art,
                content_width,
            ));
        } else {
            table = table.push(track_row_skeleton(p, show_album, show_date_added));
        }
    }

    if slice.bottom_spacer_px > 0.0 {
        table = table.push(Space::new().height(Length::Fixed(slice.bottom_spacer_px)));
    }

    if let Some(msg) = next_page_msg {
        table = table.push(
            container(
                button(
                    Typography::text(
                        format!("Load more tracks ({} / {})", rows.len(), total_expected),
                        Typography::CAPTION,
                    )
                    .color(p.text_primary),
                )
                .padding([Spacing::SM, Spacing::BASE])
                .style(tokens::secondary_button(p))
                .on_press(msg),
            )
            .padding([Spacing::MD, 0.0])
            .width(Length::Fill)
            .align_x(Horizontal::Center),
        );
    }

    table.into()
}

fn track_table_header<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
    show_album: bool,
    show_date_added: bool,
) -> Element<'a, UiMessage> {
    let sort_cell = |label: &'a str, col: TrackSortColumn| -> Element<'a, UiMessage> {
        let active = state.sort_column == col;
        let color = if active {
            p.accent_primary
        } else {
            p.text_muted
        };
        let mut r = Row::new()
            .spacing(Spacing::XS)
            .align_y(Vertical::Center)
            .push(Typography::text(label, Typography::MICRO).color(color));
        if active {
            let icon_id = match state.sort_direction {
                SortDirection::Asc => IconId::ChevronDown,
                SortDirection::Desc => IconId::ChevronRight,
            };
            r = r.push(icons::icon(icon_id, IconSize::XS, p.accent_primary));
        }
        button(r)
            .padding([Spacing::XS, 0.0])
            .style(tokens::ghost_icon_button(p))
            .on_press(UiMessage::ToggleTableSort(col))
            .into()
    };

    let mut header = Row::new()
        .height(Length::Fixed(TABLE_HEADER_HEIGHT))
        .padding([0.0, Spacing::SM])
        .spacing(Spacing::MD)
        .align_y(Vertical::Center)
        .push(
            container(Typography::text("#", Typography::MICRO).color(p.text_muted))
                .width(Length::Fixed(44.0))
                .align_x(Horizontal::Center),
        )
        .push(container(sort_cell("TITLE", TrackSortColumn::Title)).width(Length::FillPortion(5)));

    if show_album {
        header = header.push(
            container(sort_cell("ALBUM", TrackSortColumn::Album)).width(Length::FillPortion(3)),
        );
    }

    if show_date_added {
        header = header.push(
            container(sort_cell("DATE ADDED", TrackSortColumn::DateAdded))
                .width(Length::Fixed(120.0)),
        );
    }

    header = header
        .push(Space::new().width(Length::Fixed(36.0)))
        .push(
            container(sort_cell("TIME", TrackSortColumn::Duration))
                .width(Length::Fixed(64.0))
                .align_x(Horizontal::Right),
        )
        .push(Space::new().width(Length::Fixed(36.0)));

    container(header)
        .width(Length::Fill)
        .style(move |_theme| container::Style {
            border: Border {
                color: p.border_default,
                width: 1.0,
                radius: iced::border::Radius::default(),
            },
            ..Default::default()
        })
        .into()
}

#[allow(clippy::too_many_arguments)]
fn track_row_widget<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
    pos: usize,
    cached: &'a CachedTrackRow,
    show_album: bool,
    show_date_added: bool,
    show_row_art: bool,
    _content_width: f32,
) -> Element<'a, UiMessage> {
    let track = &cached.track;
    let is_hovered = state.hovered_row == Some(pos);
    let is_selected = state.selected_row_indices.contains(&pos);
    let is_playing_track = state
        .playback
        .current_track
        .as_ref()
        .is_some_and(|t| t.id == track.id);
    let is_saved = state.saved_track_ids.contains(&track.id);

    // Fixed 44px index / play / waveform slot (zero reflow)
    let index_slot: Element<'a, UiMessage> = if is_hovered && track.is_playable {
        let icon_id = if is_playing_track && state.playback.is_playing {
            IconId::Pause
        } else {
            IconId::Play
        };
        let msg = if is_playing_track {
            UiMessage::TogglePlayPause
        } else {
            UiMessage::RowDoubleClick(pos)
        };
        button(icons::icon(icon_id, IconSize::SM, p.text_primary))
            .width(Length::Fixed(32.0))
            .height(Length::Fixed(32.0))
            .style(tokens::ghost_icon_button(p))
            .on_press(msg)
            .into()
    } else if is_playing_track {
        if state.playback.is_playing {
            equalizer_bars(p, state.anim.ambient_phase, state.settings.reduced_motion)
        } else {
            icons::icon(IconId::Waveform, IconSize::SM, p.accent_primary).into()
        }
    } else {
        Typography::text(&cached.index_label, Typography::MONO_TIMESTAMP)
            .color(if track.is_playable {
                p.text_muted
            } else {
                p.text_disabled
            })
            .into()
    };

    // Title + Artists (+ optional 36px thumbnail)
    let title_color = if !track.is_playable {
        p.text_disabled
    } else if is_playing_track {
        p.accent_primary
    } else {
        p.text_primary
    };

    let mut artist_line = Row::new().spacing(Spacing::XS).align_y(Vertical::Center);
    if track.explicit {
        artist_line = artist_line.push(
            container(Typography::text("E", Typography::MICRO).color(p.text_secondary))
                .padding([0.0, Spacing::XS])
                .style(tokens::badge_hud_container(p)),
        );
    }
    artist_line = artist_line.push(
        Typography::text(&cached.artists_label, Typography::CAPTION)
            .color(p.text_secondary)
            .wrapping(text::Wrapping::None),
    );

    let title_stack = column![
        Typography::text(&track.name, Typography::BODY_PRIMARY)
            .color(title_color)
            .wrapping(text::Wrapping::None),
        artist_line,
    ]
    .spacing(Spacing::XXS)
    .width(Length::Fill)
    .clip(true);

    let mut title_cell = Row::new()
        .spacing(Spacing::MD)
        .align_y(Vertical::Center)
        .width(Length::FillPortion(5))
        .clip(true);
    if show_row_art {
        title_cell = title_cell.push(artwork_box(
            state,
            p,
            track.artwork_url(),
            36.0,
            Radius::XS,
            IconId::Waveform,
            IconSize::SM,
        ));
    }
    title_cell = title_cell.push(title_stack);

    let mut row_content = Row::new()
        .height(Length::Fixed(Layout::TRACK_ROW_HEIGHT))
        .padding([0.0, Spacing::SM])
        .spacing(Spacing::MD)
        .align_y(Vertical::Center)
        .push(
            container(index_slot)
                .width(Length::Fixed(44.0))
                .align_x(Horizontal::Center)
                .align_y(Vertical::Center),
        )
        .push(title_cell);

    if show_album {
        row_content = row_content.push(
            container(
                Typography::text(&cached.album_label, Typography::BODY_SECONDARY)
                    .color(p.text_secondary)
                    .wrapping(text::Wrapping::None),
            )
            .width(Length::FillPortion(3))
            .clip(true),
        );
    }

    if show_date_added {
        row_content = row_content.push(
            container(
                Typography::text(&cached.added_at_label, Typography::BODY_SECONDARY)
                    .color(p.text_muted)
                    .wrapping(text::Wrapping::None),
            )
            .width(Length::Fixed(120.0))
            .clip(true),
        );
    }

    // Fixed 36px Heart slot (never shifts layout)
    let heart_slot: Element<'a, UiMessage> = if is_saved || is_hovered {
        button(icons::icon(
            if is_saved {
                IconId::HeartFilled
            } else {
                IconId::HeartOutline
            },
            IconSize::SM,
            if is_saved {
                p.accent_primary
            } else {
                p.text_secondary
            },
        ))
        .width(Length::Fixed(32.0))
        .height(Length::Fixed(32.0))
        .style(tokens::ghost_icon_button(p))
        .on_press(UiMessage::ToggleTrackSaved(track.id.clone()))
        .into()
    } else {
        Space::new().width(Length::Fixed(32.0)).into()
    };

    // Fixed 36px More Context slot
    let more_slot: Element<'a, UiMessage> = if is_hovered || is_selected {
        button(icons::icon(
            IconId::MoreHorizontal,
            IconSize::SM,
            p.text_secondary,
        ))
        .width(Length::Fixed(32.0))
        .height(Length::Fixed(32.0))
        .style(tokens::ghost_icon_button(p))
        .on_press(UiMessage::OpenContextMenu(ContextMenuState {
            x: 0.0,
            y: 0.0,
            target: ContextMenuTarget::Track(track.clone()),
        }))
        .into()
    } else {
        Space::new().width(Length::Fixed(32.0)).into()
    };

    row_content = row_content
        .push(
            container(heart_slot)
                .width(Length::Fixed(36.0))
                .align_x(Horizontal::Center),
        )
        .push(
            container(
                Typography::text(&cached.duration_label, Typography::MONO_TIMESTAMP)
                    .color(p.text_secondary),
            )
            .width(Length::Fixed(64.0))
            .align_x(Horizontal::Right),
        )
        .push(
            container(more_slot)
                .width(Length::Fixed(36.0))
                .align_x(Horizontal::Center),
        );

    let row_bg = container(row_content)
        .width(Length::Fill)
        .height(Length::Fixed(Layout::TRACK_ROW_HEIGHT))
        .style(move |_theme| {
            let (bg, border_color) = if is_selected {
                (
                    Some(Background::Color(p.accent_soft)),
                    Color {
                        a: 0.28,
                        ..p.accent_primary
                    },
                )
            } else if is_hovered {
                (Some(Background::Color(p.bg_hover)), Color::TRANSPARENT)
            } else if is_playing_track {
                (Some(Background::Color(p.bg_active)), p.border_subtle)
            } else {
                (None, Color::TRANSPARENT)
            };

            container::Style {
                background: bg,
                text_color: Some(p.text_primary),
                border: Radius::border(border_color, 1.0, Radius::SM),
                shadow: Elevation::NONE,
                snap: true,
            }
        });

    mouse_area(row_bg)
        .on_enter(UiMessage::RowHover(Some(pos)))
        .on_exit(UiMessage::RowHover(None))
        .on_press(UiMessage::RowClick {
            index: pos,
            shift: false,
            ctrl: false,
        })
        .on_right_press(UiMessage::OpenContextMenu(ContextMenuState {
            x: 0.0,
            y: 0.0,
            target: ContextMenuTarget::Track(track.clone()),
        }))
        .into()
}

fn equalizer_bars<'a>(
    p: &'static ThemePalette,
    phase: f32,
    reduced_motion: bool,
) -> Element<'a, UiMessage> {
    let [h1, h2, h3] = tokens::equalizer_bar_heights(phase, reduced_motion);

    let bar = |h: f32| {
        container(
            Space::new()
                .width(Length::Fixed(2.5))
                .height(Length::Fixed(h)),
        )
        .style(move |_theme| container::Style {
            background: Some(Background::Color(p.accent_primary)),
            border: Radius::border(Color::TRANSPARENT, 0.0, Radius::PILL),
            ..Default::default()
        })
    };

    row![bar(h1), bar(h2), bar(h3)]
        .spacing(2.0)
        .height(Length::Fixed(16.0))
        .align_y(Vertical::Bottom)
        .into()
}

fn track_row_skeleton<'a>(
    p: &'static ThemePalette,
    show_album: bool,
    show_date_added: bool,
) -> Element<'a, UiMessage> {
    let mut r = Row::new()
        .height(Length::Fixed(Layout::TRACK_ROW_HEIGHT))
        .padding([0.0, Spacing::SM])
        .spacing(Spacing::MD)
        .align_y(Vertical::Center)
        .push(Space::new().width(Length::Fixed(44.0)))
        .push(
            row![
                container(
                    Space::new()
                        .width(Length::Fixed(36.0))
                        .height(Length::Fixed(36.0))
                )
                .style(tokens::artwork_placeholder_container(p, Radius::XS)),
                column![
                    container(
                        Space::new()
                            .width(Length::Fixed(170.0))
                            .height(Length::Fixed(12.0))
                    )
                    .style(tokens::artwork_placeholder_container(p, Radius::XS)),
                    container(
                        Space::new()
                            .width(Length::Fixed(105.0))
                            .height(Length::Fixed(10.0))
                    )
                    .style(tokens::artwork_placeholder_container(p, Radius::XS)),
                ]
                .spacing(Spacing::XS),
            ]
            .spacing(Spacing::MD)
            .width(Length::FillPortion(5))
            .align_y(Vertical::Center),
        );

    if show_album {
        r = r.push(
            container(
                container(
                    Space::new()
                        .width(Length::Fixed(110.0))
                        .height(Length::Fixed(12.0)),
                )
                .style(tokens::artwork_placeholder_container(p, Radius::XS)),
            )
            .width(Length::FillPortion(3)),
        );
    }
    if show_date_added {
        r = r.push(Space::new().width(Length::Fixed(120.0)));
    }
    r = r
        .push(Space::new().width(Length::Fixed(36.0)))
        .push(Space::new().width(Length::Fixed(64.0)))
        .push(Space::new().width(Length::Fixed(36.0)));

    r.into()
}

// ============================================================================
// Artist Screen
// ============================================================================

fn view_artist<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
    entrance_top_inset: f32,
    artist_id: &'a str,
    content_width: f32,
) -> Element<'a, UiMessage> {
    let artist = state.active_artist.as_ref().filter(|a| a.id == artist_id);
    let name = artist.map_or("Loading Artist...", |a| a.name.as_str());
    let art_url = artist.and_then(|a| a.artwork_url());
    let tint = dominant_tint_for_url(state, p, art_url);
    let followers = artist
        .and_then(|a| a.followers)
        .map_or_else(String::new, |f| format!("{f} followers"));

    let mut meta = Column::new()
        .spacing(Spacing::SM)
        .push(Typography::text("ARTIST", Typography::MICRO).color(p.text_secondary))
        .push(Typography::text(name, Typography::DISPLAY_HERO).color(p.text_primary));

    if !followers.is_empty() {
        meta = meta
            .push(Typography::text(followers, Typography::MONO_TIMESTAMP).color(p.text_secondary));
    }

    if let Some(a) = artist
        && !a.genres.is_empty()
    {
        let mut genre_row = Row::new().spacing(Spacing::XS);
        for g in a.genres.iter().take(3) {
            genre_row = genre_row.push(
                container(Typography::text(g, Typography::CAPTION).color(p.text_secondary))
                    .padding([Spacing::XXS + 1.0, Spacing::SM])
                    .style(tokens::pill_neutral_container(p)),
            );
        }
        meta = meta.push(genre_row);
    }

    let hero = container(
        row![
            artwork_box(
                state,
                p,
                art_url,
                176.0,
                Radius::PILL,
                IconId::User,
                IconSize::HERO,
            ),
            meta,
        ]
        .spacing(Spacing::LG)
        .align_y(Vertical::Center),
    )
    .padding(Padding {
        top: Spacing::XL,
        right: Spacing::LG,
        bottom: Spacing::LG,
        left: Spacing::LG,
    })
    .width(Length::Fill)
    .height(Length::Fixed(ARTIST_HERO_HEIGHT))
    .style(hero_gradient_style(p, tint));

    let top_tracks_vec: Vec<Track> = state
        .active_artist_top_rows
        .iter()
        .map(|r| r.track.clone())
        .collect();
    let play_artist_msg = if top_tracks_vec.is_empty() {
        UiMessage::PlayContext {
            context_uri: format!("spotify:artist:{artist_id}"),
            offset_index: Some(0),
        }
    } else {
        UiMessage::PlayTracks {
            tracks: top_tracks_vec,
            start_index: 0,
            context_uri: Some(format!("spotify:artist:{artist_id}")),
        }
    };

    let toolbar = Row::new()
        .spacing(Spacing::MD)
        .padding([Spacing::SM, Spacing::LG])
        .align_y(Vertical::Center)
        .push(
            button(icons::icon(IconId::Play, IconSize::HERO, p.text_on_accent))
                .width(Length::Fixed(52.0))
                .height(Length::Fixed(52.0))
                .style(tokens::primary_accent_button(p))
                .on_press(play_artist_msg),
        )
        .push(
            button(icons::icon(
                IconId::Shuffle,
                IconSize::LG,
                if state.playback.shuffle {
                    p.accent_primary
                } else {
                    p.text_secondary
                },
            ))
            .padding(Spacing::SM)
            .style(tokens::ghost_icon_button(p))
            .on_press(UiMessage::ToggleShuffle),
        );

    let mut content = Column::new()
        .spacing(Spacing::LG)
        .padding(Padding {
            top: 0.0,
            right: 0.0,
            bottom: Spacing::XXL,
            left: 0.0,
        })
        .width(Length::Fill)
        .push(hero)
        .push(toolbar);

    // Popular Top Tracks (5 or 10)
    if !state.active_artist_top_rows.is_empty() {
        let visible_limit = if state.artist_show_all_popular { 10 } else { 5 };
        let mut popular = Column::new()
            .spacing(Spacing::XS)
            .padding([0.0, Spacing::LG])
            .push(Typography::text("Popular", Typography::TITLE_SECTION).color(p.text_primary));
        for (pos, cached_row) in state
            .active_artist_top_rows
            .iter()
            .take(visible_limit)
            .enumerate()
        {
            popular = popular.push(track_row_widget(
                state,
                p,
                pos,
                cached_row,
                false,
                false,
                true,
                content_width,
            ));
        }
        if state.active_artist_top_rows.len() > 5 {
            let label = if state.artist_show_all_popular {
                "Show less"
            } else {
                "See more"
            };
            popular = popular.push(
                button(Typography::text(label, Typography::CAPTION).color(p.text_secondary))
                    .padding([Spacing::XS, Spacing::SM])
                    .style(tokens::ghost_icon_button(p))
                    .on_press(UiMessage::ToggleArtistShowAllPopular),
            );
        }
        content = content.push(popular);
    }

    // Discography Grid
    if !state.active_artist_albums.is_empty() {
        let filter_pills = row![
            button(Typography::text("All", Typography::CAPTION))
                .padding([Spacing::XS + 2.0, Spacing::MD])
                .style(tokens::pill_filter_button(
                    p,
                    state.artist_discography_filter == DiscographyFilter::All
                ))
                .on_press(UiMessage::SetDiscographyFilter(DiscographyFilter::All)),
            button(Typography::text("Albums", Typography::CAPTION))
                .padding([Spacing::XS + 2.0, Spacing::MD])
                .style(tokens::pill_filter_button(
                    p,
                    state.artist_discography_filter == DiscographyFilter::Albums
                ))
                .on_press(UiMessage::SetDiscographyFilter(DiscographyFilter::Albums)),
            button(Typography::text("Singles & EPs", Typography::CAPTION))
                .padding([Spacing::XS + 2.0, Spacing::MD])
                .style(tokens::pill_filter_button(
                    p,
                    state.artist_discography_filter == DiscographyFilter::SinglesAndEps
                ))
                .on_press(UiMessage::SetDiscographyFilter(
                    DiscographyFilter::SinglesAndEps
                )),
        ]
        .spacing(Spacing::SM);

        let shelf_cols = grid_columns_for_width(content_width);
        let cards: Vec<Element<'a, UiMessage>> = state
            .active_artist_albums
            .iter()
            .filter(|album| matches_discography_filter(album, state.artist_discography_filter))
            .map(|album| album_shelf_card(state, p, album))
            .collect();

        let discography = Column::new()
            .spacing(Spacing::MD)
            .padding([0.0, Spacing::LG])
            .push(
                row![
                    Typography::text("Discography", Typography::TITLE_SECTION)
                        .color(p.text_primary)
                        .width(Length::Fill),
                    filter_pills,
                ]
                .align_y(Vertical::Center),
            )
            .push(render_grid(cards, shelf_cols, Spacing::BASE));
        content = content.push(discography);
    }

    let sticky = sticky_header_overlay(
        state,
        p,
        name,
        art_url,
        false,
        state.active_artist_top_rows.len() as u32,
        Some(format!("spotify:artist:{artist_id}")),
    );
    wrap_scrollable(p, entrance_top_inset, content.into(), sticky)
}

fn matches_discography_filter(album: &AlbumSummary, filter: DiscographyFilter) -> bool {
    let lower = album.name.to_ascii_lowercase();
    let looks_like_single_or_ep = lower.contains(" - single")
        || lower.contains("(single)")
        || lower.contains(" - ep")
        || lower.contains("(ep)");
    match filter {
        DiscographyFilter::All => true,
        DiscographyFilter::Albums => !looks_like_single_or_ep,
        DiscographyFilter::SinglesAndEps => looks_like_single_or_ep,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sourcetify_core::ThemeId;

    #[test]
    fn visible_slice_handles_ten_thousand_rows_in_constant_window() {
        let slice = compute_visible_slice(10_000, 52.0 * 500.0, 0.0, 800.0);
        assert_eq!(slice.start_idx, 500 - Layout::VIRTUAL_OVERSCAN_ROWS);
        assert!(slice.end_idx - slice.start_idx <= 32);
        assert!(
            (slice.top_spacer_px - slice.start_idx as f32 * Layout::TRACK_ROW_HEIGHT).abs() < 0.01
        );
        assert!(
            (slice.bottom_spacer_px - (10_000 - slice.end_idx) as f32 * Layout::TRACK_ROW_HEIGHT)
                .abs()
                < 0.01
        );
    }

    #[test]
    fn visible_slice_empty_collection_is_zero() {
        let slice = compute_visible_slice(0, 400.0, 200.0, 800.0);
        assert_eq!(slice.start_idx, 0);
        assert_eq!(slice.end_idx, 0);
        assert_eq!(slice.top_spacer_px, 0.0);
        assert_eq!(slice.bottom_spacer_px, 0.0);
    }

    #[test]
    fn responsive_grid_columns_clamp_between_two_and_six() {
        assert_eq!(grid_columns_for_width(400.0), 2);
        assert!(grid_columns_for_width(1200.0) >= 4);
        assert_eq!(grid_columns_for_width(2400.0), 6);
    }

    #[test]
    fn dominant_tint_respects_dark_and_light_themes() {
        let mut state = UiState::default();
        let dark = themes::palette(ThemeId::ObsidianEmerald);
        let light = themes::palette(ThemeId::DaylightCrisp);

        assert_eq!(dominant_tint_for_url(&state, dark, None), dark.bg_elevated);
        assert_eq!(
            dominant_tint_for_url(&state, light, None),
            light.bg_elevated
        );

        let url = String::from("https://example.com/art.jpg");
        state
            .artwork
            .insert(url.clone(), Vec::new().into(), Some([255, 40, 40]), true);

        let dark_tint = dominant_tint_for_url(&state, dark, Some(&url));
        let light_tint = dominant_tint_for_url(&state, light, Some(&url));
        assert!(tokens::relative_luminance(light_tint) > tokens::relative_luminance(dark_tint));
    }

    #[test]
    fn view_transition_top_inset_settles_and_respects_reduced_motion() {
        assert!((view_transition_top_inset(0.0, false) - VIEW_ENTRANCE_SLIDE_PX).abs() < 0.001);
        assert!((view_transition_top_inset(1.0, false)).abs() < 0.001);
        assert_eq!(view_transition_top_inset(0.0, true), 0.0);
    }
}
