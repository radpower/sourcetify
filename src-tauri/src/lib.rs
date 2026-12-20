//! Tauri v2 application builder and command registration for **Sourcetify**.

pub mod audio_eq;
pub mod commands;
pub mod tray;

use std::sync::atomic::Ordering;

use sourcetify_patcher::load_default_config;
use tauri::{Manager, WindowEvent};
use tracing_subscriber::EnvFilter;

/// Initializes tracing and launches the Tauri v2 Sourcetify Studio window.
pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        "Starting Sourcetify Studio (Tauri v2)"
    );

    let initial_cfg = load_default_config().unwrap_or_default();
    let runtime = commands::AppRuntimeState::default();
    runtime
        .audio_bridge
        .set_enabled(initial_cfg.audio_eq_bridge);

    tauri::Builder::default()
        .manage(runtime)
        .setup(|app| {
            let state = app.state::<commands::AppRuntimeState>();
            state.audio_bridge.start();
            if let Err(err) = tray::setup_tray(app.handle()) {
                tracing::warn!(error = %err, "Failed to initialize system tray icon");
            }
            tray::start_auto_repatch_watcher(app.handle().clone());
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let runtime = window.app_handle().state::<commands::AppRuntimeState>();
                if runtime.quitting.load(Ordering::Relaxed) {
                    return;
                }
                let minimize_to_tray = load_default_config()
                    .map(|c| c.minimize_to_tray)
                    .unwrap_or(true);
                if minimize_to_tray {
                    api.prevent_close();
                    let _ = window.hide();
                } else {
                    runtime.quitting.store(true, Ordering::Relaxed);
                    runtime.audio_bridge.stop();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_system_state,
            commands::detect_spotify,
            commands::set_custom_spotify_path,
            commands::save_config,
            commands::apply_patch,
            commands::restore_stock,
            commands::launch_spotify,
            commands::open_external_url,
            commands::check_for_updates,
            commands::download_update,
            commands::install_update,
            commands::get_app_version,
            commands::list_user_extensions,
            commands::save_user_extension,
            commands::import_user_extension,
            commands::delete_user_extension,
            commands::open_user_extensions_folder,
            commands::list_profiles,
            commands::save_profile,
            commands::delete_profile,
            commands::export_config_json,
            commands::import_config_json,
            commands::get_audio_bridge_status,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Sourcetify Tauri application");
}
