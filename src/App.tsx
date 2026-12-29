import { useEffect, useMemo, useRef } from "react";
import AlbumDetail from "./components/AlbumDetail";
import AlbumGrid from "./components/AlbumGrid";
import ArtistView from "./components/ArtistView";
import LyricsOverlay from "./components/LyricsOverlay";
import OutputPopover from "./components/OutputPopover";
import QueueDrawer from "./components/QueueDrawer";
import SettingsView from "./components/SettingsView";
import Sidebar from "./components/Sidebar";
import TitleBar from "./components/TitleBar";
import TrackTable from "./components/TrackTable";
import { useSonora } from "./store";
import { groupAlbums } from "./types";

export default function App() {
  const init = useSonora((s) => s.init);
  const tracks = useSonora((s) => s.tracks);
  const playlists = useSonora((s) => s.playlists);
  const nav = useSonora((s) => s.nav);
  const searchQuery = useSonora((s) => s.searchQuery);
  const outputOpen = useSonora((s) => s.outputOpen);
  const setOutputOpen = useSonora((s) => s.setOutputOpen);
  const lyricsOpen = useSonora((s) => s.lyricsOpen);
  const setLyricsOpen = useSonora((s) => s.setLyricsOpen);
  const queueOpen = useSonora((s) => s.queueOpen);
  const setQueueOpen = useSonora((s) => s.setQueueOpen);
  const togglePlayPause = useSonora((s) => s.togglePlayPause);
  const playNext = useSonora((s) => s.playNext);
  const playPrev = useSonora((s) => s.playPrev);
  const setVolume = useSonora((s) => s.setVolume);
  const status = useSonora((s) => s.status);

  const searchInputRef = useRef<HTMLInputElement | null>(null);

  useEffect(() => {
    init();
  }, [init]);

  // Global keyboard shortcuts
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      const target = e.target as HTMLElement | null;
      const inInput =
        target &&
        (target.tagName === "INPUT" ||
          target.tagName === "TEXTAREA" ||
          target.isContentEditable);

      if (e.key === "Escape") {
        setOutputOpen(false);
        setQueueOpen(false);
        setLyricsOpen(false);
        return;
      }

      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        searchInputRef.current?.focus();
        searchInputRef.current?.select();
        return;
      }

      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "l") {
        e.preventDefault();
        setLyricsOpen(!lyricsOpen);
        return;
      }

      if ((e.ctrlKey || e.metaKey) && e.key === "ArrowRight") {
        e.preventDefault();
        playNext();
        return;
      }
      if ((e.ctrlKey || e.metaKey) && e.key === "ArrowLeft") {
        e.preventDefault();
        playPrev();
        return;
      }
      if ((e.ctrlKey || e.metaKey) && e.key === "ArrowUp") {
        e.preventDefault();
        if (!status.bitPerfectLock) setVolume(status.volume + 0.05);
        return;
      }
      if ((e.ctrlKey || e.metaKey) && e.key === "ArrowDown") {
        e.preventDefault();
        if (!status.bitPerfectLock) setVolume(status.volume - 0.05);
        return;
      }

      if (!inInput && e.code === "Space") {
        e.preventDefault();
        togglePlayPause();
      }
    };

    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [
    lyricsOpen,
    playNext,
    playPrev,
    setLyricsOpen,
    setOutputOpen,
    setQueueOpen,
    setVolume,
    status.bitPerfectLock,
    status.volume,
    togglePlayPause,
  ]);

  const filteredTracks = useMemo(() => {
    const q = searchQuery.trim().toLowerCase();
    if (!q) return tracks;
    return tracks.filter(
      (t) =>
        t.title.toLowerCase().includes(q) ||
        t.artist.toLowerCase().includes(q) ||
        t.albumArtist.toLowerCase().includes(q) ||
        t.album.toLowerCase().includes(q) ||
        t.genre.toLowerCase().includes(q)
    );
  }, [tracks, searchQuery]);

  const albums = useMemo(() => groupAlbums(filteredTracks), [filteredTracks]);
  const allAlbums = useMemo(() => groupAlbums(tracks), [tracks]);

  const activeAlbum =
    nav.type === "album" ? allAlbums.find((a) => a.key === nav.key) ?? null : null;

  const activePlaylist =
    nav.type === "playlist" ? playlists.find((p) => p.id === nav.id) ?? null : null;

  const playlistTracks = useMemo(() => {
    if (!activePlaylist) return [];
    const byId = new Map(tracks.map((t) => [t.id, t]));
    return activePlaylist.trackIds
      .map((id) => byId.get(id))
      .filter((t): t is NonNullable<typeof t> => Boolean(t));
  }, [activePlaylist, tracks]);

  const favoriteTracks = useMemo(
    () => filteredTracks.filter((t) => t.isFavorite),
    [filteredTracks]
  );

  return (
    <div className="relative flex h-full w-full flex-col overflow-hidden border border-[var(--border-subtle)] bg-transparent">
      <TitleBar />

      {outputOpen && <OutputPopover />}

      <div className="relative flex min-h-0 flex-1 overflow-hidden">
        <Sidebar searchInputRef={searchInputRef} />

        {/* Solid high-contrast Content Layer */}
        <main
          className={`min-w-0 flex-1 overflow-y-auto bg-[var(--bg-content)] transition-all ${
            queueOpen ? "pr-[300px]" : ""
          }`}
          onClick={() => outputOpen && setOutputOpen(false)}
        >
          {status.error && (
            <div className="mx-7 mt-4 rounded-md border border-[var(--accent)]/40 bg-[var(--accent)]/10 px-3.5 py-2 text-[12px] text-[var(--accent)]">
              {status.error}
            </div>
          )}

          {nav.type === "albums" && <AlbumGrid albums={albums} />}
          {nav.type === "album" && activeAlbum && <AlbumDetail album={activeAlbum} />}
          {nav.type === "artists" && <ArtistView tracks={filteredTracks} />}
          {nav.type === "songs" && (
            <div className="px-7 py-6">
              <div className="mb-5 flex items-baseline justify-between">
                <h1 className="text-[24px] font-bold tracking-tight text-[var(--text-primary)]">
                  Songs
                </h1>
                <span className="tabular-nums text-[12px] text-[var(--text-tertiary)]">
                  {filteredTracks.length} songs
                </span>
              </div>
              <TrackTable tracks={filteredTracks} showAlbum />
            </div>
          )}
          {nav.type === "favorites" && (
            <div className="px-7 py-6">
              <div className="mb-5 flex items-baseline justify-between">
                <h1 className="text-[24px] font-bold tracking-tight text-[var(--text-primary)]">
                  Favorites
                </h1>
                <span className="tabular-nums text-[12px] text-[var(--text-tertiary)]">
                  {favoriteTracks.length} songs
                </span>
              </div>
              <TrackTable tracks={favoriteTracks} showAlbum />
            </div>
          )}
          {nav.type === "playlist" && activePlaylist && (
            <div className="px-7 py-6">
              <div className="mb-5 flex items-baseline justify-between">
                <h1 className="text-[24px] font-bold tracking-tight text-[var(--text-primary)]">
                  {activePlaylist.name}
                </h1>
                <span className="tabular-nums text-[12px] text-[var(--text-tertiary)]">
                  {playlistTracks.length} songs
                </span>
              </div>
              <TrackTable
                tracks={playlistTracks}
                showAlbum
                playlistId={activePlaylist.id}
              />
            </div>
          )}
          {nav.type === "settings" && <SettingsView />}
        </main>

        <QueueDrawer />
      </div>

      <LyricsOverlay />
    </div>
  );
}
