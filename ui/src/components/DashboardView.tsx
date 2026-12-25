import { useEffect, useState } from "react";
import { motion } from "framer-motion";
import {
  AlertTriangle,
  ArrowUpRight,
  CheckCircle2,
  Cpu,
  Disc3,
  Download,
  ExternalLink,
  FolderOpen,
  HardDrive,
  Layers,
  Palette,
  PictureInPicture2,
  Play,
  RefreshCw,
  RotateCcw,
  ShieldAlert,
  ShieldCheck,
  Sparkles,
  Trash2,
  Zap,
} from "lucide-react";
import {
  clearListeningStats,
  clearSpotifyCache,
  getListeningStats,
  getSpotifyHealth,
  restartSpotifyClean,
  toggleMiniPlayer,
  trimSpotifyRam,
  type ListeningStats,
  type PatcherConfig,
  type SpotifyHealth,
  type StudioTab,
  type SystemState,
} from "../lib/tauri";
import {
  BENTO_ITEM,
  BENTO_STAGGER,
  SPRING_INSTANT,
  SPRING_SNAPPY,
} from "../motion/springs";

export interface DashboardViewProps {
  state: SystemState;
  isBusy: boolean;
  busyAction?: "idle" | "patching" | "restoring" | "detecting" | "path";
  hasPendingChanges: boolean;
  onApplyPatch: () => void;
  onRestoreStock: () => void;
  onRefreshDetection: () => void;
  onLaunchSpotify: () => void;
  onSetCustomPath: (path: string | null) => void;
  onApplyAntiLagPreset: () => void;
  onUpdateConfig?: (patch: Partial<PatcherConfig>) => void;
  onApplySafeMode?: () => void;
  onOpenUrl: (url: string) => void;
  onNavigate: (tab: StudioTab) => void;
  onNotify?: (level: "info" | "success" | "warning" | "error", title: string, message: string) => void;
}

const OFFICIAL_SPOTIFY_WINDOWS_URL =
  "https://www.spotify.com/download/windows/";
const RECOMMENDED_ANTI_LAG_IDS = [
  "anti-lag-canvas",
  "gpu-120hz-motion",
  "clean-bloat",
  "compact-sidebar",
] as const;

function shortenHash(hash: string | null | undefined): string {
  if (!hash) return "Not captured yet";
  if (hash.length <= 16) return hash;
  return `${hash.slice(0, 8)}...${hash.slice(-8)}`;
}

