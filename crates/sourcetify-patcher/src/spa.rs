use std::fs::File;
use std::io::{Read as _, Write as _};
use std::path::Path;

use serde::Deserialize;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::backup::compute_file_sha256;
use crate::catalog::{
    generate_customization_css, generate_extensions_js, generate_perf_css, generate_theme_css,
};
use crate::config::PatcherConfig;
use crate::{PatcherError, Result};

pub const SOURCETIFY_START_MARKER: &str = "<!-- sourcetify:start -->";
pub const SOURCETIFY_END_MARKER: &str = "<!-- sourcetify:end -->";

const INJECTED_FILES: [&str; 3] = [
    "sourcetify/theme.css",
    "sourcetify/perf.css",
    "sourcetify/extensions.js",
];

#[derive(Deserialize)]
struct SpaManifest {
    #[serde(default)]
    version: Option<String>,
}

/// Idempotently injects Sourcetify `<link>` and `<script>` tags into `index.html`
/// delimited by `<!-- sourcetify:start -->` and `<!-- sourcetify:end -->`.
#[must_use]
pub fn patch_index_html(html: &str) -> String {
    let cleaned = strip_index_html(html);
    let snippet = format!(
        "{SOURCETIFY_START_MARKER}\n\
         <link rel=\"stylesheet\" href=\"sourcetify/theme.css\" />\n\
         <link rel=\"stylesheet\" href=\"sourcetify/perf.css\" />\n\
         <script defer src=\"sourcetify/extensions.js\"></script>\n\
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

            if INJECTED_FILES
                .iter()
                .any(|injected| name.eq_ignore_ascii_case(injected))
            {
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

/// Composes the combined `sourcetify/theme.css` payload (`generate_theme_css` +
/// `generate_customization_css`) and patches `spa_path` using `config`.
pub fn patch_spa_with_config(spa_path: &Path, config: &PatcherConfig) -> Result<String> {
    let mut theme_css = generate_theme_css(&config.theme_id, &config.custom_css);
    theme_css.push('\n');
    theme_css.push_str(&generate_customization_css(config));
    let perf_css = generate_perf_css(
        &config.enabled_extensions,
        &config.motion_profile,
        config.reduced_motion,
    );
    let extensions_js = generate_extensions_js(config);
    patch_spa(spa_path, &theme_css, &perf_css, &extensions_js)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patch_index_html_is_idempotent() {
        let stock = "<!doctype html><html><head><title>Spotify</title></head><body></body></html>";
        let once = patch_index_html(stock);
        assert!(once.contains(SOURCETIFY_START_MARKER));
        assert!(once.contains("sourcetify/theme.css"));
        assert!(once.contains("</head>"));

        let twice = patch_index_html(&once);
        assert_eq!(once, twice);

        let stripped = strip_index_html(&twice);
        assert!(!stripped.contains(SOURCETIFY_START_MARKER));
        assert!(stripped.contains("<title>Spotify</title>"));
    }
}
