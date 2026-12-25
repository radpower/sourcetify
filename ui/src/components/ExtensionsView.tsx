import { useMemo, useRef, useState, type ChangeEvent } from "react";
import { AnimatePresence, motion } from "framer-motion";
import {
  Activity,
  AlertTriangle,
  Clock,
  Code2,
  Copy,
  Cpu,
  Disc3,
  EyeOff,
  FolderOpen,
  Gauge,
  Image as ImageIcon,
  Keyboard,
  Maximize2,
  Mic2,
  Palette,
  PanelLeftClose,
  Pencil,
  Plus,
  Search,
  Shield,
  Sparkles,
  Square,
  Terminal,
  Trash2,
  Upload,
  VideoOff,
  Volume2,
  X,
  Zap,
} from "lucide-react";
import type { ElementStyleMeta, ExtensionMeta, PluginDiagnostic } from "../lib/tauri";
import {
  BENTO_ITEM,
  BENTO_STAGGER,
  SPRING_INSTANT,
  SPRING_MODAL,
  SPRING_SNAPPY,
} from "../motion/springs";
import {
  UserExtensionModal,
  type SaveUserExtensionInput,
  type UserExtensionInfo,
} from "./UserExtensionModal";

export interface ExtensionsViewProps {
  extensions: readonly ExtensionMeta[];
  enabledExtensions: readonly string[];
  debloatCatalog?: readonly ElementStyleMeta[];
  debloatFlags?: readonly string[];
  autoSkipKeywords?: readonly string[];
  userExtensions?: readonly UserExtensionInfo[];
  enabledUserExtensions?: readonly string[];
  pluginDiagnostics?: Readonly<Record<string, PluginDiagnostic[]>>;
  reducedMotion: boolean;
  isPatching: boolean;
  canPatch?: boolean;
  hasPendingChanges: boolean;
  onToggleExtension: (id: string) => void;
  onToggleDebloatFlag?: (id: string) => void;
  onChangeAutoSkipKeywords?: (keywords: string[]) => void;
  onToggleExtensionPack?: (ids: readonly string[], enable: boolean) => void;
  onToggleUserExtension?: (id: string) => void;
  onSaveUserExtension?: (input: SaveUserExtensionInput) => void | Promise<void>;
  onImportUserExtension?: (
    fileName: string,
    bytes: number[],
  ) => void | Promise<void>;
  onImportError?: (message: string) => void;
  onDeleteUserExtension?: (id: string) => void | Promise<void>;
  onOpenUserExtensionsFolder?: () => void | Promise<void>;
  onApplyPatch: () => void;
}

const CATEGORIES = [
  "All",
  "Community",
  "Anti-Lag",
  "Visual 120Hz",
  "Player & FX",
  "Clean UI",
  "Power Tools",
] as const;

type CategoryFilter = (typeof CATEGORIES)[number];

const ANTI_LAG_PACK_IDS = [
  "ram-saver-engine",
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
    case "dynamic-cover-accent":
      return Palette;
    case "ambient-now-playing":
      return Sparkles;
    case "volume-percent-scroll":
      return Volume2;
    case "sleep-timer":
      return Clock;
    case "zero-video-mode":
      return VideoOff;
    case "telemetry-blocker":
      return Shield;
    case "cinema-visualizer":
      return Activity;
    case "command-palette":
      return CommandIconFallback();
    case "cover-art-zoom":
      return ImageIcon;
    case "ram-saver-engine":
      return Cpu;
    case "ambient-window-bleed":
      return Sparkles;
    case "icon-only-sidebar":
      return PanelLeftClose;
    case "rustify-lyrics":
      return Mic2;
    case "focus-cover-mode":
      return Disc3;
    default:
      return Zap;
  }
}

