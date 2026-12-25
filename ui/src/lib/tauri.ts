import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";

export type SpotifyInstallStatus =
  | "FoundOfficial"
  | "MicrosoftStoreUnsupported"
  | "NotFound";

export type PatchStatus = "Stock" | "Patched" | "NeedsRepatch";

export interface SpotifyDetection {
  status: SpotifyInstallStatus;
  install_dir: string | null;
  prefs_path: string | null;
  xpui_spa_path: string | null;
  spotify_exe_path: string | null;
  version: string | null;
  xpui_sha256: string | null;
  patch_status: PatchStatus;
  store_package_path: string | null;
}

export interface CustomThemePalette {
  name: string;
  canvas: string;
  sidebar: string;
  surface: string;
  raised: string;
  text: string;
  subtext: string;
  accent: string;
  border: string;
  is_light: boolean;
}

export interface PatcherConfig {
  theme_id: string;
  sync_studio_theme: boolean;
  enabled_extensions: string[];
  enabled_user_extensions: string[];
  motion_profile: string;
  custom_css: string;
  custom_spotify_path: string | null;
  auto_repatch: boolean;
  auto_check_updates: boolean;
  fps_hud: boolean;
  reduced_motion: boolean;
  player_bar_style: string;
  button_style: string;
  pfp_frame_style: string;
  font_family: string;
  tracklist_density: string;
  custom_theme: CustomThemePalette | null;
  minimize_to_tray: boolean;
  audio_eq_bridge: boolean;
  debloat_flags: string[];
  auto_skip_keywords: string[];
  spotify_cache_limit_mb: number | null;
  spotify_hardware_acceleration: boolean | null;
  start_with_windows: boolean;
  global_hotkeys: boolean;
  low_ram_launch_flags: boolean;
  auto_trim_ram: boolean;
}

export interface RamTrimReport {
  trimmed_processes: number;
  ram_before_mb: number;
  ram_after_mb: number;
  freed_mb: number;
}

export interface SpotifyHealth {
  running: boolean;
  process_count: number;
  ram_mb: number;
  cache_bytes: number;
  storage_bytes: number;
  cache_limit_mb: number | null;
  hardware_acceleration: boolean | null;
}

export interface TrackPlay {
  title: string;
  artist: string;
  played_at_epoch_secs: number;
}

export interface ListeningStats {
  total_plays: number;
  plays_today: number;
  current_title: string | null;
  current_artist: string | null;
  top_artists: [string, number][];
  top_tracks: [string, number][];
  recent: TrackPlay[];
}

export interface MiniPlayerSnapshot {
  title: string | null;
  artist: string | null;
  bands: number[];
  bars24: number[];
  capturing: boolean;
}

export interface SavedProfile {
  id: string;
  name: string;
  created_at_epoch_secs: number;
  config: PatcherConfig;
}

export interface PluginDiagnostic {
  severity: "info" | "warning" | "error" | string;
  code: string;
  message: string;
}

export interface AudioBridgeStatus {
  enabled: boolean;
  running: boolean;
  port: number;
  connected_clients: number;
  capturing: boolean;
}

export interface BackupManifest {
  stock_xpui_sha256: string;
  patched_xpui_sha256: string | null;
  spotify_version: string | null;
  backed_up_at_epoch_secs: number;
  has_prefs_backup: boolean;
}

export interface ThemeMeta {
  id: string;
  name: string;
  description: string;
  is_light: boolean;
  swatches: [string, string, string];
}

export interface ExtensionMeta {
  id: string;
  name: string;
  category: string;
  description: string;
  impact_badge: string;
}

export interface MotionProfileMeta {
  id: string;
  name: string;
  description: string;
}

export interface ElementStyleMeta {
  id: string;
  name: string;
  description: string;
  badge: string;
}

export interface CatalogSnapshot {
  themes: ThemeMeta[];
  extensions: ExtensionMeta[];
  motion_profiles: MotionProfileMeta[];
  player_bar_styles: ElementStyleMeta[];
  button_styles: ElementStyleMeta[];
  pfp_frames: ElementStyleMeta[];
  font_families: ElementStyleMeta[];
  densities: ElementStyleMeta[];
  debloat_flags: ElementStyleMeta[];
}

export interface UserExtensionInfo {
  id: string;
  name: string;
  version: string;
  author: string;
  description: string;
  category: string;
  js_code: string;
  css_code: string;
  folder_path: string;
}

export interface SaveUserExtensionInput {
  id: string;
  name: string;
  version: string;
  author: string;
  description: string;
  js_code: string;
  css_code: string;
}

export interface SystemState {
  app_version: string;
  github_repo: string;
  config: PatcherConfig;
  detection: SpotifyDetection;
  backup: BackupManifest | null;
  catalog: CatalogSnapshot;
  user_extensions: UserExtensionInfo[];
  plugin_diagnostics: Record<string, PluginDiagnostic[]>;
}

export interface PatchResult {
  detection: SpotifyDetection;
  backup_manifest: BackupManifest;
  patched_sha256: string;
  developer_mode_enabled: boolean;
  spotify_restarted?: boolean;
  warnings?: string[];
}

