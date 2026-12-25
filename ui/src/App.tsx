import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { AnimatePresence, MotionConfig, motion } from "framer-motion";
import {
  applyPatch,
  applyPatchSafeMode,
  checkForUpdates,
  deleteProfile,
  deleteUserExtension,
  detectSpotify,
  downloadUpdate,
  exportConfigJson,
  getSystemState,
  importConfigJson,
  importUserExtension,
  installUpdate,
  launchSpotify,
  listenAutoRepatched,
  listenUpdateProgress,
  listProfiles,
  openExternalUrl,
  openUserExtensionsFolder,
  restoreStock,
  saveConfig,
  saveProfile,
  saveUserExtension,
  setCustomSpotifyPath,
  type PatcherConfig,
  type SavedProfile,
  type SaveUserExtensionInput,
  type StudioTab,
  type SystemState,
  type ToastItem,
  type ToastLevel,
  type UpdateInfo,
  type UpdateStatus,
  type UserExtensionInfo,
} from "./lib/tauri";
import { PAGE_VARIANTS, SPRING_INSTANT } from "./motion/springs";
import { type ThemeId } from "./themes/presets";
import { CustomizerView } from "./components/CustomizerView";
import { DashboardView } from "./components/DashboardView";
import { ExtensionsView } from "./components/ExtensionsView";
import { MotionLabView } from "./components/MotionLabView";
import { SettingsUpdatesView } from "./components/SettingsUpdatesView";
import { Sidebar } from "./components/Sidebar";
import { ThemesView } from "./components/ThemesView";
import { Titlebar } from "./components/Titlebar";
import { ToastStack } from "./components/ToastStack";

const RECOMMENDED_ANTI_LAG_EXTENSIONS = [
  "anti-lag-canvas",
  "gpu-120hz-motion",
  "clean-bloat",
  "compact-sidebar",
] as const;

type BusyAction = "idle" | "patching" | "restoring" | "detecting" | "path";

function patchFingerprint(
  cfg: PatcherConfig,
  userExtensions: readonly UserExtensionInfo[] = [],
): string {
  const enabledUserSet = new Set(cfg.enabled_user_extensions);
  const enabledUserPayloads = userExtensions
    .filter((ext) => enabledUserSet.has(ext.id))
    .map((ext) => ({
      id: ext.id,
      js_code: ext.js_code,
      css_code: ext.css_code,
    }))
    .sort((a, b) => a.id.localeCompare(b.id));

  return JSON.stringify({
    theme_id: cfg.theme_id,
    enabled_extensions: [...cfg.enabled_extensions].sort(),
    enabled_user_extensions: [...cfg.enabled_user_extensions].sort(),
    enabled_user_payloads: enabledUserPayloads,
    motion_profile: cfg.motion_profile,
    reduced_motion: cfg.reduced_motion,
    custom_css: cfg.custom_css,
    player_bar_style: cfg.player_bar_style,
    button_style: cfg.button_style,
    pfp_frame_style: cfg.pfp_frame_style,
    font_family: cfg.font_family,
    tracklist_density: cfg.tracklist_density,
    custom_theme: cfg.custom_theme,
    audio_eq_bridge: cfg.audio_eq_bridge,
    debloat_flags: [...cfg.debloat_flags].sort(),
    auto_skip_keywords: [...cfg.auto_skip_keywords],
    spotify_cache_limit_mb: cfg.spotify_cache_limit_mb,
    spotify_hardware_acceleration: cfg.spotify_hardware_acceleration,
    low_ram_launch_flags: cfg.low_ram_launch_flags,
    auto_trim_ram: cfg.auto_trim_ram,
  });
}

function errorMessage(err: unknown): string {
  if (err instanceof Error) return err.message;
  if (typeof err === "string") return err;
  return "Unexpected error";
}

