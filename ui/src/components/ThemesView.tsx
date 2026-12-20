import { useEffect, useMemo, useRef, useState } from "react";
import { AnimatePresence, motion } from "framer-motion";
import {
  Check,
  ChevronDown,
  Code2,
  Download,
  Eye,
  Loader2,
  Palette,
  RotateCcw,
  Sparkles,
  Sun,
  Moon,
  Upload,
} from "lucide-react";
import type { CustomThemePalette } from "../lib/tauri";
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
  customTheme?: CustomThemePalette | null;
  syncStudioTheme: boolean;
  customCss: string;
  enabledExtensions?: readonly string[];
  playerBarStyle?: string;
  buttonStyle?: string;
  pfpFrameStyle?: string;
  fontFamily?: string;
  tracklistDensity?: string;
  reducedMotion?: boolean;
  isPatching?: boolean;
  canPatch?: boolean;
  hasPendingChanges?: boolean;
  onSelectTheme: (themeId: ThemeId | "custom") => void;
  onUpdateCustomTheme?: (palette: CustomThemePalette) => void;
  onExportConfig?: () => void | Promise<void>;
  onImportConfig?: (json: string) => void | Promise<void>;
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

const DEFAULT_CUSTOM_PALETTE: CustomThemePalette = {
  name: "Custom Studio",
  canvas: "#050507",
  sidebar: "#0a0a0f",
  surface: "#101018",
  raised: "#191926",
  text: "#f4f4f6",
  subtext: "#a1a1aa",
  accent: "#7fe3c4",
  border: "rgba(255, 255, 255, 0.08)",
  is_light: false,
};

