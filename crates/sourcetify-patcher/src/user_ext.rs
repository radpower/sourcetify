use std::collections::HashMap;
use std::io::{Cursor, Read as _};
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use zip::ZipArchive;

use crate::config::sourcetify_data_dir;
use crate::fs_util::{replace_file_atomic, unique_tmp_path};
use crate::{PatcherError, Result};

/// Maximum permitted size for a single plugin `.js` or `.css` file (512 KiB).
pub const MAX_PLUGIN_FILE_BYTES: usize = 512 * 1024;

/// Maximum permitted total uncompressed payload when importing a `.zip` plugin bundle (2 MiB).
pub const MAX_ZIP_EXTRACTED_BYTES: usize = 2 * 1024 * 1024;

fn default_version() -> String {
    String::from("1.0.0")
}

fn default_author() -> String {
    String::from("Community")
}

fn default_category() -> String {
    String::from("Community")
}

fn default_entry_js() -> Option<String> {
    Some(String::from("index.js"))
}

fn default_entry_css() -> Option<String> {
    Some(String::from("style.css"))
}

/// On-disk `manifest.json` schema for a Sourcetify community extension.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserExtensionManifest {
    pub id: String,
    pub name: String,
    #[serde(default = "default_version")]
    pub version: String,
    #[serde(default = "default_author")]
    pub author: String,
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_category")]
    pub category: String,
    #[serde(default = "default_entry_js")]
    pub entry_js: Option<String>,
    #[serde(default = "default_entry_css")]
    pub entry_css: Option<String>,
}

/// Loaded community extension metadata and source code returned over IPC and injected at patch time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserExtensionInfo {
    pub id: String,
    pub name: String,
    pub version: String,
    pub author: String,
    pub description: String,
    pub category: String,
    pub js_code: String,
    pub css_code: String,
    pub folder_path: String,
}

/// Input payload used to create or update a community extension in `%LOCALAPPDATA%\Sourcetify\extensions\`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SaveUserExtensionInput {
    pub id: String,
    pub name: String,
    #[serde(default = "default_version")]
    pub version: String,
    #[serde(default = "default_author")]
    pub author: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub js_code: String,
    #[serde(default)]
    pub css_code: String,
}

/// Returns `%LOCALAPPDATA%\Sourcetify\extensions`.
pub fn default_user_extensions_dir() -> Result<PathBuf> {
    Ok(sourcetify_data_dir()?.join("extensions"))
}

/// Validates that a community extension ID is strict lowercase kebab-case (`[a-z0-9-]`,
/// length `2..=48`, starting and ending with ASCII alphanumeric, no traversal sequences).
pub fn validate_extension_id(id: &str) -> Result<()> {
    let bytes = id.as_bytes();
    if !(2..=48).contains(&bytes.len()) {
        return Err(PatcherError::ConfigError(format!(
            "invalid extension id '{id}': length must be 2..=48 characters"
        )));
    }
    if id.contains("..") || id.contains('/') || id.contains('\\') {
        return Err(PatcherError::ConfigError(format!(
            "invalid extension id '{id}': path separators and '..' are forbidden"
        )));
    }
    let valid_char = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
    let is_alnum = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit();
    if !is_alnum(bytes[0])
        || !is_alnum(bytes[bytes.len() - 1])
        || !bytes.iter().copied().all(valid_char)
    {
        return Err(PatcherError::ConfigError(format!(
            "invalid extension id '{id}': must use lowercase [a-z0-9-] and start/end with alphanumeric"
        )));
    }
    Ok(())
}

/// Resolves a relative entry file inside `dir`, rejecting absolute paths, backslashes, `..`,
/// and files exceeding [`MAX_PLUGIN_FILE_BYTES`].
pub fn resolve_safe_entry(dir: &Path, rel: &str) -> Result<PathBuf> {
    let trimmed = rel.trim();
    if trimmed.is_empty() || trimmed.contains('\\') || trimmed.starts_with('/') {
        return Err(PatcherError::ConfigError(format!(
            "unsafe plugin entry path '{rel}'"
        )));
    }
    let rel_path = Path::new(trimmed);
    if rel_path.is_absolute() {
        return Err(PatcherError::ConfigError(format!(
            "plugin entry path '{rel}' must be relative"
        )));
    }
    for comp in rel_path.components() {
        match comp {
            Component::Normal(_) | Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(PatcherError::ConfigError(format!(
                    "unsafe path traversal component in plugin entry '{rel}'"
                )));
            }
        }
    }
    let resolved = dir.join(rel_path);
    if resolved.exists() {
        let meta = std::fs::metadata(&resolved)?;
        if meta.len() > MAX_PLUGIN_FILE_BYTES as u64 {
            return Err(PatcherError::ConfigError(format!(
                "plugin file '{}' exceeds maximum size of {MAX_PLUGIN_FILE_BYTES} bytes",
                resolved.display()
            )));
        }
    }
    Ok(resolved)
}

