//! Bounded in-memory LRU + disk artwork cache and off-UI-thread dominant-color extraction.

use std::collections::HashMap;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use image::imageops::FilterType;
use lru::LruCache;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sourcetify_core::{CachedArtwork, Result, SourcetifyError};
use tokio::task;
use tracing::warn;

/// Default maximum number of artwork entries retained in the RAM LRU.
pub const DEFAULT_MAX_MEMORY_ENTRIES: usize = 256;

/// Default maximum in-memory artwork byte budget (48 MiB).
pub const DEFAULT_MAX_MEMORY_BYTES: usize = 48 * 1024 * 1024;

/// Default maximum on-disk artwork cache size (256 MiB).
pub const DEFAULT_MAX_DISK_BYTES: u64 = 256 * 1024 * 1024;

/// Configuration bounds for [`ImageCache`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageCacheConfig {
    pub max_memory_entries: usize,
    pub max_memory_bytes: usize,
    pub max_disk_bytes: u64,
}

impl Default for ImageCacheConfig {
    fn default() -> Self {
        Self {
            max_memory_entries: DEFAULT_MAX_MEMORY_ENTRIES,
            max_memory_bytes: DEFAULT_MAX_MEMORY_BYTES,
            max_disk_bytes: DEFAULT_MAX_DISK_BYTES,
        }
    }
}

#[derive(Debug, Clone)]
struct MemoryEntry {
    bytes: Arc<[u8]>,
    dominant_rgb: Option<[u8; 3]>,
}

struct MemoryLruState {
    lru: LruCache<String, MemoryEntry>,
    current_bytes: usize,
    max_bytes: usize,
}

impl MemoryLruState {
    fn new(max_entries: usize, max_bytes: usize) -> Self {
        let cap = NonZeroUsize::new(max_entries.max(1)).expect("non-zero LRU capacity");
        Self {
            lru: LruCache::new(cap),
            current_bytes: 0,
            max_bytes,
        }
    }

    fn get(&mut self, url: &str) -> Option<CachedArtwork> {
        self.lru.get(url).map(|entry| CachedArtwork {
            url: url.to_string(),
            bytes: Arc::clone(&entry.bytes),
            dominant_rgb: entry.dominant_rgb,
        })
    }

    fn insert(&mut self, url: String, entry: MemoryEntry) {
        let entry_len = entry.bytes.len();
        if self.max_bytes == 0 || entry_len > self.max_bytes {
            // Item exceeds the RAM budget; skip RAM insertion (disk cache still holds it).
            if let Some(old) = self.lru.pop(&url) {
                self.current_bytes = self.current_bytes.saturating_sub(old.bytes.len());
            }
            return;
        }

        if let Some(old) = self.lru.pop(&url) {
            self.current_bytes = self.current_bytes.saturating_sub(old.bytes.len());
        }

        while self.current_bytes.saturating_add(entry_len) > self.max_bytes {
            if let Some((_, evicted)) = self.lru.pop_lru() {
                self.current_bytes = self.current_bytes.saturating_sub(evicted.bytes.len());
            } else {
                break;
            }
        }

        if let Some((_, evicted)) = self.lru.push(url, entry) {
            self.current_bytes = self.current_bytes.saturating_sub(evicted.bytes.len());
        }
        self.current_bytes = self.current_bytes.saturating_add(entry_len);
    }

    fn clear(&mut self) {
        self.lru.clear();
        self.current_bytes = 0;
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct DiskArtworkMeta {
    url: String,
    dominant_rgb: Option<[u8; 3]>,
}

/// Asynchronous two-tier (bounded in-memory LRU + disk) artwork cache.
#[derive(Clone)]
pub struct ImageCache {
    cache_dir: PathBuf,
    memory: Arc<Mutex<MemoryLruState>>,
    max_disk_bytes: Arc<AtomicU64>,
}

impl std::fmt::Debug for ImageCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ImageCache")
            .field("cache_dir", &self.cache_dir)
            .field(
                "max_disk_bytes",
                &self.max_disk_bytes.load(Ordering::Relaxed),
            )
            .finish()
    }
}

