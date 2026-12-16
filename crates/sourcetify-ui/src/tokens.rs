//! Sourcetify design tokens, themeable palette contract, Windows-safe fonts,
//! motion curves, and `iced 0.14` widget style helpers.
//!
//! Canonical source of truth matching `docs/design/01-tokens-and-theme.md` and Phase 4 themeability.

use std::time::Duration;

use iced::border::Radius as IcedRadius;
use iced::widget::text::{self, IntoFragment};
use iced::widget::{button, container, scrollable, slider, text_input};
use iced::{Background, Border, Color, Font, Padding, Pixels, Shadow, Theme, Vector, font, theme};
use sourcetify_core::NotificationLevel;

/// Constructs an opaque [`Color`] from 8-bit sRGB channels.
#[must_use]
pub const fn rgb8(r: u8, g: u8, b: u8) -> Color {
    Color {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a: 1.0,
    }
}

/// Constructs a translucent [`Color`] from 8-bit sRGB channels and normalized alpha `0.0..=1.0`.
#[must_use]
pub const fn rgba8(r: u8, g: u8, b: u8, a: f32) -> Color {
    Color {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a,
    }
}

/// Complete themeable color contract consumed by all Sourcetify UI modules and `themes.rs`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThemePalette {
    pub bg_canvas: Color,
    pub bg_surface: Color,
    pub bg_elevated: Color,
    pub bg_hover: Color,
    pub bg_active: Color,
    pub bg_sticky_header: Color,
    pub bg_overlay_panel: Color,
    pub scrim_modal: Color,
    pub text_primary: Color,
    pub text_secondary: Color,
    pub text_muted: Color,
    pub text_disabled: Color,
    pub text_on_accent: Color,
    pub border_subtle: Color,
    pub border_default: Color,
    pub border_strong: Color,
    pub accent_primary: Color,
    pub accent_hover: Color,
    pub accent_pressed: Color,
    pub accent_soft: Color,
    pub connect_blue: Color,
    pub connect_soft: Color,
    pub status_success: Color,
    pub status_warning: Color,
    pub status_error: Color,
    pub status_info: Color,
    pub is_light: bool,
}

/// Default **Obsidian Emerald** palette instance.
pub const OBSIDIAN_EMERALD_PALETTE: ThemePalette = ThemePalette {
    bg_canvas: rgb8(9, 11, 14),
    bg_surface: rgb8(14, 17, 22),
    bg_elevated: rgb8(20, 24, 32),
    bg_hover: rgb8(27, 32, 43),
    bg_active: rgb8(35, 42, 56),
    bg_sticky_header: rgba8(14, 17, 22, 0.94),
    bg_overlay_panel: rgb8(22, 27, 36),
    scrim_modal: rgba8(5, 7, 10, 0.74),
    text_primary: rgb8(243, 246, 250),
    text_secondary: rgb8(160, 170, 184),
    text_muted: rgb8(102, 112, 128),
    text_disabled: rgb8(74, 82, 96),
    text_on_accent: rgb8(6, 19, 13),
    border_subtle: rgba8(255, 255, 255, 0.06),
    border_default: rgba8(255, 255, 255, 0.10),
    border_strong: rgba8(255, 255, 255, 0.16),
    accent_primary: rgb8(16, 217, 139),
    accent_hover: rgb8(46, 232, 160),
    accent_pressed: rgb8(11, 184, 117),
    accent_soft: rgba8(16, 217, 139, 0.14),
    connect_blue: rgb8(24, 226, 153),
    connect_soft: rgba8(24, 226, 153, 0.16),
    status_success: rgb8(16, 217, 139),
    status_warning: rgb8(245, 183, 49),
    status_error: rgb8(240, 82, 82),
    status_info: rgb8(78, 168, 255),
    is_light: false,
};

/// Legacy static Obsidian & Mint color palette constants (default theme).
pub struct Palette;

impl Palette {
    pub const BG_CANVAS: Color = OBSIDIAN_EMERALD_PALETTE.bg_canvas;
    pub const BG_SURFACE: Color = OBSIDIAN_EMERALD_PALETTE.bg_surface;
    pub const BG_ELEVATED: Color = OBSIDIAN_EMERALD_PALETTE.bg_elevated;
    pub const BG_ELEVATED_HOVER: Color = OBSIDIAN_EMERALD_PALETTE.bg_hover;
    pub const BG_ELEVATED_ACTIVE: Color = OBSIDIAN_EMERALD_PALETTE.bg_active;
    pub const BG_OVERLAY: Color = OBSIDIAN_EMERALD_PALETTE.bg_overlay_panel;
    pub const BG_STICKY_HEADER: Color = OBSIDIAN_EMERALD_PALETTE.bg_sticky_header;
    pub const SCRIM_MODAL: Color = OBSIDIAN_EMERALD_PALETTE.scrim_modal;
    pub const SCRIM_GRADIENT_END: Color = Self::BG_CANVAS;

    pub const TEXT_PRIMARY: Color = OBSIDIAN_EMERALD_PALETTE.text_primary;
    pub const TEXT_SECONDARY: Color = OBSIDIAN_EMERALD_PALETTE.text_secondary;
    pub const TEXT_MUTED: Color = OBSIDIAN_EMERALD_PALETTE.text_muted;
    pub const TEXT_DISABLED: Color = OBSIDIAN_EMERALD_PALETTE.text_disabled;
    pub const TEXT_ON_ACCENT: Color = OBSIDIAN_EMERALD_PALETTE.text_on_accent;