fn read_safe_entry_if_present(dir: &Path, rel: Option<&str>) -> Result<String> {
    let Some(rel_str) = rel.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(String::new());
    };
    let path = resolve_safe_entry(dir, rel_str)?;
    if !path.is_file() {
        return Ok(String::new());
    }
    let meta = std::fs::metadata(&path)?;
    if meta.len() > MAX_PLUGIN_FILE_BYTES as u64 {
        return Err(PatcherError::ConfigError(format!(
            "plugin file '{}' exceeds {MAX_PLUGIN_FILE_BYTES} byte limit",
            path.display()
        )));
    }
    Ok(std::fs::read_to_string(path)?)
}

fn write_atomic_text(path: &Path, content: &str) -> Result<()> {
    if content.len() > MAX_PLUGIN_FILE_BYTES {
        return Err(PatcherError::ConfigError(format!(
            "plugin file '{}' exceeds {MAX_PLUGIN_FILE_BYTES} byte limit",
            path.display()
        )));
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = unique_tmp_path(path, "plugin");
    if let Err(err) = std::fs::write(&tmp, content.as_bytes()) {
        let _ = std::fs::remove_file(&tmp);
        return Err(err.into());
    }
    replace_file_atomic(&tmp, path)?;
    Ok(())
}

fn slugify_id(raw: &str) -> Result<String> {
    let mut slug = String::with_capacity(raw.len().min(48));
    let mut prev_dash = false;
    for ch in raw.chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_lowercase() || lower.is_ascii_digit() {
            slug.push(lower);
            prev_dash = false;
        } else if !prev_dash && !slug.is_empty() {
            slug.push('-');
            prev_dash = true;
        }
        if slug.len() >= 48 {
            break;
        }
    }
    let trimmed = slug.trim_matches('-').to_string();
    validate_extension_id(&trimmed)?;
    Ok(trimmed)
}

#[derive(Default)]
struct JsHeaderMeta {
    id: Option<String>,
    name: Option<String>,
    version: Option<String>,
    author: Option<String>,
    description: Option<String>,
}

fn parse_header_tag<'a>(tag_line: &'a str, tag: &str) -> Option<&'a str> {
    let rest = tag_line.strip_prefix(tag)?;
    let first = rest.chars().next()?;
    if !first.is_whitespace() {
        return None;
    }
    let val = rest.trim();
    (!val.is_empty()).then_some(val)
}

fn parse_js_header_comments(js: &str) -> JsHeaderMeta {
    let mut meta = JsHeaderMeta::default();
    for line in js.lines().take(32) {
        let trimmed = line.trim();
        let rest = trimmed
            .strip_prefix("//")
            .or_else(|| trimmed.strip_prefix('*'))
            .map(str::trim);
        let Some(tag_line) = rest else {
            continue;
        };
        if let Some(val) = parse_header_tag(tag_line, "@id") {
            meta.id = Some(val.to_string());
        } else if let Some(val) = parse_header_tag(tag_line, "@name") {
            meta.name = Some(val.to_string());
        } else if let Some(val) = parse_header_tag(tag_line, "@version") {
            meta.version = Some(val.to_string());
        } else if let Some(val) = parse_header_tag(tag_line, "@author") {
            meta.author = Some(val.to_string());
        } else if let Some(val) = parse_header_tag(tag_line, "@description") {
            meta.description = Some(val.to_string());
        }
    }
    meta
}

