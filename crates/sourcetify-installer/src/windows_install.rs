use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant};

/// Application display name used in shortcuts and Windows Add/Remove Programs.
pub const APP_NAME: &str = "Sourcetify";

/// Product tagline shown in installer banner and shortcut descriptions.
pub const APP_TAGLINE: &str = "Sourcetify — Spotify Theme, Extension & 120Hz Performance Studio";

/// Publisher metadata written to the Windows Uninstall registry key.
pub const APP_PUBLISHER: &str = "radpower";

/// Project homepage written to the Windows Uninstall registry key.
pub const APP_URL: &str = "https://github.com/radpower/sourcetify";

/// Installed main application executable filename.
pub const APP_EXE_NAME: &str = "sourcetify-app.exe";

/// Installed multi-resolution Windows icon filename.
pub const ICON_FILE_NAME: &str = "sourcetify.ico";

/// Installed self-uninstaller executable filename.
pub const UNINSTALLER_EXE_NAME: &str = "Sourcetify-Uninstaller.exe";

/// Per-user Windows Add/Remove Programs registry key (no UAC elevation required).
pub const UNINSTALL_REG_KEY: &str =
    r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Sourcetify";

/// Legacy Inno Setup per-user Uninstall registry key (cleaned up on update to avoid duplicates).
#[cfg(windows)]
const INNO_UNINSTALL_REG_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\{8F5E3B9A-4D2C-4E91-9A7B-3C1E2D4F6A08}_is1";

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Maximum time `--update` waits for a running `sourcetify-app.exe` process to exit.
const PROCESS_EXIT_WAIT_TIMEOUT: Duration = Duration::from_secs(15);

/// Poll interval while waiting for `sourcetify-app.exe` to exit.
const PROCESS_EXIT_POLL_INTERVAL: Duration = Duration::from_millis(250);

/// Retries for transient Windows AV/process teardown file locks on executable replacement.
const FILE_REPLACE_RETRIES: usize = 20;

static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

#[cfg(feature = "embed-app")]
const EMBEDDED_APP_EXE: &[u8] = include_bytes!(env!("SOURCETIFY_APP_EXE_PATH"));

#[cfg(feature = "embed-app")]
const EMBEDDED_ICON_ICO: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/logo/sourcetify.ico"
));

/// Resolved installation filesystem and shortcut paths for the current Windows user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallPaths {
    pub install_dir: PathBuf,
    pub app_exe: PathBuf,
    pub icon_file: PathBuf,
    pub uninstaller_exe: PathBuf,
    pub start_menu_dir: PathBuf,
    pub start_menu_shortcut: PathBuf,
    pub start_menu_uninstall_shortcut: PathBuf,
    pub desktop_shortcut: PathBuf,
}

impl InstallPaths {
    /// Constructs [`InstallPaths`] from explicit base directories (useful for unit tests).
    #[must_use]
    pub fn from_dirs(
        install_dir: PathBuf,
        start_menu_programs: PathBuf,
        desktop_dir: PathBuf,
    ) -> Self {
        let app_exe = install_dir.join(APP_EXE_NAME);
        let icon_file = install_dir.join(ICON_FILE_NAME);
        let uninstaller_exe = install_dir.join(UNINSTALLER_EXE_NAME);
        let start_menu_dir = start_menu_programs.join(APP_NAME);
        let start_menu_shortcut = start_menu_dir.join(format!("{APP_NAME}.lnk"));
        let start_menu_uninstall_shortcut =
            start_menu_dir.join(format!("Uninstall {APP_NAME}.lnk"));
        let desktop_shortcut = desktop_dir.join(format!("{APP_NAME}.lnk"));

        Self {
            install_dir,
            app_exe,
            icon_file,
            uninstaller_exe,
            start_menu_dir,
            start_menu_shortcut,
            start_menu_uninstall_shortcut,
            desktop_shortcut,
        }
    }

    /// Resolves standard per-user Windows install, Start Menu, and Desktop paths.
    pub fn resolve(custom_install_dir: Option<&Path>) -> io::Result<Self> {
        let install_dir = match custom_install_dir {
            Some(dir) => dir.to_path_buf(),
            None => default_install_dir()?,
        };
        let start_menu_programs = resolve_start_menu_programs_dir()?;
        let desktop_dir = resolve_desktop_dir()?;
        Ok(Self::from_dirs(
            install_dir,
            start_menu_programs,
            desktop_dir,
        ))
    }
}

