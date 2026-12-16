import { useMemo, useState } from "react";
import { AnimatePresence, motion } from "framer-motion";
import {
  Activity,
  Clock,
  Copy,
  Cpu,
  Disc3,
  EyeOff,
  Gauge,
  Keyboard,
  Maximize2,
  Mic2,
  PanelLeftClose,
  Search,
  Sparkles,
  Square,
  Terminal,
  X,
  Zap,
} from "lucide-react";
import type { ExtensionMeta } from "../lib/tauri";
import {
  BENTO_ITEM,
  BENTO_STAGGER,
  SPRING_INSTANT,
  SPRING_MODAL,
  SPRING_SNAPPY,
} from "../motion/springs";

export interface ExtensionsViewProps {
  extensions: readonly ExtensionMeta[];
  enabledExtensions: readonly string[];
  reducedMotion: boolean;
  isPatching: boolean;
  hasPendingChanges: boolean;
  onToggleExtension: (id: string) => void;
  onApplyPatch: () => void;
}

const CATEGORIES = [
  "All",
  "Anti-Lag",
  "Visual 120Hz",
  "Player & FX",
  "Clean UI",
  "Power Tools",
] as const;

type CategoryFilter = (typeof CATEGORIES)[number];

const ANTI_LAG_PACK_IDS = [
  "anti-lag-canvas",
  "gpu-120hz-motion",
  "clean-bloat",
  "compact-sidebar",
  "hide-podcasts-audiobooks",
  "oled-pure-black-cards",
] as const;

const VISUAL_FX_PACK_IDS = [
  "animated-cover-glow",
  "mini-eq-visualizer",
  "sleek-progress-tooltip",
  "lyrics-focus",
  "immersive-fullscreen",
] as const;

function extensionIcon(id: string) {
  switch (id) {
    case "anti-lag-canvas":
      return Cpu;
    case "gpu-120hz-motion":
      return Gauge;
    case "clean-bloat":
      return Sparkles;
    case "compact-sidebar":
      return PanelLeftClose;
    case "power-shortcuts":
      return Keyboard;
    case "lyrics-focus":
      return Mic2;
    case "dev-tools":
      return Terminal;
    case "animated-cover-glow":
      return Disc3;
    case "mini-eq-visualizer":
      return Activity;
    case "sleek-progress-tooltip":
      return Clock;
    case "copy-track-shortcut":
      return Copy;
    case "hide-podcasts-audiobooks":
      return EyeOff;
    case "oled-pure-black-cards":
      return Square;
    case "immersive-fullscreen":
      return Maximize2;
    default:
      return Zap;
  }
}

function impactBadgeColors(impact: string): { color: string; bg: string } {
  const lower = impact.toLowerCase();
  if (lower.includes("boost") || lower.includes("120hz")) {
    return {
      color: "var(--accent)",
      bg: "var(--accent-soft)",
    };
  }
  if (lower.includes("zero")) {
    return {
      color: "var(--fg)",
      bg: "var(--raised)",
    };
  }
  return {
    color: "var(--muted)",
    bg: "var(--raised)",
  };
}

