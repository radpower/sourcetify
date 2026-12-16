//! Desktop shell chrome, custom Windows 11 titlebar, 120Hz spring-animated sidebar,
//! responsive main viewport slot, and 120Hz spring-animated right drawer (`iced 0.14`).
//!
//! Aligned with `docs/design/01-tokens-and-theme.md`, `docs/design/02-shell-and-navigation.md`,
//! and Phase 4 themeability + 120Hz springs.

use iced::alignment::{Horizontal, Vertical};
use iced::widget::{
    Space, button, column, container, image, mouse_area, row, scrollable, stack, text, text_input,
};
use iced::{Background, Border, Color, ContentFit, Element, Length, Padding};
use sourcetify_core::{AudioBackendKind, Playlist, UpdateStatus};

use crate::icons::{self, IconId, IconSize};
use crate::state::{
    ActiveModal, ContextMenuState, ContextMenuTarget, LibraryFilter, RightDrawerTab, Route,
    UiMessage, UiState, format_duration_mm_ss, sidebar_scrollable_id,
};
use crate::themes;
use crate::tokens::{self, Elevation, Layout, Radius, Spacing, ThemePalette, Typography};

/// Compact breakpoint threshold matching `docs/design/02-shell-and-navigation.md`.
const COMPACT_BREAKPOINT_WIDTH: f32 = 1120.0;
const WIDE_BREAKPOINT_WIDTH: f32 = 1440.0;
const SIDEBAR_TEXT_SNAP_WIDTH: f32 = 180.0;
const DRAWER_COMPACT_ROW_HEIGHT: f32 = 48.0;

/// Renders the complete 4-region Sourcetify desktop shell wrapping `main_content` and `player_bar`.
#[must_use]
pub fn view_shell<'a>(
    state: &'a UiState,
    main_content: Element<'a, UiMessage>,
    player_bar: Element<'a, UiMessage>,
) -> Element<'a, UiMessage> {
    let p = themes::palette(state.settings.theme);
    let is_compact = state.window_width < COMPACT_BREAKPOINT_WIDTH;

    let titlebar = view_titlebar(state, p, is_compact);
    let sidebar_w = state.anim.sidebar_width.value.clamp(
        Layout::SIDEBAR_WIDTH_COLLAPSED,
        Layout::SIDEBAR_WIDTH_EXPANDED,
    );
    let sidebar = view_sidebar(state, p, sidebar_w);

    let main_viewport = container(main_content)
        .width(Length::Fill)
        .height(Length::Fill)
        .clip(true)
        .style(tokens::canvas_container(p));

    let drawer_w = state
        .anim
        .right_drawer_width
        .value
        .clamp(0.0, Layout::RIGHT_DRAWER_WIDTH);
    let drawer_visible = drawer_w > 1.0;

    let middle_base: Element<'a, UiMessage> = if drawer_visible && !is_compact {
        let drawer = view_right_drawer(state, p, drawer_w, false);
        row![
            sidebar,
            hairline_vertical(p),
            main_viewport,
            hairline_vertical(p),
            drawer,
        ]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    } else {
        row![sidebar, hairline_vertical(p), main_viewport]
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    };

    let middle_region: Element<'a, UiMessage> = if drawer_visible && is_compact {
        let drawer_overlay = row![
            Space::new().width(Length::Fill),
            view_right_drawer(state, p, drawer_w, true),
        ]
        .width(Length::Fill)
        .height(Length::Fill);
        stack![middle_base, drawer_overlay]
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    } else {
        middle_base
    };

    let player_slot = container(player_bar)
        .width(Length::Fill)
        .height(Length::Fixed(Layout::PLAYER_BAR_HEIGHT))
        .clip(true)
        .style(tokens::surface_container(p));

    let shell_column = column![
        titlebar,
        hairline_horizontal(p),
        middle_region,
        hairline_horizontal(p),
        player_slot,
    ]
    .width(Length::Fill)
    .height(Length::Fill);

    container(shell_column)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(tokens::canvas_container(p))
        .into()
}

// ============================================================================
// Custom Windows 11 Titlebar
// ============================================================================

