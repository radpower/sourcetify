use std::time::{Duration, SystemTime, UNIX_EPOCH};

use reqwest::Client;
use reqwest::header::{ACCEPT, USER_AGENT};
use serde::Deserialize;
use sourcetify_core::models::{UpdateInfo, UpdateStatus};
use sourcetify_core::{Result, SourcetifyError};
use url::Url;

use crate::semver::{SemVer, is_newer};

/// Default GitHub repository slug (`owner/repo`) for Sourcetify releases.
pub const DEFAULT_GITHUB_REPO: &str = "radpower/sourcetify";

/// Default GitHub REST API base URL.
pub const DEFAULT_GITHUB_API_BASE: &str = "https://api.github.com";

const REQUEST_TIMEOUT_SECS: u64 = 15;

/// Subset of the GitHub `/repos/{owner}/{repo}/releases/latest` JSON payload.
#[derive(Debug, Clone, Deserialize)]
pub struct GitHubRelease {
    pub tag_name: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub body: Option<String>,
    #[serde(default)]
    pub html_url: String,
    #[serde(default)]
    pub draft: bool,
    #[serde(default)]
    pub prerelease: bool,
    #[serde(default)]
    pub assets: Vec<GitHubAsset>,
}

/// Subset of a GitHub Release asset entry.
#[derive(Debug, Clone, Deserialize)]
pub struct GitHubAsset {
    pub name: String,
    pub browser_download_url: String,
    #[serde(default)]
    pub size: u64,
}

fn now_epoch_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn validate_repo_slug(repo: &str) -> Result<(&str, &str)> {
    let trimmed = repo.trim();
    let Some((owner, name)) = trimmed.split_once('/') else {
        return Err(SourcetifyError::Config(format!(
            "invalid GitHub repository slug '{repo}'; expected owner/repo"
        )));
    };
    let valid_part = |part: &str| {
        !part.is_empty()
            && !part.contains('/')
            && !part.contains('\\')
            && part != "."
            && part != ".."
    };
    if !valid_part(owner) || !valid_part(name) {
        return Err(SourcetifyError::Config(format!(
            "invalid GitHub repository slug '{repo}'"
        )));
    }
    Ok((owner, name))
}

fn build_latest_release_url(api_base: &str, repo: &str) -> Result<Url> {
    let (owner, name) = validate_repo_slug(repo)?;
    let mut url = Url::parse(api_base)
        .map_err(|err| SourcetifyError::Config(format!("invalid GitHub API base URL: {err}")))?;
    {
        let mut path = url
            .path_segments_mut()
            .map_err(|()| SourcetifyError::Config("GitHub API URL cannot be a base".into()))?;
        path.pop_if_empty();
        path.extend(["repos", owner, name, "releases", "latest"]);
    }
    Ok(url)
}

/// Selects the preferred Windows release asset:
/// 1. `Sourcetify-Setup*.exe`
/// 2. `*windows*.exe`
/// 3. `sourcetify-app*.exe`
#[must_use]
pub fn select_windows_asset(assets: &[GitHubAsset]) -> Option<&GitHubAsset> {
    let is_exe = |name: &str| name.to_ascii_lowercase().ends_with(".exe");

    assets
        .iter()
        .find(|a| {
            let lower = a.name.to_ascii_lowercase();
            lower.starts_with("sourcetify-setup") && is_exe(&lower)
        })
        .or_else(|| {
            assets.iter().find(|a| {
                let lower = a.name.to_ascii_lowercase();
                lower.contains("windows") && is_exe(&lower)
            })
        })
        .or_else(|| {
            assets.iter().find(|a| {
                let lower = a.name.to_ascii_lowercase();
                lower.starts_with("sourcetify-app") && is_exe(&lower)
            })
        })
}

/// Extracts a 64-character lowercase SHA-256 hex digest for `asset_name` from a
/// `SHA256SUMS.txt` file or release notes text.
#[must_use]
pub fn parse_sha256_for_asset(text: &str, asset_name: &str) -> Option<String> {
    let target_name = asset_name.trim().to_ascii_lowercase();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        // Standard `sha256sum` / `Get-FileHash` format: "<64-hex>  <filename>"
        let tokens: Vec<&str> = trimmed.split_whitespace().collect();
        if tokens.len() >= 2
            && let Some(hex) = tokens.first().filter(|t| is_sha256_hex(t))
        {
            let file_token = tokens.last().copied().unwrap_or("").trim_start_matches('*');
            let base = file_token
                .rsplit(['/', '\\'])
                .next()
                .unwrap_or(file_token)
                .to_ascii_lowercase();
            if base == target_name {
                return Some(hex.to_ascii_lowercase());
            }
        }
    }
    None
}