impl ImageCache {
    /// Creates an [`ImageCache`] backed by `cache_dir` with the specified bounds.
    pub fn new(cache_dir: impl AsRef<Path>, config: ImageCacheConfig) -> Result<Self> {
        let cache_dir = cache_dir.as_ref().to_path_buf();
        std::fs::create_dir_all(&cache_dir).map_err(|err| {
            SourcetifyError::Cache(format!(
                "Failed to create artwork cache directory {}: {err}",
                cache_dir.display()
            ))
        })?;

        Ok(Self {
            cache_dir,
            memory: Arc::new(Mutex::new(MemoryLruState::new(
                config.max_memory_entries,
                config.max_memory_bytes,
            ))),
            max_disk_bytes: Arc::new(AtomicU64::new(config.max_disk_bytes)),
        })
    }

    /// Returns the disk directory where cached artwork files are stored.
    #[must_use]
    pub fn cache_dir(&self) -> &Path {
        &self.cache_dir
    }

    /// Updates the disk artwork budget in bytes (applied on subsequent writes).
    pub fn set_max_disk_bytes(&self, max_disk_bytes: u64) {
        self.max_disk_bytes.store(max_disk_bytes, Ordering::Relaxed);
    }

    /// Returns `(entry_count, total_bytes)` currently held in the in-memory LRU.
    pub fn memory_stats(&self) -> Result<(usize, usize)> {
        let guard = self
            .memory
            .lock()
            .map_err(|err| SourcetifyError::Cache(format!("Image LRU mutex poisoned: {err}")))?;
        Ok((guard.lru.len(), guard.current_bytes))
    }

    /// Looks up artwork from the in-memory LRU first, falling back to disk without blocking.
    pub async fn get(&self, url: &str) -> Result<Option<CachedArtwork>> {
        {
            let mut guard = self.memory.lock().map_err(|err| {
                SourcetifyError::Cache(format!("Image LRU mutex poisoned: {err}"))
            })?;
            if let Some(hit) = guard.get(url) {
                return Ok(Some(hit));
            }
        }

        let cache_dir = self.cache_dir.clone();
        let url_owned = url.to_string();
        let disk_hit = task::spawn_blocking(move || read_from_disk(&cache_dir, &url_owned))
            .await
            .map_err(|err| {
                SourcetifyError::Cache(format!("Image disk read task failed: {err}"))
            })??;

        if let Some(artwork) = disk_hit {
            let mut guard = self.memory.lock().map_err(|err| {
                SourcetifyError::Cache(format!("Image LRU mutex poisoned: {err}"))
            })?;
            guard.insert(
                artwork.url.clone(),
                MemoryEntry {
                    bytes: Arc::clone(&artwork.bytes),
                    dominant_rgb: artwork.dominant_rgb,
                },
            );
            return Ok(Some(artwork));
        }

        Ok(None)
    }

    /// Stores artwork in RAM + disk and extracts dominant RGB off the UI thread when `None`.
    pub async fn put(
        &self,
        url: &str,
        bytes: Vec<u8>,
        dominant_rgb: Option<[u8; 3]>,
    ) -> Result<CachedArtwork> {
        let shared_bytes: Arc<[u8]> = Arc::from(bytes);
        let bytes_for_worker = Arc::clone(&shared_bytes);
        let cache_dir = self.cache_dir.clone();
        let url_owned = url.to_string();
        let max_disk_bytes = self.max_disk_bytes.load(Ordering::Relaxed);

        let computed_rgb = task::spawn_blocking(move || -> Result<Option<[u8; 3]>> {
            let rgb = dominant_rgb.or_else(|| extract_dominant_rgb(&bytes_for_worker));
            if max_disk_bytes > 0 {
                write_to_disk(&cache_dir, &url_owned, &bytes_for_worker, rgb)?;
                prune_disk_if_needed(&cache_dir, max_disk_bytes)?;
            }
            Ok(rgb)
        })
        .await
        .map_err(|err| SourcetifyError::Cache(format!("Image store task failed: {err}")))??;

        {
            let mut guard = self.memory.lock().map_err(|err| {
                SourcetifyError::Cache(format!("Image LRU mutex poisoned: {err}"))
            })?;
            guard.insert(
                url.to_string(),
                MemoryEntry {
                    bytes: Arc::clone(&shared_bytes),
                    dominant_rgb: computed_rgb,
                },
            );
        }

        Ok(CachedArtwork {
            url: url.to_string(),
            bytes: shared_bytes,
            dominant_rgb: computed_rgb,
        })
    }

    /// Clears all in-memory LRU entries and disk artwork files.
    pub async fn clear(&self) -> Result<()> {
        {
            let mut guard = self.memory.lock().map_err(|err| {
                SourcetifyError::Cache(format!("Image LRU mutex poisoned: {err}"))
            })?;
            guard.clear();
        }

        let cache_dir = self.cache_dir.clone();
        task::spawn_blocking(move || clear_disk_dir(&cache_dir))
            .await
            .map_err(|err| SourcetifyError::Cache(format!("Image clear task failed: {err}")))?
    }