/// Source of the application binary and icon payload to install.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PayloadSource {
    #[cfg_attr(not(feature = "embed-app"), allow(dead_code))]
    Embedded {
        app_exe: &'static [u8],
        icon_ico: &'static [u8],
    },
    #[cfg_attr(feature = "embed-app", allow(dead_code))]
    Disk {
        app_exe: PathBuf,
        icon_ico: Option<PathBuf>,
    },
}

impl PayloadSource {
    /// Resolves the payload either from `embed-app` bytes or from sibling files on disk.
    pub fn resolve() -> io::Result<Self> {
        #[cfg(feature = "embed-app")]
        {
            Ok(Self::Embedded {
                app_exe: EMBEDDED_APP_EXE,
                icon_ico: EMBEDDED_ICON_ICO,
            })
        }

        #[cfg(not(feature = "embed-app"))]
        {
            let exe_dir = std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(Path::to_path_buf))
                .unwrap_or_else(|| PathBuf::from("."));

            let candidates = [
                exe_dir.join(APP_EXE_NAME),
                PathBuf::from("target").join("release").join(APP_EXE_NAME),
                PathBuf::from("target").join("debug").join(APP_EXE_NAME),
            ];
            let app_exe = candidates
                .into_iter()
                .find(|p| p.is_file())
                .ok_or_else(|| {
                    io::Error::new(
                        io::ErrorKind::NotFound,
                        format!(
                            "Could not locate '{APP_EXE_NAME}' next to installer or in target/release. Build with `--features embed-app` or place '{APP_EXE_NAME}' beside Sourcetify-Setup.exe."
                        ),
                    )
                })?;

            let icon_candidates = [
                exe_dir.join(ICON_FILE_NAME),
                PathBuf::from("assets").join("logo").join(ICON_FILE_NAME),
            ];
            let icon_ico = icon_candidates.into_iter().find(|p| p.is_file());

            Ok(Self::Disk { app_exe, icon_ico })
        }
    }
}

/// Resolves `%LOCALAPPDATA%\Programs\Sourcetify`.
pub fn default_install_dir() -> io::Result<PathBuf> {
    let local_app_data = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "LOCALAPPDATA environment variable is not set",
            )
        })?;
    Ok(local_app_data.join("Programs").join(APP_NAME))
}

fn resolve_start_menu_programs_dir() -> io::Result<PathBuf> {
    let app_data = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "APPDATA environment variable is not set",
            )
        })?;
    Ok(app_data
        .join("Microsoft")
        .join("Windows")
        .join("Start Menu")
        .join("Programs"))
}

fn resolve_desktop_dir() -> io::Result<PathBuf> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        if let Ok(output) = Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                "[Environment]::GetFolderPath('Desktop')",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            && output.status.success()
        {
            let resolved = String::from_utf8_lossy(&output.stdout).trim().to_owned();
            if !resolved.is_empty() {
                return Ok(PathBuf::from(resolved));
            }
        }
    }

    let profile = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "USERPROFILE environment variable is not set",
            )
        })?;
    Ok(profile.join("Desktop"))
}

/// Installs the application binary and icon payload into `paths.install_dir`, returning the exe size in bytes.
pub fn install_payload_files(paths: &InstallPaths, payload: &PayloadSource) -> io::Result<u64> {
    fs::create_dir_all(&paths.install_dir)?;

    match payload {
        PayloadSource::Embedded { app_exe, icon_ico } => {
            write_atomic_with_retry(&paths.app_exe, app_exe)?;
            write_atomic_with_retry(&paths.icon_file, icon_ico)?;
            Ok(app_exe.len() as u64)
        }
        PayloadSource::Disk { app_exe, icon_ico } => {
            copy_atomic_with_retry(app_exe, &paths.app_exe)?;
            if let Some(ico) = icon_ico
                && ico.is_file()
            {
                copy_atomic_with_retry(ico, &paths.icon_file)?;
            }
            Ok(fs::metadata(&paths.app_exe).map(|m| m.len()).unwrap_or(0))
        }
    }
}

/// Performs a full per-user Windows installation or in-place update.
pub fn install(
    paths: &InstallPaths,
    payload: &PayloadSource,
    wait_for_running_app: bool,
    relaunch_after: bool,
) -> io::Result<()> {
    if wait_for_running_app {
        wait_for_process_exit(APP_EXE_NAME, PROCESS_EXIT_WAIT_TIMEOUT);
    }

    let exe_size_bytes = install_payload_files(paths, payload)?;

    if let Ok(current_exe) = std::env::current_exe()
        && !paths_equal(&current_exe, &paths.uninstaller_exe)
    {
        copy_atomic_with_retry(&current_exe, &paths.uninstaller_exe)?;
    }

    let icon_target = if paths.icon_file.is_file() {
        &paths.icon_file
    } else {
        &paths.app_exe
    };

    create_shortcuts(paths, icon_target)?;

    let estimated_kb = u32::try_from((exe_size_bytes / 1024).max(1)).unwrap_or(u32::MAX);
    register_uninstall_entry(paths, env!("CARGO_PKG_VERSION"), estimated_kb)?;
    cleanup_legacy_inno_setup(paths);

    if relaunch_after {
        launch_detached(&paths.app_exe)?;
    }

    Ok(())
}

