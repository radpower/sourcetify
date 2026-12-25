//! Native Windows System Tray icon, close-to-tray behavior, and background
//! Spotify auto-repatch watcher (`xpui.spa` update detection every 60 seconds).

use std::path::Path;
use std::sync::atomic::Ordering;
use std::time::Duration;

use sourcetify_patcher::{
    PatchStatus, SpotifyInstallStatus, apply_patch_to_detection, default_backup_dir,
    detect_spotify, load_default_config,
};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager};
use tracing::{info, warn};

use crate::commands::{AppRuntimeState, launch_spotify_detached_public, repatch_blocking};

/// Event emitted when the background watcher automatically re-patches Spotify after an update.
pub const AUTO_REPATCHED_EVENT: &str = "auto-repatched";

fn restore_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

/// Installs the native system tray icon and menu for Sourcetify.
pub fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let open_item = MenuItem::with_id(app, "open", "Open Sourcetify", true, None::<&str>)?;
    let mini_item = MenuItem::with_id(app, "mini", "Toggle Mini-Player", true, None::<&str>)?;
    let trim_item = MenuItem::with_id(app, "trim", "Trim Spotify RAM", true, None::<&str>)?;
    let repatch_item =
        MenuItem::with_id(app, "repatch", "Repatch Spotify Now", true, None::<&str>)?;
    let launch_item = MenuItem::with_id(app, "launch", "Launch Spotify", true, None::<&str>)?;
    let sep = PredefinedMenuItem::separator(app)?;
    let quit_item = MenuItem::with_id(app, "quit", "Quit Sourcetify", true, None::<&str>)?;

    let menu = Menu::with_items(
        app,
        &[
            &open_item,
            &mini_item,
            &trim_item,
            &repatch_item,
            &launch_item,
            &sep,
            &quit_item,
        ],
    )?;

    let mut builder = TrayIconBuilder::new()
        .menu(&menu)
        .tooltip("Sourcetify Studio")
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                restore_main_window(tray.app_handle());
            }
        })
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => restore_main_window(app),
            "mini" => {
                let _ = crate::mini_player::toggle_mini_player(app);
            }
            "trim" => {
                std::thread::spawn(|| {
                    let report = crate::ram_trim::trim_spotify_working_set();
                    info!(
                        trimmed = report.trimmed_processes,
                        before_mb = report.ram_before_mb,
                        after_mb = report.ram_after_mb,
                        freed_mb = report.freed_mb,
                        "Trimmed Spotify RAM from tray"
                    );
                });
            }
            "repatch" => {
                let handle = app.clone();
                let runtime = app.state::<AppRuntimeState>().inner().clone();
                std::thread::spawn(move || match repatch_blocking(&runtime) {
                    Ok(res) => {
                        let _ = handle.emit(AUTO_REPATCHED_EVENT, res);
                    }
                    Err(err) => warn!(error = %err, "Tray repatch failed"),
                });
            }
            "launch" => {
                let _ = launch_spotify_detached_public();
            }
            "quit" => {
                let runtime = app.state::<AppRuntimeState>();
                runtime.quitting.store(true, Ordering::Relaxed);
                runtime.audio_bridge.stop();
                runtime.hotkeys.stop();
                app.exit(0);
            }
            _ => {}
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }

    let _tray = builder.build(app)?;
    Ok(())
}

/// Starts a lightweight background loop checking every 60s whether Spotify updated `xpui.spa`.
pub fn start_auto_repatch_watcher(app: AppHandle) {
    let runtime = app.state::<AppRuntimeState>().inner().clone();
    tauri::async_runtime::spawn(async move {
        let mut ticker = tokio::time::interval(Duration::from_secs(60));
        let mut tick_count: u32 = 0;
        // Skip immediate tick so boot stays instant; UI handles initial load.
        ticker.tick().await;
        loop {
            ticker.tick().await;
            tick_count = tick_count.wrapping_add(1);
            if runtime.quitting.load(Ordering::Relaxed) {
                break;
            }
            let rt_clone = runtime.clone();
            let app_clone = app.clone();
            let should_trim_tick = tick_count % 5 == 0;
            let _ = tokio::task::spawn_blocking(move || {
                let Ok(cfg) = load_default_config() else {
                    return;
                };
                if should_trim_tick && cfg.auto_trim_ram {
                    let report = crate::ram_trim::trim_spotify_working_set();
                    if report.freed_mb > 0 {
                        info!(
                            trimmed = report.trimmed_processes,
                            freed_mb = report.freed_mb,
                            "Auto-trimmed Spotify RAM"
                        );
                    }
                }
                if !cfg.auto_repatch {
                    return;
                }
                let custom = cfg
                    .custom_spotify_path
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(Path::new);
                let det = detect_spotify(custom);
                if det.status != SpotifyInstallStatus::FoundOfficial
                    || det.patch_status != PatchStatus::NeedsRepatch
                {
                    return;
                }
                let Ok(backup_dir) = default_backup_dir() else {
                    return;
                };
                info!("Background watcher detected Spotify update; re-patching");
                let _guard = rt_clone.lock_io();
                let was_running = crate::commands::stop_spotify_if_running_public();
                let res = apply_patch_to_detection(&cfg, &det, &backup_dir);
                match res {
                    Ok(applied) => {
                        let restarted = if was_running {
                            crate::commands::spawn_spotify_public(&applied.detection).is_ok()
                        } else {
                            false
                        };
                        let mut payload: crate::commands::PatchResult = applied.into();
                        payload.spotify_restarted = restarted;
                        let _ = app_clone.emit(AUTO_REPATCHED_EVENT, payload);
                    }
                    Err(err) => {
                        warn!(error = %err, "Background auto-repatch failed");
                        if was_running {
                            let _ = crate::commands::spawn_spotify_public(&det);
                        }
                    }
                }
            })
            .await;
        }
    });
}