fn view_titlebar<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
    is_compact: bool,
) -> Element<'a, UiMessage> {
    let brand_icon = container(icons::icon(IconId::BrandLogo, 22.0, p.accent_primary))
        .width(Length::Fixed(24.0))
        .height(Length::Fixed(24.0))
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center);

    let mut brand_row = row![brand_icon]
        .spacing(Spacing::SM)
        .align_y(Vertical::Center);
    if !is_compact {
        brand_row = brand_row
            .push(Typography::text("Sourcetify", Typography::CAPTION).color(p.text_primary));
    }

    let brand_btn = button(brand_row)
        .padding([Spacing::XS, Spacing::SM])
        .style(tokens::ghost_icon_button(p))
        .on_press(UiMessage::Navigate(Route::Home));

    let can_back = !state.back_stack.is_empty();
    let can_forward = !state.forward_stack.is_empty();

    let back_btn = history_nav_button(p, IconId::ChevronLeft, can_back, UiMessage::GoBack);
    let forward_btn =
        history_nav_button(p, IconId::ChevronRight, can_forward, UiMessage::GoForward);

    let left_cluster = row![brand_btn, back_btn, forward_btn]
        .spacing(Spacing::XS)
        .align_y(Vertical::Center)
        .padding(Padding {
            top: 0.0,
            right: 0.0,
            bottom: 0.0,
            left: Spacing::SM,
        });

    let left_drag = titlebar_drag_spacer();
    let right_drag = titlebar_drag_spacer();

    let has_update_pill = matches!(
        state.update_status,
        UpdateStatus::Available(_) | UpdateStatus::ReadyToInstall { .. }
    );
    let trigger_width = if is_compact {
        if state.authenticated && !has_update_pill {
            240.0
        } else {
            200.0
        }
    } else if state.window_width >= WIDE_BREAKPOINT_WIDTH {
        420.0
    } else {
        340.0
    };

    let command_trigger = view_command_trigger(p, trigger_width);

    let mut right_items = row![].spacing(Spacing::SM).align_y(Vertical::Center);

    if let Some(update_pill) = view_update_pill(state, p) {
        right_items = right_items.push(update_pill);
    }

    if state.settings.show_fps_hud {
        let hud_pill = container(
            Typography::text(&state.fps.hud_label, Typography::MONO_HUD).color(p.accent_primary),
        )
        .padding([Spacing::XS, Spacing::SM])
        .style(tokens::badge_hud_container(p));
        right_items = right_items.push(hud_pill);
    }

    if !state.authenticated {
        let demo_pill = button(
            row![
                icons::icon(IconId::Waveform, IconSize::XS, p.text_primary),
                Typography::text("10k Demo", Typography::CAPTION).color(p.text_primary),
            ]
            .spacing(Spacing::XS)
            .align_y(Vertical::Center),
        )
        .height(Length::Fixed(28.0))
        .padding([0.0, Spacing::SM])
        .style(tokens::pill_filter_button(p, false))
        .on_press(UiMessage::LoadDemoLibrary);
        right_items = right_items.push(demo_pill);
    }

    right_items = right_items.push(view_account_pill(state, p)).push(
        button(icons::icon(
            IconId::Settings,
            IconSize::SM,
            p.text_secondary,
        ))
        .width(Length::Fixed(28.0))
        .height(Length::Fixed(28.0))
        .padding(Padding::new(6.0))
        .style(tokens::ghost_icon_button(p))
        .on_press(UiMessage::OpenModal(ActiveModal::Settings)),
    );

    let caption_controls = row![
        window_caption_button(p, IconId::WindowMinimize, false, UiMessage::WindowMinimize),
        window_caption_button(
            p,
            if state.is_maximized {
                IconId::WindowRestore
            } else {
                IconId::WindowMaximize
            },
            false,
            UiMessage::WindowToggleMaximize,
        ),
        window_caption_button(p, IconId::WindowClose, true, UiMessage::WindowClose),
    ]
    .align_y(Vertical::Center);

    let titlebar_row = row![
        left_cluster,
        left_drag,
        command_trigger,
        right_drag,
        right_items,
        caption_controls,
    ]
    .width(Length::Fill)
    .height(Length::Fixed(Layout::TITLEBAR_HEIGHT))
    .align_y(Vertical::Center);

    container(titlebar_row)
        .width(Length::Fill)
        .height(Length::Fixed(Layout::TITLEBAR_HEIGHT))
        .style(tokens::canvas_container(p))
        .into()
}

fn view_update_pill<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
) -> Option<Element<'a, UiMessage>> {
    let label = match &state.update_status {
        UpdateStatus::Available(info) => {
            format!("Update v{}", info.version.trim_start_matches(['v', 'V']))
        }
        UpdateStatus::ReadyToInstall { info, .. } => {
            format!("Restart v{}", info.version.trim_start_matches(['v', 'V']))
        }
        _ => return None,
    };

    Some(
        button(
            row![
                icons::icon(IconId::Download, IconSize::XS, p.accent_primary),
                Typography::text(label, Typography::CAPTION).color(p.accent_primary),
            ]
            .spacing(Spacing::XS)
            .align_y(Vertical::Center),
        )
        .height(Length::Fixed(28.0))
        .padding([0.0, Spacing::SM])
        .style(tokens::pill_filter_button(p, true))
        .on_press(UiMessage::OpenModal(ActiveModal::Settings))
        .into(),
    )
}

fn titlebar_drag_spacer<'a>() -> Element<'a, UiMessage> {
    mouse_area(
        Space::new()
            .width(Length::Fill)
            .height(Length::Fixed(Layout::TITLEBAR_HEIGHT)),
    )
    .on_press(UiMessage::WindowDrag)
    .on_double_click(UiMessage::WindowToggleMaximize)
    .into()
}

fn history_nav_button<'a>(
    p: &'static ThemePalette,
    icon_id: IconId,
    enabled: bool,
    msg: UiMessage,
) -> Element<'a, UiMessage> {
    let color = if enabled {
        p.text_primary
    } else {
        p.text_disabled
    };

    let mut btn = button(
        container(icons::icon(icon_id, IconSize::LG, color))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center),
    )
    .width(Length::Fixed(28.0))
    .height(Length::Fixed(28.0))
    .padding(0.0)
    .style(tokens::ghost_icon_button(p));

    if enabled {
        btn = btn.on_press(msg);
    }

    btn.into()
}

fn view_command_trigger<'a>(p: &'static ThemePalette, width: f32) -> Element<'a, UiMessage> {
    let keycap = container(Typography::text("Ctrl+K", Typography::MICRO).color(p.text_muted))
        .padding([Spacing::XXS, Spacing::XS])
        .style(tokens::badge_hud_container(p));

    let label = Typography::text(
        "Search songs, artists, or commands...",
        Typography::BODY_SECONDARY,
    )
    .color(p.text_muted)
    .wrapping(text::Wrapping::None);

    let inner = row![
        icons::icon(IconId::Search, IconSize::SM, p.text_muted),
        container(label).width(Length::Fill).clip(true),
        keycap,
    ]
    .spacing(Spacing::SM)
    .align_y(Vertical::Center)
    .width(Length::Fill);

    button(inner)
        .width(Length::Fixed(width))
        .height(Length::Fixed(28.0))
        .padding([0.0, Spacing::SM])
        .style(move |_theme, status| {
            let (bg, border_color) = match status {
                button::Status::Hovered | button::Status::Pressed => (p.bg_hover, p.border_strong),
                button::Status::Active | button::Status::Disabled => {
                    (p.bg_elevated, p.border_default)
                }
            };
            button::Style {
                background: Some(Background::Color(bg)),
                text_color: p.text_secondary,
                border: Radius::border(border_color, 1.0, Radius::PILL),
                shadow: Elevation::NONE,
                snap: true,
            }
        })
        .on_press(UiMessage::OpenModal(ActiveModal::CommandPalette))
        .into()
}

