use serde::Serialize;

use crate::config::{CustomThemePalette, PatcherConfig};
use crate::user_ext::UserExtensionInfo;

/// Theme catalog metadata shared with UI and IPC.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ThemeMeta {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub is_light: bool,
    pub swatches: [&'static str; 3],
}

/// Extension / Anti-Lag tweak metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ExtensionMeta {
    pub id: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub description: &'static str,
    pub impact_badge: &'static str,
}

/// Motion profile metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct MotionProfileMeta {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

/// Visual element preset metadata for play bar styles, buttons, PFP frames, fonts, and densities.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ElementStyleMeta {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub badge: &'static str,
}

pub const ALL_THEMES: [ThemeMeta; 15] = [
    ThemeMeta {
        id: "liquid-glass",
        name: "Liquid Glass",
        description: "Rustify-inspired frosted obsidian glass with specular borders and icy mint accents",
        is_light: false,
        swatches: ["#090b10", "#121621", "#8cebd0"],
    },
    ThemeMeta {
        id: "noir-emerald",
        name: "Noir Emerald",
        description: "Superino obsidian canvas with vibrant #7fe3c4 emerald mint accents",
        is_light: false,
        swatches: ["#000000", "#0a0a0a", "#7fe3c4"],
    },
    ThemeMeta {
        id: "amoled-pitch",
        name: "AMOLED Pitch",
        description: "True #000000 OLED black surfaces with crisp Spotify green controls",
        is_light: false,
        swatches: ["#000000", "#080808", "#1ed760"],
    },
    ThemeMeta {
        id: "midnight-violet",
        name: "Midnight Violet",
        description: "Deep indigo-slate surfaces with electric violet & mint highlights",
        is_light: false,
        swatches: ["#05040b", "#1a1630", "#b79cff"],
    },
    ThemeMeta {
        id: "nord-frost",
        name: "Nord Frost",
        description: "Arctic slate-blue palette with crisp frost cyan accents",
        is_light: false,
        swatches: ["#070b10", "#1b2634", "#7cd8e6"],
    },
    ThemeMeta {
        id: "sunset-ember",
        name: "Sunset Ember",
        description: "Warm charcoal canvas with glowing amber & coral accents",
        is_light: false,
        swatches: ["#0a0605", "#241913", "#f4a46c"],
    },
    ThemeMeta {
        id: "daylight-crisp",
        name: "Daylight Crisp",
        description: "Clean high-contrast light mode with deep emerald accents",
        is_light: true,
        swatches: ["#f3f5f7", "#e3e7ec", "#0b8a5f"],
    },
    ThemeMeta {
        id: "spotify-classic",
        name: "Spotify Classic",
        description: "Refined Spotify dark charcoal palette with signature #1db954 green",
        is_light: false,
        swatches: ["#121212", "#181818", "#1db954"],
    },
    ThemeMeta {
        id: "catppuccin-mocha",
        name: "Catppuccin Mocha",
        description: "Soothing pastel-on-espresso palette with Mauve accents",
        is_light: false,
        swatches: ["#1e1e2e", "#181825", "#cba6f7"],
    },
    ThemeMeta {
        id: "dracula-night",
        name: "Dracula Night",
        description: "Iconic dark slate-purple palette with vibrant Dracula violet",
        is_light: false,
        swatches: ["#282a36", "#21222c", "#bd93f9"],
    },
    ThemeMeta {
        id: "tokyo-night",
        name: "Tokyo Night",
        description: "Neon-lit Tokyo midnight indigo with electric cobalt blue accents",
        is_light: false,
        swatches: ["#1a1b26", "#16161e", "#7aa2f7"],
    },
    ThemeMeta {
        id: "rose-pine",
        name: "Rosé Pine",
        description: "Poetic twilight plum surfaces with warm rose-gold accents",
        is_light: false,
        swatches: ["#191724", "#1f1d2e", "#ebbcba"],
    },
    ThemeMeta {
        id: "gruvbox-warm",
        name: "Gruvbox Warm",
        description: "Retro earthy espresso canvas with warm goldenrod yellow accents",
        is_light: false,
        swatches: ["#282828", "#1d2021", "#fabd2f"],
    },
    ThemeMeta {
        id: "cyberpunk-2077",
        name: "Cyberpunk 2077",
        description: "Night City high-contrast dark chrome with cyber yellow #fcee0a",
        is_light: false,
        swatches: ["#0b0c14", "#131424", "#fcee0a"],
    },
    ThemeMeta {
        id: "star-wars-sith",
        name: "Star Wars Sith",
        description: "Imperial obsidian darkness pierced by crimson Sith lightsaber red",
        is_light: false,
        swatches: ["#090608", "#14090d", "#ff2a3c"],
    },
];

pub const ALL_EXTENSIONS: [ExtensionMeta; 28] = [
    ExtensionMeta {
        id: "anti-lag-canvas",
        name: "Anti-Lag Canvas Engine",
        category: "Anti-Lag",
        description: "Disables expensive Chromium backdrop blurs, heavy box-shadows, and SVG filters while promoting GPU scroll layers.",
        impact_badge: "High FPS Boost",
    },
    ExtensionMeta {
        id: "gpu-120hz-motion",
        name: "GPU 120Hz Motion",
        category: "Visual 120Hz",
        description: "Upgrades Spotify hover, row, and progress-bar transitions to GPU-composited 120Hz cubic-bezier curves.",
        impact_badge: "120Hz Smooth",
    },
    ExtensionMeta {
        id: "clean-bloat",
        name: "Clean Bloat & Upsells",
        category: "Clean UI",
        description: "Removes Premium upsell banners, merch promos, and noisy home billboard clutter.",
        impact_badge: "Medium FPS Boost",
    },
    ExtensionMeta {
        id: "compact-sidebar",
        name: "Compact Sidebar Density",
        category: "Clean UI",
        description: "Tightens library row padding and renders ultra-thin scrollbars to eliminate sidebar reflow jitter.",
        impact_badge: "Zero Overhead",
    },
    ExtensionMeta {
        id: "power-shortcuts",
        name: "Power Keyboard Shortcuts",
        category: "Power Tools",
        description: "Adds / quick-search focus and Alt+Left/Right history shortcuts inside Spotify Desktop.",
        impact_badge: "Zero Overhead",
    },
    ExtensionMeta {
        id: "lyrics-focus",
        name: "Lyrics Focus & Copy",
        category: "Visual 120Hz",
        description: "Centers active lyrics with smooth scale/opacity transitions and adds a one-click Copy Lyrics action.",
        impact_badge: "Low Overhead",
    },
    ExtensionMeta {
        id: "dev-tools",
        name: "Developer Mode & Inspector",
        category: "Power Tools",
        description: "Enables Spotify app.enable-developer-mode=true and exposes window.__sourcetify diagnostics.",
        impact_badge: "Zero Overhead",
    },
    ExtensionMeta {
        id: "animated-cover-glow",
        name: "Ambient Album Art Aura",
        category: "Player & FX",
        description: "Adds a soft GPU-composited accent halo behind the now-playing album cover.",
        impact_badge: "Low Overhead",
    },
    ExtensionMeta {
        id: "mini-eq-visualizer",
        name: "Reactive Spectrum EQ",
        category: "Player & FX",
        description: "Live progressive audio spectrum resting above the playback seekbar, revealed as the track advances (WASAPI loopback FFT).",
        impact_badge: "Low Overhead",
    },
    ExtensionMeta {
        id: "sleek-progress-tooltip",
        name: "Precision Seek Rail",
        category: "Player & FX",
        description: "Enlarges the seek rail on hover with a crisp scrub handle and restrained accent glow.",
        impact_badge: "Zero Overhead",
    },
    ExtensionMeta {
        id: "copy-track-shortcut",
        name: "Quick Copy Track (Ctrl+Shift+C)",
        category: "Power Tools",
        description: "Copies 'Track - Artist' from the active player directly to your clipboard with Ctrl+Shift+C.",
        impact_badge: "Zero Overhead",
    },
    ExtensionMeta {
        id: "hide-podcasts-audiobooks",
        name: "Music-Only Home Focus",
        category: "Clean UI",
        description: "Hides podcast, episode, and audiobook shelves from Home for a pure music library feed.",
        impact_badge: "Medium FPS Boost",
    },
    ExtensionMeta {
        id: "oled-pure-black-cards",
        name: "Zero-Gradient Flat Cards",
        category: "Anti-Lag",
        description: "Flattens heavy multi-stop hero gradients into pure solid surfaces to cut GPU fill-rate.",
        impact_badge: "High FPS Boost",
    },
    ExtensionMeta {
        id: "immersive-fullscreen",
        name: "Cinema Now-Playing Mode (F11)",
        category: "Player & FX",
        description: "Press F11 in Spotify to focus the center stage and hide distracting chrome.",
        impact_badge: "Low Overhead",
    },
    ExtensionMeta {
        id: "dynamic-cover-accent",
        name: "Dynamic Album-Art Accent",
        category: "Player & FX",
        description: "Extracts the dominant vibrant color from the current cover art and updates accent controls smoothly.",
        impact_badge: "Low Overhead",
    },
    ExtensionMeta {
        id: "ambient-now-playing",
        name: "Ambient Now-Playing Panel",
        category: "Visual 120Hz",
        description: "Projects a soft blurred backdrop of the current cover strictly inside the right Now Playing panel.",
        impact_badge: "Low Overhead",
    },
    ExtensionMeta {
        id: "volume-percent-scroll",
        name: "Volume % & Fine Scroll",
        category: "Power Tools",
        description: "Displays a crisp tabular percentage beside the volume slider with smooth wheel control on hover.",
        impact_badge: "Zero Overhead",
    },
    ExtensionMeta {
        id: "sleep-timer",
        name: "Player Sleep Timer",
        category: "Power Tools",
        description: "Adds a clean sleep timer button in the player bar (15/30/45/60m or end of current track).",
        impact_badge: "Zero Overhead",
    },
    ExtensionMeta {
        id: "zero-video-mode",
        name: "Zero-Video / Canvas Blocker",
        category: "Anti-Lag",
        description: "Pauses and hides looping Canvas videos and video-switch promos to cut GPU decode and RAM usage.",
        impact_badge: "High FPS Boost",
    },
    ExtensionMeta {
        id: "telemetry-blocker",
        name: "Telemetry & Analytics Blocker",
        category: "Anti-Lag",
        description: "Blocks background Spotify analytics/telemetry endpoints (event-sender, gabo, pixel) cleanly.",
        impact_badge: "Medium FPS Boost",
    },
    ExtensionMeta {
        id: "cinema-visualizer",
        name: "24-Band Cinema & Lyrics EQ",
        category: "Visual 120Hz",
        description: "Draws a minimal 24-band WASAPI FFT spectrum bar inside Lyrics and Cinema Mode (F11).",
        impact_badge: "Low Overhead",
    },
    ExtensionMeta {
        id: "command-palette",
        name: "Command Palette (Ctrl+K)",
        category: "Power Tools",
        description: "Raycast-style quick launcher inside Spotify for navigation, Sleep Timer, Cinema Mode, and YouTube/Genius.",
        impact_badge: "Zero Overhead",
    },
    ExtensionMeta {
        id: "cover-art-zoom",
        name: "HD Cover Art Lightbox",
        category: "Player & FX",
        description: "Click the now-playing album cover to inspect high-resolution artwork in a clean modal lightbox.",
        impact_badge: "Zero Overhead",
    },
    ExtensionMeta {
        id: "ram-saver-engine",
        name: "Ultra-Light RAM Saver",
        category: "Anti-Lag",
        description: "Blocks Canvas/video/Sentry bloat, enables lazy cover decoding, virtualizes tracklist paint, and pauses animations when unfocused.",
        impact_badge: "Max RAM Drop",
    },
    ExtensionMeta {
        id: "ambient-window-bleed",
        name: "Ambient Window Color Bleed",
        category: "Visual 120Hz",
        description: "Casts a soft zero-blur radial color bleed from the active album cover across the main Spotify stage.",
        impact_badge: "Zero Blur Cost",
    },
    ExtensionMeta {
        id: "icon-only-sidebar",
        name: "Icon-Only Compact Rail",
        category: "Clean UI",
        description: "Collapses the left library sidebar into a Rustify-style sleek 72px icon rail to reclaim stage width and reduce repaints.",
        impact_badge: "Low Overhead",
    },
    ExtensionMeta {
        id: "rustify-lyrics",
        name: "Cinema Synced Lyrics",
        category: "Player & FX",
        description: "Centers synced lyrics with top/bottom gradient fade masks, dimmed inactive lines, and bright active emphasis.",
        impact_badge: "Low Overhead",
    },
    ExtensionMeta {
        id: "focus-cover-mode",
        name: "Focus Cover Stage (Alt+F)",
        category: "Player & FX",
        description: "Press Alt+F (or Ctrl+K) to toggle a minimalist centered HD album cover glass view above the playback dock.",
        impact_badge: "Low Overhead",
    },
];

pub const ALL_DEBLOAT_FLAGS: [ElementStyleMeta; 6] = [
    ElementStyleMeta {
        id: "hide-switch-to-video",
        name: "Hide Switch to Video",
        description: "Removes music-video toggle buttons from the Now Playing panel",
        badge: "NPV",
    },
    ElementStyleMeta {
        id: "hide-merch-concerts",
        name: "Hide Merch & Concerts",
        description: "Removes artist merch shelves and concert promo cards",
        badge: "Clean",
    },
    ElementStyleMeta {
        id: "hide-whats-new",
        name: "Hide What's New Bell",
        description: "Removes the notification bell button from the top bar",
        badge: "Topbar",
    },
    ElementStyleMeta {
        id: "hide-friend-activity",
        name: "Hide Friend Activity",
        description: "Removes the social listening activity button from the top bar",
        badge: "Topbar",
    },
    ElementStyleMeta {
        id: "hide-install-app",
        name: "Hide Install / Explore Premium",
        description: "Removes upsell pills and install prompts from the top bar",
        badge: "Topbar",
    },
    ElementStyleMeta {
        id: "hide-about-artist",
        name: "Hide About the Artist",
        description: "Keeps the right Now Playing panel focused on artwork and lyrics",
        badge: "NPV",
    },
];

pub const ALL_MOTION_PROFILES: [MotionProfileMeta; 3] = [
    MotionProfileMeta {
        id: "snappy-120hz",
        name: "Snappy 120Hz",
        description: "90ms-150ms crisp ease-out transitions tuned for 120Hz+ displays",
    },
    MotionProfileMeta {
        id: "silky-spring",
        name: "Silky Spring",
        description: "140ms-240ms expressive spring overshoot curves for fluid browsing",
    },
    MotionProfileMeta {
        id: "instant",
        name: "Instant (Zero Motion)",
        description: "0ms transitions with animations disabled for minimal input latency",
    },
];

pub const ALL_PLAYER_BAR_STYLES: [ElementStyleMeta; 9] = [
    ElementStyleMeta {
        id: "stock",
        name: "Stock Clean",
        description: "Theme-matched player deck with zero extra keyframe motion",
        badge: "Minimal",
    },
    ElementStyleMeta {
        id: "neon-pulse",
        name: "Ambient Glow",
        description: "Restrained breathing accent glow strictly along the played portion of the seekbar",
        badge: "Default",
    },
    ElementStyleMeta {
        id: "spectrum-eq",
        name: "Audio Spectrum",
        description: "Live progressive audio spectrum rising above the played seekbar, driven by Windows WASAPI loopback",
        badge: "Reactive",
    },
    ElementStyleMeta {
        id: "aurora-sweep",
        name: "Aurora Silk",
        description: "Ultra-subtle low-opacity gradient wash drifting slowly across the player deck",
        badge: "Ambient",
    },
    ElementStyleMeta {
        id: "vinyl-spin",
        name: "Turntable Vinyl",
        description: "Circular album cover with smooth rotation that pauses cleanly on track pause",
        badge: "Motion",
    },
    ElementStyleMeta {
        id: "glass-pill",
        name: "Floating Dock",
        description: "Elevated rounded inner player deck with hairline border (Grid-safe, zero clipping)",
        badge: "Studio",
    },
    ElementStyleMeta {
        id: "lightsaber-jedi",
        name: "Kyber Emerald",
        description: "Crisp emerald-white plasma seekbar blade scoped strictly to played progress",
        badge: "Blade",
    },
    ElementStyleMeta {
        id: "lightsaber-sith",
        name: "Kyber Crimson",
        description: "Restrained crimson plasma seekbar blade scoped strictly to played progress",
        badge: "Blade",
    },
    ElementStyleMeta {
        id: "liquid-dock",
        name: "Liquid Glass Dock",
        description: "Floating translucent glass capsule dock with specular top rim and zero heavy blur",
        badge: "Liquid",
    },
];

pub const ALL_BUTTON_STYLES: [ElementStyleMeta; 5] = [
    ElementStyleMeta {
        id: "stock",
        name: "Stock Spotify",
        description: "Standard Spotify circular play buttons and default control radii",
        badge: "Default",
    },
    ElementStyleMeta {
        id: "pill-glow",
        name: "Pill Glow",
        description: "Full-pill action buttons with subtle accent bloom on hover",
        badge: "Glow",
    },
    ElementStyleMeta {
        id: "squircle-sharp",
        name: "Squircle Sharp",
        description: "Precision 10px superellipse squircles inspired by Superino Studio",
        badge: "Studio",
    },
    ElementStyleMeta {
        id: "outline-editorial",
        name: "Outline Editorial",
        description: "Crisp 1px bordered buttons that invert cleanly on hover",
        badge: "Editorial",
    },
    ElementStyleMeta {
        id: "tactile-3d",
        name: "Tactile Press",
        description: "Grounded bottom lip elevation with crisp spring depress feedback",
        badge: "Tactile",
    },
];

