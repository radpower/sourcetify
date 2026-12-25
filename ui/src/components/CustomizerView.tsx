import { useState } from "react";
import { motion } from "framer-motion";
import {
  Bookmark,
  Check,
  MousePointerClick,
  Plus,
  Sliders,
  Sparkles,
  Trash2,
  Type,
  User,
  Zap,
} from "lucide-react";
import type {
  CatalogSnapshot,
  PatcherConfig,
  SavedProfile,
} from "../lib/tauri";
import { SPRING_INSTANT, SPRING_SNAPPY } from "../motion/springs";
import { LiveSpotifyPreview } from "./LiveSpotifyPreview";

export interface CustomizerViewProps {
  config: PatcherConfig;
  catalog: CatalogSnapshot;
  profiles: readonly SavedProfile[];
  isPatching: boolean;
  canPatch?: boolean;
  hasPendingChanges: boolean;
  onUpdateConfig: (patch: Partial<PatcherConfig>) => void;
  onSaveProfile: (name: string) => void | Promise<void>;
  onApplyProfile: (profile: SavedProfile) => void;
  onDeleteProfile: (id: string) => void | Promise<void>;
  onApplyPatch: () => void;
}

type StudioSection = "bar" | "controls" | "type" | "profiles";

const SECTION_TABS: readonly {
  id: StudioSection;
  label: string;
  icon: typeof Sliders;
}[] = [
  { id: "bar", label: "Player Bar", icon: Sliders },
  { id: "controls", label: "Buttons & Avatar", icon: MousePointerClick },
  { id: "type", label: "Typography & FX", icon: Type },
  { id: "profiles", label: "Profiles", icon: Bookmark },
];

const QUICK_FX_EXTENSIONS = [
  {
    id: "ram-saver-engine",
    label: "Ultra-Light RAM Saver",
    desc: "Blocks Canvas/video/Sentry bloat, lazy-decodes covers, and pauses idle animations.",
  },
  {
    id: "ambient-window-bleed",
    label: "Ambient Window Color Bleed",
    desc: "Zero-blur radial color wash from the active cover across the Spotify stage.",
  },
  {
    id: "icon-only-sidebar",
    label: "Icon-Only Compact Rail",
    desc: "Collapses the left library sidebar into a sleek 72px Rustify-style rail.",
  },
  {
    id: "rustify-lyrics",
    label: "Cinema Synced Lyrics",
    desc: "Centered synced lyrics with vertical fade mask and bright active line.",
  },
  {
    id: "focus-cover-mode",
    label: "Focus Cover Stage (Alt+F)",
    desc: "Minimalist centered HD album cover view above the playback dock.",
  },
  {
    id: "mini-eq-visualizer",
    label: "Reactive Spectrum EQ",
    desc: "Progressive live spectrum above the seekbar synced to WASAPI audio loopback.",
  },
  {
    id: "dynamic-cover-accent",
    label: "Dynamic Album Accent",
    desc: "Adapts player accent color smoothly to the active cover art.",
  },
  {
    id: "ambient-now-playing",
    label: "Ambient Now-Playing Panel",
    desc: "Soft cover backdrop strictly inside the right sidebar.",
  },
  {
    id: "volume-percent-scroll",
    label: "Volume % & Fine Scroll",
    desc: "Shows tabular percentage with wheel control on hover.",
  },
  {
    id: "sleep-timer",
    label: "Player Sleep Timer",
    desc: "Clock button in the player bar (15–60 min or end of track).",
  },
] as const;

