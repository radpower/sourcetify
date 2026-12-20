use serde::Serialize;

use crate::config::PatcherConfig;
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

/// Visual element preset metadata for play bar styles, buttons, profile banners, and PFP frames.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ElementStyleMeta {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub badge: &'static str,
}

pub const ALL_THEMES: [ThemeMeta; 14] = [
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

pub const ALL_PLAYER_BAR_STYLES: [ElementStyleMeta; 12] = [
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
    ElementStyleMeta {
        id: "lightsaber-jedi",
        name: "Lightsaber Jedi",
        description: "Glowing emerald-kyber plasma seek blade with metallic hilt handle",
        badge: "Star Wars",
    },
    ElementStyleMeta {
        id: "lightsaber-sith",
        name: "Lightsaber Sith",
        description: "Crackling crimson-kyber Sith blade seek rail with obsidian hilt grip",
        badge: "Star Wars",
    },
    ElementStyleMeta {
        id: "hyperspace-jump",
        name: "Hyperspace Jump",
        description: "Starfield streak acceleration across the bottom player deck",
        badge: "Star Wars",
    },
    ElementStyleMeta {
        id: "cyberpunk-glitch",
        name: "Cyberpunk Glitch",
        description: "Night City neon cyan/magenta scanline pulse and cyber seek rail",
        badge: "Cyberpunk",
    },
    ElementStyleMeta {
        id: "synthwave-outrun",
        name: "Synthwave Outrun",
        description: "80s sunset magenta-to-cyan horizon gradient along the player bar",
        badge: "Outrun",
    },
    ElementStyleMeta {
        id: "arcade-8bit",
        name: "Arcade 8-Bit",
        description: "Crisp segmented pixel-step progress bar and chiptune border trim",
        badge: "Retro",
    },
];

pub const ALL_BUTTON_STYLES: [ElementStyleMeta; 7] = [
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
    ElementStyleMeta {
        id: "cyber-chamfer",
        name: "Cyber Chamfer",
        description: "45-degree chamfered futuristic polygon corners with neon rim",
        badge: "Cyberpunk",
    },
    ElementStyleMeta {
        id: "retro-arcade",
        name: "Retro Arcade",
        description: "Sharp 0px pixel-bevel buttons with hard drop-shadow click feedback",
        badge: "Retro",
    },
];

pub const ALL_PROFILE_BANNERS: [ElementStyleMeta; 10] = [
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
    ElementStyleMeta {
        id: "star-wars-hyperspace",
        name: "Star Wars Hyperspace",
        description: "Deep space starlight streaks converging toward hyperspace core",
        badge: "Star Wars",
    },
    ElementStyleMeta {
        id: "tatooine-twin-suns",
        name: "Tatooine Twin Suns",
        description: "Twin amber-gold desert suns setting over warm dusk horizon dunes",
        badge: "Star Wars",
    },
    ElementStyleMeta {
        id: "cyberpunk-nightcity",
        name: "Cyberpunk Night City",
        description: "Neon yellow & electric cyan synth skyline gradient across profile",
        badge: "Cyberpunk",
    },
    ElementStyleMeta {
        id: "sakura-zen",
        name: "Sakura Zen",
        description: "Soft dusk plum sky with delicate rose-blossom glow",
        badge: "Anime",
    },
];

pub const ALL_PFP_FRAMES: [ElementStyleMeta; 10] = [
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
    ElementStyleMeta {
        id: "saber-duel",
        name: "Saber Duel",
        description: "Dual Jedi blue & Sith crimson plasma aura framing the avatar",
        badge: "Star Wars",
    },
    ElementStyleMeta {
        id: "beskar-steel",
        name: "Beskar Steel",
        description: "Brushed Mandalorian silver-titanium bevel with crisp inner rim",
        badge: "Mandalorian",
    },
    ElementStyleMeta {
        id: "cyber-hud",
        name: "Cyber HUD",
        description: "Rotating cybernetic targeting reticle in neon yellow & cyan",
        badge: "Cyberpunk",
    },
    ElementStyleMeta {
        id: "sakura-halo",
        name: "Sakura Halo",
        description: "Soft blossom-pink petal glow orbiting your profile avatar",
        badge: "Anime",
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
    on_accent: &'static str,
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
            on_accent: "#050505",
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
            on_accent: "#090914",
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
            on_accent: "#181c24",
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
            on_accent: "#120e0c",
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
            on_accent: "#ffffff",
            border: "rgba(17, 24, 39, 0.10)",
            color_scheme: "light",
        },
        "spotify-classic" => ThemeVars {
            canvas: "#121212",
            sidebar: "#000000",
            surface: "#181818",
            raised: "#282828",
            text: "#ffffff",
            subtext: "#b3b3b3",
            accent: "#1db954",
            accent_hover: "#1ed760",
            on_accent: "#050505",
            border: "rgba(255, 255, 255, 0.08)",
            color_scheme: "dark",
        },
        "catppuccin-mocha" => ThemeVars {
            canvas: "#1e1e2e",
            sidebar: "#181825",
            surface: "#24273a",
            raised: "#313244",
            text: "#cdd6f4",
            subtext: "#a6adc8",
            accent: "#cba6f7",
            accent_hover: "#d9b8ff",
            on_accent: "#11111b",
            border: "rgba(203, 166, 247, 0.16)",
            color_scheme: "dark",
        },
        "dracula-night" => ThemeVars {
            canvas: "#282a36",
            sidebar: "#21222c",
            surface: "#2d303e",
            raised: "#44475a",
            text: "#f8f8f2",
            subtext: "#b6bed8",
            accent: "#bd93f9",
            accent_hover: "#cfaeff",
            on_accent: "#191a21",
            border: "rgba(189, 147, 249, 0.16)",
            color_scheme: "dark",
        },
        "tokyo-night" => ThemeVars {
            canvas: "#1a1b26",
            sidebar: "#16161e",
            surface: "#222436",
            raised: "#2f334d",
            text: "#c0caf5",
            subtext: "#9aa5ce",
            accent: "#7aa2f7",
            accent_hover: "#93b5ff",
            on_accent: "#16161e",
            border: "rgba(122, 162, 247, 0.16)",
            color_scheme: "dark",
        },
        "rose-pine" => ThemeVars {
            canvas: "#191724",
            sidebar: "#1f1d2e",
            surface: "#26233a",
            raised: "#312d49",
            text: "#e0def4",
            subtext: "#908caa",
            accent: "#ebbcba",
            accent_hover: "#f4cecc",
            on_accent: "#191724",
            border: "rgba(235, 188, 186, 0.16)",
            color_scheme: "dark",
        },
        "gruvbox-warm" => ThemeVars {
            canvas: "#282828",
            sidebar: "#1d2021",
            surface: "#32302f",
            raised: "#3c3836",
            text: "#ebdbb2",
            subtext: "#bdae93",
            accent: "#fabd2f",
            accent_hover: "#fcd056",
            on_accent: "#1d2021",
            border: "rgba(250, 189, 47, 0.16)",
            color_scheme: "dark",
        },
        "cyberpunk-2077" => ThemeVars {
            canvas: "#0b0c14",
            sidebar: "#07080e",
            surface: "#131424",
            raised: "#1e2038",
            text: "#f4f6ff",
            subtext: "#9da4c8",
            accent: "#fcee0a",
            accent_hover: "#fff44f",
            on_accent: "#07080e",
            border: "rgba(252, 238, 10, 0.22)",
            color_scheme: "dark",
        },
        "star-wars-sith" => ThemeVars {
            canvas: "#090608",
            sidebar: "#050304",
            surface: "#14090d",
            raised: "#220f16",
            text: "#f7ecee",
            subtext: "#b5969d",
            accent: "#ff2a3c",
            accent_hover: "#ff5564",
            on_accent: "#ffffff",
            border: "rgba(255, 42, 60, 0.22)",
            color_scheme: "dark",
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
            on_accent: "#050505",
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

/// Generates `sourcetify/theme.css` Encore + `:root` palette variables injected into Spotify's `xpui.spa`.
#[must_use]
pub fn generate_theme_css(theme_id: &str, custom_css: &str) -> String {
    let v = theme_vars(theme_id);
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

button[data-testid="control-button-playpause"] > span,
button[data-testid="play-button"] > span,
.sourcetify-play-btn > span {{
  background-color: {accent} !important;
  color: {on_accent} !important;
}}

button[data-testid="control-button-playpause"],
button[data-testid="play-button"],
.sourcetify-play-btn {{
  background-color: {accent} !important;
  color: {on_accent} !important;
  border-radius: 9999px !important;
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

/// Generates v0.4.0 Visual Customizer CSS using default external banner URL handling.
#[must_use]
pub fn generate_customization_css(config: &PatcherConfig) -> String {
    generate_customization_css_with_banner(config, None)
}

/// Generates v0.4.0 Visual Customizer CSS (`@keyframes` for all 12 play bars, 7 button styles,
/// 10 profile banners + optional embedded `/sourcetify/custom-banner.<ext>` image, 10 PFP frames,
/// and all visual extensions) targeting both `.sourcetify-*` classes and Spotify `data-testid`s.
#[must_use]
pub fn generate_customization_css_with_banner(
    config: &PatcherConfig,
    embedded_banner_path: Option<&str>,
) -> String {
    let v = theme_vars(&config.theme_id);
    let has = |id: &str| config.enabled_extensions.iter().any(|ext| ext == id);

    let mut css = String::from(
        r#"/* Sourcetify Visual Customizer Studio (v0.4.0) */
@keyframes sourcetify-neon-pulse {
  0%, 100% { box-shadow: 0 0 8px color-mix(in srgb, var(--sourcetify-accent) 40%, transparent); }
  50% { box-shadow: 0 0 18px color-mix(in srgb, var(--sourcetify-accent) 85%, transparent); }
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
@keyframes sourcetify-saber-hum {
  0%, 100% { filter: drop-shadow(0 0 6px currentColor); opacity: 0.94; }
  50% { filter: drop-shadow(0 0 14px currentColor); opacity: 1; }
}
@keyframes sourcetify-hyperspace {
  0% { background-position: 0% 50%; }
  100% { background-position: 200% 50%; }
}
@keyframes sourcetify-glitch {
  0%, 92%, 100% { transform: translate3d(0, 0, 0); }
  94% { transform: translate3d(1px, 0, 0); }
  96% { transform: translate3d(-1px, 0, 0); }
}
"#,
    );

    // 1. Animated Play Bar Style (12 presets)
    match config.player_bar_style.as_str() {
        "neon-pulse" => {
            css.push_str(
                r#"
/* Play Bar: neon-pulse */
footer[data-testid="now-playing-bar"],
.Root__now-playing-bar,
.sourcetify-npb {
  border-top: 1px solid color-mix(in srgb, var(--sourcetify-accent) 45%, transparent) !important;
  box-shadow: 0 -4px 20px color-mix(in srgb, var(--sourcetify-accent) 16%, transparent) !important;
}
[data-testid="progress-bar"] > div > div,
.sourcetify-progress-fill {
  background: var(--sourcetify-accent) !important;
  animation: sourcetify-neon-pulse 2.2s ease-in-out infinite !important;
}
"#,
            );
        }
        "spectrum-eq" => {
            css.push_str(
                r#"
/* Play Bar: spectrum-eq */
footer[data-testid="now-playing-bar"],
.sourcetify-npb {
  position: relative !important;
}
footer[data-testid="now-playing-bar"]::before,
.sourcetify-npb::before {
  content: "";
  position: absolute;
  left: 0;
  right: 0;
  top: 0;
  height: 2px;
  background: linear-gradient(90deg, transparent, var(--sourcetify-accent), #38bdf8, var(--sourcetify-accent), transparent);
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
.Root__now-playing-bar,
.sourcetify-npb {
  background: linear-gradient(
    115deg,
    var(--spice-player) 0%,
    color-mix(in srgb, var(--sourcetify-accent) 18%, var(--spice-player)) 50%,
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
[data-testid="now-playing-bar"] [data-testid="cover-art-container"],
.sourcetify-npb-cover,
.sourcetify-npb-cover img {
  border-radius: 9999px !important;
  border: 2px solid color-mix(in srgb, var(--sourcetify-accent) 65%, transparent) !important;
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
.Root__now-playing-bar,
.sourcetify-npb {
  margin: 0 12px 10px 12px !important;
  border-radius: 18px !important;
  border: 1px solid var(--sourcetify-border) !important;
  box-shadow: 0 12px 32px rgba(0, 0, 0, 0.45) !important;
}
"#,
            );
        }
        "lightsaber-jedi" => {
            css.push_str(
                r#"
/* Play Bar: lightsaber-jedi */
[data-testid="progress-bar"],
.sourcetify-progress-track {
  color: #34f59a !important;
}
[data-testid="progress-bar"] > div > div,
.sourcetify-progress-fill {
  background: linear-gradient(90deg, #10b981, #a7f3d0 85%, #ffffff) !important;
  box-shadow: 0 0 12px #34f59a, 0 0 24px rgba(52, 245, 154, 0.55) !important;
  animation: sourcetify-saber-hum 1.8s ease-in-out infinite !important;
}
[data-testid="progress-bar-handle"],
.sourcetify-progress-handle {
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
/* Play Bar: lightsaber-sith */
[data-testid="progress-bar"],
.sourcetify-progress-track {
  color: #ff2a3c !important;
}
[data-testid="progress-bar"] > div > div,
.sourcetify-progress-fill {
  background: linear-gradient(90deg, #991b1b, #ff2a3c 85%, #ffd6da) !important;
  box-shadow: 0 0 14px #ff2a3c, 0 0 26px rgba(255, 42, 60, 0.6) !important;
  animation: sourcetify-saber-hum 1.5s ease-in-out infinite !important;
}
[data-testid="progress-bar-handle"],
.sourcetify-progress-handle {
  background: #18181b !important;
  border: 2px solid #ef4444 !important;
  border-radius: 3px !important;
}
"#,
            );
        }
        "hyperspace-jump" => {
            css.push_str(
                r#"
/* Play Bar: hyperspace-jump */
footer[data-testid="now-playing-bar"],
.sourcetify-npb {
  background: repeating-linear-gradient(
    90deg,
    rgba(255, 255, 255, 0.04) 0px,
    rgba(125, 211, 252, 0.14) 2px,
    transparent 2px,
    transparent 38px
  ), var(--spice-player) !important;
  background-size: 200% 100% !important;
  animation: sourcetify-hyperspace 6s linear infinite !important;
}
"#,
            );
        }
        "cyberpunk-glitch" => {
            css.push_str(
                r#"
/* Play Bar: cyberpunk-glitch */
footer[data-testid="now-playing-bar"],
.sourcetify-npb {
  border-top: 2px solid #fcee0a !important;
  box-shadow: 0 -2px 16px rgba(0, 240, 255, 0.25) !important;
}
[data-testid="progress-bar"] > div > div,
.sourcetify-progress-fill {
  background: linear-gradient(90deg, #00f0ff, #fcee0a, #ff0055) !important;
  animation: sourcetify-glitch 3.5s steps(1, end) infinite !important;
}
"#,
            );
        }
        "synthwave-outrun" => {
            css.push_str(
                r#"
/* Play Bar: synthwave-outrun */
footer[data-testid="now-playing-bar"],
.sourcetify-npb {
  background: linear-gradient(90deg, rgba(255, 42, 133, 0.16), rgba(56, 189, 248, 0.14), var(--spice-player)) !important;
  border-top: 1px solid rgba(255, 42, 133, 0.55) !important;
}
[data-testid="progress-bar"] > div > div,
.sourcetify-progress-fill {
  background: linear-gradient(90deg, #ff2a85, #f59e0b, #38bdf8) !important;
}
"#,
            );
        }
        "arcade-8bit" => {
            css.push_str(
                r#"
/* Play Bar: arcade-8bit */
footer[data-testid="now-playing-bar"],
.sourcetify-npb {
  border-top: 2px dashed var(--sourcetify-accent) !important;
}
[data-testid="progress-bar"] > div > div,
.sourcetify-progress-fill {
  border-radius: 0px !important;
  background: repeating-linear-gradient(
    90deg,
    var(--sourcetify-accent) 0px,
    var(--sourcetify-accent) 8px,
    transparent 8px,
    transparent 11px
  ) !important;
}
"#,
            );
        }
        _ => {}
    }

    // 2. Button Style (7 presets)
    match config.button_style.as_str() {
        "pill-glow" => {
            css.push_str(
                r#"
/* Buttons: pill-glow */
button[data-testid="control-button-playpause"],
button[data-testid="play-button"],
.sourcetify-play-btn,
.Button-sc-qlcn5g-0 {
  border-radius: 9999px !important;
  transition: transform 120ms cubic-bezier(0.22, 1, 0.36, 1), box-shadow 150ms ease !important;
}
button[data-testid="control-button-playpause"]:hover,
button[data-testid="play-button"]:hover,
.sourcetify-play-btn:hover {
  transform: scale(1.06) !important;
  box-shadow: 0 0 20px color-mix(in srgb, var(--sourcetify-accent) 65%, transparent) !important;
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
.sourcetify-play-btn,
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
.sourcetify-play-btn,
.Button-sc-qlcn5g-0 {
  border-radius: 6px !important;
  background: transparent !important;
  color: var(--sourcetify-accent) !important;
  border: 1px solid var(--sourcetify-accent) !important;
}
button[data-testid="control-button-playpause"]:hover,
button[data-testid="play-button"]:hover,
.sourcetify-play-btn:hover {
  background: var(--sourcetify-accent) !important;
  color: var(--sourcetify-on-accent) !important;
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
.sourcetify-play-btn,
.Button-sc-qlcn5g-0 {
  border-radius: 12px !important;
  box-shadow: 0 4px 0 color-mix(in srgb, var(--sourcetify-accent) 45%, #000000) !important;
  transition: transform 80ms ease, box-shadow 80ms ease !important;
}
button[data-testid="control-button-playpause"]:active,
button[data-testid="play-button"]:active,
.sourcetify-play-btn:active {
  transform: translateY(2px) !important;
  box-shadow: 0 1px 0 color-mix(in srgb, var(--sourcetify-accent) 45%, #000000) !important;
}
"#,
            );
        }
        "cyber-chamfer" => {
            css.push_str(
                r#"
/* Buttons: cyber-chamfer */
button[data-testid="control-button-playpause"],
button[data-testid="play-button"],
.sourcetify-play-btn,
.Button-sc-qlcn5g-0 {
  border-radius: 2px !important;
  clip-path: polygon(8px 0%, 100% 0%, 100% calc(100% - 8px), calc(100% - 8px) 100%, 0% 100%, 0% 8px) !important;
}
"#,
            );
        }
        "retro-arcade" => {
            css.push_str(
                r#"
/* Buttons: retro-arcade */
button[data-testid="control-button-playpause"],
button[data-testid="play-button"],
.sourcetify-play-btn,
.Button-sc-qlcn5g-0 {
  border-radius: 0px !important;
  border: 2px solid var(--text-base) !important;
  box-shadow: 3px 3px 0px #000000 !important;
}
"#,
            );
        }
        _ => {}
    }

    // 3. Profile Banner (embedded CSP-immune /sourcetify/custom-banner.<ext> first, else preset gradient)
    let banner_bg = if let Some(local_path) = embedded_banner_path {
        Some(format!(
            "linear-gradient(180deg, rgba(0,0,0,0.18) 0%, rgba(0,0,0,0.38) 58%, var(--spice-main, #000000) 100%), url(\"{local_path}\") center 25% / cover no-repeat"
        ))
    } else if let Some(safe_url) = sanitize_banner_url(config.profile_banner_url.as_deref()) {
        Some(format!(
            "linear-gradient(180deg, rgba(0,0,0,0.18) 0%, rgba(0,0,0,0.38) 58%, var(--spice-main, #000000) 100%), url(\"{safe_url}\") center 25% / cover no-repeat"
        ))
    } else {
        match config.profile_banner_preset.as_str() {
            "emerald-aurora" => Some(format!(
                "radial-gradient(circle at 18% 20%, color-mix(in srgb, var(--sourcetify-accent) 44%, transparent), transparent 55%), linear-gradient(135deg, {}, {})",
                v.surface, v.canvas
            )),
            "cyber-grid" => Some(
                "linear-gradient(rgba(127,227,196,0.10) 1px, transparent 1px) 0 0 / 24px 24px, linear-gradient(90deg, rgba(127,227,196,0.10) 1px, transparent 1px) 0 0 / 24px 24px, linear-gradient(135deg, #04100d, #0a0a0a)".into(),
            ),
            "midnight-cosmos" => Some(
                "radial-gradient(circle at 75% 25%, rgba(167,139,250,0.42), transparent 55%), linear-gradient(135deg, #090914, #14142b)".into(),
            ),
            "sunset-horizon" => Some(
                "radial-gradient(circle at 25% 20%, rgba(245,158,11,0.42), transparent 55%), linear-gradient(135deg, #1a100c, #281318)".into(),
            ),
            "nordic-mist" => Some(
                "radial-gradient(circle at 70% 25%, rgba(136,192,208,0.38), transparent 55%), linear-gradient(135deg, #181c24, #232934)".into(),
            ),
            "star-wars-hyperspace" => Some(
                "radial-gradient(circle at 50% 45%, rgba(186,230,253,0.42), transparent 45%), repeating-radial-gradient(circle at 50% 45%, rgba(255,255,255,0.12) 0 1px, transparent 1px 16px), linear-gradient(135deg, #02040a, #091326)".into(),
            ),
            "tatooine-twin-suns" => Some(
                "radial-gradient(circle at 68% 34%, rgba(253,224,71,0.58), transparent 18%), radial-gradient(circle at 54% 46%, rgba(249,115,22,0.52), transparent 22%), linear-gradient(180deg, #271522 0%, #5c231c 62%, #1d120c 100%)".into(),
            ),
            "cyberpunk-nightcity" => Some(
                "radial-gradient(circle at 22% 24%, rgba(252,238,10,0.38), transparent 45%), radial-gradient(circle at 80% 30%, rgba(0,240,255,0.34), transparent 50%), linear-gradient(135deg, #0b0c14, #1c1030)".into(),
            ),
            "sakura-zen" => Some(
                "radial-gradient(circle at 72% 28%, rgba(244,114,182,0.40), transparent 50%), radial-gradient(circle at 20% 30%, rgba(251,207,232,0.22), transparent 45%), linear-gradient(135deg, #191322, #2b182c)".into(),
            ),
            _ => None,
        }
    };

    if let Some(bg) = banner_bg {
        css.push_str(&format!(
            r#"
/* Profile Banner (Spotify v1.3.13 entity-header safe) */
.sourcetify-profile-banner,
[data-testid="profile-header"] .main-entityHeader-background {{
  position: relative !important;
  overflow: hidden !important;
  min-height: 260px !important;
  padding-top: 28px !important;
  padding-bottom: 24px !important;
  background: {bg} !important;
  background-image: {bg} !important;
  background-size: cover !important;
  background-position: center 25% !important;
  background-repeat: no-repeat !important;
  border-radius: 8px 8px 0 0 !important;
}}
/* Clear Spotify v1.3.13 opaque extracted-color layers that cover the banner */
.sourcetify-profile-banner > .uP1rcUSIWCFaOZaoH0ZG,
.sourcetify-profile-banner > .nfBy1HoO33kgPOyEc3WZ,
.sourcetify-profile-banner > .hbNOZbHD3bPL3OcHQWNn,
.sourcetify-profile-banner > [data-seamless-gradient],
.sourcetify-profile-banner > [class*="backgroundColor"],
.sourcetify-profile-banner > .main-entityHeader-backgroundColor,
.sourcetify-profile-banner > .main-entityHeader-overlay {{
  background: transparent !important;
  background-color: transparent !important;
  background-image: none !important;
  opacity: 0 !important;
  pointer-events: none !important;
}}
/* Keep hero avatar and text crisp above the banner */
.sourcetify-profile-banner > .contentSpacing,
.sourcetify-profile-banner > .MhpnBHXzzM8mn4zkWzg8 {{
  position: relative !important;
  z-index: 2 !important;
}}
.sourcetify-profile-banner [data-testid="user-image"] {{
  position: relative !important;
  z-index: 3 !important;
  opacity: 1 !important;
  visibility: visible !important;
  display: flex !important;
}}
.sourcetify-profile-banner [data-testid="user-image"] img {{
  opacity: 1 !important;
  visibility: visible !important;
}}
.sourcetify-profile-banner h1,
.sourcetify-profile-banner span,
.sourcetify-profile-banner p {{
  text-shadow: 0 2px 14px rgba(0, 0, 0, 0.72) !important;
}}
/* Remove Spotify's mismatched olive/extracted-color 232px fade below the profile banner */
.sourcetify-profile-page .IfBZ5VdI_2nwDMl4H6Yh,
.sourcetify-profile-page .r8bczAWCEgb9_L0iyIcc,
.sourcetify-profile-page .main-actionBarBackground-background {{
  background: transparent !important;
  background-color: transparent !important;
  background-image: none !important;
}}
"#
        ));
    }

    // 4. PFP Avatar Frame (10 presets)
    match config.pfp_frame_style.as_str() {
        "emerald-ring" => {
            css.push_str(
                r#"
/* PFP Frame: emerald-ring */
.sourcetify-pfp-avatar,
[data-testid="user-widget-avatar"],
.main-avatar-avatar,
[data-testid="user-widget-link"] img {
  border-radius: 9999px !important;
  outline: 2px solid var(--sourcetify-accent) !important;
  outline-offset: 2px !important;
  box-shadow: 0 0 12px color-mix(in srgb, var(--sourcetify-accent) 45%, transparent) !important;
}
"#,
            );
        }
        "neon-rotate" => {
            css.push_str(
                r#"
/* PFP Frame: neon-rotate */
.sourcetify-pfp-avatar,
[data-testid="user-widget-link"],
[data-testid="user-widget-avatar"] {
  position: relative !important;
  border-radius: 9999px !important;
  outline: 2px solid var(--sourcetify-accent) !important;
  outline-offset: 2px !important;
  box-shadow: 0 0 14px color-mix(in srgb, var(--sourcetify-accent) 55%, transparent) !important;
}
[data-testid="user-widget-link"]::after,
[data-testid="user-image"]::after {
  content: "";
  position: absolute;
  inset: -4px;
  border-radius: 9999px;
  border: 2px dashed color-mix(in srgb, var(--sourcetify-accent) 75%, transparent);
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
.sourcetify-pfp-avatar,
[data-testid="user-widget-avatar"],
.main-avatar-avatar,
[data-testid="user-widget-link"] img {
  border-radius: 9999px !important;
  outline: 2px solid #f2c477 !important;
  outline-offset: 2px !important;
  box-shadow: 0 0 14px rgba(242, 196, 119, 0.55) !important;
}
"#,
            );
        }
        "holo-prism" => {
            css.push_str(
                r#"
/* PFP Frame: holo-prism */
.sourcetify-pfp-avatar,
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
.sourcetify-pfp-avatar,
[data-testid="user-widget-avatar"],
.main-avatar-avatar,
[data-testid="user-widget-link"] img {
  border-radius: 8px !important;
  outline: 2px solid var(--sourcetify-accent) !important;
  outline-offset: 1px !important;
}
"#,
            );
        }
        "saber-duel" => {
            css.push_str(
                r#"
/* PFP Frame: saber-duel */
.sourcetify-pfp-avatar,
[data-testid="user-widget-avatar"],
[data-testid="user-widget-link"] img {
  border-radius: 9999px !important;
  outline: 2px solid #38bdf8 !important;
  outline-offset: 2px !important;
  box-shadow: -4px 0 14px rgba(56, 189, 248, 0.6), 4px 0 14px rgba(255, 42, 60, 0.6) !important;
}
"#,
            );
        }
        "beskar-steel" => {
            css.push_str(
                r#"
/* PFP Frame: beskar-steel */
.sourcetify-pfp-avatar,
[data-testid="user-widget-avatar"],
[data-testid="user-widget-link"] img {
  border-radius: 9999px !important;
  outline: 3px solid #cbd5e1 !important;
  outline-offset: 1px !important;
  box-shadow: 0 0 12px rgba(203, 213, 225, 0.45) !important;
}
"#,
            );
        }
        "cyber-hud" => {
            css.push_str(
                r#"
/* PFP Frame: cyber-hud */
.sourcetify-pfp-avatar,
[data-testid="user-widget-avatar"],
[data-testid="user-widget-link"] img {
  border-radius: 6px !important;
  outline: 2px dashed #fcee0a !important;
  outline-offset: 2px !important;
  box-shadow: 0 0 14px rgba(0, 240, 255, 0.45) !important;
}
"#,
            );
        }
        "sakura-halo" => {
            css.push_str(
                r#"
/* PFP Frame: sakura-halo */
.sourcetify-pfp-avatar,
[data-testid="user-widget-avatar"],
[data-testid="user-widget-link"] img {
  border-radius: 9999px !important;
  outline: 2px solid #f472b6 !important;
  outline-offset: 2px !important;
  box-shadow: 0 0 16px rgba(244, 114, 182, 0.55) !important;
}
"#,
            );
        }
        _ => {}
    }

    // 5. v0.3.0 / v0.4.0 CSS Extensions
    if has("animated-cover-glow") {
        css.push_str(
            r#"
/* Extension: animated-cover-glow */
[data-testid="now-playing-widget"] [data-testid="cover-art-image"],
.sourcetify-npb-cover {
  box-shadow: 0 0 22px color-mix(in srgb, var(--sourcetify-accent) 45%, transparent) !important;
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
  background: color-mix(in srgb, var(--sourcetify-accent) 14%, transparent);
  margin-left: 8px;
}
.sourcetify-mini-eq span {
  width: 2px;
  height: 100%;
  border-radius: 2px;
  background: var(--sourcetify-accent);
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
[data-testid="playback-progressbar"]:hover [data-testid="progress-bar"],
.sourcetify-progress-track:hover {
  --progress-bar-height: 6px;
}
[data-testid="progress-bar-handle"],
.sourcetify-progress-handle {
  background: var(--sourcetify-accent) !important;
  box-shadow: 0 0 10px var(--sourcetify-accent) !important;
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

/// Generates `sourcetify/extensions.js` with default external banner URL handling.
#[must_use]
pub fn generate_extensions_js(config: &PatcherConfig) -> String {
    generate_extensions_js_with_plugins(config, None, &[])
}

/// Generates `sourcetify/extensions.js` with an optional embedded banner path.
#[must_use]
pub fn generate_extensions_js_with_banner(
    config: &PatcherConfig,
    embedded_banner_path: Option<&str>,
) -> String {
    generate_extensions_js_with_plugins(config, embedded_banner_path, &[])
}

/// Generates `sourcetify/extensions.js` (v0.5.0) with:
/// - `<style id="sourcetify-runtime-override">` kept at the end of `document.head`
/// - Spotify 1.3.13 DOM tagger (`.sourcetify-npb`, `.sourcetify-progress-*`, `.sourcetify-npb-cover`,
///   `.sourcetify-play-btn`, `.sourcetify-profile-banner`, `.sourcetify-pfp-avatar`)
/// - `window.__sourcetifyApi` & `window.Sourcetify` Community SDK + isolated plugin IIFEs
#[must_use]
pub fn generate_extensions_js_with_plugins(
    config: &PatcherConfig,
    embedded_banner_path: Option<&str>,
    user_plugins: &[UserExtensionInfo],
) -> String {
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
    let user_exts_json = serde_json::to_string(&config.enabled_user_extensions)
        .unwrap_or_else(|_| String::from("[]"));

    let mut combined_css = generate_theme_css(&config.theme_id, &config.custom_css);
    combined_css.push('\n');
    combined_css.push_str(&generate_customization_css_with_banner(
        config,
        embedded_banner_path,
    ));
    combined_css.push('\n');
    combined_css.push_str(&generate_perf_css(
        &config.enabled_extensions,
        &config.motion_profile,
        config.reduced_motion,
    ));
    combined_css.push_str(&generate_user_extensions_css(user_plugins));
    let runtime_css_json =
        serde_json::to_string(&combined_css).unwrap_or_else(|_| String::from("\"\""));

    let mut plugin_blocks = String::new();
    for plugin in user_plugins {
        if plugin.js_code.trim().is_empty() {
            continue;
        }
        let id_json = serde_json::to_string(&plugin.id).unwrap_or_else(|_| String::from("\"\""));
        plugin_blocks.push_str(&format!(
            "\n  // Community Plugin: {id}\n  (function (Sourcetify) {{\n    const __pluginId = {id_json};\n    try {{\n{code}\n    }} catch (err) {{\n      console.error(\"[Sourcetify Plugin]\", __pluginId, err);\n    }}\n  }})(window.__sourcetifyApi);\n",
            id = plugin.id,
            id_json = id_json,
            code = plugin.js_code,
        ));
    }

    format!(
        r#"// Sourcetify Runtime Extensions & Community SDK (v0.5.2)
(function () {{
  "use strict";
  const RUNTIME_CSS = {runtime_css_json};
  const meta = {{
    version: "0.5.2",
    themeId: {theme:?},
    motionProfile: {motion:?},
    playerBarStyle: {play_bar:?},
    buttonStyle: {button_style:?},
    profileBannerPreset: {banner:?},
    pfpFrameStyle: {pfp:?},
    enabledExtensions: {exts_json},
    enabledUserExtensions: {user_exts_json},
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

    document.querySelectorAll('[data-testid="progress-bar"]').forEach((track) => {{
      track.classList.add("sourcetify-progress-track");
      const fill = track.querySelector('[data-testid="progress-bar-indicator"], .x-progressBar-fillColor, div > div');
      if (fill) fill.classList.add("sourcetify-progress-fill");
    }});
    document.querySelectorAll('[data-testid="progress-bar-handle"]').forEach((h) => {{
      h.classList.add("sourcetify-progress-handle");
    }});

    document.querySelectorAll('[data-testid="now-playing-bar"] [data-testid="cover-art-container"], [data-testid="now-playing-widget-v2"] img').forEach((cov) => {{
      cov.classList.add("sourcetify-npb-cover");
    }});

    document.querySelectorAll('[data-testid="control-button-playpause"], [data-testid="play-button"], button[aria-label="Play"], button[aria-label="Pause"]').forEach((btn) => {{
      btn.classList.add("sourcetify-play-btn");
    }});

    let profileBanner =
      Array.from(document.querySelectorAll('[data-testid="entity-header"]')).find((el) =>
        el.querySelector('[data-testid="user-image"], [data-testid="edit-image-button"]')
      ) || document.querySelector('[data-testid="profile-header"]');
    const profileAnchor =
      document.querySelector('[data-testid="user-image"]') ||
      document.querySelector('[data-testid="edit-image-button"]');
    if (!profileBanner && profileAnchor) {{
      let cur = profileAnchor.parentElement;
      while (cur && cur !== document.body && cur.tagName !== "SECTION" && cur.tagName !== "MAIN") {{
        const rect = cur.getBoundingClientRect();
        if (rect.height > 480 || cur.querySelector('section, [data-testid="grid-container"]')) {{
          break;
        }}
        if (rect.width >= 420 && rect.height >= 160) {{
          profileBanner = cur;
        }}
        cur = cur.parentElement;
      }}
    }}
    document.querySelectorAll(".sourcetify-profile-banner").forEach((el) => {{
      if (el !== profileBanner) el.classList.remove("sourcetify-profile-banner");
    }});
    const profilePage =
      profileBanner && profileBanner.parentElement && profileBanner.parentElement !== document.body && profileBanner.parentElement.tagName !== "MAIN"
        ? profileBanner.parentElement
        : null;
    document.querySelectorAll(".sourcetify-profile-page").forEach((el) => {{
      if (el !== profilePage) el.classList.remove("sourcetify-profile-page");
    }});
    if (profileBanner) {{
      profileBanner.classList.add("sourcetify-profile-banner");
      Array.from(profileBanner.children).forEach((child) => {{
        if (
          child.classList.contains("contentSpacing") ||
          child.classList.contains("MhpnBHXzzM8mn4zkWzg8") ||
          child.matches('[data-testid="user-image"], [data-testid="edit-image-button"], h1') ||
          child.querySelector('[data-testid="user-image"], [data-testid="edit-image-button"], h1')
        ) {{
          child.style.setProperty("position", "relative", "important");
          child.style.setProperty("z-index", "2", "important");
          return;
        }}
        child.style.setProperty("background", "transparent", "important");
        child.style.setProperty("background-color", "transparent", "important");
        child.style.setProperty("background-image", "none", "important");
        child.style.setProperty("opacity", "0", "important");
        child.style.setProperty("pointer-events", "none", "important");
      }});
    }}
    if (profilePage) {{
      profilePage.classList.add("sourcetify-profile-page");
      profilePage.querySelectorAll(".IfBZ5VdI_2nwDMl4H6Yh, .r8bczAWCEgb9_L0iyIcc, .main-actionBarBackground-background").forEach((bgEl) => {{
        bgEl.style.setProperty("background", "transparent", "important");
        bgEl.style.setProperty("background-color", "transparent", "important");
        bgEl.style.setProperty("background-image", "none", "important");
      }});
    }}

    document.querySelectorAll('[data-testid="edit-image-button"].sourcetify-pfp-avatar').forEach((btn) => {{
      btn.classList.remove("sourcetify-pfp-avatar");
    }});
    document.querySelectorAll('[data-testid="user-image"] > div.sourcetify-pfp-avatar').forEach((d) => {{
      if (d.querySelector("img")) d.classList.remove("sourcetify-pfp-avatar");
    }});
    document.querySelectorAll('[data-testid="user-widget-avatar"], [data-testid="user-widget-link"] img, [data-testid="user-image"] img, .main-avatar-avatar').forEach((av) => {{
      av.classList.add("sourcetify-pfp-avatar");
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
    version: "0.5.2",
    themeId: meta.themeId,
    config: meta,
    onDomChange,
    getCurrentTrack,
    addPlayerWidget,
    injectCss,
    showToast
  }});
  window.__sourcetifyApi = sdk;
  window.Sourcetify = sdk;

  const ensureDomHooks = () => {{
    ensureRuntimeStyle();
    tagSpotifyDom();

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
      const widget = document.querySelector('[data-testid="now-playing-widget"], [data-testid="now-playing-widget-v2"]');
      if (widget && !widget.querySelector(".sourcetify-mini-eq")) {{
        const eq = document.createElement("div");
        eq.className = "sourcetify-mini-eq";
        eq.setAttribute("aria-hidden", "true");
        eq.innerHTML = "<span></span><span></span><span></span><span></span>";
        widget.appendChild(eq);
      }}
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
      const current = getCurrentTrack();
      if (current && navigator.clipboard?.writeText) {{
        ev.preventDefault();
        const text = current.artist ? `${{current.title}} - ${{current.artist}}` : current.title;
        navigator.clipboard.writeText(text).then(() => showToast(`Copied: ${{text}}`)).catch(() => {{}});
      }}
    }}

    if ({immersive_fs} && ev.key === "F11") {{
      document.documentElement.classList.toggle("sourcetify-cinema-mode");
    }}
  }});
{plugin_blocks}
}})();
"#,
        runtime_css_json = runtime_css_json,
        theme = config.theme_id,
        motion = config.motion_profile,
        play_bar = config.player_bar_style,
        button_style = config.button_style,
        banner = config.profile_banner_preset,
        pfp = config.pfp_frame_style,
        exts_json = exts_json,
        user_exts_json = user_exts_json,
        dev_tools = dev_tools,
        clean_bloat = clean_bloat,
        power_shortcuts = power_shortcuts,
        mini_eq = mini_eq,
        copy_track = copy_track,
        hide_podcasts = hide_podcasts,
        immersive_fs = immersive_fs,
        plugin_blocks = plugin_blocks,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_encore_theme_css_for_all_14_themes_and_custom_css() {
        assert_eq!(ALL_THEMES.len(), 14);
        for theme in ALL_THEMES {
            let css = generate_theme_css(theme.id, ".custom-marker { opacity: 0.99; }");
            assert!(css.contains(theme.id));
            assert!(css.contains(".encore-dark-theme"));
            assert!(css.contains(".encore-bright-accent-set"));
            assert!(css.contains("--background-base:"));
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
        assert_eq!(ALL_PLAYER_BAR_STYLES.len(), 12);
        assert_eq!(ALL_BUTTON_STYLES.len(), 7);
        assert_eq!(ALL_PROFILE_BANNERS.len(), 10);
        assert_eq!(ALL_PFP_FRAMES.len(), 10);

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
                        assert!(custom_css.contains("@keyframes sourcetify-saber-hum"));
                        assert!(custom_css.contains("animated-cover-glow"));
                        assert!(custom_css.contains("mini-eq-visualizer"));
                        assert!(custom_css.contains("immersive-fullscreen"));
                    }
                }
            }
        }

        let embedded_cfg = PatcherConfig::default();
        let with_embedded = generate_customization_css_with_banner(
            &embedded_cfg,
            Some("/sourcetify/custom-banner.png"),
        );
        assert!(with_embedded.contains("url(\"/sourcetify/custom-banner.png\")"));
        assert!(with_embedded.contains(".sourcetify-profile-banner"));
    }

    #[test]
    fn generates_perf_css_and_extensions_js_for_v040() {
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
        assert!(js.contains("version: \"0.5.2\""));
        assert!(js.contains("window.__sourcetifyApi"));
        assert!(js.contains("window.Sourcetify = sdk"));
        assert!(js.contains("addPlayerWidget"));
        assert!(js.contains("getCurrentTrack"));
        assert!(js.contains("injectCss"));
        assert!(js.contains("showToast"));
        assert!(js.contains("sourcetify-runtime-override"));
        assert!(js.contains("sourcetify-npb"));
        assert!(js.contains("sourcetify-play-btn"));
        assert!(js.contains("sourcetify-profile-banner"));
        assert!(js.contains("sourcetify-pfp-avatar"));
        assert!(js.contains("sourcetify-mini-eq"));
        assert!(js.contains("sourcetify-cinema-mode"));
        assert!(js.contains("navigator.clipboard?.writeText"));
        assert!(js.contains("window.history.back()"));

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
        let plugin_js = generate_extensions_js_with_plugins(&cfg, None, &[plugin]);
        assert!(plugin_js.contains("const __pluginId = \"hello-plugin\";"));
        assert!(plugin_js.contains("Sourcetify.showToast('Hello');"));
        assert!(plugin_js.contains(".hello-plugin { color: red; }"));
        assert!(plugin_js.contains("catch (err)"));
    }

    #[test]
    fn profile_banner_tagger_excludes_full_section_and_tall_containers() {
        let js = generate_extensions_js(&PatcherConfig::default());
        assert!(js.contains("cur.tagName !== \"SECTION\""));
        assert!(js.contains("rect.height > 480"));
        assert!(js.contains("grid-container"));
        assert!(js.contains("[data-testid=\"entity-header\"]"));
        assert!(js.contains("sourcetify-profile-page"));
        assert!(js.contains("IfBZ5VdI_2nwDMl4H6Yh"));
        assert!(!js.contains("closest('section"));
        assert!(!js.contains("[data-testid=\"edit-image-button\"], .main-avatar-avatar"));

        let css = generate_customization_css_with_banner(
            &PatcherConfig::default(),
            Some("/sourcetify/custom-banner.png"),
        );
        assert!(css.contains("overflow: hidden !important;"));
        assert!(css.contains("var(--spice-main, #000000)"));
        assert!(css.contains(".uP1rcUSIWCFaOZaoH0ZG"));
        assert!(css.contains(".IfBZ5VdI_2nwDMl4H6Yh"));
        assert!(css.contains("[data-testid=\"user-image\"]"));
        assert!(!css.contains(".main-userWidget-box"));
    }
}
