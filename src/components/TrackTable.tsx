import { Heart, ListPlus, MoreHorizontal, Pause, Play, Trash2 } from "lucide-react";
import { useState } from "react";
import { useSonora } from "../store";
import {
  formatDuration,
  formatSampleRate,
  isHiRes,
  type Track,
} from "../types";

interface TrackTableProps {
  tracks: Track[];
  showAlbum?: boolean;
  showDiscHeaders?: boolean;
  playlistId?: string;
}

export default function TrackTable({
  tracks,
  showAlbum = true,
  showDiscHeaders = false,
  playlistId,
}: TrackTableProps) {
  const status = useSonora((s) => s.status);
  const playlists = useSonora((s) => s.playlists);
  const playQueue = useSonora((s) => s.playQueue);
  const togglePlayPause = useSonora((s) => s.togglePlayPause);
  const toggleFavorite = useSonora((s) => s.toggleFavorite);
  const playNextInQueue = useSonora((s) => s.playNextInQueue);
  const addToQueue = useSonora((s) => s.addToQueue);
  const addToPlaylist = useSonora((s) => s.addToPlaylist);
  const removeFromPlaylist = useSonora((s) => s.removeFromPlaylist);

  const [menuTrackId, setMenuTrackId] = useState<string | null>(null);

  const multiDisc =
    showDiscHeaders && new Set(tracks.map((t) => t.discNumber)).size > 1;

  const handleRowPlay = (idx: number, t: Track) => {
    if (status.trackId === t.id) {
      togglePlayPause();
    } else {
      playQueue(
        tracks.map((x) => x.id),
        idx
      );
    }
  };

  let lastDisc = -1;

  return (
    <div className="w-full" onClick={() => menuTrackId && setMenuTrackId(null)}>
      <div className="grid grid-cols-[40px_1fr_auto_auto_56px_72px] items-center gap-3 border-b border-[var(--border-subtle)] px-3 pb-2 text-[11px] font-semibold text-[var(--text-tertiary)]">
        <span className="text-center">#</span>
        <span>Title</span>
        {showAlbum ? <span className="hidden md:block w-[180px]">Album</span> : <span />}
        <span className="hidden sm:block w-[112px] text-right">Format</span>
        <span className="text-right">Time</span>
        <span />
      </div>

      <div className="flex flex-col">
        {tracks.map((t, idx) => {
          const isCurrent = status.trackId === t.id;
          const isPlaying = isCurrent && status.isPlaying && !status.isPaused;
          const hiRes = isHiRes(t.bitDepth, t.sampleRate);
          const showDisc = multiDisc && t.discNumber !== lastDisc;
          if (showDisc) lastDisc = t.discNumber;

          return (
            <div key={`${t.id}-${idx}`}>
              {showDisc && (
                <div className="mt-4 mb-1 px-3 text-[12px] font-semibold text-[var(--text-secondary)]">
                  Disc {t.discNumber}
                </div>
              )}
              <div
                onDoubleClick={() => handleRowPlay(idx, t)}
                className={`group relative grid grid-cols-[40px_1fr_auto_auto_56px_72px] items-center gap-3 rounded-md px-3 py-[8px] transition-colors ${
                  isCurrent
                    ? "bg-[var(--row-active)]"
                    : "hover:bg-[var(--row-hover)]"
                }`}
              >
                {/* Index / Play button */}
                <button
                  onClick={() => handleRowPlay(idx, t)}
                  aria-label={isPlaying ? `Pause ${t.title}` : `Play ${t.title}`}
                  className="flex h-6 w-6 items-center justify-center justify-self-center text-[var(--text-tertiary)]"
                >
                  <span
                    className={`tabular-nums text-[12px] group-hover:hidden ${
                      isCurrent ? "text-[var(--accent)] font-semibold" : ""
                    }`}
                  >
                    {isPlaying ? "||" : showDiscHeaders && t.trackNumber > 0 ? t.trackNumber : idx + 1}
                  </span>
                  <span className="hidden group-hover:flex text-[var(--text-primary)]">
                    {isPlaying ? (
                      <Pause size={13} fill="currentColor" />
                    ) : (
                      <Play size={13} fill="currentColor" className="translate-x-[1px]" />
                    )}
                  </span>
                </button>

                {/* Title & Artist */}
                <div className="min-w-0">
                  <div
                    className={`truncate text-[13px] font-medium ${
                      isCurrent ? "text-[var(--accent)]" : "text-[var(--text-primary)]"
                    }`}
                  >
                    {t.title}
                  </div>
                  <div className="truncate text-[11.5px] text-[var(--text-secondary)]">
                    {t.artist}
                  </div>
                </div>

                {/* Album */}
                {showAlbum ? (
                  <div className="hidden md:block w-[180px] truncate text-[12px] text-[var(--text-secondary)]">
                    {t.album}
                  </div>
                ) : (
                  <span />
                )}

                {/* Format */}
                <div className="hidden sm:flex w-[112px] items-center justify-end">
                  <span
                    className={`tabular-nums text-[10.5px] font-medium ${
                      hiRes ? "text-[var(--hires-gold)]" : "text-[var(--text-tertiary)]"
                    }`}
                  >
                    {t.codec} {t.bitDepth}/{formatSampleRate(t.sampleRate).replace(" kHz", "")}
                  </span>
                </div>

                {/* Duration */}
                <span className="tabular-nums text-right text-[12px] text-[var(--text-tertiary)]">
                  {formatDuration(t.durationMs)}
                </span>

                {/* Actions: Heart + More */}
                <div className="relative flex items-center justify-end gap-1">
                  <button
                    onClick={(e) => {
                      e.stopPropagation();
                      toggleFavorite(t.id);
                    }}
                    aria-label={t.isFavorite ? "Remove from favorites" : "Add to favorites"}
                    className={`flex h-6 w-6 items-center justify-center rounded-[4px] transition-opacity hover:bg-[var(--bg-surface-hover)] ${
                      t.isFavorite
                        ? "opacity-100 text-[var(--accent)]"
                        : "opacity-0 group-hover:opacity-100 text-[var(--text-tertiary)] hover:text-[var(--text-primary)]"
                    }`}
                  >
                    <Heart size={13} fill={t.isFavorite ? "currentColor" : "none"} />
                  </button>

                  <button
                    onClick={(e) => {
                      e.stopPropagation();
                      setMenuTrackId(menuTrackId === t.id ? null : t.id);
                    }}
                    aria-label="Track actions"
                    className="flex h-6 w-6 items-center justify-center rounded-[4px] text-[var(--text-tertiary)] opacity-0 hover:bg-[var(--bg-surface-hover)] hover:text-[var(--text-primary)] group-hover:opacity-100"
                  >
                    <MoreHorizontal size={14} />
                  </button>

                  {menuTrackId === t.id && (
                    <div
                      onClick={(e) => e.stopPropagation()}
                      className="glass-popover absolute right-0 top-7 z-30 w-[196px] rounded-lg border border-[var(--border-strong)] p-1 shadow-2xl"
                    >
                      <button
                        onClick={() => {
                          playNextInQueue(t.id);
                          setMenuTrackId(null);
                        }}
                        className="flex w-full items-center gap-2 rounded-[5px] px-2.5 py-1.5 text-left text-[12px] text-[var(--text-primary)] hover:bg-[var(--row-hover)]"
                      >
                        <Play size={12} />
                        Play Next
                      </button>
                      <button
                        onClick={() => {
                          addToQueue(t.id);
                          setMenuTrackId(null);
                        }}
                        className="flex w-full items-center gap-2 rounded-[5px] px-2.5 py-1.5 text-left text-[12px] text-[var(--text-primary)] hover:bg-[var(--row-hover)]"
                      >
                        <ListPlus size={12} />
                        Add to Queue
                      </button>
                      {playlists.length > 0 && (
                        <>
                          <div className="my-1 border-t border-[var(--border-subtle)]" />
                          <div className="px-2.5 py-1 text-[10.5px] font-semibold text-[var(--text-tertiary)]">
                            Add to Playlist
                          </div>
                          {playlists.map((pl) => (
                            <button
                              key={pl.id}
                              onClick={() => {
                                addToPlaylist(pl.id, t.id);
                                setMenuTrackId(null);
                              }}
                              className="flex w-full items-center gap-2 truncate rounded-[5px] px-2.5 py-1.5 text-left text-[12px] text-[var(--text-primary)] hover:bg-[var(--row-hover)]"
                            >
                              {pl.name}
                            </button>
                          ))}
                        </>
                      )}
                      {playlistId && (
                        <>
                          <div className="my-1 border-t border-[var(--border-subtle)]" />
                          <button
                            onClick={() => {
                              removeFromPlaylist(playlistId, t.id);
                              setMenuTrackId(null);
                            }}
                            className="flex w-full items-center gap-2 rounded-[5px] px-2.5 py-1.5 text-left text-[12px] text-[var(--accent)] hover:bg-[var(--row-hover)]"
                          >
                            <Trash2 size={12} />
                            Remove from Playlist
                          </button>
                        </>
                      )}
                    </div>
                  )}
                </div>
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
}