export interface UpdateInfo {
  version: string;
  tag_name: string;
  title: string;
  release_notes: string;
  asset_name: string;
  download_url: string;
  asset_size_bytes: number;
  sha256: string | null;
  html_url: string;
}

export type UpdateStatus =
  | { kind: "idle" }
  | { kind: "checking" }
  | { kind: "up_to_date"; data: { checked_at_epoch_secs: number } }
  | { kind: "available"; data: UpdateInfo }
  | {
      kind: "downloading";
      data: { info: UpdateInfo; progress_percent: number };
    }
  | {
      kind: "ready_to_install";
      data: { info: UpdateInfo; installer_path: string };
    }
  | { kind: "error"; data: string };

export interface UpdateProgressPayload {
  version: string;
  asset_name: string;
  progress_percent: number;
}

export type StudioTab =
  | "dashboard"
  | "themes"
  | "customizer"
  | "extensions"
  | "motion"
  | "settings";

export type ToastLevel = "info" | "success" | "warning" | "error";

export interface ToastItem {
  id: number;
  level: ToastLevel;
  title: string;
  message: string;
}

export function isTauriRuntime(): boolean {
  return (
    typeof window !== "undefined" && "__TAURI_INTERNALS__" in window
  );
}

// ============================================================================
// Browser Preview Fallback State (when running `vite` outside Tauri)
// ============================================================================

const MOCK_STOCK_SHA =
  "a8c4f1e29d0b44f72d91f48e66c3187b9e0d41e2f7a1c0b8d9a3425c1f8a0012";
const MOCK_PATCHED_SHA =
  "f4e91c7b204a89d31e5b72089c4d1f23a6b8c0e49d1735a2b8f6e1047c3d9941";