    /// Returns total disk footprint of cached artwork files in bytes.
    pub async fn disk_size_bytes(&self) -> Result<u64> {
        let cache_dir = self.cache_dir.clone();
        task::spawn_blocking(move || compute_disk_size(&cache_dir))
            .await
            .map_err(|err| SourcetifyError::Cache(format!("Image size task failed: {err}")))?
    }
}

/// Fast off-UI-thread async wrapper for [`extract_dominant_rgb`].
pub async fn extract_dominant_rgb_async(bytes: Arc<[u8]>) -> Option<[u8; 3]> {
    task::spawn_blocking(move || extract_dominant_rgb(&bytes))
        .await
        .ok()
        .flatten()
}

/// Extracts a perceptually dominant `[R, G, B]` color from encoded image bytes.
///
/// Downsamples to `24x24` before quantized color-bucket voting so extraction completes
/// in sub-millisecond time off the UI thread. Returns `None` if `bytes` cannot be decoded.
#[must_use]
pub fn extract_dominant_rgb(bytes: &[u8]) -> Option<[u8; 3]> {
    if bytes.is_empty() {
        return None;
    }

    let decoded = image::load_from_memory(bytes).ok()?;
    let thumb = decoded.resize_exact(24, 24, FilterType::Triangle).to_rgb8();

    let mut buckets: HashMap<u16, (u64, u64, u64, u64)> = HashMap::new();
    for pixel in thumb.pixels() {
        let [r, g, b] = pixel.0;
        let max_c = r.max(g).max(b);
        let min_c = r.min(g).min(b);
        let saturation = u64::from(max_c - min_c);

        // Favor saturated pixels for vibrant adaptive gradients while still preserving
        // exact RGB values for solid monochrome / greyscale / black / white artwork.
        let weight = 10_u64 + saturation * 2;
        let key = (u16::from(r >> 4) << 8) | (u16::from(g >> 4) << 4) | u16::from(b >> 4);

        let entry = buckets.entry(key).or_insert((0, 0, 0, 0));
        entry.0 = entry.0.saturating_add(u64::from(r) * weight);
        entry.1 = entry.1.saturating_add(u64::from(g) * weight);
        entry.2 = entry.2.saturating_add(u64::from(b) * weight);
        entry.3 = entry.3.saturating_add(weight);
    }

    buckets
        .into_values()
        .max_by_key(|&(_, _, _, total_weight)| total_weight)
        .and_then(|(sum_r, sum_g, sum_b, total_weight)| {
            Some([
                sum_r.checked_div(total_weight)? as u8,
                sum_g.checked_div(total_weight)? as u8,
                sum_b.checked_div(total_weight)? as u8,
            ])
        })
}