fn load_dir_extension(ext_dir: &Path) -> Result<Option<UserExtensionInfo>> {
    let manifest_path = ext_dir.join("manifest.json");
    if manifest_path.is_file() {
        let raw = std::fs::read_to_string(&manifest_path)?;
        let manifest: UserExtensionManifest = serde_json::from_str(&raw).map_err(|err| {
            PatcherError::ConfigError(format!("invalid {}: {err}", manifest_path.display()))
        })?;
        validate_extension_id(&manifest.id)?;
        let js_code = read_safe_entry_if_present(ext_dir, manifest.entry_js.as_deref())?;
        let css_code = read_safe_entry_if_present(ext_dir, manifest.entry_css.as_deref())?;
        return Ok(Some(UserExtensionInfo {
            id: manifest.id,
            name: manifest.name,
            version: manifest.version,
            author: manifest.author,
            description: manifest.description,
            category: manifest.category,
            js_code,
            css_code,
            folder_path: ext_dir.to_string_lossy().to_string(),
        }));
    }

    // Fallback: directory with index.js and valid kebab-case directory name.
    let index_js = ext_dir.join("index.js");
    if index_js.is_file()
        && let Some(dir_name) = ext_dir.file_name().and_then(|n| n.to_str())
        && validate_extension_id(dir_name).is_ok()
    {
        let js_code = read_safe_entry_if_present(ext_dir, Some("index.js"))?;
        let css_code = read_safe_entry_if_present(ext_dir, Some("style.css"))?;
        let header = parse_js_header_comments(&js_code);
        return Ok(Some(UserExtensionInfo {
            id: dir_name.to_string(),
            name: header.name.unwrap_or_else(|| dir_name.to_string()),
            version: header.version.unwrap_or_else(default_version),
            author: header.author.unwrap_or_else(default_author),
            description: header.description.unwrap_or_default(),
            category: default_category(),
            js_code,
            css_code,
            folder_path: ext_dir.to_string_lossy().to_string(),
        }));
    }

    Ok(None)
}

fn load_standalone_js_extension(path: &Path) -> Result<UserExtensionInfo> {
    let meta = std::fs::metadata(path)?;
    if meta.len() > MAX_PLUGIN_FILE_BYTES as u64 {
        return Err(PatcherError::ConfigError(format!(
            "plugin file '{}' exceeds {MAX_PLUGIN_FILE_BYTES} byte limit",
            path.display()
        )));
    }
    let js_code = std::fs::read_to_string(path)?;
    let header = parse_js_header_comments(&js_code);
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("plugin");
    let id = match header.id {
        Some(ref raw_id) => {
            validate_extension_id(raw_id)?;
            raw_id.clone()
        }
        None => slugify_id(stem)?,
    };
    Ok(UserExtensionInfo {
        id,
        name: header.name.unwrap_or_else(|| stem.to_string()),
        version: header.version.unwrap_or_else(default_version),
        author: header.author.unwrap_or_else(default_author),
        description: header.description.unwrap_or_default(),
        category: default_category(),
        js_code,
        css_code: String::new(),
        folder_path: path.to_string_lossy().to_string(),
    })
}

/// Scans `dir` for community extensions (`<dir>/<id>/manifest.json` or standalone `*.js` files),
/// skipping individual malformed entries, deduplicating by ID (preferring directory extensions),
/// and returning them sorted by name.
pub fn list_user_extensions(dir: &Path) -> Result<Vec<UserExtensionInfo>> {
    if !dir.is_dir() {
        return Ok(Vec::new());
    }

    // Track whether the stored extension came from a directory (`true`) so directories
    // take precedence over standalone `.js` files with the same ID.
    let mut by_id: HashMap<String, (bool, UserExtensionInfo)> = HashMap::new();
    for entry in std::fs::read_dir(dir)? {
        let Ok(entry) = entry else {
            continue;
        };
        let path = entry.path();
        if path.is_dir() {
            if let Ok(Some(info)) = load_dir_extension(&path) {
                by_id.insert(info.id.clone(), (true, info));
            }
        } else if path.is_file()
            && path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("js"))
            && let Ok(info) = load_standalone_js_extension(&path)
        {
            by_id.entry(info.id.clone()).or_insert((false, info));
        }
    }

    let mut out: Vec<UserExtensionInfo> = by_id.into_values().map(|(_, info)| info).collect();
    out.sort_by(|a, b| {
        a.name
            .to_ascii_lowercase()
            .cmp(&b.name.to_ascii_lowercase())
            .then_with(|| a.id.cmp(&b.id))
    });
    Ok(out)
}

