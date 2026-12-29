pub mod audio;
pub mod db;
pub mod lyrics;
pub mod scanner;
pub mod smtc;

use audio::{AudioEngine, OutputDeviceInfo, PlaybackStatus};
use db::{Database, LibrarySnapshot, Playlist};
use lyrics::LyricsResult;
use parking_lot::Mutex;
use smtc::SmtcController;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::http::{header, Response, StatusCode};
use tauri::{AppHandle, Manager, State};

struct AppState {
    db: Arc<Database>,
    covers_dir: PathBuf,
    engine: AudioEngine,
    smtc: Mutex<Option<SmtcController>>,
}

fn app_data_dir() -> PathBuf {
    if let Some(base) = directories::BaseDirs::new() {
        base.data_dir().join("Sonora")
    } else {
        PathBuf::from(r"C:\Sonora")
    }
}

fn mime_for_cover(name: &str) -> &'static str {
    let lower = name.to_ascii_lowercase();
    if lower.ends_with(".png") {
        "image/png"
    } else if lower.ends_with(".webp") {
        "image/webp"
    } else if lower.ends_with(".gif") {
        "image/gif"
    } else {
        "image/jpeg"
    }
}

#[tauri::command]
fn get_library(state: State<'_, AppState>) -> Result<LibrarySnapshot, String> {
    Ok(LibrarySnapshot {
        tracks: state.db.get_all_tracks()?,
        playlists: state.db.list_playlists()?,
        folders: state.db.list_folders()?,
    })
}

#[tauri::command]
fn scan_library(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let db = Arc::clone(&state.db);
    let covers_dir = state.covers_dir.clone();
    std::thread::spawn(move || {
        let _ = scanner::scan_library(&app, &db, &covers_dir);
    });
    Ok(())
}

#[tauri::command]
fn add_folder(state: State<'_, AppState>, path: String) -> Result<(), String> {
    state.db.add_folder(&path)
}

#[tauri::command]
fn remove_folder(state: State<'_, AppState>, path: String) -> Result<(), String> {
    state.db.remove_folder(&path)
}

#[tauri::command]
fn play_track(
    state: State<'_, AppState>,
    track_id: String,
    next_track_id: Option<String>,
) -> Result<(), String> {
    let track = state
        .db
        .get_track_by_id(&track_id)?
        .ok_or_else(|| "Track not found".to_string())?;
    let next_track = next_track_id
        .as_deref()
        .and_then(|id| state.db.get_track_by_id(id).ok().flatten());
    let _ = state.db.record_play(&track_id);
    if let Some(smtc) = state.smtc.lock().as_mut() {
        smtc.update_track(&track, &state.covers_dir);
        smtc.set_state(true, false);
    }
    state.engine.play_track(track, next_track);
    Ok(())
}

#[tauri::command]
fn set_next_track(state: State<'_, AppState>, track_id: Option<String>) -> Result<(), String> {
    let next = track_id
        .as_deref()
        .and_then(|id| state.db.get_track_by_id(id).ok().flatten());
    state.engine.set_next_track(next);
    Ok(())
}

#[tauri::command]
fn pause(state: State<'_, AppState>) {
    state.engine.pause();
    if let Some(smtc) = state.smtc.lock().as_mut() {
        smtc.set_state(true, true);
    }
}

#[tauri::command]
fn resume(state: State<'_, AppState>) {
    state.engine.resume();
    if let Some(smtc) = state.smtc.lock().as_mut() {
        smtc.set_state(true, false);
    }
}

#[tauri::command]
fn stop(state: State<'_, AppState>) {
    state.engine.stop();
    if let Some(smtc) = state.smtc.lock().as_mut() {
        smtc.set_state(false, false);
    }
}

#[tauri::command]
fn seek(state: State<'_, AppState>, position_ms: u64) {
    state.engine.seek(position_ms);
}

#[tauri::command]
fn set_volume(state: State<'_, AppState>, volume: f32) {
    let clamped = volume.clamp(0.0, 1.0);
    let _ = state.db.set_setting("volume", &format!("{clamped:.4}"));
    state.engine.set_volume(clamped);
}

#[tauri::command]
fn set_output_config(
    state: State<'_, AppState>,
    device_id: Option<String>,
    exclusive: bool,
    bit_perfect_lock: bool,
) {
    let _ = state
        .db
        .set_setting("output_device_id", device_id.as_deref().unwrap_or(""));
    let _ = state
        .db
        .set_setting("exclusive_mode", if exclusive { "1" } else { "0" });
    let _ = state
        .db
        .set_setting("bit_perfect_lock", if bit_perfect_lock { "1" } else { "0" });
    state
        .engine
        .set_output_config(device_id, exclusive, bit_perfect_lock);
}

#[tauri::command]
fn list_output_devices(state: State<'_, AppState>) -> Vec<OutputDeviceInfo> {
    state.engine.list_devices()
}

#[tauri::command]
fn get_playback_status(state: State<'_, AppState>) -> PlaybackStatus {
    state.engine.status()
}

