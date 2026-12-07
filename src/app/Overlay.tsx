// The overlay window: a click-through, see-through layer over games.
// Settings come from the main window through localStorage (same app origin).
import { useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { CrosshairSvg } from "./Crosshair";
import { overlayLook } from "./crosshairs";
import { hub } from "../features/hub/api";
import { isTauri } from "../lib/tauri";
import { SETTINGS_KEY, load } from "./appStore";
import { useSystemSnapshot } from "./system";

const CORNER: Record<string, string> = {
  "top-left": "top-4 left-4",
  "top-right": "top-4 right-4",
  "bottom-left": "bottom-4 left-4",
  "bottom-right": "bottom-4 right-4",
};

/** Which games are open, from the background watcher. */
function useRunningGames(): string[] {
  const [running, setRunning] = useState<string[]>([]);
  useEffect(() => {
    if (!isTauri()) return;
    let stop: (() => void) | undefined;
    let gone = false;
    void hub.gamesRunning().then((r) => !gone && setRunning(r)).catch(() => undefined);
    void listen<string[]>("games-running", (e) => setRunning(e.payload)).then((u) => (gone ? u() : (stop = u)));
    return () => {
      gone = true;
      stop?.();
    };
  }, []);
  return running;
}

function useClock(on: boolean): string {
  const fmt = () => new Date().toLocaleTimeString([], { hour: "numeric", minute: "2-digit" });
  const [now, setNow] = useState(fmt);
  useEffect(() => {
    if (!on) return;
    setNow(fmt());
    const t = window.setInterval(() => setNow(fmt()), 10_000);
    return () => window.clearInterval(t);
  }, [on]);
  return now;
}

function Stats({ corner, clock }: { corner: string; clock: boolean }) {
  const snap = useSystemSnapshot();
  const time = useClock(clock);
  const row = (label: string, value: string, hot = false) => (
    <div className="flex items-baseline justify-between gap-4">
      <span className="text-[10px] font-semibold tracking-[0.12em] text-white/60">{label}</span>
      <span className={`font-mono text-[13px] ${hot ? "text-[#ff6b6b]" : "text-white"}`}>{value}</span>
    </div>
  );
  return (
    <div className={`absolute ${CORNER[corner] ?? CORNER["top-right"]} min-w-[150px] rounded-lg bg-black/55 px-3 py-2 backdrop-blur-sm`}>
      {clock && row("TIME", time)}
      {row("GPU", snap?.gpu !== null && snap?.gpu !== undefined ? `${Math.round(snap.gpu)}%` : "–")}
      {row("GPU TEMP", snap?.gpuTemp ? `${Math.round(snap.gpuTemp)} °C` : "–", (snap?.gpuTemp ?? 0) >= 85)}
      {row("CPU", snap ? `${Math.round(snap.cpu)}%` : "–")}
      {row("PING", snap?.serverPing ? `${Math.round(snap.serverPing)} ms` : "–", (snap?.serverPing ?? 0) >= 120)}
    </div>
  );
}

export function Overlay() {
  const [saved, setSaved] = useState(load);
  useEffect(() => {
    document.documentElement.style.background = "transparent";
    document.body.style.background = "transparent";
    const onStorage = (e: StorageEvent) => e.key === SETTINGS_KEY && setSaved(load());
    window.addEventListener("storage", onStorage);
    return () => window.removeEventListener("storage", onStorage);
  }, []);
  const c = saved.crosshair;
  const running = useRunningGames();
  const look = overlayLook(c, saved.crosshairPresets, running);
  const shownName = look?.name ?? "";

  // Flash the name for a moment when the crosshair switches (hotkey or game).
  const [flash, setFlash] = useState<string | null>(null);
  const first = useRef(true);
  useEffect(() => {
    if (first.current) {
      first.current = false;
      return;
    }
    if (!shownName) return;
    setFlash(shownName);
    const t = window.setTimeout(() => setFlash(null), 1200);
    return () => window.clearTimeout(t);
  }, [shownName]);

  return (
    <div className="pointer-events-none fixed inset-0 select-none">
      {look && (
        <div className="absolute left-1/2 top-1/2 -translate-x-1/2 -translate-y-1/2">
          <CrosshairSvg c={look} />
        </div>
      )}
      {flash && (
        <div className="absolute left-1/2 top-[calc(50%+48px)] -translate-x-1/2 rounded-md bg-black/60 px-2.5 py-1 text-[12px] font-medium text-white">{flash}</div>
      )}
      {c.stats && <Stats corner={c.statsCorner} clock={c.statsClock} />}
    </div>
  );
}
