import { Disc3, Play } from "lucide-react";
import { useMemo } from "react";
import { useSonora } from "../store";
import { coverUrl, groupAlbums, type Track } from "../types";
import TrackTable from "./TrackTable";

interface ArtistViewProps {
  tracks: Track[];
}

export default function ArtistView({ tracks }: ArtistViewProps) {
  const selectedArtist = useSonora((s) => s.selectedArtist);
  const setSelectedArtist = useSonora((s) => s.setSelectedArtist);
  const setNav = useSonora((s) => s.setNav);
  const playQueue = useSonora((s) => s.playQueue);

  const artists = useMemo(() => {
    const map = new Map<string, Track[]>();
    for (const t of tracks) {
      const key = t.albumArtist || t.artist || "Unknown Artist";
      const list = map.get(key) ?? [];
      list.push(t);
      map.set(key, list);
    }
    return Array.from(map.entries())
      .map(([name, list]) => ({ name, tracks: list, albums: groupAlbums(list) }))
      .sort((a, b) => a.name.localeCompare(b.name));
  }, [tracks]);

  const active = artists.find((a) => a.name === selectedArtist) ?? artists[0] ?? null;

  return (
    <div className="flex h-full min-h-0">
      {/* Artist list pane */}
      <div className="flex h-full w-[250px] shrink-0 flex-col border-r border-[var(--border-subtle)] overflow-y-auto px-3 py-4">
        <h2 className="mb-3 px-2 text-[18px] font-bold tracking-tight text-[var(--text-primary)]">
          Artists
        </h2>
        <div className="flex flex-col gap-0.5">
          {artists.map((a) => {
            const isSel = active?.name === a.name;
            const thumb = coverUrl(a.albums.find((al) => al.coverHash)?.coverHash ?? null);
            return (
              <button
                key={a.name}
                onClick={() => setSelectedArtist(a.name)}
                className={`flex items-center gap-2.5 rounded-md px-2 py-1.5 text-left transition-colors ${
                  isSel
                    ? "bg-[var(--row-active)] text-[var(--accent)]"
                    : "text-[var(--text-secondary)] hover:bg-[var(--row-hover)] hover:text-[var(--text-primary)]"
                }`}
              >
                <div className="h-8 w-8 shrink-0 overflow-hidden rounded-[6px] bg-[var(--bg-surface)]">
                  {thumb ? (
                    <img src={thumb} alt="" className="h-full w-full object-cover" />
                  ) : (
                    <div className="flex h-full w-full items-center justify-center text-[var(--text-tertiary)]">
                      <Disc3 size={14} />
                    </div>
                  )}
                </div>
                <div className="min-w-0 flex-1">
                  <div className="truncate text-[12.5px] font-medium">{a.name}</div>
                  <div className="tabular-nums text-[10.5px] text-[var(--text-tertiary)]">
                    {a.tracks.length} {a.tracks.length === 1 ? "song" : "songs"}
                  </div>
                </div>
              </button>
            );
          })}
        </div>
      </div>

      {/* Selected artist details */}
      <div className="min-w-0 flex-1 overflow-y-auto px-7 py-6">
        {active ? (
          <>
            <div className="mb-6 flex items-end justify-between gap-4">
              <div>
                <h1 className="text-[28px] font-bold tracking-tight text-[var(--text-primary)]">
                  {active.name}
                </h1>
                <div className="mt-1 tabular-nums text-[12.5px] text-[var(--text-secondary)]">
                  {active.albums.length} {active.albums.length === 1 ? "album" : "albums"} —{" "}
                  {active.tracks.length} {active.tracks.length === 1 ? "song" : "songs"}
                </div>
              </div>
              <button
                onClick={() =>
                  playQueue(
                    active.tracks.map((t) => t.id),
                    0
                  )
                }
                className="flex h-9 items-center gap-2 rounded-md bg-[var(--accent)] px-4 text-[13px] font-semibold text-white hover:bg-[var(--accent-hover)]"
              >
                <Play size={14} fill="currentColor" />
                Play All
              </button>
            </div>

            {active.albums.length > 0 && (
              <div className="mb-7">
                <h3 className="mb-3 text-[13px] font-semibold text-[var(--text-secondary)]">
                  Albums
                </h3>
                <div className="grid grid-cols-[repeat(auto-fill,minmax(140px,1fr))] gap-4">
                  {active.albums.map((al) => {
                    const art = coverUrl(al.coverHash);
                    return (
                      <button
                        key={al.key}
                        onClick={() => setNav({ type: "album", key: al.key })}
                        className="group flex flex-col text-left"
                      >
                        <div className="mb-2 aspect-square w-full overflow-hidden rounded-lg border border-[var(--border-subtle)] bg-[var(--bg-surface)]">
                          {art ? (
                            <img
                              src={art}
                              alt={al.album}
                              className="h-full w-full object-cover transition-transform group-hover:scale-[1.03]"
                            />
                          ) : (
                            <div className="flex h-full w-full items-center justify-center text-[var(--text-tertiary)]">
                              <Disc3 size={28} />
                            </div>
                          )}
                        </div>
                        <span className="truncate text-[12.5px] font-semibold text-[var(--text-primary)]">
                          {al.album}
                        </span>
                        {al.year > 0 && (
                          <span className="tabular-nums text-[11px] text-[var(--text-tertiary)]">
                            {al.year}
                          </span>
                        )}
                      </button>
                    );
                  })}
                </div>
              </div>
            )}

            <h3 className="mb-2 text-[13px] font-semibold text-[var(--text-secondary)]">
              Songs
            </h3>
            <TrackTable tracks={active.tracks} showAlbum />
          </>
        ) : (
          <div className="flex h-full items-center justify-center text-[var(--text-tertiary)]">
            No artists found
          </div>
        )}
      </div>
    </div>
  );
}
