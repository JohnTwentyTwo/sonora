use crate::db::{Database, Track};
use crate::lyrics::sha1_hex16;
use lofty::picture::MimeType;
use lofty::prelude::*;
use lofty::probe::Probe;
use serde::Serialize;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
use tauri::{AppHandle, Emitter};
use walkdir::WalkDir;

const AUDIO_EXTS: &[&str] = &["flac", "wav", "m4a", "alac", "mp3", "aac", "ogg", "opus"];
const COVER_CANDIDATES: &[&str] = &[
    "cover.jpg",
    "cover.jpeg",
    "cover.png",
    "cover.webp",
    "folder.jpg",
    "folder.jpeg",
    "folder.png",
    "front.jpg",
    "front.png",
];

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanProgress {
    pub scanned: usize,
    pub total: usize,
    pub current: String,
    pub done: bool,
}

fn is_audio_file(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|s| AUDIO_EXTS.contains(&s.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

fn mime_to_ext(mime: Option<&MimeType>) -> &'static str {
    match mime {
        Some(MimeType::Png) => "png",
        Some(MimeType::Gif) => "gif",
        Some(MimeType::Unknown(s)) if s.to_ascii_lowercase().contains("webp") => "webp",
        _ => "jpg",
    }
}

fn save_cover_bytes(covers_dir: &Path, bytes: &[u8], ext: &str) -> Option<String> {
    if bytes.is_empty() {
        return None;
    }
    let hash = sha1_hex16(bytes);
    let filename = format!("{hash}.{ext}");
    let out = covers_dir.join(&filename);
    if !out.exists() {
        let _ = std::fs::create_dir_all(covers_dir);
        if std::fs::write(&out, bytes).is_err() {
            return None;
        }
    }
    Some(filename)
}

fn find_folder_cover(dir: &Path, covers_dir: &Path) -> Option<String> {
    for name in COVER_CANDIDATES {
        let cand = dir.join(name);
        if cand.is_file() {
            if let Ok(bytes) = std::fs::read(&cand) {
                let ext = cand
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("jpg")
                    .to_ascii_lowercase();
                let norm = if ext == "jpeg" { "jpg" } else { &ext };
                return save_cover_bytes(covers_dir, &bytes, norm);
            }
        }
    }
    None
}

fn fallback_from_filename(path: &Path) -> (String, String) {
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Unknown")
        .trim();
    // Strip leading track number like "01 - " or "1. "
    let stripped = stem
        .trim_start_matches(|c: char| c.is_ascii_digit())
        .trim_start_matches([' ', '-', '.', '_']);
    let clean = if stripped.is_empty() { stem } else { stripped };
    if let Some((a, t)) = clean.split_once(" - ") {
        (t.trim().to_string(), a.trim().to_string())
    } else {
        (clean.to_string(), "Unknown Artist".to_string())
    }
}

fn codec_label(path: &Path, file_type: lofty::file::FileType) -> String {
    match file_type {
        lofty::file::FileType::Flac => "FLAC".into(),
        lofty::file::FileType::Wav => "WAV".into(),
        lofty::file::FileType::Mpeg => "MP3".into(),
        lofty::file::FileType::Opus => "OPUS".into(),
        lofty::file::FileType::Vorbis => "OGG".into(),
        lofty::file::FileType::Mp4 => {
            if path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("alac"))
            {
                "ALAC".into()
            } else {
                "AAC/ALAC".into()
            }
        }
        _ => path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("AUDIO")
            .to_ascii_uppercase(),
    }
}

