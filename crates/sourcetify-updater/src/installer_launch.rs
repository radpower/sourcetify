use std::path::Path;
use std::process::{Command, Stdio};

use sourcetify_core::{Result, SourcetifyError};

/// Builds the detached installer command passing `--update`.
pub(crate) fn build_installer_command(installer_path: &Path) -> Result<Command> {
    if !installer_path.is_file() {
        return Err(SourcetifyError::NotFound(format!(
            "downloaded installer not found at {}",
            installer_path.display()
        )));
    }

    let mut cmd = Command::new(installer_path);
    cmd.arg("--update")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        cmd.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    }

    Ok(cmd)
}

/// Spawns the downloaded Windows installer with `--update` detached so the caller can exit cleanly.
pub fn launch_installer(installer_path: &Path) -> Result<()> {
    let mut cmd = build_installer_command(installer_path)?;
    cmd.spawn().map_err(|err| {
        SourcetifyError::Io(format!(
            "failed to launch installer {}: {err}",
            installer_path.display()
        ))
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_installer_command_validates_file_and_sets_update_flag() {
        let missing = Path::new("nonexistent-sourcetify-installer-12345.exe");
        assert!(matches!(
            build_installer_command(missing),
            Err(SourcetifyError::NotFound(_))
        ));

        let temp_dir =
            std::env::temp_dir().join(format!("sourcetify_launch_test_{}", std::process::id()));
        std::fs::create_dir_all(&temp_dir).expect("create temp dir");
        let fake_exe = temp_dir.join("Sourcetify-Setup.exe");
        std::fs::write(&fake_exe, b"MZ").expect("write dummy exe");

        let cmd = build_installer_command(&fake_exe).expect("build command");
        let args: Vec<&std::ffi::OsStr> = cmd.get_args().collect();
        assert_eq!(args, [std::ffi::OsStr::new("--update")]);

        let _ = std::fs::remove_dir_all(&temp_dir);
    }
}
