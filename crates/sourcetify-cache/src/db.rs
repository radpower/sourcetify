//! Bundled SQLite WAL metadata cache, schema migrations, and local-first search.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use chrono::Utc;
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use sourcetify_core::{
    Album, AlbumSummary, Paginated, Playlist, Result, SearchResults, SourcetifyError, Track,
};
use tokio::task;
use tracing::debug;

/// Current highest SQLite schema migration version.
pub const LATEST_SCHEMA_VERSION: u32 = 1;

const MIGRATIONS: &[(u32, &str)] = &[(
    1,
    r#"
    CREATE TABLE IF NOT EXISTS playlists (
        id TEXT PRIMARY KEY,
        uri TEXT NOT NULL,
        name TEXT NOT NULL,
        name_lower TEXT NOT NULL,
        description_lower TEXT,
        owner_lower TEXT,
        sort_order INTEGER NOT NULL DEFAULT 0,
        json_data TEXT NOT NULL,
        updated_at INTEGER NOT NULL
    );

    CREATE INDEX IF NOT EXISTS idx_playlists_name_lower ON playlists (name_lower);
    CREATE INDEX IF NOT EXISTS idx_playlists_sort_order ON playlists (sort_order);

    CREATE TABLE IF NOT EXISTS tracks (
        id TEXT PRIMARY KEY,
        uri TEXT NOT NULL,
        name TEXT NOT NULL,
        name_lower TEXT NOT NULL,
        artists_display_lower TEXT NOT NULL,
        album_id TEXT,
        album_name_lower TEXT,
        popularity INTEGER NOT NULL DEFAULT 0,
        json_data TEXT NOT NULL,
        updated_at INTEGER NOT NULL
    );

    CREATE INDEX IF NOT EXISTS idx_tracks_name_lower ON tracks (name_lower);
    CREATE INDEX IF NOT EXISTS idx_tracks_artists_lower ON tracks (artists_display_lower);
    CREATE INDEX IF NOT EXISTS idx_tracks_album_lower ON tracks (album_name_lower);

    CREATE TABLE IF NOT EXISTS playlist_tracks (
        playlist_id TEXT NOT NULL,
        position INTEGER NOT NULL,
        track_id TEXT NOT NULL,
        PRIMARY KEY (playlist_id, position),
        FOREIGN KEY (track_id) REFERENCES tracks(id) ON DELETE CASCADE
    );

    CREATE INDEX IF NOT EXISTS idx_playlist_tracks_track_id ON playlist_tracks (track_id);

    CREATE TABLE IF NOT EXISTS liked_tracks (
        position INTEGER PRIMARY KEY,
        track_id TEXT NOT NULL,
        added_at TEXT,
        FOREIGN KEY (track_id) REFERENCES tracks(id) ON DELETE CASCADE
    );

    CREATE INDEX IF NOT EXISTS idx_liked_tracks_track_id ON liked_tracks (track_id);

    CREATE TABLE IF NOT EXISTS albums (
        id TEXT PRIMARY KEY,
        uri TEXT NOT NULL,
        name TEXT NOT NULL,
        name_lower TEXT NOT NULL,
        artists_display_lower TEXT NOT NULL,
        json_data TEXT NOT NULL,
        updated_at INTEGER NOT NULL
    );

    CREATE INDEX IF NOT EXISTS idx_albums_name_lower ON albums (name_lower);
    CREATE INDEX IF NOT EXISTS idx_albums_artists_lower ON albums (artists_display_lower);
    "#,
)];

/// Thread-safe asynchronous SQLite WAL store for Spotify library & catalog metadata.
#[derive(Clone)]
pub struct SqliteCache {
    conn: Arc<Mutex<Connection>>,
    db_path: Option<PathBuf>,
}

impl std::fmt::Debug for SqliteCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SqliteCache")
            .field("db_path", &self.db_path)
            .finish()
    }
}

