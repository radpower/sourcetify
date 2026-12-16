export type ThemeId =
  | "noir-emerald"
  | "amoled-pitch"
  | "midnight-violet"
  | "nord-frost"
  | "sunset-ember"
  | "daylight-crisp";

export interface SpotifyPreviewVars {
  canvas: string;
  sidebar: string;
  surface: string;
  elevated: string;
  hover: string;
  border: string;
  fg: string;
  muted: string;
  faint: string;
  accent: string;
  accentHover: string;
  onAccent: string;
  heroGlow: string;
}

export interface ThemePreset {
  id: ThemeId;
  name: string;
  tagline: string;
  description: string;
  isLight: boolean;
  swatches: [string, string, string];
  previewVars: SpotifyPreviewVars;
}

export const THEME_PRESETS: readonly ThemePreset[] = [
  {
    id: "noir-emerald",
    name: "Noir Emerald",
    tagline: "Superino Obsidian",
    description:
      "True black studio canvas with crisp emerald-mint accents and hairline elevation.",
    isLight: false,
    swatches: ["#000000", "#171717", "#7fe3c4"],
    previewVars: {
      canvas: "#000000",
      sidebar: "#050505",
      surface: "#0a0a0a",
      elevated: "#171717",
      hover: "#1f1f1f",
      border: "rgba(255, 255, 255, 0.08)",
      fg: "#f4f4f4",
      muted: "#a3a3a3",
      faint: "#737373",
      accent: "#7fe3c4",
      accentHover: "#9bedd3",
      onAccent: "#04150f",
      heroGlow: "rgba(127, 227, 196, 0.16)",
    },
  },
  {
    id: "amoled-pitch",
    name: "AMOLED Pitch",
    tagline: "Zero-Glow OLED",
    description:
      "Pure #000000 pixel-off OLED backdrop paired with vibrant classic Spotify green.",
    isLight: false,
    swatches: ["#000000", "#121212", "#1ed760"],
    previewVars: {
      canvas: "#000000",
      sidebar: "#020202",
      surface: "#060606",
      elevated: "#121212",
      hover: "#1a1a1a",
      border: "rgba(255, 255, 255, 0.08)",
      fg: "#f8faf9",
      muted: "#a1a8a4",
      faint: "#6f7672",
      accent: "#1ed760",
      accentHover: "#3be477",
      onAccent: "#031509",
      heroGlow: "rgba(30, 215, 96, 0.16)",
    },
  },
  {
    id: "midnight-violet",
    name: "Midnight Violet",
    tagline: "Indigo & Lavender",
    description:
      "Deep nocturnal indigo-slate surfaces illuminated by electric violet highlights.",
    isLight: false,
    swatches: ["#05040b", "#1a1630", "#b79cff"],
    previewVars: {
      canvas: "#05040b",
      sidebar: "#0a0814",
      surface: "#100d1f",
      elevated: "#1a1630",
      hover: "#231e40",
      border: "rgba(214, 204, 255, 0.09)",
      fg: "#f4f2ff",
      muted: "#aca6c9",
      faint: "#777196",
      accent: "#b79cff",
      accentHover: "#cab5ff",
      onAccent: "#0d0720",
      heroGlow: "rgba(183, 156, 255, 0.18)",
    },
  },
  {
    id: "nord-frost",
    name: "Nord Frost",
    tagline: "Arctic Slate",
    description:
      "Calm arctic slate-blue layers accented by crisp glacial cyan and mint.",
    isLight: false,
    swatches: ["#070b10", "#1b2634", "#7cd8e6"],
    previewVars: {
      canvas: "#070b10",
      sidebar: "#0c121a",
      surface: "#121a24",
      elevated: "#1b2634",
      hover: "#223041",
      border: "rgba(216, 232, 248, 0.09)",
      fg: "#eef4fa",
      muted: "#9eb1c4",
      faint: "#6c8094",
      accent: "#7cd8e6",
      accentHover: "#9ae2ed",
      onAccent: "#04151a",
      heroGlow: "rgba(124, 216, 230, 0.16)",
    },
  },
  {
    id: "sunset-ember",
    name: "Sunset Ember",
    tagline: "Warm Charcoal",
    description:
      "Espresso charcoal panels paired with warm amber-coral energy and soft contrast.",
    isLight: false,
    swatches: ["#0a0605", "#241913", "#f4a46c"],
    previewVars: {
      canvas: "#0a0605",
      sidebar: "#110b08",
      surface: "#18100c",
      elevated: "#241913",
      hover: "#2f2119",
      border: "rgba(255, 224, 200, 0.09)",
      fg: "#faf2ec",
      muted: "#bfa99b",
      faint: "#867164",
      accent: "#f4a46c",
      accentHover: "#f7b98d",
      onAccent: "#1d0c04",
      heroGlow: "rgba(244, 164, 108, 0.17)",
    },
  },
  {
    id: "daylight-crisp",
    name: "Daylight Crisp",
    tagline: "Clean Light Mode",
    description:
      "High-contrast daylight slate typography over soft cool paper surfaces and deep emerald.",
    isLight: true,
    swatches: ["#ffffff", "#e3e7ec", "#0b8a5f"],
    previewVars: {
      canvas: "#f3f5f7",
      sidebar: "#eaedf0",
      surface: "#ffffff",
      elevated: "#e3e7ec",
      hover: "#d8dee5",
      border: "rgba(15, 23, 32, 0.10)",
      fg: "#0e141b",
      muted: "#4b5563",
      faint: "#6b7280",
      accent: "#0b8a5f",
      accentHover: "#0d9f6e",
      onAccent: "#ffffff",
      heroGlow: "rgba(11, 138, 95, 0.12)",
    },
  },
] as const;

