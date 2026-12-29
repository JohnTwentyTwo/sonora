export interface Track {
  id: string;
  path: string;
  title: string;
  artist: string;
  albumArtist: string;
  album: string;
  trackNumber: number;
  discNumber: number;
  year: number;
  genre: string;
  durationMs: number;
  codec: string;
  bitDepth: number;
  sampleRate: number;
  bitrateKbps: number;
  channels: number;
  fileSize: number;
  coverHash: string | null;
  mtime: number;
  isFavorite: boolean;
  playCount: number;
  lastPlayedAt: number | null;
}

export interface Playlist {
  id: string;
  name: string;
  createdAt: number;
  trackIds: string[];
}

export interface LibrarySnapshot {
  tracks: Track[];
  playlists: Playlist[];
  folders: string[];
}

export interface ScanProgress {
  scanned: number;
  total: number;
  current: string;
  done: boolean;
}

export interface OutputDeviceInfo {
  id: string;
  name: string;
  isDefault: boolean;
}

export interface PlaybackStatus {
  isPlaying: boolean;
  isPaused: boolean;
  trackId: string | null;
  positionMs: number;
  durationMs: number;
  volume: number;
  bitPerfectLock: boolean;
  requestedExclusive: boolean;
  actualMode: string;
  fallbackReason: string | null;
  deviceName: string;
  deviceId: string | null;
  sourceCodec: string;
  sourceBits: number;
  sourceSampleRate: number;
  sourceBitrateKbps: number;
  outputBits: number;
  outputSampleRate: number;
  isBitPerfect: boolean;
  error: string | null;
}

export interface LyricLine {
  timeMs: number;
  text: string;
}

export interface LyricsResult {
  trackId: string;
  lines: LyricLine[];
  plainLyrics: string | null;
  synced: boolean;
  source: string;
}

export interface AlbumGroup {
  key: string;
  album: string;
  albumArtist: string;
  year: number;
  genre: string;
  coverHash: string | null;
  tracks: Track[];
  maxBitDepth: number;
  maxSampleRate: number;
  codec: string;
  totalDurationMs: number;
}

export type NavSection =
  | { type: "albums" }
  | { type: "album"; key: string }
  | { type: "artists" }
  | { type: "songs" }
  | { type: "favorites" }
  | { type: "playlist"; id: string }
  | { type: "settings" };

export type RepeatMode = "off" | "all" | "one";

export function coverUrl(hash: string | null): string | null {
  if (!hash) return null;
  return `http://cover.localhost/${hash}`;
}

export function formatDuration(ms: number): string {
  const totalSec = Math.max(0, Math.floor(ms / 1000));
  const m = Math.floor(totalSec / 60);
  const s = totalSec % 60;
  return `${m}:${s.toString().padStart(2, "0")}`;
}

export function formatSampleRate(hz: number): string {
  if (!hz) return "44.1 kHz";
  const khz = hz / 1000;
  return Number.isInteger(khz) ? `${khz} kHz` : `${khz.toFixed(1)} kHz`;
}

export function isHiRes(bitDepth: number, sampleRate: number): boolean {
  return bitDepth > 16 || sampleRate > 48000;
}

export function isLosslessCodec(codec: string): boolean {
  const u = codec.toUpperCase();
  return u.includes("FLAC") || u.includes("ALAC") || u.includes("WAV") || u.includes("DSD") || u.includes("APE");
}

export function groupAlbums(tracks: Track[]): AlbumGroup[] {
  const map = new Map<string, AlbumGroup>();
  for (const t of tracks) {
    const key = `${t.albumArtist.toLowerCase()}|||${t.album.toLowerCase()}`;
    let g = map.get(key);
    if (!g) {
      g = {
        key,
        album: t.album,
        albumArtist: t.albumArtist,
        year: t.year,
        genre: t.genre,
        coverHash: t.coverHash,
        tracks: [],
        maxBitDepth: t.bitDepth,
        maxSampleRate: t.sampleRate,
        codec: t.codec,
        totalDurationMs: 0,
      };
      map.set(key, g);
    }
    g.tracks.push(t);
    if (!g.coverHash && t.coverHash) g.coverHash = t.coverHash;
    if (!g.year && t.year) g.year = t.year;
    if (t.bitDepth > g.maxBitDepth) g.maxBitDepth = t.bitDepth;
    if (t.sampleRate > g.maxSampleRate) g.maxSampleRate = t.sampleRate;
    g.totalDurationMs += t.durationMs;
  }
  const out = Array.from(map.values());
  for (const g of out) {
    g.tracks.sort(
      (a, b) =>
        a.discNumber - b.discNumber ||
        a.trackNumber - b.trackNumber ||
        a.title.localeCompare(b.title)
    );
  }
  out.sort((a, b) => a.albumArtist.localeCompare(b.albumArtist) || b.year - a.year || a.album.localeCompare(b.album));
  return out;
}