fn is_sha256_hex(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Evaluates a parsed [`GitHubRelease`] against `current_version`.
pub fn evaluate_release(current_version: &str, release: &GitHubRelease) -> Result<UpdateStatus> {
    if release.draft || release.prerelease {
        return Ok(UpdateStatus::UpToDate {
            checked_at_epoch_secs: now_epoch_secs(),
        });
    }

    if !is_newer(&release.tag_name, current_version)? {
        return Ok(UpdateStatus::UpToDate {
            checked_at_epoch_secs: now_epoch_secs(),
        });
    }

    let asset = select_windows_asset(&release.assets).ok_or_else(|| {
        SourcetifyError::NotFound(format!(
            "release {} has no compatible Windows .exe asset",
            release.tag_name
        ))
    })?;

    let download_url = Url::parse(&asset.browser_download_url).map_err(|err| {
        SourcetifyError::Serialization(format!("invalid release asset URL: {err}"))
    })?;
    if !matches!(download_url.scheme(), "http" | "https") {
        return Err(SourcetifyError::Config(format!(
            "unsupported update download URL scheme '{}'",
            download_url.scheme()
        )));
    }

    let parsed_version = SemVer::parse(&release.tag_name)?;
    let release_notes = release.body.clone().unwrap_or_default();
    let sha256 = parse_sha256_for_asset(&release_notes, &asset.name);
    let title = release
        .name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map_or_else(
            || format!("Sourcetify {}", release.tag_name),
            str::to_string,
        );

    Ok(UpdateStatus::Available(UpdateInfo {
        version: parsed_version.to_string(),
        tag_name: release.tag_name.clone(),
        title,
        release_notes,
        asset_name: asset.name.clone(),
        download_url: asset.browser_download_url.clone(),
        asset_size_bytes: asset.size,
        sha256,
        html_url: release.html_url.clone(),
    }))
}

/// Queries GitHub Releases (`/repos/{repo}/releases/latest`) and returns [`UpdateStatus::Available`]
/// if a strictly newer Windows release exists, or [`UpdateStatus::UpToDate`] otherwise.
pub async fn check_latest_release(current_version: &str, repo: &str) -> Result<UpdateStatus> {
    check_latest_release_with_base(current_version, repo, DEFAULT_GITHUB_API_BASE).await
}

/// Variant of [`check_latest_release`] accepting a custom GitHub API base URL (for testing).
pub async fn check_latest_release_with_base(
    current_version: &str,
    repo: &str,
    api_base: &str,
) -> Result<UpdateStatus> {
    let url = build_latest_release_url(api_base, repo)?;
    let client = Client::builder()
        .timeout(Duration::from_secs(REQUEST_TIMEOUT_SECS))
        .build()
        .map_err(|err| SourcetifyError::Network(err.to_string()))?;

    let user_agent = format!("Sourcetify/{}", current_version.trim());
    let resp = client
        .get(url)
        .header(USER_AGENT, &user_agent)
        .header(ACCEPT, "application/vnd.github+json")
        .send()
        .await
        .map_err(|err| {
            if err.is_timeout() {
                SourcetifyError::CancelledOrTimeout(err.to_string())
            } else {
                SourcetifyError::Network(err.to_string())
            }
        })?;

    let status = resp.status();
    if !status.is_success() {
        let code = status.as_u16();
        let body = resp.text().await.unwrap_or_default();
        if code == 404 {
            return Err(SourcetifyError::NotFound(format!(
                "no published GitHub release found for {repo}"
            )));
        }
        return Err(SourcetifyError::Api {
            status: code,
            message: if body.trim().is_empty() {
                format!("GitHub Releases API returned HTTP {code}")
            } else {
                body
            },
        });
    }

    let release: GitHubRelease = resp.json().await.map_err(|err| {
        SourcetifyError::Serialization(format!("failed to decode GitHub release JSON: {err}"))
    })?;

    let mut update_status = evaluate_release(current_version, &release)?;

    // Best-effort lookup of SHA256SUMS.txt asset if release notes didn't carry the hash.
    if let UpdateStatus::Available(ref mut info) = update_status
        && info.sha256.is_none()
        && let Some(sums_asset) = release
            .assets
            .iter()
            .find(|a| a.name.eq_ignore_ascii_case("SHA256SUMS.txt"))
        && let Ok(parsed_sums_url) = Url::parse(&sums_asset.browser_download_url)
        && matches!(parsed_sums_url.scheme(), "http" | "https")
        && let Ok(sums_resp) = client
            .get(parsed_sums_url)
            .header(USER_AGENT, &user_agent)
            .send()
            .await
        && sums_resp.status().is_success()
        && let Ok(sums_text) = sums_resp.text().await
    {
        info.sha256 = parse_sha256_for_asset(&sums_text, &info.asset_name);
    }

    Ok(update_status)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_github_release_json_and_prefers_setup_exe() {
        let json = r####"{
            "tag_name": "v0.2.0",
            "name": "Sourcetify v0.2.0 — Themes & Auto-Updater",
            "body": "### Highlights\n- 6 themes\n",
            "html_url": "https://github.com/radpower/sourcetify/releases/tag/v0.2.0",
            "draft": false,
            "prerelease": false,
            "assets": [
                {
                    "name": "sourcetify-app-windows-x64.exe",
                    "browser_download_url": "https://example.com/sourcetify-app-windows-x64.exe",
                    "size": 24000000
                },
                {
                    "name": "Sourcetify-Setup-0.2.0.exe",
                    "browser_download_url": "https://example.com/Sourcetify-Setup-0.2.0.exe",
                    "size": 25000000
                },
                {
                    "name": "SHA256SUMS.txt",
                    "browser_download_url": "https://example.com/SHA256SUMS.txt",
                    "size": 256
                }
            ]
        }"####;

        let release: GitHubRelease = serde_json::from_str(json).expect("parse release JSON");
        let status = evaluate_release("0.1.0", &release).expect("evaluate release");
        match status {
            UpdateStatus::Available(info) => {
                assert_eq!(info.version, "0.2.0");
                assert_eq!(info.tag_name, "v0.2.0");
                assert_eq!(info.asset_name, "Sourcetify-Setup-0.2.0.exe");
                assert_eq!(info.asset_size_bytes, 25_000_000);
            }
            other => panic!("expected Available, got {other:?}"),
        }

        // Current version >= tag_name returns UpToDate.
        let up_to_date = evaluate_release("0.2.0", &release).expect("up to date");
        assert!(matches!(up_to_date, UpdateStatus::UpToDate { .. }));
    }

    #[test]
    fn asset_selection_falls_back_through_windows_tiers() {
        let assets_tier2 = vec![
            GitHubAsset {
                name: "sourcetify-linux.tar.gz".into(),
                browser_download_url: "https://example.com/linux.tar.gz".into(),
                size: 100,
            },
            GitHubAsset {
                name: "sourcetify-app-0.2.0.exe".into(),
                browser_download_url: "https://example.com/app.exe".into(),
                size: 200,
            },
            GitHubAsset {
                name: "sourcetify-windows-x86_64.exe".into(),
                browser_download_url: "https://example.com/win.exe".into(),
                size: 300,
            },
        ];
        assert_eq!(
            select_windows_asset(&assets_tier2).map(|a| a.name.as_str()),
            Some("sourcetify-windows-x86_64.exe")
        );

        let assets_tier3 = vec![GitHubAsset {
            name: "sourcetify-app.exe".into(),
            browser_download_url: "https://example.com/sourcetify-app.exe".into(),
            size: 200,
        }];
        assert_eq!(
            select_windows_asset(&assets_tier3).map(|a| a.name.as_str()),
            Some("sourcetify-app.exe")
        );

        let assets_none = vec![GitHubAsset {
            name: "sourcetify-macos.dmg".into(),
            browser_download_url: "https://example.com/mac.dmg".into(),
            size: 200,
        }];
        assert!(select_windows_asset(&assets_none).is_none());
    }

    #[test]
    fn parses_sha256sums_lines() {
        let digest = "a".repeat(64);
        let sums = format!(
            "{}  dist/sourcetify-app.exe\n{}  *Sourcetify-Setup.exe\n",
            "b".repeat(64),
            digest
        );
        assert_eq!(
            parse_sha256_for_asset(&sums, "Sourcetify-Setup.exe"),
            Some(digest)
        );
        assert_eq!(parse_sha256_for_asset(&sums, "missing.exe"), None);
    }
}
