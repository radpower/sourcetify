import { useState, type CSSProperties } from "react";
import { motion } from "framer-motion";
import {
  Crown,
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
  Sparkles,
  Volume2,
  Zap,
} from "lucide-react";
import { SPRING_INSTANT, SPRING_SNAPPY } from "../motion/springs";
import {
  getProfileBannerVisual,
  getThemePreset,
  sanitizeBannerUrl,
  type SpotifyPreviewVars,
} from "../themes/presets";

export interface LiveSpotifyPreviewProps {
  themeId: string;
  enabledExtensions?: readonly string[];
  playerBarStyle?: string;
  buttonStyle?: string;
  profileBannerPreset?: string;
  profileBannerUrl?: string | null;
  pfpFrameStyle?: string;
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
}

const PREVIEW_TRACKS: readonly PreviewTrack[] = [
  {
    id: "t1",
    title: "Midnight Frame (120Hz Mix)",
    artist: "Obsidian Audio",
    album: "Zero Latency",
    duration: "3:42",
  },
  {
    id: "t2",
    title: "Emerald Signal",
    artist: "Sourcetify Collective",
    album: "Clean Architecture",
    duration: "4:11",
  },
  {
    id: "t3",
    title: "Glass Hairline",
    artist: "Noir Circuits",
    album: "Superino Sessions",
    duration: "2:58",
  },
  {
    id: "t4",
    title: "Subpixel Drift",
    artist: "Kuro & Vex",
    album: "Dark Canvas",
    duration: "3:27",
  },
];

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
        boxShadow: `0 0 18px ${v.heroGlow}, 0 0 6px ${v.accent}`,
      };
    case "squircle-sharp":
      return {
        borderRadius: "8px",
        backgroundColor: v.accent,
        color: v.onAccent,
      };
    case "outline-editorial":
      return {
        borderRadius: "6px",
        backgroundColor: "transparent",
        color: v.accent,
        border: `1.5px solid ${v.accent}`,
      };
    case "tactile-3d":
      return {
        borderRadius: "10px",
        backgroundColor: v.accent,
        color: v.onAccent,
        boxShadow: `0 3px 0 ${v.accentHover}, 0 6px 12px rgba(0, 0, 0, 0.35)`,
      };
    case "cyber-chamfer":
      return {
        borderRadius: "0px",
        backgroundColor: v.accent,
        color: v.onAccent,
        clipPath:
          "polygon(7px 0, 100% 0, 100% calc(100% - 7px), calc(100% - 7px) 100%, 0 100%, 0 7px)",
        boxShadow: `0 0 14px ${v.heroGlow}`,
      };
    case "retro-arcade":
      return {
        borderRadius: "2px",
        backgroundColor: v.accent,
        color: v.onAccent,
        border: `1.5px solid ${v.fg}`,
        boxShadow: "2px 2px 0px rgba(0, 0, 0, 0.85)",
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

function resolveSecondaryButtonCss(
  buttonStyle: string,
  v: SpotifyPreviewVars,
): CSSProperties {
  switch (buttonStyle) {
    case "squircle-sharp":
      return {
        borderRadius: "7px",
        backgroundColor: v.elevated,
        color: v.fg,
        border: `1px solid ${v.border}`,
      };
    case "outline-editorial":
      return {
        borderRadius: "4px",
        backgroundColor: "transparent",
        color: v.fg,
        border: `1px solid ${v.border}`,
      };
    case "tactile-3d":
      return {
        borderRadius: "8px",
        backgroundColor: v.elevated,
        color: v.fg,
        border: `1px solid ${v.border}`,
        boxShadow: "0 2px 0 rgba(0,0,0,0.45)",
      };
    case "pill-glow":
      return {
        borderRadius: "9999px",
        backgroundColor: v.elevated,
        color: v.accent,
        border: `1px solid ${v.border}`,
        boxShadow: `0 0 12px ${v.heroGlow}`,
      };
    case "cyber-chamfer":
      return {
        borderRadius: "0px",
        backgroundColor: v.elevated,
        color: v.accent,
        border: `1px solid ${v.accent}`,
        clipPath:
          "polygon(6px 0, 100% 0, 100% calc(100% - 6px), calc(100% - 6px) 100%, 0 100%, 0 6px)",
      };
    case "retro-arcade":
      return {
        borderRadius: "2px",
        backgroundColor: v.elevated,
        color: v.fg,
        border: `1px solid ${v.fg}`,
        boxShadow: "2px 2px 0px rgba(0, 0, 0, 0.75)",
      };
    case "stock":
    default:
      return {
        borderRadius: "9999px",
        backgroundColor: v.elevated,
        color: v.fg,
        border: `1px solid ${v.border}`,
      };
  }
}

export function LiveSpotifyPreview({
  themeId,
  enabledExtensions = [],
  playerBarStyle = "neon-pulse",
  buttonStyle = "squircle-sharp",
  profileBannerPreset = "emerald-aurora",
  profileBannerUrl = null,
  pfpFrameStyle = "emerald-ring",
  customCss = "",
  reducedMotion = false,
  className = "",
}: LiveSpotifyPreviewProps) {
  const preset = getThemePreset(themeId);
  const v = preset.previewVars;

  const [isPlaying, setIsPlaying] = useState(true);
  const [activeTrackIndex, setActiveTrackIndex] = useState(0);
  const [likedIds, setLikedIds] = useState<string[]>(["t1", "t3"]);
  const [progressPercent, setProgressPercent] = useState(48);

  const compactSidebar = enabledExtensions.includes("compact-sidebar");
  const cleanBloat = enabledExtensions.includes("clean-bloat");
  const antiLag = enabledExtensions.includes("anti-lag-canvas");
  const gpuMotion = enabledExtensions.includes("gpu-120hz-motion");
  const lyricsFocus = enabledExtensions.includes("lyrics-focus");
  const animatedCoverGlow = enabledExtensions.includes("animated-cover-glow");
  const miniEqExt = enabledExtensions.includes("mini-eq-visualizer");
  const sleekSeekExt = enabledExtensions.includes("sleek-progress-tooltip");
  const oledBlackCards = enabledExtensions.includes("oled-pure-black-cards");

  const activeTrack = PREVIEW_TRACKS[activeTrackIndex] ?? PREVIEW_TRACKS[0];
  const transition = reducedMotion ? SPRING_INSTANT : SPRING_SNAPPY;

  const safeCustomBanner = sanitizeBannerUrl(profileBannerUrl);
  const bannerVisual = getProfileBannerVisual(profileBannerPreset);
  const hasBannerImage = safeCustomBanner !== null;
  const hasAnyBanner = hasBannerImage || profileBannerPreset !== "none";

  const bannerStyle: CSSProperties = hasBannerImage
    ? {
        backgroundImage: `linear-gradient(180deg, rgba(0, 0, 0, 0.22) 0%, ${v.surface} 100%), url("${safeCustomBanner}")`,
        backgroundSize: "cover",
        backgroundPosition: "center",
      }
    : profileBannerPreset === "cyber-grid" ||
        profileBannerPreset === "cyberpunk-nightcity"
      ? {
          backgroundImage: bannerVisual.backgroundImage,
          backgroundSize: "18px 18px, 18px 18px, 100% 100%",
        }
      : profileBannerPreset === "none"
        ? {
            backgroundImage: `linear-gradient(135deg, ${v.heroGlow} 0%, transparent 72%)`,
          }
        : {
            backgroundImage: bannerVisual.backgroundImage,
          };

  const primaryBtnStyle = resolvePrimaryButtonCss(buttonStyle, v);
  const secondaryBtnStyle = resolveSecondaryButtonCss(buttonStyle, v);

  const cardSurface = oledBlackCards && !preset.isLight ? v.canvas : v.elevated;
  const showEqBars =
    (playerBarStyle === "spectrum-eq" || miniEqExt) && isPlaying;
  const spinVinyl =
    playerBarStyle === "vinyl-spin" && isPlaying && !reducedMotion;

  const isLightsaberBar =
    playerBarStyle === "lightsaber-jedi" ||
    playerBarStyle === "lightsaber-sith";

  const toggleLike = (id: string) => {
    setLikedIds((prev) =>
      prev.includes(id) ? prev.filter((item) => item !== id) : [...prev, id],
    );
  };

  const renderAvatarWithFrame = () => {
    const isSquareBadge =
      pfpFrameStyle === "pixel-badge" || pfpFrameStyle === "cyber-hud";
    const avatarRadius =
      pfpFrameStyle === "pixel-badge"
        ? "rounded-lg"
        : pfpFrameStyle === "cyber-hud"
          ? "rounded-md"
          : "rounded-full";
    const shouldAnimateRing = !reducedMotion;

    let ringBg = "transparent";
    let ringAnim: string | undefined;
    let ringBorder = `1px solid ${v.border}`;
    let ringGlow: string | undefined;

    switch (pfpFrameStyle) {
      case "emerald-ring":
        ringBg = v.accent;
        ringBorder = "none";
        ringGlow = `0 0 12px ${v.heroGlow}`;
        break;
      case "neon-rotate":
        ringBg = `conic-gradient(from 0deg, ${v.accent}, ${v.accentHover}, transparent 55%, ${v.accent})`;
        ringBorder = "none";
        ringAnim = shouldAnimateRing
          ? "sourcetify-ring-rotate 3.2s linear infinite"
          : undefined;
        ringGlow = `0 0 14px ${v.heroGlow}`;
        break;
      case "gold-crown":
        ringBg = "linear-gradient(135deg, #f6d365 0%, #fda085 100%)";
        ringBorder = "none";
        ringGlow = "0 0 12px rgba(246, 211, 101, 0.32)";
        break;
      case "holo-prism":
        ringBg =
          "conic-gradient(from 45deg, #7fe3c4, #7cd8e6, #b79cff, #f4a46c, #7fe3c4)";
        ringBorder = "none";
        ringAnim = shouldAnimateRing
          ? "sourcetify-ring-rotate 4.5s linear infinite"
          : undefined;
        ringGlow = "0 0 14px rgba(183, 156, 255, 0.3)";
        break;
      case "pixel-badge":
        ringBg = v.accent;
        ringBorder = `1px solid ${v.fg}`;
        break;
      case "saber-duel":
        ringBg =
          "conic-gradient(from 0deg, #2ef78a 0deg 165deg, #ffffff 175deg, #ff2a3c 185deg 350deg, #ffffff 360deg)";
        ringBorder = "none";
        ringAnim = shouldAnimateRing
          ? "sourcetify-ring-rotate 3s linear infinite"
          : undefined;
        ringGlow =
          "0 0 12px rgba(46, 247, 138, 0.35), 0 0 12px rgba(255, 42, 60, 0.35)";
        break;
      case "beskar-steel":
        ringBg =
          "linear-gradient(135deg, #f3f4f6 0%, #6b7280 35%, #e5e7eb 65%, #374151 100%)";
        ringBorder = "1px solid rgba(255,255,255,0.45)";
        ringGlow = "0 0 10px rgba(229, 231, 235, 0.25)";
        break;
      case "cyber-hud":
        ringBg = "transparent";
        ringBorder = "2px dashed #00f0ff";
        ringAnim = shouldAnimateRing
          ? "sourcetify-cyber-hud 5.5s linear infinite"
          : undefined;
        ringGlow = "0 0 12px rgba(0, 240, 255, 0.32)";
        break;
      case "sakura-halo":
        ringBg = "linear-gradient(135deg, #f4a8c4 0%, #f9d5e5 50%, #ebbcba 100%)";
        ringBorder = "none";
        ringGlow = "0 0 14px rgba(244, 168, 196, 0.42)";
        break;
      case "none":
      default:
        ringBg = v.elevated;
        break;
    }

    return (
      <div className="relative h-12 w-12 shrink-0">
        <div
          className={`absolute inset-0 ${isSquareBadge ? avatarRadius : "rounded-full"}`}
          style={{
            background: ringBg,
            border: ringBorder,
            boxShadow: ringGlow,
            animation: ringAnim,
          }}
        />
        <div
          className={`absolute inset-[2.5px] flex items-center justify-center font-brand text-sm font-bold ${avatarRadius}`}
          style={{
            backgroundColor: cardSurface,
            color: v.fg,
            border: `1.5px solid ${v.surface}`,
          }}
        >
          S
        </div>

        {pfpFrameStyle === "gold-crown" && (
          <span
            className="absolute -top-1.5 -right-1 flex h-4 w-4 items-center justify-center rounded-full"
            style={{
              backgroundColor: "#f2c477",
              color: "#1b1102",
              border: `1px solid ${v.surface}`,
            }}
            title="Gold Crown Frame"
          >
            <Crown className="h-2.5 w-2.5" />
          </span>
        )}

        {pfpFrameStyle === "pixel-badge" && (
          <span
            className="absolute -right-1 -bottom-1 rounded px-1 py-0.2 font-mono text-[8px] font-bold uppercase"
            style={{
              backgroundColor: v.accent,
              color: v.onAccent,
              border: `1px solid ${v.surface}`,
            }}
          >
            FX
          </span>
        )}

        {pfpFrameStyle === "cyber-hud" && (
          <span
            className="absolute -right-1 -bottom-1 rounded-xs px-1 font-mono text-[7px] font-bold uppercase"
            style={{
              backgroundColor: "#fcee0a",
              color: "#090a10",
              border: `1px solid ${v.surface}`,
            }}
          >
            HUD
          </span>
        )}

        {pfpFrameStyle === "sakura-halo" && (
          <span
            className="absolute -top-1 -right-1 h-3 w-3 rounded-full"
            style={{
              backgroundColor: "#f4a8c4",
              border: `1.5px solid ${v.surface}`,
              boxShadow: "0 0 8px rgba(244, 168, 196, 0.8)",
            }}
          />
        )}
      </div>
    );
  };

  const renderPlayerBarContainerStyle = (): CSSProperties => {
    const base: CSSProperties = {
      backgroundColor: playerBarStyle === "glass-pill" ? v.elevated : v.sidebar,
      borderColor: v.border,
    };

    if (playerBarStyle === "aurora-sweep") {
      return {
        ...base,
        backgroundImage: `linear-gradient(90deg, transparent 0%, ${v.heroGlow} 45%, rgba(124, 216, 230, 0.16) 70%, transparent 100%)`,
        backgroundSize: "200% 100%",
        animation: !reducedMotion
          ? "sourcetify-aurora-sweep 5s ease infinite"
          : undefined,
      };
    }

    if (playerBarStyle === "hyperspace-jump") {
      return {
        ...base,
        backgroundImage:
          "repeating-linear-gradient(90deg, rgba(139, 233, 253, 0.16) 0px, rgba(139, 233, 253, 0.16) 2px, transparent 2px, transparent 20px), linear-gradient(90deg, rgba(8, 16, 36, 0.72), rgba(4, 8, 22, 0.9))",
        backgroundSize: "200% 100%",
        animation:
          isPlaying && !reducedMotion
            ? "sourcetify-hyperspace 2.6s linear infinite"
            : undefined,
      };
    }

    if (playerBarStyle === "synthwave-outrun") {
      return {
        ...base,
        backgroundImage:
          "linear-gradient(90deg, rgba(255, 42, 133, 0.14) 0%, rgba(255, 158, 0, 0.12) 50%, rgba(0, 240, 255, 0.14) 100%)",
      };
    }

    if (playerBarStyle === "cyberpunk-glitch") {
      return {
        ...base,
        borderColor: "rgba(0, 240, 255, 0.25)",
        backgroundImage:
          "linear-gradient(90deg, rgba(252, 238, 10, 0.08), transparent 45%, rgba(0, 240, 255, 0.10))",
      };
    }

    return base;
  };

  const renderProgressFillStyle = (): CSSProperties => {
    switch (playerBarStyle) {
      case "lightsaber-jedi":
        return {
          width: `${progressPercent}%`,
          background: "linear-gradient(90deg, #16c768 0%, #2ef78a 60%, #eafff4 100%)",
          boxShadow: "0 0 12px #2ef78a, 0 0 4px #ffffff",
          animation:
            isPlaying && !reducedMotion
              ? "sourcetify-saber-hum 1.8s ease-in-out infinite"
              : undefined,
        };
      case "lightsaber-sith":
        return {
          width: `${progressPercent}%`,
          background: "linear-gradient(90deg, #b80f22 0%, #ff2a3c 60%, #ffd4d8 100%)",
          boxShadow: "0 0 12px #ff2a3c, 0 0 4px #ff9aa2",
          animation:
            isPlaying && !reducedMotion
              ? "sourcetify-saber-hum 1.6s ease-in-out infinite"
              : undefined,
        };
      case "hyperspace-jump":
        return {
          width: `${progressPercent}%`,
          background: "linear-gradient(90deg, #38bdf8 0%, #bae6fd 80%, #ffffff 100%)",
          boxShadow: "0 0 10px rgba(139, 233, 253, 0.85)",
        };
      case "cyberpunk-glitch":
        return {
          width: `${progressPercent}%`,
          background: "linear-gradient(90deg, #fcee0a 0%, #00f0ff 100%)",
          boxShadow: "0 0 10px rgba(252, 238, 10, 0.65)",
          animation:
            isPlaying && !reducedMotion
              ? "sourcetify-glitch 3.2s steps(2, end) infinite"
              : undefined,
        };
      case "synthwave-outrun":
        return {
          width: `${progressPercent}%`,
          background:
            "linear-gradient(90deg, #ff2a85 0%, #ff9e00 55%, #00f0ff 100%)",
          boxShadow: "0 0 10px rgba(255, 42, 133, 0.6)",
        };
      case "arcade-8bit":
        return {
          width: `${progressPercent}%`,
          backgroundImage: `repeating-linear-gradient(90deg, ${v.accent} 0px, ${v.accent} 6px, transparent 6px, transparent 9px)`,
          borderRadius: "0px",
        };
      case "neon-pulse":
        return {
          width: `${progressPercent}%`,
          backgroundColor: v.accent,
          boxShadow: `0 0 8px ${v.accent}`,
        };
      default:
        return {
          width: `${progressPercent}%`,
          backgroundColor: v.accent,
        };
    }
  };

  return (
    <div
      className={`overflow-hidden rounded-xl border transition-colors ${className}`}
      style={{
        backgroundColor: v.canvas,
        borderColor: v.border,
        color: v.fg,
      }}
    >
      {/* Mini Spotify Top Chrome */}
      <div
        className="flex items-center justify-between gap-2 border-b px-3.5 py-2.5"
        style={{
          backgroundColor: v.sidebar,
          borderColor: v.border,
        }}
      >
        <div className="flex min-w-0 items-center gap-1.5">
          <span
            className="h-2.5 w-2.5 shrink-0 rounded-full"
            style={{ backgroundColor: v.faint, opacity: 0.55 }}
          />
          <span
            className="h-2.5 w-2.5 shrink-0 rounded-full"
            style={{ backgroundColor: v.faint, opacity: 0.4 }}
          />
          <span
            className="h-2.5 w-2.5 shrink-0 rounded-full"
            style={{ backgroundColor: v.faint, opacity: 0.25 }}
          />
          <span
            className="ml-2 truncate font-mono text-[10px] tracking-tight"
            style={{ color: v.muted }}
          >
            Spotify · {preset.name}
          </span>
        </div>

        <div className="flex shrink-0 items-center gap-1.5">
          {antiLag && (
            <span
              className="inline-flex items-center gap-1 rounded-full px-2 py-0.5 font-mono text-[10px]"
              style={{
                backgroundColor: cardSurface,
                color: v.accent,
                border: `1px solid ${v.border}`,
              }}
            >
              <Zap className="h-2.5 w-2.5" />
              Anti-Lag
            </span>
          )}
          {gpuMotion && (
            <span
              className="inline-flex items-center gap-1 rounded-full px-2 py-0.5 font-mono text-[10px]"
              style={{
                backgroundColor: cardSurface,
                color: v.fg,
                border: `1px solid ${v.border}`,
              }}
            >
              120Hz
            </span>
          )}
          {customCss.trim().length > 0 && (
            <span
              className="rounded-full px-2 py-0.5 font-mono text-[10px]"
              style={{
                backgroundColor: cardSurface,
                color: v.accent,
                border: `1px solid ${v.border}`,
              }}
            >
              +CSS
            </span>
          )}
          {!cleanBloat && (
            <span
              className="hidden rounded-full px-2 py-0.5 text-[10px] font-medium sm:inline-block"
              style={{
                backgroundColor: cardSurface,
                color: v.muted,
                border: `1px solid ${v.border}`,
              }}
            >
              Explore Premium
            </span>
          )}
        </div>
      </div>

      {/* Main Split Body */}
      <div className="flex min-h-[268px]">
        {/* Mini Sidebar */}
        <motion.aside
          layout={!reducedMotion}
          transition={transition}
          className={`flex shrink-0 flex-col justify-between border-r p-2.5 ${
            compactSidebar ? "w-13 items-center" : "w-38"
          }`}
          style={{
            backgroundColor: v.sidebar,
            borderColor: v.border,
          }}
        >
          <div className="space-y-1">
            {[
              { icon: Home, label: "Home", active: false },
              { icon: Search, label: "Search", active: false },
              { icon: Library, label: "Your Library", active: true },
            ].map((item) => {
              const Icon = item.icon;
              return (
                <div
                  key={item.label}
                  className={`flex items-center gap-2.5 rounded-lg px-2 py-1.5 text-xs ${
                    compactSidebar ? "justify-center" : ""
                  }`}
                  style={{
                    backgroundColor: item.active ? cardSurface : "transparent",
                    color: item.active ? v.fg : v.muted,
                  }}
                >
                  <Icon
                    className="h-3.5 w-3.5 shrink-0"
                    style={{ color: item.active ? v.accent : v.muted }}
                  />
                  {!compactSidebar && (
                    <span className="truncate font-medium">{item.label}</span>
                  )}
                </div>
              );
            })}

            {!compactSidebar && (
              <div
                className="mt-3 space-y-1 border-t pt-2.5"
                style={{ borderColor: v.border }}
              >
                <div
                  className="px-2 pb-1 font-mono text-[9px] uppercase tracking-wider"
                  style={{ color: v.faint }}
                >
                  Pinned Mixes
                </div>
                {["Night Drive 120", "Focus & Flow", "Liked Songs"].map(
                  (playlist, idx) => (
                    <div
                      key={playlist}
                      className="flex items-center gap-2 rounded-md px-2 py-1 text-[11px]"
                      style={{
                        color: idx === 0 ? v.fg : v.muted,
                        backgroundColor: idx === 0 ? v.surface : "transparent",
                      }}
                    >
                      <span
                        className="h-2 w-2 shrink-0 rounded-xs"
                        style={{
                          backgroundColor: idx === 0 ? v.accent : v.faint,
                        }}
                      />
                      <span className="truncate">{playlist}</span>
                    </div>
                  ),
                )}
              </div>
            )}
          </div>

          {!compactSidebar && !cleanBloat && (
            <div
              className="rounded-lg border p-2 text-[10px]"
              style={{
                backgroundColor: v.surface,
                borderColor: v.border,
                color: v.muted,
              }}
            >
              <div
                className="flex items-center gap-1 font-medium"
                style={{ color: v.fg }}
              >
                <Sparkles className="h-2.5 w-2.5" style={{ color: v.accent }} />
                Friend Activity
              </div>
              <p className="mt-0.5 text-[9px]" style={{ color: v.faint }}>
                Hidden with Clean Bloat
              </p>
            </div>
          )}
        </motion.aside>

        {/* Main Profile & Playlist Pane */}
        <div
          className="flex min-w-0 flex-1 flex-col"
          style={{ backgroundColor: v.surface }}
        >
          {/* Profile Banner + PFP Frame + Action Buttons Hero */}
          <div
            className="relative flex items-center justify-between gap-3 border-b px-4 py-3.5"
            style={{
              borderColor: v.border,
              ...bannerStyle,
            }}
          >
            <div className="flex min-w-0 items-center gap-3">
              {renderAvatarWithFrame()}
              <div className="min-w-0">
                <div className="flex items-center gap-1.5">
                  <span
                    className="font-mono text-[9px] uppercase tracking-wider"
                    style={{
                      color: hasAnyBanner ? "#e5e7eb" : v.muted,
                    }}
                  >
                    {hasBannerImage
                      ? "Custom Banner"
                      : bannerVisual.id === "none"
                        ? "Patched Profile"
                        : bannerVisual.label}
                  </span>
                </div>
                <div
                  className="truncate text-sm font-semibold tracking-tight"
                  style={{ color: hasAnyBanner ? "#ffffff" : v.fg }}
                >
                  Night Drive 120Hz
                </div>
                <div
                  className="truncate text-[11px]"
                  style={{ color: hasAnyBanner ? "#d1d5db" : v.muted }}
                >
                  {preset.name} · {buttonStyle}
                </div>
              </div>
            </div>

            <div className="flex shrink-0 items-center gap-2">
              {lyricsFocus && (
                <button
                  type="button"
                  aria-label="Lyrics focus mode"
                  className="inline-flex cursor-pointer items-center gap-1 px-2.5 py-1 text-[10px] font-medium"
                  style={secondaryBtnStyle}
                >
                  <Mic2 className="h-3 w-3" />
                  Lyrics
                </button>
              )}

              <button
                type="button"
                aria-label="Shuffle preview"
                className="hidden h-7 w-7 cursor-pointer items-center justify-center sm:inline-flex"
                style={secondaryBtnStyle}
              >
                <Shuffle className="h-3 w-3" />
              </button>

              <motion.button
                type="button"
                whileTap={reducedMotion ? undefined : { scale: 0.93 }}
                transition={transition}
                onClick={() => setIsPlaying((prev) => !prev)}
                aria-label={isPlaying ? "Pause preview" : "Play preview"}
                className="flex h-8 w-8 cursor-pointer items-center justify-center transition-all"
                style={primaryBtnStyle}
              >
                {isPlaying ? (
                  <Pause className="h-3.5 w-3.5 fill-current" />
                ) : (
                  <Play className="ml-0.5 h-3.5 w-3.5 fill-current" />
                )}
              </motion.button>
            </div>
          </div>

          {/* Track Rows */}
          <div className="flex-1 space-y-0.5 p-2">
            {PREVIEW_TRACKS.map((track, idx) => {
              const isCurrent = idx === activeTrackIndex;
              const isLiked = likedIds.includes(track.id);
              return (
                <div
                  key={track.id}
                  role="button"
                  tabIndex={0}
                  onClick={() => {
                    setActiveTrackIndex(idx);
                    setIsPlaying(true);
                  }}
                  onKeyDown={(e) => {
                    if (e.key === "Enter" || e.key === " ") {
                      e.preventDefault();
                      setActiveTrackIndex(idx);
                      setIsPlaying(true);
                    }
                  }}
                  className="flex cursor-pointer items-center justify-between gap-2 rounded-lg px-2.5 py-1.5 text-xs transition-colors"
                  style={{
                    backgroundColor: isCurrent ? cardSurface : "transparent",
                  }}
                >
                  <div className="flex min-w-0 items-center gap-2.5">
                    <span
                      className="w-4 shrink-0 text-center font-mono text-[10px] tabular-nums"
                      style={{ color: isCurrent ? v.accent : v.faint }}
                    >
                      {isCurrent && isPlaying ? "▶" : idx + 1}
                    </span>
                    <div className="min-w-0">
                      <div
                        className="truncate text-xs font-medium"
                        style={{ color: isCurrent ? v.accent : v.fg }}
                      >
                        {track.title}
                      </div>
                      <div
                        className="truncate text-[10px]"
                        style={{ color: v.muted }}
                      >
                        {track.artist}
                      </div>
                    </div>
                  </div>

                  <div className="flex shrink-0 items-center gap-2.5">
                    <span
                      className="hidden truncate text-[10px] sm:inline"
                      style={{ color: v.faint }}
                    >
                      {track.album}
                    </span>
                    <button
                      type="button"
                      aria-label={`Toggle like for ${track.title}`}
                      onClick={(e) => {
                        e.stopPropagation();
                        toggleLike(track.id);
                      }}
                      className="cursor-pointer rounded p-0.5"
                      style={{ color: isLiked ? v.accent : v.faint }}
                    >
                      <Heart
                        className={`h-3 w-3 ${isLiked ? "fill-current" : ""}`}
                      />
                    </button>
                    <span
                      className="w-8 text-right font-mono text-[10px] tabular-nums"
                      style={{ color: v.muted }}
                    >
                      {track.duration}
                    </span>
                  </div>
                </div>
              );
            })}
          </div>
        </div>
      </div>

      {/* Bottom Mini Player Bar (Adapts to all 12 playerBarStyle modes) */}
      <div
        style={{
          backgroundColor: v.sidebar,
          padding: playerBarStyle === "glass-pill" ? "6px 8px 8px" : "0",
          borderTop:
            playerBarStyle === "glass-pill" ? "none" : `1px solid ${v.border}`,
        }}
      >
        <div
          className={`relative flex items-center justify-between gap-3 overflow-hidden px-3.5 py-2 ${
            playerBarStyle === "glass-pill" ? "rounded-2xl border" : ""
          }`}
          style={renderPlayerBarContainerStyle()}
        >
          {/* Top Accent Rail for Neon Pulse & Cyberpunk Glitch */}
          {(playerBarStyle === "neon-pulse" ||
            playerBarStyle === "cyberpunk-glitch") && (
            <div
              className="pointer-events-none absolute top-0 right-0 left-0 h-[1.5px]"
              style={{
                background:
                  playerBarStyle === "cyberpunk-glitch"
                    ? "linear-gradient(90deg, #fcee0a 0%, #00f0ff 55%, #ff2a6d 100%)"
                    : v.accent,
                boxShadow:
                  playerBarStyle === "cyberpunk-glitch"
                    ? "0 0 10px rgba(0, 240, 255, 0.8)"
                    : `0 0 10px ${v.accent}`,
                animation:
                  isPlaying && !reducedMotion
                    ? playerBarStyle === "cyberpunk-glitch"
                      ? "sourcetify-glitch 3.2s steps(2, end) infinite"
                      : "sourcetify-neon-pulse 2.2s ease-in-out infinite"
                    : undefined,
              }}
            />
          )}

          {/* Left: Cover Art (Vinyl Spin or Cover Glow) + Track Info */}
          <div className="flex min-w-0 flex-1 items-center gap-2.5">
            <div
              className={`relative flex h-8 w-8 shrink-0 items-center justify-center border ${
                playerBarStyle === "vinyl-spin"
                  ? "rounded-full"
                  : playerBarStyle === "arcade-8bit"
                    ? "rounded-none"
                    : "rounded-md"
              }`}
              style={{
                backgroundColor: v.elevated,
                borderColor:
                  playerBarStyle === "vinyl-spin" ? v.accent : v.border,
                boxShadow: animatedCoverGlow
                  ? `0 0 14px ${v.heroGlow}`
                  : undefined,
                animation: spinVinyl
                  ? "sourcetify-vinyl-spin 5s linear infinite"
                  : undefined,
              }}
            >
              <Disc3 className="h-4 w-4" style={{ color: v.accent }} />
              {playerBarStyle === "vinyl-spin" && (
                <span
                  className="absolute h-1.5 w-1.5 rounded-full"
                  style={{ backgroundColor: v.canvas }}
                />
              )}
            </div>

            <div className="min-w-0">
              <div className="flex items-center gap-1.5">
                <span className="truncate text-[11px] font-medium">
                  {activeTrack.title}
                </span>
                {showEqBars && (
                  <span
                    className="inline-flex h-3 items-end gap-[2px]"
                    aria-label="Spectrum equalizer"
                  >
                    {[0, 0.14, 0.28, 0.1, 0.22].map((delay, barIdx) => (
                      <span
                        key={barIdx}
                        className="w-[2px] origin-bottom rounded-full"
                        style={{
                          height: "100%",
                          backgroundColor: v.accent,
                          animation: reducedMotion
                            ? undefined
                            : `sourcetify-eq-bar 0.75s ease-in-out ${delay}s infinite`,
                        }}
                      />
                    ))}
                  </span>
                )}
              </div>
              <div className="truncate text-[10px]" style={{ color: v.muted }}>
                {activeTrack.artist}
              </div>
            </div>
          </div>

          {/* Center Controls + Seekbar */}
          <div className="flex flex-[1.3] flex-col items-center gap-1">
            <div className="flex items-center gap-2.5">
              <button
                type="button"
                aria-label="Previous preview track"
                onClick={() =>
                  setActiveTrackIndex(
                    (prev) =>
                      (prev - 1 + PREVIEW_TRACKS.length) %
                      PREVIEW_TRACKS.length,
                  )
                }
                className="cursor-pointer"
                style={{ color: v.muted }}
              >
                <SkipBack className="h-3 w-3" />
              </button>
              <button
                type="button"
                aria-label={isPlaying ? "Pause" : "Play"}
                onClick={() => setIsPlaying((prev) => !prev)}
                className="flex h-6 w-6 cursor-pointer items-center justify-center rounded-full"
                style={{
                  backgroundColor: v.fg,
                  color: v.canvas,
                  borderRadius:
                    playerBarStyle === "arcade-8bit" ? "2px" : "9999px",
                }}
              >
                {isPlaying ? (
                  <Pause className="h-3 w-3 fill-current" />
                ) : (
                  <Play className="ml-0.5 h-3 w-3 fill-current" />
                )}
              </button>
              <button
                type="button"
                aria-label="Next preview track"
                onClick={() =>
                  setActiveTrackIndex(
                    (prev) => (prev + 1) % PREVIEW_TRACKS.length,
                  )
                }
                className="cursor-pointer"
                style={{ color: v.muted }}
              >
                <SkipForward className="h-3 w-3" />
              </button>
            </div>

            <div className="flex w-full max-w-[220px] items-center gap-1.5">
              {sleekSeekExt && (
                <span
                  className="font-mono text-[9px] tabular-nums"
                  style={{ color: v.accent }}
                >
                  1:33
                </span>
              )}

              {/* Lightsaber Metallic Hilt Cap */}
              {isLightsaberBar && (
                <span
                  className="h-2 w-3.5 shrink-0 rounded-xs border"
                  style={{
                    background:
                      playerBarStyle === "lightsaber-sith"
                        ? "linear-gradient(180deg, #4b5563 0%, #111827 50%, #374151 100%)"
                        : "linear-gradient(180deg, #e5e7eb 0%, #6b7280 50%, #d1d5db 100%)",
                    borderColor: "rgba(255,255,255,0.28)",
                  }}
                  title="Lightsaber Hilt"
                />
              )}

              <div
                role="slider"
                tabIndex={0}
                aria-label="Preview seekbar"
                aria-valuemin={0}
                aria-valuemax={100}
                aria-valuenow={progressPercent}
                onClick={(e) => {
                  const rect = e.currentTarget.getBoundingClientRect();
                  const ratio = Math.max(
                    0,
                    Math.min(
                      1,
                      (e.clientX - rect.left) / Math.max(1, rect.width),
                    ),
                  );
                  setProgressPercent(Math.round(ratio * 100));
                }}
                className={`flex-1 cursor-pointer overflow-hidden ${
                  playerBarStyle === "arcade-8bit"
                    ? "h-1.5 rounded-none"
                    : isLightsaberBar
                      ? "h-1.5 rounded-full"
                      : "h-1 rounded-full"
                }`}
                style={{ backgroundColor: v.elevated }}
              >
                <div
                  className={`h-full transition-all ${
                    playerBarStyle === "arcade-8bit"
                      ? "rounded-none"
                      : "rounded-full"
                  }`}
                  style={renderProgressFillStyle()}
                />
              </div>

              {sleekSeekExt && (
                <span
                  className="font-mono text-[9px] tabular-nums"
                  style={{ color: v.faint }}
                >
                  {activeTrack.duration}
                </span>
              )}
            </div>
          </div>

          {/* Right Volume + Active Play Bar Badge */}
          <div
            className="hidden flex-1 items-center justify-end gap-2 sm:flex"
            style={{ color: v.muted }}
          >
            <Volume2 className="h-3.5 w-3.5" />
            <div
              className="h-1 w-14 overflow-hidden rounded-full"
              style={{ backgroundColor: v.elevated }}
            >
              <div
                className="h-full w-3/4 rounded-full"
                style={{ backgroundColor: v.fg }}
              />
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