export function App() {
  const [state, setState] = useState<SystemState | null>(null);
  const [profiles, setProfiles] = useState<SavedProfile[]>([]);
  const [activeTab, setActiveTab] = useState<StudioTab>("dashboard");
  const [updateStatus, setUpdateStatus] = useState<UpdateStatus>({
    kind: "idle",
  });
  const [busyAction, setBusyAction] = useState<BusyAction>("idle");
  const isBusy = busyAction !== "idle";
  const [appliedFingerprint, setAppliedFingerprint] = useState<string | null>(
    null,
  );
  const [toasts, setToasts] = useState<ToastItem[]>([]);
  const nextToastIdRef = useRef(1);
  const toastTimersRef = useRef<Map<number, number>>(new Map());
  const startupUpdateCheckedRef = useRef(false);
  const autoRepatchAttemptedRef = useRef(false);
  const latestConfigRef = useRef<PatcherConfig | null>(null);
  const saveSeqRef = useRef(0);

  const pushToast = useCallback(
    (level: ToastLevel, title: string, message: string) => {
      const id = nextToastIdRef.current++;
      setToasts((prev) => [...prev.slice(-3), { id, level, title, message }]);
      const timerId = window.setTimeout(() => {
        toastTimersRef.current.delete(id);
        setToasts((prev) => prev.filter((t) => t.id !== id));
      }, level === "error" || level === "warning" ? 6000 : 3800);
      toastTimersRef.current.set(id, timerId);
    },
    [],
  );

  const dismissToast = useCallback((id: number) => {
    const timerId = toastTimersRef.current.get(id);
    if (timerId !== undefined) {
      window.clearTimeout(timerId);
      toastTimersRef.current.delete(id);
    }
    setToasts((prev) => prev.filter((t) => t.id !== id));
  }, []);

  useEffect(() => {
    const timers = toastTimersRef.current;
    return () => {
      timers.forEach((timerId) => window.clearTimeout(timerId));
      timers.clear();
    };
  }, []);

  // Load initial system state from Tauri IPC (or browser preview fallback)
  useEffect(() => {
    let active = true;
    void getSystemState()
      .then((loaded) => {
        if (!active) return;
        latestConfigRef.current = loaded.config;
        setState(loaded);
        if (loaded.detection.patch_status === "Patched") {
          setAppliedFingerprint(
            patchFingerprint(loaded.config, loaded.user_extensions),
          );
        }
      })
      .catch((err) => {
        if (!active) return;
        pushToast("error", "Startup failed", errorMessage(err));
      });
    void listProfiles()
      .then((loaded) => {
        if (active) setProfiles(loaded);
      })
      .catch(() => {});
    return () => {
      active = false;
    };
  }, [pushToast]);

  // Listen to background tray auto-repatch events
  useEffect(() => {
    let cancelled = false;
    let unlisten: (() => void) | undefined;
    void listenAutoRepatched((payload) => {
      setState((prev) =>
        prev
          ? {
              ...prev,
              detection: payload.detection,
              backup: payload.backup_manifest,
            }
          : prev,
      );
      pushToast(
        "info",
        "Spotify re-patched automatically",
        payload.spotify_restarted
          ? "Background watcher restored your patch and restarted Spotify."
          : "Background watcher restored your patch after an update.",
      );
    }).then((fn) => {
      if (cancelled) fn();
      else unlisten = fn;
    });
    return () => {
      cancelled = true;
      unlisten?.();
    };
  }, [pushToast]);

  // Listen to streaming updater progress events
  useEffect(() => {
    let cancelled = false;
    let unlisten: (() => void) | undefined;
    void listenUpdateProgress((payload) => {
      setUpdateStatus((prev) => {
        if (prev.kind === "downloading") {
          return {
            kind: "downloading",
            data: {
              info: prev.data.info,
              progress_percent: payload.progress_percent,
            },
          };
        }
        return prev;
      });
    }).then((fn) => {
      if (cancelled) {
        fn();
      } else {
        unlisten = fn;
      }
    });
    return () => {
      cancelled = true;
      unlisten?.();
    };
  }, []);

  // Non-blocking startup update check when enabled
  useEffect(() => {
    if (!state || startupUpdateCheckedRef.current) return;
    startupUpdateCheckedRef.current = true;
    if (!state.config.auto_check_updates) return;

    void checkForUpdates()
      .then((status) => {
        setUpdateStatus(status);
        if (status.kind === "available") {
          pushToast(
            "info",
            `Update v${status.data.version} available`,
            "Open Updates & Settings to download and install.",
          );
        }
      })
      .catch(() => {
        // Silent on background startup check
      });
  }, [state, pushToast]);

  // Sync Studio theme & reduced-motion attributes on <html>
  useEffect(() => {
    if (!state) return;
    const root = document.documentElement;
    const studioTheme = state.config.sync_studio_theme
      ? state.config.theme_id
      : "noir-emerald";
    root.setAttribute("data-theme", studioTheme);
    root.setAttribute("data-reduced-motion", String(state.config.reduced_motion));

    const customVars = [
      "--canvas",
      "--panel",
      "--surface",
      "--raised",
      "--fg",
      "--muted",
      "--accent",
      "--accent-soft",
    ];
    if (studioTheme === "custom" && state.config.custom_theme) {
      const ct = state.config.custom_theme;
      root.style.setProperty("--canvas", ct.canvas);
      root.style.setProperty("--panel", ct.sidebar);
      root.style.setProperty("--surface", ct.surface);
      root.style.setProperty("--raised", ct.raised);
      root.style.setProperty("--fg", ct.text);
      root.style.setProperty("--muted", ct.subtext);
      root.style.setProperty("--accent", ct.accent);
      root.style.setProperty("--accent-soft", `${ct.accent}24`);
    } else {
      for (const prop of customVars) {
        root.style.removeProperty(prop);
      }
    }
  }, [
    state?.config.theme_id,
    state?.config.custom_theme,
    state?.config.sync_studio_theme,
    state?.config.reduced_motion,
  ]);

  // Automatic re-patch after Spotify updates when `auto_repatch` is enabled
  useEffect(() => {
    if (!state || autoRepatchAttemptedRef.current || isBusy) return;
    if (
      !state.config.auto_repatch ||
      state.detection.status !== "FoundOfficial" ||
      state.detection.patch_status !== "NeedsRepatch"
    ) {
      return;
    }
    autoRepatchAttemptedRef.current = true;
    const targetConfig = latestConfigRef.current ?? state.config;
    setBusyAction("patching");
    void applyPatch(targetConfig)
      .then((result) => {
        setState((prev) =>
          prev
            ? {
                ...prev,
                detection: result.detection,
                backup: result.backup_manifest,
              }
            : prev,
        );
        setAppliedFingerprint(
          patchFingerprint(targetConfig, state.user_extensions),
        );
        pushToast(
          "info",
          "Spotify auto-repatched",
          result.spotify_restarted
            ? "Detected a Spotify update, re-applied your theme, and restarted Spotify."
            : "Detected a Spotify update and re-applied your theme automatically.",
        );
        result.warnings?.forEach((w) =>
          pushToast("warning", "Patch warning", w),
        );
      })
      .catch((err) => {
        pushToast("error", "Auto-repatch failed", errorMessage(err));
      })
      .finally(() => {
        setBusyAction("idle");
      });
  }, [state, isBusy, pushToast]);

  const hasPendingChanges = useMemo(() => {
    if (!state) return false;
    if (state.detection.patch_status !== "Patched") {
      return false;
    }
    if (!appliedFingerprint) return false;
    return (
      patchFingerprint(state.config, state.user_extensions) !==
      appliedFingerprint
    );
  }, [state, appliedFingerprint]);

  const persistConfig = useCallback(
    async (updater: (prev: PatcherConfig) => PatcherConfig) => {
      const base = latestConfigRef.current;
      if (!base) return;
      const updated = updater(base);
      latestConfigRef.current = updated;
      setState((prev) => (prev ? { ...prev, config: updated } : prev));

      const seq = ++saveSeqRef.current;
      try {
        const saved = await saveConfig(updated);
        if (seq === saveSeqRef.current) {
          latestConfigRef.current = saved;
          setState((prev) => (prev ? { ...prev, config: saved } : prev));
        }
      } catch (err) {
        pushToast("error", "Failed to save settings", errorMessage(err));
      }
    },
    [pushToast],
  );

  const handleApplyPatch = useCallback(async () => {
    if (!state || isBusy) return;
    if (state.detection.status !== "FoundOfficial") {
      pushToast(
        "warning",
        "Spotify not ready",
        "Install official Spotify Desktop or configure a valid custom path first.",
      );
      return;
    }
    const targetConfig = latestConfigRef.current ?? state.config;
    setBusyAction("patching");
    try {
      const result = await applyPatch(targetConfig);
      setState((prev) =>
        prev
          ? {
              ...prev,
              detection: result.detection,
              backup: result.backup_manifest,
            }
          : prev,
      );
      setAppliedFingerprint(
        patchFingerprint(targetConfig, state.user_extensions),
      );
      pushToast(
        "success",
        result.spotify_restarted
          ? "Spotify patched & restarted"
          : "Spotify patched",
        result.spotify_restarted
          ? "Applied your theme & extensions and relaunched Spotify automatically."
          : result.developer_mode_enabled
            ? "Theme, Anti-Lag tweaks, and Developer Mode applied."
            : "Theme & 120Hz tweaks applied.",
      );
      result.warnings?.forEach((w) =>
        pushToast("warning", "Patch warning", w),
      );
    } catch (err) {
      pushToast("error", "Patch failed", errorMessage(err));
    } finally {
      setBusyAction("idle");
    }
  }, [state, isBusy, pushToast]);

  const handleRestoreStock = useCallback(async () => {
    if (isBusy) return;
    setBusyAction("restoring");
    try {
      const next = await restoreStock();
      latestConfigRef.current = next.config;
      setState(next);
      setAppliedFingerprint(null);
      pushToast(
        "info",
        "Stock Spotify restored",
        "Original xpui.spa and prefs restored. Spotify restarted if it was open.",
      );
    } catch (err) {
      pushToast("error", "Restore failed", errorMessage(err));
    } finally {
      setBusyAction("idle");
    }
  }, [isBusy, pushToast]);

  const handleRefreshDetection = useCallback(async () => {
    if (!state || isBusy) return;
    setBusyAction("detecting");
    try {
      const detection = await detectSpotify(state.config.custom_spotify_path);
      setState((prev) => (prev ? { ...prev, detection } : prev));
      pushToast(
        "info",
        "Scan complete",
        detection.version
          ? `Detected Spotify v${detection.version} (${detection.patch_status}).`
          : `Status: ${detection.status}`,
      );
    } catch (err) {
      pushToast("error", "Detection failed", errorMessage(err));
    } finally {
      setBusyAction("idle");
    }
  }, [state, isBusy, pushToast]);

  const handleSetCustomPath = useCallback(
    async (path: string | null) => {
      if (isBusy) return;
      setBusyAction("path");
      try {
        const next = await setCustomSpotifyPath(path);
        latestConfigRef.current = next.config;
        setState(next);
        pushToast(
          "info",
          "Spotify path updated",
          next.detection.install_dir ?? "Using automatic Spotify detection.",
        );
      } catch (err) {
        pushToast("error", "Invalid path", errorMessage(err));
      } finally {
        setBusyAction("idle");
      }
    },
    [isBusy, pushToast],
  );

  const handleLaunchSpotify = useCallback(async () => {
    try {
      await launchSpotify();
      pushToast("info", "Launching Spotify", "Opening Spotify Desktop client.");
    } catch (err) {
      pushToast("error", "Launch failed", errorMessage(err));
    }
  }, [pushToast]);

  const handleApplyAntiLagPreset = useCallback(async () => {
    if (!state || isBusy) return;
    if (state.detection.status !== "FoundOfficial") {
      pushToast(
        "warning",
        "Spotify not ready",
        "Install official Spotify Desktop or configure a valid custom path first.",
      );
      return;
    }
    const baseConfig = latestConfigRef.current ?? state.config;
    const nextConfig: PatcherConfig = {
      ...baseConfig,
      motion_profile: "snappy-120hz",
      enabled_extensions: Array.from(
        new Set([
          ...baseConfig.enabled_extensions,
          ...RECOMMENDED_ANTI_LAG_EXTENSIONS,
        ]),
      ),
    };
    latestConfigRef.current = nextConfig;
    setState((prev) => (prev ? { ...prev, config: nextConfig } : prev));
    setBusyAction("patching");
    try {
      await saveConfig(nextConfig);
      const result = await applyPatch(nextConfig);
      setState((prev) =>
        prev
          ? {
              ...prev,
              detection: result.detection,
              backup: result.backup_manifest,
            }
          : prev,
      );
      setAppliedFingerprint(
        patchFingerprint(nextConfig, state.user_extensions),
      );
      pushToast(
        "success",
        result.spotify_restarted
          ? "Anti-Lag 120Hz Preset applied & restarted"
          : "Anti-Lag 120Hz Preset applied",
        result.spotify_restarted
          ? "Disabled backdrop blurs, enabled 120Hz GPU motion, and restarted Spotify."
          : "Disabled Spotify backdrop blurs, enabled 120Hz GPU motion, and cleaned upsells.",
      );
      result.warnings?.forEach((w) =>
        pushToast("warning", "Patch warning", w),
      );
    } catch (err) {
      pushToast("error", "Preset apply failed", errorMessage(err));
    } finally {
      setBusyAction("idle");
    }
  }, [state, isBusy, pushToast]);

  const handleCheckUpdates = useCallback(async () => {
    setUpdateStatus({ kind: "checking" });
    try {
      const status = await checkForUpdates();
      setUpdateStatus(status);
      if (status.kind === "up_to_date") {
        pushToast(
          "success",
          "Up to date",
          `Sourcetify v${state?.app_version ?? "0.7.0"} is the latest release.`,
        );
      } else if (status.kind === "available") {
        pushToast(
          "info",
          `Update v${status.data.version} found`,
          status.data.title,
        );
      }
    } catch (err) {
      const msg = errorMessage(err);
      setUpdateStatus({ kind: "error", data: msg });
      pushToast("error", "Update check failed", msg);
    }
  }, [state?.app_version, pushToast]);

  const handleDownloadUpdate = useCallback(
    async (info: UpdateInfo) => {
      setUpdateStatus({
        kind: "downloading",
        data: { info, progress_percent: 0 },
      });
      try {
        const status = await downloadUpdate(info);
        setUpdateStatus(status);
        if (status.kind === "ready_to_install") {
          pushToast(
            "success",
            "Update downloaded",
            "Click Install & Restart to apply the update.",
          );
        }
      } catch (err) {
        const msg = errorMessage(err);
        setUpdateStatus({ kind: "error", data: msg });
        pushToast("error", "Download failed", msg);
      }
    },
    [pushToast],
  );

  const handleInstallUpdate = useCallback(
    async (installerPath: string) => {
      try {
        await installUpdate(installerPath);
      } catch (err) {
        pushToast("error", "Install failed", errorMessage(err));
      }
    },
    [pushToast],
  );

  const handleOpenUrl = useCallback(
    async (url: string) => {
      try {
        await openExternalUrl(url);
      } catch (err) {
        pushToast("error", "Failed to open URL", errorMessage(err));
      }
    },
    [pushToast],
  );

  const handleSaveUserExtension = useCallback(
    async (input: SaveUserExtensionInput) => {
      try {
        const next = await saveUserExtension(input);
        latestConfigRef.current = next.config;
        setState(next);
        pushToast(
          "success",
          "Community extension saved",
          `Saved "${input.name}" and enabled it for your next Apply Patch.`,
        );
      } catch (err) {
        pushToast("error", "Failed to save extension", errorMessage(err));
        throw err;
      }
    },
    [pushToast],
  );

  const handleImportUserExtension = useCallback(
    async (fileName: string, bytes: number[]) => {
      try {
        const next = await importUserExtension(fileName, bytes);
        latestConfigRef.current = next.config;
        setState(next);
        pushToast(
          "success",
          "Extension imported",
          `Imported "${fileName}" into Community Extensions and enabled it.`,
        );
      } catch (err) {
        pushToast("error", "Import failed", errorMessage(err));
      }
    },
    [pushToast],
  );

  const handleDeleteUserExtension = useCallback(
    async (id: string) => {
      try {
        const next = await deleteUserExtension(id);
        latestConfigRef.current = next.config;
        setState(next);
        pushToast(
          "info",
          "Extension removed",
          `Deleted "${id}" from your community plugins folder.`,
        );
      } catch (err) {
        pushToast("error", "Delete failed", errorMessage(err));
      }
    },
    [pushToast],
  );

  const handleOpenUserExtensionsFolder = useCallback(async () => {
    try {
      await openUserExtensionsFolder();
    } catch (err) {
      pushToast("error", "Could not open folder", errorMessage(err));
    }
  }, [pushToast]);

  const handleSaveProfile = useCallback(
    async (name: string) => {
      const cfg = latestConfigRef.current;
      if (!cfg) return;
      try {
        await saveProfile(name, cfg);
        const next = await listProfiles();
        setProfiles(next);
        pushToast("success", "Profile saved", `Saved "${name}".`);
      } catch (err) {
        pushToast("error", "Could not save profile", errorMessage(err));
      }
    },
    [pushToast],
  );

  const handleApplyProfile = useCallback(
    (profile: SavedProfile) => {
      void persistConfig(() => ({ ...profile.config }));
      pushToast("info", "Profile loaded", `Loaded "${profile.name}".`);
    },
    [persistConfig, pushToast],
  );

  const handleDeleteProfile = useCallback(
    async (id: string) => {
      try {
        await deleteProfile(id);
        const next = await listProfiles();
        setProfiles(next);
        pushToast("info", "Profile deleted", "Removed saved profile.");
      } catch (err) {
        pushToast("error", "Could not delete profile", errorMessage(err));
      }
    },
    [pushToast],
  );

  const handleExportConfig = useCallback(async () => {
    const cfg = latestConfigRef.current;
    if (!cfg) return;
    try {
      const json = await exportConfigJson(cfg);
      const blob = new Blob([json], { type: "application/json" });
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = "sourcetify-config.json";
      a.click();
      URL.revokeObjectURL(url);
      pushToast("success", "Config exported", "Downloaded sourcetify-config.json.");
    } catch (err) {
      pushToast("error", "Export failed", errorMessage(err));
    }
  }, [pushToast]);

  const handleImportConfig = useCallback(
    async (json: string) => {
      try {
        const imported = await importConfigJson(json);
        latestConfigRef.current = imported;
        setState((prev) => (prev ? { ...prev, config: imported } : prev));
        pushToast("success", "Config imported", "Applied imported JSON configuration.");
      } catch (err) {
        pushToast("error", "Import failed", errorMessage(err));
      }
    },
    [pushToast],
  );

  const reducedMotion = state?.config.reduced_motion ?? false;
  const canPatch = state?.detection.status === "FoundOfficial";

  const handleToggleExtensionPack = useCallback(
    (ids: readonly string[], enable: boolean) => {
      void persistConfig((cfg) => {
        const nextSet = new Set(cfg.enabled_extensions);
        for (const id of ids) {
          if (enable) {
            nextSet.add(id);
          } else {
            nextSet.delete(id);
          }
        }
        return {
          ...cfg,
          enabled_extensions: Array.from(nextSet),
        };
      });
    },
    [persistConfig],
  );

  return (
    <MotionConfig reducedMotion={reducedMotion ? "always" : "user"}>
      <div className="flex h-screen w-screen flex-col overflow-hidden bg-canvas text-fg">
        <Titlebar
          appVersion={state?.app_version ?? "0.7.0"}
          updateStatus={updateStatus}
          fpsHud={state?.config.fps_hud ?? false}
          onOpenUpdates={() => setActiveTab("settings")}
          onNavigateHome={() => setActiveTab("dashboard")}
        />

        <div className="flex min-h-0 flex-1 overflow-hidden">
          <Sidebar
            activeTab={activeTab}
            onSelectTab={setActiveTab}
            detection={state?.detection ?? null}
            updateStatus={updateStatus}
            reducedMotion={reducedMotion}
            hasPendingChanges={hasPendingChanges}
          />

          <main className="min-w-0 flex-1 overflow-y-auto bg-canvas p-6">
            {!state ? (
              <div className="flex h-full items-center justify-center">
                <div className="bento-card flex items-center gap-3 px-5 py-3 text-sm text-muted">
                  <span
                    className="h-2.5 w-2.5 animate-pulse rounded-full"
                    style={{ backgroundColor: "var(--accent)" }}
                  />
                  <span>Initializing Sourcetify Studio...</span>
                </div>
              </div>
            ) : (
              <AnimatePresence mode="wait">
                <motion.div
                  key={activeTab}
                  variants={PAGE_VARIANTS}
                  initial="initial"
                  animate="animate"
                  exit="exit"
                  transition={reducedMotion ? SPRING_INSTANT : undefined}
                  className="mx-auto w-full max-w-6xl"
                >
                  {activeTab === "dashboard" && (
                    <DashboardView
                      state={state}
                      isBusy={isBusy}
                      busyAction={busyAction}
                      hasPendingChanges={hasPendingChanges}
                      onApplyPatch={() => void handleApplyPatch()}
                      onRestoreStock={() => void handleRestoreStock()}
                      onRefreshDetection={() => void handleRefreshDetection()}
                      onLaunchSpotify={() => void handleLaunchSpotify()}
                      onSetCustomPath={(p) => void handleSetCustomPath(p)}
                      onApplyAntiLagPreset={() =>
                        void handleApplyAntiLagPreset()
                      }
                      onUpdateConfig={(patch) =>
                        void persistConfig((cfg) => ({ ...cfg, ...patch }))
                      }
                      onApplySafeMode={() => {
                        setBusyAction("patching");
                        void applyPatchSafeMode()
                          .then((res) => {
                            setState((prev) =>
                              prev
                                ? {
                                    ...prev,
                                    detection: res.detection,
                                    backup: res.backup_manifest,
                                  }
                                : prev,
                            );
                            pushToast(
                              "info",
                              "Safe Mode applied",
                              "Patched Spotify without community plugins.",
                            );
                          })
                          .catch((err) =>
                            pushToast("error", "Safe Mode failed", errorMessage(err)),
                          )
                          .finally(() => setBusyAction("idle"));
                      }}
                      onNotify={pushToast}
                      onOpenUrl={(url) => void handleOpenUrl(url)}
                      onNavigate={setActiveTab}
                    />
                  )}

                  {activeTab === "themes" && (
                    <ThemesView
                      selectedTheme={state.config.theme_id}
                      customTheme={state.config.custom_theme}
                      syncStudioTheme={state.config.sync_studio_theme}
                      customCss={state.config.custom_css}
                      enabledExtensions={state.config.enabled_extensions}
                      playerBarStyle={state.config.player_bar_style}
                      buttonStyle={state.config.button_style}
                      pfpFrameStyle={state.config.pfp_frame_style}
                      fontFamily={state.config.font_family}
                      tracklistDensity={state.config.tracklist_density}
                      reducedMotion={reducedMotion}
                      isPatching={isBusy}
                      canPatch={canPatch}
                      hasPendingChanges={hasPendingChanges}
                      onSelectTheme={(themeId: ThemeId | "custom") =>
                        void persistConfig((cfg) => ({
                          ...cfg,
                          theme_id: themeId,
                        }))
                      }
                      onUpdateCustomTheme={(custom_theme) =>
                        void persistConfig((cfg) => ({
                          ...cfg,
                          custom_theme,
                        }))
                      }
                      onExportConfig={() => void handleExportConfig()}
                      onImportConfig={(json) => void handleImportConfig(json)}
                      onToggleSyncStudioTheme={(enabled) =>
                        void persistConfig((cfg) => ({
                          ...cfg,
                          sync_studio_theme: enabled,
                        }))
                      }
                      onChangeCustomCss={(custom_css) =>
                        void persistConfig((cfg) => ({
                          ...cfg,
                          custom_css,
                        }))
                      }
                      onApplyPatch={() => void handleApplyPatch()}
                    />
                  )}

                  {activeTab === "customizer" && (
                    <CustomizerView
                      config={state.config}
                      catalog={state.catalog}
                      profiles={profiles}
                      isPatching={isBusy}
                      canPatch={canPatch}
                      hasPendingChanges={hasPendingChanges}
                      onUpdateConfig={(patch) =>
                        void persistConfig((cfg) => ({ ...cfg, ...patch }))
                      }
                      onSaveProfile={(name) => void handleSaveProfile(name)}
                      onApplyProfile={handleApplyProfile}
                      onDeleteProfile={(id) => void handleDeleteProfile(id)}
                      onApplyPatch={() => void handleApplyPatch()}
                    />
                  )}

                  {activeTab === "extensions" && (
                    <ExtensionsView
                      extensions={state.catalog.extensions}
                      enabledExtensions={state.config.enabled_extensions}
                      debloatCatalog={state.catalog.debloat_flags}
                      debloatFlags={state.config.debloat_flags}
                      autoSkipKeywords={state.config.auto_skip_keywords}
                      onToggleDebloatFlag={(flagId) =>
                        void persistConfig((cfg) => {
                          const exists = cfg.debloat_flags.includes(flagId);
                          return {
                            ...cfg,
                            debloat_flags: exists
                              ? cfg.debloat_flags.filter((x) => x !== flagId)
                              : [...cfg.debloat_flags, flagId],
                          };
                        })
                      }
                      onChangeAutoSkipKeywords={(auto_skip_keywords) =>
                        void persistConfig((cfg) => ({
                          ...cfg,
                          auto_skip_keywords,
                        }))
                      }
                      userExtensions={state.user_extensions}
                      enabledUserExtensions={
                        state.config.enabled_user_extensions
                      }
                      pluginDiagnostics={state.plugin_diagnostics}
                      reducedMotion={reducedMotion}
                      isPatching={isBusy}
                      canPatch={canPatch}
                      hasPendingChanges={hasPendingChanges}
                      onToggleExtension={(id) =>
                        void persistConfig((cfg) => {
                          const exists = cfg.enabled_extensions.includes(id);
                          return {
                            ...cfg,
                            enabled_extensions: exists
                              ? cfg.enabled_extensions.filter((x) => x !== id)
                              : [...cfg.enabled_extensions, id],
                          };
                        })
                      }
                      onToggleExtensionPack={handleToggleExtensionPack}
                      onToggleUserExtension={(id) =>
                        void persistConfig((cfg) => {
                          const exists =
                            cfg.enabled_user_extensions.includes(id);
                          return {
                            ...cfg,
                            enabled_user_extensions: exists
                              ? cfg.enabled_user_extensions.filter(
                                  (x) => x !== id,
                                )
                              : [...cfg.enabled_user_extensions, id],
                          };
                        })
                      }
                      onSaveUserExtension={handleSaveUserExtension}
                      onImportUserExtension={handleImportUserExtension}
                      onImportError={(msg) =>
                        pushToast("error", "Import failed", msg)
                      }
                      onDeleteUserExtension={handleDeleteUserExtension}
                      onOpenUserExtensionsFolder={() =>
                        void handleOpenUserExtensionsFolder()
                      }
                      onApplyPatch={() => void handleApplyPatch()}
                    />
                  )}

                  {activeTab === "motion" && (
                    <MotionLabView
                      motionProfile={state.config.motion_profile}
                      reducedMotion={state.config.reduced_motion}
                      fpsHud={state.config.fps_hud}
                      onChangeMotionProfile={(motion_profile) =>
                        void persistConfig((cfg) => ({
                          ...cfg,
                          motion_profile,
                        }))
                      }
                      onToggleReducedMotion={(reduced_motion) =>
                        void persistConfig((cfg) => ({
                          ...cfg,
                          reduced_motion,
                        }))
                      }
                      onToggleFpsHud={(fps_hud) =>
                        void persistConfig((cfg) => ({ ...cfg, fps_hud }))
                      }
                      onApplyPatch={() => void handleApplyPatch()}
                      isPatching={isBusy}
                      canPatch={canPatch}
                      hasPendingChanges={hasPendingChanges}
                    />
                  )}

                  {activeTab === "settings" && (
                    <SettingsUpdatesView
                      state={state}
                      updateStatus={updateStatus}
                      isPatching={isBusy}
                      onCheckUpdates={() => void handleCheckUpdates()}
                      onDownloadUpdate={(info) =>
                        void handleDownloadUpdate(info)
                      }
                      onInstallUpdate={(path) =>
                        void handleInstallUpdate(path)
                      }
                      onSetCustomPath={(p) => void handleSetCustomPath(p)}
                      onRestoreStock={() => void handleRestoreStock()}
                      onUpdateConfig={(patch) =>
                        void persistConfig((cfg) => ({ ...cfg, ...patch }))
                      }
                      onBundleImported={(next) => {
                        latestConfigRef.current = next.config;
                        setState(next);
                        void listProfiles().then(setProfiles).catch(() => {});
                        pushToast(
                          "success",
                          "Backup bundle restored",
                          "Config, profiles, and community plugins imported.",
                        );
                      }}
                      onOpenUrl={(url) => void handleOpenUrl(url)}
                    />
                  )}
                </motion.div>
              </AnimatePresence>
            )}
          </main>
        </div>

        <ToastStack
          toasts={toasts}
          reducedMotion={reducedMotion}
          onDismiss={dismissToast}
        />
      </div>
    </MotionConfig>
  );
}
