import { useMemo, useState } from "react";
import { AnimatePresence, motion } from "framer-motion";
import {
  Check,
  ChevronDown,
  Code2,
  Eye,
  Loader2,
  Palette,
  RotateCcw,
  Sparkles,
  Sun,
  Moon,
} from "lucide-react";
import {
  BENTO_ITEM,
  BENTO_STAGGER,
  SPRING_INSTANT,
  SPRING_SNAPPY,
} from "../motion/springs";
import {
  THEME_PRESETS,
  getThemePreset,
  type ThemeId,
} from "../themes/presets";
import { LiveSpotifyPreview } from "./LiveSpotifyPreview";

export interface ThemesViewProps {
  selectedTheme: string;
  syncStudioTheme: boolean;
  customCss: string;
  enabledExtensions?: readonly string[];
  playerBarStyle?: string;
  buttonStyle?: string;
  profileBannerPreset?: string;
  profileBannerUrl?: string | null;
  pfpFrameStyle?: string;
  reducedMotion?: boolean;
  isPatching?: boolean;
  hasPendingChanges?: boolean;
  onSelectTheme: (themeId: ThemeId) => void;
  onToggleSyncStudioTheme: (enabled: boolean) => void;
  onChangeCustomCss: (css: string) => void;
  onApplyPatch: () => void;
}

interface CustomSnippet {
  label: string;
  css: string;
}

const CSS_SNIPPETS: readonly CustomSnippet[] = [
  {
    label: "Sharp 4px Corners",
    css: "/* Sharp Superino geometry */\n.main-view-container, [data-testid=\"playlist-page\"] {\n  border-radius: 4px !important;\n}",
  },
  {
    label: "Hide Top Upgrade Pill",
    css: "/* Hide Spotify upgrade prompts */\nbutton[title*=\"Upgrade\"], a[href*=\"premium\"] {\n  display: none !important;\n}",
  },
  {
    label: "Compact Track Rows",
    css: "/* Tighter 44px track list rows */\n[data-testid=\"tracklist-row\"] {\n  height: 44px !important;\n}",
  },
];

type ThemeFilter = "all" | "pop-culture" | "classic" | "dark" | "light";

const THEME_FILTERS: readonly { id: ThemeFilter; label: string }[] = [
  { id: "all", label: `All (${THEME_PRESETS.length})` },
  { id: "pop-culture", label: "Pop Culture" },
  { id: "classic", label: "Spicetify Classics" },
  { id: "dark", label: "Dark" },
  { id: "light", label: "Light" },
];

