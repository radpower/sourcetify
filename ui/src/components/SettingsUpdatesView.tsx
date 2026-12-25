import { useEffect, useState } from "react";
import { motion } from "framer-motion";
import {
  AlertCircle,
  CheckCircle2,
  Download,
  ExternalLink,
  FolderOpen,
  GitBranch,
  HardDrive,
  RefreshCw,
  RotateCcw,
  ShieldCheck,
  Sliders,
} from "lucide-react";
import {
  exportBackupBundle,
  getAudioBridgeStatus,
  importBackupBundle,
  type AudioBridgeStatus,
  type PatcherConfig,
  type SystemState,
  type UpdateInfo,
  type UpdateStatus,
} from "../lib/tauri";
import { BENTO_ITEM, BENTO_STAGGER, SPRING_SNAPPY } from "../motion/springs";

export interface SettingsUpdatesViewProps {
  state: SystemState;
  updateStatus: UpdateStatus;
  isPatching: boolean;
  onCheckUpdates: () => void;
  onDownloadUpdate: (info: UpdateInfo) => void;
  onInstallUpdate: (installerPath: string) => void;
  onSetCustomPath: (path: string | null) => void;
  onRestoreStock: () => void;
  onUpdateConfig: (patch: Partial<PatcherConfig>) => void;
  onOpenUrl: (url: string) => void;
  onBundleImported?: (next: SystemState) => void;
}