impl SqliteCache {
    /// Opens (or creates) a file-backed SQLite database in WAL mode and runs schema migrations.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent).map_err(|err| {
                SourcetifyError::Cache(format!(
                    "Failed to create SQLite parent directory {}: {err}",
                    parent.display()
                ))
            })?;
        }

        let conn = Connection::open(&path).map_err(map_sqlite_err)?;
        configure_connection(&conn, true)?;
        run_migrations(&conn)?;

        debug!(path = %path.display(), "Opened SQLite WAL metadata cache");

        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
            db_path: Some(path),
        })
    }

    /// Opens an isolated in-memory SQLite database and runs schema migrations (ideal for unit tests).
    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory().map_err(map_sqlite_err)?;
        configure_connection(&conn, false)?;
        run_migrations(&conn)?;

        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
            db_path: None,
        })
    }

    /// Returns the on-disk database path, or `None` for an in-memory instance.
    #[must_use]
    pub fn path(&self) -> Option<&Path> {
        self.db_path.as_deref()
    }

    /// Returns the current applied schema migration version.
    pub async fn schema_version(&self) -> Result<u32> {
        self.with_conn(|conn| {
            let version: Option<u32> = conn
                .query_row("SELECT MAX(version) FROM schema_migrations", [], |row| {
                    row.get(0)
                })
                .map_err(map_sqlite_err)?;
            Ok(version.unwrap_or(0))
        })
        .await
    }

    /// Returns the active SQLite `journal_mode` pragma value (e.g. `"wal"` or `"memory"`).
    pub async fn journal_mode(&self) -> Result<String> {
        self.with_conn(|conn| {
            conn.query_row("PRAGMA journal_mode", [], |row| row.get(0))
                .map_err(map_sqlite_err)
        })
        .await
    }

    /// Upserts user playlists into SQLite while preserving display order.
    pub async fn upsert_playlists(&self, playlists: &[Playlist]) -> Result<()> {
        let playlists = playlists.to_vec();
        self.with_conn(move |conn| {
            let now = Utc::now().timestamp();
            let tx = conn.transaction().map_err(map_sqlite_err)?;

            {
                let mut stmt = tx
                    .prepare_cached(
                        r#"
                        INSERT INTO playlists (
                            id, uri, name, name_lower, description_lower, owner_lower,
                            sort_order, json_data, updated_at
                        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
                        ON CONFLICT(id) DO UPDATE SET
                            uri = excluded.uri,
                            name = excluded.name,
                            name_lower = excluded.name_lower,
                            description_lower = excluded.description_lower,
                            owner_lower = excluded.owner_lower,
                            sort_order = excluded.sort_order,
                            json_data = excluded.json_data,
                            updated_at = excluded.updated_at
                        "#,
                    )
                    .map_err(map_sqlite_err)?;

                for (idx, playlist) in playlists.iter().enumerate() {
                    let json = serde_json::to_string(playlist).map_err(map_serde_err)?;
                    let name_lower = playlist.name.to_lowercase();
                    let description_lower = playlist.description.as_deref().map(str::to_lowercase);
                    let owner_lower = playlist
                        .owner_display_name
                        .as_deref()
                        .or(Some(playlist.owner_id.as_str()))
                        .map(str::to_lowercase);

                    stmt.execute(params![
                        playlist.id,
                        playlist.uri,
                        playlist.name,
                        name_lower,
                        description_lower,
                        owner_lower,
                        idx as i64,
                        json,
                        now,
                    ])
                    .map_err(map_sqlite_err)?;
                }
            }

            tx.commit().map_err(map_sqlite_err)?;
            Ok(())
        })
        .await
    }

    /// Reads all cached playlists in stored display order.
    pub async fn get_playlists(&self) -> Result<Vec<Playlist>> {
        self.with_conn(|conn| {
            let mut stmt = conn
                .prepare_cached(
                    "SELECT json_data FROM playlists ORDER BY sort_order ASC, rowid ASC",
                )
                .map_err(map_sqlite_err)?;

            let rows = stmt
                .query_map([], |row| row.get::<_, String>(0))
                .map_err(map_sqlite_err)?;

            let mut playlists = Vec::new();
            for row in rows {
                let json = row.map_err(map_sqlite_err)?;
                let playlist: Playlist = serde_json::from_str(&json).map_err(map_serde_err)?;
                playlists.push(playlist);
            }
            Ok(playlists)
        })
        .await
    }

    /// Upserts ordered playlist track rows into SQLite.
    pub async fn upsert_playlist_tracks(&self, playlist_id: &str, tracks: &[Track]) -> Result<()> {
        let playlist_id = playlist_id.to_string();
        let tracks = tracks.to_vec();

        self.with_conn(move |conn| {
            let now = Utc::now().timestamp();
            let tx = conn.transaction().map_err(map_sqlite_err)?;

            upsert_tracks_in_tx(&tx, &tracks, None, now)?;

            tx.execute(
                "DELETE FROM playlist_tracks WHERE playlist_id = ?1",
                params![playlist_id],
            )
            .map_err(map_sqlite_err)?;

            {
                let mut stmt = tx
                    .prepare_cached(
                        "INSERT INTO playlist_tracks (playlist_id, position, track_id) VALUES (?1, ?2, ?3)",
                    )
                    .map_err(map_sqlite_err)?;

                for (position, track) in tracks.iter().enumerate() {
                    stmt.execute(params![playlist_id, position as i64, track.id])
                        .map_err(map_sqlite_err)?;
                }
            }

            tx.commit().map_err(map_sqlite_err)?;
            Ok(())
        })
        .await
    }

    /// Reads paginated cached tracks for a playlist.
    pub async fn get_playlist_tracks(
        &self,
        playlist_id: &str,
        limit: u32,
        offset: u32,
    ) -> Result<Paginated<Track>> {
        let playlist_id = playlist_id.to_string();

        self.with_conn(move |conn| {
            let total: u32 = conn
                .query_row(
                    "SELECT COUNT(*) FROM playlist_tracks WHERE playlist_id = ?1",
                    params![playlist_id],
                    |row| row.get(0),
                )
                .map_err(map_sqlite_err)?;

            if limit == 0 {
                return Ok(Paginated {
                    items: Vec::new(),
                    total,
                    limit,
                    offset,
                    has_next: u64::from(offset) < u64::from(total),
                });
            }

            let mut stmt = conn
                .prepare_cached(
                    r#"
                    SELECT t.json_data
                    FROM playlist_tracks pt
                    INNER JOIN tracks t ON t.id = pt.track_id
                    WHERE pt.playlist_id = ?1
                    ORDER BY pt.position ASC
                    LIMIT ?2 OFFSET ?3
                    "#,
                )
                .map_err(map_sqlite_err)?;

            let rows = stmt
                .query_map(
                    params![playlist_id, i64::from(limit), i64::from(offset)],
                    |row| row.get::<_, String>(0),
                )
                .map_err(map_sqlite_err)?;

            let mut items = Vec::new();
            for row in rows {
                let json = row.map_err(map_sqlite_err)?;
                let track: Track = serde_json::from_str(&json).map_err(map_serde_err)?;
                items.push(track);
            }

            let has_next = (u64::from(offset) + items.len() as u64) < u64::from(total);
            Ok(Paginated {
                items,
                total,
                limit,
                offset,
                has_next,
            })
        })
        .await
    }

    /// Upserts the user's liked tracks in order into SQLite.
    pub async fn upsert_liked_tracks(&self, tracks: &[Track]) -> Result<()> {
        let tracks = tracks.to_vec();

        self.with_conn(move |conn| {
            let now = Utc::now().timestamp();
            let tx = conn.transaction().map_err(map_sqlite_err)?;

            upsert_tracks_in_tx(&tx, &tracks, None, now)?;

            tx.execute("DELETE FROM liked_tracks", [])
                .map_err(map_sqlite_err)?;

            {
                let mut stmt = tx
                    .prepare_cached(
                        "INSERT INTO liked_tracks (position, track_id, added_at) VALUES (?1, ?2, ?3)",
                    )
                    .map_err(map_sqlite_err)?;

                for (position, track) in tracks.iter().enumerate() {
                    let added_at = track.added_at.map(|dt| dt.to_rfc3339());
                    stmt.execute(params![position as i64, track.id, added_at])
                        .map_err(map_sqlite_err)?;
                }
            }

            tx.commit().map_err(map_sqlite_err)?;
            Ok(())
        })
        .await
    }

    /// Reads paginated cached liked tracks.
    pub async fn get_liked_tracks(&self, limit: u32, offset: u32) -> Result<Paginated<Track>> {
        self.with_conn(move |conn| {
            let total: u32 = conn
                .query_row("SELECT COUNT(*) FROM liked_tracks", [], |row| row.get(0))
                .map_err(map_sqlite_err)?;

            if limit == 0 {
                return Ok(Paginated {
                    items: Vec::new(),
                    total,
                    limit,
                    offset,
                    has_next: u64::from(offset) < u64::from(total),
                });
            }

            let mut stmt = conn
                .prepare_cached(
                    r#"
                    SELECT t.json_data
                    FROM liked_tracks lt
                    INNER JOIN tracks t ON t.id = lt.track_id
                    ORDER BY lt.position ASC
                    LIMIT ?1 OFFSET ?2
                    "#,
                )
                .map_err(map_sqlite_err)?;

            let rows = stmt
                .query_map(params![i64::from(limit), i64::from(offset)], |row| {
                    row.get::<_, String>(0)
                })
                .map_err(map_sqlite_err)?;

            let mut items = Vec::new();
            for row in rows {
                let json = row.map_err(map_sqlite_err)?;
                let track: Track = serde_json::from_str(&json).map_err(map_serde_err)?;
                items.push(track);
            }

            let has_next = (u64::from(offset) + items.len() as u64) < u64::from(total);
            Ok(Paginated {
                items,
                total,
                limit,
                offset,
                has_next,
            })
        })
        .await
    }

    /// Upserts an album and indexes its tracks into SQLite.
    pub async fn upsert_album(&self, album: &Album) -> Result<()> {
        let album = album.clone();

        self.with_conn(move |conn| {
            let now = Utc::now().timestamp();
            let tx = conn.transaction().map_err(map_sqlite_err)?;

            let album_fallback = AlbumFallback {
                id: &album.id,
                name: &album.name,
            };
            upsert_tracks_in_tx(&tx, &album.tracks, Some(album_fallback), now)?;

            let artists_display_lower = album
                .artists
                .iter()
                .map(|a| a.name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
                .to_lowercase();
            let json = serde_json::to_string(&album).map_err(map_serde_err)?;

            tx.execute(
                r#"
                INSERT INTO albums (
                    id, uri, name, name_lower, artists_display_lower, json_data, updated_at
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                ON CONFLICT(id) DO UPDATE SET
                    uri = excluded.uri,
                    name = excluded.name,
                    name_lower = excluded.name_lower,
                    artists_display_lower = excluded.artists_display_lower,
                    json_data = excluded.json_data,
                    updated_at = excluded.updated_at
                "#,
                params![
                    album.id,
                    album.uri,
                    album.name,
                    album.name.to_lowercase(),
                    artists_display_lower,
                    json,
                    now,
                ],
            )
            .map_err(map_sqlite_err)?;

            tx.commit().map_err(map_sqlite_err)?;
            Ok(())
        })
        .await
    }

    /// Reads a cached album by Spotify ID.
    pub async fn get_album(&self, album_id: &str) -> Result<Option<Album>> {
        let album_id = album_id.to_string();

        self.with_conn(move |conn| {
            let json: Option<String> = conn
                .query_row(
                    "SELECT json_data FROM albums WHERE id = ?1",
                    params![album_id],
                    |row| row.get(0),
                )
                .optional()
                .map_err(map_sqlite_err)?;

            match json {
                Some(raw) => {
                    let album: Album = serde_json::from_str(&raw).map_err(map_serde_err)?;
                    Ok(Some(album))
                }
                None => Ok(None),
            }
        })
        .await
    }

    /// Performs instant local-first search across cached tracks, albums, and playlists.
    pub async fn search_local(&self, query: &str, limit: u32) -> Result<SearchResults> {
        let original_query = query.to_string();
        let trimmed = query.trim().to_lowercase();

        if trimmed.is_empty() || limit == 0 {
            return Ok(SearchResults {
                query: original_query,
                is_local_cache: true,
                ..Default::default()
            });
        }

        let pattern = format!("%{}%", escape_like_pattern(&trimmed));
        let limit_i64 = i64::from(limit);

        self.with_conn(move |conn| {
            // Tracks
            let mut track_stmt = conn
                .prepare_cached(
                    r#"
                    SELECT json_data
                    FROM tracks
                    WHERE name_lower LIKE ?1 ESCAPE '\'
                       OR artists_display_lower LIKE ?1 ESCAPE '\'
                       OR COALESCE(album_name_lower, '') LIKE ?1 ESCAPE '\'
                    ORDER BY popularity DESC, name_lower ASC
                    LIMIT ?2
                    "#,
                )
                .map_err(map_sqlite_err)?;

            let track_rows = track_stmt
                .query_map(params![pattern, limit_i64], |row| row.get::<_, String>(0))
                .map_err(map_sqlite_err)?;

            let mut tracks = Vec::new();
            for row in track_rows {
                let json = row.map_err(map_sqlite_err)?;
                tracks.push(serde_json::from_str::<Track>(&json).map_err(map_serde_err)?);
            }

            // Albums
            let mut album_stmt = conn
                .prepare_cached(
                    r#"
                    SELECT json_data
                    FROM albums
                    WHERE name_lower LIKE ?1 ESCAPE '\'
                       OR artists_display_lower LIKE ?1 ESCAPE '\'
                    ORDER BY name_lower ASC
                    LIMIT ?2
                    "#,
                )
                .map_err(map_sqlite_err)?;

            let album_rows = album_stmt
                .query_map(params![pattern, limit_i64], |row| row.get::<_, String>(0))
                .map_err(map_sqlite_err)?;

            let mut albums: Vec<AlbumSummary> = Vec::new();
            for row in album_rows {
                let json = row.map_err(map_sqlite_err)?;
                let album = serde_json::from_str::<Album>(&json).map_err(map_serde_err)?;
                albums.push(album.to_summary());
            }

            // Playlists
            let mut playlist_stmt = conn
                .prepare_cached(
                    r#"
                    SELECT json_data
                    FROM playlists
                    WHERE name_lower LIKE ?1 ESCAPE '\'
                       OR COALESCE(description_lower, '') LIKE ?1 ESCAPE '\'
                       OR COALESCE(owner_lower, '') LIKE ?1 ESCAPE '\'
                    ORDER BY sort_order ASC, name_lower ASC
                    LIMIT ?2
                    "#,
                )
                .map_err(map_sqlite_err)?;

            let playlist_rows = playlist_stmt
                .query_map(params![pattern, limit_i64], |row| row.get::<_, String>(0))
                .map_err(map_sqlite_err)?;

            let mut playlists = Vec::new();
            for row in playlist_rows {
                let json = row.map_err(map_sqlite_err)?;
                playlists.push(serde_json::from_str::<Playlist>(&json).map_err(map_serde_err)?);
            }

            Ok(SearchResults {
                query: original_query,
                tracks,
                albums,
                artists: Vec::new(),
                playlists,
                is_local_cache: true,
            })
        })
        .await
    }

    /// Removes all cached metadata rows while keeping schema migrations intact.
    pub async fn clear_metadata(&self) -> Result<()> {
        self.with_conn(|conn| {
            let tx = conn.transaction().map_err(map_sqlite_err)?;
            tx.execute_batch(
                r#"
                DELETE FROM playlist_tracks;
                DELETE FROM liked_tracks;
                DELETE FROM playlists;
                DELETE FROM albums;
                DELETE FROM tracks;
                "#,
            )
            .map_err(map_sqlite_err)?;
            tx.commit().map_err(map_sqlite_err)?;
            Ok(())
        })
        .await
    }

    /// Returns total on-disk SQLite footprint (main DB + `-wal` + `-shm`) in bytes.
    pub async fn size_bytes(&self) -> Result<u64> {
        let Some(path) = self.db_path.clone() else {
            return Ok(0);
        };

        task::spawn_blocking(move || {
            let mut total = 0_u64;
            for candidate in [
                path.clone(),
                sibling_sqlite_file(&path, "-wal"),
                sibling_sqlite_file(&path, "-shm"),
            ] {
                if let Ok(meta) = std::fs::metadata(&candidate) {
                    total = total.saturating_add(meta.len());
                }
            }
            Ok(total)
        })
        .await
        .map_err(|err| SourcetifyError::Cache(format!("SQLite size task failed: {err}")))?
    }

    async fn with_conn<F, T>(&self, op: F) -> Result<T>
    where
        F: FnOnce(&mut Connection) -> Result<T> + Send + 'static,
        T: Send + 'static,
    {
        let conn = Arc::clone(&self.conn);
        task::spawn_blocking(move || {
            let mut guard = conn
                .lock()
                .map_err(|err| SourcetifyError::Cache(format!("SQLite mutex poisoned: {err}")))?;
            op(&mut guard)
        })
        .await
        .map_err(|err| SourcetifyError::Cache(format!("SQLite blocking task failed: {err}")))?
    }
}

#[derive(Clone, Copy)]
struct AlbumFallback<'a> {
    id: &'a str,
    name: &'a str,
}

fn upsert_tracks_in_tx(
    tx: &Transaction<'_>,
    tracks: &[Track],
    album_fallback: Option<AlbumFallback<'_>>,
    updated_at: i64,
) -> Result<()> {
    let mut stmt = tx
        .prepare_cached(
            r#"
            INSERT INTO tracks (
                id, uri, name, name_lower, artists_display_lower,
                album_id, album_name_lower, popularity, json_data, updated_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
            ON CONFLICT(id) DO UPDATE SET
                uri = excluded.uri,
                name = excluded.name,
                name_lower = excluded.name_lower,
                artists_display_lower = excluded.artists_display_lower,
                album_id = COALESCE(excluded.album_id, tracks.album_id),
                album_name_lower = COALESCE(excluded.album_name_lower, tracks.album_name_lower),
                popularity = excluded.popularity,
                json_data = excluded.json_data,
                updated_at = excluded.updated_at
            "#,
        )
        .map_err(map_sqlite_err)?;

    for track in tracks {
        let json = serde_json::to_string(track).map_err(map_serde_err)?;
        let name_lower = track.name.to_lowercase();
        let artists_display_lower = track.artists_display().to_lowercase();
        let album_id = track
            .album
            .as_ref()
            .map(|a| a.id.as_str())
            .or_else(|| album_fallback.map(|fb| fb.id));
        let album_name_lower = track
            .album
            .as_ref()
            .map(|a| a.name.to_lowercase())
            .or_else(|| album_fallback.map(|fb| fb.name.to_lowercase()));
        let popularity = i64::from(track.popularity.unwrap_or(0));

        stmt.execute(params![
            track.id,
            track.uri,
            track.name,
            name_lower,
            artists_display_lower,
            album_id,
            album_name_lower,
            popularity,
            json,
            updated_at,
        ])
        .map_err(map_sqlite_err)?;
    }

    Ok(())
}

fn configure_connection(conn: &Connection, file_backed: bool) -> Result<()> {
    conn.busy_timeout(std::time::Duration::from_millis(5000))
        .map_err(map_sqlite_err)?;

    if file_backed {
        conn.pragma_update(None, "journal_mode", "WAL")
            .map_err(map_sqlite_err)?;
        conn.pragma_update(None, "synchronous", "NORMAL")
            .map_err(map_sqlite_err)?;
    }

    conn.pragma_update(None, "foreign_keys", "ON")
        .map_err(map_sqlite_err)?;
    conn.pragma_update(None, "temp_store", "MEMORY")
        .map_err(map_sqlite_err)?;

    Ok(())
}

fn run_migrations(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        r#"
        CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY,
            applied_at INTEGER NOT NULL
        );
        "#,
    )
    .map_err(map_sqlite_err)?;

    let current_version: u32 = conn
        .query_row(
            "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
            [],
            |row| row.get(0),
        )
        .map_err(map_sqlite_err)?;

    for &(version, sql) in MIGRATIONS {
        if version > current_version {
            conn.execute_batch("BEGIN IMMEDIATE;")
                .map_err(map_sqlite_err)?;
            let apply_res = (|| -> std::result::Result<(), rusqlite::Error> {
                conn.execute_batch(sql)?;
                conn.execute(
                    "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, ?2)",
                    params![version, Utc::now().timestamp()],
                )?;
                conn.execute_batch("COMMIT;")?;
                Ok(())
            })();

            if let Err(err) = apply_res {
                let _ = conn.execute_batch("ROLLBACK;");
                return Err(map_sqlite_err(err));
            }
        }
    }

    Ok(())
}