export function ThemesView({
  selectedTheme,
  syncStudioTheme,
  customCss,
  enabledExtensions = [],
  playerBarStyle,
  buttonStyle,
  profileBannerPreset,
  profileBannerUrl,
  pfpFrameStyle,
  reducedMotion = false,
  isPatching = false,
  hasPendingChanges = false,
  onSelectTheme,
  onToggleSyncStudioTheme,
  onChangeCustomCss,
  onApplyPatch,
}: ThemesViewProps) {
  const [hoveredThemeId, setHoveredThemeId] = useState<string | null>(null);
  const [themeFilter, setThemeFilter] = useState<ThemeFilter>("all");
  const [cssEditorOpen, setCssEditorOpen] = useState(
    customCss.trim().length > 0,
  );

  const filteredThemes = useMemo(() => {
    switch (themeFilter) {
      case "pop-culture":
        return THEME_PRESETS.filter((p) => p.category === "pop-culture");
      case "classic":
        return THEME_PRESETS.filter((p) => p.category === "classic");
      case "dark":
        return THEME_PRESETS.filter((p) => !p.isLight);
      case "light":
        return THEME_PRESETS.filter((p) => p.isLight);
      case "all":
      default:
        return THEME_PRESETS;
    }
  }, [themeFilter]);

  const previewThemeId = hoveredThemeId ?? selectedTheme;
  const activePreset = getThemePreset(selectedTheme);
  const previewPreset = getThemePreset(previewThemeId);
  const isHoverPreview =
    hoveredThemeId !== null && hoveredThemeId !== selectedTheme;

  const transition = reducedMotion ? SPRING_INSTANT : SPRING_SNAPPY;
  const lineCount = customCss.length === 0 ? 0 : customCss.split("\n").length;

  const appendSnippet = (snippetCss: string) => {
    const trimmed = customCss.trimEnd();
    const next = trimmed.length > 0 ? `${trimmed}\n\n${snippetCss}` : snippetCss;
    onChangeCustomCss(next);
    if (!cssEditorOpen) {
      setCssEditorOpen(true);
    }
  };

  return (
    <motion.div
      variants={reducedMotion ? undefined : BENTO_STAGGER}
      initial={reducedMotion ? false : "initial"}
      animate="animate"
      className="mx-auto flex w-full max-w-6xl flex-col gap-4 pb-8"
    >
      {/* Header Bento Bar */}
      <motion.section
        variants={reducedMotion ? undefined : BENTO_ITEM}
        className="bento-card flex flex-col justify-between gap-4 p-5 lg:flex-row lg:items-center"
      >
        <div className="space-y-1">
          <div className="flex items-center gap-2">
            <span
              className="inline-flex h-7 w-7 items-center justify-center rounded-lg"
              style={{
                backgroundColor: "var(--accent-soft)",
                color: "var(--accent)",
              }}
            >
              <Palette className="h-4 w-4" />
            </span>
            <h1 className="font-brand text-xl font-semibold tracking-tight text-fg">
              Theme Studio
            </h1>
            <span
              className="rounded-full px-2.5 py-0.5 font-mono text-[11px]"
              style={{
                backgroundColor: "var(--raised)",
                color: "var(--muted)",
                border: "1px solid var(--line)",
              }}
            >
              {THEME_PRESETS.length} Presets · WCAG AA
            </span>
          </div>
          <p className="text-sm text-muted">
            Hover any preset to preview live inside Spotify Desktop, then inject
            CSS tokens directly into{" "}
            <span className="font-mono text-xs text-fg">xpui.spa</span>.
          </p>
        </div>

        <div className="flex flex-wrap items-center gap-3">
          {/* Sync Studio Theme Switch */}
          <div
            className="flex items-center gap-3 rounded-xl px-3.5 py-2"
            style={{
              backgroundColor: "var(--raised)",
              border: "1px solid var(--line)",
            }}
          >
            <div className="text-left">
              <div className="text-xs font-medium text-fg">
                Sync Studio Theme
              </div>
              <div className="text-[11px] text-muted">
                Mirror active theme in Sourcetify
              </div>
            </div>
            <button
              type="button"
              role="switch"
              aria-checked={syncStudioTheme}
              aria-label="Sync Studio Theme"
              onClick={() => onToggleSyncStudioTheme(!syncStudioTheme)}
              className="relative inline-flex h-6 w-11 shrink-0 cursor-pointer items-center rounded-full p-0.5 transition-colors"
              style={{
                backgroundColor: syncStudioTheme
                  ? "var(--accent)"
                  : "var(--surface)",
                border: `1px solid ${
                  syncStudioTheme ? "var(--accent)" : "var(--line-strong)"
                }`,
              }}
            >
              <motion.span
                animate={{ x: syncStudioTheme ? 20 : 0 }}
                transition={transition}
                className="block h-4 w-4 rounded-full"
                style={{
                  backgroundColor: syncStudioTheme
                    ? "var(--on-accent)"
                    : "var(--muted)",
                }}
              />
            </button>
          </div>

          {/* Primary Apply CTA */}
          <motion.button
            type="button"
            whileTap={reducedMotion || isPatching ? undefined : { scale: 0.97 }}
            transition={transition}
            disabled={isPatching}
            onClick={onApplyPatch}
            className="inline-flex cursor-pointer items-center gap-2 rounded-xl px-4 py-2.5 text-sm font-semibold transition-opacity disabled:cursor-not-allowed disabled:opacity-60"
            style={{
              backgroundColor: "var(--accent)",
              color: "var(--on-accent)",
            }}
          >
            {isPatching ? (
              <Loader2 className="h-4 w-4 animate-spin" />
            ) : (
              <Sparkles className="h-4 w-4" />
            )}
            <span>
              {isPatching ? "Patching Spotify..." : "Apply Theme to Spotify"}
            </span>
            {hasPendingChanges && !isPatching && (
              <span
                className="h-2 w-2 rounded-full"
                style={{ backgroundColor: "var(--on-accent)" }}
                title="Pending theme or CSS changes"
              />
            )}
          </motion.button>
        </div>
      </motion.section>

      {/* Main Split: 14-Card Bento Grid + Live Spotify Preview */}
      <div className="grid grid-cols-1 gap-4 xl:grid-cols-12">
        {/* 14 Theme Cards Grid */}
        <motion.section
          variants={reducedMotion ? undefined : BENTO_ITEM}
          className="bento-card p-4 xl:col-span-7"
        >
          <div className="mb-3 flex flex-wrap items-center justify-between gap-2 px-1">
            <div className="flex flex-wrap items-center gap-1.5">
              {THEME_FILTERS.map((filter) => {
                const isActive = themeFilter === filter.id;
                return (
                  <button
                    key={filter.id}
                    type="button"
                    onClick={() => setThemeFilter(filter.id)}
                    aria-pressed={isActive}
                    className="cursor-pointer rounded-full px-2.5 py-1 font-mono text-[10px] transition-colors"
                    style={{
                      backgroundColor: isActive
                        ? "var(--accent-soft)"
                        : "var(--panel)",
                      color: isActive ? "var(--accent)" : "var(--muted)",
                      border: `1px solid ${
                        isActive ? "var(--accent)" : "var(--line)"
                      }`,
                    }}
                  >
                    {filter.label}
                  </button>
                );
              })}
            </div>
            <div className="font-mono text-[11px] text-faint">
              Active: <span className="text-fg">{activePreset.name}</span>
            </div>
          </div>

          <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
            {filteredThemes.map((preset) => {
              const isSelected = preset.id === selectedTheme;
              const isHovered = preset.id === hoveredThemeId;
              return (
                <motion.button
                  key={preset.id}
                  type="button"
                  whileHover={reducedMotion ? undefined : { y: -2 }}
                  whileTap={reducedMotion ? undefined : { scale: 0.985 }}
                  transition={transition}
                  onMouseEnter={() => setHoveredThemeId(preset.id)}
                  onMouseLeave={() => setHoveredThemeId(null)}
                  onFocus={() => setHoveredThemeId(preset.id)}
                  onBlur={() => setHoveredThemeId(null)}
                  onClick={() => onSelectTheme(preset.id)}
                  aria-pressed={isSelected}
                  className="group flex cursor-pointer flex-col justify-between gap-3 rounded-xl p-3.5 text-left transition-colors"
                  style={{
                    backgroundColor: isSelected
                      ? "var(--raised)"
                      : isHovered
                        ? "var(--hover)"
                        : "var(--panel)",
                    border: `1px solid ${
                      isSelected
                        ? "var(--accent)"
                        : isHovered
                          ? "var(--line-strong)"
                          : "var(--line)"
                    }`,
                    boxShadow: isSelected
                      ? "inset 0 0 0 1px var(--accent-soft)"
                      : undefined,
                  }}
                >
                  {/* Top Row: Mini UI Strip & Active Check */}
                  <div className="flex w-full items-center justify-between gap-2">
                    {/* 3-Color Swatches */}
                    <div className="flex items-center gap-1.5">
                      {preset.swatches.map((hex, index) => (
                        <span
                          key={`${preset.id}-swatch-${index}`}
                          className="h-5 w-5 rounded-md border"
                          style={{
                            backgroundColor: hex,
                            borderColor: "var(--line-strong)",
                          }}
                          title={hex}
                        />
                      ))}
                      <span
                        className="ml-1 inline-flex items-center gap-1 rounded-full px-2 py-0.5 font-mono text-[10px]"
                        style={{
                          backgroundColor: "var(--surface)",
                          color: "var(--muted)",
                          border: "1px solid var(--line)",
                        }}
                      >
                        {preset.isLight ? (
                          <Sun className="h-2.5 w-2.5" />
                        ) : (
                          <Moon className="h-2.5 w-2.5" />
                        )}
                        {preset.isLight ? "Light" : "Dark"}
                      </span>
                    </div>

                    {isSelected ? (
                      <span
                        className="inline-flex h-5 w-5 items-center justify-center rounded-full"
                        style={{
                          backgroundColor: "var(--accent)",
                          color: "var(--on-accent)",
                        }}
                      >
                        <Check className="h-3 w-3 stroke-[2.75]" />
                      </span>
                    ) : (
                      <span className="font-mono text-[10px] text-faint opacity-0 transition-opacity group-hover:opacity-100">
                        Preview
                      </span>
                    )}
                  </div>

                  {/* Theme Name + Description */}
                  <div>
                    <div className="flex items-baseline justify-between gap-2">
                      <span className="font-brand text-sm font-semibold text-fg">
                        {preset.name}
                      </span>
                      <span className="font-mono text-[10px] text-faint">
                        {preset.tagline}
                      </span>
                    </div>
                    <p className="mt-1 line-clamp-2 text-xs leading-relaxed text-muted">
                      {preset.description}
                    </p>
                  </div>

                  {/* Subtle Color Strip Footer */}
                  <div
                    className="flex h-1.5 w-full overflow-hidden rounded-full"
                    style={{ backgroundColor: preset.previewVars.canvas }}
                  >
                    <span
                      className="h-full w-1/2"
                      style={{ backgroundColor: preset.previewVars.surface }}
                    />
                    <span
                      className="h-full w-1/4"
                      style={{ backgroundColor: preset.previewVars.elevated }}
                    />
                    <span
                      className="h-full w-1/4"
                      style={{ backgroundColor: preset.previewVars.accent }}
                    />
                  </div>
                </motion.button>
              );
            })}
          </div>
        </motion.section>

        {/* Live Spotify Preview Card */}
        <motion.section
          variants={reducedMotion ? undefined : BENTO_ITEM}
          className="bento-card flex flex-col gap-3 p-4 xl:col-span-5"
        >
          <div className="flex items-center justify-between gap-2 px-1">
            <div className="flex items-center gap-2">
              <Eye className="h-3.5 w-3.5 text-accent" />
              <span className="text-xs font-medium uppercase tracking-wider text-muted">
                Live Spotify Preview
              </span>
            </div>

            <span
              className="rounded-full px-2.5 py-0.5 font-mono text-[10px]"
              style={{
                backgroundColor: isHoverPreview
                  ? "var(--accent-soft)"
                  : "var(--raised)",
                color: isHoverPreview ? "var(--accent)" : "var(--muted)",
                border: `1px solid ${
                  isHoverPreview ? "var(--accent)" : "var(--line)"
                }`,
              }}
            >
              {isHoverPreview
                ? `Previewing: ${previewPreset.name}`
                : `Active: ${previewPreset.name}`}
            </span>
          </div>

          <LiveSpotifyPreview
            themeId={previewThemeId}
            enabledExtensions={enabledExtensions}
            playerBarStyle={playerBarStyle}
            buttonStyle={buttonStyle}
            profileBannerPreset={profileBannerPreset}
            profileBannerUrl={profileBannerUrl}
            pfpFrameStyle={pfpFrameStyle}
            customCss={customCss}
            reducedMotion={reducedMotion}
          />

          <div
            className="flex items-center justify-between gap-2 rounded-xl px-3 py-2 text-[11px] text-muted"
            style={{
              backgroundColor: "var(--panel)",
              border: "1px solid var(--line)",
            }}
          >
            <span>
              Interactive preview: click tracks, heart icons, or play/seekbar.
            </span>
            <span className="shrink-0 font-mono text-[10px] text-faint">
              {enabledExtensions.length} ext active
            </span>
          </div>
        </motion.section>
      </div>

      {/* Collapsible Custom CSS Editor */}
      <motion.section
        variants={reducedMotion ? undefined : BENTO_ITEM}
        className="bento-card overflow-hidden"
      >
        <button
          type="button"
          onClick={() => setCssEditorOpen((prev) => !prev)}
          aria-expanded={cssEditorOpen}
          className="flex w-full cursor-pointer items-center justify-between gap-4 px-5 py-4 text-left transition-colors hover:bg-hover/40"
        >
          <div className="flex items-center gap-3">
            <span
              className="inline-flex h-8 w-8 items-center justify-center rounded-lg"
              style={{
                backgroundColor: "var(--raised)",
                color: "var(--accent)",
                border: "1px solid var(--line)",
              }}
            >
              <Code2 className="h-4 w-4" />
            </span>
            <div>
              <div className="flex items-center gap-2">
                <span className="font-brand text-sm font-semibold text-fg">
                  Custom CSS Overrides
                </span>
                {customCss.trim().length > 0 && (
                  <span
                    className="rounded-full px-2 py-0.5 font-mono text-[10px]"
                    style={{
                      backgroundColor: "var(--accent-soft)",
                      color: "var(--accent)",
                    }}
                  >
                    {lineCount} lines
                  </span>
                )}
              </div>
              <p className="text-xs text-muted">
                Appended after the active theme inside{" "}
                <span className="font-mono text-[11px] text-fg">
                  sourcetify/theme.css
                </span>
              </p>
            </div>
          </div>

          <motion.span
            animate={{ rotate: cssEditorOpen ? 180 : 0 }}
            transition={transition}
            className="text-muted"
          >
            <ChevronDown className="h-4 w-4" />
          </motion.span>
        </button>

        <AnimatePresence initial={false}>
          {cssEditorOpen && (
            <motion.div
              key="custom-css-body"
              initial={reducedMotion ? false : { height: 0, opacity: 0 }}
              animate={{ height: "auto", opacity: 1 }}
              exit={reducedMotion ? undefined : { height: 0, opacity: 0 }}
              transition={transition}
              className="overflow-hidden border-t"
              style={{ borderColor: "var(--line)" }}
            >
              <div className="space-y-3 p-5">
                {/* Quick Snippets & Clear */}
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <div className="flex flex-wrap items-center gap-1.5">
                    <span className="mr-1 font-mono text-[10px] uppercase tracking-wider text-faint">
                      Snippets:
                    </span>
                    {CSS_SNIPPETS.map((snippet) => (
                      <button
                        key={snippet.label}
                        type="button"
                        onClick={() => appendSnippet(snippet.css)}
                        className="cursor-pointer rounded-lg px-2.5 py-1 text-[11px] font-medium text-muted transition-colors hover:text-fg"
                        style={{
                          backgroundColor: "var(--raised)",
                          border: "1px solid var(--line)",
                        }}
                      >
                        + {snippet.label}
                      </button>
                    ))}
                  </div>

                  {customCss.length > 0 && (
                    <button
                      type="button"
                      onClick={() => onChangeCustomCss("")}
                      className="inline-flex cursor-pointer items-center gap-1 rounded-lg px-2.5 py-1 text-[11px] text-muted transition-colors hover:text-bad"
                      style={{
                        backgroundColor: "var(--panel)",
                        border: "1px solid var(--line)",
                      }}
                    >
                      <RotateCcw className="h-3 w-3" />
                      Clear CSS
                    </button>
                  )}
                </div>

                <textarea
                  value={customCss}
                  onChange={(e) => onChangeCustomCss(e.target.value)}
                  spellCheck={false}
                  rows={7}
                  placeholder={
                    "/* Example: customize Spotify variables or hide extra badges */\n:root {\n  --spice-button-active: var(--accent);\n}"
                  }
                  className="w-full resize-y rounded-xl p-3.5 font-mono text-xs leading-relaxed text-fg placeholder:text-faint"
                  style={{
                    backgroundColor: "var(--canvas)",
                    border: "1px solid var(--line-strong)",
                  }}
                />

                <div className="flex items-center justify-between font-mono text-[11px] text-faint tabular-nums">
                  <span>Injected cleanly on next Apply Patch</span>
                  <span>
                    {lineCount} lines · {customCss.length} chars
                  </span>
                </div>
              </div>
            </motion.div>
          )}
        </AnimatePresence>
      </motion.section>
    </motion.div>
  );
}
