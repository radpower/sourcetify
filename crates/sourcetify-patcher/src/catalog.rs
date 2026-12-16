use serde::Serialize;

use crate::config::PatcherConfig;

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

/// Visual element preset metadata for play bar styles, buttons, profile banners, and PFP frames.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ElementStyleMeta {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub badge: &'static str,
}

pub const ALL_THEMES: [ThemeMeta; 6] = [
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
        swatches: ["#090914", "#121226", "#a78bfa"],
    },
    ThemeMeta {
        id: "nord-frost",
        name: "Nord Frost",
        description: "Arctic slate-blue palette with crisp frost cyan accents",
        is_light: false,
        swatches: ["#181c24", "#232934", "#88c0d0"],
    },
    ThemeMeta {
        id: "sunset-ember",
        name: "Sunset Ember",
        description: "Warm charcoal canvas with glowing amber & coral accents",
        is_light: false,
        swatches: ["#120e0c", "#1d1613", "#f59e0b"],
    },
    ThemeMeta {
        id: "daylight-crisp",
        name: "Daylight Crisp",
        description: "Clean high-contrast light mode with deep emerald accents",
        is_light: true,
        swatches: ["#f5f6f8", "#ffffff", "#0d9468"],
    },
];

pub const ALL_EXTENSIONS: [ExtensionMeta; 14] = [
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
        name: "Lyrics Focus Stage",
        category: "Visual 120Hz",
        description: "Centers active lyrics with smooth scale/opacity transitions and dims inactive lines cleanly.",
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
        name: "Now-Playing Spectrum Pill",
        category: "Player & FX",
        description: "Injects a live 4-bar 120Hz equalizer spectrum pill beside the active track metadata.",
        impact_badge: "Low Overhead",
    },
    ExtensionMeta {
        id: "sleek-progress-tooltip",
        name: "Precision Seek & Time Pill",
        category: "Player & FX",
        description: "Enlarges the seek rail on hover with a crisp monospace scrub handle and glow.",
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

pub const ALL_PLAYER_BAR_STYLES: [ElementStyleMeta; 6] = [
    ElementStyleMeta {
        id: "stock",
        name: "Stock Clean",
        description: "Clean theme-matched player bar without extra keyframe motion",
        badge: "Minimal",
    },
    ElementStyleMeta {
        id: "neon-pulse",
        name: "Neon Pulse",
        description: "Subtle breathing accent glow along the playback progress rail and active bar",
        badge: "Default",
    },
    ElementStyleMeta {
        id: "spectrum-eq",
        name: "Spectrum EQ",
        description: "Animated equalizer bars and high-contrast frequency accent strip",
        badge: "Animated",
    },
    ElementStyleMeta {
        id: "aurora-sweep",
        name: "Aurora Sweep",
        description: "Flowing multi-stop gradient sweep drifting smoothly across the player bar",
        badge: "120Hz FX",
    },
    ElementStyleMeta {
        id: "vinyl-spin",
        name: "Vinyl Spin",
        description: "Circular turntable cover art with continuous 120Hz rotation and center spindle",
        badge: "Retro FX",
    },
    ElementStyleMeta {
        id: "glass-pill",
        name: "Floating Glass Pill",
        description: "Detached rounded capsule bar floating cleanly above the bottom edge",
        badge: "Floating",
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
        description: "Full-pill action buttons with vibrant accent bloom on hover",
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
        description: "Crisp 1px bordered monochrome buttons that invert cleanly on hover",
        badge: "Editorial",
    },
    ElementStyleMeta {
        id: "tactile-3d",
        name: "Tactile 3D Press",
        description: "Crisp bottom lip shadow with physical spring depress feedback",
        badge: "Tactile",
    },
];

pub const ALL_PROFILE_BANNERS: [ElementStyleMeta; 6] = [
    ElementStyleMeta {
        id: "none",
        name: "None (Clean)",
        description: "Use standard solid surface behind profile and library headers",
        badge: "Minimal",
    },
    ElementStyleMeta {
        id: "emerald-aurora",
        name: "Emerald Aurora",
        description: "Rich obsidian-to-emerald radial aurora sweep for profile & user headers",
        badge: "Default",
    },
    ElementStyleMeta {
        id: "cyber-grid",
        name: "Cyber Grid",
        description: "Precision architectural grid overlay with subtle mint horizon glow",
        badge: "Grid",
    },
    ElementStyleMeta {
        id: "midnight-cosmos",
        name: "Midnight Cosmos",
        description: "Deep indigo-violet nebula wash with crisp starlight contrast",
        badge: "Cosmos",
    },
    ElementStyleMeta {
        id: "sunset-horizon",
        name: "Sunset Horizon",
        description: "Warm amber-to-coral gradient glow across the upper profile stage",
        badge: "Warm",
    },
    ElementStyleMeta {
        id: "nordic-mist",
        name: "Nordic Mist",
        description: "Cool arctic slate and frost-cyan atmospheric header wash",
        badge: "Frost",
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
        name: "Emerald Ring",
        description: "Crisp 2px #7fe3c4 accent ring with subtle soft outer glow",
        badge: "Default",
    },
    ElementStyleMeta {
        id: "neon-rotate",
        name: "Neon Spin Ring",
        description: "Conic gradient ring rotating smoothly at 120Hz around your PFP",
        badge: "Animated",
    },
    ElementStyleMeta {
        id: "gold-crown",
        name: "Gold Prestige",
        description: "Warm metallic gold border and prestige shine around the avatar",
        badge: "Prestige",
    },
    ElementStyleMeta {
        id: "holo-prism",
        name: "Holo Prism",
        description: "Iridescent cyan-violet-mint prism rim that shifts gently",
        badge: "Holographic",
    },
    ElementStyleMeta {
        id: "pixel-badge",
        name: "Studio Squircle",
        description: "Sharp 8px squircle avatar frame with high-contrast studio border",
        badge: "Studio",
    },
];

struct ThemeVars {
    canvas: &'static str,
    sidebar: &'static str,
    surface: &'static str,
    raised: &'static str,
    text: &'static str,
    subtext: &'static str,
    accent: &'static str,
    accent_hover: &'static str,
    border: &'static str,
    color_scheme: &'static str,
}

fn theme_vars(theme_id: &str) -> ThemeVars {
    match theme_id {
        "amoled-pitch" => ThemeVars {
            canvas: "#000000",
            sidebar: "#000000",
            surface: "#080808",
            raised: "#141414",
            text: "#ffffff",
            subtext: "#a3a3a3",
            accent: "#1ed760",
            accent_hover: "#3be477",
            border: "rgba(255, 255, 255, 0.08)",
            color_scheme: "dark",
        },
        "midnight-violet" => ThemeVars {
            canvas: "#090914",
            sidebar: "#0d0d1c",
            surface: "#121226",
            raised: "#1c1c38",
            text: "#f3f2ff",
            subtext: "#a5a3c9",
            accent: "#a78bfa",
            accent_hover: "#c4b5fd",
            border: "rgba(167, 139, 250, 0.14)",
            color_scheme: "dark",
        },
        "nord-frost" => ThemeVars {
            canvas: "#181c24",
            sidebar: "#1d222b",
            surface: "#232934",
            raised: "#2e3644",
            text: "#eceff4",
            subtext: "#a8b5c8",
            accent: "#88c0d0",
            accent_hover: "#9fd1df",
            border: "rgba(136, 192, 208, 0.14)",
            color_scheme: "dark",
        },
        "sunset-ember" => ThemeVars {
            canvas: "#120e0c",
            sidebar: "#17110f",
            surface: "#1d1613",
            raised: "#2a201b",
            text: "#faf5f0",
            subtext: "#b8a79c",
            accent: "#f59e0b",
            accent_hover: "#fbbf24",
            border: "rgba(245, 158, 11, 0.14)",
            color_scheme: "dark",
        },
        "daylight-crisp" => ThemeVars {
            canvas: "#f5f6f8",
            sidebar: "#ebedf0",
            surface: "#ffffff",
            raised: "#e4e7ec",
            text: "#111827",
            subtext: "#4b5563",
            accent: "#0d9468",
            accent_hover: "#0f7653",
            border: "rgba(17, 24, 39, 0.10)",
            color_scheme: "light",
        },
        _ => ThemeVars {
            canvas: "#000000",
            sidebar: "#050505",
            surface: "#0a0a0a",
            raised: "#171717",
            text: "#f4f4f4",
            subtext: "#a3a3a3",
            accent: "#7fe3c4",
            accent_hover: "#9aeccf",
            border: "rgba(255, 255, 255, 0.08)",
            color_scheme: "dark",
        },
    }
}

/// Validates and sanitizes an optional custom profile banner image URL.
///
/// Only `https://` URLs without quotes, parentheses, semicolons, braces, backslashes,
/// angle brackets, or whitespace are accepted so injected CSS `url("...")` cannot break out.
#[must_use]
pub fn sanitize_banner_url(raw: Option<&str>) -> Option<String> {
    let trimmed = raw?.trim();
    if trimmed.is_empty() || !trimmed.starts_with("https://") {
        return None;
    }
    let after_scheme = &trimmed["https://".len()..];
    if after_scheme.is_empty() || after_scheme.starts_with('/') {
        return None;
    }
    let forbidden = |c: char| {
        c.is_whitespace()
            || matches!(
                c,
                '"' | '\'' | '(' | ')' | ';' | '\\' | '<' | '>' | '{' | '}'
            )
    };
    if trimmed.chars().any(forbidden) {
        return None;
    }
    Some(trimmed.to_string())
}

/// Generates `sourcetify/theme.css` base palette variables injected into Spotify's `xpui.spa`.
#[must_use]
pub fn generate_theme_css(theme_id: &str, custom_css: &str) -> String {
    let v = theme_vars(theme_id);
    let mut css = format!(
        r#"/* Sourcetify Injected Theme: {theme_id} */
:root {{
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
  --background-base: {canvas};
  --background-highlight: {surface};
  --background-press: {raised};
  --background-elevated-base: {surface};
  --background-elevated-highlight: {raised};
  --text-base: {text};
  --text-subdued: {subtext};
  --text-bright-accent: {accent};
  --essential-bright-accent: {accent};
  --sourcetify-border: {border};
}}

body,
.Root__top-container,
.Root__main-view,
.main-view-container {{
  background-color: var(--spice-main) !important;
  color: var(--spice-text) !important;
}}

.Root__nav-bar,
.main-yourLibraryX-libraryContainer,
aside[aria-label="Your Library"] {{
  background-color: var(--spice-sidebar) !important;
  border-right: 1px solid var(--sourcetify-border) !important;
}}

.Root__now-playing-bar,
footer[data-testid="now-playing-bar"] {{
  background-color: var(--spice-player) !important;
  border-top: 1px solid var(--sourcetify-border) !important;
}}

.main-card-card,
[data-testid="card"] {{
  background-color: var(--spice-card) !important;
  border: 1px solid var(--sourcetify-border) !important;
}}

button[data-testid="control-button-playpause"],
.Button-sc-qlcn5g-0 {{
  --background-base: {accent};
  --background-highlight: {accent_hover};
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
        border = v.border,
    );

    if !custom_css.trim().is_empty() {
        css.push_str("\n/* User Custom CSS */\n");
        css.push_str(custom_css);
        css.push('\n');
    }

    css
}

/// Generates v0.3.0 Visual Customizer CSS (`@keyframes` for play bar animations,
/// button styles, profile banners, PFP avatar frames, and new visual extensions).
#[must_use]
pub fn generate_customization_css(config: &PatcherConfig) -> String {
    let v = theme_vars(&config.theme_id);
    let has = |id: &str| config.enabled_extensions.iter().any(|ext| ext == id);

    let mut css = String::from(
        r#"/* Sourcetify Visual Customizer Studio (v0.3.0) */
@keyframes sourcetify-neon-pulse {
  0%, 100% { box-shadow: 0 0 8px color-mix(in srgb, var(--spice-button) 35%, transparent); }
  50% { box-shadow: 0 0 18px color-mix(in srgb, var(--spice-button) 75%, transparent); }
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
@keyframes sourcetify-eq-bar {
  0%, 100% { transform: scaleY(0.28); }
  50% { transform: scaleY(1); }
}
@keyframes sourcetify-ring-rotate {
  from { transform: rotate(0deg); }
  to { transform: rotate(360deg); }
}
@keyframes sourcetify-holo-shift {
  0%, 100% { filter: hue-rotate(0deg); }
  50% { filter: hue-rotate(45deg); }
}
"#,
    );

    // 1. Animated Play Bar Style
    match config.player_bar_style.as_str() {
        "neon-pulse" => {
            css.push_str(
                r#"
/* Play Bar: neon-pulse */
footer[data-testid="now-playing-bar"],
.Root__now-playing-bar {
  border-top: 1px solid color-mix(in srgb, var(--spice-button) 45%, transparent) !important;
  box-shadow: 0 -4px 20px color-mix(in srgb, var(--spice-button) 14%, transparent) !important;
}
[data-testid="playback-progressbar"] [data-testid="progress-bar-indicator"],
.progress-bar__fg {
  animation: sourcetify-neon-pulse 2.4s ease-in-out infinite !important;
}
"#,
            );
        }
        "spectrum-eq" => {
            css.push_str(
                r#"
/* Play Bar: spectrum-eq */
footer[data-testid="now-playing-bar"]::before,
.Root__now-playing-bar::before {
  content: "";
  position: absolute;
  left: 0;
  right: 0;
  top: 0;
  height: 2px;
  background: linear-gradient(90deg, transparent, var(--spice-button), #38bdf8, var(--spice-button), transparent);
  background-size: 200% 100%;
  animation: sourcetify-aurora-sweep 4s linear infinite;
  pointer-events: none;
}
"#,
            );
        }
        "aurora-sweep" => {
            css.push_str(
                r#"
/* Play Bar: aurora-sweep */
footer[data-testid="now-playing-bar"],
.Root__now-playing-bar {
  background: linear-gradient(
    115deg,
    var(--spice-player) 0%,
    color-mix(in srgb, var(--spice-button) 16%, var(--spice-player)) 50%,
    var(--spice-player) 100%
  ) !important;
  background-size: 220% 220% !important;
  animation: sourcetify-aurora-sweep 8s ease infinite !important;
}
"#,
            );
        }
        "vinyl-spin" => {
            css.push_str(
                r#"
/* Play Bar: vinyl-spin */
[data-testid="now-playing-widget"] img[data-testid="cover-art-image"],
.main-nowPlayingWidget-coverArt img {
  border-radius: 9999px !important;
  border: 2px solid color-mix(in srgb, var(--spice-button) 60%, transparent) !important;
  animation: sourcetify-vinyl-spin 10s linear infinite !important;
}
"#,
            );
        }
        "glass-pill" => {
            css.push_str(
                r#"
/* Play Bar: glass-pill */
footer[data-testid="now-playing-bar"],
.Root__now-playing-bar {
  margin: 0 12px 10px 12px !important;
  border-radius: 18px !important;
  border: 1px solid var(--sourcetify-border) !important;
  box-shadow: 0 12px 32px rgba(0, 0, 0, 0.45) !important;
}
"#,
            );
        }
        _ => {}
    }

    // 2. Button Style
    match config.button_style.as_str() {
        "pill-glow" => {
            css.push_str(
                r#"
/* Buttons: pill-glow */
button[data-testid="control-button-playpause"],
button[data-testid="play-button"],
.Button-sc-qlcn5g-0 {
  border-radius: 9999px !important;
  transition: transform 120ms cubic-bezier(0.22, 1, 0.36, 1), box-shadow 150ms ease !important;
}
button[data-testid="control-button-playpause"]:hover,
button[data-testid="play-button"]:hover {
  transform: scale(1.06) !important;
  box-shadow: 0 0 20px color-mix(in srgb, var(--spice-button) 60%, transparent) !important;
}
"#,
            );
        }
        "squircle-sharp" => {
            css.push_str(
                r#"
/* Buttons: squircle-sharp */
button[data-testid="control-button-playpause"],
button[data-testid="play-button"],
.Button-sc-qlcn5g-0 {
  border-radius: 10px !important;
}
"#,
            );
        }
        "outline-editorial" => {
            css.push_str(
                r#"
/* Buttons: outline-editorial */
button[data-testid="control-button-playpause"],
button[data-testid="play-button"],
.Button-sc-qlcn5g-0 {
  border-radius: 6px !important;
  background: transparent !important;
  color: var(--spice-button) !important;
  border: 1px solid var(--spice-button) !important;
}
button[data-testid="control-button-playpause"]:hover,
button[data-testid="play-button"]:hover {
  background: var(--spice-button) !important;
  color: #050505 !important;
}
"#,
            );
        }
        "tactile-3d" => {
            css.push_str(
                r#"
/* Buttons: tactile-3d */
button[data-testid="control-button-playpause"],
button[data-testid="play-button"],
.Button-sc-qlcn5g-0 {
  border-radius: 12px !important;
  box-shadow: 0 4px 0 color-mix(in srgb, var(--spice-button) 45%, #000000) !important;
  transition: transform 80ms ease, box-shadow 80ms ease !important;
}
button[data-testid="control-button-playpause"]:active,
button[data-testid="play-button"]:active {
  transform: translateY(2px) !important;
  box-shadow: 0 1px 0 color-mix(in srgb, var(--spice-button) 45%, #000000) !important;
}
"#,
            );
        }
        _ => {}
    }

    // 3. Profile Banner (safe https:// image URL overrides preset gradient)
    let banner_bg = if let Some(safe_url) =
        sanitize_banner_url(config.profile_banner_url.as_deref())
    {
        Some(format!(
            "linear-gradient(180deg, rgba(0,0,0,0.22), rgba(0,0,0,0.72)), url(\"{safe_url}\") center / cover no-repeat"
        ))
    } else {
        match config.profile_banner_preset.as_str() {
            "emerald-aurora" => Some(format!(
                "radial-gradient(circle at 18% 20%, {}, transparent 55%), linear-gradient(135deg, {}, {})",
                "color-mix(in srgb, var(--spice-button) 42%, transparent)",
                v.surface,
                v.canvas
            )),
            "cyber-grid" => Some(
                "linear-gradient(rgba(127,227,196,0.08) 1px, transparent 1px) 0 0 / 24px 24px, linear-gradient(90deg, rgba(127,227,196,0.08) 1px, transparent 1px) 0 0 / 24px 24px, linear-gradient(135deg, #04100d, #0a0a0a)".into(),
            ),
            "midnight-cosmos" => Some(
                "radial-gradient(circle at 75% 25%, rgba(167,139,250,0.38), transparent 55%), linear-gradient(135deg, #090914, #14142b)".into(),
            ),
            "sunset-horizon" => Some(
                "radial-gradient(circle at 25% 20%, rgba(245,158,11,0.38), transparent 55%), linear-gradient(135deg, #1a100c, #281318)".into(),
            ),
            "nordic-mist" => Some(
                "radial-gradient(circle at 70% 25%, rgba(136,192,208,0.34), transparent 55%), linear-gradient(135deg, #181c24, #232934)".into(),
            ),
            _ => None,
        }
    };

    if let Some(bg) = banner_bg {
        css.push_str(&format!(
            r#"
/* Profile Banner */
[data-testid="profile-header"] .main-entityHeader-background,
section[data-testid="profile-page"] .main-entityHeader-backgroundColor,
.main-userWidget-box {{
  background: {bg} !important;
}}
"#
        ));
    }

    // 4. PFP Avatar Frame
    match config.pfp_frame_style.as_str() {
        "emerald-ring" => {
            css.push_str(
                r#"
/* PFP Frame: emerald-ring */
[data-testid="user-widget-avatar"],
.main-avatar-avatar,
[data-testid="user-widget-link"] img {
  border-radius: 9999px !important;
  outline: 2px solid var(--spice-button) !important;
  outline-offset: 2px !important;
  box-shadow: 0 0 12px color-mix(in srgb, var(--spice-button) 45%, transparent) !important;
}
"#,
            );
        }
        "neon-rotate" => {
            css.push_str(
                r#"
/* PFP Frame: neon-rotate */
[data-testid="user-widget-link"],
[data-testid="user-widget-avatar"] {
  position: relative !important;
  border-radius: 9999px !important;
  padding: 2px !important;
  background: conic-gradient(from 0deg, var(--spice-button), #38bdf8, #a78bfa, var(--spice-button)) !important;
}
[data-testid="user-widget-link"]::after {
  content: "";
  position: absolute;
  inset: -2px;
  border-radius: 9999px;
  border: 2px dashed color-mix(in srgb, var(--spice-button) 65%, transparent);
  animation: sourcetify-ring-rotate 6s linear infinite;
  pointer-events: none;
}
"#,
            );
        }
        "gold-crown" => {
            css.push_str(
                r#"
/* PFP Frame: gold-crown */
[data-testid="user-widget-avatar"],
.main-avatar-avatar,
[data-testid="user-widget-link"] img {
  border-radius: 9999px !important;
  outline: 2px solid #f2c477 !important;
  outline-offset: 2px !important;
  box-shadow: 0 0 14px rgba(242, 196, 119, 0.5) !important;
}
"#,
            );
        }
        "holo-prism" => {
            css.push_str(
                r#"
/* PFP Frame: holo-prism */
[data-testid="user-widget-avatar"],
.main-avatar-avatar,
[data-testid="user-widget-link"] img {
  border-radius: 9999px !important;
  outline: 2px solid #7fe3c4 !important;
  outline-offset: 2px !important;
  animation: sourcetify-holo-shift 5s ease-in-out infinite !important;
}
"#,
            );
        }
        "pixel-badge" => {
            css.push_str(
                r#"
/* PFP Frame: pixel-badge */
[data-testid="user-widget-avatar"],
.main-avatar-avatar,
[data-testid="user-widget-link"] img {
  border-radius: 8px !important;
  outline: 2px solid var(--spice-button) !important;
  outline-offset: 1px !important;
}
"#,
            );
        }
        _ => {}
    }

    // 5. v0.3.0 CSS Extensions
    if has("animated-cover-glow") {
        css.push_str(
            r#"
/* Extension: animated-cover-glow */
[data-testid="now-playing-widget"] [data-testid="cover-art-image"] {
  box-shadow: 0 0 22px color-mix(in srgb, var(--spice-button) 45%, transparent) !important;
}
"#,
        );
    }

    if has("mini-eq-visualizer") {
        css.push_str(
            r#"
/* Extension: mini-eq-visualizer */
.sourcetify-mini-eq {
  display: inline-flex;
  align-items: flex-end;
  gap: 2px;
  height: 14px;
  padding: 2px 6px;
  border-radius: 9999px;
  background: color-mix(in srgb, var(--spice-button) 14%, transparent);
  margin-left: 8px;
}
.sourcetify-mini-eq span {
  width: 2px;
  height: 100%;
  border-radius: 2px;
  background: var(--spice-button);
  transform-origin: bottom;
  animation: sourcetify-eq-bar 0.9s ease-in-out infinite;
}
.sourcetify-mini-eq span:nth-child(2) { animation-delay: 0.15s; }
.sourcetify-mini-eq span:nth-child(3) { animation-delay: 0.35s; }
.sourcetify-mini-eq span:nth-child(4) { animation-delay: 0.22s; }
"#,
        );
    }

    if has("sleek-progress-tooltip") {
        css.push_str(
            r#"
/* Extension: sleek-progress-tooltip */
[data-testid="playback-progressbar"]:hover [data-testid="progress-bar"] {
  --progress-bar-height: 6px;
}
[data-testid="playback-progressbar"] [data-testid="progress-bar-slider-thumb"] {
  background: var(--spice-button) !important;
  box-shadow: 0 0 10px var(--spice-button) !important;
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

/// Generates `sourcetify/extensions.js` injected into Spotify's `xpui.spa`.
#[must_use]
pub fn generate_extensions_js(config: &PatcherConfig) -> String {
    let has = |id: &str| config.enabled_extensions.iter().any(|ext| ext == id);
    let clean_bloat = has("clean-bloat");
    let power_shortcuts = has("power-shortcuts");
    let dev_tools = has("dev-tools");
    let mini_eq = has("mini-eq-visualizer");
    let copy_track = has("copy-track-shortcut");
    let hide_podcasts = has("hide-podcasts-audiobooks");
    let immersive_fs = has("immersive-fullscreen");
    let exts_json =
        serde_json::to_string(&config.enabled_extensions).unwrap_or_else(|_| String::from("[]"));

    format!(
        r#"// Sourcetify Runtime Extensions (v0.3.0)
(function () {{
  "use strict";
  const meta = {{
    version: "0.3.0",
    themeId: {theme:?},
    motionProfile: {motion:?},
    playerBarStyle: {play_bar:?},
    buttonStyle: {button_style:?},
    profileBannerPreset: {banner:?},
    pfpFrameStyle: {pfp:?},
    enabledExtensions: {exts_json},
    devTools: {dev_tools}
  }};
  window.__sourcetify = meta;

  const ensureDomHooks = () => {{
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

    if ({mini_eq}) {{
      const widget = document.querySelector('[data-testid="now-playing-widget"]');
      if (widget && !widget.querySelector(".sourcetify-mini-eq")) {{
        const eq = document.createElement("div");
        eq.className = "sourcetify-mini-eq";
        eq.setAttribute("aria-hidden", "true");
        eq.innerHTML = "<span></span><span></span><span></span><span></span>";
        widget.appendChild(eq);
      }}
    }}
  }};

  if ({clean_bloat} || {hide_podcasts} || {mini_eq}) {{
    const observer = new MutationObserver(ensureDomHooks);
    const start = () => {{
      if (document.body) {{
        observer.observe(document.body, {{ childList: true, subtree: true }});
        ensureDomHooks();
      }}
    }};
    if (document.body) {{
      start();
    }} else {{
      window.addEventListener("DOMContentLoaded", start);
    }}
  }}

  window.addEventListener("keydown", (ev) => {{
    const target = ev.target;
    const isInput =
      target &&
      (target.tagName === "INPUT" ||
        target.tagName === "TEXTAREA" ||
        target.isContentEditable);

    if ({power_shortcuts}) {{
      if (!isInput && ev.key === "/" && !ev.ctrlKey && !ev.metaKey && !ev.altKey) {{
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

    if ({copy_track} && (ev.ctrlKey || ev.metaKey) && ev.shiftKey && ev.key.toLowerCase() === "c") {{
      const title = document.querySelector('[data-testid="context-item-info-title"]')?.textContent?.trim();
      const artist = document.querySelector('[data-testid="context-item-info-subtitles"]')?.textContent?.trim();
      if (title && navigator.clipboard?.writeText) {{
        ev.preventDefault();
        const text = artist ? `${{title}} - ${{artist}}` : title;
        navigator.clipboard.writeText(text).catch(() => {{}});
      }}
    }}

    if ({immersive_fs} && ev.key === "F11") {{
      document.documentElement.classList.toggle("sourcetify-cinema-mode");
    }}
  }});
}})();
"#,
        theme = config.theme_id,
        motion = config.motion_profile,
        play_bar = config.player_bar_style,
        button_style = config.button_style,
        banner = config.profile_banner_preset,
        pfp = config.pfp_frame_style,
        exts_json = exts_json,
        dev_tools = dev_tools,
        clean_bloat = clean_bloat,
        power_shortcuts = power_shortcuts,
        mini_eq = mini_eq,
        copy_track = copy_track,
        hide_podcasts = hide_podcasts,
        immersive_fs = immersive_fs,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_distinct_css_for_all_6_themes_and_custom_css() {
        for theme in ALL_THEMES {
            let css = generate_theme_css(theme.id, ".custom-marker { opacity: 0.99; }");
            assert!(css.contains(theme.id));
            assert!(css.contains("--spice-main:"));
            assert!(css.contains(".custom-marker { opacity: 0.99; }"));
            if theme.is_light {
                assert!(css.contains("color-scheme: light;"));
            } else {
                assert!(css.contains("color-scheme: dark;"));
            }
        }
    }

    #[test]
    fn generates_customization_css_for_all_presets_and_sanitizes_banner_urls() {
        assert_eq!(ALL_EXTENSIONS.len(), 14);
        assert_eq!(ALL_PLAYER_BAR_STYLES.len(), 6);
        assert_eq!(ALL_BUTTON_STYLES.len(), 5);
        assert_eq!(ALL_PROFILE_BANNERS.len(), 6);
        assert_eq!(ALL_PFP_FRAMES.len(), 6);

        assert_eq!(
            sanitize_banner_url(Some("  https://cdn.example.com/banner.webp  ")),
            Some("https://cdn.example.com/banner.webp".to_string())
        );
        for bad in [
            "",
            "http://insecure.example.com/a.png",
            "javascript:alert(1)",
            "data:image/png;base64,AAAA",
            "https://example.com/a.png\"); body{display:none;}",
            "https://example.com/a.png' onerror='",
            "https://example.com/space here.png",
            "https:///missing-host.png",
        ] {
            assert_eq!(
                sanitize_banner_url(Some(bad)),
                None,
                "unsafe banner URL must be rejected: {bad:?}"
            );
        }

        for bar in ALL_PLAYER_BAR_STYLES {
            for btn in ALL_BUTTON_STYLES {
                for banner in ALL_PROFILE_BANNERS {
                    for pfp in ALL_PFP_FRAMES {
                        let cfg = PatcherConfig {
                            player_bar_style: bar.id.to_string(),
                            button_style: btn.id.to_string(),
                            profile_banner_preset: banner.id.to_string(),
                            pfp_frame_style: pfp.id.to_string(),
                            enabled_extensions: ALL_EXTENSIONS
                                .iter()
                                .map(|e| e.id.to_string())
                                .collect(),
                            ..PatcherConfig::default()
                        };
                        let custom_css = generate_customization_css(&cfg);
                        assert!(custom_css.contains("@keyframes sourcetify-neon-pulse"));
                        assert!(custom_css.contains("animated-cover-glow"));
                        assert!(custom_css.contains("mini-eq-visualizer"));
                        assert!(custom_css.contains("immersive-fullscreen"));
                    }
                }
            }
        }

        let safe_url_cfg = PatcherConfig {
            profile_banner_url: Some("https://images.example.com/hero.jpg".into()),
            ..PatcherConfig::default()
        };
        let with_banner = generate_customization_css(&safe_url_cfg);
        assert!(with_banner.contains("url(\"https://images.example.com/hero.jpg\")"));
    }

    #[test]
    fn generates_perf_css_and_extensions_js_for_14_extensions() {
        let exts: Vec<String> = ALL_EXTENSIONS.iter().map(|e| e.id.to_string()).collect();
        let perf = generate_perf_css(&exts, "snappy-120hz", false);
        assert!(perf.contains("backdrop-filter: none !important;"));
        assert!(perf.contains("gpu-120hz-motion"));
        assert!(perf.contains("clean-bloat"));
        assert!(perf.contains("compact-sidebar"));
        assert!(perf.contains("lyrics-focus"));

        let instant = generate_perf_css(&exts, "instant", false);
        assert!(instant.contains("animation-duration: 0.001ms !important;"));

        let cfg = PatcherConfig {
            enabled_extensions: exts,
            ..PatcherConfig::default()
        };
        let js = generate_extensions_js(&cfg);
        assert!(js.contains("version: \"0.3.0\""));
        assert!(js.contains("window.__sourcetify"));
        assert!(js.contains("sourcetify-mini-eq"));
        assert!(js.contains("sourcetify-cinema-mode"));
        assert!(js.contains("navigator.clipboard?.writeText"));
        assert!(js.contains("window.history.back()"));
    }
}
