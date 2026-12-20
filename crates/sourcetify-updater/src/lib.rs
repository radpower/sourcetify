//! GitHub Releases auto-updater, SemVer comparison, SHA-256 verification,
//! and detached Windows installer launcher for **Sourcetify**.

pub mod github;
pub mod installer_launch;
pub mod semver;

use std::fmt::Write as _;
use std::fs::File;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use reqwest::Client;
use reqwest::Url;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;
use tokio::io::AsyncWriteExt as _;

pub use github::{
    DEFAULT_GITHUB_API_BASE, DEFAULT_GITHUB_REPO, GitHubAsset, GitHubRelease, check_latest_release,
    check_latest_release_with_base, evaluate_release, parse_sha256_for_asset, select_windows_asset,
};
pub use installer_launch::launch_installer;
pub use semver::{SemVer, is_newer};

/// Crate-wide result alias using [`UpdaterError`].
pub type Result<T> = std::result::Result<T, UpdaterError>;

/// Errors returned by the standalone `sourcetify-updater` crate.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum UpdaterError {
    #[error("Updater configuration error: {0}")]
    Config(String),

    #[error("Network request failed: {0}")]
    Network(String),

    #[error("GitHub API error (HTTP {status}): {message}")]
    Api { status: u16, message: String },

    #[error("Serialization error: {0}")]
    Serialization(String),

    #[error("Resource not found: {0}")]
    NotFound(String),

    #[error("Operation cancelled or timed out: {0}")]
    CancelledOrTimeout(String),

    #[error("I/O error: {0}")]
    Io(String),

    #[error("Internal updater error: {0}")]
    Internal(String),
}

impl From<std::io::Error> for UpdaterError {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err.to_string())
    }
}

/// Metadata for an available Sourcetify GitHub Release update.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateInfo {
    pub version: String,
    pub tag_name: String,
    pub title: String,
    pub release_notes: String,
    pub asset_name: String,
    pub download_url: String,
    pub asset_size_bytes: u64,
    #[serde(default)]
    pub sha256: Option<String>,
    pub html_url: String,
}

/// Lifecycle state of the built-in GitHub auto-updater.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(tag = "kind", content = "data", rename_all = "snake_case")]
pub enum UpdateStatus {
    #[default]
    Idle,
    Checking,
    UpToDate {
        checked_at_epoch_secs: u64,
    },
    Available(UpdateInfo),
    Downloading {
        info: UpdateInfo,
        progress_percent: u8,
    },
    ReadyToInstall {
        info: UpdateInfo,
        installer_path: String,
    },
    Error(String),
}

const DOWNLOAD_TIMEOUT_SECS: u64 = 120;

fn sanitize_asset_filename(asset_name: &str) -> Result<String> {
    let trimmed = asset_name.trim();
    if trimmed.is_empty() || trimmed.contains(['/', '\\']) || trimmed == "." || trimmed == ".." {
        return Err(UpdaterError::Config(format!(
            "invalid update asset filename '{asset_name}'"
        )));
    }
    Ok(trimmed.to_string())
}

/// Computes the lowercase hex SHA-256 digest of a file on disk.
pub fn compute_sha256_hex(path: &Path) -> Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0_u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for byte in digest {
        let _ = write!(&mut hex, "{byte:02x}");
    }
    Ok(hex)
}

/// Verifies that the SHA-256 digest of `path` matches `expected_hex` (case-insensitive).
pub fn verify_sha256(path: &Path, expected_hex: &str) -> Result<bool> {
    let expected = expected_hex.trim();
    if expected.len() != 64 || !expected.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(UpdaterError::Config(format!(
            "invalid expected SHA-256 digest '{expected_hex}'"
        )));
    }
    let actual = compute_sha256_hex(path)?;
    Ok(actual.eq_ignore_ascii_case(expected))
}

