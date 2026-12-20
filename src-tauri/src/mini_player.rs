//! Compact always-on-top OLED floating Mini-Player window.

use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

/// Window label for the floating mini-player.
pub const MINI_PLAYER_LABEL: &str = "mini-player";

/// Creates or toggles visibility of the floating always-on-top Mini-Player.
/// Returns `true` when visible after toggling.
pub fn toggle_mini_player(app: &AppHandle) -> Result<bool, String> {
    if let Some(win) = app.get_webview_window(MINI_PLAYER_LABEL) {
        let visible = win.is_visible().unwrap_or(false);
        if visible {
            let _ = win.hide();
            return Ok(false);
        }
        let _ = win.show();
        let _ = win.set_focus();
        return Ok(true);
    }

    let win =
        WebviewWindowBuilder::new(app, MINI_PLAYER_LABEL, WebviewUrl::App("index.html".into()))
            .title("Sourcetify Mini-Player")
            .initialization_script("window.__SOURCETIFY_MINI_PLAYER__ = true;")
            .background_color(tauri::window::Color(6, 6, 9, 255))
            .inner_size(340.0, 118.0)
            .min_inner_size(280.0, 102.0)
            .resizable(false)
            .decorations(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .shadow(true)
            .build()
            .map_err(|e| format!("failed to create mini-player window: {e}"))?;

    if let Ok(Some(monitor)) = win.primary_monitor() {
        let size = monitor.size();
        let scale = monitor.scale_factor();
        let w = (340.0 * scale) as i32;
        let h = (118.0 * scale) as i32;
        let margin = (24.0 * scale) as i32;
        let x = (size.width as i32 - w - margin).max(0);
        let y = (size.height as i32 - h - margin * 3).max(0);
        let _ = win.set_position(tauri::Position::Physical(tauri::PhysicalPosition { x, y }));
    }

    Ok(true)
}
