export type ThemeId =
  | "liquid-glass"
  | "noir-emerald"
  | "amoled-pitch"
  | "midnight-violet"
  | "nord-frost"
  | "sunset-ember"
  | "daylight-crisp"
  | "spotify-classic"
  | "catppuccin-mocha"
  | "dracula-night"
  | "tokyo-night"
  | "rose-pine"
  | "gruvbox-warm"
  | "cyberpunk-2077"
  | "star-wars-sith";

export type ThemeCategory = "studio" | "classic" | "pop-culture";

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
  category: ThemeCategory;
  description: string;
  isLight: boolean;
  swatches: [string, string, string];
  previewVars: SpotifyPreviewVars;
}

export const THEME_PRESETS: readonly ThemePreset[] = [
  {
    id: "liquid-glass",
    name: "Liquid Glass",
    tagline: "Rustify Frosted",
    category: "studio",
    description:
      "Frosted obsidian glass surfaces with specular borders, icy mint accents, and floating dock aesthetic.",
    isLight: false,
    swatches: ["#090b10", "#121621", "#8cebd0"],
    previewVars: {
      canvas: "#090b10",
      sidebar: "#0c0f16",
      surface: "#121621",
      elevated: "#1a2030",
      hover: "#242c40",
      border: "rgba(255, 255, 255, 0.13)",
      fg: "#f5f7fb",
      muted: "#9aa4b8",
      faint: "#6a7488",
      accent: "#8cebd0",
      accentHover: "#aef2df",
      onAccent: "#051410",
      heroGlow: "rgba(140, 235, 208, 0.2)",
    },
  },
  {
    id: "noir-emerald",
    name: "Noir Emerald",
    tagline: "Superino Obsidian",
    category: "studio",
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
    category: "studio",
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
    category: "studio",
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
    category: "studio",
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
    category: "studio",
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
    category: "studio",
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
  {
    id: "spotify-classic",
    name: "Spotify Classic",
    tagline: "Signature Green",
    category: "classic",
    description:
      "Iconic #121212 charcoal Spotify canvas sharpened with #1db954 green controls.",
    isLight: false,
    swatches: ["#121212", "#1e1e1e", "#1db954"],
    previewVars: {
      canvas: "#0b0b0b",
      sidebar: "#101010",
      surface: "#121212",
      elevated: "#1e1e1e",
      hover: "#282828",
      border: "rgba(255, 255, 255, 0.09)",
      fg: "#ffffff",
      muted: "#b3b3b3",
      faint: "#7a7a7a",
      accent: "#1db954",
      accentHover: "#1ed760",
      onAccent: "#031509",
      heroGlow: "rgba(29, 185, 84, 0.18)",
    },
  },
  {
    id: "catppuccin-mocha",
    name: "Catppuccin Mocha",
    tagline: "Pastel Mauve",
    category: "classic",
    description:
      "Soothing dark mocha surfaces accented with pastel mauve and soft lavender ink.",
    isLight: false,
    swatches: ["#1e1e2e", "#313244", "#cba6f7"],
    previewVars: {
      canvas: "#11111b",
      sidebar: "#181825",
      surface: "#1e1e2e",
      elevated: "#313244",
      hover: "#3b3d52",
      border: "rgba(205, 214, 244, 0.10)",
      fg: "#cdd6f4",
      muted: "#a6adc8",
      faint: "#7f849c",
      accent: "#cba6f7",
      accentHover: "#d8bcf9",
      onAccent: "#11111b",
      heroGlow: "rgba(203, 166, 247, 0.18)",
    },
  },
  {
    id: "dracula-night",
    name: "Dracula Night",
    tagline: "Vampire Violet",
    category: "classic",
    description:
      "Classic Dracula twilight slate with vibrant violet and electric cyan highlights.",
    isLight: false,
    swatches: ["#282a36", "#383a4a", "#bd93f9"],
    previewVars: {
      canvas: "#191a21",
      sidebar: "#21222c",
      surface: "#282a36",
      elevated: "#383a4a",
      hover: "#44475a",
      border: "rgba(248, 248, 242, 0.10)",
      fg: "#f8f8f2",
      muted: "#b9bfd6",
      faint: "#7e85a6",
      accent: "#bd93f9",
      accentHover: "#cfaeff",
      onAccent: "#161522",
      heroGlow: "rgba(189, 147, 249, 0.18)",
    },
  },
  {
    id: "tokyo-night",
    name: "Tokyo Night",
    tagline: "Shibuya Cobalt",
    category: "classic",
    description:
      "Midnight Tokyo skyline indigo paired with crisp electric cobalt-blue highlights.",
    isLight: false,
    swatches: ["#1a1b26", "#24283b", "#7aa2f7"],
    previewVars: {
      canvas: "#13141c",
      sidebar: "#16161e",
      surface: "#1a1b26",
      elevated: "#24283b",
      hover: "#2f354d",
      border: "rgba(192, 202, 245, 0.10)",
      fg: "#c0caf5",
      muted: "#9aa5ce",
      faint: "#68739a",
      accent: "#7aa2f7",
      accentHover: "#97b8ff",
      onAccent: "#0d111d",
      heroGlow: "rgba(122, 162, 247, 0.18)",
    },
  },
  {
    id: "rose-pine",
    name: "Rosé Pine",
    tagline: "Soho Dusk",
    category: "classic",
    description:
      "Velvet plum-black canvas accented by muted rose-gold and soft iris tones.",
    isLight: false,
    swatches: ["#191724", "#26233a", "#ebbcba"],
    previewVars: {
      canvas: "#12101a",
      sidebar: "#191724",
      surface: "#1f1d2e",
      elevated: "#26233a",
      hover: "#312d49",
      border: "rgba(224, 222, 244, 0.09)",
      fg: "#e0def4",
      muted: "#9e9ab8",
      faint: "#6e6a86",
      accent: "#ebbcba",
      accentHover: "#f3cecc",
      onAccent: "#191724",
      heroGlow: "rgba(235, 188, 186, 0.16)",
    },
  },
  {
    id: "gruvbox-warm",
    name: "Gruvbox Warm",
    tagline: "Retro Analog",
    category: "classic",
    description:
      "Warm analog charcoal surfaces paired with nostalgic amber-gold and cream ink.",
    isLight: false,
    swatches: ["#1d2021", "#3c3836", "#fabd2f"],
    previewVars: {
      canvas: "#161819",
      sidebar: "#1d2021",
      surface: "#282828",
      elevated: "#3c3836",
      hover: "#504945",
      border: "rgba(235, 219, 178, 0.10)",
      fg: "#ebdbb2",
      muted: "#bdae93",
      faint: "#928374",
      accent: "#fabd2f",
      accentHover: "#fcca52",
      onAccent: "#1d2021",
      heroGlow: "rgba(250, 189, 47, 0.17)",
    },
  },
  {
    id: "cyberpunk-2077",
    name: "Cyberpunk 2077",
    tagline: "Night City 2077",
    category: "pop-culture",
    description:
      "High-voltage Night City dark chrome lit with neon cyber-yellow and cyan HUD lines.",
    isLight: false,
    swatches: ["#06070c", "#1a1f36", "#fcee0a"],
    previewVars: {
      canvas: "#06070c",
      sidebar: "#0b0d17",
      surface: "#101322",
      elevated: "#1a1f36",
      hover: "#242b4a",
      border: "rgba(0, 240, 255, 0.18)",
      fg: "#f3f6ff",
      muted: "#9fb0d6",
      faint: "#6c7ba3",
      accent: "#fcee0a",
      accentHover: "#fff34d",
      onAccent: "#090a10",
      heroGlow: "rgba(252, 238, 10, 0.18)",
    },
  },
  {
    id: "star-wars-sith",
    name: "Star Wars Sith",
    tagline: "Imperial Crimson",
    category: "pop-culture",
    description:
      "Dark obsidian Death Star deck infused with glowing kyber-crystal crimson.",
    isLight: false,
    swatches: ["#050204", "#1f0d15", "#ff2a3c"],
    previewVars: {
      canvas: "#050204",
      sidebar: "#0a0407",
      surface: "#12070c",
      elevated: "#1f0d15",
      hover: "#2c121e",
      border: "rgba(255, 42, 60, 0.20)",
      fg: "#f9eef1",
      muted: "#c29da7",
      faint: "#8c6470",
      accent: "#ff2a3c",
      accentHover: "#ff4d5c",
      onAccent: "#0d0205",
      heroGlow: "rgba(255, 42, 60, 0.20)",
    },
  },
] as const;

export function getThemePreset(
  id: string,
  customTheme?: {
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
  } | null,
): ThemePreset {
  if (id === "custom" && customTheme) {
    const isLight = customTheme.is_light;
    const onAccent = isLightLuminance(customTheme.accent) ? "#050505" : "#ffffff";
    return {
      id: "noir-emerald",
      name: customTheme.name || "Custom Theme",
      tagline: "Custom Palette",
      category: "studio",
      description: "User-authored theme palette.",
      isLight,
      swatches: [customTheme.canvas, customTheme.raised, customTheme.accent],
      previewVars: {
        canvas: customTheme.canvas,
        sidebar: customTheme.sidebar,
        surface: customTheme.surface,
        elevated: customTheme.raised,
        hover: customTheme.raised,
        border: customTheme.border || (isLight ? "rgba(15,23,32,0.10)" : "rgba(255,255,255,0.08)"),
        fg: customTheme.text,
        muted: customTheme.subtext,
        faint: customTheme.subtext,
        accent: customTheme.accent,
        accentHover: customTheme.accent,
        onAccent,
        heroGlow: `${customTheme.accent}2b`,
      },
    };
  }
  return (
    THEME_PRESETS.find((preset) => preset.id === id) ?? THEME_PRESETS[0]
  );
}

function isLightLuminance(hex: string): boolean {
  const clean = hex.trim().replace(/^#/, "");
  if (!/^[0-9a-fA-F]{6}$/.test(clean)) return true;
  const r = parseInt(clean.slice(0, 2), 16) / 255;
  const g = parseInt(clean.slice(2, 4), 16) / 255;
  const b = parseInt(clean.slice(4, 6), 16) / 255;
  return 0.2126 * r + 0.7152 * g + 0.0722 * b > 0.52;
}
