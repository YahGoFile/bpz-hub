// Small shared pieces for the hub pages: data loading, switches, sliders, charts.
import { useCallback, useEffect, useRef, useState, type ReactNode } from "react";
import { RefreshCw } from "lucide-react";
import { Button, StateMessage } from "./ui";

export const errorText = (error: unknown) => (error instanceof Error ? error.message : String(error));

export type Loaded<T> = { state: "loading"; data: null; error: null } | { state: "ready"; data: T; error: null } | { state: "error"; data: T | null; error: string };

/** Loads once (and on reload). Keeps old data while reloading. */
export function useLoad<T>(load: () => Promise<T>, deps: unknown[] = []) {
  const [result, setResult] = useState<Loaded<T>>({ state: "loading", data: null, error: null });
  const alive = useRef(true);
  const run = useCallback(async () => {
    try {
      const data = await load();
      if (alive.current) setResult({ state: "ready", data, error: null });
    } catch (error) {
      if (alive.current) setResult((r) => ({ state: "error", data: r.data, error: errorText(error) }));
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, deps);
  useEffect(() => {
    alive.current = true;
    void run();
    return () => {
      alive.current = false;
    };
  }, [run]);
  return { ...result, reload: run, set: (data: T) => setResult({ state: "ready", data, error: null }) };
}

/** Calls `tick` now and every `ms` while the page is open (paused when the window is hidden). */
export function usePoll(tick: () => void | Promise<void>, ms: number, deps: unknown[] = []) {
  const saved = useRef(tick);
  saved.current = tick;
  useEffect(() => {
    let stopped = false;
    let timer = 0;
    const loop = async () => {
      if (!document.hidden) {
        try {
          await saved.current();
        } catch {
          // A failed tick just waits for the next one.
        }
      }
      if (!stopped) timer = window.setTimeout(loop, ms);
    };
    void loop();
    return () => {
      stopped = true;
      window.clearTimeout(timer);
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [ms, ...deps]);
}

export function LoadError({ error, onRetry, title = "Couldn't load this" }: { error: string; onRetry: () => void; title?: string }) {
  return (
    <StateMessage
      kind="error"
      icon={<RefreshCw size={24} />}
      title={title}
      body="Nothing was changed. Try again; if it keeps happening, the details below help Claude fix it."
      details={error}
      actions={
        <Button look="primary" icon={<RefreshCw size={16} />} onClick={onRetry}>
          Try again
        </Button>
      }
    />
  );
}

export function PageHead({ title, blurb, chip, actions }: { title: string; blurb: string; chip?: ReactNode; actions?: ReactNode }) {
  return (
    <header className="flex flex-wrap items-center gap-4">
      <div className="flex min-w-[280px] flex-1 flex-col gap-1">
        <div className="flex items-center gap-3">
          <h1 className="text-[28px] font-bold leading-tight tracking-tight">{title}</h1>
          {chip}
        </div>
        <p className="text-[13px] text-mute">{blurb}</p>
      </div>
      {actions && <div className="flex flex-wrap items-center gap-2">{actions}</div>}
    </header>
  );
}

export function Toggle({ on, onChange, label, disabled }: { on: boolean; onChange: (next: boolean) => void; label: string; disabled?: boolean }) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={on}
      aria-label={label}
      disabled={disabled}
      onClick={() => onChange(!on)}
      className={`relative h-6 w-11 shrink-0 rounded-full transition disabled:opacity-45 ${on ? "bg-acc" : "bg-hover"}`}
    >
      <i className={`absolute top-1 size-4 rounded-full bg-white transition-all ${on ? "left-6" : "left-1"}`} />
    </button>
  );
}

export function Slider({ value, onChange, label, disabled }: { value: number; onChange: (v: number) => void; label: string; disabled?: boolean }) {
  return (
    <input
      type="range"
      min={0}
      max={100}
      value={Math.round(value * 100)}
      aria-label={label}
      disabled={disabled}
      onChange={(e) => onChange(Number(e.target.value) / 100)}
      className="h-1.5 w-full cursor-pointer accent-[var(--acc)] disabled:opacity-45"
    />
  );
}

/** Label + value row used on stat cards. */
export function Stat({ label, value, hint }: { label: string; value: ReactNode; hint?: ReactNode }) {
  return (
    <div className="flex flex-col gap-0.5">
      <span className="label-caps">{label}</span>
      <span className="font-mono text-[15px]">{value}</span>
      {hint && <span className="text-xs text-mute">{hint}</span>}
    </div>
  );
}

interface Series {
  values: (number | null)[];
  color: string;
  label: string;
}

/** Simple line chart (SVG). Gaps where a value is missing. */
export function LineChart({ series, max, height = 140, unit = "", labels }: { series: Series[]; max?: number; height?: number; unit?: string; labels?: [string, string] }) {
  const width = 600;
  const count = Math.max(2, ...series.map((s) => s.values.length));
  const top = max ?? Math.max(1, ...series.flatMap((s) => s.values.filter((v): v is number => v !== null))) * 1.15;
  const x = (i: number) => (i / (count - 1)) * width;
  const y = (v: number) => height - (Math.min(v, top) / top) * (height - 8) - 4;
  const path = (values: (number | null)[]) => {
    let d = "";
    let pen = false;
    values.forEach((v, i) => {
      if (v === null) {
        pen = false;
        return;
      }
      d += `${pen ? "L" : "M"}${x(i).toFixed(1)},${y(v).toFixed(1)}`;
      pen = true;
    });
    return d;
  };
  return (
    <div className="flex flex-col gap-2">
      <svg viewBox={`0 0 ${width} ${height}`} preserveAspectRatio="none" className="w-full" style={{ height }} role="img" aria-label={series.map((s) => s.label).join(", ")}>
        {[0.25, 0.5, 0.75].map((f) => (
          <line key={f} x1={0} x2={width} y1={height * f} y2={height * f} stroke="var(--grid)" strokeWidth={1} vectorEffect="non-scaling-stroke" />
        ))}
        {series.map((s) => (
          <path key={s.label} d={path(s.values)} fill="none" stroke={s.color} strokeWidth={2} vectorEffect="non-scaling-stroke" strokeLinejoin="round" />
        ))}
      </svg>
      <div className="flex flex-wrap items-center gap-4 text-xs text-mute">
        {series.map((s) => {
          const last = [...s.values].reverse().find((v) => v !== null);
          return (
            <span key={s.label} className="flex items-center gap-1.5">
              <i className="h-0.5 w-3 rounded" style={{ background: s.color }} />
              {s.label}
              {last !== undefined && last !== null && <b className="font-mono font-medium text-ink">{Math.round(last)}{unit}</b>}
            </span>
          );
        })}
        {labels && (
          <span className="ml-auto font-mono text-[11px] text-faint">
            {labels[0]} → {labels[1]}
          </span>
        )}
      </div>
    </div>
  );
}

/** Tiny line for lists (ping history). */
export function Sparkline({ values, width = 120, height = 28, color = "var(--acc)" }: { values: (number | null)[]; width?: number; height?: number; color?: string }) {
  const ok = values.filter((v): v is number => v !== null);
  const top = Math.max(1, ...ok) * 1.1;
  const step = width / Math.max(1, values.length - 1);
  let d = "";
  let pen = false;
  values.forEach((v, i) => {
    if (v === null) {
      pen = false;
      return;
    }
    d += `${pen ? "L" : "M"}${(i * step).toFixed(1)},${(height - (v / top) * (height - 2) - 1).toFixed(1)}`;
    pen = true;
  });
  const losses = values.map((v, i) => (v === null ? i : -1)).filter((i) => i >= 0);
  return (
    <svg width={width} height={height} viewBox={`0 0 ${width} ${height}`} aria-hidden className="shrink-0">
      <path d={d} fill="none" stroke={color} strokeWidth={1.5} />
      {losses.map((i) => (
        <line key={i} x1={i * step} x2={i * step} y1={0} y2={height} stroke="var(--bad)" strokeWidth={1.5} />
      ))}
    </svg>
  );
}

/** Small vertical bars (per-day hours, per-core load). */
export function Bars({ values, labels, max, height = 64, highlight }: { values: number[]; labels?: string[]; max?: number; height?: number; highlight?: number }) {
  const top = max ?? Math.max(1, ...values);
  return (
    <div className="flex items-end gap-1.5" style={{ height: height + (labels ? 18 : 0) }}>
      {values.map((v, i) => (
        <div key={i} className="flex flex-1 flex-col items-center gap-1">
          <div className="flex w-full items-end rounded-sm bg-inset" style={{ height }}>
            <div className={`w-full rounded-sm ${i === highlight ? "bg-acc" : "bg-acc2/70"}`} style={{ height: `${Math.max(v > 0 ? 3 : 0, (v / top) * 100)}%` }} title={v.toFixed(1)} />
          </div>
          {labels && <span className="font-mono text-[10px] text-faint">{labels[i]}</span>}
        </div>
      ))}
    </div>
  );
}

export function formatMins(mins: number): string {
  if (mins < 60) return `${Math.round(mins)} min`;
  const h = mins / 60;
  return h < 10 ? `${h.toFixed(1)} h` : `${Math.round(h).toLocaleString()} h`;
}

export function countdown(seconds: number): string {
  if (seconds <= 0) return "now";
  const h = Math.floor(seconds / 3600);
  const m = Math.floor((seconds % 3600) / 60);
  return h > 0 ? `${h} h ${m} min` : `${Math.max(1, m)} min`;
}