/// Streams `info.download_url` to `<dest_dir>/<asset_name>.part`, optionally verifies
/// `info.sha256`, and atomically renames to `<dest_dir>/<asset_name>`.
pub async fn download_update(
    info: &UpdateInfo,
    dest_dir: &Path,
    on_progress: impl Fn(u8),
) -> Result<PathBuf> {
    let parsed_url = Url::parse(&info.download_url)
        .map_err(|err| UpdaterError::Config(format!("invalid download URL: {err}")))?;
    if !github::is_allowed_update_url(&parsed_url) {
        return Err(UpdaterError::Config(format!(
            "unsupported download URL scheme '{}'; HTTPS is required",
            parsed_url.scheme()
        )));
    }

    let expected_sha = info
        .sha256
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            UpdaterError::Config("update release is missing a required SHA-256 checksum".into())
        })?
        .to_string();

    let safe_name = sanitize_asset_filename(&info.asset_name)?;
    tokio::fs::create_dir_all(dest_dir).await?;

    let part_path = dest_dir.join(format!("{safe_name}.part"));
    let final_path = dest_dir.join(&safe_name);

    let client = Client::builder()
        .timeout(Duration::from_secs(DOWNLOAD_TIMEOUT_SECS))
        .user_agent(format!("Sourcetify/{}", info.version))
        .build()
        .map_err(|err| UpdaterError::Network(err.to_string()))?;

    let mut resp = client.get(parsed_url).send().await.map_err(|err| {
        if err.is_timeout() {
            UpdaterError::CancelledOrTimeout(err.to_string())
        } else {
            UpdaterError::Network(err.to_string())
        }
    })?;

    if !resp.status().is_success() {
        let code = resp.status().as_u16();
        return Err(UpdaterError::Api {
            status: code,
            message: format!("update download failed with HTTP {code}"),
        });
    }

    let total_bytes = resp.content_length().unwrap_or(info.asset_size_bytes);
    let mut file = tokio::fs::File::create(&part_path).await?;
    let mut downloaded = 0_u64;
    let mut last_percent = 0_u8;
    on_progress(0);

    let stream_res: Result<()> = async {
        while let Some(chunk) = resp.chunk().await.map_err(|err| {
            if err.is_timeout() {
                UpdaterError::CancelledOrTimeout(err.to_string())
            } else {
                UpdaterError::Network(err.to_string())
            }
        })? {
            file.write_all(&chunk).await?;
            downloaded = downloaded.saturating_add(u64::try_from(chunk.len()).unwrap_or(u64::MAX));
            if let Some(raw_pct) = downloaded.saturating_mul(100).checked_div(total_bytes) {
                let pct = raw_pct.min(99) as u8;
                if pct > last_percent {
                    last_percent = pct;
                    on_progress(pct);
                }
            }
        }
        file.flush().await?;
        file.sync_all().await?;
        Ok(())
    }
    .await;

    drop(file);
    if let Err(err) = stream_res {
        let _ = tokio::fs::remove_file(&part_path).await;
        return Err(err);
    }

    let part_clone = part_path.clone();
    let matches = tokio::task::spawn_blocking(move || verify_sha256(&part_clone, &expected_sha))
        .await
        .map_err(|err| UpdaterError::Internal(err.to_string()))??;

    if !matches {
        let _ = tokio::fs::remove_file(&part_path).await;
        return Err(UpdaterError::Network(
            "downloaded update failed SHA-256 integrity verification".into(),
        ));
    }

    if let Err(err) = tokio::fs::rename(&part_path, &final_path).await {
        let _ = tokio::fs::remove_file(&part_path).await;
        return Err(err.into());
    }
    on_progress(100);

    Ok(final_path)
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    use super::*;

    #[test]
    fn verifies_sha256_digests_accurately() {
        let temp_dir =
            std::env::temp_dir().join(format!("sourcetify_sha_test_{}", std::process::id()));
        std::fs::create_dir_all(&temp_dir).expect("create temp dir");
        let file_path = temp_dir.join("payload.bin");
        std::fs::write(&file_path, b"sourcetify-update-payload").expect("write payload");

        let computed = compute_sha256_hex(&file_path).expect("compute sha256");
        assert_eq!(computed.len(), 64);
        assert!(verify_sha256(&file_path, &computed.to_uppercase()).expect("uppercase match"));
        assert!(!verify_sha256(&file_path, &"0".repeat(64)).expect("mismatch"));
        assert!(verify_sha256(&file_path, "not-hex").is_err());

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[tokio::test]
    async fn checks_latest_release_and_downloads_with_sha256_over_mock_http() {
        let payload = b"MZ_FAKE_WINDOWS_INSTALLER_BINARY";
        let temp_dir =
            std::env::temp_dir().join(format!("sourcetify_updater_dl_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(&temp_dir).expect("create temp dir");

        // Precompute expected SHA-256 using a temporary scratch file.
        let scratch = temp_dir.join("scratch.bin");
        std::fs::write(&scratch, payload).expect("write scratch");
        let expected_sha = compute_sha256_hex(&scratch).expect("compute sha");
        let _ = std::fs::remove_file(&scratch);

        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind mock");
        let addr = listener.local_addr().expect("addr");
        let expected_sha_srv = expected_sha.clone();

        tokio::spawn(async move {
            for _ in 0..3 {
                let Ok((mut sock, _)) = listener.accept().await else {
                    break;
                };
                let expected_sha_srv = expected_sha_srv.clone();
                tokio::spawn(async move {
                    let mut buf = [0_u8; 4096];
                    let n = sock.read(&mut buf).await.unwrap_or(0);
                    let req = String::from_utf8_lossy(&buf[..n]);
                    let target = req
                        .lines()
                        .next()
                        .and_then(|l| l.split_whitespace().nth(1))
                        .unwrap_or("");

                    if target == "/repos/radpower/sourcetify/releases/latest" {
                        let json = format!(
                            r#"{{
                                "tag_name": "v0.2.0",
                                "name": "Sourcetify v0.2.0",
                                "body": "Release notes",
                                "html_url": "https://github.com/radpower/sourcetify/releases/tag/v0.2.0",
                                "draft": false,
                                "prerelease": false,
                                "assets": [
                                    {{
                                        "name": "Sourcetify-Setup.exe",
                                        "browser_download_url": "http://{addr}/dl/Sourcetify-Setup.exe",
                                        "size": {}
                                    }},
                                    {{
                                        "name": "SHA256SUMS.txt",
                                        "browser_download_url": "http://{addr}/dl/SHA256SUMS.txt",
                                        "size": 128
                                    }}
                                ]
                            }}"#,
                            payload.len()
                        );
                        let resp = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                            json.len(),
                            json
                        );
                        let _ = sock.write_all(resp.as_bytes()).await;
                    } else if target == "/dl/SHA256SUMS.txt" {
                        let sums = format!("{expected_sha_srv}  Sourcetify-Setup.exe\n");
                        let resp = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                            sums.len(),
                            sums
                        );
                        let _ = sock.write_all(resp.as_bytes()).await;
                    } else if target == "/dl/Sourcetify-Setup.exe" {
                        let hdr = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            payload.len()
                        );
                        let _ = sock.write_all(hdr.as_bytes()).await;
                        let _ = sock.write_all(payload).await;
                    }
                    let _ = sock.shutdown().await;
                });
            }
        });

        let api_base = format!("http://{addr}");
        let status = check_latest_release_with_base("0.1.0", DEFAULT_GITHUB_REPO, &api_base)
            .await
            .expect("check release");

        let info = match status {
            UpdateStatus::Available(info) => info,
            other => panic!("expected Available, got {other:?}"),
        };
        assert_eq!(info.sha256.as_deref(), Some(expected_sha.as_str()));

        let progress_log = Arc::new(Mutex::new(Vec::new()));
        let progress_clone = Arc::clone(&progress_log);
        let dl_dir = temp_dir.join("downloads");
        let path = download_update(&info, &dl_dir, move |pct| {
            progress_clone.lock().expect("lock").push(pct);
        })
        .await
        .expect("download update");

        assert!(path.is_file());
        assert_eq!(std::fs::read(&path).expect("read downloaded"), payload);
        assert!(!dl_dir.join("Sourcetify-Setup.exe.part").exists());

        {
            let pcts = progress_log.lock().expect("lock");
            assert_eq!(pcts.first().copied(), Some(0));
            assert_eq!(pcts.last().copied(), Some(100));
        }

        // Corrupt SHA-256 should clean up .part and return an error.
        let mut bad_info = info.clone();
        bad_info.sha256 = Some("f".repeat(64));
        let err = download_update(&bad_info, &dl_dir, |_| {})
            .await
            .expect_err("bad sha must fail");
        assert!(matches!(err, UpdaterError::Network(_)));
        assert!(!dl_dir.join("Sourcetify-Setup.exe.part").exists());

        // Missing SHA-256 must be rejected before launching an unverified binary.
        let mut no_sha_info = info;
        no_sha_info.sha256 = None;
        let err = download_update(&no_sha_info, &dl_dir, |_| {})
            .await
            .expect_err("missing sha must fail");
        assert!(matches!(err, UpdaterError::Config(_)));

        let _ = std::fs::remove_dir_all(&temp_dir);
    }
}