export function DashboardView({
  state,
  isBusy,
  busyAction = isBusy ? "patching" : "idle",
  hasPendingChanges,
  onApplyPatch,
  onRestoreStock,
  onRefreshDetection,
  onLaunchSpotify,
  onSetCustomPath,
  onApplyAntiLagPreset,
  onUpdateConfig,
  onApplySafeMode,
  onOpenUrl,
  onNavigate,
  onNotify,
}: DashboardViewProps) {
  const { config, detection, backup, catalog } = state;
  const reducedMotion = config.reduced_motion;

  const [pathEditorOpen, setPathEditorOpen] = useState(false);
  const [customPathDraft, setCustomPathDraft] = useState(
    config.custom_spotify_path ?? "",
  );
  const [health, setHealth] = useState<SpotifyHealth | null>(null);
  const [stats, setStats] = useState<ListeningStats | null>(null);
  const [clearingCache, setClearingCache] = useState(false);
  const [trimmingRam, setTrimmingRam] = useState(false);

  const refreshHealthAndStats = () => {
    void getSpotifyHealth()
      .then(setHealth)
      .catch(() => {});
    void getListeningStats()
      .then(setStats)
      .catch(() => {});
  };

  useEffect(() => {
    refreshHealthAndStats();
    const timer = window.setInterval(refreshHealthAndStats, 6000);
    return () => window.clearInterval(timer);
  }, []);

  useEffect(() => {
    setCustomPathDraft(config.custom_spotify_path ?? "");
  }, [config.custom_spotify_path]);

  const isOfficialFound = detection.status === "FoundOfficial";
  const isMsStore = detection.status === "MicrosoftStoreUnsupported";
  const isPatched = isOfficialFound && detection.patch_status === "Patched";
  const needsRepatch =
    isOfficialFound && detection.patch_status === "NeedsRepatch";

  const activeTheme =
    catalog.themes.find((t) => t.id === config.theme_id) ?? catalog.themes[0];
  const activePlayBar =
    catalog.player_bar_styles.find((s) => s.id === config.player_bar_style) ??
    catalog.player_bar_styles[0];
  const activePfpFrame =
    catalog.pfp_frames.find((f) => f.id === config.pfp_frame_style) ??
    catalog.pfp_frames[0];
  const activeExtensionCount =
    config.enabled_extensions.length + config.enabled_user_extensions.length;
  const totalExtensionCount =
    catalog.extensions.length + state.user_extensions.length;

  const antiLagPresetAlreadyActive =
    RECOMMENDED_ANTI_LAG_IDS.every((id) =>
      config.enabled_extensions.includes(id),
    ) && config.motion_profile === "snappy-120hz";

  const statusMeta = (() => {
    if (isMsStore) {
      return {
        label: "Microsoft Store Sandbox",
        tone: "var(--warn)",
        soft: "color-mix(in srgb, var(--warn) 14%, transparent)",
      };
    }
    if (!isOfficialFound) {
      return {
        label: "Spotify Not Detected",
        tone: "var(--bad)",
        soft: "color-mix(in srgb, var(--bad) 14%, transparent)",
      };
    }
    if (needsRepatch) {
      return {
        label: "Spotify Updated · Re-Patch Needed",
        tone: "var(--warn)",
        soft: "color-mix(in srgb, var(--warn) 14%, transparent)",
      };
    }
    if (isPatched) {
      return {
        label: "Patched & Active",
        tone: "var(--accent)",
        soft: "var(--accent-soft)",
      };
    }
    return {
      label: "Stock Ready to Patch",
      tone: "var(--fg)",
      soft: "var(--raised)",
    };
  })();

  const primaryCtaLabel = (() => {
    if (busyAction === "patching") return "Applying Changes...";
    if (busyAction === "restoring") return "Restoring Stock...";
    if (needsRepatch) return "Re-Patch Spotify";
    if (isPatched && hasPendingChanges) return "Apply Pending Changes";
    if (isPatched) return "Re-Apply Patch";
    return "Apply Patch to Spotify";
  })();

  const springTransition = reducedMotion ? SPRING_INSTANT : SPRING_SNAPPY;

  const handleSaveCustomPath = () => {
    const trimmed = customPathDraft.trim();
    onSetCustomPath(trimmed.length > 0 ? trimmed : null);
    setPathEditorOpen(false);
  };

  return (
    <motion.div
      variants={reducedMotion ? undefined : BENTO_STAGGER}
      initial={reducedMotion ? false : "initial"}
      animate="animate"
      className="mx-auto flex w-full max-w-6xl flex-col gap-4 pb-8"
    >
      {/* Hero Spotify Patch Control Card */}
      <motion.section
        variants={reducedMotion ? undefined : BENTO_ITEM}
        className="bento-card relative overflow-hidden p-6"
      >
        <div className="flex flex-col gap-5">
          <div className="flex flex-wrap items-start justify-between gap-4">
            <div className="flex flex-col gap-2">
              <div className="flex flex-wrap items-center gap-2.5">
                <span
                  className="inline-flex items-center gap-1.5 rounded-full px-3 py-1 font-mono text-[11px] font-medium tabular-nums"
                  style={{
                    color: statusMeta.tone,
                    backgroundColor: statusMeta.soft,
                    border: "1px solid var(--line)",
                  }}
                >
                  <span
                    className="h-1.5 w-1.5 rounded-full"
                    style={{ backgroundColor: statusMeta.tone }}
                  />
                  {statusMeta.label}
                </span>

                {detection.version && (
                  <span
                    className="rounded-full px-2.5 py-1 font-mono text-[11px] tabular-nums"
                    style={{
                      color: "var(--muted)",
                      backgroundColor: "var(--raised)",
                      border: "1px solid var(--line)",
                    }}
                  >
                    v{detection.version}
                  </span>
                )}

                {hasPendingChanges && (
                  <span
                    className="rounded-full px-2.5 py-1 font-mono text-[11px]"
                    style={{
                      color: "var(--warn)",
                      backgroundColor:
                        "color-mix(in srgb, var(--warn) 14%, transparent)",
                      border: "1px solid var(--line)",
                    }}
                  >
                    Unsaved tweaks ready to patch
                  </span>
                )}
              </div>

              <h1 className="font-brand text-2xl font-semibold tracking-tight text-fg">
                Spotify Desktop Patcher
              </h1>
              <p className="max-w-2xl text-sm leading-relaxed text-muted">
                Inject themes, Anti-Lag CSS, and 120Hz GPU-composited motion
                directly into your official Spotify Desktop{" "}
                <code className="font-mono text-xs text-fg">xpui.spa</code>{" "}
                with automatic SHA-256 backup and instant stock rollback.
              </p>
            </div>

            <div className="flex flex-wrap items-center gap-2">
              <button
                type="button"
                onClick={onRefreshDetection}
                disabled={isBusy}
                className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg px-3 py-2 text-xs font-medium text-muted transition-colors hover:text-fg disabled:cursor-not-allowed disabled:opacity-50"
                style={{
                  backgroundColor: "var(--raised)",
                  border: "1px solid var(--line)",
                }}
              >
                <RefreshCw
                  className={`h-3.5 w-3.5 ${busyAction === "detecting" ? "animate-spin" : ""}`}
                />
                Re-Detect
              </button>

              <button
                type="button"
                onClick={() => setPathEditorOpen((v) => !v)}
                className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg px-3 py-2 text-xs font-medium text-muted transition-colors hover:text-fg"
                style={{
                  backgroundColor: "var(--raised)",
                  border: "1px solid var(--line)",
                }}
              >
                <FolderOpen className="h-3.5 w-3.5" />
                Custom Path
              </button>
            </div>
          </div>

          {/* Install Path & SHA-256 Telemetry Strip */}
          {isOfficialFound && (
            <div
              className="grid grid-cols-1 gap-3 rounded-xl p-3.5 md:grid-cols-2"
              style={{
                backgroundColor: "var(--panel)",
                border: "1px solid var(--line)",
              }}
            >
              <div className="flex flex-col gap-0.5 overflow-hidden">
                <span className="text-[11px] font-medium uppercase tracking-wider text-faint">
                  Spotify Install Directory
                </span>
                <span className="truncate font-mono text-xs text-fg">
                  {detection.install_dir ?? "Auto-detected"}
                </span>
              </div>
              <div className="flex flex-col gap-0.5 overflow-hidden">
                <span className="text-[11px] font-medium uppercase tracking-wider text-faint">
                  Active xpui.spa SHA-256
                </span>
                <span className="truncate font-mono text-xs tabular-nums text-muted">
                  {shortenHash(detection.xpui_sha256)}
                </span>
              </div>
            </div>
          )}

          {/* Microsoft Store Sandbox Warning */}
          {isMsStore && (
            <div
              className="flex flex-col justify-between gap-4 rounded-xl p-4 md:flex-row md:items-center"
              style={{
                backgroundColor:
                  "color-mix(in srgb, var(--warn) 10%, var(--panel))",
                border:
                  "1px solid color-mix(in srgb, var(--warn) 35%, transparent)",
              }}
            >
              <div className="flex items-start gap-3">
                <AlertTriangle
                  className="mt-0.5 h-5 w-5 shrink-0"
                  style={{ color: "var(--warn)" }}
                />
                <div className="flex flex-col gap-1">
                  <span className="text-sm font-semibold text-fg">
                    Microsoft Store Spotify is read-only sandboxed
                  </span>
                  <p className="text-xs leading-relaxed text-muted">
                    Windows locks{" "}
                    <code className="font-mono text-fg">
                      WindowsApps\SpotifyAB.*
                    </code>{" "}
                    against external patching. Install the official Spotify
                    Desktop installer, then click{" "}
                    <strong className="text-fg">Re-Detect</strong>.
                  </p>
                  {detection.store_package_path && (
                    <span className="font-mono text-[11px] text-faint">
                      Detected package: {detection.store_package_path}
                    </span>
                  )}
                </div>
              </div>
              <button
                type="button"
                onClick={() => onOpenUrl(OFFICIAL_SPOTIFY_WINDOWS_URL)}
                className="inline-flex shrink-0 cursor-pointer items-center gap-2 rounded-lg px-4 py-2.5 text-xs font-semibold transition-transform active:scale-[0.98]"
                style={{
                  backgroundColor: "var(--warn)",
                  color: "#090b0e",
                }}
              >
                <Download className="h-3.5 w-3.5" />
                Download Official Spotify
                <ExternalLink className="h-3 w-3" />
              </button>
            </div>
          )}

          {/* Not Found Callout */}
          {detection.status === "NotFound" && (
            <div
              className="flex flex-col justify-between gap-4 rounded-xl p-4 md:flex-row md:items-center"
              style={{
                backgroundColor:
                  "color-mix(in srgb, var(--bad) 10%, var(--panel))",
                border:
                  "1px solid color-mix(in srgb, var(--bad) 35%, transparent)",
              }}
            >
              <div className="flex items-start gap-3">
                <AlertTriangle
                  className="mt-0.5 h-5 w-5 shrink-0"
                  style={{ color: "var(--bad)" }}
                />
                <div className="flex flex-col gap-1">
                  <span className="text-sm font-semibold text-fg">
                    Official Spotify Desktop installation not found
                  </span>
                  <p className="text-xs leading-relaxed text-muted">
                    Install Spotify for Windows or point Sourcetify to your
                    custom Spotify folder containing{" "}
                    <code className="font-mono text-fg">Apps\xpui.spa</code>.
                  </p>
                </div>
              </div>
              <button
                type="button"
                onClick={() => onOpenUrl(OFFICIAL_SPOTIFY_WINDOWS_URL)}
                className="inline-flex shrink-0 cursor-pointer items-center gap-2 rounded-lg px-4 py-2.5 text-xs font-semibold"
                style={{
                  backgroundColor: "var(--accent)",
                  color: "var(--on-accent)",
                }}
              >
                <Download className="h-3.5 w-3.5" />
                Official Spotify Installer
                <ExternalLink className="h-3 w-3" />
              </button>
            </div>
          )}

          {/* Collapsible Custom Spotify Path Input */}
          {(pathEditorOpen || detection.status === "NotFound") && (
            <div
              className="flex flex-col gap-2 rounded-xl p-3.5 sm:flex-row sm:items-center"
              style={{
                backgroundColor: "var(--panel)",
                border: "1px solid var(--line)",
              }}
            >
              <input
                type="text"
                value={customPathDraft}
                onChange={(e) => setCustomPathDraft(e.target.value)}
                placeholder="C:\Users\<You>\AppData\Roaming\Spotify"
                aria-label="Custom Spotify installation directory"
                className="w-full rounded-lg px-3 py-2 font-mono text-xs text-fg placeholder:text-faint"
                style={{
                  backgroundColor: "var(--surface)",
                  border: "1px solid var(--line-strong)",
                }}
              />
              <div className="flex shrink-0 items-center gap-2">
                <button
                  type="button"
                  onClick={handleSaveCustomPath}
                  disabled={isBusy}
                  className="cursor-pointer rounded-lg px-3.5 py-2 text-xs font-semibold disabled:cursor-not-allowed disabled:opacity-50"
                  style={{
                    backgroundColor: "var(--accent)",
                    color: "var(--on-accent)",
                  }}
                >
                  Save & Scan
                </button>
                {config.custom_spotify_path && (
                  <button
                    type="button"
                    onClick={() => {
                      setCustomPathDraft("");
                      onSetCustomPath(null);
                      setPathEditorOpen(false);
                    }}
                    className="cursor-pointer rounded-lg px-3 py-2 text-xs text-muted hover:text-fg"
                    style={{
                      backgroundColor: "var(--raised)",
                      border: "1px solid var(--line)",
                    }}
                  >
                    Auto
                  </button>
                )}
              </div>
            </div>
          )}

          {/* Primary Patch Action Bar */}
          <div className="flex flex-wrap items-center gap-2.5 pt-1">
            <motion.button
              type="button"
              whileTap={reducedMotion ? undefined : { scale: 0.98 }}
              transition={springTransition}
              disabled={isBusy || !isOfficialFound}
              onClick={onApplyPatch}
              className="inline-flex cursor-pointer items-center gap-2 rounded-xl px-5 py-2.5 text-sm font-semibold transition-opacity disabled:cursor-not-allowed disabled:opacity-45"
              style={{
                backgroundColor: "var(--accent)",
                color: "var(--on-accent)",
              }}
            >
              <Sparkles className="h-4 w-4" />
              {primaryCtaLabel}
            </motion.button>

            {isOfficialFound && (
              <motion.button
                type="button"
                whileTap={reducedMotion ? undefined : { scale: 0.98 }}
                transition={springTransition}
                disabled={isBusy}
                onClick={onLaunchSpotify}
                className="inline-flex cursor-pointer items-center gap-2 rounded-xl px-4 py-2.5 text-sm font-medium text-fg transition-colors hover:bg-hover disabled:cursor-not-allowed disabled:opacity-50"
                style={{
                  backgroundColor: "var(--raised)",
                  border: "1px solid var(--line-strong)",
                }}
              >
                <Play className="h-4 w-4" style={{ color: "var(--accent)" }} />
                Launch Spotify
              </motion.button>
            )}

            {isOfficialFound && (isPatched || needsRepatch || backup !== null) && (
              <motion.button
                type="button"
                whileTap={reducedMotion ? undefined : { scale: 0.98 }}
                transition={springTransition}
                disabled={isBusy}
                onClick={onRestoreStock}
                className="inline-flex cursor-pointer items-center gap-2 rounded-xl px-4 py-2.5 text-sm font-medium text-muted transition-colors hover:text-fg disabled:cursor-not-allowed disabled:opacity-50"
                style={{
                  backgroundColor: "var(--panel)",
                  border: "1px solid var(--line)",
                }}
              >
                <RotateCcw className="h-4 w-4" />
                Restore Stock
              </motion.button>
            )}

            <motion.button
              type="button"
              whileTap={reducedMotion ? undefined : { scale: 0.98 }}
              transition={springTransition}
              onClick={() => onNavigate("customizer")}
              className="inline-flex cursor-pointer items-center gap-2 rounded-xl px-4 py-2.5 text-sm font-medium text-fg transition-colors"
              style={{
                backgroundColor: "var(--panel)",
                border: "1px solid var(--line-strong)",
              }}
            >
              <Disc3 className="h-4 w-4" style={{ color: "var(--accent)" }} />
              Visual Customizer
            </motion.button>
          </div>
        </div>
      </motion.section>

      {/* 4 Bento Stat Cards */}
      <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-4">
        {/* Card 1: Active Theme */}
        <motion.button
          type="button"
          variants={reducedMotion ? undefined : BENTO_ITEM}
          whileHover={reducedMotion ? undefined : { y: -2 }}
          transition={springTransition}
          onClick={() => onNavigate("themes")}
          className="bento-card flex cursor-pointer flex-col justify-between gap-4 p-5 text-left transition-colors hover:border-line-strong"
        >
          <div className="flex w-full items-center justify-between">
            <div className="flex items-center gap-2 text-xs font-medium text-muted">
              <Palette className="h-4 w-4" style={{ color: "var(--accent)" }} />
              Active Theme
            </div>
            <ArrowUpRight className="h-4 w-4 text-faint" />
          </div>

          <div className="flex flex-col gap-2">
            <div className="font-brand text-lg font-semibold text-fg">
              {activeTheme?.name ?? config.theme_id}
            </div>
            <div className="flex items-center justify-between">
              <div className="flex items-center gap-1.5">
                {(activeTheme?.swatches ?? ["#000000", "#0a0a0a", "#7fe3c4"]).map(
                  (swatch, idx) => (
                    <span
                      key={`${swatch}-${idx}`}
                      className="h-3.5 w-3.5 rounded-full"
                      style={{
                        backgroundColor: swatch,
                        border: "1px solid var(--line-strong)",
                      }}
                    />
                  ),
                )}
              </div>
              <span className="font-mono text-[11px] text-muted">
                {config.sync_studio_theme ? "Studio synced" : "Spotify only"}
              </span>
            </div>
          </div>
        </motion.button>

        {/* Card 2: Play Bar & PFP Frame Studio */}
        <motion.button
          type="button"
          variants={reducedMotion ? undefined : BENTO_ITEM}
          whileHover={reducedMotion ? undefined : { y: -2 }}
          transition={springTransition}
          onClick={() => onNavigate("customizer")}
          className="bento-card flex cursor-pointer flex-col justify-between gap-4 p-5 text-left transition-colors hover:border-line-strong"
        >
          <div className="flex w-full items-center justify-between">
            <div className="flex items-center gap-2 text-xs font-medium text-muted">
              <Disc3 className="h-4 w-4" style={{ color: "var(--accent)" }} />
              Visual Studio
            </div>
            <ArrowUpRight className="h-4 w-4 text-faint" />
          </div>

          <div className="flex flex-col gap-1.5">
            <div className="truncate font-brand text-base font-semibold text-fg">
              {activePlayBar?.name ?? config.player_bar_style}
            </div>
            <div className="flex items-center justify-between gap-2 text-[11px] text-muted">
              <span>PFP Frame</span>
              <span className="truncate font-mono text-fg">
                {activePfpFrame?.name ?? config.pfp_frame_style}
              </span>
            </div>
          </div>
        </motion.button>

        {/* Card 2: Anti-Lag & Extensions */}
        <motion.button
          type="button"
          variants={reducedMotion ? undefined : BENTO_ITEM}
          whileHover={reducedMotion ? undefined : { y: -2 }}
          transition={springTransition}
          onClick={() => onNavigate("extensions")}
          className="bento-card flex cursor-pointer flex-col justify-between gap-4 p-5 text-left transition-colors hover:border-line-strong"
        >
          <div className="flex w-full items-center justify-between">
            <div className="flex items-center gap-2 text-xs font-medium text-muted">
              <Layers className="h-4 w-4" style={{ color: "var(--accent)" }} />
              Anti-Lag & Extensions
            </div>
            <ArrowUpRight className="h-4 w-4 text-faint" />
          </div>

          <div className="flex flex-col gap-1.5">
            <div className="flex items-baseline gap-2">
              <span className="font-mono text-2xl font-semibold tabular-nums text-fg">
                {activeExtensionCount}
              </span>
              <span className="font-mono text-xs tabular-nums text-faint">
                / {totalExtensionCount} active
              </span>
            </div>
            <div className="flex items-center justify-between text-[11px] text-muted">
              <span>Motion profile</span>
              <span className="font-mono text-fg">{config.motion_profile}</span>
            </div>
          </div>
        </motion.button>

        {/* Card 3: Backup SHA-256 & Auto-Repatch */}
        <motion.button
          type="button"
          variants={reducedMotion ? undefined : BENTO_ITEM}
          whileHover={reducedMotion ? undefined : { y: -2 }}
          transition={springTransition}
          onClick={() => onNavigate("settings")}
          className="bento-card flex cursor-pointer flex-col justify-between gap-4 p-5 text-left transition-colors hover:border-line-strong"
        >
          <div className="flex w-full items-center justify-between">
            <div className="flex items-center gap-2 text-xs font-medium text-muted">
              <ShieldCheck
                className="h-4 w-4"
                style={{ color: "var(--accent)" }}
              />
              Backup & Guard
            </div>
            <ArrowUpRight className="h-4 w-4 text-faint" />
          </div>

          <div className="flex flex-col gap-1.5">
            <div className="truncate font-mono text-xs font-medium tabular-nums text-fg">
              {backup
                ? shortenHash(backup.stock_xpui_sha256)
                : "No backup created yet"}
            </div>
            <div className="flex items-center justify-between text-[11px] text-muted">
              <span>Auto-Repatch</span>
              <span
                className="font-mono"
                style={{
                  color: config.auto_repatch ? "var(--accent)" : "var(--faint)",
                }}
              >
                {config.auto_repatch ? "Enabled" : "Off"}
              </span>
            </div>
          </div>
        </motion.button>
      </div>

      {/* 1-Click Recommended Anti-Lag Preset Card */}
      <motion.section
        variants={reducedMotion ? undefined : BENTO_ITEM}
        className="bento-card flex flex-col justify-between gap-4 p-5 md:flex-row md:items-center"
      >
        <div className="flex items-start gap-3.5">
          <div
            className="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl"
            style={{
              backgroundColor: "var(--accent-soft)",
              border: "1px solid var(--line)",
            }}
          >
            <Zap className="h-5 w-5" style={{ color: "var(--accent)" }} />
          </div>
          <div className="flex flex-col gap-1">
            <div className="flex flex-wrap items-center gap-2">
              <h2 className="font-brand text-base font-semibold text-fg">
                Recommended Anti-Lag Preset
              </h2>
              <span
                className="rounded-full px-2 py-0.5 font-mono text-[10px] font-medium"
                style={{
                  color: "var(--accent)",
                  backgroundColor: "var(--accent-soft)",
                }}
              >
                120Hz Tuned
              </span>
            </div>
            <p className="max-w-2xl text-xs leading-relaxed text-muted">
              Enables{" "}
              <span className="text-fg">Anti-Lag Canvas Engine</span>,{" "}
              <span className="text-fg">GPU 120Hz Motion</span>,{" "}
              <span className="text-fg">Clean Bloat & Upsells</span>, and{" "}
              <span className="text-fg">Compact Sidebar Density</span> with the{" "}
              <code className="font-mono text-fg">snappy-120hz</code> motion
              profile in one click.
            </p>
          </div>
        </div>

        <motion.button
          type="button"
          whileTap={reducedMotion ? undefined : { scale: 0.98 }}
          transition={springTransition}
          disabled={isBusy}
          onClick={onApplyAntiLagPreset}
          className="inline-flex shrink-0 cursor-pointer items-center gap-2 rounded-xl px-4 py-2.5 text-xs font-semibold transition-colors disabled:cursor-not-allowed disabled:opacity-50"
          style={
            antiLagPresetAlreadyActive
              ? {
                  backgroundColor: "var(--accent-soft)",
                  color: "var(--accent)",
                  border: "1px solid var(--line-strong)",
                }
              : {
                  backgroundColor: "var(--raised)",
                  color: "var(--fg)",
                  border: "1px solid var(--line-strong)",
                }
          }
        >
          {antiLagPresetAlreadyActive ? (
            <>
              <CheckCircle2 className="h-4 w-4" />
              Anti-Lag Preset Active
            </>
          ) : (
            <>
              <Cpu className="h-4 w-4" style={{ color: "var(--accent)" }} />
              Apply Anti-Lag Preset
            </>
          )}
        </motion.button>
      </motion.section>

      {/* Spotify Health, Optimizer & Local Listening Stats */}
      <div className="grid gap-4 lg:grid-cols-2">
        <motion.section
          variants={reducedMotion ? undefined : BENTO_ITEM}
          className="bento-card flex flex-col gap-4 p-5"
        >
          <div className="flex items-center justify-between gap-2">
            <div className="flex items-center gap-2">
              <HardDrive className="h-4 w-4" style={{ color: "var(--accent)" }} />
              <h2 className="font-brand text-sm font-semibold text-fg">
                Spotify Health & Optimizer
              </h2>
            </div>
            <button
              type="button"
              onClick={refreshHealthAndStats}
              className="cursor-pointer rounded-lg p-1 text-muted hover:text-fg"
              aria-label="Refresh health"
            >
              <RefreshCw className="h-3.5 w-3.5" />
            </button>
          </div>

          <div className="grid grid-cols-3 gap-2.5">
            <div className="rounded-xl p-3" style={{ backgroundColor: "var(--raised)", border: "1px solid var(--line)" }}>
              <div className="text-[10px] uppercase tracking-wider text-muted">RAM Usage</div>
              <div className="mt-1 font-mono text-base font-semibold text-fg tabular-nums">
                {health?.running ? `${health.ram_mb} MB` : "Closed"}
              </div>
              <div className="font-mono text-[10px] text-faint">
                {health?.running ? `${health.process_count} proc` : "—"}
              </div>
            </div>
            <div className="rounded-xl p-3" style={{ backgroundColor: "var(--raised)", border: "1px solid var(--line)" }}>
              <div className="text-[10px] uppercase tracking-wider text-muted">Disk Cache</div>
              <div className="mt-1 font-mono text-base font-semibold text-fg tabular-nums">
                {health
                  ? `${((health.cache_bytes + health.storage_bytes) / (1024 * 1024)).toFixed(0)} MB`
                  : "—"}
              </div>
              <div className="font-mono text-[10px] text-faint">
                {health?.cache_limit_mb ? `Cap ${health.cache_limit_mb} MB` : "Unlimited"}
              </div>
            </div>
            <div className="rounded-xl p-3" style={{ backgroundColor: "var(--raised)", border: "1px solid var(--line)" }}>
              <div className="text-[10px] uppercase tracking-wider text-muted">HW Accel</div>
              <div className="mt-1 font-mono text-base font-semibold text-fg">
                {health?.hardware_acceleration === false
                  ? "Off"
                  : health?.hardware_acceleration === true
                    ? "On"
                    : "Stock"}
              </div>
              <div className="font-mono text-[10px] text-faint">prefs</div>
            </div>
          </div>

          <div className="flex flex-wrap gap-2">
            <button
              type="button"
              disabled={clearingCache}
              onClick={() => {
                setClearingCache(true);
                void clearSpotifyCache()
                  .then((bytes) => {
                    const mb = (bytes / (1024 * 1024)).toFixed(1);
                    onNotify?.("success", "Cache cleared", `Freed ${mb} MB without logging you out.`);
                    refreshHealthAndStats();
                  })
                  .catch((e) => onNotify?.("error", "Cache clear failed", String(e)))
                  .finally(() => setClearingCache(false));
              }}
              className="inline-flex cursor-pointer items-center gap-1.5 rounded-xl px-3 py-2 text-xs font-semibold disabled:opacity-50"
              style={{ backgroundColor: "var(--raised)", color: "var(--fg)", border: "1px solid var(--line-strong)" }}
            >
              <Trash2 className="h-3.5 w-3.5" style={{ color: "var(--accent)" }} />
              {clearingCache ? "Clearing…" : "Clear Cache"}
            </button>

            <button
              type="button"
              disabled={trimmingRam}
              onClick={() => {
                setTrimmingRam(true);
                void trimSpotifyRam()
                  .then((rep) => {
                    if (rep.trimmed_processes === 0) {
                      onNotify?.("info", "Spotify not running", "Launch Spotify first to trim idle RAM.");
                    } else {
                      onNotify?.(
                        "success",
                        "RAM trimmed",
                        `${rep.ram_before_mb} MB → ${rep.ram_after_mb} MB (freed ${rep.freed_mb} MB across ${rep.trimmed_processes} proc).`,
                      );
                    }
                    refreshHealthAndStats();
                  })
                  .catch((e) => onNotify?.("error", "Trim RAM failed", String(e)))
                  .finally(() => setTrimmingRam(false));
              }}
              className="inline-flex cursor-pointer items-center gap-1.5 rounded-xl px-3 py-2 text-xs font-semibold disabled:opacity-50"
              style={{ backgroundColor: "var(--raised)", color: "var(--accent)", border: "1px solid var(--line-strong)" }}
            >
              <Cpu className="h-3.5 w-3.5" />
              {trimmingRam ? "Trimming…" : "Trim RAM"}
            </button>

            {onUpdateConfig && (
              <button
                type="button"
                onClick={() => {
                  const nextExts = Array.from(
                    new Set([
                      ...config.enabled_extensions,
                      "ram-saver-engine",
                      "zero-video-mode",
                      "telemetry-blocker",
                      "anti-lag-canvas",
                      "oled-pure-black-cards",
                      "clean-bloat",
                      "hide-podcasts-audiobooks",
                    ]),
                  );
                  const nextDebloat = Array.from(
                    new Set([
                      ...config.debloat_flags,
                      "hide-switch-to-video",
                      "hide-merch-concerts",
                      "hide-whats-new",
                      "hide-install-app",
                    ]),
                  );
                  onUpdateConfig({
                    low_ram_launch_flags: true,
                    auto_trim_ram: true,
                    spotify_cache_limit_mb: 256,
                    enabled_extensions: nextExts,
                    debloat_flags: nextDebloat,
                  });
                  onNotify?.(
                    "success",
                    "Ultra-Light RAM Profile enabled",
                    "Click Re-Apply Patch and Restart Clean to activate all low-RAM optimizations.",
                  );
                }}
                className="inline-flex cursor-pointer items-center gap-1.5 rounded-xl px-3 py-2 text-xs font-semibold"
                style={{ backgroundColor: "var(--accent-soft)", color: "var(--accent)", border: "1px solid var(--line-strong)" }}
              >
                <Zap className="h-3.5 w-3.5" />
                Ultra-Light RAM Profile
              </button>
            )}

            <button
              type="button"
              onClick={() => {
                void restartSpotifyClean()
                  .then(() => {
                    onNotify?.("info", "Spotify restarted", "Reclaimed CEF memory cleanly.");
                    window.setTimeout(refreshHealthAndStats, 1500);
                  })
                  .catch((e) => onNotify?.("error", "Restart failed", String(e)));
              }}
              className="inline-flex cursor-pointer items-center gap-1.5 rounded-xl px-3 py-2 text-xs font-semibold"
              style={{ backgroundColor: "var(--raised)", color: "var(--fg)", border: "1px solid var(--line-strong)" }}
            >
              <RotateCcw className="h-3.5 w-3.5" />
              Restart Clean
            </button>

            <button
              type="button"
              onClick={() => {
                void toggleMiniPlayer().catch((e) =>
                  onNotify?.("error", "Mini-Player failed", String(e)),
                );
              }}
              className="inline-flex cursor-pointer items-center gap-1.5 rounded-xl px-3 py-2 text-xs font-semibold"
              style={{ backgroundColor: "var(--accent-soft)", color: "var(--accent)", border: "1px solid var(--line-strong)" }}
            >
              <PictureInPicture2 className="h-3.5 w-3.5" />
              Mini-Player
            </button>

            {onApplySafeMode && (
              <button
                type="button"
                disabled={isBusy}
                onClick={onApplySafeMode}
                className="inline-flex cursor-pointer items-center gap-1.5 rounded-xl px-3 py-2 text-xs font-semibold disabled:opacity-50"
                style={{ backgroundColor: "var(--raised)", color: "var(--warn)", border: "1px solid var(--line)" }}
              >
                <ShieldAlert className="h-3.5 w-3.5" />
                Safe Mode Patch
              </button>
            )}
          </div>
        </motion.section>

        <motion.section
          variants={reducedMotion ? undefined : BENTO_ITEM}
          className="bento-card flex flex-col gap-3 p-5"
        >
          <div className="flex items-center justify-between gap-2">
            <div className="flex items-center gap-2">
              <Disc3 className="h-4 w-4" style={{ color: "var(--accent)" }} />
              <h2 className="font-brand text-sm font-semibold text-fg">
                Local Listening Stats
              </h2>
              <span className="rounded-full bg-white/5 px-2 py-0.5 font-mono text-[10px] text-muted">
                100% private
              </span>
            </div>
            {(stats?.total_plays ?? 0) > 0 && (
              <button
                type="button"
                onClick={() => {
                  void clearListeningStats().then(() => {
                    onNotify?.("info", "Stats cleared", "Removed local listening history.");
                    refreshHealthAndStats();
                  });
                }}
                className="cursor-pointer text-[11px] text-muted hover:text-bad"
              >
                Clear
              </button>
            )}
          </div>

          <div className="grid grid-cols-2 gap-2.5">
            <div className="rounded-xl p-3" style={{ backgroundColor: "var(--raised)", border: "1px solid var(--line)" }}>
              <div className="text-[10px] uppercase tracking-wider text-muted">Today</div>
              <div className="mt-1 font-mono text-lg font-semibold text-fg tabular-nums">
                {stats?.plays_today ?? 0} plays
              </div>
            </div>
            <div className="rounded-xl p-3" style={{ backgroundColor: "var(--raised)", border: "1px solid var(--line)" }}>
              <div className="text-[10px] uppercase tracking-wider text-muted">All-Time Local</div>
              <div className="mt-1 font-mono text-lg font-semibold text-fg tabular-nums">
                {stats?.total_plays ?? 0} plays
              </div>
            </div>
          </div>

          <div className="space-y-1.5 text-xs">
            <div className="flex items-center justify-between gap-2 rounded-lg px-3 py-2" style={{ backgroundColor: "var(--panel)", border: "1px solid var(--line)" }}>
              <span className="text-muted">Top Artist</span>
              <span className="truncate font-semibold text-fg">
                {stats?.top_artists[0]
                  ? `${stats.top_artists[0][0]} (${stats.top_artists[0][1]})`
                  : "Play tracks in Spotify"}
              </span>
            </div>
            <div className="flex items-center justify-between gap-2 rounded-lg px-3 py-2" style={{ backgroundColor: "var(--panel)", border: "1px solid var(--line)" }}>
              <span className="text-muted">Top Track</span>
              <span className="truncate font-semibold text-fg">
                {stats?.top_tracks[0]
                  ? `${stats.top_tracks[0][0]} (${stats.top_tracks[0][1]})`
                  : "—"}
              </span>
            </div>
          </div>
        </motion.section>
      </div>
    </motion.div>
  );
}
