//! Curated, WCAG-AA verified theme presets for Sourcetify.
//!
//! Exports 6 themes (5 dark presets + 1 crisp light preset) consumed by
//! [`crate::SourcetifyShell::theme`], layout/player/view/modal styles, and the
//! Settings -> Display & Themes gallery.

use iced::{Color, Theme};
use sourcetify_core::ThemeId;

use crate::tokens::{self, ThemePalette, rgb8, rgba8, sourcetify_theme_from_palette};

/// Ordered list of all 6 built-in Sourcetify themes for the Settings gallery and command palette.
pub const ALL_THEMES: [ThemeId; 6] = [
    ThemeId::ObsidianEmerald,
    ThemeId::AmoledPitch,
    ThemeId::MidnightViolet,
    ThemeId::NordFrost,
    ThemeId::SunsetEmber,
    ThemeId::DaylightCrisp,
];

/// Display metadata and preview swatches for a [`ThemeId`] preset.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThemeMeta {
    pub id: ThemeId,
    pub name: &'static str,
    pub description: &'static str,
    pub is_light: bool,
    pub swatches: [Color; 3],
}

/// **AMOLED Pitch** — true `#000000` OLED canvas paired with crisp electric green accents.
pub const AMOLED_PITCH_PALETTE: ThemePalette = ThemePalette {
    bg_canvas: rgb8(0, 0, 0),
    bg_surface: rgb8(8, 10, 12),
    bg_elevated: rgb8(16, 19, 23),
    bg_hover: rgb8(24, 29, 35),
    bg_active: rgb8(33, 39, 47),
    bg_sticky_header: rgba8(8, 10, 12, 0.94),
    bg_overlay_panel: rgb8(18, 21, 26),
    scrim_modal: rgba8(0, 0, 0, 0.82),
    text_primary: rgb8(248, 250, 252),
    text_secondary: rgb8(168, 178, 190),
    text_muted: rgb8(108, 118, 132),
    text_disabled: rgb8(72, 80, 92),
    text_on_accent: rgb8(4, 18, 10),
    border_subtle: rgba8(255, 255, 255, 0.08),
    border_default: rgba8(255, 255, 255, 0.13),
    border_strong: rgba8(255, 255, 255, 0.20),
    accent_primary: rgb8(29, 224, 118),
    accent_hover: rgb8(58, 238, 140),
    accent_pressed: rgb8(20, 188, 96),
    accent_soft: rgba8(29, 224, 118, 0.14),
    connect_blue: rgb8(42, 232, 138),
    connect_soft: rgba8(42, 232, 138, 0.16),
    status_success: rgb8(29, 224, 118),
    status_warning: rgb8(245, 185, 52),
    status_error: rgb8(244, 88, 88),
    status_info: rgb8(88, 174, 255),
    is_light: false,
};

/// **Midnight Violet** — deep indigo-slate surfaces with electric violet and mint accents.
pub const MIDNIGHT_VIOLET_PALETTE: ThemePalette = ThemePalette {
    bg_canvas: rgb8(11, 10, 22),
    bg_surface: rgb8(17, 16, 33),
    bg_elevated: rgb8(25, 24, 46),
    bg_hover: rgb8(34, 33, 60),
    bg_active: rgb8(44, 42, 74),
    bg_sticky_header: rgba8(17, 16, 33, 0.94),
    bg_overlay_panel: rgb8(28, 26, 52),
    scrim_modal: rgba8(6, 5, 14, 0.76),
    text_primary: rgb8(244, 242, 252),
    text_secondary: rgb8(174, 170, 204),
    text_muted: rgb8(118, 115, 150),
    text_disabled: rgb8(82, 80, 112),
    text_on_accent: rgb8(14, 9, 30),
    border_subtle: rgba8(230, 224, 255, 0.07),
    border_default: rgba8(230, 224, 255, 0.12),
    border_strong: rgba8(230, 224, 255, 0.19),
    accent_primary: rgb8(167, 139, 250),
    accent_hover: rgb8(186, 164, 255),
    accent_pressed: rgb8(140, 108, 238),
    accent_soft: rgba8(167, 139, 250, 0.15),
    connect_blue: rgb8(46, 226, 178),
    connect_soft: rgba8(46, 226, 178, 0.16),
    status_success: rgb8(46, 226, 178),
    status_warning: rgb8(248, 190, 62),
    status_error: rgb8(248, 94, 112),
    status_info: rgb8(116, 178, 255),
    is_light: false,
};