fn view_account_pill<'a>(state: &'a UiState, p: &'static ThemePalette) -> Element<'a, UiMessage> {
    if state.authenticated {
        let name = state
            .profile
            .as_ref()
            .and_then(|prof| prof.display_name.as_deref())
            .or_else(|| state.profile.as_ref().map(|prof| prof.id.as_str()))
            .unwrap_or("Account");

        let initial = name
            .chars()
            .next()
            .map(|c| c.to_ascii_uppercase().to_string())
            .unwrap_or_else(|| String::from("S"));

        let avatar =
            container(Typography::text(initial, Typography::MICRO).color(p.accent_primary))
                .width(Length::Fixed(20.0))
                .height(Length::Fixed(20.0))
                .align_x(Horizontal::Center)
                .align_y(Vertical::Center)
                .style(tokens::pill_accent_container(p));

        let content = row![
            avatar,
            container(
                Typography::text(name, Typography::CAPTION)
                    .color(p.text_primary)
                    .wrapping(text::Wrapping::None)
            )
            .max_width(110.0)
            .clip(true),
            icons::icon(IconId::ChevronDown, IconSize::XS, p.text_muted),
        ]
        .spacing(Spacing::XS)
        .align_y(Vertical::Center);

        button(content)
            .height(Length::Fixed(28.0))
            .padding([0.0, Spacing::SM])
            .style(tokens::pill_filter_button(p, false))
            .on_press(UiMessage::OpenModal(ActiveModal::Settings))
            .into()
    } else {
        let content = row![
            icons::icon(IconId::User, IconSize::XS, p.accent_primary),
            Typography::text("Sign In", Typography::CAPTION).color(p.accent_primary),
        ]
        .spacing(Spacing::XS)
        .align_y(Vertical::Center);

        button(content)
            .height(Length::Fixed(28.0))
            .padding([0.0, Spacing::MD])
            .style(tokens::pill_filter_button(p, true))
            .on_press(UiMessage::OpenModal(ActiveModal::Onboarding))
            .into()
    }
}

fn window_caption_button<'a>(
    p: &'static ThemePalette,
    icon_id: IconId,
    is_close: bool,
    msg: UiMessage,
) -> Element<'a, UiMessage> {
    button(
        container(icons::icon(icon_id, IconSize::SM, p.text_primary))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center),
    )
    .width(Length::Fixed(46.0))
    .height(Length::Fixed(Layout::TITLEBAR_HEIGHT))
    .padding(0.0)
    .style(tokens::window_control_button(p, is_close))
    .on_press(msg)
    .into()
}

// ============================================================================
// 120Hz Spring-Animated Left Sidebar & Windowed Virtual Playlist List
// ============================================================================

fn view_sidebar<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
    sidebar_w: f32,
) -> Element<'a, UiMessage> {
    if sidebar_w < SIDEBAR_TEXT_SNAP_WIDTH {
        view_sidebar_collapsed(state, p, sidebar_w)
    } else {
        view_sidebar_expanded(state, p, sidebar_w)
    }
}

fn view_sidebar_expanded<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
    sidebar_w: f32,
) -> Element<'a, UiMessage> {
    let primary_nav = column![
        sidebar_nav_row(
            p,
            IconId::Home,
            "Home",
            state.route == Route::Home,
            Route::Home,
        ),
        sidebar_nav_row(
            p,
            IconId::Search,
            "Search",
            state.route == Route::Search,
            Route::Search,
        ),
    ]
    .spacing(Spacing::XS)
    .padding(Padding::new(Spacing::SM));

    let library_header = row![
        icons::icon(IconId::Library, IconSize::MD, p.text_secondary),
        Typography::text("Your Library", Typography::TITLE_CARD).color(p.text_secondary),
        Space::new().width(Length::Fill),
        button(
            container(icons::icon(
                IconId::SidebarCollapse,
                IconSize::SM,
                p.text_secondary,
            ))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center),
        )
        .width(Length::Fixed(28.0))
        .height(Length::Fixed(28.0))
        .padding(0.0)
        .style(tokens::ghost_icon_button(p))
        .on_press(UiMessage::ToggleSidebar),
    ]
    .spacing(Spacing::SM)
    .align_y(Vertical::Center)
    .padding([Spacing::XS, Spacing::MD]);

    let filter_pills = row![
        sidebar_filter_chip(p, "All", LibraryFilter::All, state.sidebar_filter),
        sidebar_filter_chip(
            p,
            "Playlists",
            LibraryFilter::Playlists,
            state.sidebar_filter
        ),
        sidebar_filter_chip(p, "Pinned", LibraryFilter::Pinned, state.sidebar_filter),
    ]
    .spacing(Spacing::XS)
    .padding([Spacing::XS, Spacing::MD]);

    let filter_input = text_input("Filter playlists...", &state.sidebar_query)
        .on_input(UiMessage::SidebarQueryChanged)
        .size(Typography::BODY_SECONDARY.size)
        .font(Typography::BODY_SECONDARY.font)
        .padding([Spacing::XS, Spacing::SM])
        .style(tokens::dark_text_input(p));

    let mut filter_row = row![container(filter_input).width(Length::Fill)]
        .spacing(Spacing::XS)
        .align_y(Vertical::Center);
    if !state.sidebar_query.is_empty() {
        filter_row = filter_row.push(
            button(icons::icon(IconId::X, IconSize::XS, p.text_muted))
                .width(Length::Fixed(26.0))
                .height(Length::Fixed(26.0))
                .padding(5.0)
                .style(tokens::ghost_icon_button(p))
                .on_press(UiMessage::SidebarQueryChanged(String::new())),
        );
    }

    let filter_box = container(filter_row).padding([Spacing::XS, Spacing::MD]);

    let playlist_list = view_virtual_playlist_list(state, p, false);

    // Fix inner layout width to SIDEBAR_WIDTH_EXPANDED while clipping to animated `sidebar_w`
    // so text never wraps/reflows frame-by-frame during 120Hz collapse/expand springs.
    let sidebar_col = column![
        primary_nav,
        hairline_horizontal(p),
        library_header,
        filter_pills,
        filter_box,
        playlist_list,
    ]
    .width(Length::Fixed(Layout::SIDEBAR_WIDTH_EXPANDED))
    .height(Length::Fill);

    container(sidebar_col)
        .width(Length::Fixed(sidebar_w))
        .height(Length::Fill)
        .clip(true)
        .style(tokens::surface_container(p))
        .into()
}