export function ExtensionsView({
  extensions,
  enabledExtensions,
  reducedMotion,
  isPatching,
  hasPendingChanges,
  onToggleExtension,
  onApplyPatch,
}: ExtensionsViewProps) {
  const [query, setQuery] = useState("");
  const [activeCategory, setActiveCategory] = useState<CategoryFilter>("All");

  const filteredExtensions = useMemo(() => {
    const needle = query.trim().toLowerCase();
    return extensions.filter((ext) => {
      if (activeCategory !== "All" && ext.category !== activeCategory) {
        return false;
      }
      if (!needle) return true;
      return (
        ext.name.toLowerCase().includes(needle) ||
        ext.description.toLowerCase().includes(needle) ||
        ext.category.toLowerCase().includes(needle) ||
        ext.impact_badge.toLowerCase().includes(needle)
      );
    });
  }, [extensions, query, activeCategory]);

  const springTransition = reducedMotion ? SPRING_INSTANT : SPRING_SNAPPY;

  const antiLagPackActive = ANTI_LAG_PACK_IDS.every((id) =>
    enabledExtensions.includes(id),
  );
  const visualFxPackActive = VISUAL_FX_PACK_IDS.every((id) =>
    enabledExtensions.includes(id),
  );

  const handleTogglePack = (ids: readonly string[], allEnabled: boolean) => {
    for (const id of ids) {
      const isEnabled = enabledExtensions.includes(id);
      if (allEnabled && isEnabled) {
        onToggleExtension(id);
      } else if (!allEnabled && !isEnabled) {
        onToggleExtension(id);
      }
    }
  };

  return (
    <div className="relative mx-auto flex w-full max-w-6xl flex-col gap-5 pb-24">
      {/* Header & Search Bar */}
      <div className="bento-card flex flex-col gap-4 p-5">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="flex flex-col gap-1">
            <div className="flex items-center gap-2.5">
              <h1 className="font-brand text-xl font-semibold tracking-tight text-fg">
                Extensions & Anti-Lag Tweaks
              </h1>
              <span
                className="rounded-full px-2.5 py-0.5 font-mono text-[11px] font-medium tabular-nums"
                style={{
                  color: "var(--accent)",
                  backgroundColor: "var(--accent-soft)",
                }}
              >
                {enabledExtensions.length} / {extensions.length} enabled
              </span>
            </div>
            <p className="text-xs text-muted">
              Toggle 14 lightweight CSS & JS modules compiled into{" "}
              <code className="font-mono text-fg">sourcetify/perf.css</code> and{" "}
              <code className="font-mono text-fg">
                sourcetify/extensions.js
              </code>
              .
            </p>
          </div>

          <div className="relative w-full sm:w-72">
            <Search className="pointer-events-none absolute top-1/2 left-3 h-3.5 w-3.5 -translate-y-1/2 text-faint" />
            <input
              type="text"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder="Filter extensions..."
              aria-label="Filter extensions"
              className="w-full rounded-xl py-2 pr-8 pl-8 text-xs text-fg placeholder:text-faint"
              style={{
                backgroundColor: "var(--panel)",
                border: "1px solid var(--line-strong)",
              }}
            />
            {query.length > 0 && (
              <button
                type="button"
                onClick={() => setQuery("")}
                aria-label="Clear filter"
                className="absolute top-1/2 right-2 -translate-y-1/2 cursor-pointer rounded p-1 text-muted hover:text-fg"
              >
                <X className="h-3.5 w-3.5" />
              </button>
            )}
          </div>
        </div>

        {/* Category Pills + Quick Packs */}
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="flex flex-wrap items-center gap-2">
            {CATEGORIES.map((category) => {
              const active = activeCategory === category;
              return (
                <button
                  key={category}
                  type="button"
                  onClick={() => setActiveCategory(category)}
                  className="relative cursor-pointer rounded-full px-3.5 py-1.5 text-xs font-medium transition-colors"
                  style={{
                    color: active ? "var(--on-accent)" : "var(--muted)",
                    backgroundColor: active ? "var(--accent)" : "var(--raised)",
                    border: `1px solid ${active ? "var(--accent)" : "var(--line)"}`,
                  }}
                >
                  {category}
                </button>
              );
            })}
          </div>

          <div className="flex flex-wrap items-center gap-2">
            <button
              type="button"
              onClick={() =>
                handleTogglePack(VISUAL_FX_PACK_IDS, visualFxPackActive)
              }
              className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg px-3 py-1.5 text-xs font-medium transition-colors"
              style={{
                color: visualFxPackActive ? "var(--accent)" : "var(--fg)",
                backgroundColor: visualFxPackActive
                  ? "var(--accent-soft)"
                  : "var(--raised)",
                border: `1px solid ${
                  visualFxPackActive ? "var(--accent)" : "var(--line-strong)"
                }`,
              }}
            >
              <Sparkles className="h-3.5 w-3.5" />
              Visual FX Pack
            </button>

            <button
              type="button"
              onClick={() =>
                handleTogglePack(ANTI_LAG_PACK_IDS, antiLagPackActive)
              }
              className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg px-3 py-1.5 text-xs font-medium transition-colors"
              style={{
                color: antiLagPackActive ? "var(--accent)" : "var(--fg)",
                backgroundColor: antiLagPackActive
                  ? "var(--accent-soft)"
                  : "var(--raised)",
                border: `1px solid ${
                  antiLagPackActive ? "var(--accent)" : "var(--line-strong)"
                }`,
              }}
            >
              <Zap className="h-3.5 w-3.5" />
              Anti-Lag Pack
            </button>
          </div>
        </div>
      </div>

      {/* Bento Grid of Extension Cards */}
      {filteredExtensions.length === 0 ? (
        <div className="bento-card flex flex-col items-center justify-center gap-2 p-10 text-center">
          <Search className="h-6 w-6 text-faint" />
          <p className="text-sm font-medium text-fg">
            No extensions match &ldquo;{query}&rdquo;
          </p>
          <button
            type="button"
            onClick={() => {
              setQuery("");
              setActiveCategory("All");
            }}
            className="mt-1 cursor-pointer rounded-lg px-3 py-1.5 text-xs text-muted hover:text-fg"
            style={{
              backgroundColor: "var(--raised)",
              border: "1px solid var(--line)",
            }}
          >
            Reset Filters
          </button>
        </div>
      ) : (
        <motion.div
          variants={reducedMotion ? undefined : BENTO_STAGGER}
          initial={reducedMotion ? false : "initial"}
          animate="animate"
          className="grid grid-cols-1 gap-4 md:grid-cols-2"
        >
          {filteredExtensions.map((ext) => {
            const enabled = enabledExtensions.includes(ext.id);
            const Icon = extensionIcon(ext.id);
            const impact = impactBadgeColors(ext.impact_badge);

            return (
              <motion.article
                key={ext.id}
                variants={reducedMotion ? undefined : BENTO_ITEM}
                whileHover={reducedMotion ? undefined : { y: -2 }}
                transition={springTransition}
                className="bento-card flex flex-col justify-between gap-4 p-5 transition-colors"
                style={{
                  borderColor: enabled
                    ? "color-mix(in srgb, var(--accent) 42%, transparent)"
                    : "var(--line)",
                }}
              >
                <div className="flex items-start justify-between gap-4">
                  <div className="flex items-start gap-3">
                    <div
                      className="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl"
                      style={{
                        backgroundColor: enabled
                          ? "var(--accent-soft)"
                          : "var(--raised)",
                        border: "1px solid var(--line)",
                      }}
                    >
                      <Icon
                        className="h-4.5 w-4.5"
                        style={{
                          color: enabled ? "var(--accent)" : "var(--muted)",
                        }}
                      />
                    </div>

                    <div className="flex flex-col gap-1">
                      <h2 className="font-brand text-sm font-semibold text-fg">
                        {ext.name}
                      </h2>
                      <div className="flex flex-wrap items-center gap-1.5">
                        <span
                          className="rounded-md px-2 py-0.5 font-mono text-[10px]"
                          style={{
                            color: "var(--muted)",
                            backgroundColor: "var(--panel)",
                            border: "1px solid var(--line)",
                          }}
                        >
                          {ext.category}
                        </span>
                        <span
                          className="rounded-md px-2 py-0.5 font-mono text-[10px] font-medium"
                          style={{
                            color: impact.color,
                            backgroundColor: impact.bg,
                            border: "1px solid var(--line)",
                          }}
                        >
                          {ext.impact_badge}
                        </span>
                      </div>
                    </div>
                  </div>

                  {/* 120Hz Spring Toggle Switch */}
                  <button
                    type="button"
                    role="switch"
                    aria-checked={enabled}
                    aria-label={`Toggle ${ext.name}`}
                    onClick={() => onToggleExtension(ext.id)}
                    className="relative inline-flex h-6 w-11 shrink-0 cursor-pointer items-center rounded-full p-0.5 transition-colors"
                    style={{
                      backgroundColor: enabled
                        ? "var(--accent)"
                        : "var(--raised)",
                      border: `1px solid ${enabled ? "var(--accent)" : "var(--line-strong)"}`,
                    }}
                  >
                    <motion.span
                      className="block h-4.5 w-4.5 rounded-full"
                      animate={{ x: enabled ? 20 : 0 }}
                      transition={springTransition}
                      style={{
                        backgroundColor: enabled
                          ? "var(--on-accent)"
                          : "var(--fg)",
                      }}
                    />
                  </button>
                </div>

                <p className="text-xs leading-relaxed text-muted">
                  {ext.description}
                </p>
              </motion.article>
            );
          })}
        </motion.div>
      )}

      {/* Sticky Bottom Apply Changes Bar when dirty */}
      <AnimatePresence>
        {hasPendingChanges && (
          <motion.div
            initial={reducedMotion ? false : { opacity: 0, y: 18 }}
            animate={{ opacity: 1, y: 0 }}
            exit={reducedMotion ? undefined : { opacity: 0, y: 14 }}
            transition={reducedMotion ? SPRING_INSTANT : SPRING_MODAL}
            className="sticky bottom-3 z-20 flex flex-wrap items-center justify-between gap-3 rounded-2xl px-5 py-3.5"
            style={{
              backgroundColor: "var(--panel)",
              border:
                "1px solid color-mix(in srgb, var(--accent) 45%, var(--line-strong))",
              boxShadow: "0 12px 32px rgba(0, 0, 0, 0.45)",
            }}
          >
            <div className="flex items-center gap-2.5">
              <span
                className="h-2 w-2 rounded-full"
                style={{ backgroundColor: "var(--accent)" }}
              />
              <span className="text-xs font-medium text-fg">
                Extension changes staged — apply patch to inject into Spotify
                Desktop.
              </span>
            </div>

            <motion.button
              type="button"
              whileTap={reducedMotion ? undefined : { scale: 0.98 }}
              transition={springTransition}
              disabled={isPatching}
              onClick={onApplyPatch}
              className="inline-flex cursor-pointer items-center gap-2 rounded-xl px-4 py-2 text-xs font-semibold disabled:cursor-not-allowed disabled:opacity-50"
              style={{
                backgroundColor: "var(--accent)",
                color: "var(--on-accent)",
              }}
            >
              <Sparkles className="h-3.5 w-3.5" />
              {isPatching ? "Patching Spotify..." : "Apply Changes to Spotify"}
            </motion.button>
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  );
}
