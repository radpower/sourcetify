//! Global Windows media hotkeys (`Ctrl+Alt+Right/Left/Space/M`) and Win32 `SendInput` media keys.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use tauri::AppHandle;

/// Virtual-key codes for Windows media controls.
pub const VK_MEDIA_NEXT_TRACK: u16 = 0xB0;
pub const VK_MEDIA_PREV_TRACK: u16 = 0xB1;
pub const VK_MEDIA_PLAY_PAUSE: u16 = 0xB3;

/// Simulates a Windows hardware media key press/release via `SendInput`.
#[cfg(windows)]
pub fn send_media_key(vk: u16) -> Result<(), String> {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput, VIRTUAL_KEY,
    };

    let make = |flags| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(vk),
                wScan: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };

    let inputs = [make(Default::default()), make(KEYEVENTF_KEYUP)];
    let sent = unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) };
    if sent == 0 {
        return Err("SendInput failed to emit media key".into());
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn send_media_key(_vk: u16) -> Result<(), String> {
    Ok(())
}

/// Manages a toggleable background thread listening for `Ctrl+Alt+Space/Left/Right/M`.
#[derive(Clone, Default)]
pub struct GlobalHotkeyManager {
    enabled: Arc<AtomicBool>,
    shutdown: Arc<AtomicBool>,
    started: Arc<AtomicBool>,
}

impl GlobalHotkeyManager {
    pub fn set_enabled(&self, enabled: bool) {
        self.enabled.store(enabled, Ordering::Relaxed);
    }

    pub fn stop(&self) {
        self.shutdown.store(true, Ordering::Relaxed);
        self.enabled.store(false, Ordering::Relaxed);
    }

    pub fn start(&self, app: AppHandle) {
        if self.started.swap(true, Ordering::Relaxed) {
            return;
        }
        #[cfg(windows)]
        {
            let enabled = Arc::clone(&self.enabled);
            let shutdown = Arc::clone(&self.shutdown);
            std::thread::Builder::new()
                .name("sourcetify-hotkeys".into())
                .spawn(move || run_hotkey_loop(app, enabled, shutdown))
                .ok();
        }
        #[cfg(not(windows))]
        {
            let _ = app;
        }
    }
}

#[cfg(windows)]
fn run_hotkey_loop(app: AppHandle, enabled: Arc<AtomicBool>, shutdown: Arc<AtomicBool>) {
    use std::time::Duration;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, RegisterHotKey, UnregisterHotKey,
    };
    use windows::Win32::UI::WindowsAndMessaging::{MSG, PM_REMOVE, PeekMessageW, WM_HOTKEY};

    const ID_PLAYPAUSE: i32 = 1;
    const ID_NEXT: i32 = 2;
    const ID_PREV: i32 = 3;
    const ID_MINI: i32 = 4;

    const VK_SPACE: u32 = 0x20;
    const VK_LEFT: u32 = 0x25;
    const VK_RIGHT: u32 = 0x27;
    const VK_M: u32 = 0x4D;

    let mods = MOD_CONTROL | MOD_ALT | MOD_NOREPEAT;
    let mut registered = false;

    let register_all = || unsafe {
        let _ = RegisterHotKey(None, ID_PLAYPAUSE, mods, VK_SPACE);
        let _ = RegisterHotKey(None, ID_NEXT, mods, VK_RIGHT);
        let _ = RegisterHotKey(None, ID_PREV, mods, VK_LEFT);
        let _ = RegisterHotKey(None, ID_MINI, mods, VK_M);
    };
    let unregister_all = || unsafe {
        let _ = UnregisterHotKey(None, ID_PLAYPAUSE);
        let _ = UnregisterHotKey(None, ID_NEXT);
        let _ = UnregisterHotKey(None, ID_PREV);
        let _ = UnregisterHotKey(None, ID_MINI);
    };

    while !shutdown.load(Ordering::Relaxed) {
        let want = enabled.load(Ordering::Relaxed);
        if want && !registered {
            register_all();
            registered = true;
        } else if !want && registered {
            unregister_all();
            registered = false;
        }

        if registered {
            unsafe {
                let mut msg = MSG::default();
                while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                    if msg.message == WM_HOTKEY {
                        match msg.wParam.0 as i32 {
                            ID_PLAYPAUSE => {
                                let _ = send_media_key(VK_MEDIA_PLAY_PAUSE);
                            }
                            ID_NEXT => {
                                let _ = send_media_key(VK_MEDIA_NEXT_TRACK);
                            }
                            ID_PREV => {
                                let _ = send_media_key(VK_MEDIA_PREV_TRACK);
                            }
                            ID_MINI => {
                                let _ = crate::mini_player::toggle_mini_player(&app);
                            }
                            _ => {}
                        }
                    }
                }
            }
            std::thread::sleep(Duration::from_millis(35));
        } else {
            std::thread::sleep(Duration::from_millis(200));
        }
    }

    if registered {
        unregister_all();
    }
}