fn url_cache_stem(url: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(url.as_bytes());
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

fn data_and_meta_paths(cache_dir: &Path, stem: &str) -> (PathBuf, PathBuf) {
    (
        cache_dir.join(format!("{stem}.bin")),
        cache_dir.join(format!("{stem}.meta")),
    )
}

fn read_from_disk(cache_dir: &Path, url: &str) -> Result<Option<CachedArtwork>> {
    let stem = url_cache_stem(url);
    let (data_path, meta_path) = data_and_meta_paths(cache_dir, &stem);
    if !data_path.exists() {
        return Ok(None);
    }

    let raw_bytes = match std::fs::read(&data_path) {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(err) => {
            return Err(SourcetifyError::Cache(format!(
                "Failed to read cached artwork {}: {err}",
                data_path.display()
            )));
        }
    };

    let dominant_rgb = match std::fs::read_to_string(&meta_path) {
        Ok(meta_raw) => serde_json::from_str::<DiskArtworkMeta>(&meta_raw)
            .ok()
            .and_then(|meta| meta.dominant_rgb),
        Err(_) => extract_dominant_rgb(&raw_bytes),
    };

    Ok(Some(CachedArtwork {
        url: url.to_string(),
        bytes: Arc::from(raw_bytes),
        dominant_rgb,
    }))
}

fn write_to_disk(
    cache_dir: &Path,
    url: &str,
    bytes: &[u8],
    dominant_rgb: Option<[u8; 3]>,
) -> Result<()> {
    std::fs::create_dir_all(cache_dir).map_err(|err| {
        SourcetifyError::Cache(format!(
            "Failed to ensure artwork cache directory {}: {err}",
            cache_dir.display()
        ))
    })?;

    let stem = url_cache_stem(url);
    let (data_path, meta_path) = data_and_meta_paths(cache_dir, &stem);

    atomic_write(&data_path, bytes)?;

    let meta = DiskArtworkMeta {
        url: url.to_string(),
        dominant_rgb,
    };
    let meta_bytes = serde_json::to_vec(&meta)
        .map_err(|err| SourcetifyError::Serialization(format!("Artwork meta JSON error: {err}")))?;
    atomic_write(&meta_path, &meta_bytes)?;

    Ok(())
}

fn atomic_write(target: &Path, contents: &[u8]) -> Result<()> {
    let file_name = target
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("artwork");
    let tmp_path = target.with_file_name(format!("{file_name}.tmp"));

    std::fs::write(&tmp_path, contents).map_err(|err| {
        SourcetifyError::Cache(format!(
            "Failed to write temporary cache file {}: {err}",
            tmp_path.display()
        ))
    })?;

    std::fs::rename(&tmp_path, target).map_err(|err| {
        let _ = std::fs::remove_file(&tmp_path);
        SourcetifyError::Cache(format!(
            "Failed to rename cache file {} -> {}: {err}",
            tmp_path.display(),
            target.display()
        ))
    })?;

    Ok(())
}

fn prune_disk_if_needed(cache_dir: &Path, max_disk_bytes: u64) -> Result<()> {
    let entries = std::fs::read_dir(cache_dir).map_err(|err| {
        SourcetifyError::Cache(format!(
            "Failed to scan artwork cache directory {}: {err}",
            cache_dir.display()
        ))
    })?;

    let mut files: Vec<(PathBuf, u64, SystemTime)> = Vec::new();
    let mut total_bytes = 0_u64;

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        let len = meta.len();
        total_bytes = total_bytes.saturating_add(len);
        let modified = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
        files.push((path, len, modified));
    }

    if total_bytes <= max_disk_bytes {
        return Ok(());
    }

    // Evict oldest `.bin` (and matching `.meta`) files first until within budget.
    files.sort_by_key(|(_, _, modified)| *modified);

    for (path, len, _) in files {
        if total_bytes <= max_disk_bytes {
            break;
        }
        if let Err(err) = std::fs::remove_file(&path) {
            warn!(path = %path.display(), error = %err, "Failed to prune artwork cache file");
            continue;
        }
        total_bytes = total_bytes.saturating_sub(len);

        if path.extension().and_then(|e| e.to_str()) == Some("bin") {
            let meta_path = path.with_extension("meta");
            if let Ok(meta) = std::fs::metadata(&meta_path)
                && std::fs::remove_file(&meta_path).is_ok()
            {
                total_bytes = total_bytes.saturating_sub(meta.len());
            }
        }
    }

    Ok(())
}

fn clear_disk_dir(cache_dir: &Path) -> Result<()> {
    if !cache_dir.exists() {
        return Ok(());
    }
    for entry in std::fs::read_dir(cache_dir).map_err(|err| {
        SourcetifyError::Cache(format!(
            "Failed to read artwork cache directory {}: {err}",
            cache_dir.display()
        ))
    })? {
        let entry = entry.map_err(|err| {
            SourcetifyError::Cache(format!("Failed to iterate artwork cache entry: {err}"))
        })?;
        let path = entry.path();
        if path.is_file() {
            std::fs::remove_file(&path).map_err(|err| {
                SourcetifyError::Cache(format!(
                    "Failed to delete artwork cache file {}: {err}",
                    path.display()
                ))
            })?;
        }
    }
    Ok(())
}

