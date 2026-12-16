//! Persistent 90px bottom player bar and 120fps audio controls (`iced 0.14` + `wgpu`).
//!
//! Aligned with `docs/design/03-player-bar-and-controls.md`, `themes.rs`, and `animations.rs`:
//! - Themeable across all 6 WCAG-AA presets (`themes::palette(state.settings.theme)`).
//! - Left zone: 56x56 album art with hover-expanded L5 preview, track title & clickable artist links,
//!   and optimistic Like/Save heart toggle with 120ms scale micro-animation.
//! - Center zone: Shuffle, Previous, tactile Play/Pause CTA with 120Hz `play_pulse` spring ring/scale,
//!   Next, Repeat + 120fps locally-interpolated canvas seekbar with smooth drag scrubbing & zero jitter.
//! - Right zone: Lyrics toggle, Queue drawer toggle, Spotify Connect device picker trigger,
//!   clickable audio quality/backend status badge, and mute + smooth canvas volume slider with wheel steps.

use std::time::{Duration, Instant};

use iced::alignment::{Horizontal, Vertical};
use iced::border;
use iced::mouse;
use iced::widget::canvas::{self, Canvas, Frame, Geometry, Path};
use iced::widget::{Space, button, column, container, image, mouse_area, row, text, tooltip};
use iced::{
    Background, Color, ContentFit, Element, Length, Padding, Point, Rectangle, Renderer, Size,
    Theme, window,
};
use sourcetify_core::{AudioBackendKind, RepeatMode, Track};

use crate::icons::{self, IconId, IconSize};
use crate::state::{ActiveModal, RightDrawerTab, Route, UiMessage, UiState};
use crate::themes;
use crate::tokens::{self, Elevation, Layout, Motion, Radius, Spacing, ThemePalette, Typography};

const ARTWORK_THUMB_SIZE: f32 = 56.0;
const ARTWORK_PREVIEW_SIZE: f32 = 200.0;
const CONTROL_BTN_SIZE: f32 = 32.0;
const PLAY_CTA_SIZE: f32 = 40.0;
const PLAY_CTA_WRAPPER_SIZE: f32 = 48.0;
const ACTIVE_DOT_SIZE: f32 = 4.0;
const SEEKBAR_HIT_HEIGHT: f32 = 20.0;
const TIMESTAMP_COL_WIDTH: f32 = 44.0;

/// Renders the persistent `Layout::PLAYER_BAR_HEIGHT` (`90.0 px`) bottom playback bar.
#[must_use]
pub fn view_player_bar<'a>(state: &'a UiState) -> Element<'a, UiMessage> {
    let p = themes::palette(state.settings.theme);

    let top_hairline = container(Space::new().width(Length::Fill).height(Length::Fixed(1.0)))
        .width(Length::Fill)
        .height(Length::Fixed(1.0))
        .style(move |_theme: &Theme| container::Style {
            background: Some(Background::Color(p.border_subtle)),
            ..container::Style::default()
        });

    let left_zone = container(view_left_now_playing(state, p))
        .width(Length::FillPortion(3))
        .align_y(Vertical::Center)
        .clip(true);

    let center_zone = container(view_center_transport(state, p))
        .width(Length::FillPortion(4))
        .max_width(640.0)
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center);

    let right_zone = container(view_right_controls(state, p))
        .width(Length::FillPortion(3))
        .align_x(Horizontal::Right)
        .align_y(Vertical::Center);

    let bar_body = container(
        row![left_zone, center_zone, right_zone]
            .spacing(Spacing::MD)
            .align_y(Vertical::Center)
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fixed(Layout::PLAYER_BAR_HEIGHT - 1.0))
    .padding(Padding::from([0.0, Spacing::BASE]))
    .style(tokens::surface_container(p));

    column![top_hairline, bar_body]
        .width(Length::Fill)
        .height(Length::Fixed(Layout::PLAYER_BAR_HEIGHT))
        .into()
}

// ============================================================================
// Left Section: Artwork Thumbnail + Hover Preview, Track/Artists, Like Toggle
// ============================================================================

fn view_left_now_playing<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
) -> Element<'a, UiMessage> {
    let Some(track) = state.playback.current_track.as_ref() else {
        return view_left_idle(p);
    };

    let artwork = view_track_artwork(state, p, track);
    let metadata = view_track_metadata(state, p, track);
    let heart_btn = view_heart_button(state, p, track);

    row![artwork, metadata, heart_btn]
        .spacing(Spacing::MD)
        .align_y(Vertical::Center)
        .width(Length::Fill)
        .into()
}

fn view_left_idle<'a>(p: &'static ThemePalette) -> Element<'a, UiMessage> {
    let placeholder = container(icons::icon(IconId::Waveform, IconSize::LG, p.text_muted))
        .width(Length::Fixed(ARTWORK_THUMB_SIZE))
        .height(Length::Fixed(ARTWORK_THUMB_SIZE))
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
        .style(tokens::artwork_placeholder_container(p, Radius::MD));

    let copy = column![
        Typography::text("Nothing playing", Typography::BODY_SECONDARY)
            .color(p.text_muted)
            .wrapping(text::Wrapping::None),
        Typography::text("Pick a track to start listening", Typography::CAPTION)
            .color(p.text_muted)
            .wrapping(text::Wrapping::None),
    ]
    .spacing(Spacing::XXS);

    row![placeholder, copy]
        .spacing(Spacing::MD)
        .align_y(Vertical::Center)
        .into()
}

