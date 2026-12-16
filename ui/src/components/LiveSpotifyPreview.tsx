import { useState } from "react";
import { motion } from "framer-motion";
import {
  Disc3,
  Heart,
  Home,
  Library,
  Mic2,
  Pause,
  Play,
  Search,
  SkipBack,
  SkipForward,
  Sparkles,
  Volume2,
  Zap,
} from "lucide-react";
import { SPRING_INSTANT, SPRING_SNAPPY } from "../motion/springs";
import { getThemePreset } from "../themes/presets";

export interface LiveSpotifyPreviewProps {
  themeId: string;
  enabledExtensions?: readonly string[];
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

export function LiveSpotifyPreview({
  themeId,
  enabledExtensions = [],
  reducedMotion = false,
  className = "",
}: LiveSpotifyPreviewProps) {
  const preset = getThemePreset(themeId);
  const v = preset.previewVars;

  const [isPlaying, setIsPlaying] = useState(true);
  const [activeTrackIndex, setActiveTrackIndex] = useState(0);
  const [likedIds, setLikedIds] = useState<string[]>(["t1", "t3"]);
  const [progressPercent, setProgressPercent] = useState(42);

  const compactSidebar = enabledExtensions.includes("compact-sidebar");
  const cleanBloat = enabledExtensions.includes("clean-bloat");
  const antiLag = enabledExtensions.includes("anti-lag-canvas");
  const gpuMotion = enabledExtensions.includes("gpu-120hz-motion");
  const lyricsFocus = enabledExtensions.includes("lyrics-focus");

  const activeTrack = PREVIEW_TRACKS[activeTrackIndex] ?? PREVIEW_TRACKS[0];
  const transition = reducedMotion ? SPRING_INSTANT : SPRING_SNAPPY;

  const toggleLike = (id: string) => {
    setLikedIds((prev) =>
      prev.includes(id) ? prev.filter((item) => item !== id) : [...prev, id],
    );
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
        className="flex items-center justify-between gap-3 border-b px-3.5 py-2.5"
        style={{
          backgroundColor: v.sidebar,
          borderColor: v.border,
        }}
      >
        <div className="flex items-center gap-1.5">
          <span
            className="h-2.5 w-2.5 rounded-full"
            style={{ backgroundColor: v.faint, opacity: 0.55 }}
          />
          <span
            className="h-2.5 w-2.5 rounded-full"
            style={{ backgroundColor: v.faint, opacity: 0.4 }}
          />
          <span
            className="h-2.5 w-2.5 rounded-full"
            style={{ backgroundColor: v.faint, opacity: 0.25 }}
          />
          <span
            className="ml-2 font-mono text-[10px] tracking-tight"
            style={{ color: v.muted }}
          >
            Spotify Desktop · {preset.name}
          </span>
        </div>

        <div className="flex items-center gap-1.5">
          {antiLag && (
            <span
              className="inline-flex items-center gap-1 rounded-full px-2 py-0.5 font-mono text-[10px]"
              style={{
                backgroundColor: v.elevated,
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
                backgroundColor: v.elevated,
                color: v.fg,
                border: `1px solid ${v.border}`,
              }}
            >
              120Hz
            </span>
          )}
          {!cleanBloat && (
            <span
              className="rounded-full px-2 py-0.5 text-[10px] font-medium"
              style={{
                backgroundColor: v.elevated,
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
      <div className="flex min-h-[252px]">
        {/* Mini Sidebar */}
        <motion.aside
          layout={!reducedMotion}
          transition={transition}
          className={`flex shrink-0 flex-col justify-between border-r p-2.5 ${
            compactSidebar ? "w-13 items-center" : "w-40"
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
                    backgroundColor: item.active ? v.elevated : "transparent",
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
              <div className="flex items-center gap-1 font-medium" style={{ color: v.fg }}>
                <Sparkles className="h-2.5 w-2.5" style={{ color: v.accent }} />
                Friend Activity
              </div>
              <p className="mt-0.5 text-[9px]" style={{ color: v.faint }}>
                Hidden when Clean Bloat is enabled
              </p>
            </div>
          )}
        </motion.aside>

        {/* Main Playlist Pane */}
        <div
          className="flex min-w-0 flex-1 flex-col"
          style={{ backgroundColor: v.surface }}
        >
          {/* Playlist Hero */}
          <div
            className="flex items-center justify-between gap-3 border-b px-4 py-3.5"
            style={{
              borderColor: v.border,
              backgroundImage: `linear-gradient(135deg, ${v.heroGlow} 0%, transparent 72%)`,
            }}
          >
            <div className="flex min-w-0 items-center gap-3">
              <div
                className="flex h-12 w-12 shrink-0 items-center justify-center rounded-lg border"
                style={{
                  backgroundColor: v.elevated,
                  borderColor: v.border,
                }}
              >
                <Disc3 className="h-6 w-6" style={{ color: v.accent }} />
              </div>
              <div className="min-w-0">
                <div
                  className="font-mono text-[9px] uppercase tracking-wider"
                  style={{ color: v.muted }}
                >
                  Patched Playlist
                </div>
                <div className="truncate text-sm font-semibold tracking-tight">
                  Night Drive 120Hz
                </div>
                <div className="truncate text-[11px]" style={{ color: v.muted }}>
                  4 tracks · 14 min · {preset.name}
                </div>
              </div>
            </div>

            <div className="flex shrink-0 items-center gap-2">
              {lyricsFocus && (
                <span
                  className="inline-flex items-center gap-1 rounded-full px-2.5 py-1 text-[10px] font-medium"
                  style={{
                    backgroundColor: v.elevated,
                    color: v.accent,
                    border: `1px solid ${v.border}`,
                  }}
                >
                  <Mic2 className="h-3 w-3" />
                  Lyrics
                </span>
              )}
              <motion.button
                type="button"
                whileTap={reducedMotion ? undefined : { scale: 0.94 }}
                transition={transition}
                onClick={() => setIsPlaying((prev) => !prev)}
                aria-label={isPlaying ? "Pause preview" : "Play preview"}
                className="flex h-8 w-8 cursor-pointer items-center justify-center rounded-full"
                style={{
                  backgroundColor: v.accent,
                  color: v.onAccent,
                }}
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
                    backgroundColor: isCurrent ? v.elevated : "transparent",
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

      {/* Bottom Mini Player Bar */}
      <div
        className="flex items-center justify-between gap-4 border-t px-3.5 py-2"
        style={{
          backgroundColor: v.sidebar,
          borderColor: v.border,
        }}
      >
        <div className="flex min-w-0 flex-1 items-center gap-2.5">
          <div
            className="flex h-7 w-7 shrink-0 items-center justify-center rounded-md border"
            style={{
              backgroundColor: v.elevated,
              borderColor: v.border,
            }}
          >
            <Disc3 className="h-3.5 w-3.5" style={{ color: v.accent }} />
          </div>
          <div className="min-w-0">
            <div className="truncate text-[11px] font-medium">{activeTrack.title}</div>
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
                    (prev - 1 + PREVIEW_TRACKS.length) % PREVIEW_TRACKS.length,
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
                setActiveTrackIndex((prev) => (prev + 1) % PREVIEW_TRACKS.length)
              }
              className="cursor-pointer"
              style={{ color: v.muted }}
            >
              <SkipForward className="h-3 w-3" />
            </button>
          </div>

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
                Math.min(1, (e.clientX - rect.left) / Math.max(1, rect.width)),
              );
              setProgressPercent(Math.round(ratio * 100));
            }}
            className="h-1 w-full max-w-[200px] cursor-pointer overflow-hidden rounded-full"
            style={{ backgroundColor: v.elevated }}
          >
            <div
              className="h-full rounded-full transition-all"
              style={{
                width: `${progressPercent}%`,
                backgroundColor: v.accent,
              }}
            />
          </div>
        </div>

        {/* Right Volume */}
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
  );
}
