import { Disc3, Mic2, RefreshCw, X } from "lucide-react";
import { useEffect, useMemo, useRef } from "react";
import { useSonora } from "../store";
import { coverUrl, formatSampleRate, isHiRes } from "../types";

export default function LyricsOverlay() {
  const lyricsOpen = useSonora((s) => s.lyricsOpen);
  const setLyricsOpen = useSonora((s) => s.setLyricsOpen);
  const status = useSonora((s) => s.status);
  const trackMap = useSonora((s) => s.trackMap);
  const lyrics = useSonora((s) => s.lyrics);
  const lyricsLoading = useSonora((s) => s.lyricsLoading);
  const loadLyrics = useSonora((s) => s.loadLyrics);
  const seek = useSonora((s) => s.seek);

  const activeLineRef = useRef<HTMLButtonElement | null>(null);
  const track = status.trackId ? trackMap[status.trackId] : null;
  const art = coverUrl(track?.coverHash ?? null);

  const activeIndex = useMemo(() => {
    if (!lyrics?.synced || lyrics.lines.length === 0) return -1;
    const pos = status.positionMs + 150; // slight lead for natural reading
    let idx = -1;
    for (let i = 0; i < lyrics.lines.length; i++) {
      if (lyrics.lines[i].timeMs <= pos) idx = i;
      else break;
    }
    return idx;
  }, [lyrics, status.positionMs]);

  useEffect(() => {
    if (lyricsOpen && activeLineRef.current) {
      activeLineRef.current.scrollIntoView({ behavior: "smooth", block: "center" });
    }
  }, [activeIndex, lyricsOpen]);

  if (!lyricsOpen) return null;

  const codec = status.sourceCodec || track?.codec || "";
  const bits = status.sourceBits || track?.bitDepth || 0;
  const sr = status.sourceSampleRate || track?.sampleRate || 0;
  const hiRes = isHiRes(bits, sr);

  return (
    <div className="fixed inset-0 top-[60px] z-30 flex overflow-hidden bg-[#0E0E12]">
      {/* Blurred album artwork backdrop + 45% dark scrim for high legibility */}
      {art && (
        <img
          src={art}
          alt=""
          aria-hidden="true"
          className="pointer-events-none absolute inset-0 h-full w-full scale-125 object-cover blur-[72px] saturate-150 opacity-65"
        />
      )}
      <div className="pointer-events-none absolute inset-0 bg-black/55" />

      <button
        onClick={() => setLyricsOpen(false)}
        aria-label="Close lyrics"
        className="absolute right-5 top-5 z-10 flex h-9 w-9 items-center justify-center rounded-md border border-white/15 bg-black/35 text-white/80 hover:bg-black/60 hover:text-white"
      >
        <X size={16} />
      </button>

      {/* Left: Large Artwork & Hi-Fi Info */}
      <div className="relative z-10 flex w-[42%] flex-col items-center justify-center px-10">
        <div className="w-full max-w-[360px]">
          <div className="mb-6 aspect-square w-full overflow-hidden rounded-xl border border-white/15 bg-black/40 shadow-2xl">
            {art ? (
              <img src={art} alt={track?.title ?? ""} className="h-full w-full object-cover" />
            ) : (
              <div className="flex h-full w-full items-center justify-center text-white/30">
                <Disc3 size={84} />
              </div>
            )}
          </div>
          {track && (
            <div>
              <h2 className="text-[22px] font-bold tracking-tight text-white leading-snug">
                {track.title}
              </h2>
              <p className="mt-1 text-[15px] text-white/75">{track.artist}</p>
              <p className="text-[13px] text-white/50">{track.album}</p>
              <div className="mt-4 flex flex-wrap items-center gap-2 text-[11px]">
                <span
                  className={`rounded-[4px] border px-2 py-0.5 font-semibold ${
                    hiRes
                      ? "border-[var(--hires-gold)]/70 text-[var(--hires-gold)] bg-black/40"
                      : "border-white/25 text-white/80 bg-black/30"
                  }`}
                >
                  {codec} {bits}-bit / {formatSampleRate(sr)}
                  {hiRes ? " Hi-Res" : ""}
                </span>
                <span className="rounded-[4px] border border-white/15 bg-black/30 px-2 py-0.5 text-white/70">
                  {status.actualMode}
                  {status.isBitPerfect ? " — Bit-Perfect" : ""}
                </span>
                {lyrics && lyrics.source !== "None" && (
                  <span className="rounded-[4px] border border-white/15 bg-black/30 px-2 py-0.5 text-white/55">
                    Lyrics: {lyrics.source}
                  </span>
                )}
              </div>
            </div>
          )}
        </div>
      </div>

      {/* Right: Synced Lyrics */}
      <div className="lyrics-fade-mask relative z-10 flex w-[58%] flex-col overflow-y-auto px-12 py-24">
        {!track ? (
          <div className="flex h-full flex-col items-center justify-center gap-2 text-white/50">
            <Mic2 size={32} />
            <p className="text-[15px]">Play a song to view synced lyrics</p>
          </div>
        ) : lyricsLoading ? (
          <div className="flex h-full items-center justify-center gap-2 text-white/60">
            <RefreshCw size={18} className="animate-spin" />
            <span className="text-[15px]">Looking up lyrics…</span>
          </div>
        ) : lyrics && lyrics.synced && lyrics.lines.length > 0 ? (
          <div className="flex flex-col gap-5">
            {lyrics.lines.map((line, i) => {
              const isActive = i === activeIndex;
              const isPast = activeIndex >= 0 && i < activeIndex;
              return (
                <button
                  key={`${line.timeMs}-${i}`}
                  ref={isActive ? activeLineRef : null}
                  onClick={() => seek(line.timeMs)}
                  className={`text-left text-[26px] font-bold leading-snug tracking-tight transition-all duration-200 ${
                    isActive
                      ? "text-white scale-[1.01] origin-left"
                      : isPast
                      ? "text-white/40 hover:text-white/75"
                      : "text-white/55 hover:text-white/90"
                  }`}
                >
                  {line.text || "♪"}
                </button>
              );
            })}
          </div>
        ) : lyrics?.plainLyrics ? (
          <div className="max-w-[560px] whitespace-pre-wrap text-[19px] font-medium leading-relaxed text-white/85">
            {lyrics.plainLyrics}
          </div>
        ) : (
          <div className="flex h-full flex-col items-center justify-center gap-3 text-white/55">
            <Mic2 size={32} />
            <p className="text-[15px]">No lyrics found for this track</p>
            <button
              onClick={() => track && loadLyrics(track.id)}
              className="rounded-md border border-white/20 bg-white/10 px-3.5 py-1.5 text-[12.5px] font-medium text-white hover:bg-white/20"
            >
              Retry lookup
            </button>
          </div>
        )}
      </div>
    </div>
  );
}