fn view_sidebar_collapsed<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
    sidebar_w: f32,
) -> Element<'a, UiMessage> {
    let home_btn = collapsed_icon_tile(
        p,
        IconId::Home,
        state.route == Route::Home,
        UiMessage::Navigate(Route::Home),
    );
    let search_btn = collapsed_icon_tile(
        p,
        IconId::Search,
        state.route == Route::Search,
        UiMessage::Navigate(Route::Search),
    );
    let expand_btn = collapsed_icon_tile(p, IconId::SidebarExpand, false, UiMessage::ToggleSidebar);

    let top_controls = column![home_btn, search_btn, hairline_horizontal(p), expand_btn]
        .spacing(Spacing::XS)
        .padding(Padding::new(Spacing::SM))
        .align_x(Horizontal::Center);

    let playlist_rail = view_virtual_playlist_list(state, p, true);

    let col = column![top_controls, hairline_horizontal(p), playlist_rail]
        .width(Length::Fixed(Layout::SIDEBAR_WIDTH_COLLAPSED))
        .height(Length::Fill)
        .align_x(Horizontal::Center);

    container(col)
        .width(Length::Fixed(sidebar_w))
        .height(Length::Fill)
        .clip(true)
        .style(tokens::surface_container(p))
        .into()
}

fn sidebar_nav_row<'a>(
    p: &'static ThemePalette,
    icon_id: IconId,
    label: &'a str,
    active: bool,
    route: Route,
) -> Element<'a, UiMessage> {
    let fg = if active {
        p.text_primary
    } else {
        p.text_secondary
    };

    let indicator_color = if active {
        p.accent_primary
    } else {
        Color::TRANSPARENT
    };

    let indicator = container(Space::new())
        .width(Length::Fixed(3.0))
        .height(Length::Fixed(18.0))
        .style(move |_| container::Style {
            background: Some(Background::Color(indicator_color)),
            border: Radius::border(Color::TRANSPARENT, 0.0, Radius::PILL),
            shadow: Elevation::NONE,
            ..Default::default()
        });

    let content = row![
        indicator,
        icons::icon(icon_id, IconSize::MD, fg),
        Typography::text(label, Typography::BODY_PRIMARY).color(fg),
    ]
    .spacing(Spacing::MD)
    .align_y(Vertical::Center);

    button(content)
        .width(Length::Fill)
        .height(Length::Fixed(38.0))
        .padding([0.0, Spacing::SM])
        .style(tokens::nav_item_button(p, active))
        .on_press(UiMessage::Navigate(route))
        .into()
}

fn collapsed_icon_tile<'a>(
    p: &'static ThemePalette,
    icon_id: IconId,
    active: bool,
    msg: UiMessage,
) -> Element<'a, UiMessage> {
    let fg = if active {
        p.accent_primary
    } else {
        p.text_secondary
    };

    button(
        container(icons::icon(icon_id, IconSize::MD, fg))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center),
    )
    .width(Length::Fixed(44.0))
    .height(Length::Fixed(44.0))
    .padding(0.0)
    .style(tokens::nav_item_button(p, active))
    .on_press(msg)
    .into()
}

fn sidebar_filter_chip<'a>(
    p: &'static ThemePalette,
    label: &'a str,
    filter: LibraryFilter,
    active_filter: LibraryFilter,
) -> Element<'a, UiMessage> {
    let active = filter == active_filter;
    button(Typography::text(label, Typography::CAPTION))
        .height(Length::Fixed(26.0))
        .padding([0.0, Spacing::SM])
        .style(tokens::pill_filter_button(p, active))
        .on_press(UiMessage::SetLibraryFilter(filter))
        .into()
}

enum SidebarRowItem<'a> {
    LikedSongs,
    Playlist {
        playlist: &'a Playlist,
        pinned: bool,
    },
}

fn view_virtual_playlist_list<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
    collapsed: bool,
) -> Element<'a, UiMessage> {
    let query = state.sidebar_query.trim().to_ascii_lowercase();
    let pinned_ids = &state.settings.pinned_playlist_ids;

    let mut rows: Vec<SidebarRowItem<'_>> = Vec::with_capacity(state.playlists.len() + 1);

    let liked_matches_filter = matches!(
        state.sidebar_filter,
        LibraryFilter::All | LibraryFilter::Pinned
    );
    let liked_matches_query = query.is_empty() || "liked songs".contains(&query);
    if liked_matches_filter && liked_matches_query {
        rows.push(SidebarRowItem::LikedSongs);
    }

    let mut pinned_playlists: Vec<&Playlist> = Vec::new();
    let mut unpinned_playlists: Vec<&Playlist> = Vec::new();

    for pl in &state.playlists {
        let is_pinned = pinned_ids.iter().any(|id| id == &pl.id);
        if state.sidebar_filter == LibraryFilter::Pinned && !is_pinned {
            continue;
        }
        if !query.is_empty() {
            let name_match = pl.name.to_ascii_lowercase().contains(&query);
            let owner_match = pl
                .owner_display_name
                .as_deref()
                .is_some_and(|o| o.to_ascii_lowercase().contains(&query));
            if !name_match && !owner_match {
                continue;
            }
        }
        if is_pinned {
            pinned_playlists.push(pl);
        } else {
            unpinned_playlists.push(pl);
        }
    }

    for pl in pinned_playlists {
        rows.push(SidebarRowItem::Playlist {
            playlist: pl,
            pinned: true,
        });
    }
    for pl in unpinned_playlists {
        rows.push(SidebarRowItem::Playlist {
            playlist: pl,
            pinned: false,
        });
    }

    if rows.is_empty() {
        return container(
            Typography::text(
                if collapsed {
                    "—"
                } else {
                    "No matching playlists"
                },
                Typography::CAPTION,
            )
            .color(p.text_muted),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Spacing::MD)
        .align_x(Horizontal::Center)
        .into();
    }

    let row_h = Layout::SIDEBAR_PLAYLIST_ROW_HEIGHT;
    let total_rows = rows.len();
    let estimated_list_h = (state.window_height
        - Layout::TITLEBAR_HEIGHT
        - Layout::PLAYER_BAR_HEIGHT
        - if collapsed { 150.0 } else { 220.0 })
    .max(200.0);

    let first_visible = (state.sidebar_scroll_y / row_h).floor().max(0.0) as usize;
    let visible_count = (estimated_list_h / row_h).ceil().max(1.0) as usize;
    let start = first_visible.saturating_sub(Layout::VIRTUAL_OVERSCAN_ROWS);
    let end = (first_visible + visible_count + Layout::VIRTUAL_OVERSCAN_ROWS).min(total_rows);

    let top_spacer_h = start as f32 * row_h;
    let bottom_spacer_h = total_rows.saturating_sub(end) as f32 * row_h;

    let mut list_col = column![].width(Length::Fill);
    if top_spacer_h > 0.0 {
        list_col = list_col.push(Space::new().height(Length::Fixed(top_spacer_h)));
    }

    for item in &rows[start..end] {
        let row_widget = match item {
            SidebarRowItem::LikedSongs => view_liked_songs_sidebar_row(state, p, collapsed),
            SidebarRowItem::Playlist { playlist, pinned } => {
                view_playlist_sidebar_row(state, p, playlist, *pinned, collapsed)
            }
        };
        list_col = list_col.push(row_widget);
    }

    if bottom_spacer_h > 0.0 {
        list_col = list_col.push(Space::new().height(Length::Fixed(bottom_spacer_h)));
    }

    let padded_list = container(list_col)
        .width(Length::Fill)
        .padding([Spacing::XS, Spacing::SM]);

    scrollable(padded_list)
        .id(sidebar_scrollable_id())
        .width(Length::Fill)
        .height(Length::Fill)
        .direction(scrollable::Direction::Vertical(
            scrollable::Scrollbar::new()
                .width(Layout::SCROLLBAR_WIDTH)
                .scroller_width(Layout::SCROLLBAR_WIDTH),
        ))
        .style(tokens::thin_scrollable(p))
        .on_scroll(|vp| UiMessage::SidebarScrolled(vp.absolute_offset().y))
        .into()
}