fn save_user_extension_with_category(
    dir: &Path,
    input: &SaveUserExtensionInput,
    category: &str,
) -> Result<UserExtensionInfo> {
    validate_extension_id(&input.id)?;
    let trimmed_name = input.name.trim();
    if trimmed_name.is_empty() {
        return Err(PatcherError::ConfigError(
            "extension name cannot be empty".into(),
        ));
    }
    if input.js_code.len() > MAX_PLUGIN_FILE_BYTES || input.css_code.len() > MAX_PLUGIN_FILE_BYTES {
        return Err(PatcherError::ConfigError(format!(
            "extension source exceeds {MAX_PLUGIN_FILE_BYTES} byte limit"
        )));
    }

    let ext_dir = dir.join(&input.id);
    std::fs::create_dir_all(&ext_dir)?;

    let has_css = !input.css_code.trim().is_empty();
    let version = if input.version.trim().is_empty() {
        default_version()
    } else {
        input.version.trim().to_string()
    };
    let author = if input.author.trim().is_empty() {
        default_author()
    } else {
        input.author.trim().to_string()
    };
    let cat = if category.trim().is_empty() {
        default_category()
    } else {
        category.trim().to_string()
    };

    let manifest = UserExtensionManifest {
        id: input.id.clone(),
        name: trimmed_name.to_string(),
        version: version.clone(),
        author: author.clone(),
        description: input.description.trim().to_string(),
        category: cat.clone(),
        entry_js: Some(String::from("index.js")),
        entry_css: has_css.then(|| String::from("style.css")),
    };

    let manifest_json = serde_json::to_string_pretty(&manifest).map_err(|err| {
        PatcherError::ConfigError(format!("failed to serialize plugin manifest: {err}"))
    })?;
    write_atomic_text(&ext_dir.join("manifest.json"), &manifest_json)?;
    write_atomic_text(&ext_dir.join("index.js"), &input.js_code)?;

    let css_path = ext_dir.join("style.css");
    if has_css {
        write_atomic_text(&css_path, &input.css_code)?;
    } else if css_path.exists() {
        let _ = std::fs::remove_file(&css_path);
    }

    Ok(UserExtensionInfo {
        id: manifest.id,
        name: manifest.name,
        version,
        author,
        description: manifest.description,
        category: cat,
        js_code: input.js_code.clone(),
        css_code: if has_css {
            input.css_code.clone()
        } else {
            String::new()
        },
        folder_path: ext_dir.to_string_lossy().to_string(),
    })
}

/// Atomically writes `manifest.json`, `index.js`, and optional `style.css` under `<dir>/<id>/`.
pub fn save_user_extension(
    dir: &Path,
    input: &SaveUserExtensionInput,
) -> Result<UserExtensionInfo> {
    save_user_extension_with_category(dir, input, "Community")
}

fn validate_zip_entry_rel_path(name: &str) -> Result<String> {
    if name.contains('\\') || name.starts_with('/') {
        return Err(PatcherError::ConfigError(format!(
            "unsafe zip entry path '{name}'"
        )));
    }
    let rel = Path::new(name);
    if rel.is_absolute() {
        return Err(PatcherError::ConfigError(format!(
            "zip entry '{name}' must be relative"
        )));
    }
    let mut parts = Vec::new();
    for comp in rel.components() {
        match comp {
            Component::Normal(seg) => parts.push(seg.to_string_lossy().to_string()),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(PatcherError::ConfigError(format!(
                    "zip-slip path traversal rejected in '{name}'"
                )));
            }
        }
    }
    Ok(parts.join("/"))
}