let mockState: SystemState = {
  app_version: "0.8.0",
  github_repo: "radpower/sourcetify",
  config: {
    theme_id: "noir-emerald",
    sync_studio_theme: true,
    enabled_extensions: [
      "anti-lag-canvas",
      "gpu-120hz-motion",
      "clean-bloat",
      "power-shortcuts",
    ],
    enabled_user_extensions: [],
    motion_profile: "snappy-120hz",
    custom_css: "",
    custom_spotify_path: null,
    auto_repatch: true,
    auto_check_updates: true,
    fps_hud: false,
    reduced_motion: false,
    player_bar_style: "neon-pulse",
    button_style: "squircle-sharp",
    pfp_frame_style: "emerald-ring",
    font_family: "stock",
    tracklist_density: "default",
    custom_theme: null,
    minimize_to_tray: true,
    audio_eq_bridge: true,
    debloat_flags: [],
    auto_skip_keywords: [],
    spotify_cache_limit_mb: null,
    spotify_hardware_acceleration: null,
    start_with_windows: false,
    global_hotkeys: false,
    low_ram_launch_flags: false,
    auto_trim_ram: false,
  },
  detection: {
    status: "FoundOfficial",
    install_dir: "C:\\Users\\Preview\\AppData\\Roaming\\Spotify",
    prefs_path: "C:\\Users\\Preview\\AppData\\Roaming\\Spotify\\prefs",
    xpui_spa_path:
      "C:\\Users\\Preview\\AppData\\Roaming\\Spotify\\Apps\\xpui.spa",
    spotify_exe_path:
      "C:\\Users\\Preview\\AppData\\Roaming\\Spotify\\Spotify.exe",
    version: "1.2.56.502 (Preview)",
    xpui_sha256: MOCK_STOCK_SHA,
    patch_status: "Stock",
    store_package_path: null,
  },
  backup: null,
  user_extensions: [],
  plugin_diagnostics: {},
  catalog: {
    themes: [
      {
        id: "liquid-glass",
        name: "Liquid Glass",
        description:
          "Rustify-inspired frosted obsidian glass with specular borders and icy mint accents",
        is_light: false,
        swatches: ["#090b10", "#121621", "#8cebd0"],
      },
      {
        id: "noir-emerald",
        name: "Noir Emerald",
        description:
          "Superino obsidian canvas with vibrant #7fe3c4 emerald mint accents",
        is_light: false,
        swatches: ["#000000", "#0a0a0a", "#7fe3c4"],
      },
      {
        id: "amoled-pitch",
        name: "AMOLED Pitch",
        description:
          "True #000000 OLED black surfaces with crisp Spotify green controls",
        is_light: false,
        swatches: ["#000000", "#080808", "#1ed760"],
      },
      {
        id: "midnight-violet",
        name: "Midnight Violet",
        description:
          "Deep indigo-slate surfaces with electric violet & mint highlights",
        is_light: false,
        swatches: ["#090914", "#121226", "#a78bfa"],
      },
      {
        id: "nord-frost",
        name: "Nord Frost",
        description: "Arctic slate-blue palette with crisp frost cyan accents",
        is_light: false,
        swatches: ["#181c24", "#232934", "#88c0d0"],
      },
      {
        id: "sunset-ember",
        name: "Sunset Ember",
        description:
          "Warm charcoal canvas with glowing amber & coral accents",
        is_light: false,
        swatches: ["#120e0c", "#1d1613", "#f59e0b"],
      },
      {
        id: "daylight-crisp",
        name: "Daylight Crisp",
        description: "Clean high-contrast light mode with deep emerald accents",
        is_light: true,
        swatches: ["#f5f6f8", "#ffffff", "#0d9468"],
      },
      {
        id: "spotify-classic",
        name: "Spotify Classic",
        description:
          "Refined Spotify dark charcoal palette with signature #1db954 green",
        is_light: false,
        swatches: ["#121212", "#181818", "#1db954"],
      },
      {
        id: "catppuccin-mocha",
        name: "Catppuccin Mocha",
        description: "Soothing pastel-on-espresso palette with Mauve accents",
        is_light: false,
        swatches: ["#1e1e2e", "#181825", "#cba6f7"],
      },
      {
        id: "dracula-night",
        name: "Dracula Night",
        description:
          "Iconic dark slate-purple palette with vibrant Dracula violet",
        is_light: false,
        swatches: ["#282a36", "#21222c", "#bd93f9"],
      },
      {
        id: "tokyo-night",
        name: "Tokyo Night",
        description:
          "Neon-lit Tokyo midnight indigo with electric cobalt blue accents",
        is_light: false,
        swatches: ["#1a1b26", "#16161e", "#7aa2f7"],
      },
      {
        id: "rose-pine",
        name: "Rosé Pine",
        description:
          "Poetic twilight plum surfaces with warm rose-gold accents",
        is_light: false,
        swatches: ["#191724", "#1f1d2e", "#ebbcba"],
      },
      {
        id: "gruvbox-warm",
        name: "Gruvbox Warm",
        description:
          "Retro earthy espresso canvas with warm goldenrod yellow accents",
        is_light: false,
        swatches: ["#282828", "#1d2021", "#fabd2f"],
      },
      {
        id: "cyberpunk-2077",
        name: "Cyberpunk 2077",
        description:
          "Night City high-contrast dark chrome with cyber yellow #fcee0a",
        is_light: false,
        swatches: ["#0b0c14", "#131424", "#fcee0a"],
      },
      {
        id: "star-wars-sith",
        name: "Star Wars Sith",
        description:
          "Imperial obsidian darkness pierced by crimson Sith lightsaber red",
        is_light: false,
        swatches: ["#090608", "#14090d", "#ff2a3c"],
      },
    ],
    extensions: [
      {
        id: "anti-lag-canvas",
        name: "Anti-Lag Canvas Engine",
        category: "Anti-Lag",
        description:
          "Disables expensive Chromium backdrop blurs, heavy box-shadows, and SVG filters while promoting GPU scroll layers.",
        impact_badge: "High FPS Boost",
      },
      {
        id: "gpu-120hz-motion",
        name: "GPU 120Hz Motion",
        category: "Visual 120Hz",
        description:
          "Upgrades Spotify hover, row, and progress-bar transitions to GPU-composited 120Hz cubic-bezier curves.",
        impact_badge: "120Hz Feel",
      },
      {
        id: "clean-bloat",
        name: "Clean Bloat & Upsells",
        category: "Clean UI",
        description:
          "Removes Explore Premium banners, upgrade pills, and distracting promotional overlays.",
        impact_badge: "Cleaner Layout",
      },
      {
        id: "compact-sidebar",
        name: "Compact Sidebar Density",
        category: "Clean UI",
        description:
          "Tightens library playlist rows and header spacing so more tracks stay visible without scrolling.",
        impact_badge: "More Content",
      },
      {
        id: "power-shortcuts",
        name: "Power Keyboard Shortcuts",
        category: "Power Tools",
        description:
          "Adds / quick-search focus and Alt+Left/Right history shortcuts inside Spotify Desktop.",
        impact_badge: "Zero-Mouse Nav",
      },
      {
        id: "lyrics-focus",
        name: "Cinema Lyrics Focus",
        category: "Visual 120Hz",
        description:
          "Enlarges active lyrics contrast and softens inactive lines for distraction-free sing-along clarity.",
        impact_badge: "Visual Polish",
      },
      {
        id: "dev-tools",
        name: "Spotify Developer Mode",
        category: "Power Tools",
        description:
          "Enables app.enable-developer-mode=true in Spotify prefs so Chromium DevTools are available via right-click.",
        impact_badge: "Inspector Ready",
      },
      {
        id: "animated-cover-glow",
        name: "Ambient Album Art Aura",
        category: "Player & FX",
        description:
          "Adds a soft theme-accent halo behind the Now Playing cover art with GPU-only opacity/scale.",
        impact_badge: "Visual FX",
      },
      {
        id: "mini-eq-visualizer",
        name: "Reactive Spectrum EQ",
        category: "Player & FX",
        description:
          "Live progressive audio spectrum resting above the playback seekbar, revealed as the track advances (WASAPI loopback FFT).",
        impact_badge: "Low Overhead",
      },
      {
        id: "sleek-progress-tooltip",
        name: "Precision Seek & Time Pill",
        category: "Player & FX",
        description:
          "Styles the playback seekbar thumb and elapsed time readout with crisp mono tabular emphasis.",
        impact_badge: "Player FX",
      },
      {
        id: "copy-track-shortcut",
        name: "Quick Copy Track (Ctrl+Shift+C)",
        category: "Power Tools",
        description:
          "Copies the currently playing track title and artist to clipboard with one keyboard chord.",
        impact_badge: "Zero-Mouse Nav",
      },
      {
        id: "hide-podcasts-audiobooks",
        name: "Music-Only Home Focus",
        category: "Clean UI",
        description:
          "Hides podcast and audiobook shelves on Spotify Home to keep focus strictly on music.",
        impact_badge: "Cleaner Layout",
      },
      {
        id: "oled-pure-black-cards",
        name: "Zero-Gradient Flat Cards",
        category: "Anti-Lag",
        description:
          "Flattens noisy card gradients into pure surface fills with 1px hairlines for OLED contrast & speed.",
        impact_badge: "OLED + FPS",
      },
      {
        id: "immersive-fullscreen",
        name: "Cinema Now-Playing Mode (F11)",
        category: "Player & FX",
        description:
          "Adds a distraction-free F11 cinema toggle emphasizing artwork, title, and playback bar.",
        impact_badge: "Low Overhead",
      },
      {
        id: "dynamic-cover-accent",
        name: "Dynamic Album-Art Accent",
        category: "Player & FX",
        description:
          "Extracts the dominant vibrant color from the current cover art and updates accent controls smoothly.",
        impact_badge: "Low Overhead",
      },
      {
        id: "ambient-now-playing",
        name: "Ambient Now-Playing Panel",
        category: "Visual 120Hz",
        description:
          "Projects a soft blurred backdrop of the current cover strictly inside the right Now Playing panel.",
        impact_badge: "Low Overhead",
      },
      {
        id: "volume-percent-scroll",
        name: "Volume % & Fine Scroll",
        category: "Power Tools",
        description:
          "Displays a crisp tabular percentage beside the volume slider with smooth wheel control on hover.",
        impact_badge: "Zero Overhead",
      },
      {
        id: "sleep-timer",
        name: "Player Sleep Timer",
        category: "Power Tools",
        description:
          "Adds a clean sleep timer button in the player bar (15/30/45/60m or end of current track).",
        impact_badge: "Zero Overhead",
      },
      {
        id: "zero-video-mode",
        name: "Zero-Video / Canvas Blocker",
        category: "Anti-Lag",
        description:
          "Pauses and hides looping Canvas videos and video-switch promos to cut GPU decode and RAM usage.",
        impact_badge: "High FPS Boost",
      },
      {
        id: "telemetry-blocker",
        name: "Telemetry & Analytics Blocker",
        category: "Anti-Lag",
        description:
          "Blocks background Spotify analytics/telemetry endpoints cleanly.",
        impact_badge: "Medium FPS Boost",
      },
      {
        id: "cinema-visualizer",
        name: "24-Band Cinema & Lyrics EQ",
        category: "Visual 120Hz",
        description:
          "Draws a minimal 24-band WASAPI FFT spectrum bar inside Lyrics and Cinema Mode (F11).",
        impact_badge: "Low Overhead",
      },
      {
        id: "command-palette",
        name: "Command Palette (Ctrl+K)",
        category: "Power Tools",
        description:
          "Raycast-style quick launcher inside Spotify for navigation, playback, and YouTube/Genius.",
        impact_badge: "Zero Overhead",
      },
      {
        id: "cover-art-zoom",
        name: "HD Cover Art Lightbox",
        category: "Player & FX",
        description:
          "Click the now-playing album cover to inspect high-resolution artwork in a clean lightbox.",
        impact_badge: "Zero Overhead",
      },
      {
        id: "ram-saver-engine",
        name: "Ultra-Light RAM Saver",
        category: "Anti-Lag",
        description:
          "Blocks Canvas/video/Sentry bloat, enables lazy cover decoding, virtualizes tracklist paint, and pauses animations when unfocused.",
        impact_badge: "Max RAM Drop",
      },
      {
        id: "ambient-window-bleed",
        name: "Ambient Window Color Bleed",
        category: "Visual 120Hz",
        description:
          "Casts a soft zero-blur radial color bleed from the active album cover across the main Spotify stage.",
        impact_badge: "Zero Blur Cost",
      },
      {
        id: "icon-only-sidebar",
        name: "Icon-Only Compact Rail",
        category: "Clean UI",
        description:
          "Collapses the left library sidebar into a Rustify-style sleek 72px icon rail to reclaim stage width and reduce repaints.",
        impact_badge: "Low Overhead",
      },
      {
        id: "rustify-lyrics",
        name: "Cinema Synced Lyrics",
        category: "Player & FX",
        description:
          "Centers synced lyrics with top/bottom gradient fade masks, dimmed inactive lines, and bright active emphasis.",
        impact_badge: "Low Overhead",
      },
      {
        id: "focus-cover-mode",
        name: "Focus Cover Stage (Alt+F)",
        category: "Player & FX",
        description:
          "Press Alt+F (or Ctrl+K) to toggle a minimalist centered HD album cover glass view above the playback dock.",
        impact_badge: "Low Overhead",
      },
    ],
    motion_profiles: [
      {
        id: "snappy-120hz",
        name: "Snappy 120Hz",
        description: "Crisp 110ms GPU cubic-bezier micro-transitions",
      },
      {
        id: "silky-spring",
        name: "Silky Spring",
        description: "Smooth 170ms overshoot spring feel",
      },
      {
        id: "instant",
        name: "Instant (Zero Motion)",
        description: "0ms instant transitions for minimal latency",
      },
    ],
    player_bar_styles: [
      {
        id: "stock",
        name: "Stock Clean",
        description: "Theme-matched player deck with zero extra keyframe motion",
        badge: "Minimal",
      },
      {
        id: "neon-pulse",
        name: "Ambient Glow",
        description:
          "Restrained breathing accent glow strictly along the played portion of the seekbar",
        badge: "Default",
      },
      {
        id: "spectrum-eq",
        name: "Audio Spectrum",
        description:
          "Live progressive audio spectrum rising above the played seekbar, driven by Windows WASAPI loopback",
        badge: "Reactive",
      },
      {
        id: "aurora-sweep",
        name: "Aurora Silk",
        description:
          "Ultra-subtle low-opacity gradient wash drifting slowly across the player deck",
        badge: "Ambient",
      },
      {
        id: "vinyl-spin",
        name: "Turntable Vinyl",
        description:
          "Circular album cover with smooth rotation that pauses cleanly on track pause",
        badge: "Motion",
      },
      {
        id: "glass-pill",
        name: "Floating Dock",
        description:
          "Elevated rounded inner player deck with hairline border (Grid-safe, zero clipping)",
        badge: "Studio",
      },
      {
        id: "lightsaber-jedi",
        name: "Kyber Emerald",
        description:
          "Crisp emerald-white plasma seekbar blade scoped strictly to played progress",
        badge: "Blade",
      },
      {
        id: "liquid-dock",
        name: "Liquid Glass Dock",
        description:
          "Floating translucent glass capsule dock with specular top rim and zero heavy blur",
        badge: "Liquid",
      },
      {
        id: "lightsaber-sith",
        name: "Kyber Crimson",
        description:
          "Restrained crimson plasma seekbar blade scoped strictly to played progress",
        badge: "Blade",
      },
    ],
    button_styles: [
      {
        id: "stock",
        name: "Stock Spotify",
        description:
          "Standard Spotify circular play buttons and default control radii",
        badge: "Default",
      },
      {
        id: "pill-glow",
        name: "Pill Glow",
        description:
          "Full-pill action buttons with subtle accent bloom on hover",
        badge: "Glow",
      },
      {
        id: "squircle-sharp",
        name: "Squircle Sharp",
        description:
          "Precision 10px superellipse squircles inspired by Superino Studio",
        badge: "Studio",
      },
      {
        id: "outline-editorial",
        name: "Outline Editorial",
        description:
          "Crisp 1px bordered buttons that invert cleanly on hover",
        badge: "Editorial",
      },
      {
        id: "tactile-3d",
        name: "Tactile Press",
        description:
          "Grounded bottom lip elevation with crisp spring depress feedback",
        badge: "Tactile",
      },
    ],
    pfp_frames: [
      {
        id: "none",
        name: "No Frame",
        description: "Clean circular avatar with zero extra ring or badge",
        badge: "Clean",
      },
      {
        id: "emerald-ring",
        name: "Accent Ring",
        description:
          "Crisp 2px theme-matched ring rendered cleanly on the avatar wrapper",
        badge: "Default",
      },
      {
        id: "neon-rotate",
        name: "Prism Orbit",
        description:
          "Smooth conic-gradient ring orbiting the avatar wrapper at 120Hz",
        badge: "Animated",
      },
      {
        id: "gold-crown",
        name: "Warm Gold",
        description:
          "Refined brushed gold gradient rim framing the profile avatar",
        badge: "Prestige",
      },
      {
        id: "holo-prism",
        name: "Iridescent Halo",
        description:
          "Subtle cyan-violet-mint iridescent ring rotating gently around the avatar",
        badge: "Halo",
      },
      {
        id: "saber-duel",
        name: "Dual Kyber",
        description:
          "Balanced emerald and crimson plasma ring orbiting the profile wrapper",
        badge: "Blade",
      },
    ],
    font_families: [
      {
        id: "stock",
        name: "Spotify Mix (Stock)",
        description: "Keep Spotify's native typography unchanged",
        badge: "Default",
      },
      {
        id: "inter",
        name: "Inter",
        description: "Clean geometric sans-serif tuned for dark-mode legibility",
        badge: "UI Sans",
      },
      {
        id: "geist",
        name: "Geist",
        description: "Precision studio typeface with crisp numeric alignment",
        badge: "Studio",
      },
      {
        id: "space-grotesk",
        name: "Space Grotesk",
        description: "Expressive architectural grotesk with bold headlines",
        badge: "Display",
      },
      {
        id: "jetbrains-mono",
        name: "JetBrains Mono",
        description: "Sharp developer monospace font with tabular timestamps",
        badge: "Mono",
      },
      {
        id: "system-ui",
        name: "System Native",
        description: "Native Windows Segoe UI Variable with zero overhead",
        badge: "Native",
      },
    ],
    densities: [
      {
        id: "compact",
        name: "Compact (40px)",
        description: "High-density track rows ideal for large playlists",
        badge: "Dense",
      },
      {
        id: "default",
        name: "Default (56px)",
        description: "Spotify's balanced native tracklist row spacing",
        badge: "Stock",
      },
      {
        id: "comfortable",
        name: "Comfortable (64px)",
        description: "Generous vertical breathing room and larger rhythm",
        badge: "Airy",
      },
    ],
    debloat_flags: [
      { id: "hide-switch-to-video", name: "Hide Switch to Video", description: "Removes music-video toggle buttons from Now Playing", badge: "NPV" },
      { id: "hide-merch-concerts", name: "Hide Merch & Concerts", description: "Removes merch shelves and concert promos", badge: "Clean" },
      { id: "hide-whats-new", name: "Hide What's New Bell", description: "Removes notification bell from the top bar", badge: "Topbar" },
      { id: "hide-friend-activity", name: "Hide Friend Activity", description: "Removes social activity button from the top bar", badge: "Topbar" },
      { id: "hide-install-app", name: "Hide Install / Explore Premium", description: "Removes upsell pills from the top bar", badge: "Topbar" },
      { id: "hide-about-artist", name: "Hide About the Artist", description: "Keeps Now Playing focused on art and lyrics", badge: "NPV" },
    ],
  },
};