fn view_track_artwork<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
    track: &'a Track,
) -> Element<'a, UiMessage> {
    let now = Instant::now();
    let cached = track.artwork_url().and_then(|url| state.artwork.get(url));

    let thumb_visual: Element<'a, UiMessage> = if let Some(entry) = cached {
        let opacity = if entry.skip_fade || state.settings.reduced_motion {
            1.0
        } else {
            let t = now.saturating_duration_since(entry.loaded_at).as_secs_f32()
                / Motion::DURATION_MAX.as_secs_f32();
            Motion::ease_out_expo(t)
        };
        container(
            image::Image::new(entry.handle.clone())
                .width(Length::Fixed(ARTWORK_THUMB_SIZE))
                .height(Length::Fixed(ARTWORK_THUMB_SIZE))
                .content_fit(ContentFit::Cover)
                .border_radius(Radius::MD)
                .opacity(opacity),
        )
        .width(Length::Fixed(ARTWORK_THUMB_SIZE))
        .height(Length::Fixed(ARTWORK_THUMB_SIZE))
        .style(move |_theme: &Theme| container::Style {
            border: Radius::border(p.border_subtle, 1.0, Radius::MD),
            shadow: Elevation::NONE,
            ..container::Style::default()
        })
        .into()
    } else {
        container(icons::icon(IconId::Waveform, IconSize::MD, p.text_muted))
            .width(Length::Fixed(ARTWORK_THUMB_SIZE))
            .height(Length::Fixed(ARTWORK_THUMB_SIZE))
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center)
            .style(tokens::artwork_placeholder_container(p, Radius::MD))
            .into()
    };

    let click_msg = match track.album.as_ref() {
        Some(album) if !album.id.is_empty() => UiMessage::Navigate(Route::Album(album.id.clone())),
        _ => UiMessage::ToggleRightDrawer(RightDrawerTab::NowPlaying),
    };

    let thumb_btn = button(thumb_visual)
        .padding(0)
        .style(transparent_button_style(p))
        .on_press(click_msg);

    if let Some(entry) = cached {
        let album_title = track
            .album
            .as_ref()
            .map_or("Now Playing", |a| a.name.as_str());
        let year_label = track
            .album
            .as_ref()
            .and_then(|a| a.release_date.as_deref())
            .and_then(|d| d.get(..4));

        let mut preview_col = column![
            image::Image::new(entry.handle.clone())
                .width(Length::Fixed(ARTWORK_PREVIEW_SIZE))
                .height(Length::Fixed(ARTWORK_PREVIEW_SIZE))
                .content_fit(ContentFit::Cover)
                .border_radius(Radius::MD),
            Typography::text(album_title, Typography::CAPTION)
                .color(p.text_primary)
                .wrapping(text::Wrapping::None),
        ]
        .spacing(Spacing::XS)
        .max_width(ARTWORK_PREVIEW_SIZE);

        if let Some(year) = year_label {
            preview_col = preview_col.push(
                Typography::text(year, Typography::MICRO)
                    .color(p.text_muted)
                    .wrapping(text::Wrapping::None),
            );
        }

        let preview_card = container(preview_col)
            .padding(Spacing::SM)
            .style(tokens::overlay_popover_container(p));

        tooltip(thumb_btn, preview_card, tooltip::Position::Top)
            .gap(Spacing::SM)
            .delay(Motion::DURATION_FAST)
            .into()
    } else {
        thumb_btn.into()
    }
}

fn view_track_metadata<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
    track: &'a Track,
) -> Element<'a, UiMessage> {
    let title_text = Typography::text(track.name.as_str(), Typography::BODY_PRIMARY)
        .wrapping(text::Wrapping::None);

    let title_msg = match track.album.as_ref() {
        Some(album) if !album.id.is_empty() => UiMessage::Navigate(Route::Album(album.id.clone())),
        _ => UiMessage::ToggleRightDrawer(RightDrawerTab::NowPlaying),
    };

    let title_btn = button(title_text)
        .padding(0)
        .style(link_primary_button_style(p))
        .on_press(title_msg);

    let title_row: Element<'a, UiMessage> = if track.explicit {
        let explicit_badge =
            container(Typography::text("E", Typography::MICRO).color(p.text_secondary))
                .padding(Padding::from([1.0, 4.0]))
                .style(move |_theme: &Theme| container::Style {
                    background: Some(Background::Color(p.bg_elevated)),
                    border: Radius::border(p.border_default, 1.0, Radius::XS),
                    ..container::Style::default()
                });

        row![title_btn, explicit_badge]
            .spacing(Spacing::XS)
            .align_y(Vertical::Center)
            .into()
    } else {
        title_btn.into()
    };

    let mut artist_items: Vec<Element<'a, UiMessage>> = Vec::new();
    if track.artists.is_empty() {
        artist_items.push(
            Typography::text("Unknown Artist", Typography::CAPTION)
                .color(p.text_secondary)
                .wrapping(text::Wrapping::None)
                .into(),
        );
    } else {
        let max_links = if state.window_width < 960.0 { 2 } else { 4 };
        for (idx, artist) in track.artists.iter().take(max_links).enumerate() {
            if idx > 0 {
                artist_items.push(
                    Typography::text(", ", Typography::CAPTION)
                        .color(p.text_muted)
                        .wrapping(text::Wrapping::None)
                        .into(),
                );
            }
            let artist_label = Typography::text(artist.name.as_str(), Typography::CAPTION)
                .wrapping(text::Wrapping::None);
            let mut btn = button(artist_label)
                .padding(0)
                .style(link_secondary_button_style(p));
            if !artist.id.is_empty() {
                btn = btn.on_press(UiMessage::Navigate(Route::Artist(artist.id.clone())));
            }
            artist_items.push(btn.into());
        }
    }

    let artists_row = row(artist_items).align_y(Vertical::Center).clip(true);

    column![title_row, artists_row]
        .spacing(Spacing::XXS)
        .width(Length::Fill)
        .clip(true)
        .into()
}

fn view_heart_button<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
    track: &'a Track,
) -> Element<'a, UiMessage> {
    let saved = state.current_track_saved;
    let icon_id = if saved {
        IconId::HeartFilled
    } else {
        IconId::HeartOutline
    };
    let color = if saved {
        p.accent_primary
    } else {
        p.text_secondary
    };

    let scale = state.heart_anim_start.map_or(1.0, |started| {
        heart_scale(
            Instant::now().saturating_duration_since(started),
            saved,
            state.settings.reduced_motion,
        )
    });

    let tip_label = if saved {
        "Remove from Liked Songs"
    } else {
        "Save to Liked Songs"
    };

    let btn = button(
        container(icons::icon(icon_id, IconSize::LG * scale, color))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center),
    )
    .width(Length::Fixed(CONTROL_BTN_SIZE))
    .height(Length::Fixed(CONTROL_BTN_SIZE))
    .padding(0)
    .style(pill_ghost_button_style(p))
    .on_press(UiMessage::ToggleTrackSaved(track.id.clone()));

    with_text_tooltip(p, btn, tip_label)
}

// ============================================================================
// Center Section: Transport Cluster + 120fps Locally-Interpolated Seekbar
// ============================================================================

