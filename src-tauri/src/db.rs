use parking_lot::Mutex;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    pub id: String,
    pub path: String,
    pub title: String,
    pub artist: String,
    pub album_artist: String,
    pub album: String,
    pub track_number: i64,
    pub disc_number: i64,
    pub year: i64,
    pub genre: String,
    pub duration_ms: i64,
    pub codec: String,
    pub bit_depth: i64,
    pub sample_rate: i64,
    pub bitrate_kbps: i64,
    pub channels: i64,
    pub file_size: i64,
    pub cover_hash: Option<String>,
    pub mtime: i64,
    pub is_favorite: bool,
    pub play_count: i64,
    pub last_played_at: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Playlist {
    pub id: String,
    pub name: String,
    pub created_at: i64,
    pub track_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CachedLyrics {
    pub track_id: String,
    pub synced_lrc: Option<String>,
    pub plain_lyrics: Option<String>,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibrarySnapshot {
    pub tracks: Vec<Track>,
    pub playlists: Vec<Playlist>,
    pub folders: Vec<String>,
}

pub struct Database {
    conn: Mutex<Connection>,
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

impl Database {
    pub fn open(path: &Path) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("create db dir: {e}"))?;
        }
        let conn = Connection::open(path).map_err(|e| format!("open sqlite: {e}"))?;
        let db = Self {
            conn: Mutex::new(conn),
        };
        db.init_schema()?;
        db.seed_default_folder()?;
        Ok(db)
    }

    #[cfg(test)]
    pub fn open_in_memory() -> Result<Self, String> {
        let conn = Connection::open_in_memory().map_err(|e| format!("open mem sqlite: {e}"))?;
        let db = Self {
            conn: Mutex::new(conn),
        };
        db.init_schema()?;
        Ok(db)
    }

    fn init_schema(&self) -> Result<(), String> {
        let conn = self.conn.lock();
        conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            PRAGMA foreign_keys = ON;

            CREATE TABLE IF NOT EXISTS folders (
                path TEXT PRIMARY KEY,
                added_at INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS tracks (
                id TEXT PRIMARY KEY,
                path TEXT UNIQUE NOT NULL,
                title TEXT NOT NULL,
                artist TEXT NOT NULL,
                album_artist TEXT NOT NULL,
                album TEXT NOT NULL,
                track_number INTEGER NOT NULL DEFAULT 0,
                disc_number INTEGER NOT NULL DEFAULT 1,
                year INTEGER NOT NULL DEFAULT 0,
                genre TEXT NOT NULL DEFAULT '',
                duration_ms INTEGER NOT NULL DEFAULT 0,
                codec TEXT NOT NULL DEFAULT 'FLAC',
                bit_depth INTEGER NOT NULL DEFAULT 16,
                sample_rate INTEGER NOT NULL DEFAULT 44100,
                bitrate_kbps INTEGER NOT NULL DEFAULT 0,
                channels INTEGER NOT NULL DEFAULT 2,
                file_size INTEGER NOT NULL DEFAULT 0,
                cover_hash TEXT,
                mtime INTEGER NOT NULL DEFAULT 0,
                is_favorite INTEGER NOT NULL DEFAULT 0,
                play_count INTEGER NOT NULL DEFAULT 0,
                last_played_at INTEGER
            );

            CREATE INDEX IF NOT EXISTS idx_tracks_album ON tracks(album_artist, album, disc_number, track_number);

            CREATE TABLE IF NOT EXISTS playlists (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                created_at INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS playlist_tracks (
                playlist_id TEXT NOT NULL,
                track_id TEXT NOT NULL,
                position INTEGER NOT NULL,
                PRIMARY KEY (playlist_id, track_id),
                FOREIGN KEY (playlist_id) REFERENCES playlists(id) ON DELETE CASCADE,
                FOREIGN KEY (track_id) REFERENCES tracks(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS lyrics_cache (
                track_id TEXT PRIMARY KEY,
                synced_lrc TEXT,
                plain_lyrics TEXT,
                source TEXT NOT NULL,
                fetched_at INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );
            ",
        )
        .map_err(|e| format!("init schema: {e}"))?;
        Ok(())
    }

    fn seed_default_folder(&self) -> Result<(), String> {
        let conn = self.conn.lock();
        let seeded: Option<String> = conn
            .query_row(
                "SELECT value FROM settings WHERE key = 'seeded_default_folder'",
                [],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| format!("check seed flag: {e}"))?;

        if seeded.is_none() {
            if let Some(default_dir) = directories::UserDirs::new()
                .and_then(|u| u.audio_dir().map(|p| p.to_path_buf()))
            {
                if default_dir.is_dir() {
                    let folder = default_dir.to_string_lossy().to_string();
                    conn.execute(
                        "INSERT OR IGNORE INTO folders(path, added_at) VALUES(?1, ?2)",
                        params![folder, now_ms()],
                    )
                    .map_err(|e| format!("seed default audio dir: {e}"))?;
                }
            }
            conn.execute(
                "INSERT OR REPLACE INTO settings(key, value) VALUES('seeded_default_folder', '1')",
                [],
            )
            .map_err(|e| format!("mark seed flag: {e}"))?;
        }
        Ok(())
    }

    pub fn list_folders(&self) -> Result<Vec<String>, String> {
        let conn = self.conn.lock();
        let mut stmt = conn
            .prepare("SELECT path FROM folders ORDER BY added_at ASC")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| r.get::<_, String>(0))
            .map_err(|e| e.to_string())?;
        Ok(rows.filter_map(Result::ok).collect())
    }

    pub fn add_folder(&self, path: &str) -> Result<(), String> {
        let conn = self.conn.lock();
        conn.execute(
            "INSERT OR IGNORE INTO folders(path, added_at) VALUES(?1, ?2)",
            params![path, now_ms()],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn remove_folder(&self, path: &str) -> Result<(), String> {
        let conn = self.conn.lock();
        conn.execute("DELETE FROM folders WHERE path = ?1", params![path])
            .map_err(|e| e.to_string())?;
        let prefix = format!("{}\\", path.trim_end_matches('\\'));
        conn.execute(
            "DELETE FROM tracks WHERE lower(path) LIKE lower(?1)",
            params![format!("{prefix}%")],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn existing_file_fingerprints(&self) -> Result<std::collections::HashMap<String, (i64, i64, Option<String>)>, String> {
        let conn = self.conn.lock();
        let mut stmt = conn
            .prepare("SELECT path, mtime, file_size, cover_hash FROM tracks")
            .map_err(|e| e.to_string())?;
        let mut map = std::collections::HashMap::new();
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    (
                        r.get::<_, i64>(1)?,
                        r.get::<_, i64>(2)?,
                        r.get::<_, Option<String>>(3)?,
                    ),
                ))
            })
            .map_err(|e| e.to_string())?;
        for r in rows.flatten() {
            map.insert(r.0, r.1);
        }
        Ok(map)
    }

    pub fn upsert_tracks(&self, tracks: &[Track]) -> Result<(), String> {
        let mut conn = self.conn.lock();
        let tx = conn.transaction().map_err(|e| e.to_string())?;
        {
            let mut stmt = tx
                .prepare(
                    "INSERT INTO tracks (
                        id, path, title, artist, album_artist, album,
                        track_number, disc_number, year, genre, duration_ms,
                        codec, bit_depth, sample_rate, bitrate_kbps, channels,
                        file_size, cover_hash, mtime
                    ) VALUES (
                        ?1, ?2, ?3, ?4, ?5, ?6,
                        ?7, ?8, ?9, ?10, ?11,
                        ?12, ?13, ?14, ?15, ?16,
                        ?17, ?18, ?19
                    )
                    ON CONFLICT(path) DO UPDATE SET
                        id = excluded.id,
                        title = excluded.title,
                        artist = excluded.artist,
                        album_artist = excluded.album_artist,
                        album = excluded.album,
                        track_number = excluded.track_number,
                        disc_number = excluded.disc_number,
                        year = excluded.year,
                        genre = excluded.genre,
                        duration_ms = excluded.duration_ms,
                        codec = excluded.codec,
                        bit_depth = excluded.bit_depth,
                        sample_rate = excluded.sample_rate,
                        bitrate_kbps = excluded.bitrate_kbps,
                        channels = excluded.channels,
                        file_size = excluded.file_size,
                        cover_hash = excluded.cover_hash,
                        mtime = excluded.mtime",
                )
                .map_err(|e| e.to_string())?;
            for t in tracks {
                stmt.execute(params![
                    t.id,
                    t.path,
                    t.title,
                    t.artist,
                    t.album_artist,
                    t.album,
                    t.track_number,
                    t.disc_number,
                    t.year,
                    t.genre,
                    t.duration_ms,
                    t.codec,
                    t.bit_depth,
                    t.sample_rate,
                    t.bitrate_kbps,
                    t.channels,
                    t.file_size,
                    t.cover_hash,
                    t.mtime,
                ])
                .map_err(|e| e.to_string())?;
            }
        }
        tx.commit().map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn prune_missing_tracks(&self, present_paths: &HashSet<String>) -> Result<usize, String> {
        let mut conn = self.conn.lock();
        let existing: Vec<String> = {
            let mut stmt = conn
                .prepare("SELECT path FROM tracks")
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map([], |r| r.get::<_, String>(0))
                .map_err(|e| e.to_string())?;
            rows.filter_map(Result::ok).collect()
        };
        let to_delete: Vec<String> = existing
            .into_iter()
            .filter(|p| !present_paths.contains(p))
            .collect();
        let count = to_delete.len();
        if count > 0 {
            let tx = conn.transaction().map_err(|e| e.to_string())?;
            for p in &to_delete {
                tx.execute("DELETE FROM tracks WHERE path = ?1", params![p])
                    .map_err(|e| e.to_string())?;
            }
            tx.commit().map_err(|e| e.to_string())?;
        }
        Ok(count)
    }

    pub fn get_all_tracks(&self) -> Result<Vec<Track>, String> {
        let conn = self.conn.lock();
        let mut stmt = conn
            .prepare(
                "SELECT id, path, title, artist, album_artist, album,
                        track_number, disc_number, year, genre, duration_ms,
                        codec, bit_depth, sample_rate, bitrate_kbps, channels,
                        file_size, cover_hash, mtime, is_favorite, play_count, last_played_at
                 FROM tracks
                 ORDER BY album_artist COLLATE NOCASE ASC,
                          year ASC,
                          album COLLATE NOCASE ASC,
                          disc_number ASC,
                          track_number ASC,
                          title COLLATE NOCASE ASC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok(Track {
                    id: r.get(0)?,
                    path: r.get(1)?,
                    title: r.get(2)?,
                    artist: r.get(3)?,
                    album_artist: r.get(4)?,
                    album: r.get(5)?,
                    track_number: r.get(6)?,
                    disc_number: r.get(7)?,
                    year: r.get(8)?,
                    genre: r.get(9)?,
                    duration_ms: r.get(10)?,
                    codec: r.get(11)?,
                    bit_depth: r.get(12)?,
                    sample_rate: r.get(13)?,
                    bitrate_kbps: r.get(14)?,
                    channels: r.get(15)?,
                    file_size: r.get(16)?,
                    cover_hash: r.get(17)?,
                    mtime: r.get(18)?,
                    is_favorite: r.get::<_, i64>(19)? != 0,
                    play_count: r.get(20)?,
                    last_played_at: r.get(21)?,
                })
            })
            .map_err(|e| e.to_string())?;
        Ok(rows.filter_map(Result::ok).collect())
    }

    pub fn get_track_by_id(&self, track_id: &str) -> Result<Option<Track>, String> {
        let conn = self.conn.lock();
        conn.query_row(
            "SELECT id, path, title, artist, album_artist, album,
                    track_number, disc_number, year, genre, duration_ms,
                    codec, bit_depth, sample_rate, bitrate_kbps, channels,
                    file_size, cover_hash, mtime, is_favorite, play_count, last_played_at
             FROM tracks WHERE id = ?1",
            params![track_id],
            |r| {
                Ok(Track {
                    id: r.get(0)?,
                    path: r.get(1)?,
                    title: r.get(2)?,
                    artist: r.get(3)?,
                    album_artist: r.get(4)?,
                    album: r.get(5)?,
                    track_number: r.get(6)?,
                    disc_number: r.get(7)?,
                    year: r.get(8)?,
                    genre: r.get(9)?,
                    duration_ms: r.get(10)?,
                    codec: r.get(11)?,
                    bit_depth: r.get(12)?,
                    sample_rate: r.get(13)?,
                    bitrate_kbps: r.get(14)?,
                    channels: r.get(15)?,
                    file_size: r.get(16)?,
                    cover_hash: r.get(17)?,
                    mtime: r.get(18)?,
                    is_favorite: r.get::<_, i64>(19)? != 0,
                    play_count: r.get(20)?,
                    last_played_at: r.get(21)?,
                })
            },
        )
        .optional()
        .map_err(|e| e.to_string())
    }

    pub fn toggle_favorite(&self, track_id: &str) -> Result<bool, String> {
        let conn = self.conn.lock();
        let current: i64 = conn
            .query_row(
                "SELECT is_favorite FROM tracks WHERE id = ?1",
                params![track_id],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())?;
        let next = if current == 0 { 1 } else { 0 };
        conn.execute(
            "UPDATE tracks SET is_favorite = ?1 WHERE id = ?2",
            params![next, track_id],
        )
        .map_err(|e| e.to_string())?;
        Ok(next != 0)
    }

    pub fn record_play(&self, track_id: &str) -> Result<(), String> {
        let conn = self.conn.lock();
        conn.execute(
            "UPDATE tracks SET play_count = play_count + 1, last_played_at = ?1 WHERE id = ?2",
            params![now_ms(), track_id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn list_playlists(&self) -> Result<Vec<Playlist>, String> {
        let conn = self.conn.lock();
        let mut stmt = conn
            .prepare("SELECT id, name, created_at FROM playlists ORDER BY created_at ASC")
            .map_err(|e| e.to_string())?;
        let base: Vec<(String, String, i64)> = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .map_err(|e| e.to_string())?
            .filter_map(Result::ok)
            .collect();

        let mut tstmt = conn
            .prepare("SELECT track_id FROM playlist_tracks WHERE playlist_id = ?1 ORDER BY position ASC")
            .map_err(|e| e.to_string())?;
        let mut out = Vec::with_capacity(base.len());
        for (id, name, created_at) in base {
            let track_ids: Vec<String> = tstmt
                .query_map(params![id], |r| r.get(0))
                .map_err(|e| e.to_string())?
                .filter_map(Result::ok)
                .collect();
            out.push(Playlist {
                id,
                name,
                created_at,
                track_ids,
            });
        }
        Ok(out)
    }

    pub fn create_playlist(&self, name: &str) -> Result<Playlist, String> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err("Playlist name cannot be empty".into());
        }
        let created_at = now_ms();
        let id = format!("pl_{created_at}");
        let conn = self.conn.lock();
        conn.execute(
            "INSERT INTO playlists(id, name, created_at) VALUES(?1, ?2, ?3)",
            params![id, trimmed, created_at],
        )
        .map_err(|e| e.to_string())?;
        Ok(Playlist {
            id,
            name: trimmed.to_string(),
            created_at,
            track_ids: vec![],
        })
    }

    pub fn rename_playlist(&self, id: &str, name: &str) -> Result<(), String> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err("Playlist name cannot be empty".into());
        }
        let conn = self.conn.lock();
        conn.execute(
            "UPDATE playlists SET name = ?1 WHERE id = ?2",
            params![trimmed, id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn delete_playlist(&self, id: &str) -> Result<(), String> {
        let conn = self.conn.lock();
        conn.execute("DELETE FROM playlists WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn add_track_to_playlist(&self, playlist_id: &str, track_id: &str) -> Result<(), String> {
        let conn = self.conn.lock();
        let max_pos: i64 = conn
            .query_row(
                "SELECT COALESCE(MAX(position), -1) FROM playlist_tracks WHERE playlist_id = ?1",
                params![playlist_id],
                |r| r.get(0),
            )
            .unwrap_or(-1);
        conn.execute(
            "INSERT OR IGNORE INTO playlist_tracks(playlist_id, track_id, position) VALUES(?1, ?2, ?3)",
            params![playlist_id, track_id, max_pos + 1],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn remove_track_from_playlist(
        &self,
        playlist_id: &str,
        track_id: &str,
    ) -> Result<(), String> {
        let conn = self.conn.lock();
        conn.execute(
            "DELETE FROM playlist_tracks WHERE playlist_id = ?1 AND track_id = ?2",
            params![playlist_id, track_id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>, String> {
        let conn = self.conn.lock();
        conn.query_row(
            "SELECT value FROM settings WHERE key = ?1",
            params![key],
            |r| r.get(0),
        )
        .optional()
        .map_err(|e| e.to_string())
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), String> {
        let conn = self.conn.lock();
        conn.execute(
            "INSERT OR REPLACE INTO settings(key, value) VALUES(?1, ?2)",
            params![key, value],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn get_all_settings(&self) -> Result<std::collections::HashMap<String, String>, String> {
        let conn = self.conn.lock();
        let mut stmt = conn
            .prepare("SELECT key, value FROM settings")
            .map_err(|e| e.to_string())?;
        let mut map = std::collections::HashMap::new();
        let rows = stmt
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
            .map_err(|e| e.to_string())?;
        for r in rows.flatten() {
            map.insert(r.0, r.1);
        }
        Ok(map)
    }

    pub fn get_cached_lyrics(&self, track_id: &str) -> Result<Option<CachedLyrics>, String> {
        let conn = self.conn.lock();
        conn.query_row(
            "SELECT track_id, synced_lrc, plain_lyrics, source FROM lyrics_cache WHERE track_id = ?1",
            params![track_id],
            |r| {
                Ok(CachedLyrics {
                    track_id: r.get(0)?,
                    synced_lrc: r.get(1)?,
                    plain_lyrics: r.get(2)?,
                    source: r.get(3)?,
                })
            },
        )
        .optional()
        .map_err(|e| e.to_string())
    }

    pub fn save_cached_lyrics(
        &self,
        track_id: &str,
        synced_lrc: Option<&str>,
        plain_lyrics: Option<&str>,
        source: &str,
    ) -> Result<(), String> {
        let conn = self.conn.lock();
        conn.execute(
            "INSERT OR REPLACE INTO lyrics_cache(track_id, synced_lrc, plain_lyrics, source, fetched_at)
             VALUES(?1, ?2, ?3, ?4, ?5)",
            params![track_id, synced_lrc, plain_lyrics, source, now_ms()],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_track(id: &str, path: &str) -> Track {
        Track {
            id: id.into(),
            path: path.into(),
            title: "Test Song".into(),
            artist: "Test Artist".into(),
            album_artist: "Test Artist".into(),
            album: "Test Album".into(),
            track_number: 1,
            disc_number: 1,
            year: 2025,
            genre: "Pop".into(),
            duration_ms: 180_000,
            codec: "FLAC".into(),
            bit_depth: 24,
            sample_rate: 96000,
            bitrate_kbps: 2800,
            channels: 2,
            file_size: 40_000_000,
            cover_hash: None,
            mtime: 12345,
            is_favorite: false,
            play_count: 0,
            last_played_at: None,
        }
    }

    #[test]
    fn db_track_and_playlist_crud() {
        let db = Database::open_in_memory().unwrap();
        let t = sample_track("t1", r"C:\Music\Test\01 - Song.flac");
        db.upsert_tracks(&[t]).unwrap();

        let tracks = db.get_all_tracks().unwrap();
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].sample_rate, 96000);
        assert!(!tracks[0].is_favorite);

        assert!(db.toggle_favorite("t1").unwrap());
        assert!(db.get_track_by_id("t1").unwrap().unwrap().is_favorite);

        let pl = db.create_playlist("Hi-Res").unwrap();
        db.add_track_to_playlist(&pl.id, "t1").unwrap();
        let lists = db.list_playlists().unwrap();
        assert_eq!(lists.len(), 1);
        assert_eq!(lists[0].track_ids, vec!["t1"]);

        db.remove_track_from_playlist(&pl.id, "t1").unwrap();
        assert!(db.list_playlists().unwrap()[0].track_ids.is_empty());

        db.delete_playlist(&pl.id).unwrap();
        assert!(db.list_playlists().unwrap().is_empty());
    }
}
