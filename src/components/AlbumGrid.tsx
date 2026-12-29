import { Disc3, Play } from "lucide-react";
import { useSonora } from "../store";
import { type AlbumGroup, coverUrl, isHiRes } from "../types";

interface AlbumGridProps {
  albums: AlbumGroup[];
  title?: string;
}

export default function AlbumGrid({ albums, title = "Albums" }: AlbumGridProps) {
  const setNav = useSonora((s) => s.setNav);
  const playQueue = useSonora((s) => s.playQueue);

  return (
    <div className="px-7 py-6">
      <div className="mb-5 flex items-baseline justify-between">
        <h1 className="text-[24px] font-bold tracking-tight text-[var(--text-primary)]">
          {title}
        </h1>
        <span className="tabular-nums text-[12px] text-[var(--text-tertiary)]">
          {albums.length} albums
        </span>
      </div>

      {albums.length === 0 ? (
        <div className="flex h-[280px] flex-col items-center justify-center gap-2 rounded-lg border border-[var(--border-subtle)] bg-[var(--bg-surface)] text-center">
          <Disc3 size={28} className="text-[var(--text-tertiary)]" />
          <p className="text-[13px] text-[var(--text-secondary)]">
            No albums match your library or search query.
          </p>
        </div>
      ) : (
        <div className="grid grid-cols-[repeat(auto-fill,minmax(168px,1fr))] gap-x-5 gap-y-6">
          {albums.map((album) => {
            const art = coverUrl(album.coverHash);
            const hiRes = isHiRes(album.maxBitDepth, album.maxSampleRate);
            return (
              <div key={album.key} className="group flex flex-col">
                <div
                  onClick={() => setNav({ type: "album", key: album.key })}
                  className="relative mb-2.5 aspect-square w-full cursor-pointer overflow-hidden rounded-lg border border-[var(--border-subtle)] bg-[var(--bg-surface)]"
                >
                  {art ? (
                    <img
                      src={art}
                      alt={album.album}
                      loading="lazy"
                      className="h-full w-full object-cover transition-transform duration-200 group-hover:scale-[1.03]"
                    />
                  ) : (
                    <div className="flex h-full w-full items-center justify-center text-[var(--text-tertiary)]">
                      <Disc3 size={42} />
                    </div>
                  )}

                  {hiRes && (
                    <span
                      title={`${album.maxBitDepth}-bit / ${(album.maxSampleRate / 1000).toFixed(1)} kHz`}
                      className="absolute right-2 top-2 rounded-[4px] border border-[var(--hires-gold)]/70 bg-black/70 px-1.5 py-[1px] text-[9.5px] font-semibold text-[var(--hires-gold)]"
                    >
                      Hi-Res
                    </span>
                  )}

                  <button
                    onClick={(e) => {
                      e.stopPropagation();
                      playQueue(
                        album.tracks.map((t) => t.id),
                        0
                      );
                    }}
                    title={`Play ${album.album}`}
                    aria-label={`Play ${album.album}`}
                    className="absolute bottom-2.5 right-2.5 flex h-9 w-9 items-center justify-center rounded-md bg-[var(--accent)] text-white opacity-0 shadow-lg transition-all duration-150 hover:bg-[var(--accent-hover)] group-hover:opacity-100"
                  >
                    <Play size={15} fill="currentColor" className="translate-x-[1px]" />
                  </button>
                </div>

                <button
                  onClick={() => setNav({ type: "album", key: album.key })}
                  className="truncate text-left text-[13px] font-semibold text-[var(--text-primary)] hover:underline"
                >
                  {album.album}
                </button>
                <div className="flex items-center justify-between gap-2 text-[12px] text-[var(--text-secondary)]">
                  <span className="truncate">{album.albumArtist}</span>
                  {album.year > 0 && (
                    <span className="tabular-nums shrink-0 text-[11px] text-[var(--text-tertiary)]">
                      {album.year}
                    </span>
                  )}
                </div>
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
}
