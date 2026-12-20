use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::Duration;

static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

const RENAME_RETRIES: usize = 5;
const RENAME_RETRY_DELAY: Duration = Duration::from_millis(50);

/// Generates a sibling temporary path unique within the current process.
pub(crate) fn unique_tmp_path(dst: &Path, suffix: &str) -> PathBuf {
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let base = dst
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("sourcetify");
    let clean_suffix = suffix.trim_start_matches('.');
    dst.with_file_name(format!(
        ".{base}.{clean_suffix}.{}.{seq}.tmp",
        std::process::id()
    ))
}

/// Atomically replaces `dst` with `tmp` without deleting `dst` first.
///
/// On Windows `std::fs::rename` replaces existing destination files atomically via
/// `MoveFileExW(..., MOVEFILE_REPLACE_EXISTING)`. Transient sharing violations / AV scans
/// are retried briefly, and `tmp` is removed if replacement ultimately fails.
pub(crate) fn replace_file_atomic(tmp: &Path, dst: &Path) -> io::Result<()> {
    let mut last_err = None;
    for attempt in 0..RENAME_RETRIES {
        match std::fs::rename(tmp, dst) {
            Ok(()) => return Ok(()),
            Err(err) => {
                let retryable = err.kind() == io::ErrorKind::PermissionDenied
                    || matches!(err.raw_os_error(), Some(5 | 32 | 33));
                last_err = Some(err);
                if retryable && attempt + 1 < RENAME_RETRIES {
                    thread::sleep(RENAME_RETRY_DELAY);
                } else {
                    break;
                }
            }
        }
    }
    let _ = std::fs::remove_file(tmp);
    Err(last_err.unwrap_or_else(|| io::Error::other("failed to replace file atomically")))
}
