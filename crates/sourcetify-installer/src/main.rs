//! Standalone per-user Windows installer, updater, and uninstaller for **Sourcetify**.

mod windows_install;

use std::io::{self, Write};
use std::path::PathBuf;

use windows_install::{
    APP_NAME, APP_TAGLINE, InstallPaths, PayloadSource, install, launch_detached,
    query_existing_install_dir, uninstall,
};

/// Operating mode selected via CLI flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallMode {
    Install,
    Update,
    Uninstall,
}

/// Parsed CLI flags for `Sourcetify-Setup.exe`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliArgs {
    pub mode: InstallMode,
    pub silent: bool,
    pub install_dir: Option<PathBuf>,
    pub help: bool,
}

/// Parses installer CLI arguments (`--silent`, `--update`, `--uninstall`, `--install-dir`, `--help`).
pub fn parse_args<I, S>(args: I) -> Result<CliArgs, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut mode = InstallMode::Install;
    let mut silent = false;
    let mut install_dir = None;
    let mut help = false;

    let mut iter = args.into_iter();
    while let Some(raw) = iter.next() {
        let arg = raw.as_ref();
        match arg {
            "--help" | "-h" | "/?" => help = true,
            "--silent" | "-s" | "/S" | "/silent" => silent = true,
            "--update" | "/update" => {
                mode = InstallMode::Update;
                silent = true;
            }
            "--uninstall" | "/uninstall" => {
                mode = InstallMode::Uninstall;
            }
            "--install-dir" => {
                let value = iter
                    .next()
                    .ok_or_else(|| String::from("--install-dir requires a directory path"))?;
                install_dir = Some(PathBuf::from(value.as_ref()));
            }
            other => {
                return Err(format!("Unknown argument: {other}"));
            }
        }
    }

    Ok(CliArgs {
        mode,
        silent,
        install_dir,
        help,
    })
}

fn print_help() {
    println!(
        "{APP_TAGLINE} (v{})\n\
         \n\
         USAGE:\n\
         \tSourcetify-Setup.exe [OPTIONS]\n\
         \n\
         OPTIONS:\n\
         \t--silent, -s, /S        Install or uninstall without interactive prompts\n\
         \t--update                Wait for running Sourcetify to exit, update, and relaunch\n\
         \t--uninstall             Remove Sourcetify binaries, shortcuts, and registry entry\n\
         \t--install-dir <PATH>    Override default %LOCALAPPDATA%\\Programs\\Sourcetify path\n\
         \t-h, --help, /?          Show this help message",
        env!("CARGO_PKG_VERSION")
    );
}

fn prompt_yes_no(question: &str, default_yes: bool) -> bool {
    let suffix = if default_yes { "[Y/n]" } else { "[y/N]" };
    print!("{question} {suffix} ");
    let _ = io::stdout().flush();

    let mut input = String::new();
    if io::stdin().read_line(&mut input).is_err() {
        return default_yes;
    }
    let trimmed = input.trim().to_ascii_lowercase();
    if trimmed.is_empty() {
        default_yes
    } else {
        matches!(trimmed.as_str(), "y" | "yes")
    }
}

fn wait_enter_if_interactive(silent: bool) {
    if !silent {
        print!("Press Enter to close...");
        let _ = io::stdout().flush();
        let mut buf = String::new();
        let _ = io::stdin().read_line(&mut buf);
    }
}