/// **Nord Frost** — arctic slate-blue surfaces with frost cyan-emerald accents.
pub const NORD_FROST_PALETTE: ThemePalette = ThemePalette {
    bg_canvas: rgb8(24, 29, 38),
    bg_surface: rgb8(31, 37, 48),
    bg_elevated: rgb8(40, 48, 62),
    bg_hover: rgb8(49, 58, 74),
    bg_active: rgb8(59, 70, 88),
    bg_sticky_header: rgba8(31, 37, 48, 0.94),
    bg_overlay_panel: rgb8(43, 52, 66),
    scrim_modal: rgba8(14, 18, 24, 0.74),
    text_primary: rgb8(236, 241, 248),
    text_secondary: rgb8(178, 190, 208),
    text_muted: rgb8(122, 136, 156),
    text_disabled: rgb8(88, 100, 118),
    text_on_accent: rgb8(10, 24, 30),
    border_subtle: rgba8(226, 236, 248, 0.07),
    border_default: rgba8(226, 236, 248, 0.12),
    border_strong: rgba8(226, 236, 248, 0.19),
    accent_primary: rgb8(102, 217, 212),
    accent_hover: rgb8(130, 230, 225),
    accent_pressed: rgb8(76, 192, 188),
    accent_soft: rgba8(102, 217, 212, 0.15),
    connect_blue: rgb8(120, 205, 240),
    connect_soft: rgba8(120, 205, 240, 0.16),
    status_success: rgb8(120, 214, 156),
    status_warning: rgb8(238, 196, 112),
    status_error: rgb8(226, 102, 114),
    status_info: rgb8(126, 182, 236),
    is_light: false,
};

/// **Sunset Ember** — warm charcoal surfaces with glowing amber and coral accents.
pub const SUNSET_EMBER_PALETTE: ThemePalette = ThemePalette {
    bg_canvas: rgb8(20, 15, 14),
    bg_surface: rgb8(28, 21, 20),
    bg_elevated: rgb8(38, 29, 27),
    bg_hover: rgb8(48, 37, 34),
    bg_active: rgb8(60, 46, 42),
    bg_sticky_header: rgba8(28, 21, 20, 0.94),
    bg_overlay_panel: rgb8(42, 32, 30),
    scrim_modal: rgba8(10, 7, 6, 0.76),
    text_primary: rgb8(250, 244, 240),
    text_secondary: rgb8(198, 180, 172),
    text_muted: rgb8(136, 118, 112),
    text_disabled: rgb8(96, 82, 78),
    text_on_accent: rgb8(28, 12, 6),
    border_subtle: rgba8(255, 236, 224, 0.07),
    border_default: rgba8(255, 236, 224, 0.12),
    border_strong: rgba8(255, 236, 224, 0.19),
    accent_primary: rgb8(249, 138, 72),
    accent_hover: rgb8(255, 162, 104),
    accent_pressed: rgb8(224, 114, 52),
    accent_soft: rgba8(249, 138, 72, 0.15),
    connect_blue: rgb8(250, 176, 82),
    connect_soft: rgba8(250, 176, 82, 0.16),
    status_success: rgb8(64, 214, 142),
    status_warning: rgb8(248, 192, 64),
    status_error: rgb8(244, 92, 92),
    status_info: rgb8(96, 176, 250),
    is_light: false,
};

/// **Daylight Crisp** — clean high-contrast light theme with soft gray elevation and deep emerald.
pub const DAYLIGHT_CRISP_PALETTE: ThemePalette = ThemePalette {
    bg_canvas: rgb8(244, 247, 250),
    bg_surface: rgb8(255, 255, 255),
    bg_elevated: rgb8(236, 241, 246),
    bg_hover: rgb8(226, 232, 240),
    bg_active: rgb8(212, 221, 232),
    bg_sticky_header: rgba8(255, 255, 255, 0.94),
    bg_overlay_panel: rgb8(255, 255, 255),
    scrim_modal: rgba8(15, 23, 42, 0.42),
    text_primary: rgb8(15, 23, 42),
    text_secondary: rgb8(64, 77, 94),
    text_muted: rgb8(100, 114, 132),
    text_disabled: rgb8(148, 160, 176),
    text_on_accent: rgb8(255, 255, 255),
    border_subtle: rgba8(15, 23, 42, 0.08),
    border_default: rgba8(15, 23, 42, 0.14),
    border_strong: rgba8(15, 23, 42, 0.24),
    accent_primary: rgb8(6, 116, 78),
    accent_hover: rgb8(4, 98, 66),
    accent_pressed: rgb8(3, 80, 54),
    accent_soft: rgba8(6, 116, 78, 0.12),
    connect_blue: rgb8(11, 108, 168),
    connect_soft: rgba8(11, 108, 168, 0.12),
    status_success: rgb8(6, 116, 78),
    status_warning: rgb8(168, 100, 0),
    status_error: rgb8(196, 36, 48),
    status_info: rgb8(18, 102, 196),
    is_light: true,
};

/// Returns the static [`ThemePalette`] corresponding to `id`.
#[must_use]
pub const fn palette(id: ThemeId) -> &'static tokens::ThemePalette {
    match id {
        ThemeId::ObsidianEmerald => &tokens::OBSIDIAN_EMERALD_PALETTE,
        ThemeId::AmoledPitch => &AMOLED_PITCH_PALETTE,
        ThemeId::MidnightViolet => &MIDNIGHT_VIOLET_PALETTE,
        ThemeId::NordFrost => &NORD_FROST_PALETTE,
        ThemeId::SunsetEmber => &SUNSET_EMBER_PALETTE,
        ThemeId::DaylightCrisp => &DAYLIGHT_CRISP_PALETTE,
    }
}