fn read_zip_entry_utf8_bounded(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    index: usize,
    total_read: &mut usize,
) -> Result<String> {
    let mut entry = archive
        .by_index(index)
        .map_err(|err| PatcherError::SpaError(err.to_string()))?;
    if entry.size() > MAX_PLUGIN_FILE_BYTES as u64 {
        return Err(PatcherError::ConfigError(format!(
            "zip entry '{}' exceeds {MAX_PLUGIN_FILE_BYTES} byte file limit",
            entry.name()
        )));
    }
    let mut buf = Vec::new();
    let mut limited = entry.by_ref().take((MAX_PLUGIN_FILE_BYTES + 1) as u64);
    limited.read_to_end(&mut buf)?;
    if buf.len() > MAX_PLUGIN_FILE_BYTES {
        return Err(PatcherError::ConfigError(format!(
            "zip entry exceeds {MAX_PLUGIN_FILE_BYTES} byte file limit"
        )));
    }
    *total_read = total_read.saturating_add(buf.len());
    if *total_read > MAX_ZIP_EXTRACTED_BYTES {
        return Err(PatcherError::ConfigError(format!(
            "zip bundle exceeds {MAX_ZIP_EXTRACTED_BYTES} byte extracted limit"
        )));
    }
    String::from_utf8(buf)
        .map_err(|err| PatcherError::ConfigError(format!("plugin file is not valid UTF-8: {err}")))
}

/// Imports a community extension from either a standalone `.js` file (supporting `// @name`,
/// `// @author`, `// @version`, `// @description`, `// @id` header comments) or a `.zip` bundle
/// containing `manifest.json` (with zip-slip and 2 MiB extraction guards).
pub fn import_user_extension_bytes(
    dir: &Path,
    file_name: &str,
    bytes: &[u8],
) -> Result<UserExtensionInfo> {
    let trimmed_name = file_name.trim();
    let lower = trimmed_name.to_ascii_lowercase();

    if lower.ends_with(".js") {
        if bytes.len() > MAX_PLUGIN_FILE_BYTES {
            return Err(PatcherError::ConfigError(format!(
                "imported .js plugin exceeds {MAX_PLUGIN_FILE_BYTES} byte limit"
            )));
        }
        let js_code = std::str::from_utf8(bytes)
            .map_err(|err| PatcherError::ConfigError(format!("plugin .js must be UTF-8: {err}")))?
            .to_string();
        let header = parse_js_header_comments(&js_code);
        let stem = Path::new(trimmed_name)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("plugin");
        let id = match header.id {
            Some(ref raw_id) => {
                validate_extension_id(raw_id)?;
                raw_id.clone()
            }
            None => slugify_id(stem)?,
        };
        let input = SaveUserExtensionInput {
            id: id.clone(),
            name: header.name.unwrap_or_else(|| stem.to_string()),
            version: header.version.unwrap_or_else(default_version),
            author: header.author.unwrap_or_else(default_author),
            description: header.description.unwrap_or_default(),
            js_code,
            css_code: String::new(),
        };
        return save_user_extension(dir, &input);
    }

    if lower.ends_with(".zip") {
        if bytes.len() > MAX_ZIP_EXTRACTED_BYTES {
            return Err(PatcherError::ConfigError(format!(
                "imported .zip exceeds {MAX_ZIP_EXTRACTED_BYTES} byte limit"
            )));
        }
        let mut archive = ZipArchive::new(Cursor::new(bytes))
            .map_err(|err| PatcherError::ConfigError(format!("invalid plugin zip: {err}")))?;

        let mut normalized_names = Vec::with_capacity(archive.len());
        let mut declared_total = 0_u64;
        let mut manifest_idx: Option<(usize, String)> = None;

        for i in 0..archive.len() {
            let entry = archive
                .by_index(i)
                .map_err(|err| PatcherError::ConfigError(err.to_string()))?;
            let clean = validate_zip_entry_rel_path(entry.name())?;
            declared_total = declared_total.saturating_add(entry.size());
            if declared_total > MAX_ZIP_EXTRACTED_BYTES as u64 {
                return Err(PatcherError::ConfigError(format!(
                    "zip declared uncompressed size exceeds {MAX_ZIP_EXTRACTED_BYTES} byte limit"
                )));
            }
            if !entry.is_dir()
                && !clean.to_ascii_lowercase().starts_with("__macosx/")
                && (clean == "manifest.json" || clean.ends_with("/manifest.json"))
            {
                let prefix = clean
                    .strip_suffix("manifest.json")
                    .unwrap_or("")
                    .to_string();
                if manifest_idx
                    .as_ref()
                    .is_none_or(|(_, p)| prefix.len() < p.len())
                {
                    manifest_idx = Some((i, prefix));
                }
            }
            normalized_names.push(clean);
        }

        let (m_idx, prefix) = manifest_idx.ok_or_else(|| {
            PatcherError::ConfigError("plugin zip archive does not contain manifest.json".into())
        })?;

        let mut total_read = 0_usize;
        let manifest_raw = read_zip_entry_utf8_bounded(&mut archive, m_idx, &mut total_read)?;
        let manifest: UserExtensionManifest = serde_json::from_str(&manifest_raw)
            .map_err(|err| PatcherError::ConfigError(format!("invalid manifest.json: {err}")))?;
        validate_extension_id(&manifest.id)?;

        let mut read_rel_from_zip = |rel: Option<&str>| -> Result<String> {
            let Some(rel_str) = rel.map(str::trim).filter(|s| !s.is_empty()) else {
                return Ok(String::new());
            };
            let clean_rel = validate_zip_entry_rel_path(rel_str)?;
            if clean_rel.is_empty() {
                return Ok(String::new());
            }
            let target = format!("{prefix}{clean_rel}");
            if let Some(idx) = normalized_names.iter().position(|n| n == &target) {
                read_zip_entry_utf8_bounded(&mut archive, idx, &mut total_read)
            } else {
                Ok(String::new())
            }
        };

        let js_code = read_rel_from_zip(manifest.entry_js.as_deref())?;
        let css_code = read_rel_from_zip(manifest.entry_css.as_deref())?;
        if js_code.trim().is_empty() && css_code.trim().is_empty() {
            return Err(PatcherError::ConfigError(
                "plugin zip archive contains no matching JS or CSS entry files".into(),
            ));
        }

        let input = SaveUserExtensionInput {
            id: manifest.id,
            name: manifest.name,
            version: manifest.version,
            author: manifest.author,
            description: manifest.description,
            js_code,
            css_code,
        };
        return save_user_extension_with_category(dir, &input, &manifest.category);
    }

    Err(PatcherError::ConfigError(format!(
        "unsupported plugin file '{file_name}'; expected .js or .zip"
    )))
}

