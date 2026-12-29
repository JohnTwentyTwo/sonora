import { ArrowLeft, Disc3, Play, Shuffle } from "lucide-react";
import { useSonora } from "../store";
import {
  type AlbumGroup,
  coverUrl,
  formatDuration,
  formatSampleRate,
  isHiRes,
} from "../types";
import TrackTable from "./TrackTable";

interface AlbumDetailProps {
  album: AlbumGroup;
}

export default function AlbumDetail({ album }: AlbumDetailProps) {
  const setNav = useSonora((s) => s.setNav);
  const playQueue = useSonora((s) => s.playQueue);

  const art = coverUrl(album.coverHash);
  const hiRes = isHiRes(album.maxBitDepth, album.maxSampleRate);
  const totalMin = Math.round(album.totalDurationMs / 60000);

  const handleShufflePlay = () => {
    const ids = album.tracks.map((t) => t.id);
    for (let i = ids.length - 1; i > 0; i--) {
      const j = Math.floor(Math.random() * (i + 1));
      [ids[i], ids[j]] = [ids[j], ids[i]];
    }
    playQueue(ids, 0);
  };

  return (
    <div className="px-7 py-5">
      <button
        onClick={() => setNav({ type: "albums" })}
        className="mb-4 flex items-center gap-1.5 rounded-md px-2 py-1 text-[12.5px] font-medium text-[var(--text-secondary)] hover:bg-[var(--row-hover)] hover:text-[var(--text-primary)]"
      >
        <ArrowLeft size={14} />
        Back to Albums
      </button>

      {/* Hero header */}
      <div className="mb-7 flex items-end gap-6">
        <div className="h-[208px] w-[208px] shrink-0 overflow-hidden rounded-lg border border-[var(--border-subtle)] bg-[var(--bg-surface)] shadow-xl">
          {art ? (
            <img src={art} alt={album.album} className="h-full w-full object-cover" />
          ) : (
            <div className="flex h-full w-full items-center justify-center text-[var(--text-tertiary)]">
              <Disc3 size={64} />
            </div>
          )}
        </div>

        <div className="min-w-0 flex-1 pb-1">
          <h1 className="mb-1 text-[28px] font-bold tracking-tight text-[var(--text-primary)] leading-tight">
            {album.album}
          </h1>
          <div className="mb-3 text-[16px] font-medium text-[var(--accent)]">
            {album.albumArtist}
          </div>

          <div className="mb-5 flex flex-wrap items-center gap-2 text-[12px] text-[var(--text-secondary)]">
            {album.year > 0 && <span className="tabular-nums">{album.year}</span>}
            {album.genre && <span>{album.genre}</span>}
            <span className="tabular-nums">
              {album.tracks.length} {album.tracks.length === 1 ? "song" : "songs"} ({totalMin} min)
            </span>
            <span
              className={`rounded-[4px] border px-1.5 py-[1px] text-[10.5px] font-semibold ${
                hiRes
                  ? "border-[var(--hires-gold)]/60 text-[var(--hires-gold)] bg-[var(--hires-gold)]/10"
                  : "border-[var(--border-strong)] text-[var(--text-secondary)]"
              }`}
            >
              {album.codec} {album.maxBitDepth}-bit / {formatSampleRate(album.maxSampleRate)}
              {hiRes ? " Hi-Res Lossless" : " Lossless"}
            </span>
          </div>

          <div className="flex items-center gap-2.5">
            <button
              onClick={() =>
                playQueue(
                  album.tracks.map((t) => t.id),
                  0
                )
              }
              className="flex h-9 items-center gap-2 rounded-md bg-[var(--accent)] px-5 text-[13px] font-semibold text-white transition-colors hover:bg-[var(--accent-hover)]"
            >
              <Play size={14} fill="currentColor" />
              Play
            </button>
            <button
              onClick={handleShufflePlay}
              className="flex h-9 items-center gap-2 rounded-md border border-[var(--border-strong)] bg-[var(--bg-surface)] px-4 text-[13px] font-medium text-[var(--text-primary)] transition-colors hover:bg-[var(--bg-surface-hover)]"
            >
              <Shuffle size={14} />
              Shuffle
            </button>
            <span className="ml-2 tabular-nums text-[11.5px] text-[var(--text-tertiary)]">
              Total {formatDuration(album.totalDurationMs)}
            </span>
          </div>
        </div>
      </div>

      <TrackTable tracks={album.tracks} showAlbum={false} showDiscHeaders />
    </div>
  );
}