    pub const BORDER_SUBTLE: Color = OBSIDIAN_EMERALD_PALETTE.border_subtle;
    pub const BORDER_DEFAULT: Color = OBSIDIAN_EMERALD_PALETTE.border_default;
    pub const BORDER_STRONG: Color = OBSIDIAN_EMERALD_PALETTE.border_strong;
    pub const BORDER_FOCUS: Color = rgba8(16, 217, 139, 0.85);

    pub const ACCENT_PRIMARY: Color = OBSIDIAN_EMERALD_PALETTE.accent_primary;
    pub const ACCENT_HOVER: Color = OBSIDIAN_EMERALD_PALETTE.accent_hover;
    pub const ACCENT_PRESSED: Color = OBSIDIAN_EMERALD_PALETTE.accent_pressed;
    pub const ACCENT_SUBTLE: Color = OBSIDIAN_EMERALD_PALETTE.accent_soft;
    pub const ACCENT_RING: Color = rgba8(16, 217, 139, 0.28);

    pub const SEMANTIC_SUCCESS: Color = OBSIDIAN_EMERALD_PALETTE.status_success;
    pub const SEMANTIC_WARNING: Color = OBSIDIAN_EMERALD_PALETTE.status_warning;
    pub const SEMANTIC_WARNING_SUBTLE: Color = rgba8(245, 183, 49, 0.14);
    pub const SEMANTIC_ERROR: Color = OBSIDIAN_EMERALD_PALETTE.status_error;
    pub const SEMANTIC_ERROR_SUBTLE: Color = rgba8(240, 82, 82, 0.14);
    pub const SEMANTIC_INFO: Color = OBSIDIAN_EMERALD_PALETTE.status_info;
    pub const SEMANTIC_INFO_SUBTLE: Color = rgba8(78, 168, 255, 0.14);

    pub const CONNECT_ACTIVE: Color = OBSIDIAN_EMERALD_PALETTE.connect_blue;
    pub const CONNECT_ACTIVE_SUBTLE: Color = OBSIDIAN_EMERALD_PALETTE.connect_soft;
    pub const SEEKBAR_TRACK: Color = rgba8(255, 255, 255, 0.14);
    pub const WINDOW_CLOSE_HOVER: Color = rgb8(232, 17, 35);
}

/// Clamps an off-UI-thread extracted `[u8; 3]` dominant RGB color into a theme-appropriate
/// hero gradient tint (`0.18..=0.45` luminance for dark themes, `0.78..=0.92` pastel wash for light).
#[must_use]
pub fn clamp_dominant_tint_for_theme(rgb: [u8; 3], is_light: bool) -> Color {
    let r = f32::from(rgb[0]) / 255.0;
    let g = f32::from(rgb[1]) / 255.0;
    let b = f32::from(rgb[2]) / 255.0;

    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let mut l = (max + min) * 0.5;
    let d = max - min;

    let (h, mut s) = if d <= f32::EPSILON {
        (0.0, 0.0)
    } else {
        let s = if l > 0.5 {
            d / (2.0 - max - min)
        } else {
            d / (max + min)
        };
        let mut h = if (max - r).abs() <= f32::EPSILON {
            (g - b) / d + if g < b { 6.0 } else { 0.0 }
        } else if (max - g).abs() <= f32::EPSILON {
            (b - r) / d + 2.0
        } else {
            (r - g) / d + 4.0
        };
        h /= 6.0;
        (h, s)
    };

    if is_light {
        s = s.min(0.45);
        l = l.clamp(0.78, 0.92);
    } else {
        s = s.min(0.65);
        l = l.clamp(0.18, 0.45);
    }

    if s <= f32::EPSILON {
        return Color::from_rgb(l, l, l);
    }

    let q = if l < 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let p = 2.0 * l - q;

    let hue_to_rgb = |t_in: f32| -> f32 {
        let mut t = t_in;
        if t < 0.0 {
            t += 1.0;
        }
        if t > 1.0 {
            t -= 1.0;
        }
        if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        }
    };

    Color::from_rgb(
        hue_to_rgb(h + 1.0 / 3.0),
        hue_to_rgb(h),
        hue_to_rgb(h - 1.0 / 3.0),
    )
}

/// Dark-theme dominant-color header tint helper.
#[must_use]
pub fn clamp_dominant_tint(rgb: [u8; 3]) -> Color {
    clamp_dominant_tint_for_theme(rgb, false)
}

/// Windows-safe system font family tokens (guaranteed installed, Normal/Bold weights only).
pub struct Fonts;

#[cfg(target_os = "windows")]
impl Fonts {
    pub const UI_SANS: Font = Font::with_name("Segoe UI");
    pub const DISPLAY_SANS: Font = Font::with_name("Segoe UI");
    pub const MONO_TABULAR: Font = Font::with_name("Consolas");

    pub const UI_SANS_SEMIBOLD: Font = Font {
        weight: font::Weight::Bold,
        ..Self::UI_SANS
    };
    pub const UI_SANS_BOLD: Font = Font {
        weight: font::Weight::Bold,
        ..Self::UI_SANS
    };
    pub const MONO_TABULAR_MEDIUM: Font = Font {
        weight: font::Weight::Bold,
        ..Self::MONO_TABULAR
    };
}

#[cfg(not(target_os = "windows"))]
impl Fonts {
    pub const UI_SANS: Font = Font::DEFAULT;
    pub const DISPLAY_SANS: Font = Font::DEFAULT;
    pub const MONO_TABULAR: Font = Font::MONOSPACE;