fn parse_track(path: &Path, covers_dir: &Path, file_size: i64, mtime: i64) -> Track {
    let path_str = path.to_string_lossy().to_string();
    let id = sha1_hex16(path_str.to_lowercase().as_bytes());
    let (title_fb, artist_fb) = fallback_from_filename(path);

    let mut title = title_fb;
    let mut artist = artist_fb;
    let mut album_artist = String::new();
    let mut album = "Unknown Album".to_string();
    let mut track_number: i64 = 0;
    let mut disc_number: i64 = 1;
    let mut year: i64 = 0;
    let mut genre = String::new();
    let mut duration_ms: i64 = 0;
    let mut codec = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("AUDIO")
        .to_ascii_uppercase();
    let mut bit_depth: i64 = 16;
    let mut sample_rate: i64 = 44100;
    let mut bitrate_kbps: i64 = 0;
    let mut channels: i64 = 2;
    let mut cover_hash: Option<String> = None;

    if let Ok(probe) = Probe::open(path) {
        if let Ok(tagged) = probe.read() {
            codec = codec_label(path, tagged.file_type());
            let props = tagged.properties();
            duration_ms = props.duration().as_millis() as i64;
            if let Some(sr) = props.sample_rate() {
                sample_rate = sr as i64;
            }
            if let Some(bd) = props.bit_depth() {
                bit_depth = bd as i64;
            }
            if let Some(br) = props.audio_bitrate() {
                bitrate_kbps = br as i64;
            }
            if let Some(ch) = props.channels() {
                channels = ch as i64;
            }

            if let Some(tag) = tagged.primary_tag().or_else(|| tagged.first_tag()) {
                if let Some(v) = tag.title().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()) {
                    title = v;
                }
                if let Some(v) = tag.artist().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()) {
                    artist = v;
                }
                if let Some(v) = tag
                    .get_string(&ItemKey::AlbumArtist)
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                {
                    album_artist = v;
                }
                if let Some(v) = tag.album().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()) {
                    album = v;
                }
                if let Some(v) = tag.track() {
                    track_number = v as i64;
                }
                if let Some(v) = tag.disk() {
                    disc_number = (v as i64).max(1);
                }
                if let Some(v) = tag.year() {
                    year = v as i64;
                } else if let Some(d) = tag.get_string(&ItemKey::RecordingDate) {
                    if let Some(y) = d.get(..4).and_then(|s| s.parse::<i64>().ok()) {
                        year = y;
                    }
                }
                if let Some(v) = tag.genre().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()) {
                    genre = v;
                }
                if let Some(pic) = tag.pictures().first() {
                    cover_hash = save_cover_bytes(covers_dir, pic.data(), mime_to_ext(pic.mime_type()));
                }
            }
        }
    }

    if cover_hash.is_none() {
        if let Some(parent) = path.parent() {
            cover_hash = find_folder_cover(parent, covers_dir);
        }
    }

    if album_artist.is_empty() {
        album_artist = artist.clone();
    }

    if bitrate_kbps == 0 && duration_ms > 0 && file_size > 0 {
        bitrate_kbps = ((file_size as f64 * 8.0) / (duration_ms as f64 / 1000.0) / 1000.0).round() as i64;
    }

    Track {
        id,
        path: path_str,
        title,
        artist,
        album_artist,
        album,
        track_number,
        disc_number,
        year,
        genre,
        duration_ms,
        codec,
        bit_depth,
        sample_rate,
        bitrate_kbps,
        channels,
        file_size,
        cover_hash,
        mtime,
        is_favorite: false,
        play_count: 0,
        last_played_at: None,
    }
}

pub fn scan_library(app: &AppHandle, db: &Database, covers_dir: &Path) -> Result<usize, String> {
    let folders = db.list_folders()?;
    let existing = db.existing_file_fingerprints()?;

    let mut files: Vec<PathBuf> = Vec::new();
    for folder in &folders {
        let p = Path::new(folder);
        if !p.is_dir() {
            continue;
        }
        for entry in WalkDir::new(p).follow_links(false).into_iter().filter_map(Result::ok) {
            if entry.file_type().is_file() && is_audio_file(entry.path()) {
                files.push(entry.into_path());
            }
        }
    }

    let total = files.len();
    let mut present_paths = HashSet::with_capacity(total);
    let mut batch: Vec<Track> = Vec::with_capacity(64);
    let mut updated_count = 0usize;

    for (idx, file_path) in files.iter().enumerate() {
        let path_str = file_path.to_string_lossy().to_string();
        present_paths.insert(path_str.clone());

        let meta = match std::fs::metadata(file_path) {
            Ok(m) => m,
            Err(_) => continue,
        };
        let file_size = meta.len() as i64;
        let mtime = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);

        // Skip unchanged files whose cover is still on disk (or never had one)
        if let Some((old_mtime, old_size, old_cover)) = existing.get(&path_str) {
            let cover_ok = match old_cover {
                Some(h) => covers_dir.join(h).exists(),
                None => true,
            };
            if *old_mtime == mtime && *old_size == file_size && cover_ok {
                continue;
            }
        }

        let track = parse_track(file_path, covers_dir, file_size, mtime);
        batch.push(track);
        updated_count += 1;

        if batch.len() >= 32 {
            db.upsert_tracks(&batch)?;
            batch.clear();
        }

        if idx % 10 == 0 || idx + 1 == total {
            let name = file_path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();
            let _ = app.emit(
                "library:scan-progress",
                ScanProgress {
                    scanned: idx + 1,
                    total,
                    current: name,
                    done: false,
                },
            );
        }
    }

    if !batch.is_empty() {
        db.upsert_tracks(&batch)?;
    }

    let removed = db.prune_missing_tracks(&present_paths)?;

    let _ = app.emit(
        "library:scan-progress",
        ScanProgress {
            scanned: total,
            total,
            current: String::new(),
            done: true,
        },
    );

    if updated_count > 0 || removed > 0 {
        let _ = app.emit("library:updated", ());
    }

    Ok(total)
}