function CommandIconFallback() {
  return Terminal;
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

const MAX_PLUGIN_JS_BYTES = 512 * 1024;
const MAX_PLUGIN_ZIP_BYTES = 2 * 1024 * 1024;

export function ExtensionsView({
  extensions,
  enabledExtensions,
  debloatCatalog = [],
  debloatFlags = [],
  autoSkipKeywords = [],
  userExtensions = [],
  enabledUserExtensions = [],
  pluginDiagnostics = {},
  reducedMotion,
  isPatching,
  canPatch = true,
  hasPendingChanges,
  onToggleExtension,
  onToggleDebloatFlag,
  onChangeAutoSkipKeywords,
  onToggleExtensionPack,
  onToggleUserExtension,
  onSaveUserExtension,
  onImportUserExtension,
  onImportError,
  onDeleteUserExtension,
  onOpenUserExtensionsFolder,
  onApplyPatch,
}: ExtensionsViewProps) {
  const [query, setQuery] = useState("");
  const [activeCategory, setActiveCategory] = useState<CategoryFilter>("All");
  const [modalOpen, setModalOpen] = useState(false);
  const [editingExt, setEditingExt] = useState<UserExtensionInfo | null>(null);
  const [isSavingUserExt, setIsSavingUserExt] = useState(false);
  const [skipDraft, setSkipDraft] = useState("");
  const fileInputRef = useRef<HTMLInputElement | null>(null);

  const filteredBuiltIns = useMemo(() => {
    if (activeCategory === "Community") return [];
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

  const filteredUserExts = useMemo(() => {
    if (activeCategory !== "All" && activeCategory !== "Community") {
      return [];
    }
    const needle = query.trim().toLowerCase();
    return userExtensions.filter((ext) => {
      if (!needle) return true;
      return (
        ext.name.toLowerCase().includes(needle) ||
        ext.id.toLowerCase().includes(needle) ||
        ext.author.toLowerCase().includes(needle) ||
        ext.description.toLowerCase().includes(needle)
      );
    });
  }, [userExtensions, query, activeCategory]);

  const springTransition = reducedMotion ? SPRING_INSTANT : SPRING_SNAPPY;

  const antiLagPackActive = ANTI_LAG_PACK_IDS.every((id) =>
    enabledExtensions.includes(id),
  );
  const visualFxPackActive = VISUAL_FX_PACK_IDS.every((id) =>
    enabledExtensions.includes(id),
  );

  const handleTogglePack = (ids: readonly string[], allEnabled: boolean) => {
    if (onToggleExtensionPack) {
      onToggleExtensionPack(ids, !allEnabled);
      return;
    }
    for (const id of ids) {
      const isEnabled = enabledExtensions.includes(id);
      if (allEnabled && isEnabled) {
        onToggleExtension(id);
      } else if (!allEnabled && !isEnabled) {
        onToggleExtension(id);
      }
    }
  };

  const handleFileChange = async (e: ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    e.target.value = "";
    if (!file || !onImportUserExtension) return;
    const lower = file.name.toLowerCase();
    const maxBytes = lower.endsWith(".zip")
      ? MAX_PLUGIN_ZIP_BYTES
      : MAX_PLUGIN_JS_BYTES;
    if (!lower.endsWith(".js") && !lower.endsWith(".zip")) {
      onImportError?.("Only .js and .zip extension files are supported.");
      return;
    }
    if (file.size > maxBytes) {
      const limitLabel = lower.endsWith(".zip") ? "2 MiB" : "512 KiB";
      onImportError?.(
        `"${file.name}" exceeds the maximum allowed size (${limitLabel}).`,
      );
      return;
    }
    try {
      const buffer = await file.arrayBuffer();
      const bytes = Array.from(new Uint8Array(buffer));
      await onImportUserExtension(file.name, bytes);
    } catch (err) {
      onImportError?.(
        err instanceof Error ? err.message : "Failed to read extension file.",
      );
    }
  };

  const handleSaveModal = async (input: SaveUserExtensionInput) => {
    if (!onSaveUserExtension) return;
    setIsSavingUserExt(true);
    try {
      await onSaveUserExtension(input);
      setModalOpen(false);
      setEditingExt(null);
    } finally {
      setIsSavingUserExt(false);
    }
  };

  const totalEnabled =
    enabledExtensions.length + enabledUserExtensions.length;
  const totalAvailable = extensions.length + userExtensions.length;

  return (
    <div className="relative mx-auto flex w-full max-w-6xl flex-col gap-5 pb-24">
      {/* Header & Search Bar */}
      <div className="bento-card flex flex-col gap-4 p-5">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="flex flex-col gap-1">
            <div className="flex items-center gap-2.5">
              <h1 className="font-brand text-xl font-semibold tracking-tight text-fg">
                Extensions & Community SDK
              </h1>
              <span
                className="rounded-full px-2.5 py-0.5 font-mono text-[11px] font-medium tabular-nums"
                style={{
                  color: "var(--accent)",
                  backgroundColor: "var(--accent-soft)",
                }}
              >
                {totalEnabled} / {totalAvailable} enabled
              </span>
            </div>
            <p className="text-xs text-muted">
              Toggle built-in Anti-Lag/FX modules or install custom{" "}
              <code className="font-mono text-fg">.js</code> /{" "}
              <code className="font-mono text-fg">.zip</code> plugins powered by{" "}
              <code className="font-mono text-fg">window.__sourcetifyApi</code>.
            </p>
          </div>

          <div className="relative w-full sm:w-72">
            <Search className="pointer-events-none absolute top-1/2 left-3 h-3.5 w-3.5 -translate-y-1/2 text-faint" />
            <input
              type="text"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder="Filter built-in or community..."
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
                  {category === "Community" && userExtensions.length > 0 && (
                    <span className="ml-1.5 font-mono text-[10px] opacity-85">
                      ({userExtensions.length})
                    </span>
                  )}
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

        {/* Community SDK Action Bar */}
        <div
          className="flex flex-wrap items-center justify-between gap-3 rounded-xl px-4 py-3"
          style={{
            backgroundColor: "var(--panel)",
            border: "1px solid var(--line)",
          }}
        >
          <div className="flex items-center gap-2.5">
            <Code2 className="h-4 w-4" style={{ color: "var(--accent)" }} />
            <div className="flex flex-col">
              <span className="text-xs font-semibold text-fg">
                Community Extensions SDK
              </span>
              <span className="text-[11px] text-muted">
                Build or import custom JS/CSS plugins run inside isolated
                error boundaries.
              </span>
            </div>
          </div>

          <div className="flex flex-wrap items-center gap-2">
            <input
              ref={fileInputRef}
              type="file"
              accept=".js,.zip"
              onChange={(e) => {
                void handleFileChange(e);
              }}
              className="hidden"
            />

            <button
              type="button"
              onClick={() => {
                setEditingExt(null);
                setModalOpen(true);
              }}
              className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg px-3 py-1.5 text-xs font-semibold"
              style={{
                backgroundColor: "var(--accent)",
                color: "var(--on-accent)",
              }}
            >
              <Plus className="h-3.5 w-3.5" />
              New Extension
            </button>

            <button
              type="button"
              onClick={() => fileInputRef.current?.click()}
              className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg px-3 py-1.5 text-xs font-medium text-fg transition-colors"
              style={{
                backgroundColor: "var(--raised)",
                border: "1px solid var(--line-strong)",
              }}
            >
              <Upload className="h-3.5 w-3.5" />
              Import .js / .zip
            </button>

            <button
              type="button"
              onClick={() => {
                void onOpenUserExtensionsFolder?.();
              }}
              className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg px-3 py-1.5 text-xs font-medium text-muted transition-colors hover:text-fg"
              style={{
                backgroundColor: "var(--raised)",
                border: "1px solid var(--line)",
              }}
            >
              <FolderOpen className="h-3.5 w-3.5" />
              Open Folder
            </button>
          </div>
        </div>
      </div>

      {/* Community Extensions Section (when All or Community selected) */}
      {(activeCategory === "All" || activeCategory === "Community") && (
        <section className="flex flex-col gap-3">
          <div className="flex items-center justify-between px-1">
            <h2 className="font-brand text-sm font-semibold text-fg">
              Community Plugins ({filteredUserExts.length})
            </h2>
            <span className="font-mono text-[11px] text-faint">
              %LOCALAPPDATA%\Sourcetify\extensions
            </span>
          </div>

          {userExtensions.length === 0 ? (
            <div className="bento-card flex flex-col items-center justify-between gap-3 p-6 text-center sm:flex-row sm:text-left">
              <div className="flex items-center gap-3">
                <div
                  className="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl"
                  style={{
                    backgroundColor: "var(--accent-soft)",
                    border: "1px solid var(--line)",
                  }}
                >
                  <Code2
                    className="h-5 w-5"
                    style={{ color: "var(--accent)" }}
                  />
                </div>
                <div className="flex flex-col gap-0.5">
                  <span className="text-sm font-semibold text-fg">
                    No community plugins installed yet
                  </span>
                  <span className="text-xs text-muted">
                    Create one in the built-in SDK editor or import any{" "}
                    <code className="font-mono text-fg">.js</code> /{" "}
                    <code className="font-mono text-fg">.zip</code> plugin.
                  </span>
                </div>
              </div>
              <button
                type="button"
                onClick={() => {
                  setEditingExt(null);
                  setModalOpen(true);
                }}
                className="inline-flex shrink-0 cursor-pointer items-center gap-1.5 rounded-xl px-3.5 py-2 text-xs font-semibold"
                style={{
                  backgroundColor: "var(--raised)",
                  color: "var(--fg)",
                  border: "1px solid var(--line-strong)",
                }}
              >
                <Plus className="h-3.5 w-3.5" style={{ color: "var(--accent)" }} />
                Create First Plugin
              </button>
            </div>
          ) : filteredUserExts.length > 0 ? (
            <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
              {filteredUserExts.map((ext) => {
                const enabled = enabledUserExtensions.includes(ext.id);
                const diags = pluginDiagnostics[ext.id] ?? [];
                return (
                  <motion.article
                    key={ext.id}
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
                          <Code2
                            className="h-4.5 w-4.5"
                            style={{
                              color: enabled ? "var(--accent)" : "var(--muted)",
                            }}
                          />
                        </div>

                        <div className="flex flex-col gap-1">
                          <h3 className="font-brand text-sm font-semibold text-fg">
                            {ext.name}
                          </h3>
                          <div className="flex flex-wrap items-center gap-1.5">
                            <span
                              className="rounded-md px-2 py-0.5 font-mono text-[10px]"
                              style={{
                                color: "var(--accent)",
                                backgroundColor: "var(--accent-soft)",
                                border: "1px solid var(--line)",
                              }}
                            >
                              Community
                            </span>
                            <span
                              className="rounded-md px-2 py-0.5 font-mono text-[10px]"
                              style={{
                                color: "var(--fg)",
                                backgroundColor: "var(--panel)",
                                border: "1px solid var(--line)",
                              }}
                            >
                              v{ext.version}
                            </span>
                            <span
                              className="rounded-md px-2 py-0.5 font-mono text-[10px]"
                              style={{
                                color: "var(--muted)",
                                backgroundColor: "var(--raised)",
                                border: "1px solid var(--line)",
                              }}
                            >
                              @{ext.author}
                            </span>
                            {diags.length > 0 && (
                              <span
                                className="inline-flex items-center gap-1 rounded-md px-2 py-0.5 font-mono text-[10px]"
                                style={{
                                  color: "var(--warn)",
                                  backgroundColor: "rgba(245, 158, 11, 0.14)",
                                  border: "1px solid rgba(245, 158, 11, 0.32)",
                                }}
                                title={diags.map((d) => d.message).join("\n")}
                              >
                                <AlertTriangle className="h-3 w-3" />
                                {diags.length} guard {diags.length === 1 ? "warning" : "warnings"}
                              </span>
                            )}
                          </div>
                        </div>
                      </div>

                      <button
                        type="button"
                        role="switch"
                        aria-checked={enabled}
                        aria-label={`Toggle ${ext.name}`}
                        onClick={() => onToggleUserExtension?.(ext.id)}
                        className="relative inline-flex h-6 w-11 shrink-0 cursor-pointer items-center rounded-full p-0.5 transition-colors"
                        style={{
                          backgroundColor: enabled
                            ? "var(--accent)"
                            : "var(--raised)",
                          border: `1px solid ${
                            enabled ? "var(--accent)" : "var(--line-strong)"
                          }`,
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
                      {ext.description || "Custom community plugin."}
                    </p>

                    <div
                      className="flex items-center justify-between gap-2 pt-2"
                      style={{ borderTop: "1px solid var(--line)" }}
                    >
                      <span className="truncate font-mono text-[10px] text-faint">
                        {ext.id}
                      </span>
                      <div className="flex items-center gap-1.5">
                        <button
                          type="button"
                          onClick={() => {
                            setEditingExt(ext);
                            setModalOpen(true);
                          }}
                          className="inline-flex cursor-pointer items-center gap-1 rounded-lg px-2.5 py-1 text-[11px] font-medium text-fg"
                          style={{
                            backgroundColor: "var(--raised)",
                            border: "1px solid var(--line)",
                          }}
                        >
                          <Pencil className="h-3 w-3" />
                          Edit
                        </button>
                        <button
                          type="button"
                          onClick={() => {
                            void onDeleteUserExtension?.(ext.id);
                          }}
                          aria-label={`Delete ${ext.name}`}
                          className="inline-flex cursor-pointer items-center gap-1 rounded-lg px-2.5 py-1 text-[11px] font-medium"
                          style={{
                            color: "var(--bad)",
                            backgroundColor:
                              "color-mix(in srgb, var(--bad) 10%, transparent)",
                            border: "1px solid var(--line)",
                          }}
                        >
                          <Trash2 className="h-3 w-3" />
                          Delete
                        </button>
                      </div>
                    </div>
                  </motion.article>
                );
              })}
            </div>
          ) : null}
        </section>
      )}

      {/* Built-In Extensions Bento Grid */}
      {activeCategory !== "Community" && (
        <section className="flex flex-col gap-3">
          {activeCategory === "All" && (
            <h2 className="px-1 font-brand text-sm font-semibold text-fg">
              Built-In Modules ({filteredBuiltIns.length})
            </h2>
          )}

          {filteredBuiltIns.length === 0 ? (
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
              {filteredBuiltIns.map((ext) => {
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
                          <h3 className="font-brand text-sm font-semibold text-fg">
                            {ext.name}
                          </h3>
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
                          border: `1px solid ${
                            enabled ? "var(--accent)" : "var(--line-strong)"
                          }`,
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
        </section>
      )}

      {/* Modular UI Debloat & Auto-Skip Rules */}
      {(debloatCatalog.length > 0 || onChangeAutoSkipKeywords) && (
        <section className="grid gap-4 lg:grid-cols-2">
          {debloatCatalog.length > 0 && (
            <div className="bento-card flex flex-col gap-3 p-5">
              <div>
                <h2 className="font-brand text-sm font-semibold text-fg">
                  Modular Spotify UI Debloat
                </h2>
                <p className="mt-0.5 text-[11px] text-muted">
                  Surgical element toggles that never touch playlist or profile headers.
                </p>
              </div>
              <div className="flex flex-wrap gap-2">
                {debloatCatalog.map((flag) => {
                  const active = debloatFlags.includes(flag.id);
                  return (
                    <button
                      key={flag.id}
                      type="button"
                      onClick={() => onToggleDebloatFlag?.(flag.id)}
                      title={flag.description}
                      className="cursor-pointer rounded-xl px-3 py-1.5 text-xs font-medium transition-colors"
                      style={{
                        backgroundColor: active ? "var(--accent-soft)" : "var(--raised)",
                        color: active ? "var(--accent)" : "var(--fg)",
                        border: `1px solid ${active ? "var(--accent)" : "var(--line)"}`,
                      }}
                    >
                      {flag.name}
                    </button>
                  );
                })}
              </div>
            </div>
          )}

          {onChangeAutoSkipKeywords && (
            <div className="bento-card flex flex-col gap-3 p-5">
              <div>
                <h2 className="font-brand text-sm font-semibold text-fg">
                  Auto-Skip Track Keywords
                </h2>
                <p className="mt-0.5 text-[11px] text-muted">
                  Automatically skip tracks matching keywords like Live, Sped Up, Slowed, Commentary.
                </p>
              </div>
              <div className="flex gap-2">
                <input
                  type="text"
                  value={skipDraft}
                  onChange={(e) => setSkipDraft(e.target.value)}
                  onKeyDown={(e) => {
                    if (e.key === "Enter") {
                      const clean = skipDraft.trim();
                      if (clean && !autoSkipKeywords.includes(clean)) {
                        onChangeAutoSkipKeywords([...autoSkipKeywords, clean]);
                        setSkipDraft("");
                      }
                    }
                  }}
                  placeholder="Add keyword (e.g. Sped Up)…"
                  className="flex-1 rounded-xl px-3 py-1.5 text-xs text-fg outline-none"
                  style={{ backgroundColor: "var(--panel)", border: "1px solid var(--line-strong)" }}
                />
                <button
                  type="button"
                  onClick={() => {
                    const clean = skipDraft.trim();
                    if (clean && !autoSkipKeywords.includes(clean)) {
                      onChangeAutoSkipKeywords([...autoSkipKeywords, clean]);
                      setSkipDraft("");
                    }
                  }}
                  className="cursor-pointer rounded-xl px-3 py-1.5 text-xs font-semibold"
                  style={{ backgroundColor: "var(--accent)", color: "var(--on-accent)" }}
                >
                  Add
                </button>
              </div>
              <div className="flex flex-wrap gap-1.5">
                {autoSkipKeywords.length === 0 ? (
                  <span className="text-[11px] text-faint">No auto-skip rules set.</span>
                ) : (
                  autoSkipKeywords.map((kw) => (
                    <span
                      key={kw}
                      className="inline-flex items-center gap-1 rounded-full px-2.5 py-0.5 font-mono text-[11px] text-fg"
                      style={{ backgroundColor: "var(--raised)", border: "1px solid var(--line)" }}
                    >
                      {kw}
                      <button
                        type="button"
                        aria-label={`Remove ${kw}`}
                        onClick={() =>
                          onChangeAutoSkipKeywords(
                            autoSkipKeywords.filter((x) => x !== kw),
                          )
                        }
                        className="cursor-pointer text-muted hover:text-bad"
                      >
                        <X className="h-3 w-3" />
                      </button>
                    </span>
                  ))
                )}
              </div>
            </div>
          )}
        </section>
      )}

      {/* Community Extension Create/Edit Modal */}
      <UserExtensionModal
        open={modalOpen}
        editingExtension={editingExt}
        reducedMotion={reducedMotion}
        isSaving={isSavingUserExt}
        onClose={() => {
          setModalOpen(false);
          setEditingExt(null);
        }}
        onSave={handleSaveModal}
      />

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
              whileTap={reducedMotion || !canPatch ? undefined : { scale: 0.98 }}
              transition={springTransition}
              disabled={isPatching || !canPatch}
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