fn view_center_transport<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
) -> Element<'a, UiMessage> {
    let has_track = state.playback.current_track.is_some();

    let shuffle_btn = view_toggle_icon_button(
        p,
        IconId::Shuffle,
        IconSize::MD,
        state.playback.shuffle,
        p.accent_primary,
        Some(UiMessage::ToggleShuffle),
        if state.playback.shuffle {
            "Disable shuffle"
        } else {
            "Enable shuffle"
        },
    );

    let prev_btn = view_transport_icon_button(
        p,
        IconId::SkipBack,
        IconSize::LG,
        has_track.then_some(UiMessage::PreviousTrack),
        "Previous",
    );

    let play_cta = view_play_pause_cta(state, p, has_track);

    let next_btn = view_transport_icon_button(
        p,
        IconId::SkipForward,
        IconSize::LG,
        has_track.then_some(UiMessage::NextTrack),
        "Next",
    );

    let (repeat_icon, repeat_active, repeat_tip) = match state.playback.repeat {
        RepeatMode::Off => (IconId::Repeat, false, "Enable repeat"),
        RepeatMode::Context => (IconId::Repeat, true, "Repeat context (click for track)"),
        RepeatMode::Track => (IconId::RepeatOne, true, "Repeat track (click to turn off)"),
    };
    let repeat_btn = view_toggle_icon_button(
        p,
        repeat_icon,
        IconSize::MD,
        repeat_active,
        p.accent_primary,
        Some(UiMessage::CycleRepeat),
        repeat_tip,
    );

    let transport_row = row![shuffle_btn, prev_btn, play_cta, next_btn, repeat_btn]
        .spacing(Spacing::SM)
        .align_y(Vertical::Center);

    let elapsed_color = if state.seek.is_scrubbing {
        p.accent_primary
    } else if has_track {
        p.text_secondary
    } else {
        p.text_muted
    };

    let elapsed_label = container(
        Typography::text(
            state.seek.elapsed_label.as_str(),
            Typography::MONO_TIMESTAMP,
        )
        .color(elapsed_color)
        .wrapping(text::Wrapping::None),
    )
    .width(Length::Fixed(TIMESTAMP_COL_WIDTH))
    .align_x(Horizontal::Right)
    .align_y(Vertical::Center);

    let duration_label = container(
        Typography::text(
            state.seek.duration_label.as_str(),
            Typography::MONO_TIMESTAMP,
        )
        .color(p.text_muted)
        .wrapping(text::Wrapping::None),
    )
    .width(Length::Fixed(TIMESTAMP_COL_WIDTH))
    .align_x(Horizontal::Left)
    .align_y(Vertical::Center);

    let seek_canvas: Element<'a, UiMessage> = Canvas::new(SeekbarProgram {
        position_ms: state.seek.display_position_ms(),
        duration_ms: state.seek.duration_ms,
        is_scrubbing: state.seek.is_scrubbing,
        enabled: has_track && state.seek.duration_ms > 0,
        reduced_motion: state.settings.reduced_motion,
        palette: p,
    })
    .width(Length::Fill)
    .height(Length::Fixed(SEEKBAR_HIT_HEIGHT))
    .into();

    let seek_with_tooltip: Element<'a, UiMessage> = if has_track && state.seek.hover_ms.is_some() {
        let tip = container(
            Typography::text(state.seek.hover_label.as_str(), Typography::MONO_TIMESTAMP)
                .color(p.text_primary)
                .wrapping(text::Wrapping::None),
        )
        .padding(Padding::from([Spacing::XXS, Spacing::SM]))
        .style(hover_pill_tooltip_style(p));

        tooltip(seek_canvas, tip, tooltip::Position::Top)
            .gap(Spacing::XS)
            .delay(Duration::ZERO)
            .into()
    } else {
        seek_canvas
    };

    let seek_row = row![elapsed_label, seek_with_tooltip, duration_label]
        .spacing(Spacing::SM)
        .align_y(Vertical::Center)
        .width(Length::Fill);

    column![transport_row, seek_row]
        .spacing(Spacing::XXS)
        .align_x(Horizontal::Center)
        .width(Length::Fill)
        .into()
}

fn view_play_pause_cta<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
    has_track: bool,
) -> Element<'a, UiMessage> {
    let pulse = if state.settings.reduced_motion {
        0.0
    } else {
        state.anim.play_pulse.value.clamp(0.0, 1.0)
    };
    let (cta_size, glyph_size, ring_width) = play_cta_pulse_metrics(pulse);

    let play_icon = if state.playback.is_playing {
        IconId::Pause
    } else {
        IconId::Play
    };
    let play_glyph_color = if has_track {
        p.text_on_accent
    } else {
        p.text_disabled
    };

    let mut play_btn = button(
        container(icons::icon(play_icon, glyph_size, play_glyph_color))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center),
    )
    .width(Length::Fixed(cta_size))
    .height(Length::Fixed(cta_size))
    .padding(0)
    .style(tokens::primary_accent_button(p));

    if has_track {
        play_btn = play_btn.on_press(UiMessage::TogglePlayPause);
    }

    // Fixed 48x48 wrapper absorbs the 120Hz spring pulse with zero neighbor reflow.
    container(play_btn)
        .width(Length::Fixed(PLAY_CTA_WRAPPER_SIZE))
        .height(Length::Fixed(PLAY_CTA_WRAPPER_SIZE))
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
        .style(move |_theme: &Theme| {
            let border = if pulse > 0.01 && has_track {
                Radius::border(
                    Color {
                        a: pulse * 0.45,
                        ..p.accent_primary
                    },
                    ring_width,
                    Radius::PILL,
                )
            } else {
                Radius::border(Color::TRANSPARENT, 0.0, Radius::PILL)
            };
            container::Style {
                border,
                shadow: Elevation::NONE,
                ..container::Style::default()
            }
        })
        .into()
}

// ============================================================================
// Right Section: Lyrics, Queue, Connect Picker, Quality Badge & Volume
// ============================================================================

fn view_right_controls<'a>(state: &'a UiState, p: &'static ThemePalette) -> Element<'a, UiMessage> {
    let has_track = state.playback.current_track.is_some();
    let lyrics_active = state.right_drawer_open && state.right_drawer_tab == RightDrawerTab::Lyrics;
    let queue_active = state.right_drawer_open && state.right_drawer_tab == RightDrawerTab::Queue;

    let lyrics_btn = view_toggle_icon_button(
        p,
        IconId::Lyrics,
        IconSize::MD,
        lyrics_active,
        p.accent_primary,
        has_track.then_some(UiMessage::ToggleRightDrawer(RightDrawerTab::Lyrics)),
        "Lyrics",
    );

    let queue_btn = view_toggle_icon_button(
        p,
        IconId::QueueList,
        IconSize::MD,
        queue_active,
        p.accent_primary,
        Some(UiMessage::ToggleRightDrawer(RightDrawerTab::Queue)),
        "Queue",
    );

    let connect_active = state.playback.backend == AudioBackendKind::SpotifyConnect
        || state.active_modal == ActiveModal::DevicePicker;
    let connect_tip = state
        .playback
        .active_device
        .as_ref()
        .map_or("Connect to a device", |d| d.name.as_str());
    let connect_btn = view_toggle_icon_button(
        p,
        IconId::SpeakerConnect,
        IconSize::LG,
        connect_active,
        p.connect_blue,
        Some(UiMessage::OpenModal(ActiveModal::DevicePicker)),
        connect_tip,
    );

    let badge = view_quality_backend_badge(state, p);
    let volume_cluster = view_volume_cluster(state, p);

    row![lyrics_btn, queue_btn, connect_btn, badge, volume_cluster]
        .spacing(Spacing::SM)
        .align_y(Vertical::Center)
        .into()
}