    pub const UI_SANS_SEMIBOLD: Font = Font {
        weight: font::Weight::Bold,
        ..Self::UI_SANS
    };
    pub const UI_SANS_BOLD: Font = Font {
        weight: font::Weight::Bold,
        ..Self::UI_SANS
    };
    pub const MONO_TABULAR_MEDIUM: Font = Font {
        weight: font::Weight::Bold,
        ..Self::MONO_TABULAR
    };
}

/// Immutable type-scale entry specifying size, line height, and font face/weight.
#[derive(Debug, Clone, Copy)]
pub struct TypeStyle {
    pub size: f32,
    pub line_height: f32,
    pub font: Font,
}

/// Sourcetify typography scale (uses only `Weight::Normal` and `Weight::Bold`).
pub struct Typography;

impl Typography {
    pub const DISPLAY_HERO: TypeStyle = TypeStyle {
        size: 36.0,
        line_height: 42.0,
        font: Fonts::UI_SANS_BOLD,
    };
    pub const TITLE_PAGE: TypeStyle = TypeStyle {
        size: 24.0,
        line_height: 30.0,
        font: Fonts::UI_SANS_BOLD,
    };
    pub const TITLE_SECTION: TypeStyle = TypeStyle {
        size: 18.0,
        line_height: 24.0,
        font: Fonts::UI_SANS_BOLD,
    };
    pub const TITLE_CARD: TypeStyle = TypeStyle {
        size: 15.0,
        line_height: 20.0,
        font: Fonts::UI_SANS_BOLD,
    };
    pub const BODY_PRIMARY: TypeStyle = TypeStyle {
        size: 14.0,
        line_height: 20.0,
        font: Fonts::UI_SANS,
    };
    pub const BODY_SECONDARY: TypeStyle = TypeStyle {
        size: 13.0,
        line_height: 18.0,
        font: Fonts::UI_SANS,
    };
    pub const CAPTION: TypeStyle = TypeStyle {
        size: 12.0,
        line_height: 16.0,
        font: Fonts::UI_SANS,
    };
    pub const MICRO: TypeStyle = TypeStyle {
        size: 11.0,
        line_height: 14.0,
        font: Fonts::UI_SANS_BOLD,
    };
    pub const MONO_TIMESTAMP: TypeStyle = TypeStyle {
        size: 11.5,
        line_height: 14.0,
        font: Fonts::MONO_TABULAR,
    };
    pub const MONO_HUD: TypeStyle = TypeStyle {
        size: 11.0,
        line_height: 14.0,
        font: Fonts::MONO_TABULAR,
    };

    /// Builds an `iced::widget::Text` styled with the given [`TypeStyle`].
    #[must_use]
    pub fn text<'a>(content: impl IntoFragment<'a>, style: TypeStyle) -> iced::widget::Text<'a> {
        iced::widget::text(content)
            .size(style.size)
            .line_height(text::LineHeight::Absolute(Pixels(style.line_height)))
            .font(style.font)
    }
}

/// 4px/8px spatial rhythm constants.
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

/// Shared shell and O(1) virtualized list dimensions.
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

/// Corner radii tokens and `const` border constructor.
pub struct Radius;

impl Radius {
    pub const NONE: f32 = 0.0;
    pub const XS: f32 = 4.0;
    pub const SM: f32 = 6.0;
    pub const MD: f32 = 8.0;
    pub const LG: f32 = 12.0;
    pub const XL: f32 = 16.0;
    pub const PILL: f32 = 9999.0;

    #[must_use]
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

/// Elevation shadow policy (zero shadows inside scrollables; single shadow on Level 5 overlays).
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

    #[must_use]
    pub const fn overlay_shadow(p: &'static ThemePalette) -> Shadow {
        Shadow {
            color: rgba8(0, 0, 0, if p.is_light { 0.16 } else { 0.52 }),
            offset: Vector::new(0.0, 12.0),
            blur_radius: 24.0,
        }
    }
}

/// 120fps motion timing constants and pure easing helpers.
pub struct Motion;

impl Motion {
    pub const TARGET_FPS: u16 = 120;
    pub const FRAME_BUDGET_MS: f32 = 8.333;

    pub const DURATION_MICRO: Duration = Duration::from_millis(80);
    pub const DURATION_FAST: Duration = Duration::from_millis(120);
    pub const DURATION_BASE: Duration = Duration::from_millis(160);
    pub const DURATION_MAX: Duration = Duration::from_millis(180);

    #[inline]
    #[must_use]
    pub fn ease_out_cubic(t: f32) -> f32 {
        let u = 1.0 - t.clamp(0.0, 1.0);
        1.0 - u * u * u
    }

    #[inline]
    #[must_use]
    pub fn ease_out_expo(t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        if t >= 1.0 {
            1.0
        } else {
            1.0 - 2.0_f32.powf(-10.0 * t)
        }
    }

    #[inline]
    #[must_use]
    pub const fn lerp_f32(a: f32, b: f32, t: f32) -> f32 {
        let clamped = if t < 0.0 {
            0.0
        } else if t > 1.0 {
            1.0
        } else {
            t
        };
        a + (b - a) * clamped
    }

    #[inline]
    #[must_use]
    pub const fn lerp_color(a: Color, b: Color, t: f32) -> Color {
        Color {
            r: Self::lerp_f32(a.r, b.r, t),
            g: Self::lerp_f32(a.g, b.g, t),
            b: Self::lerp_f32(a.b, b.b, t),
            a: Self::lerp_f32(a.a, b.a, t),
        }
    }
}