/// Deletes a community extension directory (or matching standalone `.js`) inside `dir` after validating `id`.
pub fn delete_user_extension(dir: &Path, id: &str) -> Result<()> {
    validate_extension_id(id)?;
    let ext_dir = dir.join(id);
    if ext_dir.is_dir() {
        std::fs::remove_dir_all(&ext_dir)?;
    }
    let standalone = dir.join(format!("{id}.js"));
    if standalone.is_file() {
        std::fs::remove_file(&standalone)?;
    }
    if dir.is_dir() {
        for entry in std::fs::read_dir(dir)? {
            let Ok(entry) = entry else {
                continue;
            };
            let path = entry.path();
            if path.is_file()
                && path
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("js"))
                && let Ok(info) = load_standalone_js_extension(&path)
                && info.id == id
            {
                let _ = std::fs::remove_file(&path);
            }
        }
    }
    Ok(())
}

/// Diagnostic finding emitted by the Plugin Conflict Guard static analyzer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginDiagnostic {
    pub severity: String,
    pub code: String,
    pub message: String,
}

/// Statically inspects a community extension's CSS and JS (including CSS inside template literals)
/// for overly broad selectors or aggressive runtime patterns that break Spotify's layout.
#[must_use]
pub fn audit_user_extension(ext: &UserExtensionInfo) -> Vec<PluginDiagnostic> {
    let mut diagnostics = Vec::new();
    let combined = format!("{}\n{}", ext.css_code, ext.js_code);
    let lower = combined.to_ascii_lowercase();

    if lower.contains("[data-testid*=\"ad\"]") || lower.contains("[data-testid*='ad']") {
        diagnostics.push(PluginDiagnostic {
            severity: String::from("warning"),
            code: String::from("broad-ad-selector"),
            message: String::from(
                "Uses [data-testid*=\"ad\"], which also matches entity-header, tracklist-header, and date-added and hides Spotify playlists/profiles.",
            ),
        });
    }

    if lower.contains("[class*=\"header\"]") || lower.contains("[class*='header']") {
        let hides = lower.contains("display: none") || lower.contains("display:none");
        if hides {
            diagnostics.push(PluginDiagnostic {
                severity: String::from("warning"),
                code: String::from("broad-header-hide"),
                message: String::from(
                    "Combines [class*=\"header\"] with display:none, which can collapse Spotify navigation or playlist headers.",
                ),
            });
        }
    }

    let compact: String = lower.chars().filter(|c| !c.is_ascii_whitespace()).collect();
    if compact.contains("body{display:none") || compact.contains("*{display:none") {
        diagnostics.push(PluginDiagnostic {
            severity: String::from("error"),
            code: String::from("blanket-hide"),
            message: String::from(
                "Contains a blanket body/* display:none rule that can render Spotify completely blank.",
            ),
        });
    }

    if lower.contains("document.write(") {
        diagnostics.push(PluginDiagnostic {
            severity: String::from("warning"),
            code: String::from("document-write"),
            message: String::from(
                "Calls document.write(), which can wipe Spotify's DOM after load.",
            ),
        });
    }

    // Detect setInterval(..., N) where N < 50ms.
    let mut rest = lower.as_str();
    while let Some(idx) = rest.find("setinterval(") {
        let after = &rest[idx + "setinterval(".len()..];
        let window = &after[..after.len().min(600)];
        if let Some(comma_pos) = window.rfind(',') {
            let num_part = window[comma_pos + 1..].trim_start();
            let digits: String = num_part.chars().take_while(char::is_ascii_digit).collect();
            if let Ok(ms) = digits.parse::<u32>()
                && ms < 50
            {
                diagnostics.push(PluginDiagnostic {
                    severity: String::from("warning"),
                    code: String::from("tight-interval"),
                    message: format!(
                        "Uses a very tight setInterval ({ms}ms) that may increase CPU usage and cause UI stutter."
                    ),
                });
                break;
            }
        }
        rest = after;
    }

    diagnostics
}