fn view_quality_backend_badge<'a>(
    state: &'a UiState,
    p: &'static ThemePalette,
) -> Element<'a, UiMessage> {
    let compact = state.window_width < 920.0;
    let is_fallback = state.backend_fallback_reason.is_some();
    let is_connect = state.playback.backend == AudioBackendKind::SpotifyConnect;

    let label = if is_connect {
        if compact {
            String::from("Connect")
        } else if let Some(dev) = state.playback.active_device.as_ref() {
            format!("Connect · {}", dev.name)
        } else {
            format!("{} · Connect", state.playback.quality.badge_label())
        }
    } else if compact {
        match state.playback.quality {
            sourcetify_core::AudioQuality::Low96 => String::from("96k"),
            sourcetify_core::AudioQuality::Normal160 => String::from("160k"),
            sourcetify_core::AudioQuality::High320 => String::from("320k"),
            sourcetify_core::AudioQuality::LosslessFlac => String::from("FLAC"),
        }
    } else {
        format!("{} · WASAPI", state.playback.quality.badge_label())
    };

    let (badge_icon, icon_color, text_color) = if is_fallback {
        (IconId::AlertTriangle, p.status_warning, p.status_warning)
    } else if is_connect {
        (IconId::SpeakerConnect, p.connect_blue, p.connect_blue)
    } else {
        (
            IconId::Waveform,
            if state.playback.is_playing {
                p.accent_primary
            } else {
                p.text_muted
            },
            p.text_secondary,
        )
    };

    let pill_content = row![
        icons::icon(badge_icon, IconSize::XS, icon_color),
        Typography::text(label, Typography::MONO_HUD)
            .color(text_color)
            .wrapping(text::Wrapping::None),
    ]
    .spacing(Spacing::XS)
    .align_y(Vertical::Center);

    let final_msg = if is_connect || is_fallback {
        UiMessage::OpenModal(ActiveModal::DevicePicker)
    } else {
        UiMessage::OpenModal(ActiveModal::Settings)
    };

    let pill_btn = button(
        container(pill_content)
            .max_width(if compact { 88.0 } else { 172.0 })
            .clip(true),
    )
    .padding(Padding::from([Spacing::XS, Spacing::SM]))
    .style(move |_theme, status| {
        let (bg, border_color) = if is_fallback {
            (
                Color {
                    a: 0.14,
                    ..p.status_warning
                },
                p.status_warning,
            )
        } else if is_connect {
            (
                p.connect_soft,
                Color {
                    a: 0.34,
                    ..p.connect_blue
                },
            )
        } else {
            match status {
                button::Status::Hovered | button::Status::Pressed => (p.bg_hover, p.border_strong),
                button::Status::Active | button::Status::Disabled => {
                    (p.bg_elevated, p.border_default)
                }
            }
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color,
            border: Radius::border(border_color, 1.0, Radius::PILL),
            shadow: Elevation::NONE,
            snap: true,
        }
    })
    .on_press(final_msg);

    let tooltip_msg = if let Some(reason) = state.backend_fallback_reason.as_deref() {
        format!("PlayPlay DRM fallback active: {reason}")
    } else if is_connect {
        format!(
            "Streaming via Spotify Connect ({})",
            state.playback.quality.badge_label()
        )
    } else {
        format!(
            "Audio output: {} ({})",
            state.playback.quality.badge_label(),
            state.playback.backend.display_label()
        )
    };

    with_text_tooltip(p, pill_btn, tooltip_msg)
}

fn view_volume_cluster<'a>(state: &'a UiState, p: &'static ThemePalette) -> Element<'a, UiMessage> {
    let supports_volume = state
        .playback
        .active_device
        .as_ref()
        .is_none_or(|d| d.supports_volume);
    let muted = state.playback.muted;
    let vol = state.local_volume_percent;

    let vol_icon = if muted || vol == 0 {
        IconId::VolumeMute
    } else if vol <= 50 {
        IconId::VolumeLow
    } else {
        IconId::VolumeHigh
    };

    let vol_color = if !supports_volume {
        p.text_disabled
    } else if muted && vol > 0 {
        p.status_warning
    } else if muted || vol == 0 {
        p.text_muted
    } else {
        p.text_secondary
    };

    let mut mute_btn = button(
        container(icons::icon(vol_icon, IconSize::MD, vol_color))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center),
    )
    .width(Length::Fixed(CONTROL_BTN_SIZE))
    .height(Length::Fixed(CONTROL_BTN_SIZE))
    .padding(0)
    .style(pill_ghost_button_style(p));

    if supports_volume {
        mute_btn = mute_btn.on_press(UiMessage::ToggleMute);
    }

    let slider_width = if state.window_width < 920.0 {
        72.0
    } else {
        104.0
    };

    let volume_canvas: Element<'a, UiMessage> = Canvas::new(VolumeProgram {
        volume_percent: vol,
        muted,
        enabled: supports_volume,
        is_dragging: state.is_dragging_volume,
        reduced_motion: state.settings.reduced_motion,
        palette: p,
    })
    .width(Length::Fixed(slider_width))
    .height(Length::Fixed(SEEKBAR_HIT_HEIGHT))
    .into();

    let show_vol_hud = state.is_dragging_volume
        || state
            .volume_hud_until
            .is_some_and(|until| Instant::now() < until);

    let slider_with_tip: Element<'a, UiMessage> = if !supports_volume {
        with_text_tooltip(
            p,
            volume_canvas,
            "Volume is controlled directly on this Connect device",
        )
    } else if show_vol_hud {
        let hud = container(
            Typography::text(state.volume_label.as_str(), Typography::MONO_HUD)
                .color(p.text_primary)
                .wrapping(text::Wrapping::None),
        )
        .padding(Padding::from([Spacing::XXS, Spacing::SM]))
        .style(hover_pill_tooltip_style(p));

        tooltip(volume_canvas, hud, tooltip::Position::Top)
            .gap(Spacing::XS)
            .delay(Duration::ZERO)
            .into()
    } else {
        volume_canvas
    };

    let cluster = row![mute_btn, slider_with_tip]
        .spacing(Spacing::XS)
        .align_y(Vertical::Center);

    if supports_volume {
        mouse_area(cluster)
            .on_scroll(|delta| {
                let y = match delta {
                    mouse::ScrollDelta::Lines { y, .. } => y,
                    mouse::ScrollDelta::Pixels { y, .. } => y / 24.0,
                };
                if y > 0.0 {
                    UiMessage::VolumeStep(5)
                } else if y < 0.0 {
                    UiMessage::VolumeStep(-5)
                } else {
                    UiMessage::Noop
                }
            })
            .into()
    } else {
        cluster.into()
    }
}

