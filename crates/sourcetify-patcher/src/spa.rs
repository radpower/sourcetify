use std::fs::File;
use std::io::{Read as _, Write as _};
use std::path::Path;

use serde::Deserialize;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::backup::compute_file_sha256;
use crate::catalog::{
    embedded_font_asset, generate_customization_css, generate_extensions_js_with_plugins,
    generate_perf_css, generate_theme_css_with_custom, generate_user_extensions_css,
    generate_user_plugin_js,
};
use crate::config::PatcherConfig;
use crate::fs_util::{replace_file_atomic, unique_tmp_path};
use crate::user_ext::{
    UserExtensionInfo, audit_user_extension, default_user_extensions_dir,
    load_enabled_user_extensions,
};
use crate::{PatcherError, Result};

pub const SOURCETIFY_START_MARKER: &str = "<!-- sourcetify:start -->";
pub const SOURCETIFY_END_MARKER: &str = "<!-- sourcetify:end -->";

#[derive(Deserialize)]
struct SpaManifest {
    #[serde(default)]
    version: Option<String>,
}

/// Idempotently injects root-relative `/sourcetify/*` `<link>` and `<script>` tags into
/// `index.html` delimited by `<!-- sourcetify:start -->` and `<!-- sourcetify:end -->`.
#[must_use]
pub fn patch_index_html(html: &str) -> String {
    patch_index_html_with_plugins(html, &[])
}

/// Variant of [`patch_index_html`] that also emits isolated `<script defer>` tags for each
/// community plugin under `/sourcetify/plugins/<id>.js`.
#[must_use]
pub fn patch_index_html_with_plugins(html: &str, plugin_ids: &[String]) -> String {
    let cleaned = strip_index_html(html);
    let mut plugin_tags = String::new();
    for id in plugin_ids {
        plugin_tags.push_str(&format!(
            "<script defer src=\"/sourcetify/plugins/{id}.js\"></script>\n"
        ));
    }
    let snippet = format!(
        "{SOURCETIFY_START_MARKER}\n\
         <link rel=\"stylesheet\" href=\"/sourcetify/theme.css\" />\n\
         <link rel=\"stylesheet\" href=\"/sourcetify/perf.css\" />\n\
         <script defer src=\"/sourcetify/extensions.js\"></script>\n\
         {plugin_tags}\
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
/// binary asset.
pub fn patch_spa_with_assets(
    spa_path: &Path,
    theme_css: &str,
    perf_css: &str,
    extensions_js: &str,
    extra_asset: Option<(&str, &[u8])>,
) -> Result<String> {
    let mut extras = Vec::new();
    if let Some((path, bytes)) = extra_asset {
        extras.push((path.to_string(), bytes.to_vec()));
    }
    patch_spa_with_extras(spa_path, theme_css, perf_css, extensions_js, &extras, &[])
}

pub(crate) fn patch_spa_with_extras(
    spa_path: &Path,
    theme_css: &str,
    perf_css: &str,
    extensions_js: &str,
    extra_assets: &[(String, Vec<u8>)],
    plugin_scripts: &[(String, String)],
) -> Result<String> {
    let src_file = File::open(spa_path)?;
    let mut archive = ZipArchive::new(src_file).map_err(|err| {
        PatcherError::SpaError(format!("failed to open {}: {err}", spa_path.display()))
    })?;

    let tmp_path = unique_tmp_path(spa_path, "spa");
    let plugin_ids: Vec<String> = plugin_scripts.iter().map(|(id, _)| id.clone()).collect();

    let build_res = (|| -> Result<String> {
        let mut saw_index_html = false;
        let out_file = File::create(&tmp_path)?;
        let mut writer = ZipWriter::new(out_file);

        for i in 0..archive.len() {
            let mut entry = archive
                .by_index(i)
                .map_err(|err| PatcherError::SpaError(err.to_string()))?;
            let name = entry.name().to_string();

            // Strips all previous sourcetify/* entries (including stale custom-banner.* assets).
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
                let patched_html = patch_index_html_with_plugins(&html, &plugin_ids);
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

        for (id, js_content) in plugin_scripts {
            let zip_path = format!("sourcetify/plugins/{id}.js");
            writer
                .start_file(&zip_path, inject_opts)
                .map_err(|err| PatcherError::SpaError(err.to_string()))?;
            writer.write_all(js_content.as_bytes())?;
        }

        let bin_opts = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        for (asset_zip_path, asset_bytes) in extra_assets {
            writer
                .start_file(asset_zip_path, bin_opts)
                .map_err(|err| PatcherError::SpaError(err.to_string()))?;
            writer.write_all(asset_bytes)?;
        }

        let finished_file = writer
            .finish()
            .map_err(|err| PatcherError::SpaError(err.to_string()))?;
        finished_file.sync_all()?;

        compute_file_sha256(&tmp_path)
    })();

    let sha256 = match build_res {
        Ok(sha) => sha,
        Err(err) => {
            let _ = std::fs::remove_file(&tmp_path);
            return Err(err);
        }
    };

    replace_file_atomic(&tmp_path, spa_path)?;
    Ok(sha256)
}

/// Composes `sourcetify/theme.css`, loads enabled community extensions from
/// `%LOCALAPPDATA%\Sourcetify\extensions\`, and patches `spa_path`.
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
    let (sha, _) = patch_spa_with_config_and_plugins_ex(spa_path, config, user_plugins)?;
    Ok(sha)
}

pub(crate) fn patch_spa_with_config_and_plugins_ex(
    spa_path: &Path,
    config: &PatcherConfig,
    user_plugins: &[UserExtensionInfo],
) -> Result<(String, Vec<String>)> {
    let mut warnings = Vec::new();
    for plugin in user_plugins {
        for diag in audit_user_extension(plugin) {
            if diag.severity == "warning" || diag.severity == "error" {
                warnings.push(format!("[{}] {}", plugin.name, diag.message));
            }
        }
    }

    let mut theme_css = generate_theme_css_with_custom(
        &config.theme_id,
        config.custom_theme.as_ref(),
        &config.custom_css,
    );
    theme_css.push('\n');
    theme_css.push_str(&generate_customization_css(config));
    theme_css.push_str(&generate_user_extensions_css(user_plugins));
    let perf_css = generate_perf_css(
        &config.enabled_extensions,
        &config.motion_profile,
        config.reduced_motion,
    );
    let extensions_js = generate_extensions_js_with_plugins(config, user_plugins);

    let plugin_scripts: Vec<(String, String)> = user_plugins
        .iter()
        .filter(|p| !p.js_code.trim().is_empty())
        .map(|p| (p.id.clone(), generate_user_plugin_js(p)))
        .collect();

    let mut extra_assets = Vec::new();
    if let Some((font_zip_path, font_bytes)) = embedded_font_asset(&config.font_family) {
        extra_assets.push((font_zip_path.to_string(), font_bytes.to_vec()));
    }

    let sha = patch_spa_with_extras(
        spa_path,
        &theme_css,
        &perf_css,
        &extensions_js,
        &extra_assets,
        &plugin_scripts,
    )?;
    Ok((sha, warnings))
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
}