/// Loads only the community extensions whose IDs appear in `enabled_ids`.
pub fn load_enabled_user_extensions(
    dir: &Path,
    enabled_ids: &[String],
) -> Result<Vec<UserExtensionInfo>> {
    if enabled_ids.is_empty() {
        return Ok(Vec::new());
    }
    let all = list_user_extensions(dir)?;
    Ok(all
        .into_iter()
        .filter(|ext| enabled_ids.iter().any(|id| id == &ext.id))
        .collect())
}

#[cfg(test)]
mod tests {
    use std::io::Write as _;

    use zip::write::SimpleFileOptions;
    use zip::{CompressionMethod, ZipWriter};

    use super::*;

    #[test]
    fn validates_ids_and_rejects_path_traversal() {
        for ok in ["ab", "my-plugin-1", "now-playing-toast", "z9"] {
            assert!(validate_extension_id(ok).is_ok(), "should accept {ok:?}");
        }
        for bad in [
            "",
            "a",
            "-leading",
            "trailing-",
            "UpperCase",
            "under_score",
            "../escape",
            "foo/bar",
            "foo\\bar",
            "has space",
        ] {
            assert!(validate_extension_id(bad).is_err(), "should reject {bad:?}");
        }

        let dir = tempfile::tempdir().expect("tempdir");
        assert!(resolve_safe_entry(dir.path(), "../secret.txt").is_err());
        assert!(resolve_safe_entry(dir.path(), "/etc/passwd").is_err());
        assert!(resolve_safe_entry(dir.path(), "sub\\file.js").is_err());
        assert!(resolve_safe_entry(dir.path(), "index.js").is_ok());
    }

