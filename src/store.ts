import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { create } from "zustand";
import type {
  LibrarySnapshot,
  LyricsResult,
  NavSection,
  OutputDeviceInfo,
  PlaybackStatus,
  Playlist,
  RepeatMode,
  ScanProgress,
  Track,
} from "./types";

const EMPTY_STATUS: PlaybackStatus = {
  isPlaying: false,
  isPaused: false,
  trackId: null,
  positionMs: 0,
  durationMs: 0,
  volume: 0.85,
  bitPerfectLock: false,
  requestedExclusive: false,
  actualMode: "WASAPI Shared",
  fallbackReason: null,
  deviceName: "System Default",
  deviceId: null,
  sourceCodec: "",
  sourceBits: 0,
  sourceSampleRate: 0,
  sourceBitrateKbps: 0,
  outputBits: 0,
  outputSampleRate: 0,
  isBitPerfect: false,
  error: null,
};

interface SonoraState {
  tracks: Track[];
  trackMap: Record<string, Track>;
  playlists: Playlist[];
  folders: string[];
  scanProgress: ScanProgress | null;

  nav: NavSection;
  searchQuery: string;
  selectedArtist: string | null;

  queue: string[];
  queueIndex: number;
  shuffle: boolean;
  repeat: RepeatMode;

  status: PlaybackStatus;
  devices: OutputDeviceInfo[];

  lyricsOpen: boolean;
  queueOpen: boolean;
  outputOpen: boolean;
  lyrics: LyricsResult | null;
  lyricsLoading: boolean;

  theme: "dark" | "light";
  initialized: boolean;

  // Actions
  init: () => Promise<void>;
  refreshLibrary: () => Promise<void>;
  scanLibrary: () => Promise<void>;
  addFolder: (path: string) => Promise<void>;
  removeFolder: (path: string) => Promise<void>;

  setNav: (nav: NavSection) => void;
  setSearchQuery: (q: string) => void;
  setSelectedArtist: (artist: string | null) => void;
  setLyricsOpen: (open: boolean) => void;
  setQueueOpen: (open: boolean) => void;
  setOutputOpen: (open: boolean) => void;
  toggleTheme: () => void;

  playQueue: (trackIds: string[], startIndex: number) => Promise<void>;
  playNextInQueue: (trackId: string) => Promise<void>;
  addToQueue: (trackId: string) => Promise<void>;
  removeFromQueue: (index: number) => Promise<void>;
  clearQueue: () => Promise<void>;
  togglePlayPause: () => Promise<void>;
  playNext: () => Promise<void>;
  playPrev: () => Promise<void>;
  seek: (ms: number) => Promise<void>;
  setVolume: (vol: number) => Promise<void>;
  toggleShuffle: () => void;
  cycleRepeat: () => void;

  refreshDevices: () => Promise<void>;
  setOutputConfig: (opts: {
    deviceId?: string | null;
    exclusive?: boolean;
    bitPerfectLock?: boolean;
  }) => Promise<void>;

  toggleFavorite: (trackId: string) => Promise<void>;
  createPlaylist: (name: string) => Promise<Playlist | null>;
  deletePlaylist: (id: string) => Promise<void>;
  addToPlaylist: (playlistId: string, trackId: string) => Promise<void>;
  removeFromPlaylist: (playlistId: string, trackId: string) => Promise<void>;
  loadLyrics: (trackId: string) => Promise<void>;
}

function buildTrackMap(tracks: Track[]): Record<string, Track> {
  const map: Record<string, Track> = {};
  for (const t of tracks) map[t.id] = t;
  return map;
}

function pickNextIndex(state: SonoraState): number | null {
  if (state.queue.length === 0) return null;
  if (state.repeat === "one") return state.queueIndex;
  if (state.shuffle && state.queue.length > 1) {
    let idx = state.queueIndex;
    for (let i = 0; i < 6 && idx === state.queueIndex; i++) {
      idx = Math.floor(Math.random() * state.queue.length);
    }
    return idx;
  }
  const next = state.queueIndex + 1;
  if (next < state.queue.length) return next;
  if (state.repeat === "all") return 0;
  return null;
}

