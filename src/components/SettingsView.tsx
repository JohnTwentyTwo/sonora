import { open } from "@tauri-apps/plugin-dialog";
import { FolderPlus, RefreshCw, Trash2 } from "lucide-react";
import { useSonora } from "../store";

export default function SettingsView() {
  const folders = useSonora((s) => s.folders);
  const tracks = useSonora((s) => s.tracks);
  const status = useSonora((s) => s.status);
  const addFolder = useSonora((s) => s.addFolder);
  const removeFolder = useSonora((s) => s.removeFolder);
  const scanLibrary = useSonora((s) => s.scanLibrary);

  const handleAddFolder = async () => {
    const selected = await open({ directory: true, multiple: false, title: "Select Music Folder" });
    if (typeof selected === "string" && selected.length > 0) {
      await addFolder(selected);
    }
  };

  const totalGb = (tracks.reduce((acc, t) => acc + t.fileSize, 0) / 1024 ** 3).toFixed(2);

  return (
    <div className="max-w-[760px] px-7 py-6">
      <h1 className="mb-6 text-[24px] font-bold tracking-tight text-[var(--text-primary)]">
        Settings
      </h1>

      {/* Library Folders */}
      <section className="mb-7 rounded-lg border border-[var(--border-subtle)] bg-[var(--bg-surface)] p-5">
        <div className="mb-3 flex items-center justify-between">
          <div>
            <h2 className="text-[14px] font-semibold text-[var(--text-primary)]">
              Music Folders
            </h2>
            <p className="text-[12px] text-[var(--text-secondary)]">
              Sonora reads tracks directly from disk without copying them.
            </p>
          </div>
          <div className="flex items-center gap-2">
            <button
              onClick={() => scanLibrary()}
              className="flex h-8 items-center gap-1.5 rounded-md border border-[var(--border-strong)] bg-[var(--bg-content)] px-3 text-[12px] font-medium text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)]"
            >
              <RefreshCw size={12} />
              Rescan
            </button>
            <button
              onClick={handleAddFolder}
              className="flex h-8 items-center gap-1.5 rounded-md bg-[var(--accent)] px-3 text-[12px] font-semibold text-white hover:bg-[var(--accent-hover)]"
            >
              <FolderPlus size={13} />
              Add Folder
            </button>
          </div>
        </div>

        <div className="flex flex-col gap-1.5">
          {folders.map((folder) => (
            <div
              key={folder}
              className="flex items-center justify-between rounded-md border border-[var(--border-subtle)] bg-[var(--bg-content)] px-3 py-2"
            >
              <span className="truncate text-[12.5px] text-[var(--text-primary)]">
                {folder}
              </span>
              <button
                onClick={() => removeFolder(folder)}
                aria-label={`Remove ${folder}`}
                className="flex h-6 w-6 items-center justify-center rounded-[4px] text-[var(--text-tertiary)] hover:bg-[var(--row-hover)] hover:text-[var(--accent)]"
              >
                <Trash2 size={13} />
              </button>
            </div>
          ))}
          {folders.length === 0 && (
            <div className="rounded-md border border-dashed border-[var(--border-strong)] px-3 py-4 text-center text-[12px] text-[var(--text-tertiary)]">
              No music folders configured. Click Add Folder to start.
            </div>
          )}
        </div>

        <div className="mt-3 tabular-nums text-[11.5px] text-[var(--text-tertiary)]">
          Indexed: {tracks.length} tracks ({totalGb} GB on disk)
        </div>
      </section>

      {/* Audio Engine Info */}
      <section className="mb-7 rounded-lg border border-[var(--border-subtle)] bg-[var(--bg-surface)] p-5">
        <h2 className="mb-2 text-[14px] font-semibold text-[var(--text-primary)]">
          Audio Engine
        </h2>
        <div className="flex flex-col gap-1.5 text-[12.5px]">
          <div className="flex justify-between">
            <span className="text-[var(--text-secondary)]">Decoder</span>
            <span className="text-[var(--text-primary)]">Symphonia (FLAC, ALAC, WAV, MP3, AAC, OGG)</span>
          </div>
          <div className="flex justify-between">
            <span className="text-[var(--text-secondary)]">Active Mode</span>
            <span className="text-[var(--text-primary)]">{status.actualMode}</span>
          </div>
          <div className="flex justify-between">
            <span className="text-[var(--text-secondary)]">Output Device</span>
            <span className="text-[var(--text-primary)]">{status.deviceName}</span>
          </div>
          <div className="flex justify-between">
            <span className="text-[var(--text-secondary)]">Bit-Perfect Lock</span>
            <span className="text-[var(--text-primary)]">
              {status.bitPerfectLock ? "Enabled (100% unity gain)" : "Disabled"}
            </span>
          </div>
        </div>
      </section>

      {/* Keyboard Shortcuts */}
      <section className="rounded-lg border border-[var(--border-subtle)] bg-[var(--bg-surface)] p-5">
        <h2 className="mb-3 text-[14px] font-semibold text-[var(--text-primary)]">
          Keyboard Shortcuts
        </h2>
        <div className="grid grid-cols-2 gap-x-8 gap-y-2 text-[12px]">
          {[
            ["Space", "Play / Pause"],
            ["Ctrl + Right", "Next track"],
            ["Ctrl + Left", "Previous track"],
            ["Ctrl + Up / Down", "Volume up / down"],
            ["Ctrl + K", "Focus search"],
            ["Ctrl + L", "Toggle fullscreen lyrics"],
            ["Esc", "Close overlays & popovers"],
          ].map(([key, desc]) => (
            <div key={key} className="flex items-center justify-between">
              <span className="text-[var(--text-secondary)]">{desc}</span>
              <kbd className="rounded-[4px] border border-[var(--border-strong)] bg-[var(--bg-content)] px-1.5 py-[1px] text-[10.5px] font-medium text-[var(--text-primary)]">
                {key}
              </kbd>
            </div>
          ))}
        </div>
      </section>
    </div>
  );
}