// ============================================================================
// Pure Interpolation, Clamping, Theme Color & Hover Transition Helpers
// ============================================================================

#[must_use]
fn seekbar_track_color(p: &ThemePalette) -> Color {
    Color {
        a: if p.is_light { 0.16 } else { 0.14 },
        ..p.text_primary
    }
}

#[must_use]
fn accent_ring_color(p: &ThemePalette) -> Color {
    Color {
        a: 0.34,
        ..p.accent_primary
    }
}

#[must_use]
fn play_cta_pulse_metrics(pulse: f32) -> (f32, f32, f32) {
    let clamped = pulse.clamp(0.0, 1.0);
    let cta_size = PLAY_CTA_SIZE + clamped * 4.0;
    let glyph_size = IconSize::XL + clamped * 2.0;
    let ring_width = 1.0 + clamped * 2.0;
    (cta_size, glyph_size, ring_width)
}

#[must_use]
fn seek_ms_from_x(cursor_x: f32, bounds_x: f32, bounds_width: f32, duration_ms: u64) -> u64 {
    if bounds_width <= 0.0 || duration_ms == 0 {
        return 0;
    }
    let ratio = ((cursor_x - bounds_x) / bounds_width).clamp(0.0, 1.0);
    (f64::from(ratio) * duration_ms as f64).round() as u64
}

#[must_use]
fn seek_ratio(position_ms: u64, duration_ms: u64) -> f32 {
    if duration_ms == 0 {
        return 0.0;
    }
    (position_ms as f64 / duration_ms as f64).clamp(0.0, 1.0) as f32
}

#[must_use]
fn volume_percent_from_x(cursor_x: f32, bounds_x: f32, bounds_width: f32) -> u8 {
    if bounds_width <= 0.0 {
        return 0;
    }
    let ratio = ((cursor_x - bounds_x) / bounds_width).clamp(0.0, 1.0);
    (ratio * 100.0).round() as u8
}

#[must_use]
fn clamped_thumb_x(fill_width: f32, bounds_width: f32, thumb_radius: f32) -> f32 {
    let min_x = thumb_radius.max(0.0);
    let max_x = (bounds_width - min_x).max(min_x);
    fill_width.clamp(min_x, max_x)
}

#[must_use]
fn heart_scale(elapsed: Duration, saving: bool, reduced_motion: bool) -> f32 {
    if reduced_motion {
        return 1.0;
    }
    let t = (elapsed.as_secs_f32() / Motion::DURATION_FAST.as_secs_f32()).clamp(0.0, 1.0);
    if t >= 1.0 {
        return 1.0;
    }
    if saving {
        if t < 0.45 {
            Motion::lerp_f32(1.0, 1.18, Motion::ease_out_cubic(t / 0.45))
        } else {
            Motion::lerp_f32(1.18, 1.0, Motion::ease_out_cubic((t - 0.45) / 0.55))
        }
    } else {
        Motion::lerp_f32(0.88, 1.0, Motion::ease_out_cubic(t))
    }
}

#[derive(Debug, Default)]
struct HoverTransition {
    active: bool,
    from: f32,
    to: f32,
    started_at: Option<Instant>,
}

impl HoverTransition {
    fn set_active(&mut self, next_active: bool, reduced_motion: bool, now: Instant) -> bool {
        if self.active == next_active {
            return false;
        }
        let current = self.value(reduced_motion, now);
        self.active = next_active;
        if reduced_motion {
            self.from = if next_active { 1.0 } else { 0.0 };
            self.to = self.from;
            self.started_at = None;
            return false;
        }
        self.from = current;
        self.to = if next_active { 1.0 } else { 0.0 };
        self.started_at = Some(now);
        true
    }

    #[must_use]
    fn value(&self, reduced_motion: bool, now: Instant) -> f32 {
        if reduced_motion {
            return if self.active { 1.0 } else { 0.0 };
        }
        let Some(started) = self.started_at else {
            return if self.active { 1.0 } else { 0.0 };
        };
        let t = (now.saturating_duration_since(started).as_secs_f32()
            / Motion::DURATION_FAST.as_secs_f32())
        .clamp(0.0, 1.0);
        if t >= 1.0 {
            self.to
        } else {
            Motion::lerp_f32(self.from, self.to, Motion::ease_out_cubic(t))
        }
    }

    #[must_use]
    fn is_animating(&self, reduced_motion: bool, now: Instant) -> bool {
        !reduced_motion
            && self
                .started_at
                .is_some_and(|s| now.saturating_duration_since(s) < Motion::DURATION_FAST)
    }
}

// ============================================================================
// Canvas Programs: 120fps Seekbar & Smooth Volume Slider
// ============================================================================

#[derive(Debug)]
struct SeekbarProgram {
    position_ms: u64,
    duration_ms: u64,
    is_scrubbing: bool,
    enabled: bool,
    reduced_motion: bool,
    palette: &'static ThemePalette,
}

#[derive(Debug, Default)]
struct SeekbarLocalState {
    hovered: bool,
    last_hover_ms: Option<u64>,
    transition: HoverTransition,
}

impl SeekbarProgram {
    fn ms_from_cursor(&self, bounds: Rectangle, cursor_x: f32) -> u64 {
        seek_ms_from_x(cursor_x, bounds.x, bounds.width, self.duration_ms)
    }
}

impl canvas::Program<UiMessage> for SeekbarProgram {
    type State = SeekbarLocalState;