export const useSonora = create<SonoraState>((set, get) => ({
  tracks: [],
  trackMap: {},
  playlists: [],
  folders: [],
  scanProgress: null,

  nav: { type: "albums" },
  searchQuery: "",
  selectedArtist: null,

  queue: [],
  queueIndex: -1,
  shuffle: false,
  repeat: "off",

  status: EMPTY_STATUS,
  devices: [],

  lyricsOpen: false,
  queueOpen: false,
  outputOpen: false,
  lyrics: null,
  lyricsLoading: false,

  theme: "dark",
  initialized: false,

  init: async () => {
    if (get().initialized) return;
    set({ initialized: true });

    try {
      const savedTheme = await invoke<string | null>("get_setting", { key: "theme" });
      if (savedTheme === "light" || savedTheme === "dark") {
        set({ theme: savedTheme });
        document.documentElement.classList.toggle("light", savedTheme === "light");
        document.documentElement.classList.toggle("dark", savedTheme === "dark");
      }
    } catch {}

    await get().refreshLibrary();
    await get().refreshDevices();

    try {
      const st = await invoke<PlaybackStatus>("get_playback_status");
      set({ status: st });
    } catch {}

    await listen<PlaybackStatus>("audio:state", (ev) => {
      const prevId = get().status.trackId;
      set({ status: ev.payload });
      if (ev.payload.trackId && ev.payload.trackId !== prevId && get().lyricsOpen) {
        get().loadLyrics(ev.payload.trackId);
      }
    });

    await listen<string>("audio:track-ended", async (ev) => {
      const st = get();
      if (ev.payload && st.status.trackId && ev.payload !== st.status.trackId) {
        return;
      }
      const nextIdx = pickNextIndex(st);
      if (nextIdx !== null) {
        const nextId = st.queue[nextIdx];
        set({ queueIndex: nextIdx });
        // Update gapless upcoming track
        const afterState = get();
        const upcomingIdx = pickNextIndex(afterState);
        const upcomingId = upcomingIdx !== null ? afterState.queue[upcomingIdx] : null;
        await invoke("set_next_track", { trackId: upcomingId });
        if (get().lyricsOpen) get().loadLyrics(nextId);
      }
    });

    await listen<string>("audio:gapless-advanced", (ev) => {
      const st = get();
      const idx = st.queue.indexOf(ev.payload);
      if (idx >= 0) {
        set({ queueIndex: idx });
      }
      const afterState = get();
      const upcomingIdx = pickNextIndex(afterState);
      const upcomingId = upcomingIdx !== null ? afterState.queue[upcomingIdx] : null;
      invoke("set_next_track", { trackId: upcomingId }).catch(() => {});
      if (get().lyricsOpen) get().loadLyrics(ev.payload);
    });

    await listen<string>("audio:media-command", (ev) => {
      const cmd = ev.payload;
      if (cmd === "toggle") get().togglePlayPause();
      else if (cmd === "play") invoke("resume").catch(() => {});
      else if (cmd === "pause") invoke("pause").catch(() => {});
      else if (cmd === "next") get().playNext();
      else if (cmd === "prev") get().playPrev();
      else if (cmd === "stop") invoke("stop").catch(() => {});
    });

    await listen<ScanProgress>("library:scan-progress", (ev) => {
      set({ scanProgress: ev.payload.done ? null : ev.payload });
    });

    await listen("library:updated", () => {
      get().refreshLibrary();
    });
  },

  refreshLibrary: async () => {
    try {
      const snap = await invoke<LibrarySnapshot>("get_library");
      set({
        tracks: snap.tracks,
        trackMap: buildTrackMap(snap.tracks),
        playlists: snap.playlists,
        folders: snap.folders,
      });
    } catch (e) {
      console.error("refreshLibrary failed:", e);
    }
  },

  scanLibrary: async () => {
    await invoke("scan_library");
  },

  addFolder: async (path: string) => {
    await invoke("add_folder", { path });
    await get().refreshLibrary();
    await get().scanLibrary();
  },

  removeFolder: async (path: string) => {
    await invoke("remove_folder", { path });
    await get().refreshLibrary();
  },

  setNav: (nav) => set({ nav }),
  setSearchQuery: (q) => set({ searchQuery: q }),
  setSelectedArtist: (artist) => set({ selectedArtist: artist }),
  setLyricsOpen: (open) => {
    set({ lyricsOpen: open });
    const tid = get().status.trackId;
    if (open && tid && get().lyrics?.trackId !== tid) {
      get().loadLyrics(tid);
    }
  },
  setQueueOpen: (open) => set({ queueOpen: open, outputOpen: open ? false : get().outputOpen }),
  setOutputOpen: (open) => {
    set({ outputOpen: open, queueOpen: open ? false : get().queueOpen });
    if (open) get().refreshDevices();
  },

  toggleTheme: () => {
    const next = get().theme === "dark" ? "light" : "dark";
    set({ theme: next });
    document.documentElement.classList.toggle("light", next === "light");
    document.documentElement.classList.toggle("dark", next === "dark");
    invoke("save_setting", { key: "theme", value: next }).catch(() => {});
  },

  playQueue: async (trackIds, startIndex) => {
    if (trackIds.length === 0 || startIndex < 0 || startIndex >= trackIds.length) return;
    set({ queue: trackIds, queueIndex: startIndex });
    const currentId = trackIds[startIndex];
    const nextIdx = pickNextIndex(get());
    const nextId = nextIdx !== null && nextIdx !== startIndex ? trackIds[nextIdx] : null;
    await invoke("play_track", { trackId: currentId, nextTrackId: nextId });
    if (get().lyricsOpen) get().loadLyrics(currentId);
  },

  playNextInQueue: async (trackId) => {
    const st = get();
    if (st.queue.length === 0) {
      await get().playQueue([trackId], 0);
      return;
    }
    const nextQueue = [...st.queue];
    nextQueue.splice(st.queueIndex + 1, 0, trackId);
    set({ queue: nextQueue });
    await invoke("set_next_track", { trackId });
  },

  addToQueue: async (trackId) => {
    const st = get();
    if (st.queue.length === 0) {
      await get().playQueue([trackId], 0);
      return;
    }
    const nextQueue = [...st.queue, trackId];
    set({ queue: nextQueue });
    if (st.queueIndex === st.queue.length - 1) {
      await invoke("set_next_track", { trackId });
    }
  },

  removeFromQueue: async (index) => {
    const st = get();
    if (index < 0 || index >= st.queue.length) return;
    const nextQueue = st.queue.filter((_, i) => i !== index);
    let nextIdx = st.queueIndex;
    if (index < st.queueIndex) nextIdx -= 1;
    else if (index === st.queueIndex) nextIdx = Math.min(nextIdx, nextQueue.length - 1);
    set({ queue: nextQueue, queueIndex: nextIdx });
    const upcomingIdx = pickNextIndex(get());
    const upcomingId = upcomingIdx !== null ? get().queue[upcomingIdx] : null;
    await invoke("set_next_track", { trackId: upcomingId });
  },

  clearQueue: async () => {
    set({ queue: [], queueIndex: -1 });
    await invoke("stop");
  },

  togglePlayPause: async () => {
    const st = get();
    if (st.status.isPlaying && !st.status.isPaused) {
      await invoke("pause");
    } else if (st.status.isPaused) {
      await invoke("resume");
    } else if (st.status.trackId) {
      await invoke("play_track", { trackId: st.status.trackId, nextTrackId: null });
    } else if (st.tracks.length > 0) {
      await get().playQueue(st.tracks.map((t) => t.id), 0);
    }
  },

  playNext: async () => {
    const st = get();
    if (st.queue.length === 0) return;
    const nextIdx = pickNextIndex(st);
    const target = nextIdx !== null ? nextIdx : 0;
    await get().playQueue(st.queue, target);
  },

  playPrev: async () => {
    const st = get();
    if (st.status.positionMs > 3000) {
      await get().seek(0);
      return;
    }
    if (st.queue.length === 0) return;
    const prevIdx = st.queueIndex > 0 ? st.queueIndex - 1 : st.queue.length - 1;
    await get().playQueue(st.queue, prevIdx);
  },

  seek: async (ms) => {
    set((s) => ({ status: { ...s.status, positionMs: ms } }));
    await invoke("seek", { positionMs: Math.round(ms) });
  },

  setVolume: async (vol) => {
    const clamped = Math.max(0, Math.min(1, vol));
    set((s) => ({ status: { ...s.status, volume: clamped } }));
    await invoke("set_volume", { volume: clamped });
  },

  toggleShuffle: () => {
    set((s) => ({ shuffle: !s.shuffle }));
    const nextIdx = pickNextIndex(get());
    const upcomingId = nextIdx !== null ? get().queue[nextIdx] : null;
    invoke("set_next_track", { trackId: upcomingId }).catch(() => {});
  },

  cycleRepeat: () => {
    const order: RepeatMode[] = ["off", "all", "one"];
    const next = order[(order.indexOf(get().repeat) + 1) % order.length];
    set({ repeat: next });
    const nextIdx = pickNextIndex(get());
    const upcomingId = nextIdx !== null ? get().queue[nextIdx] : null;
    invoke("set_next_track", { trackId: upcomingId }).catch(() => {});
  },

  refreshDevices: async () => {
    try {
      const devices = await invoke<OutputDeviceInfo[]>("list_output_devices");
      set({ devices });
    } catch (e) {
      console.error("list_output_devices failed:", e);
    }
  },

  setOutputConfig: async (opts) => {
    const cur = get().status;
    await invoke("set_output_config", {
      deviceId: opts.deviceId !== undefined ? opts.deviceId : cur.deviceId,
      exclusive: opts.exclusive !== undefined ? opts.exclusive : cur.requestedExclusive,
      bitPerfectLock: opts.bitPerfectLock !== undefined ? opts.bitPerfectLock : cur.bitPerfectLock,
    });
  },

  toggleFavorite: async (trackId) => {
    const isFav = await invoke<boolean>("toggle_favorite", { trackId });
    set((s) => {
      const updated = s.tracks.map((t) => (t.id === trackId ? { ...t, isFavorite: isFav } : t));
      return { tracks: updated, trackMap: buildTrackMap(updated) };
    });
  },

  createPlaylist: async (name) => {
    const pl = await invoke<Playlist>("create_playlist", { name });
    set((s) => ({ playlists: [...s.playlists, pl] }));
    return pl;
  },

  deletePlaylist: async (id) => {
    await invoke("delete_playlist", { id });
    set((s) => ({
      playlists: s.playlists.filter((p) => p.id !== id),
      nav: s.nav.type === "playlist" && s.nav.id === id ? { type: "albums" } : s.nav,
    }));
  },

  addToPlaylist: async (playlistId, trackId) => {
    await invoke("add_to_playlist", { playlistId, trackId });
    set((s) => ({
      playlists: s.playlists.map((p) =>
        p.id === playlistId && !p.trackIds.includes(trackId)
          ? { ...p, trackIds: [...p.trackIds, trackId] }
          : p
      ),
    }));
  },

  removeFromPlaylist: async (playlistId, trackId) => {
    await invoke("remove_from_playlist", { playlistId, trackId });
    set((s) => ({
      playlists: s.playlists.map((p) =>
        p.id === playlistId
          ? { ...p, trackIds: p.trackIds.filter((id) => id !== trackId) }
          : p
      ),
    }));
  },

  loadLyrics: async (trackId) => {
    set({ lyricsLoading: true });
    try {
      const res = await invoke<LyricsResult>("get_lyrics", { trackId });
      if (get().status.trackId === trackId) {
        set({ lyrics: res, lyricsLoading: false });
      }
    } catch {
      if (get().status.trackId === trackId) {
        set({ lyrics: null, lyricsLoading: false });
      }
    }
  },
}));