fn view_liked_songs_sidebar_row<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
    collapsed: bool,
) -> Element<'a, UiMessage> {
    let active = state.route == Route::LikedSongs;
    let thumb = container(icons::icon(
        IconId::HeartFilled,
        IconSize::SM,
        p.accent_primary,
    ))
    .width(Length::Fixed(32.0))
    .height(Length::Fixed(32.0))
    .align_x(Horizontal::Center)
    .align_y(Vertical::Center)
    .style(tokens::pill_accent_container(p));

    if collapsed {
        return button(
            container(thumb)
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(Horizontal::Center)
                .align_y(Vertical::Center),
        )
        .width(Length::Fill)
        .height(Length::Fixed(Layout::SIDEBAR_PLAYLIST_ROW_HEIGHT))
        .padding(0.0)
        .style(tokens::nav_item_button(p, active))
        .on_press(UiMessage::Navigate(Route::LikedSongs))
        .into();
    }

    let subtitle = if state.liked_total > 0 {
        format!("Pinned · {} songs", state.liked_total)
    } else {
        String::from("Pinned Collection")
    };

    let meta = column![
        Typography::text("Liked Songs", Typography::BODY_SECONDARY)
            .color(if active {
                p.accent_primary
            } else {
                p.text_primary
            })
            .wrapping(text::Wrapping::None),
        Typography::text(subtitle, Typography::MICRO)
            .color(p.text_muted)
            .wrapping(text::Wrapping::None),
    ]
    .spacing(Spacing::XXS);

    let content = row![
        thumb,
        container(meta).width(Length::Fill).clip(true),
        icons::icon(IconId::Pin, IconSize::XS, p.accent_primary),
    ]
    .spacing(Spacing::SM)
    .align_y(Vertical::Center);

    button(content)
        .width(Length::Fill)
        .height(Length::Fixed(Layout::SIDEBAR_PLAYLIST_ROW_HEIGHT))
        .padding([Spacing::XS, Spacing::SM])
        .style(tokens::nav_item_button(p, active))
        .on_press(UiMessage::Navigate(Route::LikedSongs))
        .into()
}

fn view_playlist_sidebar_row<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
    playlist: &'a Playlist,
    pinned: bool,
    collapsed: bool,
) -> Element<'a, UiMessage> {
    let active = matches!(&state.route, Route::Playlist(id) if id == &playlist.id);
    let is_playing_context = state
        .playback
        .context_uri
        .as_deref()
        .is_some_and(|uri| uri == playlist.uri);

    let thumb: Element<'a, UiMessage> = match playlist
        .artwork_url()
        .and_then(|url| state.artwork.get(url))
    {
        Some(entry) => container(
            image(entry.handle.clone())
                .width(Length::Fixed(32.0))
                .height(Length::Fixed(32.0))
                .content_fit(ContentFit::Cover),
        )
        .width(Length::Fixed(32.0))
        .height(Length::Fixed(32.0))
        .clip(true)
        .style(tokens::artwork_placeholder_container(p, Radius::XS))
        .into(),
        None => container(icons::icon(IconId::Library, IconSize::XS, p.text_muted))
            .width(Length::Fixed(32.0))
            .height(Length::Fixed(32.0))
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center)
            .style(tokens::artwork_placeholder_container(p, Radius::XS))
            .into(),
    };

    if collapsed {
        return button(
            container(thumb)
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(Horizontal::Center)
                .align_y(Vertical::Center),
        )
        .width(Length::Fill)
        .height(Length::Fixed(Layout::SIDEBAR_PLAYLIST_ROW_HEIGHT))
        .padding(0.0)
        .style(tokens::nav_item_button(p, active))
        .on_press(UiMessage::Navigate(Route::Playlist(playlist.id.clone())))
        .into();
    }

    let owner = playlist
        .owner_display_name
        .as_deref()
        .unwrap_or(&playlist.owner_id);
    let subtitle = format!("Playlist · {owner}");

    let title_color = if is_playing_context || active {
        p.accent_primary
    } else {
        p.text_primary
    };

    let meta = column![
        Typography::text(&playlist.name, Typography::BODY_SECONDARY)
            .color(title_color)
            .wrapping(text::Wrapping::None),
        Typography::text(subtitle, Typography::MICRO)
            .color(p.text_muted)
            .wrapping(text::Wrapping::None),
    ]
    .spacing(Spacing::XXS);

    let mut row_items = row![thumb, container(meta).width(Length::Fill).clip(true)]
        .spacing(Spacing::SM)
        .align_y(Vertical::Center);

    if is_playing_context {
        row_items = row_items.push(icons::icon(
            IconId::Waveform,
            IconSize::XS,
            p.accent_primary,
        ));
    }

    let pin_color = if pinned {
        p.accent_primary
    } else {
        p.text_muted
    };
    let pin_btn = button(icons::icon(IconId::Pin, IconSize::XS, pin_color))
        .width(Length::Fixed(24.0))
        .height(Length::Fixed(24.0))
        .padding(5.0)
        .style(tokens::ghost_icon_button(p))
        .on_press(UiMessage::TogglePinPlaylist(playlist.id.clone()));

    row_items = row_items.push(pin_btn);

    let main_btn = button(row_items)
        .width(Length::Fill)
        .height(Length::Fixed(Layout::SIDEBAR_PLAYLIST_ROW_HEIGHT))
        .padding([Spacing::XS, Spacing::SM])
        .style(tokens::nav_item_button(p, active))
        .on_press(UiMessage::Navigate(Route::Playlist(playlist.id.clone())));

    mouse_area(main_btn)
        .on_right_press(UiMessage::OpenContextMenu(ContextMenuState {
            x: Layout::SIDEBAR_WIDTH_EXPANDED * 0.5,
            y: Layout::TITLEBAR_HEIGHT + 220.0,
            target: ContextMenuTarget::Playlist(playlist.clone()),
        }))
        .into()
}

