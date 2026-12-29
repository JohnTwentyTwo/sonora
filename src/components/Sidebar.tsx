import {
  Disc3,
  Heart,
  ListMusic,
  MicVocal,
  Music,
  Plus,
  RefreshCw,
  Search,
  Settings,
  Trash2,
  X,
} from "lucide-react";
import { useState, type RefObject } from "react";
import { useSonora } from "../store";

interface SidebarProps {
  searchInputRef: RefObject<HTMLInputElement | null>;
}

export default function Sidebar({ searchInputRef }: SidebarProps) {
  const nav = useSonora((s) => s.nav);
  const setNav = useSonora((s) => s.setNav);
  const searchQuery = useSonora((s) => s.searchQuery);
  const setSearchQuery = useSonora((s) => s.setSearchQuery);
  const playlists = useSonora((s) => s.playlists);
  const tracks = useSonora((s) => s.tracks);
  const scanProgress = useSonora((s) => s.scanProgress);
  const createPlaylist = useSonora((s) => s.createPlaylist);
  const deletePlaylist = useSonora((s) => s.deletePlaylist);
  const scanLibrary = useSonora((s) => s.scanLibrary);

  const [creating, setCreating] = useState(false);
  const [newName, setNewName] = useState("");

  const favCount = tracks.filter((t) => t.isFavorite).length;

  const submitPlaylist = async () => {
    const trimmed = newName.trim();
    if (trimmed) {
      const pl = await createPlaylist(trimmed);
      if (pl) setNav({ type: "playlist", id: pl.id });
    }
    setNewName("");
    setCreating(false);
  };

  const navItemClass = (active: boolean) =>
    `flex w-full items-center justify-between rounded-md px-2.5 py-[7px] text-[13px] font-medium transition-colors ${
      active
        ? "bg-[var(--row-active)] text-[var(--accent)]"
        : "text-[var(--text-secondary)] hover:bg-[var(--row-hover)] hover:text-[var(--text-primary)]"
    }`;

  return (
    <aside className="glass-sidebar flex h-full w-[220px] shrink-0 flex-col border-r border-[var(--border-subtle)] px-3 py-3">
      {/* Search field */}
      <div className="relative mb-4">
        <Search
          size={13}
          className="pointer-events-none absolute left-2.5 top-1/2 -translate-y-1/2 text-[var(--text-tertiary)]"
        />
        <input
          ref={searchInputRef}
          type="text"
          value={searchQuery}
          onChange={(e) => setSearchQuery(e.target.value)}
          placeholder="Search library (Ctrl+K)"
          className="h-8 w-full rounded-md border border-[var(--border-subtle)] bg-[var(--input-bg)] pl-8 pr-7 text-[12.5px] text-[var(--text-primary)] placeholder:text-[var(--text-tertiary)] focus:border-[var(--accent)] focus:outline-none"
        />
        {searchQuery && (
          <button
            onClick={() => setSearchQuery("")}
            aria-label="Clear search"
            className="absolute right-2 top-1/2 -translate-y-1/2 text-[var(--text-tertiary)] hover:text-[var(--text-primary)]"
          >
            <X size={12} />
          </button>
        )}
      </div>

      {/* Primary library nav */}
      <div className="mb-1 px-2 text-[11px] font-semibold text-[var(--text-tertiary)]">
        Library
      </div>
      <nav className="mb-5 flex flex-col gap-0.5">
        <button
          onClick={() => setNav({ type: "albums" })}
          className={navItemClass(nav.type === "albums" || nav.type === "album")}
        >
          <span className="flex items-center gap-2.5">
            <Disc3 size={15} />
            Albums
          </span>
        </button>
        <button
          onClick={() => setNav({ type: "artists" })}
          className={navItemClass(nav.type === "artists")}
        >
          <span className="flex items-center gap-2.5">
            <MicVocal size={15} />
            Artists
          </span>
        </button>
        <button
          onClick={() => setNav({ type: "songs" })}
          className={navItemClass(nav.type === "songs")}
        >
          <span className="flex items-center gap-2.5">
            <Music size={15} />
            Songs
          </span>
          <span className="tabular-nums text-[11px] text-[var(--text-tertiary)]">
            {tracks.length}
          </span>
        </button>
        <button
          onClick={() => setNav({ type: "favorites" })}
          className={navItemClass(nav.type === "favorites")}
        >
          <span className="flex items-center gap-2.5">
            <Heart size={15} />
            Favorites
          </span>
          {favCount > 0 && (
            <span className="tabular-nums text-[11px] text-[var(--text-tertiary)]">
              {favCount}
            </span>
          )}
        </button>
      </nav>

      {/* Playlists section */}
      <div className="mb-1 flex items-center justify-between px-2">
        <span className="text-[11px] font-semibold text-[var(--text-tertiary)]">
          Playlists
        </span>
        <button
          onClick={() => setCreating(true)}
          title="New playlist"
          aria-label="Create playlist"
          className="flex h-5 w-5 items-center justify-center rounded-[4px] text-[var(--text-tertiary)] hover:bg-[var(--row-hover)] hover:text-[var(--text-primary)]"
        >
          <Plus size={13} />
        </button>
      </div>

      <div className="flex min-h-0 flex-1 flex-col gap-0.5 overflow-y-auto">
        {creating && (
          <input
            autoFocus
            type="text"
            value={newName}
            onChange={(e) => setNewName(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Enter") submitPlaylist();
              if (e.key === "Escape") {
                setCreating(false);
                setNewName("");
              }
            }}
            onBlur={submitPlaylist}
            placeholder="Playlist name"
            className="mb-1 h-8 rounded-md border border-[var(--accent)] bg-[var(--input-bg)] px-2.5 text-[12.5px] text-[var(--text-primary)] focus:outline-none"
          />
        )}
        {playlists.map((pl) => {
          const active = nav.type === "playlist" && nav.id === pl.id;
          return (
            <div
              key={pl.id}
              className={`group flex items-center justify-between rounded-md px-2.5 py-[6px] text-[13px] font-medium transition-colors ${
                active
                  ? "bg-[var(--row-active)] text-[var(--accent)]"
                  : "text-[var(--text-secondary)] hover:bg-[var(--row-hover)] hover:text-[var(--text-primary)]"
              }`}
            >
              <button
                onClick={() => setNav({ type: "playlist", id: pl.id })}
                className="flex min-w-0 flex-1 items-center gap-2.5 text-left"
              >
                <ListMusic size={14} className="shrink-0" />
                <span className="truncate">{pl.name}</span>
              </button>
              <button
                onClick={() => deletePlaylist(pl.id)}
                title="Delete playlist"
                aria-label={`Delete playlist ${pl.name}`}
                className="hidden h-5 w-5 shrink-0 items-center justify-center rounded-[4px] text-[var(--text-tertiary)] hover:text-[var(--accent)] group-hover:flex"
              >
                <Trash2 size={12} />
              </button>
            </div>
          );
        })}
        {playlists.length === 0 && !creating && (
          <div className="px-2 py-2 text-[11.5px] text-[var(--text-tertiary)]">
            No playlists yet
          </div>
        )}
      </div>

      {/* Bottom scan progress & settings */}
      <div className="mt-2 border-t border-[var(--border-subtle)] pt-2">
        {scanProgress && (
          <div className="mb-2 rounded-md bg-[var(--bg-surface)] px-2.5 py-2">
            <div className="mb-1 flex items-center justify-between text-[11px] text-[var(--text-secondary)]">
              <span className="flex items-center gap-1.5">
                <RefreshCw size={11} className="animate-spin text-[var(--accent)]" />
                Scanning
              </span>
              <span className="tabular-nums">
                {scanProgress.scanned}/{scanProgress.total}
              </span>
            </div>
            <div className="h-[2px] w-full overflow-hidden rounded-sm bg-[var(--border-subtle)]">
              <div
                className="h-full bg-[var(--accent)] transition-all"
                style={{
                  width: `${scanProgress.total > 0 ? (scanProgress.scanned / scanProgress.total) * 100 : 0}%`,
                }}
              />
            </div>
          </div>
        )}
        <div className="flex items-center gap-1">
          <button
            onClick={() => setNav({ type: "settings" })}
            className={navItemClass(nav.type === "settings")}
          >
            <span className="flex items-center gap-2.5">
              <Settings size={15} />
              Settings
            </span>
          </button>
          <button
            onClick={() => scanLibrary()}
            title="Rescan folders"
            aria-label="Rescan library folders"
            className="flex h-8 w-8 shrink-0 items-center justify-center rounded-md text-[var(--text-tertiary)] hover:bg-[var(--row-hover)] hover:text-[var(--text-primary)]"
          >
            <RefreshCw size={13} />
          </button>
        </div>
      </div>
    </aside>
  );
}