/// Removes installed Sourcetify binaries, shortcuts, and Windows Add/Remove Programs entry.
pub fn uninstall(paths: &InstallPaths) -> io::Result<()> {
    wait_for_process_exit(APP_EXE_NAME, Duration::from_secs(5));

    remove_file_if_exists(&paths.desktop_shortcut)?;
    remove_file_if_exists(&paths.start_menu_shortcut)?;
    remove_file_if_exists(&paths.start_menu_uninstall_shortcut)?;
    if paths.start_menu_dir.is_dir() {
        let _ = fs::remove_dir(&paths.start_menu_dir);
    }

    unregister_uninstall_entry()?;

    remove_file_if_exists(&paths.app_exe)?;
    remove_file_if_exists(&paths.icon_file)?;

    let running_self = std::env::current_exe()
        .ok()
        .is_some_and(|exe| paths_equal(&exe, &paths.uninstaller_exe));

    if running_self {
        schedule_self_cleanup(&paths.uninstaller_exe, &paths.install_dir);
    } else {
        remove_file_if_exists(&paths.uninstaller_exe)?;
        if paths.install_dir.is_dir() {
            let _ = fs::remove_dir(&paths.install_dir);
        }
    }

    Ok(())
}

/// Atomically writes `bytes` to `dest` via a sibling temporary file and rename.
pub fn write_atomic_bytes(dest: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = dest.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }

    let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp_name = format!(
        ".{}.tmp.{}.{}",
        dest.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("payload"),
        std::process::id(),
        seq
    );
    let tmp_path = dest.with_file_name(tmp_name);

    let res = (|| -> io::Result<()> {
        fs::write(&tmp_path, bytes)?;
        fs::rename(&tmp_path, dest)?;
        Ok(())
    })();

    if res.is_err() {
        let _ = fs::remove_file(&tmp_path);
    }
    res
}

/// Atomically copies `src` to `dest` via a sibling temporary file and rename.
pub fn copy_atomic_file(src: &Path, dest: &Path) -> io::Result<()> {
    if paths_equal(src, dest) {
        return Ok(());
    }
    if let Some(parent) = dest.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }

    let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp_name = format!(
        ".{}.tmp.{}.{}",
        dest.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("payload"),
        std::process::id(),
        seq
    );
    let tmp_path = dest.with_file_name(tmp_name);

    let res = (|| -> io::Result<()> {
        fs::copy(src, &tmp_path)?;
        fs::rename(&tmp_path, dest)?;
        Ok(())
    })();

    if res.is_err() {
        let _ = fs::remove_file(&tmp_path);
    }
    res
}

fn write_atomic_with_retry(dest: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut last_err = None;
    for _ in 0..FILE_REPLACE_RETRIES {
        match write_atomic_bytes(dest, bytes) {
            Ok(()) => return Ok(()),
            Err(err) => {
                last_err = Some(err);
                thread::sleep(PROCESS_EXIT_POLL_INTERVAL);
            }
        }
    }
    Err(last_err.unwrap_or_else(|| io::Error::other("Failed writing file")))
}

fn copy_atomic_with_retry(src: &Path, dest: &Path) -> io::Result<()> {
    let mut last_err = None;
    for _ in 0..FILE_REPLACE_RETRIES {
        match copy_atomic_file(src, dest) {
            Ok(()) => return Ok(()),
            Err(err) => {
                last_err = Some(err);
                thread::sleep(PROCESS_EXIT_POLL_INTERVAL);
            }
        }
    }
    Err(last_err.unwrap_or_else(|| io::Error::other("Failed copying file")))
}

fn remove_file_if_exists(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(err),
    }
}

fn paths_equal(a: &Path, b: &Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(ca), Ok(cb)) => ca == cb,
        _ => a == b,
    }
}

