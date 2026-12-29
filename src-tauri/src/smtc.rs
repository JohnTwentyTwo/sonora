use crate::db::Track;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use souvlaki::{MediaControlEvent, MediaControls, MediaMetadata, MediaPlayback, PlatformConfig};
use std::path::Path;
use tauri::{AppHandle, Emitter, WebviewWindow};

pub struct SmtcController {
    controls: Option<MediaControls>,
}

unsafe impl Send for SmtcController {}

impl SmtcController {
    pub fn init(window: &WebviewWindow, app: AppHandle) -> Self {
        let hwnd = window.window_handle().ok().and_then(|wh| match wh.as_raw() {
            RawWindowHandle::Win32(handle) => Some(handle.hwnd.get() as *mut std::ffi::c_void),
            _ => None,
        });

        let config = PlatformConfig {
            dbus_name: "sonora",
            display_name: "Sonora",
            hwnd,
        };

        let mut controls = match MediaControls::new(config) {
            Ok(c) => c,
            Err(_) => return Self { controls: None },
        };

        let _ = controls.attach(move |event: MediaControlEvent| {
            let cmd = match event {
                MediaControlEvent::Toggle => Some("toggle"),
                MediaControlEvent::Play => Some("play"),
                MediaControlEvent::Pause => Some("pause"),
                MediaControlEvent::Next => Some("next"),
                MediaControlEvent::Previous => Some("prev"),
                MediaControlEvent::Stop => Some("stop"),
                _ => None,
            };
            if let Some(c) = cmd {
                let _ = app.emit("audio:media-command", c);
            }
        });

        Self {
            controls: Some(controls),
        }
    }

    pub fn update_track(&mut self, track: &Track, covers_dir: &Path) {
        let Some(c) = &mut self.controls else {
            return;
        };
        let cover_uri = track.cover_hash.as_ref().and_then(|h| {
            let p = covers_dir.join(h);
            if p.exists() {
                Some(format!("file:///{}", p.to_string_lossy().replace('\\', "/")))
            } else {
                None
            }
        });
        let duration = if track.duration_ms > 0 {
            Some(std::time::Duration::from_millis(track.duration_ms as u64))
        } else {
            None
        };
        let _ = c.set_metadata(MediaMetadata {
            title: Some(&track.title),
            artist: Some(&track.artist),
            album: Some(&track.album),
            cover_url: cover_uri.as_deref(),
            duration,
        });
    }

    pub fn set_state(&mut self, is_playing: bool, is_paused: bool) {
        let Some(c) = &mut self.controls else {
            return;
        };
        let state = if is_playing && !is_paused {
            MediaPlayback::Playing { progress: None }
        } else if is_paused {
            MediaPlayback::Paused { progress: None }
        } else {
            MediaPlayback::Stopped
        };
        let _ = c.set_playback(state);
    }
}
