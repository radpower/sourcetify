import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { AnimatePresence, MotionConfig, motion } from "framer-motion";
import {
  applyPatch,
  checkForUpdates,
  deleteUserExtension,
  detectSpotify,
  downloadUpdate,
  getSystemState,
  importUserExtension,
  installUpdate,
  launchSpotify,
  listenUpdateProgress,
  openExternalUrl,
  openUserExtensionsFolder,
  restoreStock,
  saveConfig,
  saveUserExtension,
  setCustomSpotifyPath,
  type PatcherConfig,
  type SaveUserExtensionInput,
  type StudioTab,
  type SystemState,
  type ToastItem,
  type ToastLevel,
  type UpdateInfo,
  type UpdateStatus,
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
  "power-shortcuts",
] as const;

function patchFingerprint(cfg: PatcherConfig): string {
  return JSON.stringify({
    theme_id: cfg.theme_id,
    enabled_extensions: [...cfg.enabled_extensions].sort(),
    enabled_user_extensions: [...cfg.enabled_user_extensions].sort(),
    motion_profile: cfg.motion_profile,
    custom_css: cfg.custom_css,
    player_bar_style: cfg.player_bar_style,
    button_style: cfg.button_style,
    profile_banner_preset: cfg.profile_banner_preset,
    profile_banner_url: cfg.profile_banner_url,
    pfp_frame_style: cfg.pfp_frame_style,
  });
}

function errorMessage(err: unknown): string {
  if (err instanceof Error) return err.message;
  if (typeof err === "string") return err;
  return "Unexpected error";
}

