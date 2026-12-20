use std::fs::File;
use std::io::{Read as _, Write as _};
use std::path::Path;
use std::time::Duration;

use serde::Deserialize;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::backup::compute_file_sha256;
use crate::catalog::{
    generate_customization_css_with_banner, generate_extensions_js_with_plugins, generate_perf_css,
    generate_theme_css, generate_user_extensions_css, sanitize_banner_url,
};
use crate::config::PatcherConfig;
use crate::user_ext::{
    UserExtensionInfo, default_user_extensions_dir, load_enabled_user_extensions,
};
use crate::{PatcherError, Result};

pub const SOURCETIFY_START_MARKER: &str = "<!-- sourcetify:start -->";
pub const SOURCETIFY_END_MARKER: &str = "<!-- sourcetify:end -->";

/// Maximum permitted custom banner image size embedded into `xpui.spa` (5 MiB).
pub const MAX_BANNER_IMAGE_BYTES: usize = 5 * 1024 * 1024;
const BANNER_FETCH_TIMEOUT_SECS: u64 = 10;

#[derive(Deserialize)]
struct SpaManifest {
    #[serde(default)]
    version: Option<String>,
}

/// Detects supported raster image formats (PNG, JPEG, GIF, WEBP) by magic bytes.
#[must_use]
pub fn detect_image_extension(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        Some("png")
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("jpg")
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some("gif")
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("webp")
    } else {
        None
    }
}

fn fetch_custom_banner_image(raw_url: &str) -> Option<(&'static str, Vec<u8>)> {
    let safe_url = sanitize_banner_url(Some(raw_url))?;
    let handle = std::thread::spawn(move || -> Option<(&'static str, Vec<u8>)> {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .ok()?;
        rt.block_on(async move {
            let client = reqwest::Client::builder()
                .timeout(Duration::from_secs(BANNER_FETCH_TIMEOUT_SECS))
                .user_agent("Sourcetify/0.4.0")
                .build()
                .ok()?;

            let mut resp = client.get(&safe_url).send().await.ok()?;
            if !resp.status().is_success() {
                return None;
            }
            if let Some(len) = resp.content_length()
                && len > MAX_BANNER_IMAGE_BYTES as u64
            {
                return None;
            }

            let mut buf = Vec::with_capacity(
                resp.content_length()
                    .and_then(|n| usize::try_from(n).ok())
                    .map_or(16 * 1024, |n| n.min(MAX_BANNER_IMAGE_BYTES)),
            );
            while let Some(chunk) = resp.chunk().await.ok()? {
                if buf.len().saturating_add(chunk.len()) > MAX_BANNER_IMAGE_BYTES {
                    return None;
                }
                buf.extend_from_slice(&chunk);
            }

            let ext = detect_image_extension(&buf)?;
            Some((ext, buf))
        })
    });

    handle.join().ok().flatten()
}

/// Idempotently injects root-relative `/sourcetify/*` `<link>` and `<script>` tags into
/// `index.html` delimited by `<!-- sourcetify:start -->` and `<!-- sourcetify:end -->`.
#[must_use]
pub fn patch_index_html(html: &str) -> String {
    let cleaned = strip_index_html(html);
    let snippet = format!(
        "{SOURCETIFY_START_MARKER}\n\
         <link rel=\"stylesheet\" href=\"/sourcetify/theme.css\" />\n\
         <link rel=\"stylesheet\" href=\"/sourcetify/perf.css\" />\n\
         <script defer src=\"/sourcetify/extensions.js\"></script>\n\
         {SOURCETIFY_END_MARKER}\n"
    );

    let lower = cleaned.to_ascii_lowercase();
    if let Some(pos) = lower.rfind("</head>") {
        let mut out = String::with_capacity(cleaned.len() + snippet.len() + 1);
        out.push_str(&cleaned[..pos]);
        if !out.ends_with('\n') && !out.is_empty() {
            out.push('\n');
        }
        out.push_str(&snippet);
        out.push_str(&cleaned[pos..]);
        return out;
    }

    if let Some(pos) = lower.rfind("</body>") {
        let mut out = String::with_capacity(cleaned.len() + snippet.len() + 1);
        out.push_str(&cleaned[..pos]);
        if !out.ends_with('\n') && !out.is_empty() {
            out.push('\n');
        }
        out.push_str(&snippet);
        out.push_str(&cleaned[pos..]);
        return out;
    }

    let mut out = cleaned;
    if !out.ends_with('\n') && !out.is_empty() {
        out.push('\n');
    }
    out.push_str(&snippet);
    out
}