const BUILTIN_PRESETS: readonly {
  id: string;
  name: string;
  subtitle: string;
  patch: Partial<PatcherConfig>;
}[] = [
  {
    id: "liquid-glass-rustify",
    name: "Liquid Glass (Rustify)",
    subtitle: "Glass Dock + Ambient Bleed + Icon Rail + Low-RAM",
    patch: {
      theme_id: "liquid-glass",
      player_bar_style: "liquid-dock",
      button_style: "pill-glow",
      pfp_frame_style: "emerald-ring",
      tracklist_density: "compact",
      low_ram_launch_flags: true,
      auto_trim_ram: true,
      enabled_extensions: [
        "ram-saver-engine",
        "zero-video-mode",
        "telemetry-blocker",
        "ambient-window-bleed",
        "icon-only-sidebar",
        "rustify-lyrics",
        "focus-cover-mode",
        "mini-eq-visualizer",
        "dynamic-cover-accent",
        "clean-bloat",
      ],
    },
  },
  {
    id: "studio-minimal",
    name: "AMOLED Minimal",
    subtitle: "Pure black + Ambient Glow + Squircle",
    patch: {
      theme_id: "amoled-pitch",
      player_bar_style: "neon-pulse",
      button_style: "squircle-sharp",
      pfp_frame_style: "emerald-ring",
      tracklist_density: "default",
    },
  },
  {
    id: "reactive-dock",
    name: "Reactive Studio Dock",
    subtitle: "Floating Dock + Spectrum EQ + Dynamic Accent",
    patch: {
      theme_id: "noir-emerald",
      player_bar_style: "glass-pill",
      button_style: "pill-glow",
      pfp_frame_style: "neon-rotate",
      enabled_extensions: [
        "anti-lag-canvas",
        "gpu-120hz-motion",
        "clean-bloat",
        "mini-eq-visualizer",
        "dynamic-cover-accent",
        "ambient-now-playing",
        "volume-percent-scroll",
        "sleep-timer",
      ],
    },
  },
  {
    id: "zero-lag",
    name: "Zero-Lag Compact",
    subtitle: "Instant motion + Compact 40px rows + Stock Clean",
    patch: {
      theme_id: "spotify-classic",
      player_bar_style: "stock",
      button_style: "stock",
      pfp_frame_style: "none",
      tracklist_density: "compact",
      motion_profile: "instant",
    },
  },
];

function renderBarMiniPreview(styleId: string) {
  switch (styleId) {
    case "lightsaber-jedi":
      return (
        <div className="flex h-5 w-full items-center gap-1 rounded-md px-2" style={{ backgroundColor: "var(--surface)" }}>
          <span className="h-1 flex-1 rounded-full" style={{ background: "linear-gradient(90deg, #10b981, #6ee7b7, #ecfdf5)", boxShadow: "0 0 6px rgba(52,245,154,0.45)" }} />
          <span className="h-1 w-1/3 rounded-full bg-white/15" />
        </div>
      );
    case "lightsaber-sith":
      return (
        <div className="flex h-5 w-full items-center gap-1 rounded-md px-2" style={{ backgroundColor: "var(--surface)" }}>
          <span className="h-1 flex-1 rounded-full" style={{ background: "linear-gradient(90deg, #991b1b, #ff2a3c, #ffe4e6)", boxShadow: "0 0 6px rgba(255,42,60,0.45)" }} />
          <span className="h-1 w-1/3 rounded-full bg-white/15" />
        </div>
      );
    case "spectrum-eq":
      return (
        <div className="flex h-5 w-full items-end justify-center gap-1 rounded-md px-2 py-1" style={{ backgroundColor: "var(--surface)" }}>
          {[0.38, 0.82, 0.56, 0.96, 0.44].map((h, i) => (
            <span
              key={i}
              className="w-1 rounded-xs"
              style={{ height: `${Math.round(h * 100)}%`, backgroundColor: "var(--accent)" }}
            />
          ))}
        </div>
      );
    case "liquid-dock":
      return (
        <div
          className="flex h-5 w-full items-center justify-center rounded-full px-2"
          style={{
            background:
              "linear-gradient(180deg, rgba(255,255,255,0.16), rgba(18,22,33,0.92))",
            border: "1px solid rgba(255,255,255,0.22)",
          }}
        >
          <span className="h-1 w-2/3 rounded-full" style={{ backgroundColor: "var(--accent)" }} />
        </div>
      );
    case "aurora-sweep":
      return (
        <div
          className="flex h-5 w-full items-center rounded-md px-2"
          style={{ background: "linear-gradient(115deg, var(--surface), color-mix(in srgb, var(--accent) 22%, var(--surface)), var(--surface))" }}
        >
          <span className="h-1 w-3/4 rounded-full bg-white/30" />
        </div>
      );
    case "vinyl-spin":
      return (
        <div className="flex h-5 w-full items-center gap-2 rounded-md px-2" style={{ backgroundColor: "var(--surface)" }}>
          <span className="h-3.5 w-3.5 rounded-full border-2" style={{ borderColor: "var(--accent)" }} />
          <span className="h-1 flex-1 rounded-full bg-white/20" />
        </div>
      );
    case "glass-pill":
      return (
        <div className="flex h-5 w-full items-center justify-center rounded-md px-2" style={{ backgroundColor: "var(--surface)" }}>
          <span className="h-3.5 w-4/5 rounded-full border" style={{ backgroundColor: "var(--raised)", borderColor: "var(--line-strong)" }} />
        </div>
      );
    case "neon-pulse":
      return (
        <div className="flex h-5 w-full items-center gap-1 rounded-md px-2" style={{ backgroundColor: "var(--surface)" }}>
          <span className="h-1 w-3/5 rounded-full" style={{ backgroundColor: "var(--accent)", boxShadow: "0 0 6px var(--accent)" }} />
          <span className="h-1 flex-1 rounded-full bg-white/15" />
        </div>
      );
    default:
      return (
        <div className="flex h-5 w-full items-center gap-1 rounded-md px-2" style={{ backgroundColor: "var(--surface)" }}>
          <span className="h-1 w-3/5 rounded-full bg-white/40" />
          <span className="h-1 flex-1 rounded-full bg-white/12" />
        </div>
      );
  }
}