    fn update(
        &self,
        local: &mut Self::State,
        event: &canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<UiMessage>> {
        let now = Instant::now();
        if !self.enabled {
            local.hovered = false;
            local.last_hover_ms = None;
            local.transition.set_active(false, self.reduced_motion, now);
            return None;
        }

        match event {
            canvas::Event::Window(window::Event::RedrawRequested(frame_now)) => {
                let active = local.hovered || self.is_scrubbing;
                local
                    .transition
                    .set_active(active, self.reduced_motion, *frame_now);
                if local
                    .transition
                    .is_animating(self.reduced_motion, *frame_now)
                {
                    return Some(canvas::Action::request_redraw());
                }
            }
            canvas::Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                if self.is_scrubbing {
                    local.transition.set_active(true, self.reduced_motion, now);
                    if let Some(pos) = cursor.position() {
                        let ms = self.ms_from_cursor(bounds, pos.x);
                        return Some(canvas::Action::publish(UiMessage::SeekScrubMove(ms)));
                    }
                    return None;
                }
                if let Some(pos) = cursor.position_in(bounds) {
                    local.hovered = true;
                    let started_anim = local.transition.set_active(true, self.reduced_motion, now);
                    let ms = self.ms_from_cursor(bounds, bounds.x + pos.x);
                    if local.last_hover_ms != Some(ms) {
                        local.last_hover_ms = Some(ms);
                        return Some(canvas::Action::publish(UiMessage::SeekHover(Some(ms))));
                    }
                    if started_anim {
                        return Some(canvas::Action::request_redraw());
                    }
                } else if local.hovered {
                    local.hovered = false;
                    local.last_hover_ms = None;
                    local.transition.set_active(false, self.reduced_motion, now);
                    return Some(canvas::Action::publish(UiMessage::SeekHover(None)));
                }
            }
            canvas::Event::Mouse(mouse::Event::CursorLeft) if !self.is_scrubbing => {
                if local.hovered {
                    local.hovered = false;
                    local.last_hover_ms = None;
                    local.transition.set_active(false, self.reduced_motion, now);
                    return Some(canvas::Action::publish(UiMessage::SeekHover(None)));
                }
            }
            canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if let Some(pos) = cursor.position_in(bounds) {
                    local.hovered = true;
                    local.transition.set_active(true, self.reduced_motion, now);
                    let ms = self.ms_from_cursor(bounds, bounds.x + pos.x);
                    return Some(
                        canvas::Action::publish(UiMessage::SeekScrubStart(ms)).and_capture(),
                    );
                }
            }
            canvas::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                if self.is_scrubbing =>
            {
                let still_hovered = cursor.is_over(bounds);
                local.hovered = still_hovered;
                local
                    .transition
                    .set_active(still_hovered, self.reduced_motion, now);
                let ms = cursor
                    .position()
                    .map_or(self.position_ms, |pos| self.ms_from_cursor(bounds, pos.x));
                return Some(canvas::Action::publish(UiMessage::SeekScrubCommit(ms)).and_capture());
            }
            canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right))
                if self.is_scrubbing =>
            {
                let still_hovered = cursor.is_over(bounds);
                local.hovered = still_hovered;
                local
                    .transition
                    .set_active(still_hovered, self.reduced_motion, now);
                return Some(canvas::Action::publish(UiMessage::SeekScrubCancel).and_capture());
            }
            _ => {}
        }

        None
    }

    fn draw(
        &self,
        local: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Vec<Geometry<Renderer>> {
        let p = self.palette;
        let mut frame = Frame::new(renderer, bounds.size());
        let active = self.enabled && (local.hovered || self.is_scrubbing || cursor.is_over(bounds));
        let hover_t = if !self.enabled {
            0.0
        } else if local.transition.active == active {
            local.transition.value(self.reduced_motion, Instant::now())
        } else if active {
            1.0
        } else {
            0.0
        };

        let rail_height = Motion::lerp_f32(4.0, 6.0, hover_t);
        let rail_y = (bounds.height - rail_height) * 0.5;
        let radius = border::Radius::from(rail_height * 0.5);

        let track_path = Path::rounded_rectangle(
            Point::new(0.0, rail_y),
            Size::new(bounds.width, rail_height),
            radius,
        );
        frame.fill(&track_path, seekbar_track_color(p));

        let ratio = if self.enabled {
            seek_ratio(self.position_ms, self.duration_ms)
        } else {
            0.0
        };
        let fill_w = (bounds.width * ratio).max(0.0);

        if fill_w > 0.0 {
            let fill_color = Motion::lerp_color(p.accent_primary, p.accent_hover, hover_t);
            let fill_path = Path::rounded_rectangle(
                Point::new(0.0, rail_y),
                Size::new(fill_w, rail_height),
                radius,
            );
            frame.fill(&fill_path, fill_color);
        }

        if hover_t > 0.01 {
            let target_r = if self.is_scrubbing { 7.0 } else { 6.0 };
            let thumb_r = Motion::lerp_f32(0.0, target_r, hover_t);
            let thumb_x = clamped_thumb_x(fill_w, bounds.width, target_r);
            let center = Point::new(thumb_x, bounds.height * 0.5);
            if self.is_scrubbing {
                let halo_r = Motion::lerp_f32(0.0, 10.0, hover_t);
                let ring = accent_ring_color(p);
                let halo_color = Color {
                    a: ring.a * hover_t,
                    ..ring
                };
                frame.fill(&Path::circle(center, halo_r), halo_color);
            }
            let thumb_color = Color {
                a: hover_t,
                ..p.text_primary
            };
            frame.fill(&Path::circle(center, thumb_r), thumb_color);
        }

        vec![frame.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        local: &Self::State,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if !self.enabled {
            mouse::Interaction::default()
        } else if self.is_scrubbing {
            mouse::Interaction::Grabbing
        } else if local.hovered || cursor.is_over(bounds) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }
}

#[derive(Debug)]
struct VolumeProgram {
    volume_percent: u8,
    muted: bool,
    enabled: bool,
    is_dragging: bool,
    reduced_motion: bool,
    palette: &'static ThemePalette,
}

#[derive(Debug, Default)]
struct VolumeLocalState {
    hovered: bool,
    transition: HoverTransition,
}

impl VolumeProgram {
    fn vol_from_cursor(bounds: Rectangle, cursor_x: f32) -> u8 {
        volume_percent_from_x(cursor_x, bounds.x, bounds.width)
    }
}

impl canvas::Program<UiMessage> for VolumeProgram {
    type State = VolumeLocalState;

    fn update(
        &self,
        local: &mut Self::State,
        event: &canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<UiMessage>> {
        let now = Instant::now();
        if !self.enabled {
            local.hovered = false;
            local.transition.set_active(false, self.reduced_motion, now);
            return None;
        }

        match event {
            canvas::Event::Window(window::Event::RedrawRequested(frame_now)) => {
                let active = local.hovered || self.is_dragging;
                local
                    .transition
                    .set_active(active, self.reduced_motion, *frame_now);
                if local
                    .transition
                    .is_animating(self.reduced_motion, *frame_now)
                {
                    return Some(canvas::Action::request_redraw());
                }
            }
            canvas::Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                let over = cursor.is_over(bounds);
                local.hovered = over;
                let started_anim =
                    local
                        .transition
                        .set_active(over || self.is_dragging, self.reduced_motion, now);
                if self.is_dragging
                    && let Some(pos) = cursor.position()
                {
                    let vol = Self::vol_from_cursor(bounds, pos.x);
                    return Some(canvas::Action::publish(UiMessage::VolumeDragMove(vol)));
                }
                if started_anim {
                    return Some(canvas::Action::request_redraw());
                }
            }
            canvas::Event::Mouse(mouse::Event::CursorLeft) => {
                local.hovered = false;
                if local
                    .transition
                    .set_active(self.is_dragging, self.reduced_motion, now)
                {
                    return Some(canvas::Action::request_redraw());
                }
            }
            canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if let Some(pos) = cursor.position_in(bounds) {
                    local.hovered = true;
                    local.transition.set_active(true, self.reduced_motion, now);
                    let vol = Self::vol_from_cursor(bounds, bounds.x + pos.x);
                    return Some(
                        canvas::Action::publish(UiMessage::VolumeDragStart(vol)).and_capture(),
                    );
                }
            }
            canvas::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                if self.is_dragging =>
            {
                let still_hovered = cursor.is_over(bounds);
                local.hovered = still_hovered;
                local
                    .transition
                    .set_active(still_hovered, self.reduced_motion, now);
                let vol = cursor.position().map_or(self.volume_percent, |pos| {
                    Self::vol_from_cursor(bounds, pos.x)
                });
                return Some(canvas::Action::publish(UiMessage::VolumeDragEnd(vol)).and_capture());
            }
            _ => {}
        }

        None
    }

    fn draw(
        &self,
        local: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Vec<Geometry<Renderer>> {
        let p = self.palette;
        let mut frame = Frame::new(renderer, bounds.size());
        let active = self.enabled && (local.hovered || self.is_dragging || cursor.is_over(bounds));
        let hover_t = if !self.enabled {
            0.0
        } else if local.transition.active == active {
            local.transition.value(self.reduced_motion, Instant::now())
        } else if active {
            1.0
        } else {
            0.0
        };

        let rail_height = Motion::lerp_f32(4.0, 6.0, hover_t);
        let rail_y = (bounds.height - rail_height) * 0.5;
        let radius = border::Radius::from(rail_height * 0.5);

        let track_path = Path::rounded_rectangle(
            Point::new(0.0, rail_y),
            Size::new(bounds.width, rail_height),
            radius,
        );
        frame.fill(&track_path, seekbar_track_color(p));

        let ratio = (f32::from(self.volume_percent.min(100)) / 100.0).clamp(0.0, 1.0);
        let fill_w = (bounds.width * ratio).max(0.0);

        if fill_w > 0.0 {
            let fill_color = if !self.enabled || self.muted {
                p.text_muted
            } else {
                Motion::lerp_color(p.accent_primary, p.accent_hover, hover_t)
            };
            let fill_path = Path::rounded_rectangle(
                Point::new(0.0, rail_y),
                Size::new(fill_w, rail_height),
                radius,
            );
            frame.fill(&fill_path, fill_color);
        }

        if hover_t > 0.01 {
            let target_r = if self.is_dragging { 6.5 } else { 5.5 };
            let thumb_r = Motion::lerp_f32(0.0, target_r, hover_t);
            let thumb_x = clamped_thumb_x(fill_w, bounds.width, target_r);
            let center = Point::new(thumb_x, bounds.height * 0.5);
            if self.is_dragging {
                let halo_r = Motion::lerp_f32(0.0, 9.0, hover_t);
                let ring = accent_ring_color(p);
                let halo_color = Color {
                    a: ring.a * hover_t,
                    ..ring
                };
                frame.fill(&Path::circle(center, halo_r), halo_color);
            }
            let thumb_color = Color {
                a: hover_t,
                ..p.text_primary
            };
            frame.fill(&Path::circle(center, thumb_r), thumb_color);
        }

        vec![frame.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        local: &Self::State,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if !self.enabled {
            mouse::Interaction::default()
        } else if self.is_dragging {
            mouse::Interaction::Grabbing
        } else if local.hovered || cursor.is_over(bounds) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }
}

// ============================================================================
// Shared Small Button & Tooltip Helpers
// ============================================================================

fn view_transport_icon_button<'a>(
    p: &'static ThemePalette,
    icon_id: IconId,
    icon_size: f32,
    on_press: Option<UiMessage>,
    tip_text: &'a str,
) -> Element<'a, UiMessage> {
    let color = if on_press.is_some() {
        p.text_primary
    } else {
        p.text_disabled
    };

    let mut btn = button(
        container(icons::icon(icon_id, icon_size, color))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center),
    )
    .width(Length::Fixed(CONTROL_BTN_SIZE))
    .height(Length::Fixed(CONTROL_BTN_SIZE))
    .padding(0)
    .style(pill_ghost_button_style(p));

    if let Some(msg) = on_press {
        btn = btn.on_press(msg);
    }

    with_text_tooltip(p, btn, tip_text)
}