// ============================================================================
// 120Hz Spring-Animated Right Drawer (Queue / Now Playing / Lyrics)
// ============================================================================

fn view_right_drawer<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
    drawer_w: f32,
    is_overlay: bool,
) -> Element<'a, UiMessage> {
    let tabs = container(
        row![
            drawer_tab_button(
                p,
                "Queue",
                IconId::QueueList,
                RightDrawerTab::Queue,
                state.right_drawer_tab,
            ),
            drawer_tab_button(
                p,
                "Now",
                IconId::Waveform,
                RightDrawerTab::NowPlaying,
                state.right_drawer_tab,
            ),
            drawer_tab_button(
                p,
                "Lyrics",
                IconId::Lyrics,
                RightDrawerTab::Lyrics,
                state.right_drawer_tab,
            ),
        ]
        .spacing(Spacing::XS)
        .align_y(Vertical::Center),
    )
    .padding(Spacing::XS)
    .style(tokens::card_container(p));

    let close_btn = button(
        container(icons::icon(IconId::X, IconSize::SM, p.text_secondary))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center),
    )
    .width(Length::Fixed(28.0))
    .height(Length::Fixed(28.0))
    .padding(0.0)
    .style(tokens::ghost_icon_button(p))
    .on_press(UiMessage::CloseRightDrawer);

    let header = row![tabs, Space::new().width(Length::Fill), close_btn]
        .height(Length::Fixed(52.0))
        .padding([0.0, Spacing::MD])
        .align_y(Vertical::Center);

    let body: Element<'_, UiMessage> = match state.right_drawer_tab {
        RightDrawerTab::Queue => view_drawer_queue_tab(state, p),
        RightDrawerTab::NowPlaying => view_drawer_now_playing_tab(state, p),
        RightDrawerTab::Lyrics => view_drawer_lyrics_tab(state, p),
    };

    // Inner column stays at fixed RIGHT_DRAWER_WIDTH while outer container animates `drawer_w`
    // (`0.0 <-> 320.0`) with `.clip(true)` so content slides smoothly without wrapping jitter.
    let drawer_col = column![header, hairline_horizontal(p), body]
        .width(Length::Fixed(Layout::RIGHT_DRAWER_WIDTH))
        .height(Length::Fill);

    container(drawer_col)
        .width(Length::Fixed(drawer_w))
        .height(Length::Fill)
        .clip(true)
        .style(move |_theme| container::Style {
            background: Some(Background::Color(if is_overlay {
                p.bg_overlay_panel
            } else {
                p.bg_surface
            })),
            text_color: Some(p.text_primary),
            border: if is_overlay {
                Radius::border(p.border_strong, 1.0, Radius::NONE)
            } else {
                Border::default()
            },
            shadow: if is_overlay {
                Elevation::overlay_shadow(p)
            } else {
                Elevation::NONE
            },
            snap: true,
        })
        .into()
}

fn drawer_tab_button<'a>(
    p: &'static ThemePalette,
    label: &'a str,
    icon_id: IconId,
    tab: RightDrawerTab,
    active_tab: RightDrawerTab,
) -> Element<'a, UiMessage> {
    let active = tab == active_tab;
    let color = if active {
        p.accent_primary
    } else {
        p.text_secondary
    };

    let content = row![
        icons::icon(icon_id, IconSize::XS, color),
        Typography::text(label, Typography::CAPTION).color(color),
    ]
    .spacing(Spacing::XS)
    .align_y(Vertical::Center);

    button(content)
        .height(Length::Fixed(28.0))
        .padding([0.0, Spacing::SM])
        .style(tokens::nav_item_button(p, active))
        .on_press(UiMessage::ToggleRightDrawer(tab))
        .into()
}