/// Builds an `iced::Theme` from any [`ThemePalette`].
#[must_use]
pub fn sourcetify_theme_from_palette(name: &'static str, p: &'static ThemePalette) -> Theme {
    Theme::custom(
        name,
        theme::Palette {
            background: p.bg_canvas,
            text: p.text_primary,
            primary: p.accent_primary,
            success: p.status_success,
            warning: p.status_warning,
            danger: p.status_error,
        },
    )
}

/// Builds the default **Obsidian Emerald** `iced::Theme`.
#[must_use]
pub fn sourcetify_theme() -> Theme {
    sourcetify_theme_from_palette("Sourcetify Obsidian", &OBSIDIAN_EMERALD_PALETTE)
}

#[inline]
const fn accent_ring(p: &'static ThemePalette) -> Color {
    Color {
        a: 0.34,
        ..p.accent_primary
    }
}

#[inline]
const fn border_focus(p: &'static ThemePalette) -> Color {
    Color {
        a: 0.85,
        ..p.accent_primary
    }
}

#[inline]
const fn seekbar_rail_unfilled(p: &'static ThemePalette) -> Color {
    Color {
        a: if p.is_light { 0.16 } else { 0.14 },
        ..p.text_primary
    }
}

// ============================================================================
// Reusable Themeable `iced 0.14` Widget Style Helpers
// ============================================================================

/// L0 window canvas container style.
pub fn canvas_container(p: &'static ThemePalette) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        background: Some(Background::Color(p.bg_canvas)),
        text_color: Some(p.text_primary),
        border: Border::default(),
        shadow: Elevation::NONE,
        snap: true,
    }
}

/// L1 shell surface container style (sidebar, drawer, player bar).
pub fn surface_container(p: &'static ThemePalette) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        background: Some(Background::Color(p.bg_surface)),
        text_color: Some(p.text_primary),
        border: Border::default(),
        shadow: Elevation::NONE,
        snap: true,
    }
}

/// L1 shell surface container with a `1px` subtle structural border.
pub fn surface_bordered_container(p: &'static ThemePalette) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        background: Some(Background::Color(p.bg_surface)),
        text_color: Some(p.text_primary),
        border: Radius::border(p.border_subtle, 1.0, Radius::NONE),
        shadow: Elevation::NONE,
        snap: true,
    }
}

/// L2 elevated card/panel container (`Radius::LG`, subtle hairline, zero drop shadow).
pub fn card_container(p: &'static ThemePalette) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        background: Some(Background::Color(p.bg_elevated)),
        text_color: Some(p.text_primary),
        border: Radius::border(p.border_subtle, 1.0, Radius::LG),
        shadow: Elevation::NONE,
        snap: true,
    }
}

/// L3 elevated hovered card container.
pub fn card_hover_container(p: &'static ThemePalette) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        background: Some(Background::Color(p.bg_hover)),
        text_color: Some(p.text_primary),
        border: Radius::border(p.border_default, 1.0, Radius::LG),
        shadow: Elevation::NONE,
        snap: true,
    }
}

/// High-alpha scrolled sticky header container (no expensive backdrop blur).
pub fn sticky_header_container(p: &'static ThemePalette) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        background: Some(Background::Color(p.bg_sticky_header)),
        text_color: Some(p.text_primary),
        border: Radius::border(p.border_subtle, 1.0, Radius::NONE),
        shadow: Elevation::NONE,
        snap: true,
    }
}

/// L5 floating modal / command palette container (`Elevation::overlay_shadow`).
pub fn overlay_modal_container(p: &'static ThemePalette) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        background: Some(Background::Color(p.bg_overlay_panel)),
        text_color: Some(p.text_primary),
        border: Radius::border(p.border_strong, 1.0, Radius::XL),
        shadow: Elevation::overlay_shadow(p),
        snap: true,
    }
}

/// L5 floating popover / context menu container (`Radius::LG`, `Elevation::overlay_shadow`).
pub fn overlay_popover_container(p: &'static ThemePalette) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        background: Some(Background::Color(p.bg_overlay_panel)),
        text_color: Some(p.text_primary),
        border: Radius::border(p.border_strong, 1.0, Radius::LG),
        shadow: Elevation::overlay_shadow(p),
        snap: true,
    }
}

/// Modal dimming scrim container.
pub fn scrim_container(p: &'static ThemePalette) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        background: Some(Background::Color(p.scrim_modal)),
        text_color: None,
        border: Border::default(),
        shadow: Elevation::NONE,
        snap: true,
    }
}

/// Pill badge tinted with the active theme's primary accent.
pub fn pill_accent_container(p: &'static ThemePalette) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        background: Some(Background::Color(p.accent_soft)),
        text_color: Some(p.accent_primary),
        border: Radius::border(accent_ring(p), 1.0, Radius::PILL),
        shadow: Elevation::NONE,
        snap: true,
    }
}

/// Pill badge for active Spotify Connect device indicator.
pub fn pill_connect_container(p: &'static ThemePalette) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        background: Some(Background::Color(p.connect_soft)),
        text_color: Some(p.connect_blue),
        border: Radius::border(
            Color {
                a: 0.34,
                ..p.connect_blue
            },
            1.0,
            Radius::PILL,
        ),
        shadow: Elevation::NONE,
        snap: true,
    }
}

/// Neutral pill badge / keycap container.
pub fn pill_neutral_container(p: &'static ThemePalette) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        background: Some(Background::Color(p.bg_elevated)),
        text_color: Some(p.text_secondary),
        border: Radius::border(p.border_default, 1.0, Radius::PILL),
        shadow: Elevation::NONE,
        snap: true,
    }
}