pub const ALL_PFP_FRAMES: [ElementStyleMeta; 6] = [
    ElementStyleMeta {
        id: "none",
        name: "No Frame",
        description: "Clean circular avatar with zero extra ring or badge",
        badge: "Clean",
    },
    ElementStyleMeta {
        id: "emerald-ring",
        name: "Accent Ring",
        description: "Crisp 2px theme-matched ring rendered cleanly on the avatar wrapper",
        badge: "Default",
    },
    ElementStyleMeta {
        id: "neon-rotate",
        name: "Prism Orbit",
        description: "Smooth @property conic-gradient ring orbiting the avatar wrapper at 120Hz",
        badge: "Animated",
    },
    ElementStyleMeta {
        id: "gold-crown",
        name: "Warm Gold",
        description: "Refined brushed gold gradient rim framing the profile avatar",
        badge: "Prestige",
    },
    ElementStyleMeta {
        id: "holo-prism",
        name: "Iridescent Halo",
        description: "Subtle cyan-violet-mint iridescent ring rotating gently around the avatar",
        badge: "Halo",
    },
    ElementStyleMeta {
        id: "saber-duel",
        name: "Dual Kyber",
        description: "Balanced emerald and crimson plasma ring orbiting the profile wrapper",
        badge: "Blade",
    },
];

pub const ALL_FONT_FAMILIES: [ElementStyleMeta; 6] = [
    ElementStyleMeta {
        id: "stock",
        name: "Spotify Mix (Stock)",
        description: "Keep Spotify's native typography unchanged",
        badge: "Default",
    },
    ElementStyleMeta {
        id: "inter",
        name: "Inter",
        description: "Clean geometric sans-serif tuned for dark-mode UI legibility",
        badge: "UI Sans",
    },
    ElementStyleMeta {
        id: "geist",
        name: "Geist",
        description: "Precision modern studio typeface with crisp numeric alignment",
        badge: "Studio",
    },
    ElementStyleMeta {
        id: "space-grotesk",
        name: "Space Grotesk",
        description: "Expressive architectural grotesk with strong playlist headlines",
        badge: "Display",
    },
    ElementStyleMeta {
        id: "jetbrains-mono",
        name: "JetBrains Mono",
        description: "Sharp developer monospace font with tabular timestamps",
        badge: "Mono",
    },
    ElementStyleMeta {
        id: "system-ui",
        name: "System Native",
        description: "Native Windows Segoe UI Variable stack with zero extra font overhead",
        badge: "Native",
    },
];

pub const ALL_DENSITIES: [ElementStyleMeta; 3] = [
    ElementStyleMeta {
        id: "compact",
        name: "Compact (40px)",
        description: "High-density track rows ideal for large playlists and ultrawide screens",
        badge: "Dense",
    },
    ElementStyleMeta {
        id: "default",
        name: "Default (56px)",
        description: "Spotify's balanced native tracklist row spacing",
        badge: "Stock",
    },
    ElementStyleMeta {
        id: "comfortable",
        name: "Comfortable (64px)",
        description: "Generous vertical breathing room and larger visual rhythm",
        badge: "Airy",
    },
];

struct ThemeVars {
    canvas: String,
    sidebar: String,
    surface: String,
    raised: String,
    text: String,
    subtext: String,
    accent: String,
    accent_hover: String,
    on_accent: String,
    border: String,
    color_scheme: &'static str,
}

fn parse_hex_rgb(raw: &str) -> Option<(u8, u8, u8)> {
    let s = raw.trim().strip_prefix('#')?;
    if s.len() == 3 && s.bytes().all(|b| b.is_ascii_hexdigit()) {
        let mut chars = s.chars();
        let r = u8::from_str_radix(&chars.next()?.to_string().repeat(2), 16).ok()?;
        let g = u8::from_str_radix(&chars.next()?.to_string().repeat(2), 16).ok()?;
        let b = u8::from_str_radix(&chars.next()?.to_string().repeat(2), 16).ok()?;
        Some((r, g, b))
    } else if s.len() == 6 && s.bytes().all(|b| b.is_ascii_hexdigit()) {
        let r = u8::from_str_radix(&s[0..2], 16).ok()?;
        let g = u8::from_str_radix(&s[2..4], 16).ok()?;
        let b = u8::from_str_radix(&s[4..6], 16).ok()?;
        Some((r, g, b))
    } else {
        None
    }
}

fn sanitize_hex_color(raw: &str, fallback: &str) -> String {
    match parse_hex_rgb(raw) {
        Some((r, g, b)) => format!("#{r:02x}{g:02x}{b:02x}"),
        None => fallback.to_string(),
    }
}

fn sanitize_border_value(raw: &str, fallback: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 64 {
        return fallback.to_string();
    }
    let ok = trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '#' | '(' | ')' | ',' | '.' | ' '));
    if ok {
        trimmed.to_string()
    } else {
        fallback.to_string()
    }
}