function cloneMockState(): SystemState {
  return JSON.parse(JSON.stringify(mockState)) as SystemState;
}

// ============================================================================
// Typed IPC Commands
// ============================================================================

export async function getSystemState(): Promise<SystemState> {
  if (!isTauriRuntime()) {
    return cloneMockState();
  }
  return invoke<SystemState>("get_system_state");
}

export async function detectSpotify(
  customPath?: string | null,
): Promise<SpotifyDetection> {
  if (!isTauriRuntime()) {
    return cloneMockState().detection;
  }
  return invoke<SpotifyDetection>("detect_spotify", {
    customPath: customPath ?? null,
  });
}

export async function setCustomSpotifyPath(
  path?: string | null,
): Promise<SystemState> {
  if (!isTauriRuntime()) {
    mockState.config.custom_spotify_path = path?.trim() || null;
    return cloneMockState();
  }
  return invoke<SystemState>("set_custom_spotify_path", {
    path: path ?? null,
  });
}

export async function saveConfig(
  config: PatcherConfig,
): Promise<PatcherConfig> {
  if (!isTauriRuntime()) {
    mockState.config = { ...config };
    return { ...mockState.config };
  }
  return invoke<PatcherConfig>("save_config", { config });
}

export async function applyPatch(
  config?: PatcherConfig | null,
): Promise<PatchResult> {
  if (!isTauriRuntime()) {
    if (config) {
      mockState.config = { ...config };
    }
    const backup = {
      stock_xpui_sha256: MOCK_STOCK_SHA,
      patched_xpui_sha256: MOCK_PATCHED_SHA,
      spotify_version: mockState.detection.version,
      backed_up_at_epoch_secs: Math.floor(Date.now() / 1000),
      has_prefs_backup: true,
    };
    mockState.detection = {
      ...mockState.detection,
      xpui_sha256: MOCK_PATCHED_SHA,
      patch_status: "Patched",
    };
    mockState.backup = backup;
    return {
      detection: { ...mockState.detection },
      backup_manifest: backup,
      patched_sha256: MOCK_PATCHED_SHA,
      developer_mode_enabled:
        mockState.config.enabled_extensions.includes("dev-tools"),
      spotify_restarted: false,
    };
  }
  return invoke<PatchResult>("apply_patch", { config: config ?? null });
}