fn view_toggle_icon_button<'a>(
    p: &'static ThemePalette,
    icon_id: IconId,
    icon_size: f32,
    active: bool,
    active_color: Color,
    on_press: Option<UiMessage>,
    tip_text: &'a str,
) -> Element<'a, UiMessage> {
    let icon_color = if on_press.is_none() {
        p.text_disabled
    } else if active {
        active_color
    } else {
        p.text_secondary
    };

    let dot_color = if active {
        active_color
    } else {
        Color::TRANSPARENT
    };

    let dot = container(
        Space::new()
            .width(Length::Fixed(ACTIVE_DOT_SIZE))
            .height(Length::Fixed(ACTIVE_DOT_SIZE)),
    )
    .width(Length::Fixed(ACTIVE_DOT_SIZE))
    .height(Length::Fixed(ACTIVE_DOT_SIZE))
    .style(move |_theme: &Theme| container::Style {
        background: Some(Background::Color(dot_color)),
        border: Radius::border(Color::TRANSPARENT, 0.0, Radius::PILL),
        ..container::Style::default()
    });

    let inner = column![icons::icon(icon_id, icon_size, icon_color), dot,]
        .spacing(Spacing::XXS)
        .align_x(Horizontal::Center)
        .width(Length::Fill)
        .height(Length::Fill);

    let centered = container(inner)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding {
            top: 4.0,
            right: 0.0,
            bottom: 2.0,
            left: 0.0,
        })
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center);

    let mut btn = button(centered)
        .width(Length::Fixed(CONTROL_BTN_SIZE))
        .height(Length::Fixed(CONTROL_BTN_SIZE))
        .padding(0)
        .style(pill_ghost_button_style(p));

    if let Some(msg) = on_press {
        btn = btn.on_press(msg);
    }

    with_text_tooltip(p, btn, tip_text)
}

fn with_text_tooltip<'a>(
    p: &'static ThemePalette,
    target: impl Into<Element<'a, UiMessage>>,
    tip_text: impl text::IntoFragment<'a>,
) -> Element<'a, UiMessage> {
    let tip = container(
        Typography::text(tip_text, Typography::CAPTION)
            .color(p.text_primary)
            .wrapping(text::Wrapping::None),
    )
    .padding(Padding::from([Spacing::XS, Spacing::SM]))
    .style(hover_pill_tooltip_style(p));

    tooltip(target, tip, tooltip::Position::Top)
        .gap(Spacing::SM)
        .delay(Duration::from_millis(350))
        .into()
}