fn view_drawer_queue_tab<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
) -> Element<'a, UiMessage> {
    let mut content = column![]
        .spacing(Spacing::MD)
        .padding(Padding::new(Spacing::MD))
        .width(Length::Fill);

    content = content.push(Typography::text("NOW PLAYING", Typography::MICRO).color(p.text_muted));

    if let Some(ref track) = state.playback.current_track {
        let art = drawer_track_thumb(state, p, track.artwork_url(), 44.0, Radius::XS);
        let card = container(
            row![
                art,
                column![
                    Typography::text(&track.name, Typography::BODY_PRIMARY)
                        .color(p.accent_primary)
                        .wrapping(text::Wrapping::None),
                    Typography::text(track.artists_display(), Typography::CAPTION)
                        .color(p.text_secondary)
                        .wrapping(text::Wrapping::None),
                ]
                .spacing(Spacing::XXS)
                .width(Length::Fill)
                .clip(true),
            ]
            .spacing(Spacing::SM)
            .align_y(Vertical::Center),
        )
        .width(Length::Fill)
        .padding(Spacing::SM)
        .style(tokens::card_container(p));
        content = content.push(card);
    } else {
        content = content.push(
            container(
                Typography::text("No active track", Typography::BODY_SECONDARY).color(p.text_muted),
            )
            .width(Length::Fill)
            .padding(Spacing::MD)
            .style(tokens::card_container(p)),
        );
    }

    let next_up_header = if state.queue.is_empty() {
        String::from("NEXT UP")
    } else {
        format!("NEXT UP · {}", state.queue.len())
    };
    content = content.push(Typography::text(next_up_header, Typography::MICRO).color(p.text_muted));

    if state.queue.is_empty() {
        content = content.push(
            Typography::text("Queue is empty", Typography::BODY_SECONDARY).color(p.text_muted),
        );
    } else {
        let current_id = state.playback.current_track.as_ref().map(|t| t.id.as_str());
        let visible_cap = state.queue.len().min(50);
        let mut queue_col = column![].spacing(Spacing::XS).width(Length::Fill);
        for (idx, track) in state.queue[..visible_cap].iter().enumerate() {
            let is_current = current_id == Some(track.id.as_str());
            let thumb = drawer_track_thumb(state, p, track.artwork_url(), 36.0, Radius::XS);
            let dur = format_duration_mm_ss(track.duration_ms);
            let title_color = if is_current {
                p.accent_primary
            } else {
                p.text_primary
            };
            let row_btn = button(
                row![
                    thumb,
                    column![
                        Typography::text(&track.name, Typography::BODY_SECONDARY)
                            .color(title_color)
                            .wrapping(text::Wrapping::None),
                        Typography::text(track.artists_display(), Typography::MICRO)
                            .color(p.text_muted)
                            .wrapping(text::Wrapping::None),
                    ]
                    .spacing(Spacing::XXS)
                    .width(Length::Fill)
                    .clip(true),
                    Typography::text(dur, Typography::MONO_TIMESTAMP).color(p.text_muted),
                ]
                .spacing(Spacing::SM)
                .align_y(Vertical::Center),
            )
            .width(Length::Fill)
            .height(Length::Fixed(DRAWER_COMPACT_ROW_HEIGHT))
            .padding([Spacing::XS, Spacing::SM])
            .style(tokens::list_item_button(p, is_current))
            .on_press(UiMessage::PlayTracks {
                tracks: state.queue.clone(),
                start_index: idx,
                context_uri: state.playback.context_uri.clone(),
            });
            queue_col = queue_col.push(row_btn);
        }
        content = content.push(queue_col);
    }

    scrollable(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .direction(scrollable::Direction::Vertical(
            scrollable::Scrollbar::new()
                .width(Layout::SCROLLBAR_WIDTH)
                .scroller_width(Layout::SCROLLBAR_WIDTH),
        ))
        .style(tokens::thin_scrollable(p))
        .into()
}

fn view_drawer_now_playing_tab<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
) -> Element<'a, UiMessage> {
    let Some(ref track) = state.playback.current_track else {
        return container(
            column![
                icons::icon(IconId::Waveform, IconSize::HERO, p.text_muted),
                Typography::text("Nothing playing right now", Typography::BODY_PRIMARY)
                    .color(p.text_secondary),
                Typography::text(
                    "Start playback from Home or your Library.",
                    Typography::CAPTION,
                )
                .color(p.text_muted),
            ]
            .spacing(Spacing::SM)
            .align_x(Horizontal::Center),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Spacing::LG)
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
        .into();
    };

    let art = drawer_track_thumb(state, p, track.artwork_url(), 272.0, Radius::MD);

    let heart_icon = if state.current_track_saved {
        IconId::HeartFilled
    } else {
        IconId::HeartOutline
    };
    let heart_color = if state.current_track_saved {
        p.accent_primary
    } else {
        p.text_secondary
    };

    let title_row = row![
        column![
            Typography::text(&track.name, Typography::TITLE_SECTION)
                .color(p.text_primary)
                .wrapping(text::Wrapping::None),
            Typography::text(track.artists_display(), Typography::BODY_SECONDARY)
                .color(p.text_secondary)
                .wrapping(text::Wrapping::None),
        ]
        .spacing(Spacing::XXS)
        .width(Length::Fill)
        .clip(true),
        button(icons::icon(heart_icon, IconSize::LG, heart_color))
            .width(Length::Fixed(34.0))
            .height(Length::Fixed(34.0))
            .padding(7.0)
            .style(tokens::ghost_icon_button(p))
            .on_press(UiMessage::ToggleTrackSaved(track.id.clone())),
    ]
    .spacing(Spacing::SM)
    .align_y(Vertical::Center);

    let backend_label = state.playback.backend.display_label();
    let quality_label = state.playback.quality.badge_label();
    let device_label = state
        .playback
        .active_device
        .as_ref()
        .map(|d| d.name.as_str())
        .unwrap_or("Local / Default");
    let volume_note = if state.playback.muted {
        String::from("Muted")
    } else {
        format!("Vol {}", state.volume_label)
    };

    let (backend_badge, backend_badge_color) = match state.playback.backend {
        AudioBackendKind::SpotifyConnect => (
            container(Typography::text(backend_label, Typography::MICRO).color(p.connect_blue))
                .padding([Spacing::XXS, Spacing::SM])
                .style(tokens::pill_connect_container(p)),
            p.connect_blue,
        ),
        AudioBackendKind::LibrespotNative => (
            container(Typography::text(backend_label, Typography::MICRO).color(p.accent_primary))
                .padding([Spacing::XXS, Spacing::SM])
                .style(tokens::pill_accent_container(p)),
            p.accent_primary,
        ),
        AudioBackendKind::Auto => (
            container(Typography::text(backend_label, Typography::MICRO).color(p.text_secondary))
                .padding([Spacing::XXS, Spacing::SM])
                .style(tokens::pill_neutral_container(p)),
            p.accent_primary,
        ),
    };

    let mut stream_col = column![
        row![
            Typography::text("AUDIO STREAM", Typography::MICRO).color(p.text_muted),
            Space::new().width(Length::Fill),
            backend_badge,
        ]
        .align_y(Vertical::Center),
        Typography::text(
            format!("{quality_label} · {volume_note}"),
            Typography::MONO_HUD,
        )
        .color(backend_badge_color),
        Typography::text(format!("Output: {device_label}"), Typography::CAPTION)
            .color(p.text_secondary)
            .wrapping(text::Wrapping::None),
        row![
            button(Typography::text("Devices", Typography::MICRO))
                .padding([Spacing::XXS, Spacing::SM])
                .style(tokens::secondary_button(p))
                .on_press(UiMessage::OpenModal(ActiveModal::DevicePicker)),
            button(Typography::text("Audio Settings", Typography::MICRO))
                .padding([Spacing::XXS, Spacing::SM])
                .style(tokens::secondary_button(p))
                .on_press(UiMessage::OpenModal(ActiveModal::Settings)),
        ]
        .spacing(Spacing::XS),
    ]
    .spacing(Spacing::XS);

    if let Some(ref reason) = state.backend_fallback_reason {
        stream_col =
            stream_col.push(Typography::text(reason, Typography::MICRO).color(p.status_warning));
    }

    let stream_card = container(stream_col)
        .width(Length::Fill)
        .padding(Spacing::CARD_PADDING)
        .style(tokens::card_container(p));

    let mut links_row = row![].spacing(Spacing::SM);
    if let Some(ref album) = track.album {
        links_row = links_row.push(
            button(Typography::text("View Album", Typography::CAPTION))
                .padding([Spacing::XS, Spacing::SM])
                .style(tokens::secondary_button(p))
                .on_press(UiMessage::Navigate(Route::Album(album.id.clone()))),
        );
    }
    if let Some(artist) = track.artists.first() {
        links_row = links_row.push(
            button(Typography::text("Go to Artist", Typography::CAPTION))
                .padding([Spacing::XS, Spacing::SM])
                .style(tokens::secondary_button(p))
                .on_press(UiMessage::Navigate(Route::Artist(artist.id.clone()))),
        );
    }

    let content = column![art, title_row, links_row, stream_card]
        .spacing(Spacing::BASE)
        .padding(Padding::new(Spacing::LG))
        .width(Length::Fill);

    scrollable(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .direction(scrollable::Direction::Vertical(
            scrollable::Scrollbar::new()
                .width(Layout::SCROLLBAR_WIDTH)
                .scroller_width(Layout::SCROLLBAR_WIDTH),
        ))
        .style(tokens::thin_scrollable(p))
        .into()
}