export async function restoreStock(): Promise<SystemState> {
  if (!isTauriRuntime()) {
    mockState.detection = {
      ...mockState.detection,
      xpui_sha256: MOCK_STOCK_SHA,
      patch_status: "Stock",
    };
    mockState.backup = null;
    return cloneMockState();
  }
  return invoke<SystemState>("restore_stock");
}

export async function launchSpotify(): Promise<void> {
  if (!isTauriRuntime()) {
    return;
  }
  return invoke<void>("launch_spotify");
}

export async function openExternalUrl(url: string): Promise<void> {
  if (!isTauriRuntime()) {
    window.open(url, "_blank", "noopener,noreferrer");
    return;
  }
  return invoke<void>("open_external_url", { url });
}

export async function checkForUpdates(): Promise<UpdateStatus> {
  if (!isTauriRuntime()) {
    return {
      kind: "up_to_date",
      data: { checked_at_epoch_secs: Math.floor(Date.now() / 1000) },
    };
  }
  return invoke<UpdateStatus>("check_for_updates");
}

export async function downloadUpdate(info: UpdateInfo): Promise<UpdateStatus> {
  if (!isTauriRuntime()) {
    return {
      kind: "ready_to_install",
      data: {
        info,
        installer_path: "Preview/Sourcetify-Setup.exe",
      },
    };
  }
  return invoke<UpdateStatus>("download_update", { info });
}