/// Compact badge / HUD container (`Radius::SM`, `border_default`).
pub fn badge_hud_container(p: &'static ThemePalette) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        background: Some(Background::Color(p.bg_elevated)),
        text_color: Some(p.text_secondary),
        border: Radius::border(p.border_default, 1.0, Radius::SM),
        shadow: Elevation::NONE,
        snap: true,
    }
}

/// Placeholder artwork surface while image decodes off-UI-thread.
pub fn artwork_placeholder_container(
    p: &'static ThemePalette,
    radius: f32,
) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        background: Some(Background::Color(p.bg_active)),
        text_color: Some(p.text_muted),
        border: Radius::border(p.border_subtle, 1.0, radius),
        shadow: Elevation::NONE,
        snap: true,
    }
}

/// Semantic toast notification container (`Elevation::overlay_shadow`).
pub fn toast_container(
    p: &'static ThemePalette,
    level: NotificationLevel,
) -> impl Fn(&Theme) -> container::Style {
    let accent = match level {
        NotificationLevel::Info => p.status_info,
        NotificationLevel::Success => p.status_success,
        NotificationLevel::Warning => p.status_warning,
        NotificationLevel::Error => p.status_error,
    };
    let wash = Color { a: 0.14, ..accent };

    move |_theme| container::Style {
        background: Some(Background::Color(Motion::lerp_color(
            p.bg_overlay_panel,
            wash,
            if p.is_light { 0.12 } else { 0.35 },
        ))),
        text_color: Some(p.text_primary),
        border: Radius::border(accent, 1.0, Radius::MD),
        shadow: Elevation::overlay_shadow(p),
        snap: true,
    }
}

/// Primary accent CTA button (circular Play/Pause or pill primary button).
pub fn primary_accent_button(
    p: &'static ThemePalette,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let (bg, text_color) = match status {
            button::Status::Active => (p.accent_primary, p.text_on_accent),
            button::Status::Hovered => (p.accent_hover, p.text_on_accent),
            button::Status::Pressed => (p.accent_pressed, p.text_on_accent),
            button::Status::Disabled => (p.bg_active, p.text_disabled),
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color,
            border: Radius::border(Color::TRANSPARENT, 0.0, Radius::PILL),
            shadow: Elevation::NONE,
            snap: true,
        }
    }
}

/// Secondary bordered surface button (`Radius::SM`).
pub fn secondary_button(
    p: &'static ThemePalette,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let (bg, border_color, text_color) = match status {
            button::Status::Active => (p.bg_elevated, p.border_default, p.text_primary),
            button::Status::Hovered => (p.bg_hover, p.border_strong, p.text_primary),
            button::Status::Pressed => (p.bg_active, p.border_strong, p.text_primary),
            button::Status::Disabled => (p.bg_surface, p.border_subtle, p.text_disabled),
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color,
            border: Radius::border(border_color, 1.0, Radius::SM),
            shadow: Elevation::NONE,
            snap: true,
        }
    }
}

/// Transparent icon/link button with subtle hover fill.
pub fn ghost_icon_button(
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
            border: Radius::border(Color::TRANSPARENT, 0.0, Radius::SM),
            shadow: Elevation::NONE,
            snap: true,
        }
    }
}

/// Destructive action button (`Clear Cache`, `Sign Out`, `Cancel`).
pub fn danger_button(p: &'static ThemePalette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let soft_err = Color {
            a: 0.14,
            ..p.status_error
        };
        let (bg, border_color, text_color) = match status {
            button::Status::Active => (soft_err, p.status_error, p.status_error),
            button::Status::Hovered => (p.status_error, p.status_error, Palette::TEXT_PRIMARY),
            button::Status::Pressed => (p.status_error, p.border_strong, Palette::TEXT_PRIMARY),
            button::Status::Disabled => (p.bg_elevated, p.border_subtle, p.text_disabled),
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color,
            border: Radius::border(border_color, 1.0, Radius::SM),
            shadow: Elevation::NONE,
            snap: true,
        }
    }
}

/// Sidebar / tab navigation item button.
pub fn nav_item_button(
    p: &'static ThemePalette,
    active: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let (bg, text_color, border_color) = if active {
            match status {
                button::Status::Hovered | button::Status::Pressed => (
                    Some(Background::Color(p.bg_active)),
                    p.text_primary,
                    p.border_default,
                ),
                button::Status::Active | button::Status::Disabled => (
                    Some(Background::Color(p.bg_elevated)),
                    p.text_primary,
                    p.border_subtle,
                ),
            }
        } else {
            match status {
                button::Status::Active => (None, p.text_secondary, Color::TRANSPARENT),
                button::Status::Hovered => (
                    Some(Background::Color(p.bg_hover)),
                    p.text_primary,
                    Color::TRANSPARENT,
                ),
                button::Status::Pressed => (
                    Some(Background::Color(p.bg_active)),
                    p.text_primary,
                    Color::TRANSPARENT,
                ),
                button::Status::Disabled => (None, p.text_disabled, Color::TRANSPARENT),
            }
        };

        button::Style {
            background: bg,
            text_color,
            border: Radius::border(border_color, 1.0, Radius::SM),
            shadow: Elevation::NONE,
            snap: true,
        }
    }
}