fn view_drawer_lyrics_tab<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
) -> Element<'a, UiMessage> {
    let track_name = state
        .playback
        .current_track
        .as_ref()
        .map(|t| t.name.as_str())
        .unwrap_or("No active track");

    let status_pill =
        container(Typography::text("Unavailable", Typography::MICRO).color(p.text_muted))
            .padding([Spacing::XXS, Spacing::SM])
            .style(tokens::pill_neutral_container(p));

    let body = column![
        row![
            container(
                Typography::text(track_name, Typography::TITLE_CARD)
                    .color(p.text_primary)
                    .wrapping(text::Wrapping::None)
            )
            .width(Length::Fill)
            .clip(true),
            status_pill,
        ]
        .spacing(Spacing::SM)
        .align_y(Vertical::Center),
        Space::new().height(Length::Fixed(Spacing::XL)),
        container(
            column![
                icons::icon(IconId::Lyrics, IconSize::HERO, p.text_muted),
                Typography::text(
                    "Lyrics unavailable for this track",
                    Typography::BODY_PRIMARY
                )
                .color(p.text_secondary),
                Typography::text(
                    "Spotify's public Web API does not expose synced lyrics in this build.",
                    Typography::CAPTION,
                )
                .color(p.text_muted),
            ]
            .spacing(Spacing::SM)
            .align_x(Horizontal::Center)
        )
        .width(Length::Fill)
        .padding(Spacing::LG)
        .align_x(Horizontal::Center),
    ]
    .spacing(Spacing::MD)
    .padding(Padding::new(Spacing::LG))
    .width(Length::Fill);

    scrollable(body)
        .width(Length::Fill)
        .height(Length::Fill)
        .direction(scrollable::Direction::Vertical(
            scrollable::Scrollbar::new()
                .width(Layout::SCROLLBAR_WIDTH)
                .scroller_width(Layout::SCROLLBAR_WIDTH),
        ))
        .style(tokens::thin_scrollable(p))
        .into()
}

fn drawer_track_thumb<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
    artwork_url: Option<&str>,
    size: f32,
    radius: f32,
) -> Element<'a, UiMessage> {
    match artwork_url.and_then(|url| state.artwork.get(url)) {
        Some(entry) => container(
            image(entry.handle.clone())
                .width(Length::Fixed(size))
                .height(Length::Fixed(size))
                .content_fit(ContentFit::Cover),
        )
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .clip(true)
        .style(tokens::artwork_placeholder_container(p, radius))
        .into(),
        None => container(icons::icon(
            IconId::Waveform,
            if size >= 120.0 {
                IconSize::HERO
            } else {
                IconSize::SM
            },
            p.text_muted,
        ))
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
        .style(tokens::artwork_placeholder_container(p, radius))
        .into(),
    }
}

// ============================================================================
// Structural 1px Hairline Helpers
// ============================================================================

fn hairline_horizontal<'a>(p: &'static ThemePalette) -> Element<'a, UiMessage> {
    container(Space::new())
        .width(Length::Fill)
        .height(Length::Fixed(1.0))
        .style(move |_| container::Style {
            background: Some(Background::Color(p.border_subtle)),
            ..Default::default()
        })
        .into()
}

fn hairline_vertical<'a>(p: &'static ThemePalette) -> Element<'a, UiMessage> {
    container(Space::new())
        .width(Length::Fixed(1.0))
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(p.border_subtle)),
            ..Default::default()
        })
        .into()
}