export function App() {
  const [state, setState] = useState<SystemState | null>(null);
  const [activeTab, setActiveTab] = useState<StudioTab>("dashboard");
  const [updateStatus, setUpdateStatus] = useState<UpdateStatus>({
    kind: "idle",
  });
  const [isBusy, setIsBusy] = useState(false);
  const [appliedFingerprint, setAppliedFingerprint] = useState<string | null>(
    null,
  );
  const [toasts, setToasts] = useState<ToastItem[]>([]);
  const nextToastIdRef = useRef(1);
  const startupUpdateCheckedRef = useRef(false);
  const latestConfigRef = useRef<PatcherConfig | null>(null);
  const saveSeqRef = useRef(0);

  const pushToast = useCallback(
    (level: ToastLevel, title: string, message: string) => {
      const id = nextToastIdRef.current++;
      setToasts((prev) => [...prev.slice(-3), { id, level, title, message }]);
      window.setTimeout(() => {
        setToasts((prev) => prev.filter((t) => t.id !== id));
      }, level === "error" || level === "warning" ? 6000 : 3800);
    },
    [],
  );

  const dismissToast = useCallback((id: number) => {
    setToasts((prev) => prev.filter((t) => t.id !== id));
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
          setAppliedFingerprint(patchFingerprint(loaded.config));
        }
      })
      .catch((err) => {
        if (!active) return;
        pushToast("error", "Startup failed", errorMessage(err));
      });
    return () => {
      active = false;
    };
  }, [pushToast]);

  // Listen to streaming updater progress events
  useEffect(() => {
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
      unlisten = fn;
    });
    return () => {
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
    const studioTheme = state.config.sync_studio_theme
      ? state.config.theme_id
      : "noir-emerald";
    document.documentElement.setAttribute("data-theme", studioTheme);
    document.documentElement.setAttribute(
      "data-reduced-motion",
      String(state.config.reduced_motion),
    );
  }, [
    state?.config.theme_id,
    state?.config.sync_studio_theme,
    state?.config.reduced_motion,
  ]);

  const hasPendingChanges = useMemo(() => {
    if (!state) return false;
    if (state.detection.patch_status !== "Patched") {
      return false;
    }
    if (!appliedFingerprint) return false;
    return patchFingerprint(state.config) !== appliedFingerprint;
  }, [state, appliedFingerprint]);

  const persistConfig = useCallback(
    async (updater: (prev: PatcherConfig) => PatcherConfig) => {
      let nextConfig: PatcherConfig | null = latestConfigRef.current
        ? updater(latestConfigRef.current)
        : null;

      setState((prev) => {
        if (!prev) return prev;
        const updated = updater(prev.config);
        nextConfig = updated;
        latestConfigRef.current = updated;
        return { ...prev, config: updated };
      });

      if (!nextConfig) return;
      latestConfigRef.current = nextConfig;
      const seq = ++saveSeqRef.current;
      try {
        const saved = await saveConfig(nextConfig);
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
    setIsBusy(true);
    try {
      const result = await applyPatch(state.config);
      setState((prev) =>
        prev
          ? {
              ...prev,
              detection: result.detection,
              backup: result.backup_manifest,
            }
          : prev,
      );
      setAppliedFingerprint(patchFingerprint(state.config));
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
    } catch (err) {
      pushToast("error", "Patch failed", errorMessage(err));
    } finally {
      setIsBusy(false);
    }
  }, [state, isBusy, pushToast]);

  const handleRestoreStock = useCallback(async () => {
    if (isBusy) return;
    setIsBusy(true);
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
      setIsBusy(false);
    }
  }, [isBusy, pushToast]);

  const handleRefreshDetection = useCallback(async () => {
    if (!state || isBusy) return;
    setIsBusy(true);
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
      setIsBusy(false);
    }
  }, [state, isBusy, pushToast]);

  const handleSetCustomPath = useCallback(
    async (path: string | null) => {
      if (isBusy) return;
      setIsBusy(true);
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
        setIsBusy(false);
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
    const nextConfig: PatcherConfig = {
      ...state.config,
      motion_profile: "snappy-120hz",
      enabled_extensions: Array.from(
        new Set([
          ...state.config.enabled_extensions,
          ...RECOMMENDED_ANTI_LAG_EXTENSIONS,
        ]),
      ),
    };
    latestConfigRef.current = nextConfig;
    setState((prev) => (prev ? { ...prev, config: nextConfig } : prev));
    setIsBusy(true);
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
      setAppliedFingerprint(patchFingerprint(nextConfig));
      pushToast(
        "success",
        result.spotify_restarted
          ? "Anti-Lag 120Hz Preset applied & restarted"
          : "Anti-Lag 120Hz Preset applied",
        result.spotify_restarted
          ? "Disabled backdrop blurs, enabled 120Hz GPU motion, and restarted Spotify."
          : "Disabled Spotify backdrop blurs, enabled 120Hz GPU motion, and cleaned upsells.",
      );
    } catch (err) {
      pushToast("error", "Preset apply failed", errorMessage(err));
    } finally {
      setIsBusy(false);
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
          `Sourcetify v${state?.app_version ?? "0.5.3"} is the latest release.`,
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

  const reducedMotion = state?.config.reduced_motion ?? false;

  return (
    <MotionConfig reducedMotion={reducedMotion ? "always" : "user"}>
      <div className="flex h-screen w-screen flex-col overflow-hidden bg-canvas text-fg">
        <Titlebar
          appVersion={state?.app_version ?? "0.5.3"}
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
                      hasPendingChanges={hasPendingChanges}
                      onApplyPatch={() => void handleApplyPatch()}
                      onRestoreStock={() => void handleRestoreStock()}
                      onRefreshDetection={() => void handleRefreshDetection()}
                      onLaunchSpotify={() => void handleLaunchSpotify()}
                      onSetCustomPath={(p) => void handleSetCustomPath(p)}
                      onApplyAntiLagPreset={() =>
                        void handleApplyAntiLagPreset()
                      }
                      onOpenUrl={(url) => void handleOpenUrl(url)}
                      onNavigate={setActiveTab}
                    />
                  )}

                  {activeTab === "themes" && (
                    <ThemesView
                      selectedTheme={state.config.theme_id}
                      syncStudioTheme={state.config.sync_studio_theme}
                      customCss={state.config.custom_css}
                      enabledExtensions={state.config.enabled_extensions}
                      playerBarStyle={state.config.player_bar_style}
                      buttonStyle={state.config.button_style}
                      profileBannerPreset={state.config.profile_banner_preset}
                      profileBannerUrl={state.config.profile_banner_url}
                      pfpFrameStyle={state.config.pfp_frame_style}
                      reducedMotion={reducedMotion}
                      isPatching={isBusy}
                      hasPendingChanges={hasPendingChanges}
                      onSelectTheme={(themeId: ThemeId) =>
                        void persistConfig((cfg) => ({
                          ...cfg,
                          theme_id: themeId,
                        }))
                      }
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
                      isPatching={isBusy}
                      hasPendingChanges={hasPendingChanges}
                      onUpdateConfig={(patch) =>
                        void persistConfig((cfg) => ({ ...cfg, ...patch }))
                      }
                      onApplyPatch={() => void handleApplyPatch()}
                    />
                  )}

                  {activeTab === "extensions" && (
                    <ExtensionsView
                      extensions={state.catalog.extensions}
                      enabledExtensions={state.config.enabled_extensions}
                      userExtensions={state.user_extensions}
                      enabledUserExtensions={
                        state.config.enabled_user_extensions
                      }
                      reducedMotion={reducedMotion}
                      isPatching={isBusy}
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