fn compute_disk_size(cache_dir: &Path) -> Result<u64> {
    if !cache_dir.exists() {
        return Ok(0);
    }
    let mut total = 0_u64;
    for entry in std::fs::read_dir(cache_dir).map_err(|err| {
        SourcetifyError::Cache(format!(
            "Failed to read artwork cache directory {}: {err}",
            cache_dir.display()
        ))
    })? {
        let entry = entry.map_err(|err| {
            SourcetifyError::Cache(format!("Failed to iterate artwork cache entry: {err}"))
        })?;
        if let Ok(meta) = entry.metadata()
            && meta.is_file()
        {
            total = total.saturating_add(meta.len());
        }
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageFormat, Rgb, RgbImage};
    use std::io::Cursor;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_COUNTER: AtomicU64 = AtomicU64::new(1);

    fn temp_artwork_dir(label: &str) -> PathBuf {
        let id = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "sourcetify_img_test_{label}_{}_{id}",
            std::process::id()
        ))
    }

    fn encode_solid_png(rgb: [u8; 3]) -> Vec<u8> {
        let img = RgbImage::from_pixel(32, 32, Rgb(rgb));
        let mut out = Cursor::new(Vec::new());
        img.write_to(&mut out, ImageFormat::Png)
            .expect("encode PNG");
        out.into_inner()
    }

    #[test]
    fn dominant_color_extracts_solid_and_accent_colors() {
        let emerald = [30, 215, 96];
        let png = encode_solid_png(emerald);
        assert_eq!(extract_dominant_rgb(&png), Some(emerald));

        // Mostly dark image with a vivid blue square should pick the vivid blue accent.
        let mut img = RgbImage::from_pixel(32, 32, Rgb([10, 10, 10]));
        for y in 8..24 {
            for x in 8..24 {
                img.put_pixel(x, y, Rgb([30, 130, 245]));
            }
        }
        let mut buf = Cursor::new(Vec::new());
        img.write_to(&mut buf, ImageFormat::Png).unwrap();
        let rgb = extract_dominant_rgb(&buf.into_inner()).expect("dominant color");
        assert!(rgb[2] > 200, "expected blue-dominant RGB, got {rgb:?}");

        // Invalid image bytes return None cleanly without panicking.
        assert_eq!(extract_dominant_rgb(b"not-an-image"), None);
        assert_eq!(extract_dominant_rgb(&[]), None);
    }

    #[tokio::test]
    async fn memory_lru_evicts_by_byte_budget_and_falls_back_to_disk() {
        let dir = temp_artwork_dir("lru");
        let cache = ImageCache::new(
            &dir,
            ImageCacheConfig {
                max_memory_entries: 10,
                max_memory_bytes: 1_500,
                max_disk_bytes: 1024 * 1024,
            },
        )
        .unwrap();

        let img_a = encode_solid_png([200, 30, 30]);
        let img_b = encode_solid_png([30, 200, 30]);
        assert!(img_a.len() < 1_500);

        cache
            .put("https://cdn.example/a.png", img_a.clone(), None)
            .await
            .unwrap();
        cache
            .put("https://cdn.example/b.png", img_b.clone(), None)
            .await
            .unwrap();

        // Both fit if total <= 1500, or if combined > 1500 then `a` was evicted from RAM
        // and transparently reloaded from disk on `get`.
        let (_, mem_bytes) = cache.memory_stats().unwrap();
        assert!(mem_bytes <= 1_500);

        let hit_a = cache
            .get("https://cdn.example/a.png")
            .await
            .unwrap()
            .expect("a.png on disk/memory");
        assert_eq!(hit_a.bytes.as_ref(), img_a.as_slice());
        assert_eq!(hit_a.dominant_rgb, Some([200, 30, 30]));

        let hit_b = cache
            .get("https://cdn.example/b.png")
            .await
            .unwrap()
            .expect("b.png on disk/memory");
        assert_eq!(hit_b.dominant_rgb, Some([30, 200, 30]));

        assert!(cache.disk_size_bytes().await.unwrap() > 0);
        cache.clear().await.unwrap();
        assert_eq!(cache.disk_size_bytes().await.unwrap(), 0);
        assert_eq!(cache.memory_stats().unwrap(), (0, 0));

        let _ = std::fs::remove_dir_all(dir);
    }

    #[tokio::test]
    async fn disk_pruning_enforces_max_disk_bytes() {
        let dir = temp_artwork_dir("prune");
        let cache = ImageCache::new(
            &dir,
            ImageCacheConfig {
                max_memory_entries: 16,
                max_memory_bytes: 64 * 1024,
                max_disk_bytes: 1_200,
            },
        )
        .unwrap();

        for idx in 0..6_u8 {
            let payload = vec![idx; 500];
            cache
                .put(
                    &format!("https://cdn.example/item_{idx}.bin"),
                    payload,
                    Some([idx, idx, idx]),
                )
                .await
                .unwrap();
        }

        let disk_bytes = cache.disk_size_bytes().await.unwrap();
        assert!(
            disk_bytes <= 1_200,
            "expected disk size <= 1200 bytes after pruning, got {disk_bytes}"
        );

        let _ = std::fs::remove_dir_all(dir);
    }
}