export async function installUpdate(installerPath: string): Promise<void> {
  if (!isTauriRuntime()) {
    return;
  }
  return invoke<void>("install_update", { installerPath });
}

export async function getAppVersion(): Promise<string> {
  if (!isTauriRuntime()) {
    return mockState.app_version;
  }
  return invoke<string>("get_app_version");
}

export async function listenUpdateProgress(
  handler: (payload: UpdateProgressPayload) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    return () => {};
  }
  return listen<UpdateProgressPayload>("update-progress", (event) => {
    handler(event.payload);
  });
}

// ============================================================================
// Community Extensions SDK IPC
// ============================================================================

function mockSlugifyId(raw: string): string {
  const cleaned = raw
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "")
    .slice(0, 48);
  return cleaned.length >= 2 ? cleaned : "custom-plugin";
}

function parseMockHeader(source: string, tag: string): string | null {
  const match = source.match(new RegExp(`^\\s*//\\s*@${tag}\\s+(.+)$`, "m"));
  return match?.[1]?.trim() || null;
}

export async function listUserExtensions(): Promise<UserExtensionInfo[]> {
  if (!isTauriRuntime()) {
    return cloneMockState().user_extensions;
  }
  return invoke<UserExtensionInfo[]>("list_user_extensions");
}

export async function saveUserExtension(
  input: SaveUserExtensionInput,
): Promise<SystemState> {
  if (!isTauriRuntime()) {
    const id = input.id.trim().toLowerCase();
    if (!/^[a-z0-9][a-z0-9-]{0,46}[a-z0-9]$/.test(id)) {
      throw new Error(
        "Extension ID must be 2-48 lowercase alphanumeric/hyphen characters.",
      );
    }
    const entry: UserExtensionInfo = {
      id,
      name: input.name.trim() || id,
      version: input.version.trim() || "1.0.0",
      author: input.author.trim() || "Community",
      description: input.description.trim(),
      category: "Community",
      js_code: input.js_code,
      css_code: input.css_code,
      folder_path: `C:\\Users\\Preview\\AppData\\Local\\Sourcetify\\extensions\\${id}`,
    };
    const idx = mockState.user_extensions.findIndex((p) => p.id === id);
    if (idx >= 0) {
      mockState.user_extensions[idx] = entry;
    } else {
      mockState.user_extensions = [...mockState.user_extensions, entry].sort(
        (a, b) => a.name.localeCompare(b.name),
      );
    }
    if (!mockState.config.enabled_user_extensions.includes(id)) {
      mockState.config.enabled_user_extensions = [
        ...mockState.config.enabled_user_extensions,
        id,
      ];
    }
    return cloneMockState();
  }
  return invoke<SystemState>("save_user_extension", { input });
}

