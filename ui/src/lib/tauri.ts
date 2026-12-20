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
  profile_banner_preset: string;
  profile_banner_url: string | null;
  pfp_frame_style: string;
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
  profile_banners: ElementStyleMeta[];
  pfp_frames: ElementStyleMeta[];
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
}

export interface PatchResult {
  detection: SpotifyDetection;
  backup_manifest: BackupManifest;
  patched_sha256: string;
  developer_mode_enabled: boolean;
  spotify_restarted?: boolean;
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
  app_version: "0.5.3",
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
    profile_banner_preset: "emerald-aurora",
    profile_banner_url: null,
    pfp_frame_style: "emerald-ring",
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
  catalog: {
    themes: [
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
          "Adds fast keyboard chords inside Spotify (J/K track jumps, / instant search focus, G+L liked songs).",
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
        name: "Now-Playing Spectrum Pill",
        category: "Player & FX",
        description:
          "Renders a lightweight animated 4-bar equalizer badge beside the active playing track.",
        impact_badge: "Player FX",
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
        category: "Visual 120Hz",
        description:
          "Adds a distraction-free F11 cinema toggle emphasizing artwork, title, and playback bar.",
        impact_badge: "Cinema View",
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
        name: "Stock Spotify",
        description: "Clean theme-colored playback bar without extra motion",
        badge: "Minimal",
      },
      {
        id: "neon-pulse",
        name: "Neon Pulse",
        description: "Pulsing accent progress rail with glowing hover thumb",
        badge: "Popular",
      },
      {
        id: "spectrum-eq",
        name: "Spectrum EQ",
        description: "Animated 5-bar equalizer pill synced to playing state",
        badge: "Animated",
      },
      {
        id: "aurora-sweep",
        name: "Aurora Sweep",
        description: "Flowing multi-stop gradient sweep across the bar top edge",
        badge: "GPU Gradient",
      },
      {
        id: "vinyl-spin",
        name: "Vinyl Spin",
        description: "Circular Now Playing cover art with smooth 120Hz spin",
        badge: "Classic",
      },
      {
        id: "glass-pill",
        name: "Floating Glass Pill",
        description:
          "Detached rounded capsule bar floating cleanly above the bottom edge",
        badge: "Floating",
      },
      {
        id: "lightsaber-jedi",
        name: "Lightsaber Jedi",
        description:
          "Glowing emerald-kyber plasma seek blade with metallic hilt handle",
        badge: "Star Wars",
      },
      {
        id: "lightsaber-sith",
        name: "Lightsaber Sith",
        description:
          "Crackling crimson-kyber Sith blade seek rail with obsidian hilt grip",
        badge: "Star Wars",
      },
      {
        id: "hyperspace-jump",
        name: "Hyperspace Jump",
        description:
          "Starfield streak acceleration across the bottom player deck",
        badge: "Star Wars",
      },
      {
        id: "cyberpunk-glitch",
        name: "Cyberpunk Glitch",
        description:
          "Night City neon cyan/magenta scanline pulse and cyber seek rail",
        badge: "Cyberpunk",
      },
      {
        id: "synthwave-outrun",
        name: "Synthwave Outrun",
        description:
          "80s sunset magenta-to-cyan horizon gradient along the player bar",
        badge: "Outrun",
      },
      {
        id: "arcade-8bit",
        name: "Arcade 8-Bit",
        description:
          "Crisp segmented pixel-step progress bar and chiptune border trim",
        badge: "Retro",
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
          "Full-pill action buttons with vibrant accent bloom on hover",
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
          "Crisp 1px bordered monochrome buttons that invert cleanly on hover",
        badge: "Editorial",
      },
      {
        id: "tactile-3d",
        name: "Tactile 3D Press",
        description:
          "Crisp bottom lip shadow with physical spring depress feedback",
        badge: "Tactile",
      },
      {
        id: "cyber-chamfer",
        name: "Cyber Chamfer",
        description:
          "45-degree chamfered futuristic polygon corners with neon rim",
        badge: "Cyberpunk",
      },
      {
        id: "retro-arcade",
        name: "Retro Arcade",
        description:
          "Sharp 0px pixel-bevel buttons with hard drop-shadow click feedback",
        badge: "Retro",
      },
    ],
    profile_banners: [
      {
        id: "none",
        name: "None (Clean)",
        description:
          "Use standard solid surface behind profile and library headers",
        badge: "Minimal",
      },
      {
        id: "emerald-aurora",
        name: "Emerald Aurora",
        description:
          "Rich obsidian-to-emerald radial aurora sweep for profile & user headers",
        badge: "Default",
      },
      {
        id: "cyber-grid",
        name: "Cyber Grid",
        description:
          "Precision architectural grid overlay with subtle mint horizon glow",
        badge: "Grid",
      },
      {
        id: "midnight-cosmos",
        name: "Midnight Cosmos",
        description:
          "Deep indigo-violet nebula wash with crisp starlight contrast",
        badge: "Cosmos",
      },
      {
        id: "sunset-horizon",
        name: "Sunset Horizon",
        description:
          "Warm amber-to-coral gradient glow across the upper profile stage",
        badge: "Warm",
      },
      {
        id: "nordic-mist",
        name: "Nordic Mist",
        description:
          "Cool arctic slate and frost-cyan atmospheric header wash",
        badge: "Frost",
      },
      {
        id: "star-wars-hyperspace",
        name: "Star Wars Hyperspace",
        description:
          "Deep space starlight streaks converging toward hyperspace core",
        badge: "Star Wars",
      },
      {
        id: "tatooine-twin-suns",
        name: "Tatooine Twin Suns",
        description:
          "Twin amber-gold desert suns setting over warm dusk horizon dunes",
        badge: "Star Wars",
      },
      {
        id: "cyberpunk-nightcity",
        name: "Cyberpunk Night City",
        description:
          "Neon yellow & electric cyan synth skyline gradient across profile",
        badge: "Cyberpunk",
      },
      {
        id: "sakura-zen",
        name: "Sakura Zen",
        description: "Soft dusk plum sky with delicate rose-blossom glow",
        badge: "Anime",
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
        name: "Emerald Ring",
        description:
          "Crisp 2px #7fe3c4 accent ring with subtle soft outer glow",
        badge: "Default",
      },
      {
        id: "neon-rotate",
        name: "Neon Spin Ring",
        description:
          "Conic gradient ring rotating smoothly at 120Hz around your PFP",
        badge: "Animated",
      },
      {
        id: "gold-crown",
        name: "Gold Prestige",
        description:
          "Warm metallic gold border and prestige shine around the avatar",
        badge: "Prestige",
      },
      {
        id: "holo-prism",
        name: "Holo Prism",
        description: "Iridescent cyan-violet-mint prism rim that shifts gently",
        badge: "Holographic",
      },
      {
        id: "pixel-badge",
        name: "Studio Squircle",
        description:
          "Sharp 8px squircle avatar frame with high-contrast studio border",
        badge: "Studio",
      },
      {
        id: "saber-duel",
        name: "Saber Duel",
        description:
          "Dual Jedi blue & Sith crimson plasma aura framing the avatar",
        badge: "Star Wars",
      },
      {
        id: "beskar-steel",
        name: "Beskar Steel",
        description:
          "Brushed Mandalorian silver-titanium bevel with crisp inner rim",
        badge: "Mandalorian",
      },
      {
        id: "cyber-hud",
        name: "Cyber HUD",
        description:
          "Rotating cybernetic targeting reticle in neon yellow & cyan",
        badge: "Cyberpunk",
      },
      {
        id: "sakura-halo",
        name: "Sakura Halo",
        description: "Soft blossom-pink petal glow orbiting your profile avatar",
        badge: "Anime",
      },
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
