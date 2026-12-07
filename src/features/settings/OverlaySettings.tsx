import { Crosshair as CrosshairIcon, MonitorSmartphone } from "lucide-react";
import { Card } from "../../components/ui";
import { Toggle, errorText, useLoad } from "../../components/kit";
import { toast } from "../../components/toasts";
import { useApp, type Crosshair } from "../../app/appStore";
import { CrosshairSvg } from "../../app/Crosshair";
import { hub } from "../hub/api";
import type { HubSettings } from "../hub/types";

const STYLES: Array<{ id: Crosshair["style"]; label: string }> = [
  { id: "cross", label: "Cross" },
  { id: "t", label: "T" },
  { id: "dot", label: "Dot" },
  { id: "circle", label: "Circle" },
];
const COLORS = ["#22d3ee", "#3ddc84", "#ffffff", "#ff3ea5", "#ffd60a", "#ff4d5e"];

function Range({ label, value, min, max, onChange }: { label: string; value: number; min: number; max: number; onChange: (v: number) => void }) {
  return (
    <label className="flex items-center gap-3 text-[13px]">
      <span className="w-[80px] text-mute">{label}</span>
      <input type="range" min={min} max={max} value={value} onChange={(e) => onChange(Number(e.target.value))} aria-label={label} className="flex-1 accent-[var(--acc)]" />
      <span className="w-6 text-right font-mono text-xs">{value}</span>
    </label>
  );
}

export function CrosshairSettings() {
  const { crosshair: c, setCrosshair } = useApp();
  return (
    <Card className="max-w-[1000px] gap-4">
      <div className="flex items-center gap-3">
        <CrosshairIcon size={18} className="text-acc" />
        <div className="flex-1">
          <b className="block font-medium">Crosshair</b>
          <small className="text-xs text-mute">Drawn on top of games in windowed or borderless mode (not exclusive fullscreen). Ctrl+Shift+X switches it from inside a game.</small>
        </div>
        <Toggle on={c.enabled} onChange={(enabled) => setCrosshair({ enabled })} label="Crosshair" />
      </div>
      <div className="grid grid-cols-1 gap-5 md:grid-cols-[200px_1fr]">
        <div className="grid h-[200px] place-items-center rounded-lg border border-line" style={{ background: "repeating-linear-gradient(45deg, #2b3440, #2b3440 12px, #3a4654 12px, #3a4654 24px)" }} aria-label="Crosshair preview">
          <CrosshairSvg c={c} scale={1.6} />
        </div>
        <div className="flex flex-col gap-3">
          <div className="flex flex-wrap items-center gap-2" role="radiogroup" aria-label="Crosshair style">
            {STYLES.map((s) => (
              <button key={s.id} type="button" role="radio" aria-checked={c.style === s.id} onClick={() => setCrosshair({ style: s.id })} className={`h-8 rounded-md px-3 text-[13px] ${c.style === s.id ? "bg-acc text-on" : "bg-raised text-mute hover:text-ink"}`}>
                {s.label}
              </button>
            ))}
            <span className="mx-2 h-5 w-px bg-line" />
            {COLORS.map((col) => (
              <button key={col} type="button" aria-label={`Colour ${col}`} onClick={() => setCrosshair({ color: col })} className={`size-7 rounded-full border-2 ${c.color === col ? "border-ink" : "border-transparent"}`} style={{ background: col }} />
            ))}
            <input type="color" value={c.color} onChange={(e) => setCrosshair({ color: e.target.value })} aria-label="Custom colour" className="h-7 w-9 cursor-pointer rounded border border-line bg-card" />
          </div>
          <Range label="Size" value={c.size} min={2} max={30} onChange={(size) => setCrosshair({ size })} />
          <Range label="Thickness" value={c.thickness} min={1} max={8} onChange={(thickness) => setCrosshair({ thickness })} />
          <Range label="Gap" value={c.gap} min={0} max={20} onChange={(gap) => setCrosshair({ gap })} />
          <label className="flex items-center gap-3 text-[13px]">
            <span className="w-[80px] text-mute">Outline</span>
            <Toggle on={c.outline} onChange={(outline) => setCrosshair({ outline })} label="Outline" />
          </label>
        </div>
      </div>
      <div className="flex items-center gap-3 border-t border-line pt-4">
        <MonitorSmartphone size={18} className="text-acc" />
        <div className="flex-1">
          <b className="block font-medium">Stats in the corner</b>
          <small className="text-xs text-mute">GPU, GPU temperature, CPU and ping to your server, over your game.</small>
        </div>
        <select value={c.statsCorner} onChange={(e) => setCrosshair({ statsCorner: e.target.value as Crosshair["statsCorner"] })} aria-label="Corner" className="h-9 rounded-md border border-line bg-card px-2 text-[13px]">
          <option value="top-left">Top left</option>
          <option value="top-right">Top right</option>
          <option value="bottom-left">Bottom left</option>
          <option value="bottom-right">Bottom right</option>
        </select>
        <Toggle on={c.stats} onChange={(stats) => setCrosshair({ stats })} label="Stats in the corner" />
      </div>
    </Card>
  );
}

export function DesktopSettings() {
  const settings = useLoad(() => hub.settings());
  const autostart = useLoad(() => hub.autostart());
  const s = settings.data;
  const save = async (change: (x: HubSettings) => void) => {
    if (!s) return;
    const next = structuredClone(s);
    change(next);
    settings.set(next);
    await hub.saveSettings(next).catch((e) => toast({ tone: "bad", title: "Couldn't save", body: errorText(e) }));
  };
  return (
    <Card className="max-w-[1000px] gap-3">
      <div className="flex items-center gap-4">
        <span className="flex-1">
          <b className="block font-medium">Start with Windows</b>
          <small className="text-xs text-mute">Opens quietly in the tray, so restart watch, crew alerts and Smart Mix keep working.</small>
        </span>
        <Toggle
          on={autostart.data?.enabled ?? false}
          disabled={!autostart.data}
          onChange={(v) =>
            void hub
              .setAutostart(v)
              .then(() => autostart.set({ enabled: v }))
              .catch((e) => toast({ tone: "bad", title: "Couldn't change it", body: errorText(e) }))
          }
          label="Start with Windows"
        />
      </div>
      <div className="flex items-center gap-4">
        <span className="flex-1">
          <b className="block font-medium">Close to the tray</b>
          <small className="text-xs text-mute">The X hides Wain Hub next to the clock instead of quitting. Quit from the tray icon.</small>
        </span>
        <Toggle on={s?.closeToTray ?? true} disabled={!s} onChange={(v) => void save((x) => (x.closeToTray = v))} label="Close to the tray" />
      </div>
      <div className="flex items-center gap-4">
        <span className="flex-1">
          <b className="block font-medium">Break reminder</b>
          <small className="text-xs text-mute">A gentle nudge after long play sessions.</small>
        </span>
        <select value={s?.breakReminderMins ?? 0} disabled={!s} onChange={(e) => void save((x) => (x.breakReminderMins = Number(e.target.value)))} aria-label="Break reminder" className="h-9 rounded-md border border-line bg-card px-2 text-[13px]">
          <option value={0}>Off</option>
          <option value={60}>Every hour</option>
          <option value={90}>Every 1.5 hours</option>
          <option value={120}>Every 2 hours</option>
          <option value={180}>Every 3 hours</option>
        </select>
      </div>
    </Card>
  );
}