export function CustomizerView({
  config,
  catalog,
  profiles,
  isPatching,
  canPatch = true,
  hasPendingChanges,
  onUpdateConfig,
  onSaveProfile,
  onApplyProfile,
  onDeleteProfile,
  onApplyPatch,
}: CustomizerViewProps) {
  const [section, setSection] = useState<StudioSection>("bar");
  const [profileName, setProfileName] = useState("");
  const reducedMotion = config.reduced_motion;
  const springTransition = reducedMotion ? SPRING_INSTANT : SPRING_SNAPPY;

  const toggleExt = (id: string) => {
    const exists = config.enabled_extensions.includes(id);
    onUpdateConfig({
      enabled_extensions: exists
        ? config.enabled_extensions.filter((x) => x !== id)
        : [...config.enabled_extensions, id],
    });
  };

  const handleSaveProfile = async () => {
    const clean = profileName.trim();
    if (!clean) return;
    await onSaveProfile(clean);
    setProfileName("");
  };

  return (
    <div className="mx-auto flex w-full max-w-6xl flex-col gap-5 pb-20">
      {/* Header */}
      <div className="bento-card flex flex-wrap items-center justify-between gap-4 p-5">
        <div className="space-y-1">
          <div className="flex items-center gap-2">
            <Sparkles className="h-4.5 w-4.5" style={{ color: "var(--accent)" }} />
            <h1 className="font-brand text-xl font-semibold tracking-tight text-fg">
              Customizer Studio
            </h1>
          </div>
          <p className="text-xs text-muted">
            Curated, grid-safe player bar styles, button geometry, avatar wrapper
            rings, typography, and reactive audio FX.
          </p>
        </div>

        {/* Clean Section Tabs */}
        <div
          className="flex flex-wrap items-center gap-1 rounded-xl p-1"
          style={{
            backgroundColor: "var(--panel)",
            border: "1px solid var(--line)",
          }}
        >
          {SECTION_TABS.map((tab) => {
            const Icon = tab.icon;
            const active = section === tab.id;
            return (
              <button
                key={tab.id}
                type="button"
                onClick={() => setSection(tab.id)}
                className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg px-3 py-1.5 text-xs font-medium transition-colors"
                style={{
                  backgroundColor: active ? "var(--raised)" : "transparent",
                  color: active ? "var(--fg)" : "var(--muted)",
                  border: active
                    ? "1px solid var(--line-strong)"
                    : "1px solid transparent",
                }}
              >
                <Icon className="h-3.5 w-3.5" />
                {tab.label}
              </button>
            );
          })}
        </div>
      </div>

      {/* Main Split: Controls Left + Pinned Live Preview Right */}
      <div className="grid gap-5 xl:grid-cols-[1fr_520px]">
        <div className="flex flex-col gap-4">
          {section === "bar" && (
            <div className="bento-card flex flex-col gap-4 p-5">
              <div className="flex items-center justify-between">
                <h2 className="text-sm font-semibold text-fg">
                  Player Bar Style
                </h2>
                <span className="font-mono text-[11px] text-muted">
                  {catalog.player_bar_styles.length} curated
                </span>
              </div>
              <div className="grid gap-2.5 sm:grid-cols-2">
                {catalog.player_bar_styles.map((style) => {
                  const selected = config.player_bar_style === style.id;
                  return (
                    <motion.button
                      key={style.id}
                      type="button"
                      whileTap={{ scale: 0.98 }}
                      transition={springTransition}
                      onClick={() =>
                        onUpdateConfig({ player_bar_style: style.id })
                      }
                      className="flex cursor-pointer flex-col gap-2 rounded-xl p-3 text-left transition-colors"
                      style={{
                        backgroundColor: selected
                          ? "var(--accent-soft)"
                          : "var(--raised)",
                        border: `1px solid ${selected ? "var(--accent)" : "var(--line)"}`,
                      }}
                    >
                      {renderBarMiniPreview(style.id)}
                      <div className="flex items-center justify-between gap-2">
                        <span className="text-xs font-semibold text-fg">
                          {style.name}
                        </span>
                        <span className="rounded-full bg-black/20 px-2 py-0.5 font-mono text-[10px] text-muted">
                          {style.badge}
                        </span>
                      </div>
                      <p className="text-[11px] leading-relaxed text-muted">
                        {style.description}
                      </p>
                    </motion.button>
                  );
                })}
              </div>
            </div>
          )}

          {section === "controls" && (
            <>
              <div className="bento-card flex flex-col gap-3 p-5">
                <h2 className="text-sm font-semibold text-fg">Button Shape</h2>
                <div className="grid gap-2.5 sm:grid-cols-2">
                  {catalog.button_styles.map((style) => {
                    const selected = config.button_style === style.id;
                    return (
                      <button
                        key={style.id}
                        type="button"
                        onClick={() =>
                          onUpdateConfig({ button_style: style.id })
                        }
                        className="flex cursor-pointer items-center justify-between gap-3 rounded-xl p-3 text-left transition-colors"
                        style={{
                          backgroundColor: selected
                            ? "var(--accent-soft)"
                            : "var(--raised)",
                          border: `1px solid ${selected ? "var(--accent)" : "var(--line)"}`,
                        }}
                      >
                        <div className="min-w-0">
                          <div className="text-xs font-semibold text-fg">
                            {style.name}
                          </div>
                          <div className="mt-0.5 text-[11px] text-muted">
                            {style.description}
                          </div>
                        </div>
                        <span
                          className="shrink-0 px-2.5 py-1 text-[10px] font-semibold"
                          style={{
                            borderRadius:
                              style.id === "squircle-sharp"
                                ? "8px"
                                : style.id === "outline-editorial"
                                  ? "6px"
                                  : style.id === "tactile-3d"
                                    ? "10px"
                                    : "9999px",
                            backgroundColor:
                              style.id === "outline-editorial"
                                ? "transparent"
                                : "var(--accent)",
                            color:
                              style.id === "outline-editorial"
                                ? "var(--accent)"
                                : "var(--on-accent)",
                            border:
                              style.id === "outline-editorial"
                                ? "1px solid var(--accent)"
                                : undefined,
                          }}
                        >
                          Play
                        </span>
                      </button>
                    );
                  })}
                </div>
              </div>

              <div className="bento-card flex flex-col gap-3 p-5">
                <h2 className="text-sm font-semibold text-fg">
                  Avatar Wrapper Frame
                </h2>
                <div className="grid gap-2.5 sm:grid-cols-2">
                  {catalog.pfp_frames.map((frame) => {
                    const selected = config.pfp_frame_style === frame.id;
                    return (
                      <button
                        key={frame.id}
                        type="button"
                        onClick={() =>
                          onUpdateConfig({ pfp_frame_style: frame.id })
                        }
                        className="flex cursor-pointer items-center gap-3 rounded-xl p-3 text-left transition-colors"
                        style={{
                          backgroundColor: selected
                            ? "var(--accent-soft)"
                            : "var(--raised)",
                          border: `1px solid ${selected ? "var(--accent)" : "var(--line)"}`,
                        }}
                      >
                        <div
                          className="inline-flex h-9 w-9 shrink-0 items-center justify-center rounded-full p-[2px]"
                          style={{
                            background:
                              frame.id === "emerald-ring"
                                ? "var(--accent)"
                                : frame.id === "gold-crown"
                                  ? "linear-gradient(135deg,#f59e0b,#fde68a,#d97706)"
                                  : frame.id === "neon-rotate"
                                    ? "conic-gradient(var(--accent),#38bdf8,#a78bfa,var(--accent))"
                                    : frame.id === "holo-prism"
                                      ? "conic-gradient(#7fe3c4,#7cd8e6,#b79cff,#f4a46c,#7fe3c4)"
                                      : frame.id === "saber-duel"
                                        ? "conic-gradient(#34f59a 0 175deg,#ff2a3c 185deg 360deg)"
                                        : "var(--line-strong)",
                          }}
                        >
                          <div
                            className="flex h-full w-full items-center justify-center rounded-full"
                            style={{ backgroundColor: "var(--panel)" }}
                          >
                            <User className="h-3.5 w-3.5 text-fg" />
                          </div>
                        </div>
                        <div className="min-w-0">
                          <div className="text-xs font-semibold text-fg">
                            {frame.name}
                          </div>
                          <div className="truncate text-[11px] text-muted">
                            {frame.badge}
                          </div>
                        </div>
                      </button>
                    );
                  })}
                </div>
              </div>
            </>
          )}

          {section === "type" && (
            <>
              <div className="bento-card flex flex-col gap-3 p-5">
                <h2 className="text-sm font-semibold text-fg">
                  Interface Typography
                </h2>
                <div className="grid gap-2.5 sm:grid-cols-2">
                  {catalog.font_families.map((font) => {
                    const selected = config.font_family === font.id;
                    return (
                      <button
                        key={font.id}
                        type="button"
                        onClick={() => onUpdateConfig({ font_family: font.id })}
                        className="flex cursor-pointer flex-col gap-1 rounded-xl p-3 text-left transition-colors"
                        style={{
                          backgroundColor: selected
                            ? "var(--accent-soft)"
                            : "var(--raised)",
                          border: `1px solid ${selected ? "var(--accent)" : "var(--line)"}`,
                        }}
                      >
                        <div className="flex items-center justify-between">
                          <span className="text-xs font-semibold text-fg">
                            {font.name}
                          </span>
                          <span className="font-mono text-[10px] text-muted">
                            {font.badge}
                          </span>
                        </div>
                        <span className="text-[11px] text-muted">
                          {font.description}
                        </span>
                      </button>
                    );
                  })}
                </div>
              </div>

              <div className="bento-card flex flex-col gap-3 p-5">
                <h2 className="text-sm font-semibold text-fg">
                  Tracklist Density
                </h2>
                <div className="grid gap-2.5 sm:grid-cols-3">
                  {catalog.densities.map((density) => {
                    const selected = config.tracklist_density === density.id;
                    return (
                      <button
                        key={density.id}
                        type="button"
                        onClick={() =>
                          onUpdateConfig({ tracklist_density: density.id })
                        }
                        className="flex cursor-pointer flex-col gap-1 rounded-xl p-3 text-left transition-colors"
                        style={{
                          backgroundColor: selected
                            ? "var(--accent-soft)"
                            : "var(--raised)",
                          border: `1px solid ${selected ? "var(--accent)" : "var(--line)"}`,
                        }}
                      >
                        <span className="text-xs font-semibold text-fg">
                          {density.name}
                        </span>
                        <span className="text-[11px] text-muted">
                          {density.badge}
                        </span>
                      </button>
                    );
                  })}
                </div>
              </div>

              <div className="bento-card flex flex-col gap-2.5 p-5">
                <h2 className="text-sm font-semibold text-fg">
                  Reactive Player FX
                </h2>
                {QUICK_FX_EXTENSIONS.map((fx) => {
                  const active = config.enabled_extensions.includes(fx.id);
                  return (
                    <button
                      key={fx.id}
                      type="button"
                      onClick={() => toggleExt(fx.id)}
                      className="flex cursor-pointer items-center justify-between gap-3 rounded-xl px-3.5 py-2.5 text-left transition-colors"
                      style={{
                        backgroundColor: active
                          ? "var(--accent-soft)"
                          : "var(--raised)",
                        border: `1px solid ${active ? "var(--accent)" : "var(--line)"}`,
                      }}
                    >
                      <div className="min-w-0">
                        <div className="text-xs font-semibold text-fg">
                          {fx.label}
                        </div>
                        <div className="text-[11px] text-muted">{fx.desc}</div>
                      </div>
                      <span
                        className="inline-flex h-5 w-5 shrink-0 items-center justify-center rounded-md"
                        style={{
                          backgroundColor: active
                            ? "var(--accent)"
                            : "var(--panel)",
                          color: active ? "var(--on-accent)" : "transparent",
                          border: `1px solid ${active ? "var(--accent)" : "var(--line-strong)"}`,
                        }}
                      >
                        <Check className="h-3 w-3" />
                      </span>
                    </button>
                  );
                })}
              </div>
            </>
          )}

          {section === "profiles" && (
            <div className="bento-card flex flex-col gap-4 p-5">
              <div className="flex flex-col gap-2 sm:flex-row">
                <input
                  type="text"
                  value={profileName}
                  onChange={(e) => setProfileName(e.target.value)}
                  onKeyDown={(e) => {
                    if (e.key === "Enter") void handleSaveProfile();
                  }}
                  placeholder="Save current setup as profile (e.g. Late Night AMOLED)…"
                  className="flex-1 rounded-xl px-3.5 py-2 text-xs text-fg outline-none"
                  style={{
                    backgroundColor: "var(--panel)",
                    border: "1px solid var(--line-strong)",
                  }}
                />
                <button
                  type="button"
                  onClick={() => void handleSaveProfile()}
                  disabled={!profileName.trim()}
                  className="inline-flex cursor-pointer items-center justify-center gap-1.5 rounded-xl px-4 py-2 text-xs font-semibold disabled:cursor-not-allowed disabled:opacity-45"
                  style={{
                    backgroundColor: "var(--accent)",
                    color: "var(--on-accent)",
                  }}
                >
                  <Plus className="h-3.5 w-3.5" />
                  Save Profile
                </button>
              </div>

              <div className="space-y-2">
                <h3 className="text-[11px] font-semibold uppercase tracking-wide text-muted">
                  Starter Presets
                </h3>
                <div className="grid gap-2 sm:grid-cols-3">
                  {BUILTIN_PRESETS.map((preset) => (
                    <button
                      key={preset.id}
                      type="button"
                      onClick={() => onUpdateConfig(preset.patch)}
                      className="flex cursor-pointer flex-col gap-1 rounded-xl p-3 text-left transition-colors"
                      style={{
                        backgroundColor: "var(--raised)",
                        border: "1px solid var(--line)",
                      }}
                    >
                      <span className="text-xs font-semibold text-fg">
                        {preset.name}
                      </span>
                      <span className="text-[11px] text-muted">
                        {preset.subtitle}
                      </span>
                    </button>
                  ))}
                </div>
              </div>

              <div className="space-y-2">
                <h3 className="text-[11px] font-semibold uppercase tracking-wide text-muted">
                  Saved Profiles ({profiles.length})
                </h3>
                {profiles.length === 0 ? (
                  <p className="rounded-xl p-4 text-xs text-muted" style={{ backgroundColor: "var(--panel)", border: "1px dashed var(--line-strong)" }}>
                    No saved profiles yet. Name your current setup above to switch
                    configurations in one click.
                  </p>
                ) : (
                  <div className="flex flex-col gap-2">
                    {profiles.map((p) => (
                      <div
                        key={p.id}
                        className="flex items-center justify-between gap-3 rounded-xl px-3.5 py-2.5"
                        style={{
                          backgroundColor: "var(--raised)",
                          border: "1px solid var(--line)",
                        }}
                      >
                        <div className="min-w-0">
                          <div className="truncate text-xs font-semibold text-fg">
                            {p.name}
                          </div>
                          <div className="font-mono text-[10px] text-muted">
                            {p.config.theme_id} · {p.config.player_bar_style} ·{" "}
                            {p.config.font_family}
                          </div>
                        </div>
                        <div className="flex items-center gap-1.5">
                          <button
                            type="button"
                            onClick={() => onApplyProfile(p)}
                            className="cursor-pointer rounded-lg px-2.5 py-1 text-[11px] font-medium"
                            style={{
                              backgroundColor: "var(--accent-soft)",
                              color: "var(--accent)",
                            }}
                          >
                            Load
                          </button>
                          <button
                            type="button"
                            aria-label={`Delete ${p.name}`}
                            onClick={() => void onDeleteProfile(p.id)}
                            className="cursor-pointer rounded-lg p-1.5 text-muted hover:text-bad"
                          >
                            <Trash2 className="h-3.5 w-3.5" />
                          </button>
                        </div>
                      </div>
                    ))}
                  </div>
                )}
              </div>
            </div>
          )}
        </div>

        {/* Sticky Live Preview */}
        <div className="flex flex-col gap-3 xl:sticky xl:top-0 xl:self-start">
          <LiveSpotifyPreview
            themeId={config.theme_id}
            customTheme={config.custom_theme}
            enabledExtensions={config.enabled_extensions}
            playerBarStyle={config.player_bar_style}
            buttonStyle={config.button_style}
            pfpFrameStyle={config.pfp_frame_style}
            fontFamily={config.font_family}
            tracklistDensity={config.tracklist_density}
            customCss={config.custom_css}
            reducedMotion={config.reduced_motion}
          />
          <button
            type="button"
            disabled={isPatching || !canPatch}
            onClick={onApplyPatch}
            className="inline-flex w-full cursor-pointer items-center justify-center gap-2 rounded-xl px-4 py-2.5 text-sm font-semibold transition-opacity disabled:cursor-not-allowed disabled:opacity-50"
            style={{
              backgroundColor: "var(--accent)",
              color: "var(--on-accent)",
            }}
          >
            <Zap className="h-4 w-4" />
            {isPatching
              ? "Applying to Spotify…"
              : hasPendingChanges
                ? "Apply Changes to Spotify"
                : "Re-apply Patch to Spotify"}
          </button>
        </div>
      </div>
    </div>
  );
}