fn run() -> Result<(), String> {
    let cli = parse_args(std::env::args().skip(1))?;
    if cli.help {
        print_help();
        return Ok(());
    }

    let effective_install_dir = match (cli.mode, cli.install_dir.as_deref()) {
        (_, Some(dir)) => Some(dir.to_path_buf()),
        (InstallMode::Update, None) => query_existing_install_dir(),
        _ => None,
    };
    let paths = InstallPaths::resolve(effective_install_dir.as_deref())
        .map_err(|err| format!("Failed resolving Windows install directories: {err}"))?;

    match cli.mode {
        InstallMode::Uninstall => {
            if !cli.silent {
                println!(
                    "{APP_NAME} Uninstaller (target: {})",
                    paths.install_dir.display()
                );
                if !prompt_yes_no("Remove Sourcetify and its shortcuts?", true) {
                    println!("Uninstall cancelled.");
                    return Ok(());
                }
            }
            uninstall(&paths).map_err(|err| format!("Uninstall failed: {err}"))?;
            println!("{APP_NAME} uninstalled cleanly.");
            Ok(())
        }
        InstallMode::Update => {
            let payload = PayloadSource::resolve()
                .map_err(|err| format!("Failed locating application payload: {err}"))?;
            println!(
                "Updating {APP_NAME} v{} in {}...",
                env!("CARGO_PKG_VERSION"),
                paths.install_dir.display()
            );
            install(&paths, &payload, true, true)
                .map_err(|err| format!("Update installation failed: {err}"))?;
            println!("{APP_NAME} updated and relaunched.");
            Ok(())
        }
        InstallMode::Install => {
            let payload = PayloadSource::resolve()
                .map_err(|err| format!("Failed locating application payload: {err}"))?;

            if !cli.silent {
                println!("{APP_TAGLINE} — Setup v{}", env!("CARGO_PKG_VERSION"));
                println!("Install location : {}", paths.install_dir.display());
                println!("Start Menu       : {}", paths.start_menu_shortcut.display());
                println!("Desktop shortcut : {}", paths.desktop_shortcut.display());
                println!();
                if !prompt_yes_no(
                    "Proceed with per-user installation (no UAC required)?",
                    true,
                ) {
                    println!("Installation cancelled.");
                    return Ok(());
                }
            }

            install(&paths, &payload, false, false)
                .map_err(|err| format!("Installation failed: {err}"))?;

            println!(
                "{APP_NAME} v{} installed to {}",
                env!("CARGO_PKG_VERSION"),
                paths.install_dir.display()
            );

            if !cli.silent && prompt_yes_no("Launch Sourcetify now?", true) {
                launch_detached(&paths.app_exe)
                    .map_err(|err| format!("Installed, but failed to launch Sourcetify: {err}"))?;
            }

            Ok(())
        }
    }
}

