//! Persistent local-first cache and settings implementation (`CacheStore`) for **Sourcetify**.
//!
//! Combines:
//! - [`db::SqliteCache`]: Bundled SQLite in WAL mode with schema migrations and `<1ms` local-first search.
//! - [`image_cache::ImageCache`]: Bounded in-memory LRU + disk artwork cache with off-UI-thread `[u8; 3]` dominant-color extraction.
//! - [`settings::SettingsStore`]: Atomic TOML/JSON [`AppSettings`] persistence via `dirs`.

pub mod db;
pub mod image_cache;
pub mod settings;

use std::path::{Path, PathBuf};

use async_trait::async_trait;
use sourcetify_core::{
    Album, AppSettings, CacheStore, CachedArtwork, Paginated, Playlist, Result, SearchResults,
    Track,
};

pub use db::{LATEST_SCHEMA_VERSION, SqliteCache};
pub use image_cache::{
    DEFAULT_MAX_DISK_BYTES, DEFAULT_MAX_MEMORY_BYTES, DEFAULT_MAX_MEMORY_ENTRIES, ImageCache,
    ImageCacheConfig, extract_dominant_rgb, extract_dominant_rgb_async,
};
pub use settings::{SettingsFormat, SettingsStore, default_settings_path};

/// Filesystem locations for Sourcetify's SQLite database, artwork cache, and settings file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoragePaths {
    pub db_path: PathBuf,
    pub artwork_dir: PathBuf,
    pub settings_path: PathBuf,
}

impl StoragePaths {
    /// Resolves OS-standard paths for Sourcetify using `dirs`.
    #[must_use]
    pub fn default_paths() -> Self {
        let cache_base = dirs::cache_dir()
            .or_else(dirs::data_local_dir)
            .unwrap_or_else(|| PathBuf::from("."));
        let data_base = dirs::data_local_dir()
            .or_else(dirs::cache_dir)
            .unwrap_or_else(|| PathBuf::from("."));

        Self {
            db_path: data_base.join("Sourcetify").join("cache.db"),
            artwork_dir: cache_base.join("Sourcetify").join("artwork"),
            settings_path: default_settings_path(),
        }
    }

    /// Creates an isolated [`StoragePaths`] layout rooted inside `dir` (useful for tests/portable mode).
    #[must_use]
    pub fn in_dir(dir: impl AsRef<Path>) -> Self {
        let root = dir.as_ref();
        Self {
            db_path: root.join("cache.db"),
            artwork_dir: root.join("artwork"),
            settings_path: root.join("settings.toml"),
        }
    }
}

/// Combined local-first cache and settings service implementing [`sourcetify_core::CacheStore`].
#[derive(Debug, Clone)]
pub struct SourcetifyCache {
    db: SqliteCache,
    images: ImageCache,
    settings: SettingsStore,
}

impl SourcetifyCache {
    /// Opens the cache using OS-standard directories resolved via `dirs`.
    pub fn open_default() -> Result<Self> {
        Self::open(StoragePaths::default_paths())
    }

    /// Opens the cache using explicit [`StoragePaths`] and default artwork bounds.
    pub fn open(paths: StoragePaths) -> Result<Self> {
        Self::open_with_image_config(paths, ImageCacheConfig::default())
    }

    /// Opens the cache using explicit [`StoragePaths`] and custom [`ImageCacheConfig`].
    pub fn open_with_image_config(
        paths: StoragePaths,
        image_config: ImageCacheConfig,
    ) -> Result<Self> {
        let db = SqliteCache::open(&paths.db_path)?;
        let images = ImageCache::new(&paths.artwork_dir, image_config)?;
        let settings = SettingsStore::new(&paths.settings_path);

        Ok(Self {
            db,
            images,
            settings,
        })
    }

    /// Opens an in-memory SQLite store paired with temporary artwork and settings paths.
    pub fn open_in_memory(
        artwork_dir: impl AsRef<Path>,
        settings_path: impl AsRef<Path>,
    ) -> Result<Self> {
        let db = SqliteCache::open_in_memory()?;
        let images = ImageCache::new(artwork_dir, ImageCacheConfig::default())?;
        let settings = SettingsStore::new(settings_path);

        Ok(Self {
            db,
            images,
            settings,
        })
    }

    /// Constructs a [`SourcetifyCache`] from pre-built components.
    #[must_use]
    pub fn with_components(db: SqliteCache, images: ImageCache, settings: SettingsStore) -> Self {
        Self {
            db,
            images,
            settings,
        }
    }