fn hover_pill_tooltip_style(p: &'static ThemePalette) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        background: Some(Background::Color(p.bg_overlay_panel)),
        text_color: Some(p.text_primary),
        border: Radius::border(p.border_strong, 1.0, Radius::XS),
        shadow: Elevation::overlay_shadow(p),
        snap: true,
    }
}

fn pill_ghost_button_style(
    p: &'static ThemePalette,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let (bg, text_color) = match status {
            button::Status::Active => (None, p.text_secondary),
            button::Status::Hovered => (Some(Background::Color(p.bg_hover)), p.text_primary),
            button::Status::Pressed => (Some(Background::Color(p.bg_active)), p.text_primary),
            button::Status::Disabled => (None, p.text_disabled),
        };
        button::Style {
            background: bg,
            text_color,
            border: Radius::border(Color::TRANSPARENT, 0.0, Radius::PILL),
            shadow: Elevation::NONE,
            snap: true,
        }
    }
}

fn transparent_button_style(
    p: &'static ThemePalette,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, _status| button::Style {
        background: None,
        text_color: p.text_primary,
        border: Radius::border(Color::TRANSPARENT, 0.0, Radius::MD),
        shadow: Elevation::NONE,
        snap: true,
    }
}

fn link_primary_button_style(
    p: &'static ThemePalette,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let text_color = match status {
            button::Status::Hovered | button::Status::Pressed => p.accent_hover,
            button::Status::Active => p.text_primary,
            button::Status::Disabled => p.text_disabled,
        };
        button::Style {
            background: None,
            text_color,
            border: Radius::border(Color::TRANSPARENT, 0.0, Radius::NONE),
            shadow: Elevation::NONE,
            snap: true,
        }
    }
}

fn link_secondary_button_style(
    p: &'static ThemePalette,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let text_color = match status {
            button::Status::Hovered | button::Status::Pressed => p.text_primary,
            button::Status::Active => p.text_secondary,
            button::Status::Disabled => p.text_disabled,
        };
        button::Style {
            background: None,
            text_color,
            border: Radius::border(Color::TRANSPARENT, 0.0, Radius::NONE),
            shadow: Elevation::NONE,
            snap: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seek_ms_from_x_clamps_bounds_and_handles_zero_width() {
        assert_eq!(seek_ms_from_x(50.0, 0.0, 0.0, 180_000), 0);
        assert_eq!(seek_ms_from_x(50.0, 0.0, 200.0, 0), 0);
        assert_eq!(seek_ms_from_x(10.0, 50.0, 200.0, 180_000), 0);
        assert_eq!(seek_ms_from_x(150.0, 50.0, 200.0, 180_000), 90_000);
        assert_eq!(seek_ms_from_x(400.0, 50.0, 200.0, 180_000), 180_000);
    }

    #[test]
    fn seek_ratio_clamps_to_unit_interval() {
        assert_eq!(seek_ratio(0, 0), 0.0);
        assert_eq!(seek_ratio(50_000, 0), 0.0);
        assert!((seek_ratio(45_000, 180_000) - 0.25).abs() < 1e-6);
        assert_eq!(seek_ratio(250_000, 180_000), 1.0);
    }

    #[test]
    fn volume_percent_from_x_clamps_zero_to_hundred() {
        assert_eq!(volume_percent_from_x(10.0, 0.0, 0.0), 0);
        assert_eq!(volume_percent_from_x(-20.0, 10.0, 100.0), 0);
        assert_eq!(volume_percent_from_x(60.0, 10.0, 100.0), 50);
        assert_eq!(volume_percent_from_x(150.0, 10.0, 100.0), 100);
    }

    #[test]
    fn clamped_thumb_x_keeps_knob_inside_rail() {
        assert_eq!(clamped_thumb_x(0.0, 200.0, 6.0), 6.0);
        assert_eq!(clamped_thumb_x(100.0, 200.0, 6.0), 100.0);
        assert_eq!(clamped_thumb_x(200.0, 200.0, 6.0), 194.0);
        assert_eq!(clamped_thumb_x(2.0, 8.0, 6.0), 6.0);
    }

    #[test]
    fn heart_scale_respects_reduced_motion_and_peaks_on_save() {
        assert_eq!(heart_scale(Duration::from_millis(50), true, true), 1.0);
        let peak = heart_scale(Duration::from_millis(54), true, false);
        assert!(peak > 1.15 && peak <= 1.181);
        assert_eq!(heart_scale(Duration::from_millis(120), true, false), 1.0);
    }

    #[test]
    fn hover_transition_interpolates_and_respects_reduced_motion() {
        let t0 = Instant::now();
        let mut tr = HoverTransition::default();
        assert!(!tr.set_active(true, true, t0));
        assert_eq!(tr.value(true, t0), 1.0);

        let mut anim = HoverTransition::default();
        assert!(anim.set_active(true, false, t0));
        assert!(anim.is_animating(false, t0 + Duration::from_millis(40)));
        let mid = anim.value(false, t0 + Duration::from_millis(60));
        assert!(mid > 0.0 && mid < 1.0);
        assert_eq!(anim.value(false, t0 + Motion::DURATION_FAST), 1.0);
        assert!(!anim.is_animating(false, t0 + Motion::DURATION_FAST));
    }

    #[test]
    fn play_cta_pulse_metrics_fit_inside_fixed_wrapper() {
        let (idle_size, idle_glyph, idle_ring) = play_cta_pulse_metrics(0.0);
        assert_eq!(idle_size, PLAY_CTA_SIZE);
        assert_eq!(idle_glyph, IconSize::XL);
        assert_eq!(idle_ring, 1.0);

        let (peak_size, peak_glyph, peak_ring) = play_cta_pulse_metrics(1.0);
        assert!(peak_size <= PLAY_CTA_WRAPPER_SIZE);
        assert!(peak_glyph > idle_glyph);
        assert!(peak_ring > idle_ring);
    }

    #[test]
    fn seekbar_track_color_adapts_to_dark_and_light_themes() {
        for id in themes::ALL_THEMES {
            let p = themes::palette(id);
            let rail = seekbar_track_color(p);
            let ring = accent_ring_color(p);
            assert!(rail.a > 0.10 && rail.a < 0.25);
            assert!((ring.a - 0.34).abs() < 1e-6);
            if p.is_light {
                assert!(rail.r < 0.25);
            } else {
                assert!(rail.r > 0.85);
            }
        }
    }
}