/// Filter chip / pill button (`Radius::PILL`).
pub fn pill_filter_button(
    p: &'static ThemePalette,
    active: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let ring = accent_ring(p);
        let (bg, border_color, text_color) = if active {
            match status {
                button::Status::Hovered | button::Status::Pressed => {
                    (ring, p.accent_primary, p.accent_hover)
                }
                button::Status::Active | button::Status::Disabled => {
                    (p.accent_soft, ring, p.accent_primary)
                }
            }
        } else {
            match status {
                button::Status::Active => (p.bg_elevated, p.border_default, p.text_secondary),
                button::Status::Hovered => (p.bg_hover, p.border_strong, p.text_primary),
                button::Status::Pressed => (p.bg_active, p.border_strong, p.text_primary),
                button::Status::Disabled => (p.bg_surface, p.border_subtle, p.text_disabled),
            }
        };

        button::Style {
            background: Some(Background::Color(bg)),
            text_color,
            border: Radius::border(border_color, 1.0, Radius::PILL),
            shadow: Elevation::NONE,
            snap: true,
        }
    }
}

/// Virtualized track row button with zero-reflow hover/active/selected highlighting.
pub fn track_row_button(
    p: &'static ThemePalette,
    is_playing_track: bool,
    is_selected: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let (bg, border_color) = if is_selected {
            (Some(Background::Color(p.accent_soft)), accent_ring(p))
        } else if is_playing_track {
            (Some(Background::Color(p.bg_active)), p.border_subtle)
        } else {
            match status {
                button::Status::Hovered => {
                    (Some(Background::Color(p.bg_hover)), Color::TRANSPARENT)
                }
                button::Status::Pressed => {
                    (Some(Background::Color(p.bg_active)), Color::TRANSPARENT)
                }
                button::Status::Active | button::Status::Disabled => (None, Color::TRANSPARENT),
            }
        };

        button::Style {
            background: bg,
            text_color: if is_playing_track {
                p.accent_primary
            } else {
                p.text_primary
            },
            border: Radius::border(border_color, 1.0, Radius::SM),
            shadow: Elevation::NONE,
            snap: true,
        }
    }
}

/// Windows 11 custom titlebar caption control button (minimize / maximize / close).
pub fn window_control_button(
    p: &'static ThemePalette,
    is_close: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let (bg, text_color) = match status {
            button::Status::Active => (None, p.text_secondary),
            button::Status::Hovered if is_close => (
                Some(Background::Color(Palette::WINDOW_CLOSE_HOVER)),
                Palette::TEXT_PRIMARY,
            ),
            button::Status::Pressed if is_close => (
                Some(Background::Color(p.status_error)),
                Palette::TEXT_PRIMARY,
            ),
            button::Status::Hovered => (Some(Background::Color(p.bg_hover)), p.text_primary),
            button::Status::Pressed => (Some(Background::Color(p.bg_active)), p.text_primary),
            button::Status::Disabled => (None, p.text_disabled),
        };
        button::Style {
            background: bg,
            text_color,
            border: Border::default(),
            shadow: Elevation::NONE,
            snap: true,
        }
    }
}

/// Command palette / context menu row button.
pub fn list_item_button(
    p: &'static ThemePalette,
    selected: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let (bg, border_color) = if selected {
            (Some(Background::Color(p.accent_soft)), accent_ring(p))
        } else {
            match status {
                button::Status::Hovered => {
                    (Some(Background::Color(p.bg_hover)), Color::TRANSPARENT)
                }
                button::Status::Pressed => {
                    (Some(Background::Color(p.bg_active)), Color::TRANSPARENT)
                }
                button::Status::Active | button::Status::Disabled => (None, Color::TRANSPARENT),
            }
        };

        button::Style {
            background: bg,
            text_color: p.text_primary,
            border: Radius::border(border_color, 1.0, Radius::SM),
            shadow: Elevation::NONE,
            snap: true,
        }
    }
}

/// Minimalist `8px` pill-rounded scrollable style.
pub fn thin_scrollable(
    p: &'static ThemePalette,
) -> impl Fn(&Theme, scrollable::Status) -> scrollable::Style {
    move |_theme, status| {
        let base_rail = scrollable::Rail {
            background: None,
            border: Border::default(),
            scroller: scrollable::Scroller {
                background: Background::Color(p.bg_active),
                border: Radius::border(Color::TRANSPARENT, 0.0, Radius::PILL),
            },
        };

        let auto_scroll = scrollable::AutoScroll {
            background: Background::Color(p.bg_overlay_panel),
            border: Radius::border(p.border_strong, 1.0, Radius::PILL),
            shadow: Elevation::overlay_shadow(p),
            icon: p.text_primary,
        };

        match status {
            scrollable::Status::Active { .. } => scrollable::Style {
                container: container::Style::default(),
                vertical_rail: base_rail,
                horizontal_rail: base_rail,
                gap: None,
                auto_scroll,
            },
            scrollable::Status::Hovered {
                is_horizontal_scrollbar_hovered,
                is_vertical_scrollbar_hovered,
                ..
            } => {
                let hovered = scrollable::Rail {
                    background: Some(Background::Color(p.border_subtle)),
                    scroller: scrollable::Scroller {
                        background: Background::Color(p.text_muted),
                        ..base_rail.scroller
                    },
                    ..base_rail
                };
                scrollable::Style {
                    container: container::Style::default(),
                    vertical_rail: if is_vertical_scrollbar_hovered {
                        hovered
                    } else {
                        base_rail
                    },
                    horizontal_rail: if is_horizontal_scrollbar_hovered {
                        hovered
                    } else {
                        base_rail
                    },
                    gap: None,
                    auto_scroll,
                }
            }
            scrollable::Status::Dragged {
                is_horizontal_scrollbar_dragged,
                is_vertical_scrollbar_dragged,
                ..
            } => {
                let dragged = scrollable::Rail {
                    background: Some(Background::Color(p.border_subtle)),
                    scroller: scrollable::Scroller {
                        background: Background::Color(p.accent_primary),
                        ..base_rail.scroller
                    },
                    ..base_rail
                };
                scrollable::Style {
                    container: container::Style::default(),
                    vertical_rail: if is_vertical_scrollbar_dragged {
                        dragged
                    } else {
                        base_rail
                    },
                    horizontal_rail: if is_horizontal_scrollbar_dragged {
                        dragged
                    } else {
                        base_rail
                    },
                    gap: None,
                    auto_scroll,
                }
            }
        }
    }
}