fn main() {
    let silent = std::env::args().any(|a| {
        matches!(
            a.as_str(),
            "--silent" | "-s" | "/S" | "/silent" | "--update" | "/update"
        )
    });

    if let Err(err) = run() {
        eprintln!("Error: {err}");
        wait_enter_if_interactive(silent);
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};

    use super::*;
    use windows_install::{
        PayloadSource, UNINSTALL_REG_KEY, build_shortcut_ps_script, build_uninstall_reg_commands,
        copy_atomic_file, install_payload_files, write_atomic_bytes,
    };

    static TEST_SEQ: AtomicU64 = AtomicU64::new(0);

    struct TempDirGuard(PathBuf);

    impl TempDirGuard {
        fn new(label: &str) -> Self {
            let seq = TEST_SEQ.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!(
                "sourcetify_installer_test_{label}_{}_{}",
                std::process::id(),
                seq
            ));
            std::fs::create_dir_all(&dir).expect("create temp dir");
            Self(dir)
        }
    }

    impl Drop for TempDirGuard {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn cli_arg_parsing_covers_all_modes_and_errors() {
        assert_eq!(
            parse_args(["--silent"]).unwrap(),
            CliArgs {
                mode: InstallMode::Install,
                silent: true,
                install_dir: None,
                help: false,
            }
        );
        assert_eq!(
            parse_args(["--update"]).unwrap(),
            CliArgs {
                mode: InstallMode::Update,
                silent: true,
                install_dir: None,
                help: false,
            }
        );
        assert_eq!(
            parse_args(["--uninstall", "/S", "--install-dir", r"C:\Apps\Sourcetify"]).unwrap(),
            CliArgs {
                mode: InstallMode::Uninstall,
                silent: true,
                install_dir: Some(PathBuf::from(r"C:\Apps\Sourcetify")),
                help: false,
            }
        );
        assert!(parse_args(["--install-dir"]).is_err());
        assert!(parse_args(["--bogus"]).is_err());
    }

    #[test]
    fn install_paths_and_registry_commands_are_well_formed() {
        let paths = InstallPaths::from_dirs(
            PathBuf::from(r"C:\Users\Test\AppData\Local\Programs\Sourcetify"),
            PathBuf::from(r"C:\Users\Test\AppData\Roaming\Microsoft\Windows\Start Menu\Programs"),
            PathBuf::from(r"C:\Users\Test\Desktop"),
        );

        assert_eq!(
            paths.app_exe,
            PathBuf::from(r"C:\Users\Test\AppData\Local\Programs\Sourcetify\sourcetify-app.exe")
        );
        assert_eq!(
            paths.uninstaller_exe,
            PathBuf::from(
                r"C:\Users\Test\AppData\Local\Programs\Sourcetify\Sourcetify-Uninstaller.exe"
            )
        );
        assert_eq!(
            paths.start_menu_shortcut,
            PathBuf::from(
                r"C:\Users\Test\AppData\Roaming\Microsoft\Windows\Start Menu\Programs\Sourcetify\Sourcetify.lnk"
            )
        );
        assert_eq!(
            paths.desktop_shortcut,
            PathBuf::from(r"C:\Users\Test\Desktop\Sourcetify.lnk")
        );

        let cmds = build_uninstall_reg_commands(&paths, "0.1.0", 24000);
        assert!(cmds.iter().all(|c| c[1] == UNINSTALL_REG_KEY));
        assert!(
            cmds.iter()
                .any(|c| c[3] == "DisplayName" && c[7] == "Sourcetify")
        );
        assert!(
            cmds.iter()
                .any(|c| c[3] == "QuietUninstallString" && c[7].contains("--uninstall --silent"))
        );
        assert!(
            cmds.iter()
                .any(|c| c[3] == "EstimatedSize" && c[5] == "REG_DWORD" && c[7] == "24000")
        );
    }

    #[test]
    fn shortcut_ps_script_escapes_single_quotes() {
        let script = build_shortcut_ps_script(
            Path::new(r"C:\Users\O'Connor\Desktop\Sourcetify.lnk"),
            Path::new(r"C:\Apps\O'Connor\sourcetify-app.exe"),
            "--flag",
            Path::new(r"C:\Apps\O'Connor\sourcetify.ico"),
            Path::new(r"C:\Apps\O'Connor"),
            "Bob's Player",
        );
        assert!(script.contains("O''Connor"));
        assert!(script.contains("Bob''s Player"));
    }

    #[test]
    fn atomic_payload_write_and_copy_work_in_temp_dir() {
        let dir = TempDirGuard::new("atomic");
        let src = dir.0.join("src.bin");
        let dst = dir.0.join("nested").join("dst.bin");

        write_atomic_bytes(&src, b"hello-sourcetify").expect("write atomic bytes");
        copy_atomic_file(&src, &dst).expect("copy atomic file");
        assert_eq!(std::fs::read(&dst).unwrap(), b"hello-sourcetify");

        // Overwrite existing file atomically.
        write_atomic_bytes(&dst, b"updated-bytes").expect("overwrite atomic bytes");
        assert_eq!(std::fs::read(&dst).unwrap(), b"updated-bytes");
    }

    #[test]
    fn install_payload_files_supports_embedded_and_disk_sources() {
        let dir = TempDirGuard::new("payloads");
        let paths = InstallPaths::from_dirs(
            dir.0.join("install"),
            dir.0.join("start_menu"),
            dir.0.join("desktop"),
        );

        let embedded = PayloadSource::Embedded {
            app_exe: b"embedded-exe-bytes",
            icon_ico: b"embedded-ico-bytes",
        };
        let embedded_size = install_payload_files(&paths, &embedded).expect("install embedded");
        assert_eq!(embedded_size, 18);
        assert_eq!(
            std::fs::read(&paths.app_exe).unwrap(),
            b"embedded-exe-bytes"
        );
        assert_eq!(
            std::fs::read(&paths.icon_file).unwrap(),
            b"embedded-ico-bytes"
        );

        let disk_exe = dir.0.join("disk-app.exe");
        let disk_ico = dir.0.join("disk-icon.ico");
        std::fs::write(&disk_exe, b"disk-exe-bytes").unwrap();
        std::fs::write(&disk_ico, b"disk-ico-bytes").unwrap();

        let disk = PayloadSource::Disk {
            app_exe: disk_exe,
            icon_ico: Some(disk_ico),
        };
        let disk_size = install_payload_files(&paths, &disk).expect("install disk");
        assert_eq!(disk_size, 14);
        assert_eq!(std::fs::read(&paths.app_exe).unwrap(), b"disk-exe-bytes");
        assert_eq!(std::fs::read(&paths.icon_file).unwrap(), b"disk-ico-bytes");
    }

    #[test]
    #[cfg(not(windows))]
    fn install_and_uninstall_roundtrip_on_non_windows() {
        use windows_install::{install, uninstall};
        let dir = TempDirGuard::new("roundtrip");
        let paths = InstallPaths::from_dirs(
            dir.0.join("install"),
            dir.0.join("start_menu"),
            dir.0.join("desktop"),
        );
        let payload = PayloadSource::Embedded {
            app_exe: b"fake-exe",
            icon_ico: b"fake-ico",
        };
        install(&paths, &payload, false, false).expect("install");
        assert!(paths.app_exe.is_file());
        assert!(paths.icon_file.is_file());
        uninstall(&paths).expect("uninstall");
        assert!(!paths.app_exe.exists());
    }
}