export function ThemesView({
  selectedTheme,
  customTheme = null,
  syncStudioTheme,
  customCss,
  enabledExtensions = [],
  playerBarStyle,
  buttonStyle,
  pfpFrameStyle,
  fontFamily,
  tracklistDensity,
  reducedMotion = false,
  isPatching = false,
  canPatch = true,
  hasPendingChanges = false,
  onSelectTheme,
  onUpdateCustomTheme,
  onExportConfig,
  onImportConfig,
  onToggleSyncStudioTheme,
  onChangeCustomCss,
  onApplyPatch,
}: ThemesViewProps) {
  const [hoveredThemeId, setHoveredThemeId] = useState<string | null>(null);
  const [themeFilter, setThemeFilter] = useState<ThemeFilter>("all");
  const [builderOpen, setBuilderOpen] = useState(selectedTheme === "custom");
  const importInputRef = useRef<HTMLInputElement | null>(null);
  const [cssDraft, setCssDraft] = useState(customCss);
  const cssDebounceRef = useRef<number | null>(null);
  const [cssEditorOpen, setCssEditorOpen] = useState(
    customCss.trim().length > 0,
  );

  useEffect(() => {
    setCssDraft(customCss);
  }, [customCss]);

  useEffect(() => {
    return () => {
      if (cssDebounceRef.current !== null) {
        window.clearTimeout(cssDebounceRef.current);
      }
    };
  }, []);

  const flushCssDraft = (value = cssDraft) => {
    if (cssDebounceRef.current !== null) {
      window.clearTimeout(cssDebounceRef.current);
      cssDebounceRef.current = null;
    }
    if (value !== customCss) {
      onChangeCustomCss(value);
    }
  };

  const handleCssInputChange = (next: string) => {
    setCssDraft(next);
    if (cssDebounceRef.current !== null) {
      window.clearTimeout(cssDebounceRef.current);
    }
    cssDebounceRef.current = window.setTimeout(() => {
      cssDebounceRef.current = null;
      onChangeCustomCss(next);
    }, 350);
  };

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
  const activePreset = getThemePreset(selectedTheme, customTheme);
  const previewPreset = getThemePreset(previewThemeId, customTheme);
  const paletteDraft = customTheme ?? DEFAULT_CUSTOM_PALETTE;
  const isHoverPreview =
    hoveredThemeId !== null && hoveredThemeId !== selectedTheme;

  const transition = reducedMotion ? SPRING_INSTANT : SPRING_SNAPPY;
  const lineCount = cssDraft.length === 0 ? 0 : cssDraft.split("\n").length;

  const appendSnippet = (snippetCss: string) => {
    const trimmed = cssDraft.trimEnd();
    const next = trimmed.length > 0 ? `${trimmed}\n\n${snippetCss}` : snippetCss;
    setCssDraft(next);
    flushCssDraft(next);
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
            whileTap={
              reducedMotion || isPatching || !canPatch
                ? undefined
                : { scale: 0.97 }
            }
            transition={transition}
            disabled={isPatching || !canPatch}
            onClick={() => {
              flushCssDraft();
              onApplyPatch();
            }}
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
            customTheme={customTheme}
            enabledExtensions={enabledExtensions}
            playerBarStyle={playerBarStyle}
            buttonStyle={buttonStyle}
            pfpFrameStyle={pfpFrameStyle}
            fontFamily={fontFamily}
            tracklistDensity={tracklistDensity}
            customCss={cssDraft}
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

      {/* Custom Theme Builder + Config Import/Export */}
      <motion.section
        variants={reducedMotion ? undefined : BENTO_ITEM}
        className="bento-card overflow-hidden"
      >
        <div className="flex flex-wrap items-center justify-between gap-3 px-5 py-4">
          <button
            type="button"
            onClick={() => setBuilderOpen((prev) => !prev)}
            className="flex cursor-pointer items-center gap-3 text-left"
          >
            <span
              className="inline-flex h-8 w-8 items-center justify-center rounded-lg"
              style={{
                backgroundColor: "var(--raised)",
                color: "var(--accent)",
                border: "1px solid var(--line)",
              }}
            >
              <Palette className="h-4 w-4" />
            </span>
            <div>
              <div className="font-brand text-sm font-semibold text-fg">
                Custom Theme Builder
              </div>
              <p className="text-xs text-muted">
                Author your own WCAG-checked Spotify palette or export/import JSON.
              </p>
            </div>
          </button>

          <div className="flex flex-wrap items-center gap-2">
            <input
              ref={importInputRef}
              type="file"
              accept=".json,application/json"
              className="hidden"
              onChange={(e) => {
                const file = e.target.files?.[0];
                e.target.value = "";
                if (!file || !onImportConfig) return;
                void file.text().then((txt) => onImportConfig(txt));
              }}
            />
            {onExportConfig && (
              <button
                type="button"
                onClick={() => void onExportConfig()}
                className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg px-3 py-1.5 text-xs font-medium text-fg"
                style={{
                  backgroundColor: "var(--raised)",
                  border: "1px solid var(--line-strong)",
                }}
              >
                <Download className="h-3.5 w-3.5" />
                Export JSON
              </button>
            )}
            {onImportConfig && (
              <button
                type="button"
                onClick={() => importInputRef.current?.click()}
                className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg px-3 py-1.5 text-xs font-medium text-fg"
                style={{
                  backgroundColor: "var(--raised)",
                  border: "1px solid var(--line-strong)",
                }}
              >
                <Upload className="h-3.5 w-3.5" />
                Import JSON
              </button>
            )}
          </div>
        </div>

        {builderOpen && (
          <div
            className="grid gap-4 border-t p-5 sm:grid-cols-2 lg:grid-cols-3"
            style={{ borderColor: "var(--line)" }}
          >
            {(
              [
                ["canvas", "Canvas Background"],
                ["sidebar", "Sidebar / Player"],
                ["surface", "Card Surface"],
                ["raised", "Raised Hover"],
                ["text", "Primary Text"],
                ["accent", "Accent Color"],
              ] as const
            ).map(([key, label]) => (
              <label
                key={key}
                className="flex items-center justify-between gap-3 rounded-xl px-3 py-2"
                style={{
                  backgroundColor: "var(--raised)",
                  border: "1px solid var(--line)",
                }}
              >
                <span className="text-xs font-medium text-fg">{label}</span>
                <div className="flex items-center gap-2">
                  <span className="font-mono text-[11px] text-muted">
                    {paletteDraft[key]}
                  </span>
                  <input
                    type="color"
                    value={paletteDraft[key]}
                    onChange={(e) => {
                      const next: CustomThemePalette = {
                        ...paletteDraft,
                        [key]: e.target.value,
                      };
                      onUpdateCustomTheme?.(next);
                      onSelectTheme("custom");
                    }}
                    className="h-6 w-8 cursor-pointer rounded border-0 bg-transparent p-0"
                  />
                </div>
              </label>
            ))}

            <div className="flex items-center justify-between gap-3 sm:col-span-2 lg:col-span-3">
              <button
                type="button"
                onClick={() => {
                  const next = {
                    ...paletteDraft,
                    is_light: !paletteDraft.is_light,
                  };
                  onUpdateCustomTheme?.(next);
                  onSelectTheme("custom");
                }}
                className="cursor-pointer rounded-lg px-3 py-1.5 text-xs font-medium text-fg"
                style={{
                  backgroundColor: "var(--raised)",
                  border: "1px solid var(--line-strong)",
                }}
              >
                Mode: {paletteDraft.is_light ? "Light" : "Dark"}
              </button>
              <button
                type="button"
                onClick={() => {
                  onUpdateCustomTheme?.(paletteDraft);
                  onSelectTheme("custom");
                }}
                className="cursor-pointer rounded-lg px-3.5 py-1.5 text-xs font-semibold"
                style={{
                  backgroundColor: "var(--accent)",
                  color: "var(--on-accent)",
                }}
              >
                Use Custom Theme
              </button>
            </div>
          </div>
        )}
      </motion.section>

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
                {cssDraft.trim().length > 0 && (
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

                  {cssDraft.length > 0 && (
                    <button
                      type="button"
                      onClick={() => {
                        setCssDraft("");
                        flushCssDraft("");
                      }}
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
                  value={cssDraft}
                  onChange={(e) => handleCssInputChange(e.target.value)}
                  onBlur={() => flushCssDraft()}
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
                    {lineCount} lines · {cssDraft.length} chars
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
