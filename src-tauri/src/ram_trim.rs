//! Native Win32 working-set trimmer for reclaiming idle Chromium/CEF RAM from Spotify.

use serde::{Deserialize, Serialize};

/// Result returned after trimming Spotify Desktop process working sets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RamTrimReport {
    pub trimmed_processes: u32,
    pub ram_before_mb: u64,
    pub ram_after_mb: u64,
    pub freed_mb: u64,
}

#[cfg(windows)]
fn utf16_cstr_eq_ascii_ignore_case(buf: &[u16], target: &str) -> bool {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    let name = String::from_utf16_lossy(&buf[..end]);
    name.eq_ignore_ascii_case(target)
}

#[cfg(windows)]
pub fn trim_spotify_working_set() -> RamTrimReport {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
        TH32CS_SNAPPROCESS,
    };
    use windows::Win32::System::ProcessStatus::K32EmptyWorkingSet;
    use windows::Win32::System::Threading::{
        OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_QUOTA,
    };

    let before = sourcetify_patcher::get_spotify_health(None).ram_mb;
    let mut trimmed = 0u32;

    unsafe {
        if let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) {
            let mut entry = PROCESSENTRY32W {
                dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
                ..Default::default()
            };

            if Process32FirstW(snapshot, &mut entry).is_ok() {
                loop {
                    if utf16_cstr_eq_ascii_ignore_case(&entry.szExeFile, "Spotify.exe")
                        && let Ok(proc_handle) = OpenProcess(
                            PROCESS_SET_QUOTA | PROCESS_QUERY_LIMITED_INFORMATION,
                            false,
                            entry.th32ProcessID,
                        )
                    {
                        if K32EmptyWorkingSet(proc_handle).as_bool() {
                            trimmed = trimmed.saturating_add(1);
                        }
                        let _ = CloseHandle(proc_handle);
                    }
                    if Process32NextW(snapshot, &mut entry).is_err() {
                        break;
                    }
                }
            }
            let _ = CloseHandle(snapshot);
        }
    }

    let after = if trimmed > 0 {
        std::thread::sleep(std::time::Duration::from_millis(120));
        sourcetify_patcher::get_spotify_health(None).ram_mb
    } else {
        before
    };

    RamTrimReport {
        trimmed_processes: trimmed,
        ram_before_mb: before,
        ram_after_mb: after,
        freed_mb: before.saturating_sub(after),
    }
}

#[cfg(not(windows))]
pub fn trim_spotify_working_set() -> RamTrimReport {
    RamTrimReport {
        trimmed_processes: 0,
        ram_before_mb: 0,
        ram_after_mb: 0,
        freed_mb: 0,
    }
}