/// Interactive slider style (volume slider & seekbar fallback).
pub fn accent_slider(p: &'static ThemePalette) -> impl Fn(&Theme, slider::Status) -> slider::Style {
    move |_theme, status| {
        let (active_fill, handle_radius, handle_bg) = match status {
            slider::Status::Active => (p.text_primary, 0.0, Color::TRANSPARENT),
            slider::Status::Hovered => (p.accent_primary, 6.0, p.text_primary),
            slider::Status::Dragged => (p.accent_hover, 7.0, p.accent_hover),
        };

        slider::Style {
            rail: slider::Rail {
                backgrounds: (
                    Background::Color(active_fill),
                    Background::Color(seekbar_rail_unfilled(p)),
                ),
                width: 4.0,
                border: Radius::border(Color::TRANSPARENT, 0.0, Radius::PILL),
            },
            handle: slider::Handle {
                shape: slider::HandleShape::Circle {
                    radius: handle_radius,
                },
                background: Background::Color(handle_bg),
                border_width: 0.0,
                border_color: Color::TRANSPARENT,
            },
        }
    }
}

/// 120fps seekbar slider style with accent fill and crisp circular handle on hover/drag.
pub fn seekbar_slider(
    p: &'static ThemePalette,
) -> impl Fn(&Theme, slider::Status) -> slider::Style {
    move |_theme, status| {
        let (active_fill, rail_width, handle_radius, handle_bg) = match status {
            slider::Status::Active => (p.accent_primary, 4.0, 0.0, Color::TRANSPARENT),
            slider::Status::Hovered => (p.accent_hover, 5.0, 6.0, p.text_primary),
            slider::Status::Dragged => (p.accent_hover, 5.0, 7.0, p.accent_hover),
        };

        slider::Style {
            rail: slider::Rail {
                backgrounds: (
                    Background::Color(active_fill),
                    Background::Color(seekbar_rail_unfilled(p)),
                ),
                width: rail_width,
                border: Radius::border(Color::TRANSPARENT, 0.0, Radius::PILL),
            },
            handle: slider::Handle {
                shape: slider::HandleShape::Circle {
                    radius: handle_radius,
                },
                background: Background::Color(handle_bg),
                border_width: 0.0,
                border_color: Color::TRANSPARENT,
            },
        }
    }
}

/// Themeable text input style with accent focus ring.
pub fn dark_text_input(
    p: &'static ThemePalette,
) -> impl Fn(&Theme, text_input::Status) -> text_input::Style {
    move |_theme, status| {
        let (bg, border_color, border_width, icon_color) = match status {
            text_input::Status::Active => (p.bg_elevated, p.border_default, 1.0, p.text_secondary),
            text_input::Status::Hovered => (p.bg_hover, p.border_strong, 1.0, p.text_primary),
            text_input::Status::Focused { .. } => {
                (p.bg_elevated, border_focus(p), 1.5, p.accent_primary)
            }
            text_input::Status::Disabled => (p.bg_surface, p.border_subtle, 1.0, p.text_disabled),
        };

        text_input::Style {
            background: Background::Color(bg),
            border: Radius::border(border_color, border_width, Radius::SM),
            icon: icon_color,
            placeholder: p.text_muted,
            value: p.text_primary,
            selection: accent_ring(p),
        }
    }
}

/// Standard stroke width for keyboard focus rings (`2.0px`).
pub const FOCUS_RING_WIDTH: f32 = 2.0;

/// Returns a `2.0px` focus-ring border with the active theme's accent color.
#[must_use]
pub const fn focus_ring_border(p: &'static ThemePalette, radius: f32) -> Border {
    Radius::border(border_focus(p), FOCUS_RING_WIDTH, radius)
}

/// Transparent wrapper container displaying a keyboard focus ring around a focused widget.
pub fn focus_ring_container(
    p: &'static ThemePalette,
    radius: f32,
) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        background: None,
        text_color: None,
        border: focus_ring_border(p, radius),
        shadow: Elevation::NONE,
        snap: true,
    }
}

/// Applies a `2.0px` focus-ring outline to any [`button::Style`] when `focused`.
#[must_use]
pub fn focused_button_style(
    p: &'static ThemePalette,
    mut base: button::Style,
    focused: bool,
) -> button::Style {
    if focused {
        base.border = Border {
            color: border_focus(p),
            width: FOCUS_RING_WIDTH,
            radius: base.border.radius,
        };
    }
    base
}

/// Secondary button variant that highlights with the keyboard focus ring when `focused`.
pub fn focus_secondary_button(
    p: &'static ThemePalette,
    focused: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| focused_button_style(p, secondary_button(p)(theme, status), focused)
}

/// Ghost icon button variant that highlights with the keyboard focus ring when `focused`.
pub fn focus_ghost_icon_button(
    p: &'static ThemePalette,
    focused: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| focused_button_style(p, ghost_icon_button(p)(theme, status), focused)
}