fn escape_like_pattern(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '\\' | '%' | '_' => {
                out.push('\\');
                out.push(ch);
            }
            other => out.push(other),
        }
    }
    out
}

fn sibling_sqlite_file(db_path: &Path, suffix: &str) -> PathBuf {
    let mut os_str = db_path.as_os_str().to_os_string();
    os_str.push(suffix);
    PathBuf::from(os_str)
}

fn map_sqlite_err(err: rusqlite::Error) -> SourcetifyError {
    SourcetifyError::Cache(format!("SQLite error: {err}"))
}

fn map_serde_err(err: serde_json::Error) -> SourcetifyError {
    SourcetifyError::Serialization(format!("Cache JSON codec error: {err}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use sourcetify_core::{ArtistSummary, ImageAsset};
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_COUNTER: AtomicU64 = AtomicU64::new(1);

    fn temp_db_path(label: &str) -> PathBuf {
        let id = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir()
            .join(format!(
                "sourcetify_db_test_{label}_{}_{id}",
                std::process::id()
            ))
            .join("cache.db")
    }

    fn sample_artist(id: &str, name: &str) -> ArtistSummary {
        ArtistSummary {
            id: id.into(),
            uri: format!("spotify:artist:{id}"),
            name: name.into(),
        }
    }

    fn sample_track(id: &str, name: &str, artist: &str, album_name: &str, pop: u8) -> Track {
        Track {
            id: id.into(),
            uri: format!("spotify:track:{id}"),
            name: name.into(),
            artists: vec![sample_artist(&format!("art_{id}"), artist)],
            album: Some(AlbumSummary {
                id: format!("alb_{id}"),
                uri: format!("spotify:album:alb_{id}"),
                name: album_name.into(),
                images: vec![ImageAsset {
                    url: format!("https://cdn.example/{id}.jpg"),
                    width: Some(640),
                    height: Some(640),
                }],
                release_date: Some("2025-02-01".into()),
                artists: vec![sample_artist(&format!("art_{id}"), artist)],
            }),
            duration_ms: 195_000,
            track_number: 1,
            disc_number: 1,
            explicit: false,
            is_playable: true,
            is_local: false,
            popularity: Some(pop),
            added_at: None,
        }
    }

    fn sample_playlist(id: &str, name: &str, desc: Option<&str>) -> Playlist {
        Playlist {
            id: id.into(),
            uri: format!("spotify:playlist:{id}"),
            name: name.into(),
            description: desc.map(str::to_string),
            owner_id: "owner1".into(),
            owner_display_name: Some("Afons".into()),
            images: vec![],
            total_tracks: 12,
            is_public: Some(true),
            is_collaborative: false,
            snapshot_id: Some("snap1".into()),
        }
    }

    #[tokio::test]
    async fn in_memory_migrations_are_idempotent() {
        let db = SqliteCache::open_in_memory().expect("open in-memory db");
        assert_eq!(db.schema_version().await.unwrap(), LATEST_SCHEMA_VERSION);

        // Re-running migrations on an already-migrated connection is a no-op.
        db.with_conn(|conn| run_migrations(conn)).await.unwrap();
        assert_eq!(db.schema_version().await.unwrap(), LATEST_SCHEMA_VERSION);
    }

    #[tokio::test]
    async fn file_backed_db_uses_wal_mode_and_reports_size() {
        let db_path = temp_db_path("wal");
        let parent = db_path.parent().unwrap().to_path_buf();

        let db = SqliteCache::open(&db_path).expect("open file-backed db");
        let mode = db.journal_mode().await.unwrap();
        assert_eq!(mode.to_lowercase(), "wal");

        db.upsert_playlists(&[sample_playlist("p1", "Coding Flow", Some("120fps focus"))])
            .await
            .unwrap();
        assert!(db.size_bytes().await.unwrap() > 0);

        drop(db);
        let _ = std::fs::remove_dir_all(parent);
    }

    #[tokio::test]
    async fn playlists_and_paginated_playlist_tracks_roundtrip() {
        let db = SqliteCache::open_in_memory().unwrap();
        let playlists = vec![
            sample_playlist("p2", "Late Night Synth", None),
            sample_playlist("p1", "Morning Coffee", Some("Acoustic")),
        ];
        db.upsert_playlists(&playlists).await.unwrap();

        let loaded = db.get_playlists().await.unwrap();
        assert_eq!(loaded, playlists);

        let tracks = vec![
            sample_track("t1", "First Light", "Ferris", "Zero Cost", 80),
            sample_track("t2", "Second Wind", "Crab", "Borrow Checker", 90),
            sample_track("t1", "First Light", "Ferris", "Zero Cost", 80), // duplicate track in playlist
        ];
        db.upsert_playlist_tracks("p2", &tracks).await.unwrap();

        let page1 = db.get_playlist_tracks("p2", 2, 0).await.unwrap();
        assert_eq!(page1.total, 3);
        assert_eq!(page1.items.len(), 2);
        assert!(page1.has_next);
        assert_eq!(page1.items[0].id, "t1");
        assert_eq!(page1.items[1].id, "t2");

        let page2 = db.get_playlist_tracks("p2", 2, 2).await.unwrap();
        assert_eq!(page2.total, 3);
        assert_eq!(page2.items.len(), 1);
        assert!(!page2.has_next);
        assert_eq!(page2.items[0].id, "t1");
    }

    #[tokio::test]
    async fn liked_tracks_and_album_roundtrip() {
        let db = SqliteCache::open_in_memory().unwrap();
        let liked = vec![
            sample_track("l1", "Liked One", "Artist A", "Album A", 75),
            sample_track("l2", "Liked Two", "Artist B", "Album B", 95),
        ];
        db.upsert_liked_tracks(&liked).await.unwrap();

        let page = db.get_liked_tracks(10, 0).await.unwrap();
        assert_eq!(page.total, 2);
        assert!(!page.has_next);
        assert_eq!(page.items, liked);

        let album = Album {
            id: "al99".into(),
            uri: "spotify:album:al99".into(),
            name: "Oxide Dreams".into(),
            album_type: Some("album".into()),
            artists: vec![sample_artist("a99", "Oxide")],
            images: vec![],
            release_date: Some("2026-01-01".into()),
            total_tracks: 1,
            tracks: vec![Track {
                album: None,
                ..sample_track(
                    "at1",
                    "Track Without Embedded Album",
                    "Oxide",
                    "Ignored",
                    88,
                )
            }],
        };
        db.upsert_album(&album).await.unwrap();
        let loaded_album = db.get_album("al99").await.unwrap().expect("album exists");
        assert_eq!(loaded_album, album);
        assert!(db.get_album("missing").await.unwrap().is_none());
    }

    #[tokio::test]
    async fn local_search_matches_case_insensitively_and_escapes_wildcards() {
        let db = SqliteCache::open_in_memory().unwrap();
        db.upsert_playlists(&[
            sample_playlist("p1", "100% Pure Rust", Some("Zero GC")),
            sample_playlist("p2", "Chillhop Beats", Some("Lo-fi")),
        ])
        .await
        .unwrap();

        db.upsert_liked_tracks(&[
            sample_track("t1", "100% Focus", "Ferris", "Oxide", 60),
            sample_track("t2", "Midnight_Drive", "Neon Rider", "Synth", 99),
            sample_track("t3", "Rustacean Anthem", "Cargo", "Crate", 85),
        ])
        .await
        .unwrap();

        // Substring case-insensitive search
        let res = db.search_local("rust", 10).await.unwrap();
        assert!(res.is_local_cache);
        assert_eq!(res.tracks.len(), 1);
        assert_eq!(res.tracks[0].id, "t3");
        assert_eq!(res.playlists.len(), 1);
        assert_eq!(res.playlists[0].id, "p1");

        // Wildcard '%' must be escaped so "100%" does not match everything
        let pct_res = db.search_local("100%", 10).await.unwrap();
        assert_eq!(pct_res.tracks.len(), 1);
        assert_eq!(pct_res.tracks[0].id, "t1");
        assert_eq!(pct_res.playlists.len(), 1);
        assert_eq!(pct_res.playlists[0].id, "p1");

        // Wildcard '_' must be escaped
        let underscore_res = db.search_local("midnight_d", 10).await.unwrap();
        assert_eq!(underscore_res.tracks.len(), 1);
        assert_eq!(underscore_res.tracks[0].id, "t2");

        // Empty query returns empty results cleanly
        let empty = db.search_local("   ", 10).await.unwrap();
        assert!(empty.tracks.is_empty());
        assert!(empty.playlists.is_empty());
        assert!(empty.is_local_cache);
    }

    #[tokio::test]
    async fn clear_metadata_empties_all_tables() {
        let db = SqliteCache::open_in_memory().unwrap();
        db.upsert_playlists(&[sample_playlist("p1", "Mix", None)])
            .await
            .unwrap();
        db.upsert_liked_tracks(&[sample_track("t1", "Song", "Art", "Alb", 50)])
            .await
            .unwrap();

        db.clear_metadata().await.unwrap();
        assert!(db.get_playlists().await.unwrap().is_empty());
        assert_eq!(db.get_liked_tracks(10, 0).await.unwrap().total, 0);
        assert_eq!(db.schema_version().await.unwrap(), LATEST_SCHEMA_VERSION);
    }

    #[tokio::test]
    async fn local_search_over_10000_synthetic_tracks_is_fast_and_accurate() {
        let db = SqliteCache::open_in_memory().unwrap();

        let mut tracks = Vec::with_capacity(10_000);
        for idx in 0..10_000_usize {
            let (title, artist, album) = if idx == 4242 {
                (
                    "Quantum Horizon".to_string(),
                    "Ferris Ensemble".to_string(),
                    "Zero Allocation".to_string(),
                )
            } else if idx == 7777 {
                (
                    "Quantum Echoes".to_string(),
                    "Crate Diggers".to_string(),
                    "Lifetime Waves".to_string(),
                )
            } else {
                (
                    format!("Synthetic Track #{idx:05}"),
                    format!("Artist Group {}", idx % 200),
                    format!("Album Vol {}", idx % 500),
                )
            };
            tracks.push(sample_track(
                &format!("t_{idx:05}"),
                &title,
                &artist,
                &album,
                (idx % 100) as u8,
            ));
        }

        db.upsert_playlist_tracks("demo_10k", &tracks)
            .await
            .unwrap();

        let start = std::time::Instant::now();
        let results = db.search_local("quantum", 25).await.unwrap();
        let elapsed = start.elapsed();

        assert!(results.is_local_cache);
        assert_eq!(results.tracks.len(), 2);
        let ids: Vec<&str> = results.tracks.iter().map(|t| t.id.as_str()).collect();
        assert!(ids.contains(&"t_04242"));
        assert!(ids.contains(&"t_07777"));

        let artist_start = std::time::Instant::now();
        let artist_results = db.search_local("Artist Group 42", 100).await.unwrap();
        let artist_elapsed = artist_start.elapsed();
        assert_eq!(artist_results.tracks.len(), 49);

        // Even in unoptimized debug builds, SQLite search over 10k rows should finish well under 50ms.
        assert!(
            elapsed < std::time::Duration::from_millis(100),
            "10k track search took too long: {elapsed:?}"
        );
        assert!(
            artist_elapsed < std::time::Duration::from_millis(100),
            "10k artist search took too long: {artist_elapsed:?}"
        );
    }
}
