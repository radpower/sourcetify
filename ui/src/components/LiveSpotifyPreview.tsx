import { useEffect, useState, type CSSProperties } from "react";
import { motion } from "framer-motion";
import {
  Clock,
  Disc3,
  Heart,
  Home,
  Library,
  Mic2,
  Pause,
  Play,
  Search,
  Shuffle,
  SkipBack,
  SkipForward,
  Volume2,
} from "lucide-react";
import type { CustomThemePalette } from "../lib/tauri";
import { SPRING_INSTANT, SPRING_SNAPPY } from "../motion/springs";
import { getThemePreset, type SpotifyPreviewVars } from "../themes/presets";

export interface LiveSpotifyPreviewProps {
  themeId: string;
  customTheme?: CustomThemePalette | null;
  enabledExtensions?: readonly string[];
  playerBarStyle?: string;
  buttonStyle?: string;
  pfpFrameStyle?: string;
  fontFamily?: string;
  tracklistDensity?: string;
  customCss?: string;
  reducedMotion?: boolean;
  className?: string;
}

interface PreviewTrack {
  id: string;
  title: string;
  artist: string;
  album: string;
  duration: string;
  coverTint: string;
}

const PREVIEW_TRACKS: readonly PreviewTrack[] = [
  {
    id: "t1",
    title: "Midnight Frame (120Hz Mix)",
    artist: "Obsidian Audio",
    album: "Zero Latency",
    duration: "3:42",
    coverTint: "linear-gradient(135deg, #10b981 0%, #0f172a 100%)",
  },
  {
    id: "t2",
    title: "Emerald Signal",
    artist: "Sourcetify Collective",
    album: "Clean Architecture",
    duration: "4:11",
    coverTint: "linear-gradient(135deg, #6366f1 0%, #090914 100%)",
  },
  {
    id: "t3",
    title: "Glass Hairline",
    artist: "Noir Circuits",
    album: "Superino Sessions",
    duration: "2:58",
    coverTint: "linear-gradient(135deg, #f59e0b 0%, #1c120d 100%)",
  },
  {
    id: "t4",
    title: "Subpixel Drift",
    artist: "Kuro & Vex",
    album: "Dark Canvas",
    duration: "3:27",
    coverTint: "linear-gradient(135deg, #ec4899 0%, #180c1c 100%)",
  },
];

function resolveFontStack(fontFamily: string): string {
  switch (fontFamily) {
    case "inter":
      return '"Inter", "Segoe UI Variable", system-ui, sans-serif';
    case "geist":
      return '"Geist", "Inter", "Segoe UI Variable", sans-serif';
    case "space-grotesk":
      return '"Space Grotesk", "Inter", sans-serif';
    case "jetbrains-mono":
      return '"JetBrains Mono", "Cascadia Code", Consolas, monospace';
    case "system-ui":
      return '"Segoe UI Variable", "Segoe UI", system-ui, sans-serif';
    default:
      return "inherit";
  }
}

function resolvePrimaryButtonCss(
  buttonStyle: string,
  v: SpotifyPreviewVars,
): CSSProperties {
  switch (buttonStyle) {
    case "pill-glow":
      return {
        borderRadius: "9999px",
        backgroundColor: v.accent,
        color: v.onAccent,
        boxShadow: `0 0 12px ${v.heroGlow}`,
      };
    case "squircle-sharp":
      return {
        borderRadius: "10px",
        backgroundColor: v.accent,
        color: v.onAccent,
      };
    case "outline-editorial":
      return {
        borderRadius: "6px",
        backgroundColor: "transparent",
        color: v.accent,
        border: `1px solid ${v.accent}`,
      };
    case "tactile-3d":
      return {
        borderRadius: "12px",
        backgroundColor: v.accent,
        color: v.onAccent,
        boxShadow: `0 3px 0 color-mix(in srgb, ${v.accent} 45%, #000000)`,
      };
    case "stock":
    default:
      return {
        borderRadius: "9999px",
        backgroundColor: v.accent,
        color: v.onAccent,
      };
  }
}