/// Computes the `[f32; 3]` bar heights (`5.0..=14.0` px) for the 3-bar active track equalizer.
///
/// When `reduced_motion` is `true`, returns a calm static triad `[7.0, 12.0, 9.0]`.
#[must_use]
pub fn equalizer_bar_heights(phase: f32, reduced_motion: bool) -> [f32; 3] {
    if reduced_motion {
        return [7.0, 12.0, 9.0];
    }
    [
        5.0 + 9.0 * (phase * 1.4).sin().abs(),
        5.0 + 9.0 * (phase * 1.8 + 1.1).sin().abs(),
        5.0 + 9.0 * (phase * 1.2 + 2.3).sin().abs(),
    ]
}

fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Computes the WCAG 2.1 relative luminance of an opaque sRGB [`Color`].
#[must_use]
pub fn relative_luminance(color: Color) -> f32 {
    0.2126 * srgb_to_linear(color.r)
        + 0.7152 * srgb_to_linear(color.g)
        + 0.0722 * srgb_to_linear(color.b)
}

/// Computes the WCAG 2.1 contrast ratio (`1.0..=21.0`) between two opaque colors.
#[must_use]
pub fn contrast_ratio(fg: Color, bg: Color) -> f32 {
    let l1 = relative_luminance(fg);
    let l2 = relative_luminance(bg);
    let (bright, dark) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (bright + 0.05) / (dark + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wcag_aa_contrast_on_l0_l1_l2_surfaces() {
        let surfaces = [
            ("L0 BG_CANVAS", OBSIDIAN_EMERALD_PALETTE.bg_canvas),
            ("L1 BG_SURFACE", OBSIDIAN_EMERALD_PALETTE.bg_surface),
            ("L2 BG_ELEVATED", OBSIDIAN_EMERALD_PALETTE.bg_elevated),
        ];

        for (name, bg) in surfaces {
            let primary_ratio = contrast_ratio(OBSIDIAN_EMERALD_PALETTE.text_primary, bg);
            assert!(
                primary_ratio >= 4.5,
                "TEXT_PRIMARY on {name} contrast {primary_ratio:.2} < 4.5"
            );

            let secondary_ratio = contrast_ratio(OBSIDIAN_EMERALD_PALETTE.text_secondary, bg);
            assert!(
                secondary_ratio >= 4.5,
                "TEXT_SECONDARY on {name} contrast {secondary_ratio:.2} < 4.5"
            );
        }

        let on_accent = contrast_ratio(
            OBSIDIAN_EMERALD_PALETTE.text_on_accent,
            OBSIDIAN_EMERALD_PALETTE.accent_primary,
        );
        assert!(
            on_accent >= 4.5,
            "TEXT_ON_ACCENT on ACCENT_PRIMARY contrast {on_accent:.2} < 4.5"
        );
    }

    #[test]
    fn fonts_never_use_unbundled_names_or_unsupported_weights() {
        let all_fonts = [
            Fonts::UI_SANS,
            Fonts::DISPLAY_SANS,
            Fonts::MONO_TABULAR,
            Fonts::UI_SANS_SEMIBOLD,
            Fonts::UI_SANS_BOLD,
            Fonts::MONO_TABULAR_MEDIUM,
            Typography::DISPLAY_HERO.font,
            Typography::TITLE_PAGE.font,
            Typography::TITLE_SECTION.font,
            Typography::TITLE_CARD.font,
            Typography::BODY_PRIMARY.font,
            Typography::BODY_SECONDARY.font,
            Typography::CAPTION.font,
            Typography::MICRO.font,
            Typography::MONO_TIMESTAMP.font,
            Typography::MONO_HUD.font,
        ];

        for f in all_fonts {
            assert!(
                matches!(f.weight, font::Weight::Normal | font::Weight::Bold),
                "disallowed weight {:?} on font {:?}",
                f.weight,
                f.family
            );
            assert_ne!(f.family, font::Family::Name("Inter"));
            assert_ne!(f.family, font::Family::Name("JetBrains Mono"));
        }

        #[cfg(target_os = "windows")]
        {
            assert_eq!(Fonts::UI_SANS.family, font::Family::Name("Segoe UI"));
            assert_eq!(Fonts::DISPLAY_SANS.family, font::Family::Name("Segoe UI"));
            assert_eq!(Fonts::MONO_TABULAR.family, font::Family::Name("Consolas"));
        }
    }

    #[test]
    fn equalizer_heights_respect_bounds_and_reduced_motion() {
        assert_eq!(equalizer_bar_heights(2.5, true), [7.0, 12.0, 9.0]);

        for step in 0..64 {
            let phase = step as f32 * 0.15;
            let bars = equalizer_bar_heights(phase, false);
            for height in bars {
                assert!(
                    (5.0..=14.0).contains(&height),
                    "bar height {height} out of expected 5.0..=14.0 range"
                );
            }
        }
    }

    #[test]
    fn focus_ring_helpers_apply_focus_border() {
        let p = &OBSIDIAN_EMERALD_PALETTE;
        let theme = sourcetify_theme();
        let focused = focus_secondary_button(p, true)(&theme, button::Status::Active);
        assert_eq!(focused.border.color, border_focus(p));
        assert_eq!(focused.border.width, FOCUS_RING_WIDTH);

        let unfocused = focus_secondary_button(p, false)(&theme, button::Status::Active);
        assert_eq!(unfocused.border.color, p.border_default);
        assert_eq!(unfocused.border.width, 1.0);
    }

    #[test]
    fn light_and_dark_dominant_tint_clamps_appropriately() {
        let dark = clamp_dominant_tint_for_theme([255, 255, 255], false);
        assert!(relative_luminance(dark) < 0.25);

        let light = clamp_dominant_tint_for_theme([10, 12, 16], true);
        assert!(relative_luminance(light) > 0.50);
    }
}