    #[test]
    fn saves_lists_loads_and_deletes_user_extensions() {
        let dir = tempfile::tempdir().expect("tempdir");
        let input = SaveUserExtensionInput {
            id: "np-toast".into(),
            name: "Now Playing Toast".into(),
            version: "1.2.0".into(),
            author: "radpower".into(),
            description: "Shows toast on track change".into(),
            js_code: "Sourcetify.showToast('Ready');".into(),
            css_code: ".sourcetify-toast { opacity: 0.95; }".into(),
        };

        let saved = save_user_extension(dir.path(), &input).expect("save plugin");
        assert_eq!(saved.id, "np-toast");

        let listed = list_user_extensions(dir.path()).expect("list plugins");
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].name, "Now Playing Toast");
        assert_eq!(listed[0].css_code, input.css_code);

        let enabled =
            load_enabled_user_extensions(dir.path(), &[String::from("np-toast")]).expect("load");
        assert_eq!(enabled.len(), 1);
        let disabled =
            load_enabled_user_extensions(dir.path(), &[String::from("other")]).expect("load none");
        assert!(disabled.is_empty());

        delete_user_extension(dir.path(), "np-toast").expect("delete plugin");
        assert!(list_user_extensions(dir.path()).expect("empty").is_empty());
    }

    #[test]
    fn imports_js_header_comments_and_zip_and_rejects_zip_slip() {
        let dir = tempfile::tempdir().expect("tempdir");

        // 1. Standalone .js import with header metadata
        let js_payload = b"// @name Cool Lyrics Pill\n// @version 0.9.1\n// @author Alice\n// @description Adds a pill\nSourcetify.showToast('Hi');\n";
        let imported_js =
            import_user_extension_bytes(dir.path(), "cool_lyrics_pill.js", js_payload)
                .expect("import js");
        assert_eq!(imported_js.id, "cool-lyrics-pill");
        assert_eq!(imported_js.name, "Cool Lyrics Pill");
        assert_eq!(imported_js.version, "0.9.1");
        assert_eq!(imported_js.author, "Alice");
        assert_eq!(imported_js.description, "Adds a pill");

        // 2. Clean .zip import nested under top-level folder
        let mut zip_buf = Cursor::new(Vec::new());
        {
            let mut w = ZipWriter::new(&mut zip_buf);
            let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
            w.start_file("my-bundle/manifest.json", opts)
                .expect("manifest");
            w.write_all(
                br#"{"id":"zip-badge","name":"Zip Badge","version":"2.0.0","author":"Bob","description":"From zip"}"#,
            )
            .expect("write manifest");
            w.start_file("my-bundle/index.js", opts).expect("js");
            w.write_all(
                b"Sourcetify.addPlayerWidget('zip-badge', document.createElement('span'));",
            )
            .expect("write js");
            w.start_file("my-bundle/style.css", opts).expect("css");
            w.write_all(b".zip-badge { color: #7fe3c4; }")
                .expect("write css");
            w.finish().expect("finish zip");
        }
        let imported_zip =
            import_user_extension_bytes(dir.path(), "zip-badge.zip", zip_buf.get_ref())
                .expect("import zip");
        assert_eq!(imported_zip.id, "zip-badge");
        assert_eq!(imported_zip.author, "Bob");
        assert!(imported_zip.css_code.contains(".zip-badge"));

        // 3. Zip-slip traversal attack must be rejected cleanly
        let mut evil_buf = Cursor::new(Vec::new());
        {
            let mut w = ZipWriter::new(&mut evil_buf);
            let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
            w.start_file("../evil.txt", opts).expect("evil entry");
            w.write_all(b"pwn").expect("write evil");
            w.finish().expect("finish evil");
        }
        assert!(import_user_extension_bytes(dir.path(), "evil.zip", evil_buf.get_ref()).is_err());
    }

    #[test]
    fn audits_community_extensions_for_layout_breaking_patterns() {
        let risky = UserExtensionInfo {
            id: "adblock-old".into(),
            name: "Old Adblock".into(),
            version: "1.0.0".into(),
            author: "Tester".into(),
            description: "Risky".into(),
            category: "Community".into(),
            js_code: r#"const css = `[data-testid*="ad"] { display: none !important; }`; setInterval(() => {}, 16);"#.into(),
            css_code: String::new(),
            folder_path: "/tmp/adblock-old".into(),
        };
        let diags = audit_user_extension(&risky);
        assert!(diags.iter().any(|d| d.code == "broad-ad-selector"));
        assert!(diags.iter().any(|d| d.code == "tight-interval"));

        let safe = UserExtensionInfo {
            id: "adblock-safe".into(),
            name: "Safe Adblock".into(),
            version: "1.0.1".into(),
            author: "Tester".into(),
            description: "Safe".into(),
            category: "Community".into(),
            js_code: r#"const css = `[data-testid="ad-slot"] { display: none !important; }`; setInterval(() => {}, 400);"#.into(),
            css_code: String::new(),
            folder_path: "/tmp/adblock-safe".into(),
        };
        assert!(audit_user_extension(&safe).is_empty());
    }
}