fn srgb_channel_luminance(c: u8) -> f64 {
    let v = f64::from(c) / 255.0;
    if v <= 0.03928 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

fn relative_luminance(hex: &str) -> f64 {
    let Some((r, g, b)) = parse_hex_rgb(hex) else {
        return 0.5;
    };
    0.2126 * srgb_channel_luminance(r)
        + 0.7152 * srgb_channel_luminance(g)
        + 0.0722 * srgb_channel_luminance(b)
}

fn compute_on_accent(accent_hex: &str) -> String {
    if relative_luminance(accent_hex) > 0.42 {
        String::from("#050505")
    } else {
        String::from("#ffffff")
    }
}

fn compute_accent_hover(accent_hex: &str, is_light: bool) -> String {
    let Some((r, g, b)) = parse_hex_rgb(accent_hex) else {
        return accent_hex.to_string();
    };
    let shift = |c: u8| -> u8 {
        if is_light {
            (f64::from(c) * 0.90).round().clamp(0.0, 255.0) as u8
        } else {
            (f64::from(c) + (255.0 - f64::from(c)) * 0.16)
                .round()
                .clamp(0.0, 255.0) as u8
        }
    };
    format!("#{:02x}{:02x}{:02x}", shift(r), shift(g), shift(b))
}

#[allow(clippy::too_many_arguments)]
fn theme_vars_static(
    canvas: &str,
    sidebar: &str,
    surface: &str,
    raised: &str,
    text: &str,
    subtext: &str,
    accent: &str,
    accent_hover: &str,
    on_accent: &str,
    border: &str,
    color_scheme: &'static str,
) -> ThemeVars {
    ThemeVars {
        canvas: canvas.to_string(),
        sidebar: sidebar.to_string(),
        surface: surface.to_string(),
        raised: raised.to_string(),
        text: text.to_string(),
        subtext: subtext.to_string(),
        accent: accent.to_string(),
        accent_hover: accent_hover.to_string(),
        on_accent: on_accent.to_string(),
        border: border.to_string(),
        color_scheme,
    }
}

fn theme_vars(theme_id: &str, custom_theme: Option<&CustomThemePalette>) -> ThemeVars {
    if theme_id == "custom"
        && let Some(p) = custom_theme
    {
        let fallback_border = if p.is_light {
            "rgba(15, 23, 32, 0.10)"
        } else {
            "rgba(255, 255, 255, 0.08)"
        };
        let accent = sanitize_hex_color(&p.accent, "#7fe3c4");
        let on_accent = compute_on_accent(&accent);
        let accent_hover = compute_accent_hover(&accent, p.is_light);
        return ThemeVars {
            canvas: sanitize_hex_color(&p.canvas, if p.is_light { "#f3f5f7" } else { "#050507" }),
            sidebar: sanitize_hex_color(&p.sidebar, if p.is_light { "#eaedf0" } else { "#0a0a0f" }),
            surface: sanitize_hex_color(&p.surface, if p.is_light { "#ffffff" } else { "#101018" }),
            raised: sanitize_hex_color(&p.raised, if p.is_light { "#e3e7ec" } else { "#191926" }),
            text: sanitize_hex_color(&p.text, if p.is_light { "#0e141b" } else { "#f4f4f6" }),
            subtext: sanitize_hex_color(&p.subtext, if p.is_light { "#4b5563" } else { "#a1a1aa" }),
            accent,
            accent_hover,
            on_accent,
            border: sanitize_border_value(&p.border, fallback_border),
            color_scheme: if p.is_light { "light" } else { "dark" },
        };
    }

    match theme_id {
        "liquid-glass" => theme_vars_static(
            "#090b10",
            "#0c0f16",
            "#121621",
            "#1a2030",
            "#f5f7fb",
            "#9aa4b8",
            "#8cebd0",
            "#aef2df",
            "#051410",
            "rgba(255, 255, 255, 0.13)",
            "dark",
        ),
        "amoled-pitch" => theme_vars_static(
            "#000000",
            "#000000",
            "#080808",
            "#141414",
            "#ffffff",
            "#a3a3a3",
            "#1ed760",
            "#3be477",
            "#050505",
            "rgba(255, 255, 255, 0.08)",
            "dark",
        ),
        "midnight-violet" => theme_vars_static(
            "#05040b",
            "#0a0814",
            "#100d1f",
            "#1a1630",
            "#f4f2ff",
            "#aca6c9",
            "#b79cff",
            "#cab5fd",
            "#0d0720",
            "rgba(214, 204, 255, 0.08)",
            "dark",
        ),
        "nord-frost" => theme_vars_static(
            "#070b10",
            "#0c121a",
            "#121a24",
            "#1b2634",
            "#eef4fa",
            "#9eb1c4",
            "#7cd8e6",
            "#9ae2ed",
            "#04151a",
            "rgba(216, 232, 248, 0.08)",
            "dark",
        ),
        "sunset-ember" => theme_vars_static(
            "#0a0605",
            "#110b08",
            "#18100c",
            "#241913",
            "#faf2ec",
            "#bfa99b",
            "#f4a46c",
            "#f7b98d",
            "#1d0c04",
            "rgba(255, 224, 200, 0.08)",
            "dark",
        ),
        "daylight-crisp" => theme_vars_static(
            "#f3f5f7",
            "#eaedf0",
            "#ffffff",
            "#e3e7ec",
            "#0e141b",
            "#4b5563",
            "#0b8a5f",
            "#0d9f6e",
            "#ffffff",
            "rgba(15, 23, 32, 0.09)",
            "light",
        ),
        "spotify-classic" => theme_vars_static(
            "#121212",
            "#000000",
            "#181818",
            "#282828",
            "#ffffff",
            "#b3b3b3",
            "#1db954",
            "#1ed760",
            "#050505",
            "rgba(255, 255, 255, 0.08)",
            "dark",
        ),
        "catppuccin-mocha" => theme_vars_static(
            "#1e1e2e",
            "#181825",
            "#24273a",
            "#313244",
            "#cdd6f4",
            "#a6adc8",
            "#cba6f7",
            "#d9b8ff",
            "#11111b",
            "rgba(203, 166, 247, 0.16)",
            "dark",
        ),
        "dracula-night" => theme_vars_static(
            "#282a36",
            "#21222c",
            "#2d303e",
            "#44475a",
            "#f8f8f2",
            "#b6bed8",
            "#bd93f9",
            "#cfaeff",
            "#191a21",
            "rgba(189, 147, 249, 0.16)",
            "dark",
        ),
        "tokyo-night" => theme_vars_static(
            "#1a1b26",
            "#16161e",
            "#222436",
            "#2f334d",
            "#c0caf5",
            "#9aa5ce",
            "#7aa2f7",
            "#93b5ff",
            "#16161e",
            "rgba(122, 162, 247, 0.16)",
            "dark",
        ),
        "rose-pine" => theme_vars_static(
            "#191724",
            "#1f1d2e",
            "#26233a",
            "#312d49",
            "#e0def4",
            "#908caa",
            "#ebbcba",
            "#f4cecc",
            "#191724",
            "rgba(235, 188, 186, 0.16)",
            "dark",
        ),
        "gruvbox-warm" => theme_vars_static(
            "#282828",
            "#1d2021",
            "#32302f",
            "#3c3836",
            "#ebdbb2",
            "#bdae93",
            "#fabd2f",
            "#fcd056",
            "#1d2021",
            "rgba(250, 189, 47, 0.16)",
            "dark",
        ),
        "cyberpunk-2077" => theme_vars_static(
            "#0b0c14",
            "#07080e",
            "#131424",
            "#1e2038",
            "#f4f6ff",
            "#9da4c8",
            "#fcee0a",
            "#fff44f",
            "#07080e",
            "rgba(252, 238, 10, 0.22)",
            "dark",
        ),
        "star-wars-sith" => theme_vars_static(
            "#050204",
            "#0a0407",
            "#12070c",
            "#1f0d15",
            "#f9eef1",
            "#c29da7",
            "#ff2a3c",
            "#ff4d5c",
            "#0d0205",
            "rgba(255, 42, 60, 0.22)",
            "dark",
        ),
        _ => theme_vars_static(
            "#000000",
            "#050505",
            "#0a0a0a",
            "#171717",
            "#f4f4f4",
            "#a3a3a3",
            "#7fe3c4",
            "#9aeccf",
            "#050505",
            "rgba(255, 255, 255, 0.08)",
            "dark",
        ),
    }
}

/// Generates `sourcetify/theme.css` Encore + `:root` palette variables injected into Spotify's `xpui.spa`.
#[must_use]
pub fn generate_theme_css(theme_id: &str, custom_css: &str) -> String {
    generate_theme_css_with_custom(theme_id, None, custom_css)
}

/// Variant of [`generate_theme_css`] supporting user-authored custom palettes (`theme_id == "custom"`).
#[must_use]
pub fn generate_theme_css_with_custom(
    theme_id: &str,
    custom_theme: Option<&CustomThemePalette>,
    custom_css: &str,
) -> String {
    let v = theme_vars(theme_id, custom_theme);
    let mut css = format!(
        r#"/* Sourcetify Injected Theme: {theme_id} (Spotify 1.3.13 Encore-Safe) */
:root,
.encore-dark-theme,
.encore-dark-theme .encore-base-set,
.encore-light-theme,
.encore-light-theme .encore-base-set {{
  color-scheme: {scheme};
  --spice-main: {canvas};
  --spice-sidebar: {sidebar};
  --spice-player: {sidebar};
  --spice-card: {surface};
  --spice-shadow: rgba(0, 0, 0, 0.45);
  --spice-text: {text};
  --spice-subtext: {subtext};
  --spice-button: {accent};
  --spice-button-active: {accent_hover};
  --spice-tab-active: {raised};
  --spice-notification: {accent};
  --background-base: {canvas} !important;
  --background-highlight: {surface} !important;
  --background-press: {raised} !important;
  --background-elevated-base: {surface} !important;
  --background-elevated-highlight: {raised} !important;
  --background-elevated-press: {raised} !important;
  --background-tinted-base: color-mix(in srgb, {accent} 10%, {surface}) !important;
  --background-tinted-highlight: color-mix(in srgb, {accent} 16%, {raised}) !important;
  --background-tinted-press: color-mix(in srgb, {accent} 22%, {raised}) !important;
  --text-base: {text} !important;
  --text-subdued: {subtext} !important;
  --text-bright-accent: {accent} !important;
  --essential-base: {text} !important;
  --essential-subdued: {subtext} !important;
  --essential-bright-accent: {accent} !important;
  --decorative-base: {text} !important;
  --decorative-subdued: {border} !important;
  --sourcetify-accent: {accent};
  --sourcetify-accent-hover: {accent_hover};
  --sourcetify-on-accent: {on_accent};
  --sourcetify-border: {border};
}}

.encore-dark-theme .encore-bright-accent-set,
.encore-light-theme .encore-bright-accent-set,
[data-encore-id="buttonPrimary"] {{
  --background-base: {accent} !important;
  --background-highlight: {accent_hover} !important;
  --background-press: {accent} !important;
  --text-base: {on_accent} !important;
  --essential-base: {on_accent} !important;
}}

html,
body,
#main,
.Root,
.Root__top-container,
.Root__main-view,
.main-view-container,
.main-view-container__scroll-node {{
  background-color: {canvas} !important;
  color: {text} !important;
}}

.Root__nav-bar,
.main-yourLibraryX-libraryContainer,
aside[aria-label="Your Library"] {{
  background-color: {sidebar} !important;
}}

.Root__now-playing-bar,
footer[data-testid="now-playing-bar"],
.sourcetify-npb {{
  background-color: {sidebar} !important;
}}

.main-card-card,
[data-testid="card"] {{
  background-color: transparent !important;
  border-radius: 8px !important;
  transition: background-color 140ms ease !important;
}}

.main-card-card:hover,
[data-testid="card"]:hover {{
  background-color: {surface} !important;
}}

/* Protect Spotify v1.3.13 profile/playlist/entity header from broad [data-testid*="ad"] rules */
[data-testid="entity-header"] {{
  display: flex !important;
  visibility: visible !important;
}}

button[data-testid="control-button-playpause"] {{
  background-color: {accent} !important;
  color: {on_accent} !important;
  border-radius: 9999px !important;
}}

button[data-testid="control-button-playpause"] > span {{
  background: transparent !important;
  color: {on_accent} !important;
}}

button[data-testid="play-button"] > [class*="button-primary__focus"],
button[data-testid="play-button"] > [class*="ButtonFocus"],
[data-encore-id="buttonPrimary"] > [class*="button-primary__focus"],
[data-encore-id="buttonPrimary"] > [class*="ButtonFocus"] {{
  background: transparent !important;
}}
"#,
        scheme = v.color_scheme,
        canvas = v.canvas,
        sidebar = v.sidebar,
        surface = v.surface,
        raised = v.raised,
        text = v.text,
        subtext = v.subtext,
        accent = v.accent,
        accent_hover = v.accent_hover,
        on_accent = v.on_accent,
        border = v.border,
    );

    if !custom_css.trim().is_empty() {
        css.push_str("\n/* User Custom CSS */\n");
        css.push_str(custom_css);
        css.push('\n');
    }

    css
}

/// Returns an embedded variable `.woff2` font asset for offline, CSP-safe injection into `xpui.spa`.
#[must_use]
pub fn embedded_font_asset(font_family: &str) -> Option<(&'static str, &'static [u8])> {
    match font_family {
        "geist" => Some((
            "sourcetify/fonts/geist.woff2",
            include_bytes!("../assets/fonts/geist.woff2"),
        )),
        "jetbrains-mono" => Some((
            "sourcetify/fonts/geist-mono.woff2",
            include_bytes!("../assets/fonts/geist-mono.woff2"),
        )),
        "space-grotesk" => Some((
            "sourcetify/fonts/space-grotesk.woff2",
            include_bytes!("../assets/fonts/space-grotesk.woff2"),
        )),
        _ => None,
    }
}

/// Generates curated Visual Customizer CSS: 8 player bar styles, 5 button styles,
/// 6 wrapper-based PFP frames, typography & tracklist density, and all visual extensions.
#[must_use]
pub fn generate_customization_css(config: &PatcherConfig) -> String {
    let has = |id: &str| config.enabled_extensions.iter().any(|ext| ext == id);

    let mut css = String::from(
        r#"/* Sourcetify Visual Customizer Studio (Curated) */
@property --sourcetify-angle {
  syntax: "<angle>";
  initial-value: 0deg;
  inherits: false;
}
@keyframes sourcetify-neon-pulse {
  0%, 100% { opacity: 0.78; }
  50% { opacity: 1; }
}
@keyframes sourcetify-aurora-sweep {
  0% { background-position: 0% 50%; }
  50% { background-position: 100% 50%; }
  100% { background-position: 0% 50%; }
}
@keyframes sourcetify-vinyl-spin {
  from { transform: rotate(0deg); }
  to { transform: rotate(360deg); }
}
@keyframes sourcetify-angle-spin {
  from { --sourcetify-angle: 0deg; }
  to { --sourcetify-angle: 360deg; }
}
@keyframes sourcetify-saber-hum {
  0%, 100% { opacity: 0.80; }
  50% { opacity: 1; }
}
"#,
    );

    // 1. Player Bar Style (8 curated presets)
    match config.player_bar_style.as_str() {
        "neon-pulse" => {
            css.push_str(
                r#"
/* Play Bar: neon-pulse (Ambient Glow) */
footer[data-testid="now-playing-bar"],
.Root__now-playing-bar,
.sourcetify-npb {
  border-top: 1px solid color-mix(in srgb, var(--sourcetify-accent) 28%, transparent) !important;
}
[data-testid="playback-progressbar"] .ISEJ4fISQcRgNTF5dVAA,
[data-testid="playback-progressbar"] .sourcetify-progress-fill {
  background: var(--sourcetify-accent) !important;
}
[data-testid="playback-progressbar"] [data-testid="progress-bar-background"] {
  position: relative !important;
}
[data-testid="playback-progressbar"] [data-testid="progress-bar-background"]::after {
  content: "";
  position: absolute;
  left: 0;
  top: 0;
  height: 100%;
  width: var(--progress-bar-transform, 0%);
  border-radius: inherit;
  pointer-events: none;
  box-shadow: 0 0 6px color-mix(in srgb, var(--sourcetify-accent) 48%, transparent), 0 0 12px color-mix(in srgb, var(--sourcetify-accent) 20%, transparent) !important;
  animation: sourcetify-neon-pulse 2.6s ease-in-out infinite !important;
}
body.sourcetify-is-paused [data-testid="playback-progressbar"] [data-testid="progress-bar-background"]::after {
  animation-play-state: paused !important;
  opacity: 0.55 !important;
}
"#,
            );
        }
        "spectrum-eq" => {
            css.push_str(
                r#"
/* Play Bar: spectrum-eq (Audio Spectrum) */
footer[data-testid="now-playing-bar"],
.Root__now-playing-bar,
.sourcetify-npb {
  border-top: 1px solid color-mix(in srgb, var(--sourcetify-accent) 26%, transparent) !important;
}
"#,
            );
        }
        "aurora-sweep" => {
            css.push_str(
                r#"
/* Play Bar: aurora-sweep (Aurora Silk) */
footer[data-testid="now-playing-bar"],
.Root__now-playing-bar,
.sourcetify-npb {
  background: linear-gradient(
    115deg,
    var(--spice-player) 0%,
    color-mix(in srgb, var(--sourcetify-accent) 10%, var(--spice-player)) 50%,
    var(--spice-player) 100%
  ) !important;
  background-size: 220% 220% !important;
  animation: sourcetify-aurora-sweep 14s ease infinite !important;
  border-top: 1px solid var(--sourcetify-border) !important;
}
body.sourcetify-is-paused footer[data-testid="now-playing-bar"],
body.sourcetify-is-paused .sourcetify-npb {
  animation-play-state: paused !important;
}
"#,
            );
        }
        "vinyl-spin" => {
            css.push_str(
                r#"
/* Play Bar: vinyl-spin (Turntable Vinyl) */
[data-testid="now-playing-bar"] [data-testid="cover-art-container"],
.sourcetify-npb-cover {
  border-radius: 9999px !important;
  border: 2px solid color-mix(in srgb, var(--sourcetify-accent) 55%, transparent) !important;
  overflow: hidden !important;
  animation: sourcetify-vinyl-spin 12s linear infinite !important;
}
body.sourcetify-is-paused [data-testid="now-playing-bar"] [data-testid="cover-art-container"],
body.sourcetify-is-paused .sourcetify-npb-cover {
  animation-play-state: paused !important;
}
[data-testid="now-playing-bar"] [data-testid="cover-art-container"] img,
.sourcetify-npb-cover img {
  border-radius: 9999px !important;
  border: none !important;
  animation: none !important;
}
"#,
            );
        }
        "glass-pill" => {
            css.push_str(
                r#"
/* Play Bar: glass-pill (Floating Dock — Grid-safe inner container) */
footer[data-testid="now-playing-bar"],
.sourcetify-npb {
  padding: 6px 10px 8px 10px !important;
  background: transparent !important;
}
footer[data-testid="now-playing-bar"] > div:first-child,
.sourcetify-npb > div:first-child {
  border-radius: 16px !important;
  background: color-mix(in srgb, var(--spice-card) 92%, var(--spice-player)) !important;
  border: 1px solid var(--sourcetify-border) !important;
  box-shadow: 0 10px 28px rgba(0, 0, 0, 0.42) !important;
  padding-inline: 12px !important;
}
"#,
            );
        }
        "lightsaber-jedi" => {
            css.push_str(
                r#"
/* Play Bar: lightsaber-jedi (Kyber Emerald) */
[data-testid="playback-progressbar"] [data-testid="progress-bar"],
[data-testid="playback-progressbar"] .sourcetify-progress-track {
  color: #34f59a !important;
}
[data-testid="playback-progressbar"] .ISEJ4fISQcRgNTF5dVAA,
[data-testid="playback-progressbar"] .sourcetify-progress-fill {
  background: linear-gradient(90deg, #10b981, #6ee7b7 82%, #ecfdf5) !important;
}
[data-testid="playback-progressbar"] [data-testid="progress-bar-background"] {
  position: relative !important;
}
[data-testid="playback-progressbar"] [data-testid="progress-bar-background"]::after {
  content: "";
  position: absolute;
  left: 0;
  top: 0;
  height: 100%;
  width: var(--progress-bar-transform, 0%);
  border-radius: inherit;
  pointer-events: none;
  box-shadow: 0 0 5px rgba(52, 245, 154, 0.55), 0 0 10px rgba(52, 245, 154, 0.22) !important;
  animation: sourcetify-saber-hum 2.2s ease-in-out infinite !important;
}
[data-testid="playback-progressbar"] [data-testid="progress-bar-handle"],
[data-testid="playback-progressbar"] .sourcetify-progress-handle {
  background: #d4d4d8 !important;
  border: 2px solid #27272a !important;
  border-radius: 3px !important;
}
"#,
            );
        }
        "lightsaber-sith" => {
            css.push_str(
                r#"
/* Play Bar: lightsaber-sith (Kyber Crimson) */
[data-testid="playback-progressbar"] [data-testid="progress-bar"],
[data-testid="playback-progressbar"] .sourcetify-progress-track {
  color: #ff2a3c !important;
}
[data-testid="playback-progressbar"] .ISEJ4fISQcRgNTF5dVAA,
[data-testid="playback-progressbar"] .sourcetify-progress-fill {
  background: linear-gradient(90deg, #991b1b, #ff2a3c 82%, #ffe4e6) !important;
}
[data-testid="playback-progressbar"] [data-testid="progress-bar-background"] {
  position: relative !important;
}
[data-testid="playback-progressbar"] [data-testid="progress-bar-background"]::after {
  content: "";
  position: absolute;
  left: 0;
  top: 0;
  height: 100%;
  width: var(--progress-bar-transform, 0%);
  border-radius: inherit;
  pointer-events: none;
  box-shadow: 0 0 5px rgba(255, 42, 60, 0.55), 0 0 10px rgba(255, 42, 60, 0.22) !important;
  animation: sourcetify-saber-hum 2s ease-in-out infinite !important;
}
[data-testid="playback-progressbar"] [data-testid="progress-bar-handle"],
[data-testid="playback-progressbar"] .sourcetify-progress-handle {
  background: #18181b !important;
  border: 2px solid #ef4444 !important;
  border-radius: 3px !important;
}
"#,
            );
        }
        "liquid-dock" => {
            css.push_str(
                r#"
/* Play Bar: liquid-dock (Liquid Glass Dock — zero heavy blur) */
[data-testid="now-playing-bar"],
.sourcetify-npb {
  margin: 0 14px 12px 14px !important;
  border-radius: 22px !important;
  background: linear-gradient(180deg, rgba(255, 255, 255, 0.085) 0%, color-mix(in srgb, var(--spice-card, #121621) 90%, transparent) 100%) !important;
  border: 1px solid rgba(255, 255, 255, 0.14) !important;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.16), 0 14px 36px rgba(0, 0, 0, 0.55) !important;
}
"#,
            );
        }
        _ => {}
    }

    // 2. Button Style (5 curated presets)
    match config.button_style.as_str() {
        "pill-glow" => {
            css.push_str(
                r#"
/* Buttons: pill-glow */
button[data-testid="play-button"] > [class*="button-primary__inner"],
button[data-testid="play-button"] > [class*="ButtonInner"],
[data-encore-id="buttonPrimary"] > [class*="button-primary__inner"],
[data-encore-id="buttonPrimary"] > [class*="ButtonInner"],
button[data-testid="control-button-playpause"] {
  --encore-button-corner-radius: 9999px;
  border-radius: 9999px !important;
  transition: transform 140ms cubic-bezier(0.22, 1, 0.36, 1), box-shadow 160ms ease !important;
}
button[data-testid="play-button"]:hover > [class*="button-primary__inner"],
button[data-testid="play-button"]:hover > [class*="ButtonInner"],
[data-encore-id="buttonPrimary"]:hover > [class*="button-primary__inner"],
[data-encore-id="buttonPrimary"]:hover > [class*="ButtonInner"],
button[data-testid="control-button-playpause"]:hover {
  transform: scale(1.05) !important;
  box-shadow: 0 0 14px color-mix(in srgb, var(--sourcetify-accent) 48%, transparent) !important;
}
"#,
            );
        }
        "squircle-sharp" => {
            css.push_str(
                r#"
/* Buttons: squircle-sharp */
button[data-testid="play-button"] > [class*="button-primary__inner"],
button[data-testid="play-button"] > [class*="ButtonInner"],
[data-encore-id="buttonPrimary"] > [class*="button-primary__inner"],
[data-encore-id="buttonPrimary"] > [class*="ButtonInner"],
button[data-testid="control-button-playpause"] {
  --encore-button-corner-radius: 10px;
  border-radius: 10px !important;
}
"#,
            );
        }
        "outline-editorial" => {
            css.push_str(
                r#"
/* Buttons: outline-editorial */
button[data-testid="play-button"] > [class*="button-primary__inner"],
button[data-testid="play-button"] > [class*="ButtonInner"],
[data-encore-id="buttonPrimary"] > [class*="button-primary__inner"],
[data-encore-id="buttonPrimary"] > [class*="ButtonInner"],
button[data-testid="control-button-playpause"] {
  --encore-button-corner-radius: 6px;
  border-radius: 6px !important;
  background: transparent !important;
  color: var(--sourcetify-accent) !important;
  border: 1px solid var(--sourcetify-accent) !important;
}
button[data-testid="control-button-playpause"] > span {
  background: transparent !important;
  color: var(--sourcetify-accent) !important;
}
button[data-testid="play-button"]:hover > [class*="button-primary__inner"],
button[data-testid="play-button"]:hover > [class*="ButtonInner"],
[data-encore-id="buttonPrimary"]:hover > [class*="button-primary__inner"],
[data-encore-id="buttonPrimary"]:hover > [class*="ButtonInner"],
button[data-testid="control-button-playpause"]:hover {
  background: var(--sourcetify-accent) !important;
  color: var(--sourcetify-on-accent) !important;
}
button[data-testid="control-button-playpause"]:hover > span {
  color: var(--sourcetify-on-accent) !important;
}
"#,
            );
        }
        "tactile-3d" => {
            css.push_str(
                r#"
/* Buttons: tactile-3d */
button[data-testid="play-button"] > [class*="button-primary__inner"],
button[data-testid="play-button"] > [class*="ButtonInner"],
[data-encore-id="buttonPrimary"] > [class*="button-primary__inner"],
[data-encore-id="buttonPrimary"] > [class*="ButtonInner"],
button[data-testid="control-button-playpause"] {
  --encore-button-corner-radius: 12px;
  border-radius: 12px !important;
  box-shadow: 0 3px 0 color-mix(in srgb, var(--sourcetify-accent) 45%, #000000) !important;
  transition: transform 90ms ease, box-shadow 90ms ease !important;
}
button[data-testid="play-button"]:active > [class*="button-primary__inner"],
button[data-testid="play-button"]:active > [class*="ButtonInner"],
[data-encore-id="buttonPrimary"]:active > [class*="button-primary__inner"],
[data-encore-id="buttonPrimary"]:active > [class*="ButtonInner"],
button[data-testid="control-button-playpause"]:active {
  transform: translateY(2px) !important;
  box-shadow: 0 1px 0 color-mix(in srgb, var(--sourcetify-accent) 45%, #000000) !important;
}
"#,
            );
        }
        _ => {}
    }

    // 3. PFP Avatar Frame (6 curated presets — rendered on wrapper container .sourcetify-pfp-wrap)
    match config.pfp_frame_style.as_str() {
        "emerald-ring" => {
            css.push_str(
                r#"
/* PFP Frame: emerald-ring (Accent Ring) */
.sourcetify-pfp-wrap {
  display: inline-flex !important;
  align-items: center !important;
  justify-content: center !important;
  border-radius: 9999px !important;
  padding: 2px !important;
  background: var(--sourcetify-accent) !important;
  box-shadow: 0 0 10px color-mix(in srgb, var(--sourcetify-accent) 32%, transparent) !important;
  overflow: visible !important;
}
.sourcetify-pfp-wrap img {
  border-radius: 9999px !important;
}
"#,
            );
        }
        "neon-rotate" => {
            css.push_str(
                r#"
/* PFP Frame: neon-rotate (Prism Orbit) */
.sourcetify-pfp-wrap {
  display: inline-flex !important;
  align-items: center !important;
  justify-content: center !important;
  border-radius: 9999px !important;
  padding: 2px !important;
  background: conic-gradient(from var(--sourcetify-angle), var(--sourcetify-accent), #38bdf8, #a78bfa, var(--sourcetify-accent)) !important;
  animation: sourcetify-angle-spin 4s linear infinite !important;
  overflow: visible !important;
}
.sourcetify-pfp-wrap img {
  border-radius: 9999px !important;
}
"#,
            );
        }
        "gold-crown" => {
            css.push_str(
                r#"
/* PFP Frame: gold-crown (Warm Gold) */
.sourcetify-pfp-wrap {
  display: inline-flex !important;
  align-items: center !important;
  justify-content: center !important;
  border-radius: 9999px !important;
  padding: 2px !important;
  background: linear-gradient(135deg, #f59e0b, #fde68a 50%, #d97706) !important;
  box-shadow: 0 0 10px rgba(245, 158, 11, 0.28) !important;
  overflow: visible !important;
}
.sourcetify-pfp-wrap img {
  border-radius: 9999px !important;
}
"#,
            );
        }
        "holo-prism" => {
            css.push_str(
                r#"
/* PFP Frame: holo-prism (Iridescent Halo) */
.sourcetify-pfp-wrap {
  display: inline-flex !important;
  align-items: center !important;
  justify-content: center !important;
  border-radius: 9999px !important;
  padding: 2px !important;
  background: conic-gradient(from var(--sourcetify-angle), #7fe3c4, #7cd8e6, #b79cff, #f4a46c, #7fe3c4) !important;
  animation: sourcetify-angle-spin 6s linear infinite !important;
  overflow: visible !important;
}
.sourcetify-pfp-wrap img {
  border-radius: 9999px !important;
}
"#,
            );
        }
        "saber-duel" => {
            css.push_str(
                r#"
/* PFP Frame: saber-duel (Dual Kyber) */
.sourcetify-pfp-wrap {
  display: inline-flex !important;
  align-items: center !important;
  justify-content: center !important;
  border-radius: 9999px !important;
  padding: 2px !important;
  background: conic-gradient(from var(--sourcetify-angle), #34f59a 0deg 170deg, #ffffff 180deg, #ff2a3c 190deg 350deg, #ffffff 360deg) !important;
  animation: sourcetify-angle-spin 3.8s linear infinite !important;
  overflow: visible !important;
}
.sourcetify-pfp-wrap img {
  border-radius: 9999px !important;
}
"#,
            );
        }
        _ => {}
    }

    // 4. Typography Studio (offline embedded .woff2 @font-face for Geist, Mono, Space Grotesk)
    let (font_face_css, font_stack) = match config.font_family.as_str() {
        "geist" => (
            r#"@font-face {
  font-family: "SourcetifyGeist";
  src: url("/sourcetify/fonts/geist.woff2") format("woff2");
  font-weight: 100 900;
  font-style: normal;
  font-display: swap;
}"#,
            Some(r#""SourcetifyGeist", "Segoe UI Variable", system-ui, sans-serif"#),
        ),
        "space-grotesk" => (
            r#"@font-face {
  font-family: "SourcetifySpaceGrotesk";
  src: url("/sourcetify/fonts/space-grotesk.woff2") format("woff2");
  font-weight: 300 700;
  font-style: normal;
  font-display: swap;
}"#,
            Some(r#""SourcetifySpaceGrotesk", "Segoe UI Variable", system-ui, sans-serif"#),
        ),
        "jetbrains-mono" => (
            r#"@font-face {
  font-family: "SourcetifyMono";
  src: url("/sourcetify/fonts/geist-mono.woff2") format("woff2");
  font-weight: 100 900;
  font-style: normal;
  font-display: swap;
}"#,
            Some(r#""SourcetifyMono", "Cascadia Code", Consolas, monospace"#),
        ),
        "inter" => (
            "",
            Some(r#""Inter", "Segoe UI Variable", "Segoe UI", sans-serif"#),
        ),
        "system-ui" => (
            "",
            Some(r#""Segoe UI Variable", "Segoe UI", system-ui, sans-serif"#),
        ),
        _ => ("", None),
    };
    if let Some(stack) = font_stack {
        css.push_str(&format!(
            r#"
/* Typography: {} */
{font_face_css}
:root,
body,
.encore-dark-theme,
.encore-light-theme {{
  --font-family: {stack} !important;
  --encore-body-font-stack: {stack} !important;
  --encore-title-font-stack: {stack} !important;
}}
body,
button,
input,
textarea,
[data-encore-id] {{
  font-family: {stack} !important;
}}
"#,
            config.font_family
        ));
    }

    // 5. Tracklist Density
    match config.tracklist_density.as_str() {
        "compact" => {
            css.push_str(
                r#"
/* Density: compact (44px) */
[data-testid="tracklist-row"] {
  --row-height: 44px;
  height: 44px !important;
  min-height: 44px !important;
  padding-block: 2px !important;
}
"#,
            );
        }
        "comfortable" => {
            css.push_str(
                r#"
/* Density: comfortable (62px) */
[data-testid="tracklist-row"] {
  --row-height: 62px;
  height: 62px !important;
  min-height: 62px !important;
  padding-block: 4px !important;
}
"#,
            );
        }
        _ => {}
    }

    // 6. Visual & Player Extensions
    if has("animated-cover-glow") {
        css.push_str(
            r#"
/* Extension: animated-cover-glow */
[data-testid="now-playing-widget"] [data-testid="cover-art-image"],
.sourcetify-npb-cover {
  box-shadow: 0 0 12px color-mix(in srgb, var(--sourcetify-accent) 28%, transparent) !important;
}
"#,
        );
    }

    if has("mini-eq-visualizer") || config.player_bar_style == "spectrum-eq" {
        css.push_str(
            r#"
/* Extension: mini-eq-visualizer (Progressive Seekbar Spectrum EQ — JS rAF driven) */
[data-testid="playback-progressbar"] {
  position: relative !important;
  overflow: visible !important;
}
.sourcetify-seekbar-spectrum {
  position: absolute !important;
  bottom: calc(50% + 3px) !important;
  left: 0;
  height: 16px !important;
  pointer-events: none !important;
  z-index: 2 !important;
  display: block !important;
  transition: opacity 220ms ease;
}
.sourcetify-seekbar-spectrum[data-mode="paused"] {
  opacity: 0.42;
}
"#,
        );
    }

    if has("sleek-progress-tooltip") {
        let is_lightsaber = matches!(
            config.player_bar_style.as_str(),
            "lightsaber-jedi" | "lightsaber-sith"
        );
        css.push_str(
            r#"
/* Extension: sleek-progress-tooltip */
[data-testid="playback-progressbar"]:hover [data-testid="progress-bar"],
[data-testid="playback-progressbar"]:hover .sourcetify-progress-track {
  --progress-bar-height: 6px;
}
"#,
        );
        if !is_lightsaber {
            css.push_str(
                r#"[data-testid="playback-progressbar"] [data-testid="progress-bar-handle"],
[data-testid="playback-progressbar"] .sourcetify-progress-handle {
  background: var(--sourcetify-accent) !important;
  box-shadow: 0 0 8px color-mix(in srgb, var(--sourcetify-accent) 55%, transparent) !important;
}
"#,
            );
        }
    }

    if has("ambient-now-playing") {
        css.push_str(
            r#"
/* Extension: ambient-now-playing (Strictly right Now-Playing panel; never touches entity-header) */
.sourcetify-npv-panel,
.Root__right-sidebar,
[data-testid="NPV_Panel_OpenDiv"] {
  position: relative !important;
  overflow: hidden !important;
}
.sourcetify-npv-panel::before,
.Root__right-sidebar::before {
  content: "";
  position: absolute;
  inset: -24px;
  background-image: var(--sourcetify-cover-url, none);
  background-size: cover;
  background-position: center;
  opacity: 0.22;
  filter: blur(36px) saturate(1.35);
  pointer-events: none;
  z-index: 0;
  transition: background-image 600ms ease, opacity 400ms ease;
}
.sourcetify-npv-panel > *,
.Root__right-sidebar > * {
  position: relative;
  z-index: 1;
  background-color: transparent !important;
}
.sourcetify-npv-panel > div > div,
.Root__right-sidebar > div > div {
  background-color: transparent !important;
}
"#,
        );
    }

    if has("volume-percent-scroll") {
        css.push_str(
            r#"
/* Extension: volume-percent-scroll */
.sourcetify-vol-pill {
  font-variant-numeric: tabular-nums;
  font-size: 11px;
  font-weight: 600;
  line-height: 1;
  color: var(--text-subdued, #a3a3a3);
  min-width: 32px;
  text-align: right;
  margin-left: 6px;
  user-select: none;
  pointer-events: none;
}
"#,
        );
    }

    if has("sleep-timer") {
        css.push_str(
            r#"
/* Extension: sleep-timer */
.sourcetify-sleep-wrap {
  position: relative;
  display: inline-flex;
  align-items: center;
  margin-left: 6px;
}
.sourcetify-sleep-btn {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  height: 26px;
  padding: 0 7px;
  border-radius: 9999px;
  border: 1px solid transparent;
  background: transparent;
  color: var(--text-subdued, #a3a3a3);
  font-size: 11px;
  font-weight: 600;
  font-variant-numeric: tabular-nums;
  cursor: pointer;
  transition: color 140ms ease, background-color 140ms ease, border-color 140ms ease;
}
.sourcetify-sleep-btn:hover {
  color: var(--text-base, #fff);
  background: rgba(255, 255, 255, 0.08);
}
.sourcetify-sleep-btn[data-active="true"] {
  color: var(--sourcetify-accent);
  background: color-mix(in srgb, var(--sourcetify-accent) 14%, transparent);
  border-color: color-mix(in srgb, var(--sourcetify-accent) 32%, transparent);
}
.sourcetify-sleep-menu {
  position: fixed;
  z-index: 99998;
  min-width: 148px;
  padding: 6px;
  border-radius: 12px;
  background: var(--spice-card, #121212);
  border: 1px solid var(--sourcetify-border, rgba(255, 255, 255, 0.12));
  box-shadow: 0 12px 32px rgba(0, 0, 0, 0.55);
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.sourcetify-sleep-menu button {
  all: unset;
  padding: 7px 10px;
  border-radius: 8px;
  font-size: 12px;
  font-weight: 500;
  color: var(--spice-text, #f4f4f4);
  cursor: pointer;
  transition: background-color 120ms ease;
}
.sourcetify-sleep-menu button:hover {
  background: color-mix(in srgb, var(--sourcetify-accent) 18%, transparent);
}
"#,
        );
    }

    if has("lyrics-focus") {
        css.push_str(
            r#"
/* Extension: lyrics-focus copy button */
.sourcetify-copy-lyrics-btn {
  position: fixed;
  bottom: 108px;
  right: 28px;
  z-index: 9000;
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 7px 12px;
  border-radius: 9999px;
  border: 1px solid var(--sourcetify-border, rgba(255, 255, 255, 0.14));
  background: color-mix(in srgb, var(--spice-card, #121212) 92%, transparent);
  color: var(--spice-text, #f4f4f4);
  font-size: 12px;
  font-weight: 600;
  cursor: pointer;
  transition: border-color 140ms ease, transform 140ms ease;
}
.sourcetify-copy-lyrics-btn:hover {
  border-color: var(--sourcetify-accent);
  transform: translateY(-1px);
}
"#,
        );
    }

    if has("hide-podcasts-audiobooks") {
        css.push_str(
            r#"
/* Extension: hide-podcasts-audiobooks */
section[aria-label*="Podcast"],
section[aria-label*="Episodes"],
section[aria-label*="Audiobook"],
[data-testid="home-page"] a[href*="/episode/"],
[data-testid="home-page"] a[href*="/show/"] {
  display: none !important;
}
"#,
        );
    }

    if has("oled-pure-black-cards") {
        css.push_str(
            r#"
/* Extension: oled-pure-black-cards */
.main-entityHeader-backgroundColor,
.main-actionBarBackground-background,
.main-home-homeHeader {
  background-image: none !important;
  background-color: var(--spice-main) !important;
}
"#,
        );
    }

    if has("immersive-fullscreen") {
        css.push_str(
            r#"
/* Extension: immersive-fullscreen */
html.sourcetify-cinema-mode .Root__nav-bar,
html.sourcetify-cinema-mode .Root__right-sidebar,
html.sourcetify-cinema-mode .Root__globalNav {
  display: none !important;
}
"#,
        );
    }

    if has("zero-video-mode") {
        css.push_str(
            r#"
/* Extension: zero-video-mode */
video,
[data-testid="canvas-ad-container"],
.VideoPlayer__container,
button[aria-label*="Switch to video"],
button[aria-label*="Mudar para vídeo"] {
  display: none !important;
  visibility: hidden !important;
}
"#,
        );
    }

    if has("cinema-visualizer") {
        css.push_str(
            r#"
/* Extension: cinema-visualizer (24-band WASAPI FFT canvas) */
.sourcetify-cinema-viz {
  position: fixed;
  left: 50%;
  bottom: 96px;
  transform: translateX(-50%);
  width: min(760px, 72vw);
  height: 76px;
  pointer-events: none;
  z-index: 8000;
  opacity: 0.78;
}
"#,
        );
    }

    if has("command-palette") {
        css.push_str(
            r#"
/* Extension: command-palette (Ctrl+K) */
.sourcetify-cmdk-backdrop {
  position: fixed;
  inset: 0;
  z-index: 99997;
  display: flex;
  align-items: flex-start;
  justify-content: center;
  padding-top: 14vh;
  background: rgba(0, 0, 0, 0.56);
}
.sourcetify-cmdk-box {
  width: min(520px, 92vw);
  border-radius: 14px;
  overflow: hidden;
  background: var(--spice-card, #111111);
  border: 1px solid var(--sourcetify-border, rgba(255, 255, 255, 0.14));
  box-shadow: 0 24px 64px rgba(0, 0, 0, 0.65);
}
.sourcetify-cmdk-input {
  width: 100%;
  padding: 14px 16px;
  border: none;
  outline: none;
  background: transparent;
  color: var(--spice-text, #f4f4f4);
  font-size: 14px;
  border-bottom: 1px solid var(--sourcetify-border, rgba(255, 255, 255, 0.08));
}
.sourcetify-cmdk-list {
  max-height: 300px;
  overflow-y: auto;
  padding: 6px;
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.sourcetify-cmdk-item {
  all: unset;
  padding: 9px 12px;
  border-radius: 8px;
  font-size: 13px;
  color: var(--spice-text, #f4f4f4);
  cursor: pointer;
  display: flex;
  justify-content: space-between;
  align-items: center;
}
.sourcetify-cmdk-item[data-active="true"],
.sourcetify-cmdk-item:hover {
  background: color-mix(in srgb, var(--sourcetify-accent) 20%, transparent);
}
.sourcetify-cmdk-kbd {
  font-size: 10px;
  opacity: 0.65;
  font-family: ui-monospace, Consolas, monospace;
}
"#,
        );
    }

    if has("cover-art-zoom") {
        css.push_str(
            r#"
/* Extension: cover-art-zoom */
[data-testid="now-playing-widget"] [data-testid="cover-art-image"],
[data-testid="now-playing-widget-v2"] img,
.sourcetify-npb-cover {
  cursor: zoom-in !important;
}
.sourcetify-cover-lightbox {
  position: fixed;
  inset: 0;
  z-index: 99998;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 14px;
  background: rgba(0, 0, 0, 0.82);
  padding: 24px;
}
.sourcetify-cover-lightbox img {
  max-width: min(560px, 84vw);
  max-height: 72vh;
  border-radius: 14px;
  box-shadow: 0 24px 64px rgba(0, 0, 0, 0.72);
}
.sourcetify-cover-lightbox-actions {
  display: flex;
  gap: 10px;
}
.sourcetify-cover-lightbox-actions button {
  padding: 7px 14px;
  border-radius: 9999px;
  border: 1px solid var(--sourcetify-border, rgba(255, 255, 255, 0.16));
  background: var(--spice-card, #181818);
  color: var(--spice-text, #f4f4f4);
  font-size: 12px;
  font-weight: 600;
  cursor: pointer;
}
"#,
        );
    }

    if has("ram-saver-engine") {
        css.push_str(
            r#"
/* Extension: ram-saver-engine */
[data-testid="tracklist-row"] {
  content-visibility: auto;
  contain-intrinsic-size: auto 56px;
}
html.sourcetify-window-unfocused *,
html.sourcetify-window-unfocused *::before,
html.sourcetify-window-unfocused *::after {
  animation-play-state: paused !important;
}
"#,
        );
    }

    if has("ambient-window-bleed") {
        css.push_str(
            r#"
/* Extension: ambient-window-bleed (Zero-blur radial cover bleed) */
.Root__main-view,
[data-testid="main-view-container"] {
  background-image: radial-gradient(ellipse 85% 50% at 50% 0%, rgba(var(--sourcetify-ambient-rgb, 140, 235, 208), 0.20) 0%, transparent 72%) !important;
}
"#,
        );
    }

    if has("icon-only-sidebar") {
        css.push_str(
            r#"
/* Extension: icon-only-sidebar (Rustify-style 72px rail) */
:root {
  --left-sidebar-width: 72px !important;
}
.Root__nav-bar {
  width: 72px !important;
  min-width: 72px !important;
  max-width: 72px !important;
}
"#,
        );
    }

    if has("rustify-lyrics") {
        css.push_str(
            r#"
/* Extension: rustify-lyrics (Cinema synced lyrics fade mask) */
[data-testid="lyrics-page"],
.main-lyricsCinema-container {
  mask-image: linear-gradient(to bottom, transparent 0%, #000 14%, #000 86%, transparent 100%);
  -webkit-mask-image: linear-gradient(to bottom, transparent 0%, #000 14%, #000 86%, transparent 100%);
}
[data-testid="fullscreen-lyric"] {
  text-align: center !important;
  opacity: 0.34;
  transition: opacity 200ms ease, transform 200ms ease;
}
[data-testid="fullscreen-lyric"][data-testid="fullscreen-lyric"].active,
[data-testid="fullscreen-lyric"][aria-current="true"],
[data-testid="fullscreen-lyric"].main-lyricsCinema-activeLine {
  color: #ffffff !important;
  opacity: 1 !important;
  transform: scale(1.03);
}
"#,
        );
    }

    if has("focus-cover-mode") {
        css.push_str(
            r#"
/* Extension: focus-cover-mode (Alt+F centered HD cover stage) */
.sourcetify-focus-overlay {
  position: fixed;
  inset: 0 0 98px 0;
  z-index: 99990;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 18px;
  padding: 32px;
  background: radial-gradient(circle at 50% 42%, rgba(var(--sourcetify-ambient-rgb, 140, 235, 208), 0.28) 0%, rgba(7, 9, 14, 0.94) 68%);
}
.sourcetify-focus-overlay img {
  width: min(320px, 56vw);
  height: min(320px, 56vw);
  object-fit: cover;
  border-radius: 20px;
  border: 1px solid rgba(255, 255, 255, 0.16);
  box-shadow: 0 28px 72px rgba(0, 0, 0, 0.72);
}
.sourcetify-focus-title {
  font-size: 24px;
  font-weight: 700;
  color: #f8fafc;
  text-align: center;
}
.sourcetify-focus-artist {
  font-size: 14px;
  color: rgba(248, 250, 252, 0.68);
  text-align: center;
}
.sourcetify-focus-close {
  position: absolute;
  top: 20px;
  right: 24px;
  padding: 7px 14px;
  border-radius: 9999px;
  border: 1px solid rgba(255, 255, 255, 0.18);
  background: rgba(15, 18, 26, 0.85);
  color: #f8fafc;
  font-size: 12px;
  font-weight: 600;
  cursor: pointer;
}
"#,
        );
    }

    // 7. Modular UI Debloat Flags (strictly targeted — never touches entity-header)
    for flag in &config.debloat_flags {
        match flag.as_str() {
            "hide-switch-to-video" => css.push_str(
                "\n/* Debloat: hide-switch-to-video */\nbutton[aria-label*=\"Switch to video\"], button[aria-label*=\"Mudar para vídeo\"], button[data-testid=\"music-video-toggle\"] { display: none !important; }\n",
            ),
            "hide-merch-concerts" => css.push_str(
                "\n/* Debloat: hide-merch-concerts */\nsection[aria-label*=\"Merch\"], section[aria-label*=\"On Tour\"], section[aria-label*=\"Concerts\"], [data-testid=\"artist-page\"] section:has(a[href*=\"/concert/\"]), [data-testid=\"artist-page\"] section:has(a[href*=\"/merch\"]) { display: none !important; }\n",
            ),
            "hide-whats-new" => css.push_str(
                "\n/* Debloat: hide-whats-new */\nbutton[data-testid=\"whats-new-feed-button\"], button[aria-label*=\"What's New\"], button[aria-label*=\"Novidades\"] { display: none !important; }\n",
            ),
            "hide-friend-activity" => css.push_str(
                "\n/* Debloat: hide-friend-activity */\nbutton[data-testid=\"friend-activity-button\"], button[aria-label*=\"Friend Activity\"], button[aria-label*=\"Atividade dos amigos\"] { display: none !important; }\n",
            ),
            "hide-install-app" => css.push_str(
                "\n/* Debloat: hide-install-app */\na[href*=\"/download\"], button[data-testid=\"upgrade-button\"], button[title*=\"Upgrade to Premium\"], button[aria-label*=\"Explore Premium\"] { display: none !important; }\n",
            ),
            "hide-about-artist" => css.push_str(
                "\n/* Debloat: hide-about-artist */\n[data-testid=\"about-artist-section\"], .sourcetify-npv-panel section[aria-label*=\"About the artist\"] { display: none !important; }\n",
            ),
            _ => {}
        }
    }

    css
}

/// Generates `sourcetify/perf.css` containing Anti-Lag rules, motion profile timing,
/// and visual extension styles.
#[must_use]
pub fn generate_perf_css(
    enabled_extensions: &[String],
    motion_profile: &str,
    reduced_motion: bool,
) -> String {
    let has = |id: &str| enabled_extensions.iter().any(|ext| ext == id);

    let (dur_fast, dur_base, ease) = if reduced_motion || motion_profile == "instant" {
        ("0ms", "0ms", "linear")
    } else if motion_profile == "silky-spring" {
        ("140ms", "240ms", "cubic-bezier(0.16, 1, 0.3, 1)")
    } else {
        ("90ms", "150ms", "cubic-bezier(0.22, 1, 0.36, 1)")
    };

    let mut css = format!(
        r#"/* Sourcetify Performance & Motion CSS (profile: {motion_profile}) */
:root {{
  --sourcetify-duration-fast: {dur_fast};
  --sourcetify-duration-base: {dur_base};
  --sourcetify-ease: {ease};
}}
"#
    );

    if has("anti-lag-canvas") {
        css.push_str(
            r#"
/* Extension: anti-lag-canvas — reduce CEF compositing & blur stalls */
*, *::before, *::after {
  backdrop-filter: none !important;
  -webkit-backdrop-filter: none !important;
}
.main-home-homeHeader,
.main-entityHeader-backgroundColor,
.main-actionBarBackground-background,
.main-topBar-background {
  filter: none !important;
  box-shadow: none !important;
}
.main-view-container__scroll-node,
[data-testid="track-list"],
.os-viewport {
  contain: layout style !important;
  transform: translateZ(0);
}
[data-testid="home-page"] section,
[data-testid="grid-container"] {
  content-visibility: auto;
  contain-intrinsic-size: 0 320px;
}
"#,
        );
    }

    if has("gpu-120hz-motion") && !reduced_motion && motion_profile != "instant" {
        css.push_str(
            r#"
/* Extension: gpu-120hz-motion — compositor-only transforms & opacity */
button,
[data-testid="tracklist-row"],
[data-testid="card"],
.main-card-card {
  transition: transform var(--sourcetify-duration-fast) var(--sourcetify-ease),
              opacity var(--sourcetify-duration-fast) var(--sourcetify-ease),
              background-color var(--sourcetify-duration-base) var(--sourcetify-ease) !important;
}
[data-testid="tracklist-row"]:hover {
  transform: translate3d(2px, 0, 0);
}
"#,
        );
    }

    if has("clean-bloat") {
        css.push_str(
            r#"
/* Extension: clean-bloat — remove upsells and promotional clutter */
button[title*="Upgrade to Premium"],
a[href*="/premium"],
[data-testid="upgrade-button"],
[data-testid="home-page-billboard"],
.main-leaderboard-container,
.sponsor-container {
  display: none !important;
}
"#,
        );
    }

    if has("compact-sidebar") {
        css.push_str(
            r#"
/* Extension: compact-sidebar — dense library rows & ultra-thin scrollbars */
.main-yourLibraryX-listItem {
  min-height: 44px !important;
  padding-top: 2px !important;
  padding-bottom: 2px !important;
}
::-webkit-scrollbar {
  width: 6px !important;
  height: 6px !important;
}
::-webkit-scrollbar-thumb {
  border-radius: 999px !important;
  background: rgba(255, 255, 255, 0.18) !important;
}
"#,
        );
    }

    if has("lyrics-focus") {
        css.push_str(
            r#"
/* Extension: lyrics-focus — high-contrast centered lyrics stage */
[data-testid="fullscreen-lyric"],
.lyrics-lyricsContent-lyric {
  transition: transform var(--sourcetify-duration-base) var(--sourcetify-ease),
              opacity var(--sourcetify-duration-base) var(--sourcetify-ease) !important;
}
.lyrics-lyricsContent-active {
  transform: scale(1.03) translateZ(0);
}
"#,
        );
    }

    if reduced_motion || motion_profile == "instant" {
        css.push_str(
            r#"
/* Reduced Motion / Instant Profile */
*, *::before, *::after {
  animation-duration: 0.001ms !important;
  transition-duration: 0.001ms !important;
}
"#,
        );
    }

    css
}

/// Combines enabled community plugin CSS blocks into an annotated stylesheet section.
#[must_use]
pub fn generate_user_extensions_css(user_plugins: &[UserExtensionInfo]) -> String {
    let mut out = String::new();
    for plugin in user_plugins {
        if plugin.css_code.trim().is_empty() {
            continue;
        }
        out.push_str(&format!(
            "\n/* Community Extension CSS: {} ({}) */\n{}\n",
            plugin.id, plugin.name, plugin.css_code
        ));
    }
    out
}

/// Generates `sourcetify/extensions.js`.
#[must_use]
pub fn generate_extensions_js(config: &PatcherConfig) -> String {
    generate_extensions_js_with_plugins(config, &[])
}

/// Generates an isolated script file (`sourcetify/plugins/<id>.js`) for a single community extension.
#[must_use]
pub fn generate_user_plugin_js(plugin: &UserExtensionInfo) -> String {
    let id_json = serde_json::to_string(&plugin.id).unwrap_or_else(|_| String::from("\"\""));
    format!(
        "// Sourcetify Community Plugin: {id}\n(function (Sourcetify) {{\n  \"use strict\";\n  const __pluginId = {id_json};\n  try {{\n{code}\n  }} catch (err) {{\n    console.error(\"[Sourcetify Plugin]\", __pluginId, err);\n  }}\n}})(window.__sourcetifyApi || window.Sourcetify);\n",
        id = plugin.id,
        id_json = id_json,
        code = plugin.js_code,
    )
}

/// Generates `sourcetify/extensions.js` with runtime override keeping, DOM tagging,
/// real play/pause detection, WASAPI-backed Spectrum EQ with organic rAF fallback,
/// dynamic cover accent, ambient panel backdrop, volume % + fine scroll, sleep timer,
/// lyrics copy action, and the Community SDK.
#[must_use]
pub fn generate_extensions_js_with_plugins(
    config: &PatcherConfig,
    user_plugins: &[UserExtensionInfo],
) -> String {
    let version = env!("CARGO_PKG_VERSION");
    let version_json = serde_json::to_string(version).unwrap_or_else(|_| String::from("\"0.0.0\""));
    let has = |id: &str| config.enabled_extensions.iter().any(|ext| ext == id);
    let clean_bloat = has("clean-bloat");
    let power_shortcuts = has("power-shortcuts");
    let dev_tools = has("dev-tools");
    let mini_eq = has("mini-eq-visualizer") || config.player_bar_style == "spectrum-eq";
    let copy_track = has("copy-track-shortcut");
    let hide_podcasts = has("hide-podcasts-audiobooks");
    let immersive_fs = has("immersive-fullscreen");
    let dynamic_accent = has("dynamic-cover-accent");
    let ambient_np = has("ambient-now-playing");
    let volume_pill = has("volume-percent-scroll");
    let sleep_timer = has("sleep-timer");
    let lyrics_copy = has("lyrics-focus");
    let zero_video = has("zero-video-mode");
    let telemetry_block = has("telemetry-blocker");
    let cinema_viz = has("cinema-visualizer");
    let cmdk = has("command-palette");
    let cover_zoom = has("cover-art-zoom");
    let ram_saver = has("ram-saver-engine");
    let ambient_bleed = has("ambient-window-bleed");
    let focus_cover = has("focus-cover-mode");
    let eq_bridge = config.audio_eq_bridge;
    let reduced_motion = config.reduced_motion || config.motion_profile == "instant";
    let auto_skip_json =
        serde_json::to_string(&config.auto_skip_keywords).unwrap_or_else(|_| String::from("[]"));

    let theme_json =
        serde_json::to_string(&config.theme_id).unwrap_or_else(|_| String::from("\"\""));
    let motion_json =
        serde_json::to_string(&config.motion_profile).unwrap_or_else(|_| String::from("\"\""));
    let play_bar_json =
        serde_json::to_string(&config.player_bar_style).unwrap_or_else(|_| String::from("\"\""));
    let button_style_json =
        serde_json::to_string(&config.button_style).unwrap_or_else(|_| String::from("\"\""));
    let pfp_json =
        serde_json::to_string(&config.pfp_frame_style).unwrap_or_else(|_| String::from("\"\""));
    let font_json =
        serde_json::to_string(&config.font_family).unwrap_or_else(|_| String::from("\"\""));
    let density_json =
        serde_json::to_string(&config.tracklist_density).unwrap_or_else(|_| String::from("\"\""));
    let exts_json =
        serde_json::to_string(&config.enabled_extensions).unwrap_or_else(|_| String::from("[]"));
    let user_ext_ids: Vec<&str> = user_plugins.iter().map(|p| p.id.as_str()).collect();
    let user_exts_json =
        serde_json::to_string(&user_ext_ids).unwrap_or_else(|_| String::from("[]"));

    let mut runtime_css = generate_theme_css_with_custom(
        &config.theme_id,
        config.custom_theme.as_ref(),
        &config.custom_css,
    );
    runtime_css.push('\n');
    runtime_css.push_str(&generate_customization_css(config));
    runtime_css.push('\n');
    runtime_css.push_str(&generate_user_extensions_css(user_plugins));
    runtime_css.push('\n');
    runtime_css.push_str(&generate_perf_css(
        &config.enabled_extensions,
        &config.motion_profile,
        config.reduced_motion,
    ));
    let runtime_css_json = serde_json::to_string(&runtime_css)
        .unwrap_or_else(|_| String::from("\"\""))
        .replace("</", "<\\/");

    format!(
        r##"// Sourcetify v{version} Extensions Runtime & Community SDK
(function () {{
  "use strict";
  const RUNTIME_CSS = {runtime_css_json};
  const EQ_SSE_URL = "http://127.0.0.1:42913/eq";
  const meta = {{
    version: {version_json},
    themeId: {theme_json},
    motionProfile: {motion_json},
    playerBarStyle: {play_bar_json},
    buttonStyle: {button_style_json},
    pfpFrameStyle: {pfp_json},
    fontFamily: {font_json},
    tracklistDensity: {density_json},
    enabledExtensions: {exts_json},
    enabledUserExtensions: {user_exts_json},
    audioEqBridge: {eq_bridge},
    devTools: {dev_tools}
  }};
  window.__sourcetify = meta;

  const domCallbacks = new Set();

  const ensureRuntimeStyle = () => {{
    if (!document.head) return;
    let style = document.getElementById("sourcetify-runtime-override");
    if (!style) {{
      style = document.createElement("style");
      style.id = "sourcetify-runtime-override";
      style.textContent = RUNTIME_CSS;
      document.head.appendChild(style);
    }} else if (document.head.lastElementChild !== style) {{
      document.head.appendChild(style);
    }}
  }};

  const tagSpotifyDom = () => {{
    const npb = document.querySelector('[data-testid="now-playing-bar"]');
    if (npb) npb.classList.add("sourcetify-npb");

    document.querySelectorAll('[data-testid="playback-progressbar"] [data-testid="progress-bar"]').forEach((track) => {{
      track.classList.add("sourcetify-progress-track");
      const fill = track.querySelector('.ISEJ4fISQcRgNTF5dVAA, [data-testid="progress-bar-indicator"], .x-progressBar-fillColor');
      if (fill) fill.classList.add("sourcetify-progress-fill");
    }});
    document.querySelectorAll('[data-testid="playback-progressbar"] [data-testid="progress-bar-handle"]').forEach((h) => {{
      h.classList.add("sourcetify-progress-handle");
    }});

    document.querySelectorAll('[data-testid="now-playing-bar"] [data-testid="cover-art-container"], [data-testid="now-playing-widget-v2"] img').forEach((cov) => {{
      cov.classList.add("sourcetify-npb-cover");
    }});

    document.querySelectorAll('[data-testid="control-button-playpause"], [data-testid="play-button"]').forEach((btn) => {{
      btn.classList.add("sourcetify-play-btn");
    }});

    // Tag avatar wrappers (NOT <img>) so conic-gradient rings render reliably in Chromium.
    document.querySelectorAll('[data-testid="user-widget-avatar"], [data-testid="user-image"]').forEach((el) => {{
      if (el.tagName === "IMG") {{
        if (el.parentElement) el.parentElement.classList.add("sourcetify-pfp-wrap");
      }} else {{
        el.classList.add("sourcetify-pfp-wrap");
      }}
    }});
    document.querySelectorAll('[data-testid="user-widget-link"] img').forEach((img) => {{
      if (img.parentElement && !img.parentElement.classList.contains("sourcetify-pfp-wrap")) {{
        img.parentElement.classList.add("sourcetify-pfp-wrap");
      }}
    }});

    document.querySelectorAll('aside[aria-label*="Now playing"], aside[aria-label*="reproduzir"], aside.Root__right-sidebar, .Root__right-sidebar, [data-testid="NPV_Panel_OpenDiv"]').forEach((panel) => {{
      panel.classList.add("sourcetify-npv-panel");
    }});
  }};

  const getCurrentTrack = () => {{
    const scope =
      document.querySelector('[data-testid="now-playing-widget-v2"]') ||
      document.querySelector('[data-testid="now-playing-widget"]') ||
      document;
    const title = scope.querySelector('[data-testid="context-item-info-title"]')?.textContent?.trim();
    if (!title) return null;
    const artist = scope.querySelector('[data-testid="context-item-info-subtitles"]')?.textContent?.trim() || "";
    return {{ title, artist }};
  }};

  const getCurrentCoverImg = () =>
    document.querySelector(
      '[data-testid="now-playing-widget-v2"] img, [data-testid="now-playing-widget"] [data-testid="cover-art-image"], [data-testid="now-playing-bar"] [data-testid="cover-art-image"]'
    );

  // Real Play/Pause detection synced to body.sourcetify-is-paused
  let lastPosText = "";
  let lastPosChangeTs = 0;
  let isCurrentlyPlaying = false;

  const detectPlayingState = () => {{
    const btn = document.querySelector('button[data-testid="control-button-playpause"]');
    const posEl = document.querySelector('[data-testid="playback-position"]');
    const posText = posEl ? posEl.textContent.trim() : "";
    const now = performance.now();
    if (posText && posText !== lastPosText) {{
      lastPosText = posText;
      lastPosChangeTs = now;
    }}
    let playing = false;
    if (btn) {{
      const label = (btn.getAttribute("aria-label") || "").toLowerCase();
      if (label.includes("paus")) {{
        playing = true;
      }} else if (label.includes("play") || label.includes("reproduz")) {{
        playing = false;
      }} else {{
        playing = now - lastPosChangeTs < 1800;
      }}
    }} else {{
      playing = now - lastPosChangeTs < 1800;
    }}
    isCurrentlyPlaying = playing;
    if (document.body) {{
      document.body.classList.toggle("sourcetify-is-paused", !playing);
    }}
    return playing;
  }};

  // Reactive 5-bar Spectrum EQ + 24-band Cinema/Lyrics Canvas Visualizer (WASAPI SSE + fallback)
  let eqLiveBands = null;
  let eqLiveBars24 = null;
  let eqLastDataTs = 0;
  let eqCurrent = [0.16, 0.16, 0.16, 0.16, 0.16];
  let eqCurrent24 = new Array(24).fill(0.06);
  let eqSource = null;
  let eqBackoffMs = 5000;
  let eqReconnectTimer = null;
  let eqRafStarted = false;

  const connectEqBridge = () => {{
    if ((!{mini_eq} && !{cinema_viz}) || !{eq_bridge} || typeof EventSource === "undefined") return;
    if (eqSource) return;
    try {{
      const es = new EventSource(EQ_SSE_URL);
      eqSource = es;
      es.onopen = () => {{
        eqBackoffMs = 5000;
      }};
      es.onmessage = (ev) => {{
        try {{
          const data = JSON.parse(ev.data);
          if (Array.isArray(data.bands) && data.bands.length === 5) {{
            eqLiveBands = data.bands.map((v) => Math.max(0.12, Math.min(1, Number(v) || 0.12)));
            eqLastDataTs = performance.now();
          }}
          if (Array.isArray(data.bars24) && data.bars24.length === 24) {{
            eqLiveBars24 = data.bars24.map((v) => Math.max(0.04, Math.min(1, Number(v) || 0.04)));
          }}
        }} catch (_) {{}}
      }};
      es.onerror = () => {{
        try {{ es.close(); }} catch (_) {{}}
        eqSource = null;
        if (eqReconnectTimer !== null) return;
        eqReconnectTimer = window.setTimeout(() => {{
          eqReconnectTimer = null;
          eqBackoffMs = Math.min(30000, eqBackoffMs * 2);
          connectEqBridge();
        }}, eqBackoffMs);
      }};
    }} catch (_) {{
      eqSource = null;
    }}
  }};

  const parseMmSs = (text) => {{
    const raw = String(text || "").trim();
    if (!raw || !raw.includes(":")) return -1;
    const parts = raw.split(":").map((n) => parseInt(n, 10));
    if (parts.some((n) => Number.isNaN(n) || n < 0)) return -1;
    if (parts.length === 2) return parts[0] * 60 + parts[1];
    if (parts.length === 3) return parts[0] * 3600 + parts[1] * 60 + parts[2];
    return -1;
  }};

  let seekSpecTrackKey = "";
  const SEEK_BUCKETS = 256;
  const seekHistory = new Float32Array(SEEK_BUCKETS);
  let seekLastBucket = -1;
  let seekLastPosSec = 0;
  let seekLastPosAt = 0;

  const getSeekProgress = (pb, track, playing) => {{
    if (track) {{
      const tf = getComputedStyle(track).getPropertyValue("--progress-bar-transform").trim();
      if (tf.endsWith("%")) {{
        const pct = parseFloat(tf);
        if (!Number.isNaN(pct)) {{
          return Math.max(0, Math.min(1, pct / 100));
        }}
      }}
      const fill = track.querySelector('.sourcetify-progress-fill, .ISEJ4fISQcRgNTF5dVAA, [data-testid="progress-bar-indicator"], .x-progressBar-fillColor');
      if (fill) {{
        const trRect = track.getBoundingClientRect();
        const fillRect = fill.getBoundingClientRect();
        if (trRect.width > 0 && fillRect.width >= 0) {{
          return Math.max(0, Math.min(1, (fillRect.right - trRect.left) / trRect.width));
        }}
      }}
    }}
    const posEl = document.querySelector('[data-testid="playback-position"]');
    const durEl = document.querySelector('[data-testid="playback-duration"]');
    const posSec = parseMmSs(posEl ? posEl.textContent : "");
    const durSec = parseMmSs(durEl ? durEl.textContent : "");
    if (posSec >= 0 && durSec > 0) {{
      const now = performance.now();
      if (posSec !== seekLastPosSec) {{
        seekLastPosSec = posSec;
        seekLastPosAt = now;
      }}
      const interp = playing ? Math.min(1.1, Math.max(0, (now - seekLastPosAt) / 1000)) : 0;
      return Math.max(0, Math.min(1, (posSec + interp) / durSec));
    }}
    return 0;
  }};

  const startEqLoop = () => {{
    if (eqRafStarted || (!{mini_eq} && !{cinema_viz})) return;
    eqRafStarted = true;
    const tick = (t) => {{
      const playing = detectPlayingState();
      const now = performance.now();
      const hasLive24 = eqLiveBars24 !== null && now - eqLastDataTs < 700;
      const hasLive5 = eqLiveBands !== null && now - eqLastDataTs < 700;
      const maxLive24 = hasLive24 ? Math.max(...eqLiveBars24) : 0;
      const maxLive5 = hasLive5 ? Math.max(...eqLiveBands) : 0;
      const liveActive = (hasLive24 && maxLive24 > 0.03) || (hasLive5 && maxLive5 > 0.03);
      const visuallyActive = playing || liveActive;

      // Update unified 24-band spectrum envelope once per frame
      for (let i = 0; i < 24; i++) {{
        let target = 0.05;
        if (hasLive24 && maxLive24 > 0.03) {{
          target = eqLiveBars24[i];
        }} else if (hasLive5 && maxLive5 > 0.03) {{
          const pos = (i / 23) * 4;
          const idx = Math.floor(pos);
          const frac = pos - idx;
          const a = eqLiveBands[idx];
          const b = eqLiveBands[Math.min(4, idx + 1)];
          target = Math.max(0.05, a + (b - a) * frac);
        }} else if (playing && !{reduced_motion}) {{
          const p = t * 0.004 + i * 0.42;
          target = Math.max(0.1, Math.min(0.92, 0.38 + 0.28 * Math.sin(p) + 0.18 * Math.cos(p * 1.9)));
        }} else if (playing) {{
          target = 0.44;
        }}
        const lerp = target > eqCurrent24[i] ? 0.48 : 0.16;
        eqCurrent24[i] += (target - eqCurrent24[i]) * lerp;
      }}

      // Progressive spectrum waveform directly above the playback seekbar
      if ({mini_eq}) {{
        const pb = document.querySelector('[data-testid="playback-progressbar"]');
        const canvas = pb ? pb.querySelector(".sourcetify-seekbar-spectrum") : null;
        if (pb && canvas) {{
          const track = pb.querySelector('[data-testid="progress-bar"]') || pb;
          const pbRect = pb.getBoundingClientRect();
          const trRect = track.getBoundingClientRect();
          const w = Math.max(40, Math.round(trRect.width));
          const h = 16;
          const dpr = Math.min(2, window.devicePixelRatio || 1);

          canvas.style.left = `${{Math.max(0, Math.round(trRect.left - pbRect.left))}}px`;
          canvas.style.width = `${{w}}px`;
          canvas.setAttribute("data-mode", visuallyActive ? "playing" : "paused");

          if (canvas.dataset.sfW !== String(w) || canvas.dataset.sfDpr !== String(dpr)) {{
            canvas.width = Math.round(w * dpr);
            canvas.height = Math.round(h * dpr);
            canvas.dataset.sfW = String(w);
            canvas.dataset.sfDpr = String(dpr);
          }}

          const curTrack = getCurrentTrack();
          const trackKey = `${{curTrack?.title || ""}}||${{curTrack?.artist || ""}}`;
          const trackSeed = (curTrack?.title || "s").length * 0.73 + (curTrack?.artist || "a").length * 0.41;
          if (trackKey !== seekSpecTrackKey) {{
            seekSpecTrackKey = trackKey;
            seekHistory.fill(0);
            seekLastBucket = -1;
          }}

          const progress = getSeekProgress(pb, track, visuallyActive);
          let sum = 0;
          let peak = 0;
          for (let i = 0; i < 24; i++) {{
            const v = eqCurrent24[i];
            sum += v;
            if (v > peak) peak = v;
          }}
          const energy = Math.max(0.14, Math.min(1, (sum / 24) * 0.65 + peak * 0.35));
          const curBucket = Math.min(SEEK_BUCKETS - 1, Math.floor(progress * SEEK_BUCKETS));

          if (curBucket > seekLastBucket + 1) {{
            for (let b = seekLastBucket + 1; b < curBucket; b++) {{
              const seedWave =
                0.42 +
                0.22 * Math.sin(b * 0.37 + trackSeed) +
                0.14 * Math.cos(b * 0.89 + trackSeed * 1.4);
              seekHistory[b] = Math.max(0.18, Math.min(0.88, seedWave));
            }}
          }}
          if (curBucket >= 0) {{
            seekHistory[curBucket] = Math.max(seekHistory[curBucket] * 0.9, energy);
            seekLastBucket = curBucket;
          }}

          const ctx = canvas.getContext("2d");
          if (ctx) {{
            ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
            ctx.clearRect(0, 0, w, h);

            if (progress > 0.002) {{
              const accent = getComputedStyle(document.documentElement).getPropertyValue("--sourcetify-accent").trim() || "#7fe3c4";
              const grad = ctx.createLinearGradient(0, 0, 0, h);
              grad.addColorStop(0, accent);
              grad.addColorStop(1, "rgba(255, 255, 255, 0.25)");
              ctx.fillStyle = grad;

              const barW = 2;
              const gap = 2;
              const step = barW + gap;
              const barCount = Math.max(16, Math.floor(w / step));

              for (let i = 0; i < barCount; i++) {{
                const barNorm = (i + 0.5) / barCount;
                if (barNorm > progress) break;

                const reveal = Math.max(0, Math.min(1, progress * barCount - i));
                const dist = Math.max(0, progress - barNorm);
                const edgeWeight = Math.max(0, 1 - dist / 0.14);

                const fftIdx = edgeWeight > 0
                  ? Math.min(23, Math.floor((dist / 0.14) * 23))
                  : (i * 5) % 24;
                const fftVal = eqCurrent24[fftIdx];
                const histVal = seekHistory[Math.min(SEEK_BUCKETS - 1, Math.floor(barNorm * SEEK_BUCKETS))] || 0.25;

                let amp = 0.12;
                if (visuallyActive) {{
                  amp = histVal * (1 - edgeWeight * 0.65) + fftVal * (0.28 + edgeWeight * 0.72);
                }} else {{
                  amp = Math.max(0.12, histVal * 0.45);
                }}

                const barH = Math.max(2, Math.min(h - 1, amp * (h - 1) * reveal));
                const x = i * step;
                const y = h - barH;
                ctx.globalAlpha = (0.72 + edgeWeight * 0.28) * reveal;
                ctx.beginPath();
                if (ctx.roundRect) ctx.roundRect(x, y, barW, barH, 1.5);
                else ctx.rect(x, y, barW, barH);
                ctx.fill();
              }}
              ctx.globalAlpha = 1;
            }}
          }}
        }}
      }}

      // 24-band Cinema & Lyrics canvas visualizer
      if ({cinema_viz}) {{
        const showViz =
          document.documentElement.classList.contains("sourcetify-cinema-mode") ||
          document.querySelectorAll('[data-testid="fullscreen-lyric"]').length > 0;
        let canvas = document.querySelector(".sourcetify-cinema-viz");
        if (showViz && document.body) {{
          if (!canvas) {{
            canvas = document.createElement("canvas");
            canvas.className = "sourcetify-cinema-viz";
            canvas.width = 760;
            canvas.height = 76;
            document.body.appendChild(canvas);
          }}
          const ctx = canvas.getContext("2d");
          if (ctx) {{
            ctx.clearRect(0, 0, canvas.width, canvas.height);
            const accent = getComputedStyle(document.documentElement).getPropertyValue("--sourcetify-accent").trim() || "#7fe3c4";
            ctx.fillStyle = accent;
            const gap = 8;
            const bw = (canvas.width - gap * 23) / 24;
            for (let i = 0; i < 24; i++) {{
              const h = Math.max(3, eqCurrent24[i] * (canvas.height - 6));
              const x = i * (bw + gap);
              const y = canvas.height - h;
              ctx.beginPath();
              if (ctx.roundRect) ctx.roundRect(x, y, bw, h, 4);
              else ctx.rect(x, y, bw, h);
              ctx.fill();
            }}
          }}
        }} else if (canvas) {{
          canvas.remove();
        }}
      }}
      if (document.hidden) {{
        eqRafStarted = false;
        const onVis = () => {{
          if (!document.hidden) {{
            document.removeEventListener("visibilitychange", onVis);
            startEqLoop();
          }}
        }};
        document.addEventListener("visibilitychange", onVis);
        return;
      }}
      window.requestAnimationFrame(tick);
    }};
    window.requestAnimationFrame(tick);
  }};

  // Dynamic Album-Art Accent + Ambient Now-Playing Backdrop
  let lastCoverSrc = "";
  const rgbToHex = (r, g, b) =>
    "#" + [r, g, b].map((x) => Math.max(0, Math.min(255, Math.round(x))).toString(16).padStart(2, "0")).join("");

  const applyDynamicAccentStyle = (accent, hover, onAccent) => {{
    if (!document.head) return;
    let el = document.getElementById("sourcetify-dynamic-accent");
    if (!el) {{
      el = document.createElement("style");
      el.id = "sourcetify-dynamic-accent";
      document.head.appendChild(el);
    }} else if (document.head.lastElementChild !== el) {{
      document.head.appendChild(el);
    }}
    el.textContent = `:root, .encore-dark-theme, .encore-light-theme {{
  --sourcetify-accent: ${{accent}} !important;
  --sourcetify-accent-hover: ${{hover}} !important;
  --sourcetify-on-accent: ${{onAccent}} !important;
  --text-bright-accent: ${{accent}} !important;
  --essential-bright-accent: ${{accent}} !important;
  --spice-button: ${{accent}} !important;
}}
.encore-dark-theme .encore-bright-accent-set,
.encore-light-theme .encore-bright-accent-set,
[data-encore-id="buttonPrimary"] {{
  --background-base: ${{accent}} !important;
  --background-highlight: ${{hover}} !important;
  --background-press: ${{accent}} !important;
  --text-base: ${{onAccent}} !important;
  --essential-base: ${{onAccent}} !important;
}}
button[data-testid="control-button-playpause"] {{
  background-color: ${{accent}} !important;
  color: ${{onAccent}} !important;
}}`;
  }};

  const extractAccentFromImage = (probeImg) => {{
    try {{
      const c = document.createElement("canvas");
      c.width = 16;
      c.height = 16;
      const ctx = c.getContext("2d");
      if (!ctx) return;
      ctx.drawImage(probeImg, 0, 0, 16, 16);
      const data = ctx.getImageData(0, 0, 16, 16).data;
      let bestR = 127, bestG = 227, bestB = 196, bestScore = -1;
      for (let i = 0; i < data.length; i += 4) {{
        const r = data[i], g = data[i + 1], b = data[i + 2], a = data[i + 3];
        if (a < 200) continue;
        const max = Math.max(r, g, b), min = Math.min(r, g, b);
        const lum = (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255;
        if (lum < 0.14 || lum > 0.9) continue;
        const sat = max === 0 ? 0 : (max - min) / max;
        const score = sat * 1.8 + (1 - Math.abs(lum - 0.52));
        if (score > bestScore) {{
          bestScore = score;
          bestR = r; bestG = g; bestB = b;
        }}
      }}
      if (bestScore > 0) {{
        const lum = (0.2126 * bestR + 0.7152 * bestG + 0.0722 * bestB) / 255;
        const boost = lum < 0.42 ? 0.54 / Math.max(lum, 0.12) : 1;
        const r = Math.min(245, bestR * boost);
        const g = Math.min(245, bestG * boost);
        const b = Math.min(245, bestB * boost);
        const accent = rgbToHex(r, g, b);
        const hover = rgbToHex(r + (255 - r) * 0.18, g + (255 - g) * 0.18, b + (255 - b) * 0.18);
        const onAccent = (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255 > 110 / 255 ? "#050505" : "#ffffff";
        document.documentElement.style.setProperty(
          "--sourcetify-ambient-rgb",
          `${{Math.round(r)}}, ${{Math.round(g)}}, ${{Math.round(b)}}`
        );
        if ({dynamic_accent}) {{
          applyDynamicAccentStyle(accent, hover, onAccent);
        }}
      }}
    }} catch (_) {{
      // Keep current accent safely if remote host denies CORS.
    }}
  }};

  const applyCoverEffects = () => {{
    if (!{dynamic_accent} && !{ambient_np} && !{ambient_bleed}) return;
    const img = getCurrentCoverImg();
    const src = img?.currentSrc || img?.src || "";
    if (!src || src === lastCoverSrc) return;
    lastCoverSrc = src;

    if ({ambient_np} && /^https?:\/\//.test(src)) {{
      const safe = src.replace(/"/g, "");
      document.documentElement.style.setProperty("--sourcetify-cover-url", `url("${{safe}}")`);
    }}

    if (({dynamic_accent} || {ambient_bleed}) && /^https?:\/\//.test(src)) {{
      // Load a clean CORS-enabled probe image so canvas getImageData never taints.
      const probe = new Image();
      probe.crossOrigin = "anonymous";
      probe.onload = () => extractAccentFromImage(probe);
      probe.src = src;
    }}
  }};

  // Volume % Pill (passive observer — never fights Spotify's native onWheel handler)
  let volBoundBar = null;
  let volObserver = null;
  const readVolumePercent = (volBar) => {{
    const range = volBar.querySelector('input[type="range"]');
    if (range && range.value !== "") {{
      const n = parseFloat(range.value);
      if (!Number.isNaN(n)) {{
        return Math.round(Math.max(0, Math.min(100, n <= 1 ? n * 100 : n)));
      }}
    }}
    const pb = volBar.querySelector('[data-testid="progress-bar"]') || volBar;
    const rawVar = getComputedStyle(pb).getPropertyValue("--progress-bar-transform").trim();
    if (rawVar.endsWith("%")) {{
      const n = parseFloat(rawVar);
      if (!Number.isNaN(n)) return Math.round(Math.max(0, Math.min(100, n)));
    }}
    const fill = volBar.querySelector('.ISEJ4fISQcRgNTF5dVAA, [data-testid="progress-bar-indicator"]');
    if (fill && fill.clientWidth > 0) {{
      const tr = getComputedStyle(fill).transform;
      if (tr && tr !== "none") {{
        let tx = NaN;
        if (typeof DOMMatrixReadOnly !== "undefined") {{
          try {{
            tx = new DOMMatrixReadOnly(tr).m41;
          }} catch (_) {{}}
        }}
        if (Number.isNaN(tx)) {{
          const m = tr.match(/matrix\([^,]+,[^,]+,[^,]+,[^,]+,\s*([-0-9.]+)/);
          if (m) tx = parseFloat(m[1]);
        }}
        if (!Number.isNaN(tx)) {{
          return Math.round(Math.max(0, Math.min(100, 100 + (tx / fill.clientWidth) * 100)));
        }}
      }}
    }}
    return null;
  }};

  const syncVolumePill = () => {{
    if (!{volume_pill}) return;
    const volBar = document.querySelector('[data-testid="volume-bar"]');
    if (!volBar) return;
    let pill = volBar.querySelector(".sourcetify-vol-pill");
    if (!pill) {{
      pill = document.createElement("span");
      pill.className = "sourcetify-vol-pill";
      pill.textContent = "—";
      volBar.appendChild(pill);
    }}
    const refresh = () => {{
      const pct = readVolumePercent(volBar);
      if (pct !== null) pill.textContent = `${{pct}}%`;
    }};
    refresh();
    if (volBoundBar !== volBar) {{
      if (volObserver) volObserver.disconnect();
      volBoundBar = volBar;
      volObserver = new MutationObserver(refresh);
      volObserver.observe(volBar, {{ attributes: true, subtree: true, attributeFilter: ["style", "value", "aria-valuenow"] }});
      for (const evName of ["input", "pointermove", "pointerup", "wheel"]) {{
        volBar.addEventListener(evName, () => window.requestAnimationFrame(refresh), {{ passive: true }});
      }}
    }}
  }};

  // Player Sleep Timer
  let sleepEndsAt = null;
  let sleepEndOfTrack = false;
  let sleepTrackTitle = "";
  let sleepTimerInterval = null;
  let sleepMenuEl = null;

  const closeSleepMenu = () => {{
    if (sleepMenuEl) {{
      sleepMenuEl.remove();
      sleepMenuEl = null;
    }}
  }};

  const pauseSpotifyNow = () => {{
    if (detectPlayingState()) {{
      const btn = document.querySelector('button[data-testid="control-button-playpause"]');
      if (btn) btn.click();
    }}
  }};

  const CLOCK_SVG = '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="9"></circle><polyline points="12 7 12 12 15.5 14"></polyline></svg>';

  const updateSleepUi = () => {{
    const btn = document.querySelector(".sourcetify-sleep-btn");
    if (!btn) return;
    if (sleepEndOfTrack) {{
      btn.setAttribute("data-active", "true");
      btn.innerHTML = `${{CLOCK_SVG}}<span>Track</span>`;
    }} else if (sleepEndsAt !== null) {{
      const rem = Math.max(0, Math.ceil((sleepEndsAt - Date.now()) / 1000));
      const m = Math.floor(rem / 60);
      const s = rem % 60;
      btn.setAttribute("data-active", "true");
      btn.innerHTML = `${{CLOCK_SVG}}<span>${{m}}:${{String(s).padStart(2, "0")}}</span>`;
    }} else {{
      btn.setAttribute("data-active", "false");
      btn.innerHTML = CLOCK_SVG;
    }}
  }};

  const ensureSleepLoop = () => {{
    if (sleepTimerInterval !== null || !{sleep_timer}) return;
    sleepTimerInterval = window.setInterval(() => {{
      if (sleepEndOfTrack) {{
        const title = getCurrentTrack()?.title || "";
        if (sleepTrackTitle && title && title !== sleepTrackTitle) {{
          sleepEndOfTrack = false;
          sleepTrackTitle = "";
          pauseSpotifyNow();
          showToast("Sleep timer paused playback (end of track)");
        }}
      }} else if (sleepEndsAt !== null && Date.now() >= sleepEndsAt) {{
        sleepEndsAt = null;
        pauseSpotifyNow();
        showToast("Sleep timer paused playback");
      }}
      updateSleepUi();
    }}, 1000);
  }};

  const mountSleepTimer = () => {{
    if (!{sleep_timer}) return;
    const host =
      document.querySelector('[data-testid="volume-bar"]')?.parentElement ||
      document.querySelector('[data-testid="now-playing-bar"]');
    if (!host || host.querySelector(".sourcetify-sleep-wrap")) return;
    const wrap = document.createElement("div");
    wrap.className = "sourcetify-sleep-wrap";
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "sourcetify-sleep-btn";
    btn.title = "Sourcetify Sleep Timer";
    btn.textContent = "⏱";
    btn.addEventListener("click", (ev) => {{
      ev.stopPropagation();
      if (sleepMenuEl) {{
        closeSleepMenu();
        return;
      }}
      const menu = document.createElement("div");
      menu.className = "sourcetify-sleep-menu";
      const opts = [
        ["15 min", () => {{ sleepEndsAt = Date.now() + 15 * 60000; sleepEndOfTrack = false; showToast("Sleep timer: 15 min"); }}],
        ["30 min", () => {{ sleepEndsAt = Date.now() + 30 * 60000; sleepEndOfTrack = false; showToast("Sleep timer: 30 min"); }}],
        ["45 min", () => {{ sleepEndsAt = Date.now() + 45 * 60000; sleepEndOfTrack = false; showToast("Sleep timer: 45 min"); }}],
        ["60 min", () => {{ sleepEndsAt = Date.now() + 60 * 60000; sleepEndOfTrack = false; showToast("Sleep timer: 60 min"); }}],
        ["End of track", () => {{ sleepEndsAt = null; sleepEndOfTrack = true; sleepTrackTitle = getCurrentTrack()?.title || ""; showToast("Sleep timer: End of track"); }}],
        ["Turn off", () => {{ sleepEndsAt = null; sleepEndOfTrack = false; sleepTrackTitle = ""; showToast("Sleep timer off"); }}],
      ];
      for (const [label, fn] of opts) {{
        const item = document.createElement("button");
        item.type = "button";
        item.textContent = label;
        item.addEventListener("click", () => {{
          fn();
          updateSleepUi();
          closeSleepMenu();
        }});
        menu.appendChild(item);
      }}
      const r = btn.getBoundingClientRect();
      menu.style.right = `${{Math.max(12, window.innerWidth - r.right)}}px`;
      menu.style.bottom = `${{Math.max(76, window.innerHeight - r.top + 8)}}px`;
      document.body.appendChild(menu);
      sleepMenuEl = menu;
      const onDocClick = () => {{
        closeSleepMenu();
        document.removeEventListener("click", onDocClick);
      }};
      window.setTimeout(() => document.addEventListener("click", onDocClick), 0);
    }});
    wrap.appendChild(btn);
    host.appendChild(wrap);
    ensureSleepLoop();
    updateSleepUi();
  }};

  // Copy Lyrics button (when lyrics view is visible)
  const syncLyricsCopyBtn = () => {{
    if (!{lyrics_copy}) return;
    const lyrics = document.querySelectorAll('[data-testid="fullscreen-lyric"]');
    const existing = document.querySelector(".sourcetify-copy-lyrics-btn");
    if (lyrics.length === 0) {{
      if (existing) existing.remove();
      return;
    }}
    if (existing) return;
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "sourcetify-copy-lyrics-btn";
    btn.textContent = "Copy Lyrics";
    btn.addEventListener("click", () => {{
      const text = Array.from(document.querySelectorAll('[data-testid="fullscreen-lyric"]'))
        .map((n) => (n.textContent || "").trim())
        .filter(Boolean)
        .join("\n");
      if (text && navigator.clipboard?.writeText) {{
        navigator.clipboard.writeText(text).then(() => showToast("Lyrics copied")).catch(() => {{}});
      }}
    }});
    document.body.appendChild(btn);
  }};

  const injectCss = (id, css) => {{
    if (!document.head || !id) return null;
    const domId = `sourcetify-plugin-css-${{String(id).replace(/[^a-zA-Z0-9_-]/g, "")}}`;
    let el = document.getElementById(domId);
    if (!el) {{
      el = document.createElement("style");
      el.id = domId;
      document.head.appendChild(el);
    }}
    el.textContent = String(css || "");
    return el;
  }};

  const addPlayerWidget = (id, el) => {{
    const bar = document.querySelector('[data-testid="now-playing-bar"]');
    if (!bar || !id || !(el instanceof HTMLElement)) return false;
    const safeId = String(id).replace(/[^a-zA-Z0-9_-]/g, "");
    if (bar.querySelector(`[data-sourcetify-widget-id="${{safeId}}"]`)) return false;
    el.setAttribute("data-sourcetify-widget-id", safeId);
    const target =
      bar.querySelector('[data-testid="now-playing-widget-v2"]') ||
      bar.querySelector('[data-testid="now-playing-widget"]') ||
      bar;
    target.appendChild(el);
    return true;
  }};

  const showToast = (text) => {{
    if (!document.body || !text) return;
    let host = document.getElementById("sourcetify-toast-host");
    if (!host) {{
      host = document.createElement("div");
      host.id = "sourcetify-toast-host";
      host.style.cssText =
        "position:fixed;bottom:104px;right:20px;z-index:99999;display:flex;flex-direction:column;gap:8px;pointer-events:none;";
      document.body.appendChild(host);
    }}
    const toast = document.createElement("div");
    toast.textContent = String(text);
    toast.style.cssText =
      "padding:8px 14px;border-radius:10px;background:var(--spice-card,#0a0a0a);color:var(--spice-text,#f4f4f4);border:1px solid var(--sourcetify-accent,#7fe3c4);font-size:12px;font-weight:600;box-shadow:0 8px 24px rgba(0,0,0,0.45);opacity:0;transform:translateY(6px);transition:opacity 150ms ease,transform 150ms ease;";
    host.appendChild(toast);
    requestAnimationFrame(() => {{
      toast.style.opacity = "1";
      toast.style.transform = "translateY(0)";
    }});
    window.setTimeout(() => {{
      toast.style.opacity = "0";
      toast.style.transform = "translateY(6px)";
      window.setTimeout(() => toast.remove(), 180);
    }}, 2600);
  }};

  const onDomChange = (fn) => {{
    if (typeof fn !== "function") return () => {{}};
    domCallbacks.add(fn);
    if (document.readyState !== "loading") {{
      try {{
        fn();
      }} catch (err) {{
        console.error("[Sourcetify SDK]", err);
      }}
    }}
    return () => domCallbacks.delete(fn);
  }};

  const sdk = Object.freeze({{
    version: {version_json},
    themeId: meta.themeId,
    config: meta,
    onDomChange,
    getCurrentTrack,
    isPlaying: () => isCurrentlyPlaying,
    addPlayerWidget,
    injectCss,
    showToast
  }});
  window.__sourcetifyApi = sdk;
  window.Sourcetify = sdk;

  // Telemetry & Analytics Blocker + Ultra-Light RAM Network Guard (never touches playback/auth)
  if (({telemetry_block} || {ram_saver}) && !window.__sourcetifyTelemetryBlocked) {{
    window.__sourcetifyTelemetryBlocked = true;
    const BLOCK_HOSTS = [];
    if ({telemetry_block}) {{
      BLOCK_HOSTS.push(
        "event-sender",
        "gabo-receiver-service",
        "log2.spotify.com",
        "pixel.spotify.com",
        "pixel-static.spotify.com",
        "adeventtracker.spotify.com"
      );
    }}
    if ({ram_saver}) {{
      BLOCK_HOSTS.push(
        "canvaz.scdn.co",
        "/canvaz-cache/",
        "video-fa.scdn.co",
        "sentry.io",
        "browser-intake-datadoghq"
      );
    }}
    const isBlockedNet = (u) => {{
      const s = String(u || "");
      if (!s || s.includes("audio4-fa") || s.includes("audio-ak") || s.includes("accounts.spotify.com")) {{
        return false;
      }}
      return BLOCK_HOSTS.some((h) => s.includes(h));
    }};
    const _fetch = window.fetch;
    if (typeof _fetch === "function") {{
      window.fetch = function (input, init) {{
        const url = typeof input === "string" ? input : input?.url || input?.href;
        if (isBlockedNet(url)) {{
          return Promise.resolve(new Response("", {{ status: 204 }}));
        }}
        return _fetch.apply(this, arguments);
      }};
    }}
    const _open = XMLHttpRequest.prototype.open;
    XMLHttpRequest.prototype.open = function (method, url) {{
      this._sfTelBlocked = isBlockedNet(url);
      if (this._sfTelBlocked) return;
      return _open.apply(this, arguments);
    }};
    const _send = XMLHttpRequest.prototype.send;
    XMLHttpRequest.prototype.send = function () {{
      if (this._sfTelBlocked) return;
      return _send.apply(this, arguments);
    }};
    if (navigator.sendBeacon) {{
      const _beacon = navigator.sendBeacon.bind(navigator);
      navigator.sendBeacon = (url, data) => (isBlockedNet(url) ? true : _beacon(url, data));
    }}
  }}

  if ({ram_saver} && !window.__sourcetifyFocusGuardBound) {{
    window.__sourcetifyFocusGuardBound = true;
    window.addEventListener("blur", () => document.documentElement.classList.add("sourcetify-window-unfocused"));
    window.addEventListener("focus", () => document.documentElement.classList.remove("sourcetify-window-unfocused"));
  }}

  // Track Change Reporter (Local Listening Stats + Floating Mini-Player) & Auto-Skip
  const AUTO_SKIP_KEYWORDS = {auto_skip_json};
  let lastReportedTrackKey = "";
  let lastAutoSkipTs = 0;

  const syncTrackState = () => {{
    const current = getCurrentTrack();
    if (!current || !current.title) return;
    const key = `${{current.title}}||${{current.artist}}`;
    if (key === lastReportedTrackKey) return;
    lastReportedTrackKey = key;

    if ({eq_bridge} && typeof fetch === "function") {{
      fetch("http://127.0.0.1:42913/track", {{
        method: "POST",
        headers: {{ "Content-Type": "application/json" }},
        body: JSON.stringify(current)
      }}).catch(() => {{}});
    }}

    if (Array.isArray(AUTO_SKIP_KEYWORDS) && AUTO_SKIP_KEYWORDS.length > 0 && Date.now() - lastAutoSkipTs > 3000) {{
      const hay = `${{current.title}} ${{current.artist}}`.toLowerCase();
      const hit = AUTO_SKIP_KEYWORDS.find((kw) => {{
        const c = String(kw || "").trim().toLowerCase();
        return c.length > 0 && hay.includes(c);
      }});
      if (hit) {{
        const nextBtn = document.querySelector('button[data-testid="control-button-skip-forward"]');
        if (nextBtn) {{
          lastAutoSkipTs = Date.now();
          showToast(`Auto-skipped (${{hit}}): ${{current.title}}`);
          window.setTimeout(() => nextBtn.click(), 200);
        }}
      }}
    }}
  }};

  // Zero-Video / Canvas Blocker + RAM Saver Lazy Media
  const pauseAndHideVideos = () => {{
    if (!{zero_video} && !{ram_saver}) return;
    document.querySelectorAll("video").forEach((v) => {{
      try {{
        v.muted = true;
        v.pause();
        if ({ram_saver}) {{
          v.removeAttribute("src");
          if (typeof v.load === "function") v.load();
        }}
        v.style.setProperty("display", "none", "important");
      }} catch (_) {{}}
    }});
    if ({ram_saver}) {{
      document.querySelectorAll('[data-testid="tracklist-row"] img, [data-testid="card-image"]').forEach((img) => {{
        if (!img.hasAttribute("loading")) img.setAttribute("loading", "lazy");
        if (!img.hasAttribute("decoding")) img.setAttribute("decoding", "async");
      }});
    }}
  }};

  // Focus Cover Stage (Alt+F)
  let focusOverlay = null;
  const syncFocusOverlay = () => {{
    if (!focusOverlay) return;
    const cur = getCurrentTrack();
    const img = getCurrentCoverImg();
    const rawSrc = img?.currentSrc || img?.src || "";
    const hdSrc = rawSrc.replace("ab67616d00004851", "ab67616d0000b273").replace("ab67616d00001e02", "ab67616d0000b273");
    const imgEl = focusOverlay.querySelector("img");
    const titleEl = focusOverlay.querySelector(".sourcetify-focus-title");
    const artistEl = focusOverlay.querySelector(".sourcetify-focus-artist");
    if (imgEl && hdSrc) imgEl.src = hdSrc;
    if (titleEl) titleEl.textContent = cur?.title || "Nothing playing";
    if (artistEl) artistEl.textContent = cur?.artist || "";
  }};
  const toggleFocusCover = () => {{
    if (!{focus_cover}) return;
    if (focusOverlay) {{
      focusOverlay.remove();
      focusOverlay = null;
      return;
    }}
    const overlay = document.createElement("div");
    overlay.className = "sourcetify-focus-overlay";
    const closeBtn = document.createElement("button");
    closeBtn.type = "button";
    closeBtn.className = "sourcetify-focus-close";
    closeBtn.textContent = "Close (Esc)";
    closeBtn.addEventListener("click", () => toggleFocusCover());
    const art = document.createElement("img");
    art.alt = "Album cover";
    const title = document.createElement("div");
    title.className = "sourcetify-focus-title";
    const artist = document.createElement("div");
    artist.className = "sourcetify-focus-artist";
    overlay.appendChild(closeBtn);
    overlay.appendChild(art);
    overlay.appendChild(title);
    overlay.appendChild(artist);
    overlay.addEventListener("click", (e) => {{
      if (e.target === overlay) toggleFocusCover();
    }});
    document.body.appendChild(overlay);
    focusOverlay = overlay;
    syncFocusOverlay();
  }};

  // HD Cover Art Lightbox
  let coverZoomBound = false;
  const openCoverLightbox = (src) => {{
    if (!src) return;
    const existing = document.querySelector(".sourcetify-cover-lightbox");
    if (existing) existing.remove();
    const hdSrc = src.replace("ab67616d00004851", "ab67616d0000b273").replace("ab67616d00001e02", "ab67616d0000b273");
    const overlay = document.createElement("div");
    overlay.className = "sourcetify-cover-lightbox";
    const img = document.createElement("img");
    img.src = hdSrc;
    img.onerror = () => {{ img.src = src; }};
    const actions = document.createElement("div");
    actions.className = "sourcetify-cover-lightbox-actions";
    const copyBtn = document.createElement("button");
    copyBtn.type = "button";
    copyBtn.textContent = "Copy Image URL";
    copyBtn.addEventListener("click", (e) => {{
      e.stopPropagation();
      navigator.clipboard?.writeText(img.src).then(() => showToast("Cover URL copied")).catch(() => {{}});
    }});
    const closeBtn = document.createElement("button");
    closeBtn.type = "button";
    closeBtn.textContent = "Close";
    closeBtn.addEventListener("click", () => overlay.remove());
    actions.appendChild(copyBtn);
    actions.appendChild(closeBtn);
    overlay.appendChild(img);
    overlay.appendChild(actions);
    overlay.addEventListener("click", (e) => {{
      if (e.target === overlay) overlay.remove();
    }});
    document.body.appendChild(overlay);
  }};

  const bindCoverZoom = () => {{
    if (!{cover_zoom} || coverZoomBound) return;
    coverZoomBound = true;
    document.addEventListener("click", (ev) => {{
      const hit = ev.target?.closest?.('[data-testid="now-playing-widget"] [data-testid="cover-art-image"], [data-testid="now-playing-widget-v2"] img, .sourcetify-npb-cover');
      if (!hit) return;
      const img = hit.tagName === "IMG" ? hit : hit.querySelector("img");
      const src = img?.currentSrc || img?.src;
      if (!src) return;
      ev.preventDefault();
      ev.stopPropagation();
      openCoverLightbox(src);
    }}, true);
  }};

  // Command Palette (Ctrl+K)
  let cmdkBackdrop = null;
  const closeCmdk = () => {{
    if (cmdkBackdrop) {{
      cmdkBackdrop.remove();
      cmdkBackdrop = null;
    }}
  }};

  const openCmdk = () => {{
    if (cmdkBackdrop) {{
      closeCmdk();
      return;
    }}
    const navTo = (href) => {{
      const link = document.querySelector(`a[href="${{href}}"]`);
      if (link) link.click();
    }};
    const commands = [
      {{ label: "Play / Pause", kbd: "Playback", run: () => document.querySelector('button[data-testid="control-button-playpause"]')?.click() }},
      {{ label: "Next Track", kbd: "Playback", run: () => document.querySelector('button[data-testid="control-button-skip-forward"]')?.click() }},
      {{ label: "Previous Track", kbd: "Playback", run: () => document.querySelector('button[data-testid="control-button-skip-back"]')?.click() }},
      {{ label: "Go to Home", kbd: "Nav", run: () => navTo("/") }},
      {{ label: "Go to Search", kbd: "Nav", run: () => navTo("/search") }},
      {{ label: "Go to Liked Songs", kbd: "Nav", run: () => navTo("/collection/tracks") }},
      {{ label: "Toggle Lyrics View", kbd: "View", run: () => document.querySelector('button[data-testid="lyrics-button"]')?.click() }},
      {{ label: "Toggle Cinema Mode", kbd: "F11", run: () => document.documentElement.classList.toggle("sourcetify-cinema-mode") }},
      {{ label: "Toggle Focus Cover Stage (Alt+F)", kbd: "Alt+F", run: () => toggleFocusCover() }},
      {{ label: "Copy Current Track", kbd: "Ctrl+Shift+C", run: () => {{
        const c = getCurrentTrack();
        if (c) navigator.clipboard?.writeText(c.artist ? `${{c.title}} - ${{c.artist}}` : c.title).then(() => showToast("Track copied")).catch(() => {{}});
      }} }},
      {{ label: "Open Track on YouTube", kbd: "Web", run: () => {{
        const c = getCurrentTrack();
        if (c) window.open(`https://www.youtube.com/results?search_query=${{encodeURIComponent(`${{c.title}} ${{c.artist}}`)}}`, "_blank", "noopener");
      }} }},
      {{ label: "Open Lyrics on Genius", kbd: "Web", run: () => {{
        const c = getCurrentTrack();
        if (c) window.open(`https://genius.com/search?q=${{encodeURIComponent(`${{c.title}} ${{c.artist}}`)}}`, "_blank", "noopener");
      }} }},
      {{ label: "Open HD Cover Art", kbd: "View", run: () => {{
        const img = getCurrentCoverImg();
        if (img) openCoverLightbox(img.currentSrc || img.src);
      }} }},
    ];

    const backdrop = document.createElement("div");
    backdrop.className = "sourcetify-cmdk-backdrop";
    const box = document.createElement("div");
    box.className = "sourcetify-cmdk-box";
    const input = document.createElement("input");
    input.className = "sourcetify-cmdk-input";
    input.placeholder = "Type a command or action…";
    const list = document.createElement("div");
    list.className = "sourcetify-cmdk-list";
    let activeIdx = 0;
    let filtered = commands;

    const renderList = () => {{
      list.innerHTML = "";
      filtered.forEach((cmd, idx) => {{
        const btn = document.createElement("button");
        btn.type = "button";
        btn.className = "sourcetify-cmdk-item";
        btn.setAttribute("data-active", idx === activeIdx ? "true" : "false");
        btn.innerHTML = `<span>${{cmd.label}}</span><span class="sourcetify-cmdk-kbd">${{cmd.kbd}}</span>`;
        btn.addEventListener("click", () => {{
          closeCmdk();
          cmd.run();
        }});
        list.appendChild(btn);
      }});
    }};

    input.addEventListener("input", () => {{
      const q = input.value.trim().toLowerCase();
      filtered = q ? commands.filter((c) => c.label.toLowerCase().includes(q) || c.kbd.toLowerCase().includes(q)) : commands;
      activeIdx = 0;
      renderList();
    }});
    input.addEventListener("keydown", (e) => {{
      if (e.key === "Escape") {{
        e.preventDefault();
        closeCmdk();
      }} else if (e.key === "ArrowDown") {{
        e.preventDefault();
        activeIdx = Math.min(filtered.length - 1, activeIdx + 1);
        renderList();
      }} else if (e.key === "ArrowUp") {{
        e.preventDefault();
        activeIdx = Math.max(0, activeIdx - 1);
        renderList();
      }} else if (e.key === "Enter" && filtered[activeIdx]) {{
        e.preventDefault();
        const chosen = filtered[activeIdx];
        closeCmdk();
        chosen.run();
      }}
    }});
    backdrop.addEventListener("click", (e) => {{
      if (e.target === backdrop) closeCmdk();
    }});

    box.appendChild(input);
    box.appendChild(list);
    backdrop.appendChild(box);
    document.body.appendChild(backdrop);
    cmdkBackdrop = backdrop;
    renderList();
    window.setTimeout(() => input.focus(), 0);
  }};

  const ensureDomHooks = () => {{
    ensureRuntimeStyle();
    tagSpotifyDom();
    detectPlayingState();
    syncTrackState();
    pauseAndHideVideos();
    bindCoverZoom();
    applyCoverEffects();
    syncFocusOverlay();
    syncVolumePill();
    mountSleepTimer();
    syncLyricsCopyBtn();

    if ({clean_bloat}) {{
      const selectors = [
        'button[title*="Upgrade to Premium"]',
        '[data-testid="upgrade-button"]',
        '[data-testid="home-page-billboard"]'
      ];
      for (const sel of selectors) {{
        document.querySelectorAll(sel).forEach((el) => {{
          el.style.setProperty("display", "none", "important");
        }});
      }}
    }}

    if ({hide_podcasts}) {{
      const podSelectors = [
        'section[aria-label*="Podcast"]',
        'section[aria-label*="Episodes"]',
        'section[aria-label*="Audiobook"]'
      ];
      for (const sel of podSelectors) {{
        document.querySelectorAll(sel).forEach((el) => {{
          el.style.setProperty("display", "none", "important");
        }});
      }}
    }}

    if ({mini_eq} || {cinema_viz}) {{
      if ({mini_eq}) {{
        const staleEq = document.querySelector(".sourcetify-mini-eq");
        if (staleEq) staleEq.remove();
        const pb = document.querySelector('[data-testid="playback-progressbar"]');
        if (pb && !pb.querySelector(".sourcetify-seekbar-spectrum")) {{
          const specCanvas = document.createElement("canvas");
          specCanvas.className = "sourcetify-seekbar-spectrum";
          specCanvas.setAttribute("aria-hidden", "true");
          specCanvas.setAttribute("data-mode", isCurrentlyPlaying ? "playing" : "paused");
          pb.appendChild(specCanvas);
        }}
      }}
      connectEqBridge();
      startEqLoop();
    }}

    domCallbacks.forEach((cb) => {{
      try {{
        cb();
      }} catch (err) {{
        console.error("[Sourcetify Plugin onDomChange]", err);
      }}
    }});
  }};

  let hookTimer = null;
  const scheduleHooks = () => {{
    if (hookTimer !== null) return;
    hookTimer = window.setTimeout(() => {{
      hookTimer = null;
      ensureDomHooks();
    }}, 80);
  }};

  const observer = new MutationObserver(scheduleHooks);
  const start = () => {{
    ensureDomHooks();
    if (document.documentElement) {{
      observer.observe(document.documentElement, {{ childList: true, subtree: true }});
    }}
  }};
  if (document.readyState === "loading") {{
    window.addEventListener("DOMContentLoaded", start);
  }} else {{
    start();
  }}

  window.addEventListener("keydown", (ev) => {{
    const target = ev.target;
    const isInput =
      target &&
      (target.tagName === "INPUT" ||
        target.tagName === "TEXTAREA" ||
        target.isContentEditable);

    if ({power_shortcuts} && !isInput) {{
      if (ev.key === "/" && !ev.ctrlKey && !ev.metaKey && !ev.altKey) {{
        const searchBtn = document.querySelector('a[href="/search"], button[aria-label*="Search"]');
        if (searchBtn) {{
          ev.preventDefault();
          searchBtn.click();
        }}
      }} else if (ev.altKey && ev.key === "ArrowLeft") {{
        window.history.back();
      }} else if (ev.altKey && ev.key === "ArrowRight") {{
        window.history.forward();
      }}
    }}

    if (
      {copy_track} &&
      !isInput &&
      (ev.ctrlKey || ev.metaKey) &&
      ev.shiftKey &&
      ev.key.toLowerCase() === "c" &&
      !(window.getSelection && window.getSelection().toString())
    ) {{
      const current = getCurrentTrack();
      if (current && navigator.clipboard?.writeText) {{
        ev.preventDefault();
        const text = current.artist ? `${{current.title}} - ${{current.artist}}` : current.title;
        navigator.clipboard.writeText(text).then(() => showToast(`Copied: ${{text}}`)).catch(() => {{}});
      }}
    }}

    if ({immersive_fs} && ev.key === "F11") {{
      ev.preventDefault();
      document.documentElement.classList.toggle("sourcetify-cinema-mode");
    }}

    if ({focus_cover} && ev.altKey && ev.key.toLowerCase() === "f") {{
      ev.preventDefault();
      toggleFocusCover();
    }}

    if (focusOverlay && ev.key === "Escape") {{
      ev.preventDefault();
      toggleFocusCover();
    }}

    if ({cmdk} && (ev.ctrlKey || ev.metaKey) && ev.key.toLowerCase() === "k") {{
      ev.preventDefault();
      openCmdk();
    }}
  }});
}})();
"##,
        version = version,
        version_json = version_json,
        runtime_css_json = runtime_css_json,
        theme_json = theme_json,
        motion_json = motion_json,
        play_bar_json = play_bar_json,
        button_style_json = button_style_json,
        pfp_json = pfp_json,
        font_json = font_json,
        density_json = density_json,
        exts_json = exts_json,
        user_exts_json = user_exts_json,
        eq_bridge = eq_bridge,
        reduced_motion = reduced_motion,
        dev_tools = dev_tools,
        clean_bloat = clean_bloat,
        power_shortcuts = power_shortcuts,
        mini_eq = mini_eq,
        copy_track = copy_track,
        hide_podcasts = hide_podcasts,
        immersive_fs = immersive_fs,
        dynamic_accent = dynamic_accent,
        ambient_np = ambient_np,
        volume_pill = volume_pill,
        sleep_timer = sleep_timer,
        lyrics_copy = lyrics_copy,
        zero_video = zero_video,
        telemetry_block = telemetry_block,
        cinema_viz = cinema_viz,
        cmdk = cmdk,
        cover_zoom = cover_zoom,
        ram_saver = ram_saver,
        ambient_bleed = ambient_bleed,
        focus_cover = focus_cover,
        auto_skip_json = auto_skip_json,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_encore_theme_css_for_all_14_themes_and_custom_theme() {
        assert_eq!(ALL_THEMES.len(), 15);
        for theme in ALL_THEMES {
            let css = generate_theme_css(theme.id, ".custom-marker { opacity: 0.99; }");
            assert!(css.contains(theme.id));
            assert!(css.contains(".encore-dark-theme"));
            assert!(css.contains(".encore-bright-accent-set"));
            assert!(css.contains("--background-base:"));
            assert!(css.contains("[data-testid=\"entity-header\"]"));
            assert!(css.contains(".custom-marker { opacity: 0.99; }"));
            if theme.is_light {
                assert!(css.contains("color-scheme: light;"));
            } else {
                assert!(css.contains("color-scheme: dark;"));
            }
        }

        let palette = CustomThemePalette {
            name: "My Custom".into(),
            canvas: "#101018".into(),
            sidebar: "#090910".into(),
            surface: "#161622".into(),
            raised: "#222234".into(),
            text: "#ffffff".into(),
            subtext: "#b4b4c4".into(),
            accent: "#facc15".into(),
            border: "rgba(255, 255, 255, 0.10)".into(),
            is_light: false,
        };
        let custom_css = generate_theme_css_with_custom("custom", Some(&palette), "");
        assert!(custom_css.contains("#101018"));
        assert!(custom_css.contains("#facc15"));
        // High-luminance yellow accent gets dark on-accent text.
        assert!(custom_css.contains("--sourcetify-on-accent: #050505;"));
    }

    #[test]
    fn generates_curated_customization_css_for_all_presets() {
        assert_eq!(ALL_EXTENSIONS.len(), 28);
        assert_eq!(ALL_DEBLOAT_FLAGS.len(), 6);
        assert_eq!(ALL_PLAYER_BAR_STYLES.len(), 9);
        assert_eq!(ALL_BUTTON_STYLES.len(), 5);
        assert_eq!(ALL_PFP_FRAMES.len(), 6);
        assert_eq!(ALL_FONT_FAMILIES.len(), 6);
        assert_eq!(ALL_DENSITIES.len(), 3);

        for bar in ALL_PLAYER_BAR_STYLES {
            for btn in ALL_BUTTON_STYLES {
                for pfp in ALL_PFP_FRAMES {
                    let cfg = PatcherConfig {
                        player_bar_style: bar.id.to_string(),
                        button_style: btn.id.to_string(),
                        pfp_frame_style: pfp.id.to_string(),
                        font_family: "inter".to_string(),
                        tracklist_density: "compact".to_string(),
                        enabled_extensions: ALL_EXTENSIONS
                            .iter()
                            .map(|e| e.id.to_string())
                            .collect(),
                        ..PatcherConfig::default()
                    };
                    let custom_css = generate_customization_css(&cfg);
                    assert!(custom_css.contains("@property --sourcetify-angle"));
                    assert!(custom_css.contains("animated-cover-glow"));
                    assert!(custom_css.contains("mini-eq-visualizer"));
                    assert!(custom_css.contains("ambient-now-playing"));
                    assert!(custom_css.contains("volume-percent-scroll"));
                    assert!(custom_css.contains("sleep-timer"));
                    assert!(custom_css.contains("height: 44px !important;"));
                    assert!(!custom_css.contains("profile-banner"));
                    assert!(!custom_css.contains("[data-testid=\"progress-bar\"] > div > div"));
                }
            }
        }
    }

    #[test]
    fn generates_perf_css_and_extensions_js_with_reactive_eq() {
        let exts: Vec<String> = ALL_EXTENSIONS.iter().map(|e| e.id.to_string()).collect();
        let perf = generate_perf_css(&exts, "snappy-120hz", false);
        assert!(perf.contains("backdrop-filter: none !important;"));
        assert!(perf.contains("gpu-120hz-motion"));
        assert!(perf.contains("clean-bloat"));
        assert!(perf.contains("compact-sidebar"));
        assert!(perf.contains("lyrics-focus"));

        let cfg = PatcherConfig {
            enabled_extensions: exts,
            ..PatcherConfig::default()
        };
        let js = generate_extensions_js(&cfg);
        assert!(js.contains(&format!("version: \"{}\"", env!("CARGO_PKG_VERSION"))));
        assert!(js.contains("http://127.0.0.1:42913/eq"));
        assert!(js.contains("EventSource"));
        assert!(js.contains("sourcetify-is-paused"));
        assert!(js.contains("sourcetify-pfp-wrap"));
        assert!(js.contains("sourcetify-vol-pill"));
        assert!(js.contains("sourcetify-sleep-btn"));
        assert!(js.contains("sourcetify-copy-lyrics-btn"));
        assert!(js.contains("sourcetify-cmdk-backdrop"));
        assert!(js.contains("sourcetify-seekbar-spectrum"));
        assert!(!js.contains("widget.appendChild(eq)"));
        assert!(js.contains("sourcetify-cinema-viz"));
        assert!(js.contains("sourcetify-cover-lightbox"));
        assert!(js.contains("sourcetify-focus-overlay"));
        assert!(js.contains("sourcetify-window-unfocused"));
        assert!(js.contains("canvaz.scdn.co"));
        assert!(js.contains("event-sender"));
        let liquid_cfg = PatcherConfig {
            theme_id: "liquid-glass".into(),
            player_bar_style: "liquid-dock".into(),
            ..PatcherConfig::default()
        };
        assert!(generate_customization_css(&liquid_cfg).contains("liquid-dock"));
        assert!(!js.contains("sourcetify-profile-banner"));
        assert!(!js.contains("button[data-testid=\"play-button\"] > span"));

        let plugin = UserExtensionInfo {
            id: "hello-plugin".into(),
            name: "Hello Plugin".into(),
            version: "1.0.0".into(),
            author: "Tester".into(),
            description: "Demo".into(),
            category: "Community".into(),
            js_code: "Sourcetify.showToast('Hello');".into(),
            css_code: ".hello-plugin { color: red; }".into(),
            folder_path: "/tmp/hello-plugin".into(),
        };
        let plugin_js = generate_user_plugin_js(&plugin);
        assert!(plugin_js.contains("const __pluginId = \"hello-plugin\";"));
        assert!(plugin_js.contains("Sourcetify.showToast('Hello');"));
    }

    #[test]
    fn protects_entity_header_play_buttons_and_scopes_seekbar_glow() {
        let theme_css = generate_theme_css("amoled-pitch", "");
        assert!(!theme_css.contains("button[data-testid=\"play-button\"] > span"));
        assert!(!theme_css.contains("button[data-testid=\"play-button\"],"));
        assert!(theme_css.contains("[data-testid=\"entity-header\"]"));
        assert!(theme_css.contains("button-primary__focus"));

        for bar in ["neon-pulse", "lightsaber-jedi", "lightsaber-sith"] {
            let cfg = PatcherConfig {
                player_bar_style: bar.to_string(),
                button_style: "outline-editorial".to_string(),
                ..PatcherConfig::default()
            };
            let css = generate_customization_css(&cfg);
            assert!(css.contains("[data-testid=\"playback-progressbar\"]"));
            assert!(css.contains(".ISEJ4fISQcRgNTF5dVAA"));
            assert!(!css.contains("[data-testid=\"progress-bar\"] > div > div"));
            assert!(!css.contains("drop-shadow("));
            assert!(css.contains("button-primary__inner"));
        }
    }
}
