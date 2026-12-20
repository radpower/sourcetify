//! Tauri v2 application builder and command registration for **Sourcetify**.

pub mod commands;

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

    tauri::Builder::default()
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
        ])
        .run(tauri::generate_context!())
        .expect("error while running Sourcetify Tauri application");
}