export async function importUserExtension(
  fileName: string,
  bytes: number[],
): Promise<SystemState> {
  if (!isTauriRuntime()) {
    const lower = fileName.toLowerCase();
    if (!lower.endsWith(".js") && !lower.endsWith(".zip")) {
      throw new Error("Only .js and .zip extension files are supported.");
    }
    const text = lower.endsWith(".js")
      ? new TextDecoder().decode(new Uint8Array(bytes))
      : "";
    const stem = fileName.replace(/\.(js|zip)$/i, "");
    const id = mockSlugifyId(parseMockHeader(text, "id") ?? stem);
    return saveUserExtension({
      id,
      name: parseMockHeader(text, "name") ?? stem,
      version: parseMockHeader(text, "version") ?? "1.0.0",
      author: parseMockHeader(text, "author") ?? "Community",
      description:
        parseMockHeader(text, "description") ??
        (lower.endsWith(".zip")
          ? "Imported plugin bundle (preview)"
          : "Imported JS extension"),
      js_code: lower.endsWith(".js")
        ? text
        : "// Imported .zip bundle preview\n",
      css_code: "",
    });
  }
  return invoke<SystemState>("import_user_extension", { fileName, bytes });
}

export async function deleteUserExtension(id: string): Promise<SystemState> {
  if (!isTauriRuntime()) {
    mockState.user_extensions = mockState.user_extensions.filter(
      (p) => p.id !== id,
    );
    mockState.config.enabled_user_extensions =
      mockState.config.enabled_user_extensions.filter((x) => x !== id);
    return cloneMockState();
  }
  return invoke<SystemState>("delete_user_extension", { id });
}

export async function openUserExtensionsFolder(): Promise<void> {
  if (!isTauriRuntime()) {
    return;
  }
  return invoke<void>("open_user_extensions_folder");
}

// ============================================================================
// Saved Profiles, Config Import/Export, Audio EQ Bridge & Auto-Repatch Events
// ============================================================================

let mockProfiles: SavedProfile[] = [];

export async function listProfiles(): Promise<SavedProfile[]> {
  if (!isTauriRuntime()) {
    return JSON.parse(JSON.stringify(mockProfiles)) as SavedProfile[];
  }
  return invoke<SavedProfile[]>("list_profiles");
}

export async function saveProfile(
  name: string,
  config: PatcherConfig,
  existingId?: string | null,
): Promise<SavedProfile> {
  if (!isTauriRuntime()) {
    const id = existingId?.trim() || mockSlugifyId(name);
    const saved: SavedProfile = {
      id,
      name: name.trim() || id,
      created_at_epoch_secs: Math.floor(Date.now() / 1000),
      config: JSON.parse(JSON.stringify(config)) as PatcherConfig,
    };
    const idx = mockProfiles.findIndex((p) => p.id === id);
    if (idx >= 0) mockProfiles[idx] = saved;
    else mockProfiles.push(saved);
    return saved;
  }
  return invoke<SavedProfile>("save_profile", {
    name,
    config,
    existingId: existingId ?? null,
  });
}

