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

pub const ALL_EXTENSIONS: [ExtensionMeta; 7] = [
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

/// Generates `sourcetify/theme.css` injected into Spotify's `xpui.spa`.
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
    let exts_json =
        serde_json::to_string(&config.enabled_extensions).unwrap_or_else(|_| String::from("[]"));

    format!(
        r#"// Sourcetify Runtime Extensions (v0.2.0)
(function () {{
  "use strict";
  const meta = {{
    version: "0.2.0",
    themeId: {theme:?},
    motionProfile: {motion:?},
    enabledExtensions: {exts_json},
    devTools: {dev_tools}
  }};
  window.__sourcetify = meta;

  if ({clean_bloat}) {{
    const hideUpsells = () => {{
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
    }};
    const observer = new MutationObserver(hideUpsells);
    if (document.body) {{
      observer.observe(document.body, {{ childList: true, subtree: true }});
      hideUpsells();
    }} else {{
      window.addEventListener("DOMContentLoaded", () => {{
        observer.observe(document.body, {{ childList: true, subtree: true }});
        hideUpsells();
      }});
    }}
  }}

  if ({power_shortcuts}) {{
    window.addEventListener("keydown", (ev) => {{
      const target = ev.target;
      const isInput =
        target &&
        (target.tagName === "INPUT" ||
          target.tagName === "TEXTAREA" ||
          target.isContentEditable);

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
    }});
  }}
}})();
"#,
        theme = config.theme_id,
        motion = config.motion_profile,
        exts_json = exts_json,
        dev_tools = dev_tools,
        clean_bloat = clean_bloat,
        power_shortcuts = power_shortcuts,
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
    fn generates_perf_css_and_extensions_js_for_flags() {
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
        assert!(js.contains("window.__sourcetify"));
        assert!(js.contains("MutationObserver"));
        assert!(js.contains("window.history.back()"));
    }
}
