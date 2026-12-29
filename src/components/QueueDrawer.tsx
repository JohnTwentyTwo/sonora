import { Disc3, Trash2, X } from "lucide-react";
import { useSonora } from "../store";
import { coverUrl, formatDuration } from "../types";

export default function QueueDrawer() {
  const queueOpen = useSonora((s) => s.queueOpen);
  const setQueueOpen = useSonora((s) => s.setQueueOpen);
  const queue = useSonora((s) => s.queue);
  const queueIndex = useSonora((s) => s.queueIndex);
  const trackMap = useSonora((s) => s.trackMap);
  const playQueue = useSonora((s) => s.playQueue);
  const removeFromQueue = useSonora((s) => s.removeFromQueue);
  const clearQueue = useSonora((s) => s.clearQueue);

  if (!queueOpen) return null;

  return (
    <aside className="glass-popover fixed bottom-0 right-0 top-[60px] z-30 flex w-[300px] flex-col border-l border-[var(--border-strong)] shadow-2xl">
      <div className="flex items-center justify-between border-b border-[var(--border-subtle)] px-4 py-3">
        <div>
          <h3 className="text-[13.5px] font-semibold text-[var(--text-primary)]">
            Play Queue
          </h3>
          <div className="tabular-nums text-[11px] text-[var(--text-tertiary)]">
            {queue.length} {queue.length === 1 ? "track" : "tracks"}
          </div>
        </div>
        <div className="flex items-center gap-1">
          {queue.length > 0 && (
            <button
              onClick={() => clearQueue()}
              title="Clear queue"
              className="rounded-md px-2 py-1 text-[11.5px] font-medium text-[var(--text-secondary)] hover:bg-[var(--row-hover)] hover:text-[var(--accent)]"
            >
              Clear
            </button>
          )}
          <button
            onClick={() => setQueueOpen(false)}
            aria-label="Close queue"
            className="flex h-7 w-7 items-center justify-center rounded-md text-[var(--text-tertiary)] hover:bg-[var(--row-hover)] hover:text-[var(--text-primary)]"
          >
            <X size={14} />
          </button>
        </div>
      </div>

      <div className="flex-1 overflow-y-auto px-2 py-2">
        {queue.length === 0 ? (
          <div className="flex h-40 items-center justify-center text-[12.5px] text-[var(--text-tertiary)]">
            Queue is empty
          </div>
        ) : (
          queue.map((id, idx) => {
            const t = trackMap[id];
            if (!t) return null;
            const art = coverUrl(t.coverHash);
            const active = idx === queueIndex;
            return (
              <div
                key={`${id}-${idx}`}
                className={`group flex items-center gap-2.5 rounded-md px-2 py-1.5 transition-colors ${
                  active ? "bg-[var(--row-active)]" : "hover:bg-[var(--row-hover)]"
                }`}
              >
                <button
                  onClick={() => playQueue(queue, idx)}
                  className="flex min-w-0 flex-1 items-center gap-2.5 text-left"
                >
                  <div className="h-9 w-9 shrink-0 overflow-hidden rounded-[5px] bg-[var(--bg-surface)]">
                    {art ? (
                      <img src={art} alt="" className="h-full w-full object-cover" />
                    ) : (
                      <div className="flex h-full w-full items-center justify-center text-[var(--text-tertiary)]">
                        <Disc3 size={15} />
                      </div>
                    )}
                  </div>
                  <div className="min-w-0 flex-1">
                    <div
                      className={`truncate text-[12.5px] font-medium ${
                        active ? "text-[var(--accent)]" : "text-[var(--text-primary)]"
                      }`}
                    >
                      {t.title}
                    </div>
                    <div className="truncate text-[11px] text-[var(--text-secondary)]">
                      {t.artist}
                    </div>
                  </div>
                </button>
                <span className="tabular-nums shrink-0 text-[11px] text-[var(--text-tertiary)] group-hover:hidden">
                  {formatDuration(t.durationMs)}
                </span>
                <button
                  onClick={() => removeFromQueue(idx)}
                  aria-label={`Remove ${t.title} from queue`}
                  className="hidden h-6 w-6 shrink-0 items-center justify-center rounded-[4px] text-[var(--text-tertiary)] hover:text-[var(--accent)] group-hover:flex"
                >
                  <Trash2 size={12} />
                </button>
              </div>
            );
          })
        )}
      </div>
    </aside>
  );
}