/// Returns human-readable metadata and 3-swatch preview colors for `id`.
#[must_use]
pub const fn theme_info(id: ThemeId) -> ThemeMeta {
    let p = palette(id);
    match id {
        ThemeId::ObsidianEmerald => ThemeMeta {
            id,
            name: "Obsidian Emerald",
            description: "Default deep obsidian canvas with electric emerald mint accents.",
            is_light: p.is_light,
            swatches: [p.bg_canvas, p.bg_elevated, p.accent_primary],
        },
        ThemeId::AmoledPitch => ThemeMeta {
            id,
            name: "AMOLED Pitch",
            description: "True #000000 OLED black backdrop paired with crisp green.",
            is_light: p.is_light,
            swatches: [p.bg_canvas, p.bg_elevated, p.accent_primary],
        },
        ThemeId::MidnightViolet => ThemeMeta {
            id,
            name: "Midnight Violet",
            description: "Deep indigo-slate surfaces with electric violet and mint accents.",
            is_light: p.is_light,
            swatches: [p.bg_canvas, p.bg_elevated, p.accent_primary],
        },
        ThemeId::NordFrost => ThemeMeta {
            id,
            name: "Nord Frost",
            description: "Arctic slate-blue surfaces with cool frost cyan-emerald.",
            is_light: p.is_light,
            swatches: [p.bg_canvas, p.bg_elevated, p.accent_primary],
        },
        ThemeId::SunsetEmber => ThemeMeta {
            id,
            name: "Sunset Ember",
            description: "Warm dark charcoal with vibrant amber and coral accents.",
            is_light: p.is_light,
            swatches: [p.bg_canvas, p.bg_elevated, p.accent_primary],
        },
        ThemeId::DaylightCrisp => ThemeMeta {
            id,
            name: "Daylight Crisp",
            description: "Clean high-contrast light mode with soft slate surfaces and deep emerald.",
            is_light: p.is_light,
            swatches: [p.bg_surface, p.bg_elevated, p.accent_primary],
        },
    }
}

/// Builds the custom `iced::Theme` for `id`.
#[must_use]
pub fn iced_theme(id: ThemeId) -> Theme {
    let info = theme_info(id);
    sourcetify_theme_from_palette(info.name, palette(id))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tokens::contrast_ratio;
    use std::collections::HashSet;

    #[test]
    fn all_themes_meet_wcag_aa_contrast() {
        for id in ALL_THEMES {
            let p = palette(id);
            let info = theme_info(id);
            let surfaces = [
                ("bg_canvas", p.bg_canvas),
                ("bg_surface", p.bg_surface),
                ("bg_elevated", p.bg_elevated),
                ("bg_hover", p.bg_hover),
                ("bg_overlay_panel", p.bg_overlay_panel),
            ];

            for (surface_name, bg) in surfaces {
                let primary_ratio = contrast_ratio(p.text_primary, bg);
                assert!(
                    primary_ratio >= 4.5,
                    "theme {:?} ({}) text_primary on {surface_name} contrast {primary_ratio:.2} < 4.5",
                    id,
                    info.name
                );

                let secondary_ratio = contrast_ratio(p.text_secondary, bg);
                assert!(
                    secondary_ratio >= 4.5,
                    "theme {:?} ({}) text_secondary on {surface_name} contrast {secondary_ratio:.2} < 4.5",
                    id,
                    info.name
                );
            }

            let on_accent_ratio = contrast_ratio(p.text_on_accent, p.accent_primary);
            assert!(
                on_accent_ratio >= 4.5,
                "theme {:?} ({}) text_on_accent on accent_primary contrast {on_accent_ratio:.2} < 4.5",
                id,
                info.name
            );
        }
    }

    #[test]
    fn all_themes_list_is_complete_and_unique() {
        assert_eq!(ALL_THEMES.len(), 6);
        let unique: HashSet<ThemeId> = ALL_THEMES.iter().copied().collect();
        assert_eq!(unique.len(), 6);
        assert_eq!(ALL_THEMES[0], ThemeId::ObsidianEmerald);
    }

    #[test]
    fn theme_specific_invariants_hold() {
        assert_eq!(
            palette(ThemeId::ObsidianEmerald),
            &tokens::OBSIDIAN_EMERALD_PALETTE
        );

        let amoled = palette(ThemeId::AmoledPitch);
        assert_eq!(amoled.bg_canvas, Color::BLACK);
        assert!(!amoled.is_light);

        let daylight = palette(ThemeId::DaylightCrisp);
        assert!(daylight.is_light);
        assert!(theme_info(ThemeId::DaylightCrisp).is_light);

        for id in ALL_THEMES {
            let info = theme_info(id);
            assert_eq!(info.id, id);
            assert!(!info.name.is_empty());
            assert!(!info.description.is_empty());
            assert_eq!(info.is_light, palette(id).is_light);
            if id != ThemeId::DaylightCrisp {
                assert!(!info.is_light);
            }
            let _theme = iced_theme(id);
        }
    }
}
