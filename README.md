# Sonora

Native Windows 11 Hi-Fi music player built with **Rust**, **Tauri v2**, **Symphonia**, and **WASAPI Exclusive** bit-perfect playback.

## Features

- **Lossless Audio Engine (Rust):**
  - Decodes `FLAC`, `ALAC`, `WAV`, `MP3`, `AAC`, `OGG`, and `OPUS` via [Symphonia](https://github.com/pdeljanov/Symphonia).
  - Supports **WASAPI Shared** (automatic sample-rate conversion to Windows mixer) and **WASAPI Exclusive** (direct hardware sample-rate output with integer PCM pass-through for 16-bit and 24-bit sources).
  - Graceful fallback to Shared mode if the selected device is busy or rejects an exclusive format.
  - **Bit-Perfect Volume Lock** forces unity gain (100%) so volume is controlled directly on your DAC/amp.
  - **Gapless playback** with pre-opened next-track decoding.
- **Direct Local Library (SQLite):**
  - Indexes folders directly from disk without copying audio files.
  - Seeds the OS default Music directory on first launch; add or remove folders anytime in Settings.
  - Deduplicates extracted album artwork by SHA-1 hash inside `%APPDATA%\Sonora\covers\`.
  - Supports Albums, Artists split view, Songs, Favorites, Custom Playlists, Play Queue, and instant search.
- **Live Signal Path & Audio Readout:**
  - Recessed top-bar display shows active codec, bit depth, sample rate, bitrate, and live bit-perfect indicator.
  - Click the badge or speaker icon to switch output devices, toggle Exclusive Mode, or inspect `Source -> Decoder -> Engine -> Device`.
- **Synced Lyrics:**
  - Resolves local `.lrc` sidecar files, embedded lyrics tags, SQLite cache, and online [LRCLIB](https://lrclib.net) lookup.
  - Click any synced line to seek to that timestamp.
- **Windows Integration:**
  - Frameless translucent window using Windows 11 Mica/Acrylic (`window-vibrancy`).
  - Hardware media keys and Windows System Media Transport Controls (SMTC) overlay (`souvlaki`).
  - Single-instance lock (`tauri-plugin-single-instance`) prevents duplicate processes from competing for exclusive DAC access.
  - Light and Dark appearance toggle.

## Download

Grab the latest Windows x64 installer (`Sonora_0.1.0_x64-setup.exe`) from [GitHub Releases](https://github.com/JohnTwentyTwo/sonora/releases/latest).

## Tech Stack

- **Backend:** Rust, Tauri v2, `symphonia`, `lofty`, `wasapi`, `rusqlite` (bundled SQLite), `window-vibrancy`, `souvlaki`, `reqwest`
- **Frontend:** React 19, TypeScript, Vite 6, Tailwind CSS 4, Zustand, `lucide-react`

## Repository Structure

```text
sonora/
├── src/
│   ├── components/       # TitleBar, Sidebar, AlbumGrid, AlbumDetail, ArtistView, TrackTable, OutputPopover, LyricsOverlay, QueueDrawer, SettingsView
│   ├── App.tsx
│   ├── store.ts          # Zustand state & Tauri IPC bindings
│   ├── types.ts
│   └── index.css
├── src-tauri/
│   ├── src/
│   │   ├── audio/
│   │   │   ├── decoder.rs  # Symphonia PCM/integer decoder
│   │   │   ├── engine.rs   # WASAPI Shared/Exclusive & gapless render thread
│   │   │   └── mod.rs
│   │   ├── db.rs           # SQLite schema & CRUD
│   │   ├── lyrics.rs       # .lrc parser, embedded tags & LRCLIB lookup
│   │   ├── scanner.rs      # Recursive folder scanner & SHA-1 cover cache
│   │   ├── smtc.rs         # Windows SMTC media key integration
│   │   ├── lib.rs          # Tauri setup, cover:// protocol & IPC commands
│   │   └── main.rs
│   ├── icons/
│   ├── capabilities/
│   ├── Cargo.toml
│   └── tauri.conf.json
└── .github/workflows/ci.yml
```

## Build from Source

### Prerequisites

- Windows 10/11 (x64)
- Rust stable toolchain (`stable-x86_64-pc-windows-msvc`)
- Visual Studio Build Tools (C++ workload)
- Node.js 20+ and npm
- WebView2 Runtime (preinstalled on Windows 11)

### Commands

```bash
npm install
cargo test --manifest-path src-tauri/Cargo.toml
npm run build
npx tauri build
```

Release outputs are written to:

- Standalone binary: `src-tauri/target/release/sonora.exe`
- NSIS installer: `src-tauri/target/release/bundle/nsis/Sonora_0.1.0_x64-setup.exe`

To run the optional FLAC decoder test locally:

```powershell
$env:SONORA_TEST_FLAC = "path\to\sample.flac"
cargo test --manifest-path src-tauri/Cargo.toml
```

## Keyboard Shortcuts

| Shortcut | Action |
| --- | --- |
| `Space` | Play / Pause |
| `Ctrl + Right` | Next track |
| `Ctrl + Left` | Previous track |
| `Ctrl + Up / Down` | Volume up / down (when Bit-Perfect Lock is off) |
| `Ctrl + K` | Focus search |
| `Ctrl + L` | Toggle fullscreen lyrics |
| `Esc` | Close overlays and popovers |

## License

MIT License. See [LICENSE](./LICENSE).