export async function deleteProfile(id: string): Promise<boolean> {
  if (!isTauriRuntime()) {
    const before = mockProfiles.length;
    mockProfiles = mockProfiles.filter((p) => p.id !== id);
    return mockProfiles.length < before;
  }
  return invoke<boolean>("delete_profile", { id });
}

export async function exportConfigJson(config: PatcherConfig): Promise<string> {
  if (!isTauriRuntime()) {
    return JSON.stringify(config, null, 2);
  }
  return invoke<string>("export_config_json", { config });
}

export async function importConfigJson(json: string): Promise<PatcherConfig> {
  if (!isTauriRuntime()) {
    const parsed = JSON.parse(json) as Partial<PatcherConfig>;
    mockState.config = { ...mockState.config, ...parsed };
    return cloneMockState().config;
  }
  return invoke<PatcherConfig>("import_config_json", { json });
}

export async function getAudioBridgeStatus(): Promise<AudioBridgeStatus> {
  if (!isTauriRuntime()) {
    return {
      enabled: mockState.config.audio_eq_bridge,
      running: false,
      port: 42913,
      connected_clients: 0,
      capturing: false,
    };
  }
  return invoke<AudioBridgeStatus>("get_audio_bridge_status");
}

export async function listenAutoRepatched(
  handler: (payload: PatchResult) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    return () => {};
  }
  return listen<PatchResult>("auto-repatched", (event) => {
    handler(event.payload);
  });
}

// ============================================================================
// v0.7.0 Spotify Optimizer, Stats, Safe Mode, Bundle Backup & Mini-Player IPC
// ============================================================================

export async function getSpotifyHealth(): Promise<SpotifyHealth> {
  if (!isTauriRuntime()) {
    return {
      running: true,
      process_count: 6,
      ram_mb: 684,
      cache_bytes: 245 * 1024 * 1024,
      storage_bytes: 1120 * 1024 * 1024,
      cache_limit_mb: mockState.config.spotify_cache_limit_mb,
      hardware_acceleration: mockState.config.spotify_hardware_acceleration,
    };
  }
  return invoke<SpotifyHealth>("get_spotify_health");
}

export async function clearSpotifyCache(): Promise<number> {
  if (!isTauriRuntime()) return 1024 * 1024 * 420;
  return invoke<number>("clear_spotify_cache");
}

export async function restartSpotifyClean(): Promise<void> {
  if (!isTauriRuntime()) return;
  return invoke<void>("restart_spotify_clean");
}

export async function trimSpotifyRam(): Promise<RamTrimReport> {
  if (!isTauriRuntime()) {
    return {
      trimmed_processes: 6,
      ram_before_mb: 684,
      ram_after_mb: 298,
      freed_mb: 386,
    };
  }
  return invoke<RamTrimReport>("trim_spotify_ram");
}

export async function applyPatchSafeMode(): Promise<PatchResult> {
  if (!isTauriRuntime()) return applyPatch();
  return invoke<PatchResult>("apply_patch_safe_mode");
}

export async function exportBackupBundle(): Promise<number[]> {
  if (!isTauriRuntime()) return [];
  return invoke<number[]>("export_backup_bundle");
}

export async function importBackupBundle(bytes: number[]): Promise<SystemState> {
  if (!isTauriRuntime()) return cloneMockState();
  return invoke<SystemState>("import_backup_bundle", { bytes });
}

export async function getListeningStats(): Promise<ListeningStats> {
  if (!isTauriRuntime()) {
    return {
      total_plays: 0,
      plays_today: 0,
      current_title: null,
      current_artist: null,
      top_artists: [],
      top_tracks: [],
      recent: [],
    };
  }
  return invoke<ListeningStats>("get_listening_stats");
}

export async function clearListeningStats(): Promise<void> {
  if (!isTauriRuntime()) return;
  return invoke<void>("clear_listening_stats");
}

export async function toggleMiniPlayer(): Promise<boolean> {
  if (!isTauriRuntime()) return false;
  return invoke<boolean>("toggle_mini_player");
}

export async function getMiniPlayerSnapshot(): Promise<MiniPlayerSnapshot> {
  if (!isTauriRuntime()) {
    return {
      title: "Preview Track",
      artist: "Sourcetify Studio",
      bands: [0.3, 0.5, 0.4, 0.6, 0.2],
      bars24: new Array(24).fill(0.35),
      capturing: false,
    };
  }
  return invoke<MiniPlayerSnapshot>("get_mini_player_snapshot");
}

export async function mediaControl(
  action: "playpause" | "next" | "prev",
): Promise<void> {
  if (!isTauriRuntime()) return;
  return invoke<void>("media_control", { action });
}

// ============================================================================
// Window Controls (Tauri v2 safe wrappers)
// ============================================================================

export async function windowMinimize(): Promise<void> {
  if (!isTauriRuntime()) return;
  await getCurrentWindow().minimize();
}

export async function windowToggleMaximize(): Promise<boolean> {
  if (!isTauriRuntime()) return false;
  const win = getCurrentWindow();
  await win.toggleMaximize();
  return win.isMaximized();
}

export async function windowIsMaximized(): Promise<boolean> {
  if (!isTauriRuntime()) return false;
  return getCurrentWindow().isMaximized();
}

export async function windowClose(): Promise<void> {
  if (!isTauriRuntime()) return;
  await getCurrentWindow().close();
}