function resolvePfpWrapperStyle(
  pfpFrameStyle: string,
  v: SpotifyPreviewVars,
  reducedMotion: boolean,
): CSSProperties {
  const base: CSSProperties = {
    display: "inline-flex",
    alignItems: "center",
    justifyContent: "center",
    borderRadius: "9999px",
    padding: pfpFrameStyle === "none" ? "0px" : "2px",
  };
  switch (pfpFrameStyle) {
    case "emerald-ring":
      return {
        ...base,
        background: v.accent,
        boxShadow: `0 0 10px ${v.heroGlow}`,
      };
    case "neon-rotate":
      return {
        ...base,
        background: `conic-gradient(from 0deg, ${v.accent}, #38bdf8, #a78bfa, ${v.accent})`,
        animation: reducedMotion
          ? undefined
          : "sourcetify-ring-rotate 4s linear infinite",
      };
    case "gold-crown":
      return {
        ...base,
        background: "linear-gradient(135deg, #f59e0b, #fde68a 50%, #d97706)",
        boxShadow: "0 0 10px rgba(245, 158, 11, 0.28)",
      };
    case "holo-prism":
      return {
        ...base,
        background:
          "conic-gradient(from 45deg, #7fe3c4, #7cd8e6, #b79cff, #f4a46c, #7fe3c4)",
        animation: reducedMotion
          ? undefined
          : "sourcetify-ring-rotate 6s linear infinite",
      };
    case "saber-duel":
      return {
        ...base,
        background:
          "conic-gradient(from 0deg, #34f59a 0deg 170deg, #ffffff 180deg, #ff2a3c 190deg 350deg, #ffffff 360deg)",
        animation: reducedMotion
          ? undefined
          : "sourcetify-ring-rotate 3.8s linear infinite",
      };
    default:
      return base;
  }
}