function formatBytesMb(bytes: number): string {
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

function formatEpochTime(epochSecs: number): string {
  if (!epochSecs) return "—";
  try {
    return new Date(epochSecs * 1000).toLocaleString(undefined, {
      month: "short",
      day: "numeric",
      hour: "2-digit",
      minute: "2-digit",
    });
  } catch {
    return `${epochSecs}`;
  }
}

function shortHash(hash: string | null | undefined): string {
  if (!hash) return "—";
  return hash.length > 16 ? `${hash.slice(0, 16)}…` : hash;
}

interface SwitchRowProps {
  label: string;
  description: string;
  checked: boolean;
  reducedMotion: boolean;
  onToggle: () => void;
}

function SwitchRow({
  label,
  description,
  checked,
  reducedMotion,
  onToggle,
}: SwitchRowProps) {
  return (
    <div
      className="flex items-center justify-between gap-4 rounded-xl px-3.5 py-3"
      style={{
        backgroundColor: "var(--raised)",
        border: "1px solid var(--line)",
      }}
    >
      <div className="min-w-0">
        <div
          className="text-sm font-medium"
          style={{ color: "var(--fg)" }}
        >
          {label}
        </div>
        <div
          className="mt-0.5 text-xs leading-relaxed"
          style={{ color: "var(--muted)" }}
        >
          {description}
        </div>
      </div>

      <button
        type="button"
        role="switch"
        aria-checked={checked}
        aria-label={label}
        onClick={onToggle}
        className="relative inline-flex h-6 w-11 shrink-0 cursor-pointer items-center rounded-full p-0.5 transition-colors"
        style={{
          backgroundColor: checked ? "var(--accent)" : "var(--hover)",
          border: "1px solid var(--line-strong)",
        }}
      >
        <motion.span
          layout
          transition={reducedMotion ? { duration: 0.01 } : SPRING_SNAPPY}
          className="block h-4 w-4 rounded-full"
          style={{
            backgroundColor: checked ? "var(--on-accent)" : "var(--fg)",
            marginLeft: checked ? "auto" : "0px",
          }}
        />
      </button>
    </div>
  );
}

export function SettingsUpdatesView({
  state,
  updateStatus,
  isPatching,
  onCheckUpdates,
  onDownloadUpdate,
  onInstallUpdate,
  onSetCustomPath,
  onRestoreStock,
  onUpdateConfig,
  onOpenUrl,
  onBundleImported,
}: SettingsUpdatesViewProps) {
  const { config, detection, backup, app_version, github_repo } = state;
  const reducedMotion = config.reduced_motion;

  const [pathDraft, setPathDraft] = useState(config.custom_spotify_path ?? "");
  const [eqStatus, setEqStatus] = useState<AudioBridgeStatus | null>(null);

  useEffect(() => {
    setPathDraft(config.custom_spotify_path ?? "");
  }, [config.custom_spotify_path]);

  useEffect(() => {
    let active = true;
    const poll = () => {
      void getAudioBridgeStatus()
        .then((st) => {
          if (active) setEqStatus(st);
        })
        .catch(() => {});
    };
    poll();
    const timer = window.setInterval(poll, 3000);
    return () => {
      active = false;
      window.clearInterval(timer);
    };
  }, [config.audio_eq_bridge]);

  const repoUrl = `https://github.com/${github_repo}`;
  const releasesUrl = `${repoUrl}/releases`;
  const canRestore =
    detection.status === "FoundOfficial" &&
    !isPatching &&
    (backup !== null || detection.patch_status !== "Stock");

  return (
    <motion.div
      variants={reducedMotion ? undefined : BENTO_STAGGER}
      initial={reducedMotion ? false : "initial"}
      animate="animate"
      className="mx-auto flex w-full max-w-5xl flex-col gap-5 pb-8"
    >
      {/* Header */}
      <motion.div
        variants={reducedMotion ? undefined : BENTO_ITEM}
        className="flex flex-wrap items-end justify-between gap-4"
      >
        <div>
          <h1
            className="text-2xl font-semibold tracking-tight"
            style={{ fontFamily: "var(--font-brand)", color: "var(--fg)" }}
          >
            Updates & Settings
          </h1>
          <p className="mt-1 text-sm" style={{ color: "var(--muted)" }}>
            GitHub Releases auto-updater, Spotify backup integrity, and Studio
            120Hz preferences.
          </p>
        </div>

        <button
          type="button"
          onClick={() => onOpenUrl(repoUrl)}
          className="inline-flex cursor-pointer items-center gap-2 rounded-xl px-3.5 py-2 text-xs font-medium transition-colors"
          style={{
            backgroundColor: "var(--surface)",
            border: "1px solid var(--line-strong)",
            color: "var(--fg)",
          }}
        >
          <GitBranch className="h-3.5 w-3.5" style={{ color: "var(--accent)" }} />
          <span className="font-mono">{github_repo}</span>
          <ExternalLink
            className="h-3 w-3"
            style={{ color: "var(--muted)" }}
          />
        </button>
      </motion.div>

      {/* Bento Card 1: GitHub Auto-Updater */}
      <motion.section
        variants={reducedMotion ? undefined : BENTO_ITEM}
        className="bento-card p-5"
      >
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="flex items-center gap-3">
            <div
              className="flex h-10 w-10 items-center justify-center rounded-xl"
              style={{
                backgroundColor: "var(--accent-soft)",
                border: "1px solid var(--line)",
              }}
            >
              <Download className="h-5 w-5" style={{ color: "var(--accent)" }} />
            </div>
            <div>
              <div className="flex items-center gap-2">
                <h2
                  className="text-base font-semibold"
                  style={{ fontFamily: "var(--font-brand)", color: "var(--fg)" }}
                >
                  GitHub Auto-Updater
                </h2>
                <span
                  className="rounded-full px-2 py-0.5 font-mono text-[11px] tabular-nums"
                  style={{
                    backgroundColor: "var(--raised)",
                    border: "1px solid var(--line-strong)",
                    color: "var(--accent)",
                  }}
                >
                  v{app_version}
                </span>
              </div>
              <p className="text-xs" style={{ color: "var(--muted)" }}>
                Verified updates from{" "}
                <span className="font-mono">{github_repo}</span>
              </p>
            </div>
          </div>

          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={() => onOpenUrl(releasesUrl)}
              className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg px-3 py-1.5 text-xs font-medium"
              style={{
                backgroundColor: "var(--raised)",
                border: "1px solid var(--line)",
                color: "var(--muted)",
              }}
            >
              <span>Releases</span>
              <ExternalLink className="h-3 w-3" />
            </button>

            <button
              type="button"
              disabled={
                updateStatus.kind === "checking" ||
                updateStatus.kind === "downloading"
              }
              onClick={onCheckUpdates}
              className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg px-3.5 py-1.5 text-xs font-semibold disabled:cursor-not-allowed disabled:opacity-50"
              style={{
                backgroundColor: "var(--raised)",
                border: "1px solid var(--line-strong)",
                color: "var(--fg)",
              }}
            >
              <RefreshCw
                className={`h-3.5 w-3.5 ${
                  updateStatus.kind === "checking" ? "animate-spin" : ""
                }`}
                style={{ color: "var(--accent)" }}
              />
              <span>
                {updateStatus.kind === "checking" ? "Checking…" : "Check Now"}
              </span>
            </button>
          </div>
        </div>

        <div
          className="mt-4 rounded-xl p-4"
          style={{
            backgroundColor: "var(--panel)",
            border: "1px solid var(--line)",
          }}
        >
          {updateStatus.kind === "idle" && (
            <div className="flex items-center justify-between gap-3">
              <span className="text-xs" style={{ color: "var(--muted)" }}>
                Click <strong style={{ color: "var(--fg)" }}>Check Now</strong>{" "}
                to query GitHub Releases for a newer Sourcetify installer.
              </span>
            </div>
          )}

          {updateStatus.kind === "checking" && (
            <div className="flex flex-col gap-2.5">
              <div className="flex items-center gap-2 text-xs" style={{ color: "var(--fg)" }}>
                <RefreshCw
                  className="h-3.5 w-3.5 animate-spin"
                  style={{ color: "var(--accent)" }}
                />
                <span>Checking {github_repo} for latest release…</span>
              </div>
              <div
                className="h-1.5 w-full overflow-hidden rounded-full"
                style={{ backgroundColor: "var(--raised)" }}
              >
                <motion.div
                  className="h-full w-1/2 rounded-full"
                  style={{ backgroundColor: "var(--accent)" }}
                  animate={
                    reducedMotion
                      ? undefined
                      : { x: ["-60%", "140%"] }
                  }
                  transition={
                    reducedMotion
                      ? undefined
                      : { repeat: Infinity, duration: 1.1, ease: "easeInOut" }
                  }
                />
              </div>
            </div>
          )}

          {updateStatus.kind === "up_to_date" && (
            <div className="flex flex-wrap items-center justify-between gap-2">
              <div className="flex items-center gap-2 text-xs">
                <CheckCircle2
                  className="h-4 w-4"
                  style={{ color: "var(--good)" }}
                />
                <span style={{ color: "var(--good)" }}>
                  You are running the latest version (v{app_version}).
                </span>
              </div>
              <span
                className="font-mono text-[11px] tabular-nums"
                style={{ color: "var(--faint)" }}
              >
                Checked {formatEpochTime(updateStatus.data.checked_at_epoch_secs)}
              </span>
            </div>
          )}

          {updateStatus.kind === "available" && (
            <div className="flex flex-col gap-3">
              <div className="flex flex-wrap items-center justify-between gap-2">
                <div className="flex items-center gap-2">
                  <span
                    className="text-sm font-semibold"
                    style={{ color: "var(--accent)" }}
                  >
                    v{updateStatus.data.version} — {updateStatus.data.title}
                  </span>
                  {updateStatus.data.sha256 && (
                    <span
                      className="inline-flex items-center gap-1 rounded-full px-2 py-0.5 font-mono text-[11px]"
                      style={{
                        backgroundColor: "var(--good-soft)",
                        color: "var(--good)",
                      }}
                    >
                      <ShieldCheck className="h-3 w-3" />
                      SHA-256: {shortHash(updateStatus.data.sha256)}
                    </span>
                  )}
                </div>
                <span
                  className="font-mono text-xs tabular-nums"
                  style={{ color: "var(--muted)" }}
                >
                  {updateStatus.data.asset_name} ·{" "}
                  {formatBytesMb(updateStatus.data.asset_size_bytes)}
                </span>
              </div>

              <div
                className="max-h-36 overflow-y-auto whitespace-pre-wrap rounded-lg p-3 font-mono text-xs leading-relaxed"
                style={{
                  backgroundColor: "var(--surface)",
                  border: "1px solid var(--line)",
                  color: "var(--muted)",
                }}
              >
                {updateStatus.data.release_notes.trim() ||
                  "No release notes provided."}
              </div>

              <div className="flex flex-wrap items-center justify-end gap-2">
                <button
                  type="button"
                  onClick={() => onOpenUrl(updateStatus.data.html_url)}
                  className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg px-3 py-2 text-xs font-medium"
                  style={{
                    backgroundColor: "var(--raised)",
                    border: "1px solid var(--line)",
                    color: "var(--fg)",
                  }}
                >
                  <span>View Release</span>
                  <ExternalLink className="h-3 w-3" />
                </button>
                <button
                  type="button"
                  onClick={() => onDownloadUpdate(updateStatus.data)}
                  className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg px-4 py-2 text-xs font-semibold"
                  style={{
                    backgroundColor: "var(--accent)",
                    color: "var(--on-accent)",
                  }}
                >
                  <Download className="h-3.5 w-3.5" />
                  <span>Download Update</span>
                </button>
              </div>
            </div>
          )}

          {updateStatus.kind === "downloading" && (
            <div className="flex flex-col gap-2">
              <div className="flex items-center justify-between text-xs">
                <span style={{ color: "var(--fg)" }}>
                  Downloading{" "}
                  <span className="font-mono">
                    {updateStatus.data.info.asset_name}
                  </span>
                  …
                </span>
                <span
                  className="font-mono font-semibold tabular-nums"
                  style={{ color: "var(--accent)" }}
                >
                  {updateStatus.data.progress_percent}%
                </span>
              </div>
              <div
                className="h-2 w-full overflow-hidden rounded-full"
                style={{ backgroundColor: "var(--raised)" }}
              >
                <div
                  className="h-full rounded-full transition-[width] duration-150"
                  style={{
                    width: `${Math.min(
                      100,
                      Math.max(0, updateStatus.data.progress_percent),
                    )}%`,
                    backgroundColor: "var(--accent)",
                  }}
                />
              </div>
            </div>
          )}

          {updateStatus.kind === "ready_to_install" && (
            <div className="flex flex-wrap items-center justify-between gap-3">
              <div className="flex flex-col gap-1">
                <div className="flex items-center gap-2 text-sm font-medium">
                  <CheckCircle2
                    className="h-4 w-4"
                    style={{ color: "var(--good)" }}
                  />
                  <span style={{ color: "var(--good)" }}>
                    Sourcetify v{updateStatus.data.info.version} verified and
                    ready.
                  </span>
                </div>
                <span
                  className="font-mono text-[11px]"
                  style={{ color: "var(--muted)" }}
                >
                  Installer: {updateStatus.data.installer_path}
                </span>
              </div>

              <button
                type="button"
                onClick={() =>
                  onInstallUpdate(updateStatus.data.installer_path)
                }
                className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg px-4 py-2 text-xs font-semibold"
                style={{
                  backgroundColor: "var(--accent)",
                  color: "var(--on-accent)",
                }}
              >
                <Download className="h-3.5 w-3.5" />
                <span>Install & Restart</span>
              </button>
            </div>
          )}

          {updateStatus.kind === "error" && (
            <div className="flex flex-wrap items-center justify-between gap-3">
              <div className="flex items-center gap-2 text-xs">
                <AlertCircle
                  className="h-4 w-4 shrink-0"
                  style={{ color: "var(--bad)" }}
                />
                <span style={{ color: "var(--bad)" }}>{updateStatus.data}</span>
              </div>
              <button
                type="button"
                onClick={onCheckUpdates}
                className="cursor-pointer rounded-lg px-3 py-1.5 text-xs font-medium"
                style={{
                  backgroundColor: "var(--raised)",
                  border: "1px solid var(--line-strong)",
                  color: "var(--fg)",
                }}
              >
                Retry
              </button>
            </div>
          )}
        </div>

        <div className="mt-3">
          <SwitchRow
            label="Auto-check GitHub Releases on startup"
            description="Performs a single lightweight HTTPS check in the background when Studio launches."
            checked={config.auto_check_updates}
            reducedMotion={reducedMotion}
            onToggle={() =>
              onUpdateConfig({
                auto_check_updates: !config.auto_check_updates,
              })
            }
          />
        </div>
      </motion.section>

      {/* Bottom 2-Column Bento Grid: Spotify Path/Backups + Studio Preferences */}
      <div className="grid grid-cols-1 gap-5 lg:grid-cols-2">
        {/* Bento Card 2: Spotify Path & SHA-256 Backups */}
        <motion.section
          variants={reducedMotion ? undefined : BENTO_ITEM}
          className="bento-card flex flex-col gap-4 p-5"
        >
          <div className="flex items-center gap-2.5">
            <HardDrive className="h-4 w-4" style={{ color: "var(--accent)" }} />
            <h2
              className="text-base font-semibold"
              style={{ fontFamily: "var(--font-brand)", color: "var(--fg)" }}
            >
              Spotify Path & SHA-256 Backups
            </h2>
          </div>

          <div
            className="flex flex-col gap-2 rounded-xl p-3.5 text-xs"
            style={{
              backgroundColor: "var(--panel)",
              border: "1px solid var(--line)",
            }}
          >
            <div className="flex items-center justify-between gap-2">
              <span style={{ color: "var(--muted)" }}>Detected Install</span>
              <span
                className="font-mono font-medium"
                style={{ color: "var(--fg)" }}
              >
                {detection.version ?? detection.status} ·{" "}
                {detection.patch_status}
              </span>
            </div>
            <div className="flex items-center justify-between gap-2">
              <span style={{ color: "var(--muted)" }}>Active xpui.spa</span>
              <span
                className="font-mono tabular-nums"
                style={{ color: "var(--accent)" }}
              >
                {shortHash(detection.xpui_sha256)}
              </span>
            </div>
            <div className="flex items-center justify-between gap-2">
              <span style={{ color: "var(--muted)" }}>Stock Backup SHA</span>
              <span
                className="font-mono tabular-nums"
                style={{ color: "var(--good)" }}
              >
                {backup ? shortHash(backup.stock_xpui_sha256) : "Not backed up yet"}
              </span>
            </div>
            {detection.install_dir && (
              <div
                className="truncate pt-1 font-mono text-[11px]"
                style={{ color: "var(--faint)" }}
                title={detection.install_dir}
              >
                {detection.install_dir}
              </div>
            )}
          </div>

          {/* Custom Spotify Path Override */}
          <div className="flex flex-col gap-2">
            <label
              htmlFor="custom-spotify-path"
              className="flex items-center gap-1.5 text-xs font-medium"
              style={{ color: "var(--muted)" }}
            >
              <FolderOpen className="h-3.5 w-3.5" />
              <span>Custom Spotify Folder (optional)</span>
            </label>
            <div className="flex items-center gap-2">
              <input
                id="custom-spotify-path"
                type="text"
                value={pathDraft}
                onChange={(e) => setPathDraft(e.target.value)}
                placeholder="Auto-detect (%APPDATA%\\Spotify)"
                className="min-w-0 flex-1 rounded-lg px-3 py-2 font-mono text-xs"
                style={{
                  backgroundColor: "var(--raised)",
                  border: "1px solid var(--line-strong)",
                  color: "var(--fg)",
                }}
              />
              <button
                type="button"
                disabled={isPatching}
                onClick={() => onSetCustomPath(pathDraft.trim() || null)}
                className="cursor-pointer rounded-lg px-3 py-2 text-xs font-semibold disabled:opacity-50"
                style={{
                  backgroundColor: "var(--raised)",
                  border: "1px solid var(--line-strong)",
                  color: "var(--fg)",
                }}
              >
                Apply
              </button>
              {config.custom_spotify_path && (
                <button
                  type="button"
                  disabled={isPatching}
                  onClick={() => {
                    setPathDraft("");
                    onSetCustomPath(null);
                  }}
                  className="cursor-pointer rounded-lg px-2.5 py-2 text-xs"
                  style={{
                    backgroundColor: "var(--panel)",
                    border: "1px solid var(--line)",
                    color: "var(--muted)",
                  }}
                >
                  Reset
                </button>
              )}
            </div>
          </div>

          <SwitchRow
            label="Auto-repatch after Spotify updates"
            description="Automatically re-apply your theme and Anti-Lag extensions if Spotify updates xpui.spa."
            checked={config.auto_repatch}
            reducedMotion={reducedMotion}
            onToggle={() =>
              onUpdateConfig({ auto_repatch: !config.auto_repatch })
            }
          />

          <div className="mt-auto flex items-center justify-between gap-3 pt-1">
            <span className="text-xs" style={{ color: "var(--muted)" }}>
              Restores byte-for-byte stock{" "}
              <span className="font-mono">xpui.spa</span> &{" "}
              <span className="font-mono">prefs</span>.
            </span>
            <button
              type="button"
              disabled={!canRestore}
              onClick={onRestoreStock}
              className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg px-3.5 py-2 text-xs font-semibold disabled:cursor-not-allowed disabled:opacity-45"
              style={{
                backgroundColor: "var(--bad-soft)",
                border: "1px solid var(--bad)",
                color: "var(--bad)",
              }}
            >
              <RotateCcw className="h-3.5 w-3.5" />
              <span>Restore Factory Spotify</span>
            </button>
          </div>
        </motion.section>

        {/* Bento Card 3: Studio Preferences */}
        <motion.section
          variants={reducedMotion ? undefined : BENTO_ITEM}
          className="bento-card flex flex-col gap-3 p-5"
        >
          <div className="flex items-center gap-2.5 pb-1">
            <Sliders className="h-4 w-4" style={{ color: "var(--accent)" }} />
            <h2
              className="text-base font-semibold"
              style={{ fontFamily: "var(--font-brand)", color: "var(--fg)" }}
            >
              Studio Preferences
            </h2>
          </div>

          <SwitchRow
            label="120Hz FPS & Frame-Time HUD"
            description="Show rolling requestAnimationFrame FPS and frame-time telemetry in the titlebar."
            checked={config.fps_hud}
            reducedMotion={reducedMotion}
            onToggle={() => onUpdateConfig({ fps_hud: !config.fps_hud })}
          />

          <SwitchRow
            label="Reduced Motion"
            description="Collapse spring animations in Sourcetify Studio and respect prefers-reduced-motion."
            checked={config.reduced_motion}
            reducedMotion={reducedMotion}
            onToggle={() =>
              onUpdateConfig({ reduced_motion: !config.reduced_motion })
            }
          />

          <SwitchRow
            label="Minimize to System Tray"
            description="Keep Sourcetify running silently in the Windows tray so auto-repatch and live audio EQ stay active."
            checked={config.minimize_to_tray}
            reducedMotion={reducedMotion}
            onToggle={() =>
              onUpdateConfig({ minimize_to_tray: !config.minimize_to_tray })
            }
          />

          <SwitchRow
            label="Live Audio EQ Bridge (WASAPI)"
            description={
              eqStatus
                ? !config.audio_eq_bridge
                  ? "Disabled — Spectrum EQ uses play/pause fallback motion."
                  : eqStatus.capturing
                    ? `Capturing system audio on 127.0.0.1:${eqStatus.port} (${eqStatus.connected_clients} client).`
                    : eqStatus.running
                      ? `Listening on 127.0.0.1:${eqStatus.port} — activates only when Spotify connects.`
                      : "Starting loopback server…"
                : "Streams 5-band real audio levels from Windows WASAPI loopback to Spotify's Spectrum EQ."
            }
            checked={config.audio_eq_bridge}
            reducedMotion={reducedMotion}
            onToggle={() =>
              onUpdateConfig({ audio_eq_bridge: !config.audio_eq_bridge })
            }
          />

          <SwitchRow
            label="Sync Studio App Theme"
            description="Mirror your active Spotify patch theme across Sourcetify Studio surfaces and accents."
            checked={config.sync_studio_theme}
            reducedMotion={reducedMotion}
            onToggle={() =>
              onUpdateConfig({ sync_studio_theme: !config.sync_studio_theme })
            }
          />

          <SwitchRow
            label="Start Minimized with Windows"
            description="Launch Sourcetify silently in the tray on Windows sign-in so auto-repatch and live EQ stay ready."
            checked={config.start_with_windows}
            reducedMotion={reducedMotion}
            onToggle={() =>
              onUpdateConfig({ start_with_windows: !config.start_with_windows })
            }
          />

          <SwitchRow
            label="Global Windows Media Hotkeys"
            description="Ctrl+Alt+Space (Play/Pause), Ctrl+Alt+Left/Right (Prev/Next), Ctrl+Alt+M (Toggle Mini-Player)."
            checked={config.global_hotkeys}
            reducedMotion={reducedMotion}
            onToggle={() =>
              onUpdateConfig({ global_hotkeys: !config.global_hotkeys })
            }
          />

          <SwitchRow
            label="Low-RAM Spotify Launch Flags"
            description="Passes Chromium memory flags (--renderer-process-limit=2, JS heap cap, disabled breakpad/background net) when launching Spotify."
            checked={config.low_ram_launch_flags}
            reducedMotion={reducedMotion}
            onToggle={() =>
              onUpdateConfig({
                low_ram_launch_flags: !config.low_ram_launch_flags,
              })
            }
          />

          <SwitchRow
            label="Auto RAM Trimmer (Every 5 min)"
            description="Periodically trims idle Spotify working-set pages via Win32 while Sourcetify runs in the tray."
            checked={config.auto_trim_ram}
            reducedMotion={reducedMotion}
            onToggle={() =>
              onUpdateConfig({ auto_trim_ram: !config.auto_trim_ram })
            }
          />

          <div
            className="grid gap-2.5 rounded-xl p-3.5 sm:grid-cols-2"
            style={{ backgroundColor: "var(--raised)", border: "1px solid var(--line)" }}
          >
            <label className="flex flex-col gap-1">
              <span className="text-xs font-medium text-fg">Spotify Cache Cap (prefs)</span>
              <select
                value={config.spotify_cache_limit_mb ?? ""}
                onChange={(e) =>
                  onUpdateConfig({
                    spotify_cache_limit_mb: e.target.value ? Number(e.target.value) : null,
                  })
                }
                className="rounded-lg px-2.5 py-1.5 text-xs text-fg outline-none"
                style={{ backgroundColor: "var(--panel)", border: "1px solid var(--line-strong)" }}
              >
                <option value="">Default (Spotify managed)</option>
                <option value="256">256 MB (Ultra-Light)</option>
                <option value="512">512 MB</option>
                <option value="1024">1 GB</option>
                <option value="2048">2 GB</option>
                <option value="4096">4 GB</option>
              </select>
            </label>

            <label className="flex flex-col gap-1">
              <span className="text-xs font-medium text-fg">Spotify Hardware Accel (prefs)</span>
              <select
                value={
                  config.spotify_hardware_acceleration === null
                    ? ""
                    : config.spotify_hardware_acceleration
                      ? "true"
                      : "false"
                }
                onChange={(e) =>
                  onUpdateConfig({
                    spotify_hardware_acceleration:
                      e.target.value === "" ? null : e.target.value === "true",
                  })
                }
                className="rounded-lg px-2.5 py-1.5 text-xs text-fg outline-none"
                style={{ backgroundColor: "var(--panel)", border: "1px solid var(--line-strong)" }}
              >
                <option value="">Default (Spotify managed)</option>
                <option value="true">Enabled (GPU)</option>
                <option value="false">Disabled (CPU / Low-RAM)</option>
              </select>
            </label>
          </div>

          <div
            className="flex flex-wrap items-center justify-between gap-2 rounded-xl px-3.5 py-3"
            style={{ backgroundColor: "var(--panel)", border: "1px solid var(--line)" }}
          >
            <div>
              <div className="text-xs font-medium text-fg">Full Backup Bundle (.zip)</div>
              <div className="text-[11px] text-muted">Config, profiles, and community plugins.</div>
            </div>
            <div className="flex gap-2">
              <button
                type="button"
                onClick={() => {
                  void exportBackupBundle().then((arr) => {
                    if (arr.length === 0) return;
                    const blob = new Blob([new Uint8Array(arr)], { type: "application/zip" });
                    const url = URL.createObjectURL(blob);
                    const a = document.createElement("a");
                    a.href = url;
                    a.download = "sourcetify-backup.zip";
                    a.click();
                    URL.revokeObjectURL(url);
                  });
                }}
                className="cursor-pointer rounded-lg px-3 py-1.5 text-xs font-medium text-fg"
                style={{ backgroundColor: "var(--raised)", border: "1px solid var(--line-strong)" }}
              >
                Export .zip
              </button>
              <label
                className="cursor-pointer rounded-lg px-3 py-1.5 text-xs font-medium text-fg"
                style={{ backgroundColor: "var(--raised)", border: "1px solid var(--line-strong)" }}
              >
                Import .zip
                <input
                  type="file"
                  accept=".zip"
                  className="hidden"
                  onChange={(e) => {
                    const file = e.target.files?.[0];
                    e.target.value = "";
                    if (!file) return;
                    void file
                      .arrayBuffer()
                      .then((ab) => importBackupBundle(Array.from(new Uint8Array(ab))))
                      .then((next) => onBundleImported?.(next));
                  }}
                />
              </label>
            </div>
          </div>

          <div
            className="mt-auto flex items-center justify-between gap-3 rounded-xl px-3.5 py-3"
            style={{
              backgroundColor: "var(--panel)",
              border: "1px solid var(--line)",
            }}
          >
            <div>
              <div className="text-xs font-medium" style={{ color: "var(--fg)" }}>
                Open-Source Repository
              </div>
              <div className="font-mono text-[11px]" style={{ color: "var(--faint)" }}>
                MIT OR Apache-2.0 · {github_repo}
              </div>
            </div>
            <button
              type="button"
              onClick={() => onOpenUrl(repoUrl)}
              className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg px-3 py-1.5 text-xs font-medium"
              style={{
                backgroundColor: "var(--raised)",
                border: "1px solid var(--line-strong)",
                color: "var(--fg)",
              }}
            >
              <GitBranch className="h-3.5 w-3.5" />
              <span>GitHub</span>
              <ExternalLink className="h-3 w-3" />
            </button>
          </div>
        </motion.section>
      </div>
    </motion.div>
  );
}
