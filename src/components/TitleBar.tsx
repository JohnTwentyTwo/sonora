import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  Disc3,
  ListMusic,
  Lock,
  Maximize2,
  Mic2,
  Minus,
  Moon,
  Pause,
  Play,
  Repeat,
  Repeat1,
  Shuffle,
  SkipBack,
  SkipForward,
  Speaker,
  Sun,
  Volume2,
  VolumeX,
  X,
} from "lucide-react";
import { useState } from "react";
import { useSonora } from "../store";
import {
  coverUrl,
  formatDuration,
  formatSampleRate,
  isHiRes,
  isLosslessCodec,
} from "../types";

export default function TitleBar() {
  const status = useSonora((s) => s.status);
  const trackMap = useSonora((s) => s.trackMap);
  const shuffle = useSonora((s) => s.shuffle);
  const repeat = useSonora((s) => s.repeat);
  const lyricsOpen = useSonora((s) => s.lyricsOpen);
  const queueOpen = useSonora((s) => s.queueOpen);
  const outputOpen = useSonora((s) => s.outputOpen);
  const theme = useSonora((s) => s.theme);

  const togglePlayPause = useSonora((s) => s.togglePlayPause);
  const playNext = useSonora((s) => s.playNext);
  const playPrev = useSonora((s) => s.playPrev);
  const seek = useSonora((s) => s.seek);
  const setVolume = useSonora((s) => s.setVolume);
  const toggleShuffle = useSonora((s) => s.toggleShuffle);
  const cycleRepeat = useSonora((s) => s.cycleRepeat);
  const setLyricsOpen = useSonora((s) => s.setLyricsOpen);
  const setQueueOpen = useSonora((s) => s.setQueueOpen);
  const setOutputOpen = useSonora((s) => s.setOutputOpen);
  const toggleTheme = useSonora((s) => s.toggleTheme);

  const [draggingSeek, setDraggingSeek] = useState<number | null>(null);
  const [prevVol, setPrevVol] = useState(0.85);

  const track = status.trackId ? trackMap[status.trackId] : null;
  const art = coverUrl(track?.coverHash ?? null);
  const duration = status.durationMs || track?.durationMs || 0;
  const position = draggingSeek !== null ? draggingSeek : status.positionMs;
  const progressPct = duration > 0 ? Math.min(100, (position / duration) * 100) : 0;

  const codec = status.sourceCodec || track?.codec || "";
  const bits = status.sourceBits || track?.bitDepth || 0;
  const sr = status.sourceSampleRate || track?.sampleRate || 0;
  const br = status.sourceBitrateKbps || track?.bitrateKbps || 0;
  const hiRes = isHiRes(bits, sr);
  const lossless = isLosslessCodec(codec);

  const appWindow = getCurrentWindow();

  const toggleMute = () => {
    if (status.bitPerfectLock) return;
    if (status.volume > 0.001) {
      setPrevVol(status.volume);
      setVolume(0);
    } else {
      setVolume(prevVol || 0.85);
    }
  };

  return (
    <header
      data-tauri-drag-region
      className="glass-chrome relative z-40 flex h-[60px] shrink-0 items-center gap-3 border-b border-[var(--border-subtle)] px-3"
    >
      {/* Left: Transport controls */}
      <div className="flex shrink-0 items-center gap-1" data-tauri-drag-region="false">
        <button
          onClick={toggleShuffle}
          title="Shuffle"
          aria-label="Toggle shuffle"
          className={`flex h-8 w-8 items-center justify-center rounded-md transition-colors hover:bg-[var(--row-hover)] ${
            shuffle ? "text-[var(--accent)]" : "text-[var(--text-secondary)]"
          }`}
        >
          <Shuffle size={14} strokeWidth={2} />
        </button>
        <button
          onClick={playPrev}
          title="Previous (Ctrl+Left)"
          aria-label="Previous track"
          className="flex h-8 w-8 items-center justify-center rounded-md text-[var(--text-primary)] transition-colors hover:bg-[var(--row-hover)]"
        >
          <SkipBack size={16} fill="currentColor" />
        </button>
        <button
          onClick={togglePlayPause}
          title="Play / Pause (Space)"
          aria-label={status.isPlaying && !status.isPaused ? "Pause" : "Play"}
          className="flex h-9 w-9 items-center justify-center rounded-md bg-[var(--accent)] text-white transition-colors hover:bg-[var(--accent-hover)]"
        >
          {status.isPlaying && !status.isPaused ? (
            <Pause size={16} fill="currentColor" />
          ) : (
            <Play size={16} fill="currentColor" className="translate-x-[1px]" />
          )}
        </button>
        <button
          onClick={playNext}
          title="Next (Ctrl+Right)"
          aria-label="Next track"
          className="flex h-8 w-8 items-center justify-center rounded-md text-[var(--text-primary)] transition-colors hover:bg-[var(--row-hover)]"
        >
          <SkipForward size={16} fill="currentColor" />
        </button>
        <button
          onClick={cycleRepeat}
          title={`Repeat: ${repeat}`}
          aria-label="Cycle repeat mode"
          className={`flex h-8 w-8 items-center justify-center rounded-md transition-colors hover:bg-[var(--row-hover)] ${
            repeat !== "off" ? "text-[var(--accent)]" : "text-[var(--text-secondary)]"
          }`}
        >
          {repeat === "one" ? <Repeat1 size={14} strokeWidth={2} /> : <Repeat size={14} strokeWidth={2} />}
        </button>
      </div>

      {/* Center: Recessed macOS Now-Playing LCD */}
      <div
        className="relative mx-auto flex h-[44px] w-full max-w-[540px] min-w-[260px] flex-col justify-center overflow-hidden rounded-lg border border-[var(--border-subtle)] bg-[var(--bg-lcd)] px-2.5"
        data-tauri-drag-region="false"
      >
        {track ? (
          <>
            <div className="flex items-center gap-2.5">
              <div className="h-[30px] w-[30px] shrink-0 overflow-hidden rounded-[4px] bg-[var(--bg-surface)]">
                {art ? (
                  <img src={art} alt="" className="h-full w-full object-cover" />
                ) : (
                  <div className="flex h-full w-full items-center justify-center text-[var(--text-tertiary)]">
                    <Disc3 size={15} />
                  </div>
                )}
              </div>

              <div className="min-w-0 flex-1">
                <div className="flex items-center justify-between gap-2">
                  <span className="truncate text-[12.5px] font-semibold text-[var(--text-primary)] leading-tight">
                    {track.title}
                  </span>
                  <button
                    onClick={() => setOutputOpen(!outputOpen)}
                    title="View Signal Path & Output Settings"
                    className={`flex shrink-0 items-center gap-1 rounded-[4px] border px-1.5 py-[1px] text-[10px] font-semibold leading-tight transition-colors ${
                      status.isBitPerfect
                        ? "border-[var(--hires-gold)]/55 text-[var(--hires-gold)] bg-[var(--hires-gold)]/10"
                        : lossless
                        ? "border-[var(--border-strong)] text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
                        : "border-[var(--border-subtle)] text-[var(--text-tertiary)]"
                    }`}
                  >
                    <span
                      className={`inline-block h-1.5 w-1.5 rounded-full ${
                        status.isBitPerfect
                          ? "bg-[var(--signal-green)]"
                          : status.fallbackReason
                          ? "bg-[var(--signal-amber)]"
                          : "bg-[var(--text-tertiary)]"
                      }`}
                    />
                    <span>
                      {codec}
                      {lossless && bits > 0 ? ` ${bits}-bit` : ""}
                      {sr > 0 ? ` / ${formatSampleRate(sr)}` : ""}
                      {hiRes ? " Hi-Res" : ""}
                    </span>
                  </button>
                </div>

                <div className="flex items-center justify-between gap-2 text-[11px] text-[var(--text-secondary)] leading-tight">
                  <span className="truncate">
                    {track.artist} — {track.album}
                  </span>
                  <span className="tabular-nums shrink-0 text-[10px] text-[var(--text-tertiary)]">
                    {br > 0 ? `${br} kbps  ` : ""}
                    {formatDuration(position)} / {formatDuration(duration)}
                  </span>
                </div>
              </div>
            </div>

            {/* Integrated hairline seekbar at bottom edge of LCD */}
            <div className="absolute inset-x-0 bottom-0 h-[6px] flex items-end group">
              <div className="h-[2px] w-full bg-[var(--border-subtle)] group-hover:h-[4px] transition-all">
                <div
                  className="h-full bg-[var(--accent)]"
                  style={{ width: `${progressPct}%` }}
                />
              </div>
              <input
                type="range"
                min={0}
                max={Math.max(1, duration)}
                value={Math.min(position, Math.max(1, duration))}
                onChange={(e) => setDraggingSeek(Number(e.target.value))}
                onMouseUp={(e) => {
                  const val = Number((e.target as HTMLInputElement).value);
                  setDraggingSeek(null);
                  seek(val);
                }}
                onKeyUp={(e) => {
                  const val = Number((e.target as HTMLInputElement).value);
                  setDraggingSeek(null);
                  seek(val);
                }}
                aria-label="Seek position"
                className="sonora-slider absolute inset-x-0 -bottom-[4px] h-[12px] w-full opacity-0 hover:opacity-100"
              />
            </div>
          </>
        ) : (
          <div className="flex items-center justify-center gap-2 text-[12px] text-[var(--text-tertiary)]">
            <Disc3 size={14} />
            <span>Sonora Hi-Fi</span>
            <span className="text-[10px] opacity-70">{status.actualMode}</span>
          </div>
        )}
      </div>

      {/* Right: Volume + Output + Lyrics + Queue + Theme + Window controls */}
      <div className="flex shrink-0 items-center gap-1" data-tauri-drag-region="false">
        <div className="mr-1 flex items-center gap-1.5">
          <button
            onClick={toggleMute}
            title={status.bitPerfectLock ? "Volume locked at 100% (Bit-Perfect)" : "Mute / Unmute"}
            aria-label="Toggle mute"
            className="flex h-7 w-7 items-center justify-center rounded-md text-[var(--text-secondary)] hover:bg-[var(--row-hover)] hover:text-[var(--text-primary)]"
          >
            {status.bitPerfectLock ? (
              <Lock size={13} className="text-[var(--hires-gold)]" />
            ) : status.volume <= 0.001 ? (
              <VolumeX size={14} />
            ) : (
              <Volume2 size={14} />
            )}
          </button>
          <input
            type="range"
            min={0}
            max={1}
            step={0.01}
            disabled={status.bitPerfectLock}
            value={status.bitPerfectLock ? 1 : status.volume}
            onChange={(e) => setVolume(Number(e.target.value))}
            aria-label="Volume"
            className="sonora-slider thumb-visible w-[76px]"
          />
        </div>

        <button
          onClick={() => setOutputOpen(!outputOpen)}
          title="Audio Output & Signal Path"
          aria-label="Audio output settings"
          className={`flex h-8 w-8 items-center justify-center rounded-md transition-colors hover:bg-[var(--row-hover)] ${
            outputOpen
              ? "bg-[var(--row-active)] text-[var(--accent)]"
              : status.isBitPerfect
              ? "text-[var(--hires-gold)]"
              : "text-[var(--text-secondary)]"
          }`}
        >
          <Speaker size={15} />
        </button>
        <button
          onClick={() => setLyricsOpen(!lyricsOpen)}
          title="Lyrics (Ctrl+L)"
          aria-label="Toggle lyrics"
          className={`flex h-8 w-8 items-center justify-center rounded-md transition-colors hover:bg-[var(--row-hover)] ${
            lyricsOpen
              ? "bg-[var(--row-active)] text-[var(--accent)]"
              : "text-[var(--text-secondary)]"
          }`}
        >
          <Mic2 size={15} />
        </button>
        <button
          onClick={() => setQueueOpen(!queueOpen)}
          title="Play Queue"
          aria-label="Toggle play queue"
          className={`flex h-8 w-8 items-center justify-center rounded-md transition-colors hover:bg-[var(--row-hover)] ${
            queueOpen
              ? "bg-[var(--row-active)] text-[var(--accent)]"
              : "text-[var(--text-secondary)]"
          }`}
        >
          <ListMusic size={15} />
        </button>
        <button
          onClick={toggleTheme}
          title={theme === "dark" ? "Switch to Light Mode" : "Switch to Dark Mode"}
          aria-label="Toggle color theme"
          className="flex h-8 w-8 items-center justify-center rounded-md text-[var(--text-secondary)] transition-colors hover:bg-[var(--row-hover)] hover:text-[var(--text-primary)]"
        >
          {theme === "dark" ? <Sun size={14} /> : <Moon size={14} />}
        </button>

        {/* Subtle divider + Windows frameless window controls */}
        <div className="mx-1 h-4 w-[1px] bg-[var(--border-subtle)]" />
        <button
          onClick={() => appWindow.minimize()}
          aria-label="Minimize window"
          className="flex h-7 w-7 items-center justify-center rounded-md text-[var(--text-secondary)] hover:bg-[var(--row-hover)] hover:text-[var(--text-primary)]"
        >
          <Minus size={13} />
        </button>
        <button
          onClick={() => appWindow.toggleMaximize()}
          aria-label="Maximize window"
          className="flex h-7 w-7 items-center justify-center rounded-md text-[var(--text-secondary)] hover:bg-[var(--row-hover)] hover:text-[var(--text-primary)]"
        >
          <Maximize2 size={11} />
        </button>
        <button
          onClick={() => appWindow.close()}
          aria-label="Close window"
          className="flex h-7 w-7 items-center justify-center rounded-md text-[var(--text-secondary)] hover:bg-[#E81123] hover:text-white"
        >
          <X size={13} />
        </button>
      </div>
    </header>
  );
}