#[tauri::command]
fn toggle_favorite(state: State<'_, AppState>, track_id: String) -> Result<bool, String> {
    state.db.toggle_favorite(&track_id)
}

#[tauri::command]
fn create_playlist(state: State<'_, AppState>, name: String) -> Result<Playlist, String> {
    state.db.create_playlist(&name)
}

#[tauri::command]
fn delete_playlist(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.db.delete_playlist(&id)
}

#[tauri::command]
fn add_to_playlist(
    state: State<'_, AppState>,
    playlist_id: String,
    track_id: String,
) -> Result<(), String> {
    state.db.add_track_to_playlist(&playlist_id, &track_id)
}

#[tauri::command]
fn remove_from_playlist(
    state: State<'_, AppState>,
    playlist_id: String,
    track_id: String,
) -> Result<(), String> {
    state.db.remove_track_from_playlist(&playlist_id, &track_id)
}

#[tauri::command]
async fn get_lyrics(state: State<'_, AppState>, track_id: String) -> Result<LyricsResult, String> {
    let track = state
        .db
        .get_track_by_id(&track_id)?
        .ok_or_else(|| "Track not found".to_string())?;
    lyrics::fetch_lyrics(&state.db, &track).await
}

#[tauri::command]
fn get_setting(state: State<'_, AppState>, key: String) -> Result<Option<String>, String> {
    state.db.get_setting(&key)
}

#[tauri::command]
fn save_setting(state: State<'_, AppState>, key: String, value: String) -> Result<(), String> {
    state.db.set_setting(&key, &value)
}

pub fn run() {
    let data_dir = app_data_dir();
    let covers_dir = data_dir.join("covers");
    let _ = std::fs::create_dir_all(&covers_dir);
    let covers_for_proto = covers_dir.clone();

    let db = Arc::new(Database::open(&data_dir.join("library.db")).expect("open Sonora DB"));

    let saved_dev = db
        .get_setting("output_device_id")
        .ok()
        .flatten()
        .filter(|s| !s.is_empty());
    let saved_excl = db
        .get_setting("exclusive_mode")
        .ok()
        .flatten()
        .is_some_and(|v| v == "1");
    let saved_lock = db
        .get_setting("bit_perfect_lock")
        .ok()
        .flatten()
        .is_some_and(|v| v == "1");
    let saved_vol = db
        .get_setting("volume")
        .ok()
        .flatten()
        .and_then(|v| v.parse::<f32>().ok())
        .unwrap_or(0.85);

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.unminimize();
                let _ = win.show();
                let _ = win.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .register_uri_scheme_protocol("cover", move |_ctx, request| {
            let raw_path = request.uri().path().trim_start_matches('/');
            // Strictly reject path traversal — serve flat filename inside covers_dir only
            if raw_path.is_empty()
                || raw_path.contains('/')
                || raw_path.contains('\\')
                || raw_path.contains("..")
            {
                return Response::builder()
                    .status(StatusCode::BAD_REQUEST)
                    .body(Vec::new())
                    .unwrap();
            }
            let file_path = covers_for_proto.join(raw_path);
            match std::fs::read(&file_path) {
                Ok(bytes) => Response::builder()
                    .status(StatusCode::OK)
                    .header(header::CONTENT_TYPE, mime_for_cover(raw_path))
                    .header(header::CACHE_CONTROL, "public, max-age=31536000, immutable")
                    .body(bytes)
                    .unwrap(),
                Err(_) => Response::builder()
                    .status(StatusCode::NOT_FOUND)
                    .body(Vec::new())
                    .unwrap(),
            }
        })
        .setup(move |app| {
            let handle = app.handle().clone();
            let engine = AudioEngine::spawn(
                handle.clone(),
                saved_dev,
                saved_excl,
                saved_lock,
                saved_vol,
            );

            let mut smtc_opt = None;
            if let Some(win) = app.get_webview_window("main") {
                #[cfg(target_os = "windows")]
                {
                    if window_vibrancy::apply_mica(&win, Some(true)).is_err() {
                        let _ = window_vibrancy::apply_acrylic(&win, Some((18, 18, 22, 215)));
                    }
                }
                smtc_opt = Some(SmtcController::init(&win, handle.clone()));
            }

            let db_scan = Arc::clone(&db);
            let covers_scan = covers_dir.clone();
            let scan_handle = handle.clone();
            std::thread::spawn(move || {
                let _ = scanner::scan_library(&scan_handle, &db_scan, &covers_scan);
            });

            app.manage(AppState {
                db,
                covers_dir,
                engine,
                smtc: Mutex::new(smtc_opt),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_library,
            scan_library,
            add_folder,
            remove_folder,
            play_track,
            set_next_track,
            pause,
            resume,
            stop,
            seek,
            set_volume,
            set_output_config,
            list_output_devices,
            get_playback_status,
            toggle_favorite,
            create_playlist,
            delete_playlist,
            add_to_playlist,
            remove_from_playlist,
            get_lyrics,
            get_setting,
            save_setting,
        ])
        .run(tauri::generate_context!())
        .expect("error running Sonora");
}
