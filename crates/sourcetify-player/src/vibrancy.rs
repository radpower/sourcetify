//! Native Windows 11 DWM translucent backdrop (Acrylic / Mica / Solid) + rounded corners.

/// Applies native Windows 11 DWM backdrop translucency, dark mode chrome, and rounded corners.
pub fn apply_window_backdrop(window: &tauri::WebviewWindow, mode: &str) {
    #[cfg(windows)]
    {
        use std::ffi::c_void;
        use windows::Win32::Foundation::HWND;
        use windows::Win32::Graphics::Dwm::{
            DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE,
            DWMWA_WINDOW_CORNER_PREFERENCE, DwmSetWindowAttribute,
        };

        let Ok(raw_hwnd) = window.hwnd() else {
            return;
        };
        let hwnd = HWND(raw_hwnd.0);

        let dark_mode: i32 = 1;
        let round_corners: i32 = 2; // DWMWCP_ROUND
        let backdrop_type: i32 = match mode {
            "mica" => 2,  // DWMSBT_MAINWINDOW
            "solid" => 1, // DWMSBT_NONE
            _ => 3,       // DWMSBT_TRANSIENTWINDOW (Acrylic)
        };

        unsafe {
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE,
                (&dark_mode as *const i32).cast::<c_void>(),
                std::mem::size_of::<i32>() as u32,
            );
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                (&round_corners as *const i32).cast::<c_void>(),
                std::mem::size_of::<i32>() as u32,
            );
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_SYSTEMBACKDROP_TYPE,
                (&backdrop_type as *const i32).cast::<c_void>(),
                std::mem::size_of::<i32>() as u32,
            );
        }
    }

    #[cfg(not(windows))]
    {
        let _ = (window, mode);
    }
}