/// Removes any existing `<!-- sourcetify:start --> ... <!-- sourcetify:end -->` block from `html`.
#[must_use]
pub fn strip_index_html(html: &str) -> String {
    let mut current = html.to_string();
    while let Some(start) = current.find(SOURCETIFY_START_MARKER) {
        if let Some(rel_end) = current[start..].find(SOURCETIFY_END_MARKER) {
            let mut end = start + rel_end + SOURCETIFY_END_MARKER.len();
            if current[end..].starts_with("\r\n") {
                end += 2;
            } else if current[end..].starts_with('\n') {
                end += 1;
            }
            current.replace_range(start..end, "");
        } else {
            break;
        }
    }
    current
}

/// Returns `true` if `xpui.spa` already contains Sourcetify injected files or `index.html` markers.
pub fn is_spa_patched(spa_path: &Path) -> Result<bool> {
    let file = File::open(spa_path)?;
    let mut archive = ZipArchive::new(file)
        .map_err(|err| PatcherError::SpaError(format!("invalid xpui.spa zip: {err}")))?;

    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|err| PatcherError::SpaError(err.to_string()))?;
        let name = entry.name().to_string();
        if name.eq_ignore_ascii_case("sourcetify/theme.css") {
            return Ok(true);
        }
        if name.eq_ignore_ascii_case("index.html") {
            let mut html = String::new();
            if entry.read_to_string(&mut html).is_ok() && html.contains(SOURCETIFY_START_MARKER) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// Attempts to read `"version"` from `manifest.json` inside `xpui.spa`.
#[must_use]
pub fn read_spa_manifest_version(spa_path: &Path) -> Option<String> {
    let file = File::open(spa_path).ok()?;
    let mut archive = ZipArchive::new(file).ok()?;
    let mut entry = archive.by_name("manifest.json").ok()?;
    let mut raw = String::new();
    entry.read_to_string(&mut raw).ok()?;
    let manifest: SpaManifest = serde_json::from_str(&raw).ok()?;
    manifest.version.filter(|v| !v.trim().is_empty())
}

/// Patches `spa_path` atomically by updating `index.html` and injecting `sourcetify/theme.css`,
/// `sourcetify/perf.css`, and `sourcetify/extensions.js`. Returns the resulting SHA-256 hex.
pub fn patch_spa(
    spa_path: &Path,
    theme_css: &str,
    perf_css: &str,
    extensions_js: &str,
) -> Result<String> {
    patch_spa_with_assets(spa_path, theme_css, perf_css, extensions_js, None)
}

/// Patches `spa_path` atomically with core Sourcetify assets plus an optional embedded
/// binary asset (e.g. `("sourcetify/custom-banner.png", bytes)`).
pub fn patch_spa_with_assets(
    spa_path: &Path,
    theme_css: &str,
    perf_css: &str,
    extensions_js: &str,
    extra_asset: Option<(&str, &[u8])>,
) -> Result<String> {
    let src_file = File::open(spa_path)?;
    let mut archive = ZipArchive::new(src_file).map_err(|err| {
        PatcherError::SpaError(format!("failed to open {}: {err}", spa_path.display()))
    })?;

    let tmp_path = spa_path.with_extension("spa.patch.tmp");
    let mut saw_index_html = false;

    {
        let out_file = File::create(&tmp_path)?;
        let mut writer = ZipWriter::new(out_file);

        for i in 0..archive.len() {
            let mut entry = archive
                .by_index(i)
                .map_err(|err| PatcherError::SpaError(err.to_string()))?;
            let name = entry.name().to_string();

            if name.to_ascii_lowercase().starts_with("sourcetify/") {
                continue;
            }

            if entry.is_dir() {
                let opts =
                    SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
                writer
                    .add_directory(&name, opts)
                    .map_err(|err| PatcherError::SpaError(err.to_string()))?;
                continue;
            }

            let method = match entry.compression() {
                CompressionMethod::Stored => CompressionMethod::Stored,
                _ => CompressionMethod::Deflated,
            };
            let opts = SimpleFileOptions::default().compression_method(method);

            if name.eq_ignore_ascii_case("index.html") {
                saw_index_html = true;
                let mut html = String::new();
                entry.read_to_string(&mut html).map_err(|err| {
                    PatcherError::SpaError(format!("invalid index.html UTF-8: {err}"))
                })?;
                let patched_html = patch_index_html(&html);
                writer
                    .start_file(&name, opts)
                    .map_err(|err| PatcherError::SpaError(err.to_string()))?;
                writer.write_all(patched_html.as_bytes())?;
            } else {
                let mut bytes = Vec::with_capacity(usize::try_from(entry.size()).unwrap_or(0));
                entry.read_to_end(&mut bytes)?;
                writer
                    .start_file(&name, opts)
                    .map_err(|err| PatcherError::SpaError(err.to_string()))?;
                writer.write_all(&bytes)?;
            }
        }

        if !saw_index_html {
            let _ = std::fs::remove_file(&tmp_path);
            return Err(PatcherError::SpaError(
                "xpui.spa archive does not contain index.html".into(),
            ));
        }

        let inject_opts =
            SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

        for (path_in_zip, content) in [
            ("sourcetify/theme.css", theme_css),
            ("sourcetify/perf.css", perf_css),
            ("sourcetify/extensions.js", extensions_js),
        ] {
            writer
                .start_file(path_in_zip, inject_opts)
                .map_err(|err| PatcherError::SpaError(err.to_string()))?;
            writer.write_all(content.as_bytes())?;
        }

        if let Some((asset_zip_path, asset_bytes)) = extra_asset {
            let bin_opts =
                SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
            writer
                .start_file(asset_zip_path, bin_opts)
                .map_err(|err| PatcherError::SpaError(err.to_string()))?;
            writer.write_all(asset_bytes)?;
        }

        let finished_file = writer
            .finish()
            .map_err(|err| PatcherError::SpaError(err.to_string()))?;
        finished_file.sync_all()?;
    }

    let sha256 = compute_file_sha256(&tmp_path)?;
    if spa_path.exists() {
        let _ = std::fs::remove_file(spa_path);
    }
    std::fs::rename(&tmp_path, spa_path)?;
    Ok(sha256)
}

/// Composes the combined `sourcetify/theme.css` payload, loads enabled community extensions from
/// `%LOCALAPPDATA%\Sourcetify\extensions\`, optionally embeds a custom banner image, and patches `spa_path`.
pub fn patch_spa_with_config(spa_path: &Path, config: &PatcherConfig) -> Result<String> {
    let user_plugins = if config.enabled_user_extensions.is_empty() {
        Vec::new()
    } else {
        default_user_extensions_dir()
            .and_then(|dir| load_enabled_user_extensions(&dir, &config.enabled_user_extensions))
            .unwrap_or_default()
    };
    patch_spa_with_config_and_plugins(spa_path, config, &user_plugins)
}

/// Variant of [`patch_spa_with_config`] accepting explicit [`UserExtensionInfo`] plugins.
pub fn patch_spa_with_config_and_plugins(
    spa_path: &Path,
    config: &PatcherConfig,
    user_plugins: &[UserExtensionInfo],
) -> Result<String> {
    let fetched_banner = config
        .profile_banner_url
        .as_deref()
        .and_then(fetch_custom_banner_image);

    let embedded_zip_rel = fetched_banner
        .as_ref()
        .map(|(ext, _)| format!("sourcetify/custom-banner.{ext}"));
    let embedded_web_path = embedded_zip_rel.as_deref().map(|rel| format!("/{rel}"));

    let mut theme_css = generate_theme_css(&config.theme_id, &config.custom_css);
    theme_css.push('\n');
    theme_css.push_str(&generate_customization_css_with_banner(
        config,
        embedded_web_path.as_deref(),
    ));
    theme_css.push_str(&generate_user_extensions_css(user_plugins));
    let perf_css = generate_perf_css(
        &config.enabled_extensions,
        &config.motion_profile,
        config.reduced_motion,
    );
    let extensions_js =
        generate_extensions_js_with_plugins(config, embedded_web_path.as_deref(), user_plugins);

    let extra_asset = match (&embedded_zip_rel, &fetched_banner) {
        (Some(path), Some((_, bytes))) => Some((path.as_str(), bytes.as_slice())),
        _ => None,
    };

    patch_spa_with_assets(spa_path, &theme_css, &perf_css, &extensions_js, extra_asset)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patch_index_html_uses_leading_slash_and_is_idempotent() {
        let stock = "<!doctype html><html><head><title>Spotify</title></head><body></body></html>";
        let once = patch_index_html(stock);
        assert!(once.contains(SOURCETIFY_START_MARKER));
        assert!(once.contains("href=\"/sourcetify/theme.css\""));
        assert!(once.contains("href=\"/sourcetify/perf.css\""));
        assert!(once.contains("src=\"/sourcetify/extensions.js\""));
        assert!(once.contains("</head>"));

        let twice = patch_index_html(&once);
        assert_eq!(once, twice);

        let stripped = strip_index_html(&twice);
        assert!(!stripped.contains(SOURCETIFY_START_MARKER));
        assert!(stripped.contains("<title>Spotify</title>"));
    }

    #[test]
    fn detects_image_magic_bytes_safely() {
        assert_eq!(
            detect_image_extension(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0x00]),
            Some("png")
        );
        assert_eq!(
            detect_image_extension(&[0xFF, 0xD8, 0xFF, 0xE0]),
            Some("jpg")
        );
        assert_eq!(detect_image_extension(b"GIF89a..."), Some("gif"));
        assert_eq!(
            detect_image_extension(b"RIFF\x00\x00\x00\x00WEBP"),
            Some("webp")
        );
        assert_eq!(detect_image_extension(b"<html>not an image</html>"), None);
    }
}