export function LiveSpotifyPreview({
  themeId,
  customTheme = null,
  enabledExtensions = [],
  playerBarStyle = "neon-pulse",
  buttonStyle = "squircle-sharp",
  pfpFrameStyle = "emerald-ring",
  fontFamily = "stock",
  tracklistDensity = "default",
  customCss = "",
  reducedMotion = false,
  className = "",
}: LiveSpotifyPreviewProps) {
  const preset = getThemePreset(themeId, customTheme);
  const v = preset.previewVars;

  const [isPlaying, setIsPlaying] = useState(true);
  const [shuffleActive, setShuffleActive] = useState(false);
  const [lyricsActive, setLyricsActive] = useState(false);
  const [activeTrackIndex, setActiveTrackIndex] = useState(0);
  const [likedIds, setLikedIds] = useState<string[]>(["t1", "t3"]);
  const [progressPercent, setProgressPercent] = useState(52);
  const [volumePercent, setVolumePercent] = useState(74);
  const [eqHeights, setEqHeights] = useState<number[]>([0.4, 0.78, 0.56, 0.9, 0.35]);

  const compactSidebar = enabledExtensions.includes("compact-sidebar");
  const iconOnlySidebar = enabledExtensions.includes("icon-only-sidebar");
  const ambientBleed = enabledExtensions.includes("ambient-window-bleed");
  const isFloatingDock =
    playerBarStyle === "glass-pill" || playerBarStyle === "liquid-dock";
  const animatedCoverGlow = enabledExtensions.includes("animated-cover-glow");
  const miniEqExt =
    enabledExtensions.includes("mini-eq-visualizer") ||
    playerBarStyle === "spectrum-eq";
  const sleekSeekExt = enabledExtensions.includes("sleek-progress-tooltip");
  const ambientPanel = enabledExtensions.includes("ambient-now-playing");
  const volumePill = enabledExtensions.includes("volume-percent-scroll");
  const sleepTimer = enabledExtensions.includes("sleep-timer");
  const dynamicAccent = enabledExtensions.includes("dynamic-cover-accent");

  const activeTrack = PREVIEW_TRACKS[activeTrackIndex] ?? PREVIEW_TRACKS[0];
  const transition = reducedMotion ? SPRING_INSTANT : SPRING_SNAPPY;

  // Simulated reactive 5-bar EQ synced to play/pause state inside the Studio preview.
  useEffect(() => {
    if (!miniEqExt) return;
    if (!isPlaying || reducedMotion) {
      setEqHeights(isPlaying ? [0.48, 0.62, 0.5, 0.68, 0.42] : [0.15, 0.15, 0.15, 0.15, 0.15]);
      return;
    }
    let raf = 0;
    const loop = (t: number) => {
      const seed = activeTrackIndex * 1.4;
      setEqHeights(
        [0, 1, 2, 3, 4].map((i) => {
          const p = t * 0.0044 + i * 1.15 + seed;
          return Math.max(
            0.18,
            Math.min(
              0.96,
              0.5 + 0.28 * Math.sin(p) + 0.16 * Math.sin(p * 1.7 + i * 0.5),
            ),
          );
        }),
      );
      raf = window.requestAnimationFrame(loop);
    };
    raf = window.requestAnimationFrame(loop);
    return () => window.cancelAnimationFrame(raf);
  }, [miniEqExt, isPlaying, reducedMotion, activeTrackIndex]);

  const effectiveAccent = dynamicAccent
    ? ["#34d399", "#818cf8", "#fbbf24", "#f472b6"][activeTrackIndex % 4]
    : v.accent;
  const effectiveVars: SpotifyPreviewVars = dynamicAccent
    ? { ...v, accent: effectiveAccent, heroGlow: `${effectiveAccent}33` }
    : v;

  const primaryBtnStyle = resolvePrimaryButtonCss(buttonStyle, effectiveVars);
  const pfpWrapStyle = resolvePfpWrapperStyle(
    pfpFrameStyle,
    effectiveVars,
    reducedMotion,
  );
  const rowPy =
    tracklistDensity === "compact"
      ? "py-1"
      : tracklistDensity === "comfortable"
        ? "py-2.5"
        : "py-1.5";

  const isJedi = playerBarStyle === "lightsaber-jedi";
  const isSith = playerBarStyle === "lightsaber-sith";
  const seekFillBg = isJedi
    ? "linear-gradient(90deg, #10b981, #6ee7b7 82%, #ecfdf5)"
    : isSith
      ? "linear-gradient(90deg, #991b1b, #ff2a3c 82%, #ffe4e6)"
      : effectiveVars.accent;
  const seekShadow = isJedi
    ? "0 0 5px rgba(52, 245, 154, 0.55), 0 0 10px rgba(52, 245, 154, 0.22)"
    : isSith
      ? "0 0 5px rgba(255, 42, 60, 0.55), 0 0 10px rgba(255, 42, 60, 0.22)"
      : playerBarStyle === "neon-pulse"
        ? `0 0 6px ${effectiveVars.heroGlow}, 0 0 10px ${effectiveVars.heroGlow}`
        : undefined;

  const toggleLike = (id: string) => {
    setLikedIds((prev) =>
      prev.includes(id) ? prev.filter((item) => item !== id) : [...prev, id],
    );
  };

  return (
    <div
      className={`overflow-hidden rounded-2xl border select-none ${className}`}
      style={{
        backgroundColor: effectiveVars.canvas,
        borderColor: effectiveVars.border,
        color: effectiveVars.fg,
        fontFamily: resolveFontStack(fontFamily),
      }}
      data-testid="live-spotify-preview"
    >
      {/* Top window chrome */}
      <div
        className="flex items-center justify-between px-3 py-2 text-[11px]"
        style={{
          backgroundColor: effectiveVars.sidebar,
          borderBottom: `1px solid ${effectiveVars.border}`,
        }}
      >
        <div className="flex items-center gap-2">
          <div className="flex gap-1.5">
            <span className="h-2 w-2 rounded-full bg-white/15" />
            <span className="h-2 w-2 rounded-full bg-white/15" />
            <span className="h-2 w-2 rounded-full bg-white/15" />
          </div>
          <span
            className="ml-1 font-mono text-[10px]"
            style={{ color: effectiveVars.muted }}
          >
            Spotify Desktop · {preset.name}
          </span>
        </div>

        <div className="flex items-center gap-2">
          <span
            className="rounded-full px-2 py-0.5 font-mono text-[10px]"
            style={{
              backgroundColor: effectiveVars.elevated,
              color: effectiveVars.accent,
            }}
          >
            {isPlaying ? "Playing" : "Paused"}
          </span>
          <div style={pfpWrapStyle}>
            <div
              className="flex h-5 w-5 items-center justify-center rounded-full text-[9px] font-bold"
              style={{
                backgroundColor: effectiveVars.surface,
                color: effectiveVars.fg,
              }}
            >
              A
            </div>
          </div>
        </div>
      </div>

      {/* Main 3-column body */}
      <div
        className={`grid min-h-[228px] ${
          iconOnlySidebar
            ? "grid-cols-[44px_1fr_118px]"
            : "grid-cols-[120px_1fr_118px]"
        }`}
      >
        {/* Left Sidebar */}
        <div
          className={`flex flex-col border-r p-2 ${compactSidebar || iconOnlySidebar ? "gap-1" : "gap-2"} ${iconOnlySidebar ? "items-center" : ""}`}
          style={{
            backgroundColor: effectiveVars.sidebar,
            borderColor: effectiveVars.border,
          }}
        >
          <div
            className="flex items-center gap-2 rounded-md px-2 py-1 text-[11px] font-medium"
            style={{
              backgroundColor: effectiveVars.elevated,
              color: effectiveVars.fg,
            }}
          >
            <Home className="h-3.5 w-3.5 shrink-0" />
            {!iconOnlySidebar && "Home"}
          </div>
          <div
            className="flex items-center gap-2 px-2 py-1 text-[11px]"
            style={{ color: effectiveVars.muted }}
          >
            <Search className="h-3.5 w-3.5 shrink-0" />
            {!iconOnlySidebar && "Search"}
          </div>
          <div
            className="mt-1 flex items-center gap-1.5 px-2 text-[10px] font-semibold tracking-wide uppercase"
            style={{ color: effectiveVars.faint }}
          >
            <Library className="h-3 w-3 shrink-0" />
            {!iconOnlySidebar && "Library"}
          </div>
          {!iconOnlySidebar &&
            ["Late Night", "Focus Flow", "Vinyl Cuts"].map((name) => (
              <div
                key={name}
                className="truncate rounded-md px-2 py-1 text-[11px]"
                style={{ color: effectiveVars.muted }}
              >
                {name}
              </div>
            ))}
        </div>

        {/* Center Playlist Stage (clean — zero broken banner layers) */}
        <div
          className="flex flex-col gap-3 p-3.5"
          style={{
            backgroundColor: effectiveVars.canvas,
            backgroundImage: ambientBleed
              ? `radial-gradient(ellipse 85% 55% at 50% 0%, ${effectiveVars.heroGlow} 0%, transparent 72%)`
              : undefined,
          }}
        >
          <div className="flex items-end justify-between gap-2">
            <div className="flex items-center gap-3">
              <div
                className="flex h-12 w-12 shrink-0 items-center justify-center rounded-lg"
                style={{
                  background: activeTrack.coverTint,
                  boxShadow: animatedCoverGlow
                    ? `0 0 12px ${effectiveVars.heroGlow}`
                    : undefined,
                }}
              >
                <Disc3 className="h-5 w-5 text-white/85" />
              </div>
              <div className="min-w-0">
                <div
                  className="font-mono text-[9px] uppercase tracking-wider"
                  style={{ color: effectiveVars.muted }}
                >
                  Playlist · {tracklistDensity}
                </div>
                <div className="truncate text-sm font-semibold">
                  Night Studio
                </div>
              </div>
            </div>

            <motion.button
              type="button"
              whileTap={{ scale: 0.94 }}
              transition={transition}
              onClick={() => setIsPlaying((p) => !p)}
              aria-label={isPlaying ? "Pause preview" : "Play preview"}
              className="inline-flex h-8 w-8 shrink-0 cursor-pointer items-center justify-center"
              style={primaryBtnStyle}
            >
              {isPlaying ? (
                <Pause className="h-3.5 w-3.5 fill-current" />
              ) : (
                <Play className="h-3.5 w-3.5 translate-x-[1px] fill-current" />
              )}
            </motion.button>
          </div>

          <div
            className="flex flex-col rounded-lg border"
            style={{
              backgroundColor: effectiveVars.surface,
              borderColor: effectiveVars.border,
            }}
          >
            {PREVIEW_TRACKS.map((track, idx) => {
              const active = idx === activeTrackIndex;
              const liked = likedIds.includes(track.id);
              return (
                <button
                  key={track.id}
                  type="button"
                  onClick={() => setActiveTrackIndex(idx)}
                  className={`flex cursor-pointer items-center justify-between gap-2 px-2.5 text-left text-[11px] transition-colors ${rowPy}`}
                  style={{
                    backgroundColor: active
                      ? effectiveVars.elevated
                      : "transparent",
                    color: active ? effectiveVars.accent : effectiveVars.fg,
                  }}
                >
                  <div className="flex min-w-0 items-center gap-2">
                    <span
                      className="w-3.5 font-mono text-[10px] tabular-nums"
                      style={{ color: effectiveVars.faint }}
                    >
                      {idx + 1}
                    </span>
                    <div className="min-w-0">
                      <div className="truncate font-medium">{track.title}</div>
                      <div
                        className="truncate text-[10px]"
                        style={{ color: effectiveVars.muted }}
                      >
                        {track.artist}
                      </div>
                    </div>
                  </div>
                  <div className="flex shrink-0 items-center gap-2">
                    <span
                      onClick={(e) => {
                        e.stopPropagation();
                        toggleLike(track.id);
                      }}
                      className="inline-flex cursor-pointer items-center"
                      style={{
                        color: liked
                          ? effectiveVars.accent
                          : effectiveVars.faint,
                      }}
                    >
                      <Heart
                        className={`h-3 w-3 ${liked ? "fill-current" : ""}`}
                      />
                    </span>
                    <span
                      className="font-mono text-[10px] tabular-nums"
                      style={{ color: effectiveVars.muted }}
                    >
                      {track.duration}
                    </span>
                  </div>
                </button>
              );
            })}
          </div>
        </div>

        {/* Right Now-Playing Panel (shows Ambient Backdrop when enabled) */}
        <div
          className="relative flex flex-col gap-2 overflow-hidden border-l p-2.5"
          style={{
            backgroundColor: effectiveVars.sidebar,
            borderColor: effectiveVars.border,
          }}
        >
          {ambientPanel && (
            <div
              className="pointer-events-none absolute -inset-4 opacity-30 blur-2xl"
              style={{ background: activeTrack.coverTint }}
            />
          )}
          <div className="relative z-10 text-[10px] font-semibold">
            Now Playing
          </div>
          <div
            className="relative z-10 aspect-square w-full rounded-lg"
            style={{
              background: activeTrack.coverTint,
              boxShadow: animatedCoverGlow
                ? `0 0 12px ${effectiveVars.heroGlow}`
                : undefined,
            }}
          />
          <div className="relative z-10 min-w-0">
            <div className="truncate text-[11px] font-semibold">
              {activeTrack.title}
            </div>
            <div
              className="truncate text-[10px]"
              style={{ color: effectiveVars.muted }}
            >
              {activeTrack.artist}
            </div>
          </div>
          {customCss.trim().length > 0 && (
            <div
              className="relative z-10 mt-auto rounded px-1.5 py-0.5 font-mono text-[9px]"
              style={{
                backgroundColor: effectiveVars.elevated,
                color: effectiveVars.accent,
              }}
            >
              + Custom CSS
            </div>
          )}
        </div>
      </div>

      {/* Bottom Player Bar */}
      <div
        className={isFloatingDock ? "p-2" : ""}
        style={{
          backgroundColor: isFloatingDock
            ? effectiveVars.canvas
            : effectiveVars.sidebar,
        }}
      >
        <div
          className={`flex items-center justify-between gap-3 px-3 py-2.5 ${
            playerBarStyle === "liquid-dock"
              ? "rounded-full border"
              : playerBarStyle === "glass-pill"
                ? "rounded-2xl border"
                : "border-t"
          }`}
          style={{
            background:
              playerBarStyle === "liquid-dock"
                ? `linear-gradient(180deg, rgba(255,255,255,0.11) 0%, color-mix(in srgb, ${effectiveVars.surface} 88%, transparent) 100%)`
                : playerBarStyle === "aurora-sweep"
                  ? `linear-gradient(115deg, ${effectiveVars.sidebar} 0%, color-mix(in srgb, ${effectiveVars.accent} 14%, ${effectiveVars.sidebar}) 50%, ${effectiveVars.sidebar} 100%)`
                  : playerBarStyle === "glass-pill"
                    ? effectiveVars.surface
                    : effectiveVars.sidebar,
            backgroundSize:
              playerBarStyle === "aurora-sweep" ? "220% 220%" : undefined,
            animation:
              playerBarStyle === "aurora-sweep" && isPlaying && !reducedMotion
                ? "sourcetify-aurora-sweep 14s ease infinite"
                : undefined,
            borderColor:
              playerBarStyle === "liquid-dock"
                ? "rgba(255,255,255,0.18)"
                : playerBarStyle === "neon-pulse" || playerBarStyle === "spectrum-eq"
                  ? `color-mix(in srgb, ${effectiveVars.accent} 30%, transparent)`
                  : effectiveVars.border,
            boxShadow:
              playerBarStyle === "liquid-dock"
                ? "inset 0 1px 0 rgba(255,255,255,0.18), 0 10px 28px rgba(0,0,0,0.48)"
                : playerBarStyle === "glass-pill"
                  ? "0 8px 24px rgba(0,0,0,0.4)"
                  : undefined,
          }}
        >
          {/* Left: Cover + Meta */}
          <div className="flex min-w-0 items-center gap-2.5">
            <div
              className={`h-8 w-8 shrink-0 ${
                playerBarStyle === "vinyl-spin" ? "rounded-full border-2" : "rounded-md"
              }`}
              style={{
                background: activeTrack.coverTint,
                borderColor:
                  playerBarStyle === "vinyl-spin"
                    ? `color-mix(in srgb, ${effectiveVars.accent} 60%, transparent)`
                    : undefined,
                animation:
                  playerBarStyle === "vinyl-spin" && isPlaying && !reducedMotion
                    ? "sourcetify-vinyl-spin 12s linear infinite"
                    : undefined,
                boxShadow: animatedCoverGlow
                  ? `0 0 10px ${effectiveVars.heroGlow}`
                  : undefined,
              }}
            />
            <div className="min-w-0">
              <div className="truncate text-[11px] font-semibold">
                {activeTrack.title}
              </div>
              <div
                className="truncate text-[10px]"
                style={{ color: effectiveVars.muted }}
              >
                {activeTrack.artist}
              </div>
            </div>
          </div>

          {/* Center: Controls + Scoped Seekbar */}
          <div className="flex w-52 shrink-0 flex-col items-center gap-1.5">
            <div className="flex items-center gap-2.5">
              <button
                type="button"
                aria-label="Toggle shuffle"
                onClick={() => setShuffleActive((s) => !s)}
                className="cursor-pointer"
                style={{
                  color: shuffleActive
                    ? effectiveVars.accent
                    : effectiveVars.muted,
                }}
              >
                <Shuffle className="h-3 w-3" />
              </button>
              <button
                type="button"
                aria-label="Previous track"
                onClick={() =>
                  setActiveTrackIndex(
                    (i) => (i - 1 + PREVIEW_TRACKS.length) % PREVIEW_TRACKS.length,
                  )
                }
                className="cursor-pointer"
                style={{ color: effectiveVars.muted }}
              >
                <SkipBack className="h-3.5 w-3.5" />
              </button>
              <button
                type="button"
                aria-label={isPlaying ? "Pause" : "Play"}
                onClick={() => setIsPlaying((p) => !p)}
                className="inline-flex h-6 w-6 cursor-pointer items-center justify-center"
                style={primaryBtnStyle}
              >
                {isPlaying ? (
                  <Pause className="h-3 w-3 fill-current" />
                ) : (
                  <Play className="h-3 w-3 translate-x-[0.5px] fill-current" />
                )}
              </button>
              <button
                type="button"
                aria-label="Next track"
                onClick={() =>
                  setActiveTrackIndex((i) => (i + 1) % PREVIEW_TRACKS.length)
                }
                className="cursor-pointer"
                style={{ color: effectiveVars.muted }}
              >
                <SkipForward className="h-3.5 w-3.5" />
              </button>
            </div>

            <div className="flex w-full items-center gap-1.5 font-mono text-[9px] tabular-nums">
              <span style={{ color: effectiveVars.faint }}>1:52</span>
              <div className="relative w-full">
                {miniEqExt && (
                  <div
                    className="pointer-events-none mb-0.5 flex h-3 w-full items-end gap-[2px]"
                    style={{ opacity: isPlaying ? 1 : 0.42 }}
                    aria-hidden="true"
                  >
                    {Array.from({ length: 28 }).map((_, i) => {
                      const barNorm = (i + 0.5) / 28;
                      const progNorm = progressPercent / 100;
                      const visible = barNorm <= progNorm;
                      const dist = Math.max(0, progNorm - barNorm);
                      const edge = Math.max(0, 1 - dist / 0.18);
                      const eqSample = eqHeights[i % eqHeights.length] ?? 0.4;
                      const contour =
                        0.34 + 0.28 * Math.abs(Math.sin(i * 0.72 + activeTrackIndex));
                      const scale = visible
                        ? Math.max(
                            0.18,
                            Math.min(
                              1,
                              contour * (1 - edge * 0.55) + eqSample * (0.28 + edge * 0.72),
                            ),
                          )
                        : 0;
                      return (
                        <span
                          key={i}
                          className="h-full flex-1 origin-bottom rounded-t-[1px]"
                          style={{
                            backgroundColor: effectiveVars.accent,
                            opacity: visible ? 0.72 + edge * 0.28 : 0,
                            transform: `scaleY(${scale.toFixed(2)})`,
                          }}
                        />
                      );
                    })}
                  </div>
                )}
                <div
                  role="slider"
                  tabIndex={0}
                  aria-label="Seek preview"
                  aria-valuemin={0}
                  aria-valuemax={100}
                  aria-valuenow={progressPercent}
                  onClick={(e) => {
                    const r = e.currentTarget.getBoundingClientRect();
                    if (r.width > 0) {
                      setProgressPercent(
                        Math.round(
                          Math.max(
                            0,
                            Math.min(100, ((e.clientX - r.left) / r.width) * 100),
                          ),
                        ),
                      );
                    }
                  }}
                  onKeyDown={(e) => {
                    if (e.key === "ArrowRight")
                      setProgressPercent((p) => Math.min(100, p + 5));
                    if (e.key === "ArrowLeft")
                      setProgressPercent((p) => Math.max(0, p - 5));
                  }}
                  className={`relative w-full cursor-pointer rounded-full ${
                    sleekSeekExt ? "h-1.5" : "h-1"
                  }`}
                  style={{ backgroundColor: "rgba(255,255,255,0.16)" }}
                >
                  <div
                    className="absolute left-0 top-0 h-full rounded-full"
                    style={{
                      width: `${progressPercent}%`,
                      background: seekFillBg,
                      boxShadow: seekShadow,
                    }}
                  />
                </div>
              </div>
              <span style={{ color: effectiveVars.faint }}>
                {activeTrack.duration}
              </span>
            </div>
          </div>

          {/* Right: Lyrics, Sleep Timer, Volume + % Pill */}
          <div className="flex items-center gap-2">
            <button
              type="button"
              aria-label="Toggle lyrics"
              onClick={() => setLyricsActive((l) => !l)}
              className="cursor-pointer"
              style={{
                color: lyricsActive
                  ? effectiveVars.accent
                  : effectiveVars.muted,
              }}
            >
              <Mic2 className="h-3.5 w-3.5" />
            </button>
            {sleepTimer && (
              <span
                className="inline-flex items-center gap-0.5 rounded-full px-1.5 py-0.5 font-mono text-[9px]"
                style={{
                  color: effectiveVars.accent,
                  backgroundColor: effectiveVars.heroGlow,
                }}
              >
                <Clock className="h-2.5 w-2.5" />
                30m
              </span>
            )}
            <Volume2
              className="h-3.5 w-3.5"
              style={{ color: effectiveVars.muted }}
            />
            <div
              onWheel={(e) => {
                e.preventDefault();
                setVolumePercent((p) =>
                  Math.max(0, Math.min(100, p + (e.deltaY < 0 ? 4 : -4))),
                );
              }}
              className="relative h-1 w-12 cursor-pointer rounded-full"
              style={{ backgroundColor: "rgba(255,255,255,0.16)" }}
            >
              <div
                className="h-full rounded-full"
                style={{
                  width: `${volumePercent}%`,
                  backgroundColor: effectiveVars.fg,
                }}
              />
            </div>
            {volumePill && (
              <span
                className="min-w-[26px] text-right font-mono text-[10px] tabular-nums"
                style={{ color: effectiveVars.muted }}
              >
                {volumePercent}%
              </span>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