export function getThemePreset(id: string): ThemePreset {
  return (
    THEME_PRESETS.find((preset) => preset.id === id) ?? THEME_PRESETS[0]
  );
}

export interface ProfileBannerVisual {
  id: string;
  label: string;
  backgroundImage: string;
  overlayTint: string;
}

export const PROFILE_BANNER_VISUALS: readonly ProfileBannerVisual[] = [
  {
    id: "none",
    label: "None",
    backgroundImage: "none",
    overlayTint: "transparent",
  },
  {
    id: "emerald-aurora",
    label: "Emerald Aurora",
    backgroundImage:
      "radial-gradient(circle at 18% 24%, rgba(127, 227, 196, 0.34), transparent 55%), radial-gradient(circle at 84% 72%, rgba(29, 185, 84, 0.28), transparent 52%), linear-gradient(135deg, rgba(16, 46, 36, 0.85), rgba(8, 12, 16, 0.92))",
    overlayTint: "rgba(127, 227, 196, 0.14)",
  },
  {
    id: "cyber-grid",
    label: "Cyber Grid",
    backgroundImage:
      "linear-gradient(rgba(124, 216, 230, 0.16) 1px, transparent 1px), linear-gradient(90deg, rgba(124, 216, 230, 0.16) 1px, transparent 1px), linear-gradient(135deg, rgba(14, 22, 36, 0.92), rgba(7, 11, 18, 0.96))",
    overlayTint: "rgba(124, 216, 230, 0.14)",
  },
  {
    id: "midnight-cosmos",
    label: "Midnight Cosmos",
    backgroundImage:
      "radial-gradient(circle at 22% 28%, rgba(183, 156, 255, 0.36), transparent 52%), radial-gradient(circle at 78% 26%, rgba(124, 216, 230, 0.24), transparent 48%), linear-gradient(135deg, rgba(22, 16, 46, 0.92), rgba(7, 5, 16, 0.95))",
    overlayTint: "rgba(183, 156, 255, 0.15)",
  },
  {
    id: "sunset-horizon",
    label: "Sunset Horizon",
    backgroundImage:
      "radial-gradient(circle at 25% 25%, rgba(244, 164, 108, 0.38), transparent 54%), radial-gradient(circle at 82% 76%, rgba(240, 106, 130, 0.28), transparent 50%), linear-gradient(135deg, rgba(44, 20, 14, 0.92), rgba(14, 8, 6, 0.95))",
    overlayTint: "rgba(244, 164, 108, 0.15)",
  },
  {
    id: "nordic-mist",
    label: "Nordic Mist",
    backgroundImage:
      "radial-gradient(circle at 18% 28%, rgba(134, 224, 190, 0.26), transparent 55%), radial-gradient(circle at 84% 70%, rgba(124, 216, 230, 0.26), transparent 52%), linear-gradient(135deg, rgba(20, 34, 46, 0.9), rgba(10, 16, 24, 0.95))",
    overlayTint: "rgba(134, 224, 190, 0.12)",
  },
] as const;

export function getProfileBannerVisual(id: string): ProfileBannerVisual {
  return (
    PROFILE_BANNER_VISUALS.find((banner) => banner.id === id) ??
    PROFILE_BANNER_VISUALS[1]
  );
}

/**
 * Validates a custom profile banner image URL strictly (`https://` only, no CSS-breaking chars).
 */
export function sanitizeBannerUrl(url?: string | null): string | null {
  if (!url) {
    return null;
  }
  const trimmed = url.trim();
  if (!trimmed.startsWith("https://") || trimmed.length > 512) {
    return null;
  }
  if (/["'();<>\s]/.test(trimmed)) {
    return null;
  }
  return trimmed;
}
