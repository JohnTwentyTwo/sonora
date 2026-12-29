import { AlertTriangle, Check, Lock, RefreshCw, Speaker, X } from "lucide-react";
import { useSonora } from "../store";
import { formatSampleRate } from "../types";

export default function OutputPopover() {
  const status = useSonora((s) => s.status);
  const devices = useSonora((s) => s.devices);
  const setOutputConfig = useSonora((s) => s.setOutputConfig);
  const refreshDevices = useSonora((s) => s.refreshDevices);
  const setOutputOpen = useSonora((s) => s.setOutputOpen);

  const srcRate = status.sourceSampleRate > 0 ? formatSampleRate(status.sourceSampleRate) : "—";
  const outRate = status.outputSampleRate > 0 ? formatSampleRate(status.outputSampleRate) : "—";

  return (
    <div className="glass-popover absolute right-3 top-[66px] z-50 w-[356px] rounded-xl border border-[var(--border-strong)] p-4 shadow-2xl">
      <div className="mb-3 flex items-center justify-between">
        <div className="flex items-center gap-2">
          <Speaker size={15} className="text-[var(--accent)]" />
          <h3 className="text-[13.5px] font-semibold text-[var(--text-primary)]">
            Audio Output & Signal Path
          </h3>
        </div>
        <button
          onClick={() => setOutputOpen(false)}
          aria-label="Close output settings"
          className="flex h-6 w-6 items-center justify-center rounded-[4px] text-[var(--text-tertiary)] hover:bg-[var(--row-hover)] hover:text-[var(--text-primary)]"
        >
          <X size={13} />
        </button>
      </div>

      {/* Live Signal Path Card */}
      <div className="mb-3.5 rounded-lg border border-[var(--border-subtle)] bg-[var(--bg-surface)] p-3">
        <div className="mb-2 flex items-center justify-between">
          <span className="text-[11px] font-semibold text-[var(--text-secondary)]">
            Signal Path
          </span>
          <span
            className={`flex items-center gap-1.5 rounded-[4px] px-1.5 py-[1px] text-[10.5px] font-semibold ${
              status.isBitPerfect
                ? "bg-[var(--signal-green)]/15 text-[var(--signal-green)]"
                : status.fallbackReason
                ? "bg-[var(--signal-amber)]/15 text-[var(--signal-amber)]"
                : "bg-[var(--row-hover)] text-[var(--text-secondary)]"
            }`}
          >
            <span
              className={`h-1.5 w-1.5 rounded-full ${
                status.isBitPerfect
                  ? "bg-[var(--signal-green)]"
                  : status.fallbackReason
                  ? "bg-[var(--signal-amber)]"
                  : "bg-[var(--text-tertiary)]"
              }`}
            />
            {status.isBitPerfect ? "Bit-Perfect" : status.actualMode}
          </span>
        </div>

        <div className="flex flex-col gap-1.5 text-[11.5px]">
          <div className="flex items-center justify-between">
            <span className="text-[var(--text-tertiary)]">Source</span>
            <span className="tabular-nums font-medium text-[var(--text-primary)]">
              {status.sourceCodec
                ? `${status.sourceCodec} ${status.sourceBits}-bit / ${srcRate}`
                : "Idle"}
            </span>
          </div>
          <div className="flex items-center justify-between">
            <span className="text-[var(--text-tertiary)]">Decoder</span>
            <span className="text-[var(--text-secondary)]">Symphonia Lossless PCM</span>
          </div>
          <div className="flex items-center justify-between">
            <span className="text-[var(--text-tertiary)]">Engine</span>
            <span className="tabular-nums text-[var(--text-primary)]">
              {status.actualMode}
              {status.outputBits > 0 ? ` (${status.outputBits}-bit / ${outRate})` : ""}
            </span>
          </div>
          <div className="flex items-center justify-between">
            <span className="text-[var(--text-tertiary)]">Device</span>
            <span className="max-w-[190px] truncate text-[var(--text-primary)]">
              {status.deviceName}
            </span>
          </div>
        </div>

        {status.fallbackReason && (
          <div className="mt-2.5 flex items-start gap-2 rounded-md border border-[var(--signal-amber)]/30 bg-[var(--signal-amber)]/10 px-2.5 py-2 text-[11px] text-[var(--signal-amber)]">
            <AlertTriangle size={13} className="mt-[1px] shrink-0" />
            <span>{status.fallbackReason}</span>
          </div>
        )}
      </div>

      {/* Mode toggles */}
      <div className="mb-3.5 flex flex-col gap-2">
        <button
          onClick={() => setOutputConfig({ exclusive: !status.requestedExclusive })}
          className="flex w-full items-center justify-between rounded-lg border border-[var(--border-subtle)] bg-[var(--bg-surface)] px-3 py-2.5 text-left transition-colors hover:bg-[var(--bg-surface-hover)]"
        >
          <div>
            <div className="text-[12.5px] font-medium text-[var(--text-primary)]">
              WASAPI Exclusive Mode
            </div>
            <div className="text-[11px] text-[var(--text-tertiary)]">
              Bypass Windows mixer for native sample rate output
            </div>
          </div>
          <span
            className={`relative inline-flex h-[18px] w-[32px] shrink-0 items-center rounded-[5px] transition-colors ${
              status.requestedExclusive ? "bg-[var(--accent)]" : "bg-[var(--border-strong)]"
            }`}
          >
            <span
              className={`inline-block h-[14px] w-[14px] rounded-[3px] bg-white transition-transform ${
                status.requestedExclusive ? "translate-x-[16px]" : "translate-x-[2px]"
              }`}
            />
          </span>
        </button>

        <button
          onClick={() => setOutputConfig({ bitPerfectLock: !status.bitPerfectLock })}
          className="flex w-full items-center justify-between rounded-lg border border-[var(--border-subtle)] bg-[var(--bg-surface)] px-3 py-2.5 text-left transition-colors hover:bg-[var(--bg-surface-hover)]"
        >
          <div className="flex items-start gap-2">
            <Lock
              size={13}
              className={`mt-[3px] shrink-0 ${
                status.bitPerfectLock ? "text-[var(--hires-gold)]" : "text-[var(--text-tertiary)]"
              }`}
            />
            <div>
              <div className="text-[12.5px] font-medium text-[var(--text-primary)]">
                Bit-Perfect Volume Lock
              </div>
              <div className="text-[11px] text-[var(--text-tertiary)]">
                Force 100% unity gain (control volume on DAC)
              </div>
            </div>
          </div>
          <span
            className={`relative inline-flex h-[18px] w-[32px] shrink-0 items-center rounded-[5px] transition-colors ${
              status.bitPerfectLock ? "bg-[var(--hires-gold)]" : "bg-[var(--border-strong)]"
            }`}
          >
            <span
              className={`inline-block h-[14px] w-[14px] rounded-[3px] bg-white transition-transform ${
                status.bitPerfectLock ? "translate-x-[16px]" : "translate-x-[2px]"
              }`}
            />
          </span>
        </button>
      </div>

      {/* Output Device Picker */}
      <div className="mb-1.5 flex items-center justify-between">
        <span className="text-[11px] font-semibold text-[var(--text-tertiary)]">
          Output Device
        </span>
        <button
          onClick={() => refreshDevices()}
          className="flex items-center gap-1 text-[11px] text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
        >
          <RefreshCw size={11} />
          Refresh
        </button>
      </div>
      <div className="flex max-h-[168px] flex-col gap-0.5 overflow-y-auto">
        <button
          onClick={() => setOutputConfig({ deviceId: null })}
          className={`flex items-center justify-between rounded-md px-2.5 py-2 text-left text-[12px] transition-colors ${
            !status.deviceId
              ? "bg-[var(--row-active)] text-[var(--accent)]"
              : "text-[var(--text-primary)] hover:bg-[var(--row-hover)]"
          }`}
        >
          <span className="truncate">System Default</span>
          {!status.deviceId && <Check size={13} />}
        </button>
        {devices.map((d) => {
          const active = status.deviceId === d.id;
          return (
            <button
              key={d.id}
              onClick={() => setOutputConfig({ deviceId: d.id })}
              className={`flex items-center justify-between gap-2 rounded-md px-2.5 py-2 text-left text-[12px] transition-colors ${
                active
                  ? "bg-[var(--row-active)] text-[var(--accent)]"
                  : "text-[var(--text-primary)] hover:bg-[var(--row-hover)]"
              }`}
            >
              <span className="truncate">
                {d.name}
                {d.isDefault ? " (Default)" : ""}
              </span>
              {active && <Check size={13} className="shrink-0" />}
            </button>
          );
        })}
      </div>
    </div>
  );
}