/// Builds a PowerShell `WScript.Shell` snippet that creates a Windows `.lnk` shortcut.
#[must_use]
pub fn build_shortcut_ps_script(
    shortcut_path: &Path,
    target_path: &Path,
    args: &str,
    icon_path: &Path,
    working_dir: &Path,
    description: &str,
) -> String {
    let sc = ps_escape(&shortcut_path.to_string_lossy());
    let target = ps_escape(&target_path.to_string_lossy());
    let arguments = ps_escape(args);
    let icon = ps_escape(&icon_path.to_string_lossy());
    let work = ps_escape(&working_dir.to_string_lossy());
    let desc = ps_escape(description);

    format!(
        "$ws = New-Object -ComObject WScript.Shell; \
         $s = $ws.CreateShortcut('{sc}'); \
         $s.TargetPath = '{target}'; \
         $s.Arguments = '{arguments}'; \
         $s.IconLocation = '{icon},0'; \
         $s.WorkingDirectory = '{work}'; \
         $s.Description = '{desc}'; \
         $s.Save()"
    )
}

fn ps_escape(input: &str) -> String {
    input.replace('\'', "''")
}

/// Builds the `reg.exe add` argument vectors for registering Sourcetify in Add/Remove Programs.
#[must_use]
pub fn build_uninstall_reg_commands(
    paths: &InstallPaths,
    version: &str,
    estimated_size_kb: u32,
) -> Vec<Vec<String>> {
    let uninstall_cmd = format!("\"{}\" --uninstall", paths.uninstaller_exe.display());
    let quiet_uninstall_cmd = format!(
        "\"{}\" --uninstall --silent",
        paths.uninstaller_exe.display()
    );
    let icon_str = if paths.icon_file.is_file() {
        paths.icon_file.display().to_string()
    } else {
        paths.app_exe.display().to_string()
    };
    let install_loc = paths.install_dir.display().to_string();
    let est_kb_str = estimated_size_kb.to_string();

    let string_entries = [
        ("DisplayName", APP_NAME),
        ("DisplayVersion", version),
        ("Publisher", APP_PUBLISHER),
        ("URLInfoAbout", APP_URL),
        ("DisplayIcon", icon_str.as_str()),
        ("InstallLocation", install_loc.as_str()),
        ("UninstallString", uninstall_cmd.as_str()),
        ("QuietUninstallString", quiet_uninstall_cmd.as_str()),
    ];

    let mut commands = Vec::with_capacity(string_entries.len() + 3);
    for (name, data) in string_entries {
        commands.push(vec![
            "add".to_owned(),
            UNINSTALL_REG_KEY.to_owned(),
            "/v".to_owned(),
            name.to_owned(),
            "/t".to_owned(),
            "REG_SZ".to_owned(),
            "/d".to_owned(),
            data.to_owned(),
            "/f".to_owned(),
        ]);
    }

    for (name, dword) in [
        ("NoModify", "1"),
        ("NoRepair", "1"),
        ("EstimatedSize", est_kb_str.as_str()),
    ] {
        commands.push(vec![
            "add".to_owned(),
            UNINSTALL_REG_KEY.to_owned(),
            "/v".to_owned(),
            name.to_owned(),
            "/t".to_owned(),
            "REG_DWORD".to_owned(),
            "/d".to_owned(),
            dword.to_owned(),
            "/f".to_owned(),
        ]);
    }

    commands
}

#[cfg(windows)]
pub fn query_existing_install_dir() -> Option<PathBuf> {
    use std::os::windows::process::CommandExt;

    for key in [UNINSTALL_REG_KEY, INNO_UNINSTALL_REG_KEY] {
        let Ok(output) = Command::new("reg.exe")
            .args(["query", key, "/v", "InstallLocation"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        else {
            continue;
        };
        if !output.status.success() {
            continue;
        }
        let stdout = String::from_utf8_lossy(&output.stdout);
        for line in stdout.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("InstallLocation")
                && let Some((_, val)) = rest
                    .split_once("REG_EXPAND_SZ")
                    .or_else(|| rest.split_once("REG_SZ"))
            {
                let cleaned = val.trim().trim_matches('"').trim_end_matches(['\\', '/']);
                if !cleaned.is_empty() {
                    let candidate = PathBuf::from(cleaned);
                    if candidate.is_dir() {
                        return Some(candidate);
                    }
                }
            }
        }
    }
    None
}

#[cfg(not(windows))]
pub fn query_existing_install_dir() -> Option<PathBuf> {
    None
}

#[cfg(windows)]
fn cleanup_legacy_inno_setup(paths: &InstallPaths) {
    use std::os::windows::process::CommandExt;

    let _ = Command::new("reg.exe")
        .args(["delete", INNO_UNINSTALL_REG_KEY, "/f"])
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    for stale in ["unins000.exe", "unins000.dat"] {
        let _ = remove_file_if_exists(&paths.install_dir.join(stale));
    }
}

#[cfg(not(windows))]
fn cleanup_legacy_inno_setup(_paths: &InstallPaths) {}

#[cfg(windows)]
fn create_shortcuts(paths: &InstallPaths, icon_target: &Path) -> io::Result<()> {
    use std::os::windows::process::CommandExt;

    fs::create_dir_all(&paths.start_menu_dir)?;
    if let Some(parent) = paths.desktop_shortcut.parent() {
        fs::create_dir_all(parent)?;
    }

    let scripts = [
        build_shortcut_ps_script(
            &paths.start_menu_shortcut,
            &paths.app_exe,
            "",
            icon_target,
            &paths.install_dir,
            APP_TAGLINE,
        ),
        build_shortcut_ps_script(
            &paths.start_menu_uninstall_shortcut,
            &paths.uninstaller_exe,
            "--uninstall",
            icon_target,
            &paths.install_dir,
            "Uninstall Sourcetify",
        ),
        build_shortcut_ps_script(
            &paths.desktop_shortcut,
            &paths.app_exe,
            "",
            icon_target,
            &paths.install_dir,
            APP_TAGLINE,
        ),
    ];

    let combined = scripts.join("; ");
    let output = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            &combined,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(io::Error::other(format!(
            "Failed creating Windows shortcuts: {stderr}"
        )));
    }

    Ok(())
}

