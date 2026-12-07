// The overlay window: a click-through, see-through layer over games.
// Settings come from the main window through localStorage (same app origin).
import { useEffect, useState } from "react";
import { CrosshairSvg } from "./Crosshair";
import { SETTINGS_KEY, load } from "./appStore";
import { useSystemSnapshot } from "./system";

const CORNER: Record<string, string> = {
  "top-left": "top-4 left-4",
  "top-right": "top-4 right-4",
  "bottom-left": "bottom-4 left-4",
  "bottom-right": "bottom-4 right-4",
};

function Stats({ corner }: { corner: string }) {
  const snap = useSystemSnapshot();
  const row = (label: string, value: string, hot = false) => (
    <div className="flex items-baseline justify-between gap-4">
      <span className="text-[10px] font-semibold tracking-[0.12em] text-white/60">{label}</span>
      <span className={`font-mono text-[13px] ${hot ? "text-[#ff6b6b]" : "text-white"}`}>{value}</span>
    </div>
  );
  return (
    <div className={`absolute ${CORNER[corner] ?? CORNER["top-right"]} min-w-[150px] rounded-lg bg-black/55 px-3 py-2 backdrop-blur-sm`}>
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
  return (
    <div className="pointer-events-none fixed inset-0 select-none">
      {c.enabled && (
        <div className="absolute left-1/2 top-1/2 -translate-x-1/2 -translate-y-1/2">
          <CrosshairSvg c={c} />
        </div>
      )}
      {c.stats && <Stats corner={c.statsCorner} />}
    </div>
  );
}