    /// Returns a reference to the underlying [`SqliteCache`].
    #[must_use]
    pub const fn db(&self) -> &SqliteCache {
        &self.db
    }

    /// Returns a reference to the underlying [`ImageCache`].
    #[must_use]
    pub const fn images(&self) -> &ImageCache {
        &self.images
    }

    /// Returns a reference to the underlying [`SettingsStore`].
    #[must_use]
    pub const fn settings(&self) -> &SettingsStore {
        &self.settings
    }
}

#[async_trait]
impl CacheStore for SourcetifyCache {
    async fn upsert_playlists(&self, playlists: &[Playlist]) -> Result<()> {
        self.db.upsert_playlists(playlists).await
    }

    async fn get_playlists(&self) -> Result<Vec<Playlist>> {
        self.db.get_playlists().await
    }

    async fn upsert_playlist_tracks(&self, playlist_id: &str, tracks: &[Track]) -> Result<()> {
        self.db.upsert_playlist_tracks(playlist_id, tracks).await
    }

    async fn get_playlist_tracks(
        &self,
        playlist_id: &str,
        limit: u32,
        offset: u32,
    ) -> Result<Paginated<Track>> {
        self.db
            .get_playlist_tracks(playlist_id, limit, offset)
            .await
    }

    async fn upsert_liked_tracks(&self, tracks: &[Track]) -> Result<()> {
        self.db.upsert_liked_tracks(tracks).await
    }

    async fn get_liked_tracks(&self, limit: u32, offset: u32) -> Result<Paginated<Track>> {
        self.db.get_liked_tracks(limit, offset).await
    }

    async fn upsert_album(&self, album: &Album) -> Result<()> {
        self.db.upsert_album(album).await
    }

    async fn get_album(&self, album_id: &str) -> Result<Option<Album>> {
        self.db.get_album(album_id).await
    }

    async fn search_local(&self, query: &str, limit: u32) -> Result<SearchResults> {
        self.db.search_local(query, limit).await
    }

    async fn get_artwork(&self, url: &str) -> Result<Option<CachedArtwork>> {
        self.images.get(url).await
    }

    async fn put_artwork(
        &self,
        url: &str,
        bytes: Vec<u8>,
        dominant_rgb: Option<[u8; 3]>,
    ) -> Result<CachedArtwork> {
        self.images.put(url, bytes, dominant_rgb).await
    }

    async fn load_settings(&self) -> Result<AppSettings> {
        let loaded = self.settings.load().await?;
        let max_disk_bytes = loaded.max_cache_mb.saturating_mul(1024 * 1024);
        self.images.set_max_disk_bytes(max_disk_bytes);
        Ok(loaded)
    }

    async fn save_settings(&self, settings: &AppSettings) -> Result<()> {
        self.settings.save(settings).await?;
        let max_disk_bytes = settings.max_cache_mb.saturating_mul(1024 * 1024);
        self.images.set_max_disk_bytes(max_disk_bytes);
        Ok(())
    }

    async fn clear_cache(&self) -> Result<()> {
        self.db.clear_metadata().await?;
        self.images.clear().await?;
        Ok(())
    }

    async fn cache_size_bytes(&self) -> Result<u64> {
        let db_bytes = self.db.size_bytes().await?;
        let img_bytes = self.images.disk_size_bytes().await?;
        Ok(db_bytes.saturating_add(img_bytes))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageFormat, Rgb, RgbImage};
    use sourcetify_core::models::ThemeId;
    use sourcetify_core::{ArtistSummary, AudioBackendKind, AudioQuality, ImageAsset};
    use std::io::Cursor;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_COUNTER: AtomicU64 = AtomicU64::new(1);