#[cfg(not(windows))]
fn create_shortcuts(_paths: &InstallPaths, _icon_target: &Path) -> io::Result<()> {
    Ok(())
}

#[cfg(windows)]
fn register_uninstall_entry(
    paths: &InstallPaths,
    version: &str,
    estimated_size_kb: u32,
) -> io::Result<()> {
    use std::os::windows::process::CommandExt;

    for args in build_uninstall_reg_commands(paths, version, estimated_size_kb) {
        let output = Command::new("reg.exe")
            .args(&args)
            .creation_flags(CREATE_NO_WINDOW)
            .output()?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(io::Error::other(format!(
                "Failed writing uninstall registry entry: {stderr}"
            )));
        }
    }
    Ok(())
}

#[cfg(not(windows))]
fn register_uninstall_entry(
    _paths: &InstallPaths,
    _version: &str,
    _estimated_size_kb: u32,
) -> io::Result<()> {
    Ok(())
}

#[cfg(windows)]
fn unregister_uninstall_entry() -> io::Result<()> {
    use std::os::windows::process::CommandExt;

    let _ = Command::new("reg.exe")
        .args(["delete", UNINSTALL_REG_KEY, "/f"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()?;
    Ok(())
}

#[cfg(not(windows))]
fn unregister_uninstall_entry() -> io::Result<()> {
    Ok(())
}

#[cfg(windows)]
fn wait_for_process_exit(image_name: &str, timeout: Duration) {
    use std::os::windows::process::CommandExt;

    let deadline = Instant::now() + timeout;
    let filter = format!("IMAGENAME eq {image_name}");

    while Instant::now() < deadline {
        let Ok(output) = Command::new("tasklist.exe")
            .args(["/FI", &filter, "/NH"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        else {
            break;
        };
        let stdout = String::from_utf8_lossy(&output.stdout);
        if !stdout
            .to_ascii_lowercase()
            .contains(&image_name.to_ascii_lowercase())
        {
            break;
        }
        thread::sleep(PROCESS_EXIT_POLL_INTERVAL);
    }
}

#[cfg(not(windows))]
fn wait_for_process_exit(_image_name: &str, _timeout: Duration) {}

/// Spawns the installed application executable detached.
pub fn launch_detached(exe_path: &Path) -> io::Result<()> {
    let mut cmd = Command::new(exe_path);
    if let Some(parent) = exe_path.parent() {
        cmd.current_dir(parent);
    }
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        cmd.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    }

    cmd.spawn()?;
    Ok(())
}

#[cfg(windows)]
fn schedule_self_cleanup(uninstaller_exe: &Path, install_dir: &Path) {
    use std::os::windows::process::CommandExt;
    const DETACHED_PROCESS: u32 = 0x0000_0008;

    let _ = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            "Start-Sleep -Seconds 2; Remove-Item -LiteralPath $env:SOURCETIFY_UNINST_EXE -Force -ErrorAction SilentlyContinue; Remove-Item -LiteralPath $env:SOURCETIFY_INSTALL_DIR -ErrorAction SilentlyContinue",
        ])
        .env("SOURCETIFY_UNINST_EXE", uninstaller_exe)
        .env("SOURCETIFY_INSTALL_DIR", install_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW | DETACHED_PROCESS)
        .spawn();
}

#[cfg(not(windows))]
fn schedule_self_cleanup(_uninstaller_exe: &Path, _install_dir: &Path) {}