    fn temp_root(label: &str) -> PathBuf {
        let id = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "sourcetify_cache_int_{label}_{}_{id}",
            std::process::id()
        ))
    }

    fn png_bytes(rgb: [u8; 3]) -> Vec<u8> {
        let img = RgbImage::from_pixel(16, 16, Rgb(rgb));
        let mut out = Cursor::new(Vec::new());
        img.write_to(&mut out, ImageFormat::Png).unwrap();
        out.into_inner()
    }

    #[tokio::test]
    async fn cache_store_trait_end_to_end_preserves_settings_on_clear() {
        let root = temp_root("e2e");
        let artwork_dir = root.join("artwork");
        let settings_path = root.join("settings.toml");

        let cache: Arc<dyn CacheStore> = Arc::new(
            SourcetifyCache::open_in_memory(&artwork_dir, &settings_path).expect("open cache"),
        );

        // Save custom settings
        let custom_settings = AppSettings {
            client_id: Some("test-client-id".into()),
            preferred_backend: AudioBackendKind::SpotifyConnect,
            audio_quality: AudioQuality::High320,
            output_device: Some("Headphones".into()),
            target_120hz: true,
            reduced_motion: true,
            max_cache_mb: 256,
            pinned_playlist_ids: vec!["pl1".into()],
            theme: ThemeId::DaylightCrisp,
            auto_check_updates: false,
            ..AppSettings::default()
        };
        cache.save_settings(&custom_settings).await.unwrap();
        assert_eq!(cache.load_settings().await.unwrap(), custom_settings);

        // Store playlists, tracks, album, and artwork
        let playlist = Playlist {
            id: "pl1".into(),
            uri: "spotify:playlist:pl1".into(),
            name: "Synthwave 120Hz".into(),
            description: Some("High frame rate vibes".into()),
            owner_id: "u1".into(),
            owner_display_name: Some("Tester".into()),
            images: vec![ImageAsset {
                url: "https://cdn.example/pl1.png".into(),
                width: Some(300),
                height: Some(300),
            }],
            total_tracks: 1,
            is_public: Some(true),
            is_collaborative: false,
            snapshot_id: Some("s1".into()),
        };
        cache
            .upsert_playlists(std::slice::from_ref(&playlist))
            .await
            .unwrap();
        assert_eq!(cache.get_playlists().await.unwrap(), vec![playlist]);

        let track = Track {
            id: "tr1".into(),
            uri: "spotify:track:tr1".into(),
            name: "Warp Speed".into(),
            artists: vec![ArtistSummary {
                id: "ar1".into(),
                uri: "spotify:artist:ar1".into(),
                name: "Rustwave".into(),
            }],
            album: None,
            duration_ms: 180_000,
            track_number: 1,
            disc_number: 1,
            explicit: false,
            is_playable: true,
            is_local: false,
            popularity: Some(82),
            added_at: None,
        };
        cache
            .upsert_playlist_tracks("pl1", std::slice::from_ref(&track))
            .await
            .unwrap();
        let search = cache.search_local("warp", 10).await.unwrap();
        assert_eq!(search.tracks.len(), 1);
        assert_eq!(search.tracks[0].id, "tr1");

        let art_bytes = png_bytes([29, 185, 84]);
        let stored_art = cache
            .put_artwork("https://cdn.example/pl1.png", art_bytes.clone(), None)
            .await
            .unwrap();
        assert_eq!(stored_art.dominant_rgb, Some([29, 185, 84]));

        let fetched_art = cache
            .get_artwork("https://cdn.example/pl1.png")
            .await
            .unwrap()
            .expect("artwork cached");
        assert_eq!(fetched_art.bytes.as_ref(), art_bytes.as_slice());
        assert!(cache.cache_size_bytes().await.unwrap() > 0);

        // Clearing cache wipes metadata + artwork, but preserves settings!
        cache.clear_cache().await.unwrap();
        assert!(cache.get_playlists().await.unwrap().is_empty());
        assert!(
            cache
                .get_artwork("https://cdn.example/pl1.png")
                .await
                .unwrap()
                .is_none()
        );
        assert_eq!(cache.cache_size_bytes().await.unwrap(), 0);
        assert_eq!(cache.load_settings().await.unwrap(), custom_settings);

        let _ = std::fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn file_backed_storage_paths_work_end_to_end() {
        let root = temp_root("file_backed");
        let cache = SourcetifyCache::open(StoragePaths::in_dir(&root)).expect("open file cache");

        let album = Album {
            id: "al1".into(),
            uri: "spotify:album:al1".into(),
            name: "Neon Horizon".into(),
            album_type: Some("album".into()),
            artists: vec![ArtistSummary {
                id: "ar1".into(),
                uri: "spotify:artist:ar1".into(),
                name: "Synth Master".into(),
            }],
            images: vec![],
            release_date: Some("2026-03-01".into()),
            total_tracks: 0,
            tracks: vec![],
        };
        cache.upsert_album(&album).await.unwrap();
        assert_eq!(cache.get_album("al1").await.unwrap(), Some(album));
        assert!(cache.cache_size_bytes().await.unwrap() > 0);

        drop(cache);
        let _ = std::fs::remove_dir_all(root);
    }
}
