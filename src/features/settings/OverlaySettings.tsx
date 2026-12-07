import { useState } from "react";
import { open as openDialog, save as saveDialog } from "@tauri-apps/plugin-dialog";
import { Copy, Crosshair as CrosshairIcon, Download, Gamepad2, MonitorSmartphone, Save, Share2, Upload, X } from "lucide-react";
import { isTauri } from "../../lib/tauri";
import { Card } from "../../components/ui";
import { Toggle, errorText, useLoad } from "../../components/kit";
import { toast } from "../../components/toasts";
import { SETTINGS_KEY, useApp, type Crosshair, type CrosshairPreset } from "../../app/appStore";
import { CrosshairSvg } from "../../app/Crosshair";
import { BUILT_IN, readShareCode, sameLook, shareCode } from "../../app/crosshairs";
import { hub } from "../hub/api";
import type { HubSettings } from "../hub/types";

const STYLES: Array<{ id: Crosshair["style"]; label: string }> = [
  { id: "cross", label: "Cross" },
  { id: "t", label: "T" },
  { id: "dot", label: "Dot" },
  { id: "circle", label: "Circle" },
  { id: "x", label: "X" },
  { id: "chevron", label: "Chevron" },
  { id: "square", label: "Box" },
];
const COLORS = ["#22d3ee", "#3ddc84", "#ffffff", "#ff3ea5", "#ffd60a", "#ff4d5e"];
const CHECKER = { background: "repeating-linear-gradient(45deg, #2b3440, #2b3440 12px, #3a4654 12px, #3a4654 24px)" };

function Tile({ preset, active, onUse, onDelete }: { preset: CrosshairPreset; active: boolean; onUse: () => void; onDelete?: () => void }) {
  return (
    <div className="relative">
      <button
        type="button"
        onClick={onUse}
        aria-pressed={active}
        title={preset.name}
        className={`flex w-[92px] flex-col items-center gap-1.5 rounded-lg border p-2 text-[11px] ${active ? "border-acc text-ink" : "border-line text-mute hover:text-ink"}`}
      >
        <span className="grid h-[52px] w-full place-items-center overflow-hidden rounded-md" style={CHECKER}>
          <CrosshairSvg c={preset.look} />
        </span>
        <span className="w-full truncate text-center">{preset.name}</span>
      </button>
      {onDelete && (
        <button type="button" onClick={onDelete} aria-label={`Delete ${preset.name}`} className="absolute -right-1.5 -top-1.5 grid size-5 place-items-center rounded-full border border-line bg-card text-mute hover:text-bad">
          <X size={11} />
        </button>
      )}
    </div>
  );
}

function Presets() {
  const { crosshair: c, crosshairPresets: mine, applyCrosshair, saveCrosshair, deleteCrosshair } = useApp();
  const [name, setName] = useState("");
  const isActive = (p: CrosshairPreset) => p.name === c.name && sameLook(p.look, c);
  const save = () => {
    const n = name.trim() || c.name || `My crosshair ${mine.length + 1}`;
    saveCrosshair(n);
    setName("");
    toast({ tone: "good", title: `Saved "${n}"`, body: "Ctrl+Alt+X flips between your saved crosshairs in game." });
  };
  return (
    <div className="flex flex-col gap-3 border-t border-line pt-4">
      <b className="text-[13px] font-medium">Ready-made</b>
      <div className="flex flex-wrap gap-2">
        {BUILT_IN.map((p) => (
          <Tile key={p.name} preset={p} active={isActive(p)} onUse={() => applyCrosshair(p.name, p.look)} />
        ))}
      </div>
      <div className="flex items-center gap-3">
        <b className="text-[13px] font-medium">My crosshairs</b>
        <small className="text-xs text-mute">Ctrl+Alt+X flips through these in game.</small>
      </div>
      {mine.length > 0 ? (
        <div className="flex flex-wrap gap-2.5">
          {mine.map((p) => (
            <Tile key={p.name} preset={p} active={isActive(p)} onUse={() => applyCrosshair(p.name, p.look)} onDelete={() => deleteCrosshair(p.name)} />
          ))}
        </div>
      ) : (
        <small className="text-xs text-mute">None saved yet. Tweak one above and save it.</small>
      )}
      <form
        className="flex items-center gap-2"
        onSubmit={(e) => {
          e.preventDefault();
          save();
        }}
      >
        <input value={name} onChange={(e) => setName(e.target.value)} maxLength={32} placeholder={c.name || "Name it"} aria-label="Crosshair name" className="h-9 w-[220px] rounded-md border border-line bg-card px-3 text-[13px]" />
        <button type="submit" className="flex h-9 items-center gap-1.5 rounded-md bg-acc px-3 text-[13px] font-medium text-on">
          <Save size={14} /> Save this crosshair
        </button>
      </form>
    </div>
  );
}

function WhenItShows() {
  const { crosshair: c, crosshairPresets: mine, setCrosshair } = useApp();
  const games = useLoad(() => hub.games());
  const list = [{ id: "fivem", name: "FiveM" }, ...(games.data ?? []).filter((g) => g.id !== "fivem").map((g) => ({ id: g.id, name: g.name }))];
  const names = [...mine.map((p) => p.name), ...BUILT_IN.map((p) => p.name).filter((n) => !mine.some((p) => p.name === n))];
  const pick = (game: string, name: string) => {
    const perGame = { ...c.perGame };
    if (name) perGame[game] = name;
    else delete perGame[game];
    setCrosshair({ perGame });
  };
  return (
    <div className="flex flex-col gap-3 border-t border-line pt-4">
      <div className="flex items-center gap-3">
        <Gamepad2 size={18} className="text-acc" />
        <div className="flex-1">
          <b className="block font-medium">Only while a game is running</b>
          <small className="text-xs text-mute">Hides the crosshair on your desktop and in other apps, and brings it back when a game opens.</small>
        </div>
        <Toggle on={c.onlyInGame} onChange={(onlyInGame) => setCrosshair({ onlyInGame })} label="Only while a game is running" />
      </div>
      <details className="group rounded-lg border border-line">
        <summary className="flex cursor-pointer items-center gap-2 px-3 py-2.5 text-[13px]">
          <span className="flex-1 font-medium">A different crosshair for each game</span>
          <small className="text-xs text-mute">{Object.keys(c.perGame).length || "None"} set</small>
        </summary>
        <div className="flex max-h-[280px] flex-col gap-1.5 overflow-auto scroll-thin border-t border-line p-3">
          {list.map((g) => (
            <label key={g.id} className="flex items-center gap-3 text-[13px]">
              <span className="flex-1 truncate">{g.name}</span>
              <select value={c.perGame[g.id] ?? ""} onChange={(e) => pick(g.id, e.target.value)} aria-label={`Crosshair for ${g.name}`} className="h-8 w-[180px] rounded-md border border-line bg-card px-2 text-[13px]">
                <option value="">Same as always</option>
                {names.map((n) => (
                  <option key={n} value={n}>
                    {n}
                  </option>
                ))}
              </select>
            </label>
          ))}
          {games.state === "loading" && <small className="text-xs text-mute">Finding your games…</small>}
        </div>
      </details>
    </div>
  );
}

function Share() {
  const { crosshair: c, applyCrosshair } = useApp();
  const code = shareCode(c);
  const [paste, setPaste] = useState("");
  const look = paste.trim() ? readShareCode(paste) : null;
  const copy = () =>
    void navigator.clipboard
      .writeText(code)
      .then(() => toast({ tone: "good", title: "Code copied", body: "Send it to a mate. They paste it here to get the same crosshair." }))
      .catch(() => toast({ tone: "bad", title: "Couldn't copy", body: "Select the code and copy it yourself." }));
  return (
    <div className="flex flex-col gap-3 border-t border-line pt-4">
      <div className="flex items-center gap-3">
        <Share2 size={18} className="text-acc" />
        <div className="flex-1">
          <b className="block font-medium">Share code</b>
          <small className="text-xs text-mute">Swap crosshairs with mates in one line of text.</small>
        </div>
      </div>
      <div className="flex flex-wrap items-center gap-2">
        <code className="h-9 select-all rounded-md border border-line bg-raised px-3 font-mono text-[13px] leading-9">{code}</code>
        <button type="button" onClick={copy} className="flex h-9 items-center gap-1.5 rounded-md bg-raised px-3 text-[13px] hover:text-acc">
          <Copy size={14} /> Copy
        </button>
      </div>
      <div className="flex flex-wrap items-center gap-2">
        <input value={paste} onChange={(e) => setPaste(e.target.value)} placeholder="Paste a WAIN- code" aria-label="Paste a share code" className="h-9 w-[300px] rounded-md border border-line bg-card px-3 font-mono text-[13px]" />
        {look && (
          <span className="grid size-9 place-items-center overflow-hidden rounded-md" style={CHECKER}>
            <CrosshairSvg c={look} scale={0.7} />
          </span>
        )}
        <button
          type="button"
          disabled={!look}
          onClick={() => {
            if (!look) return;
            applyCrosshair("Shared", look);
            setPaste("");
            toast({ tone: "good", title: "Got it", body: "Save it to keep it in My crosshairs." });
          }}
          className="h-9 rounded-md bg-acc px-3 text-[13px] font-medium text-on disabled:opacity-40"
        >
          Use it
        </button>
        {paste.trim() && !look && <small className="text-xs text-bad">That isn't a Wain Hub crosshair code.</small>}
      </div>
    </div>
  );
}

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
          <small className="text-xs text-mute">Drawn on top of games in windowed or borderless mode (not exclusive fullscreen). In game: Ctrl+Shift+X on/off, Ctrl+Alt+X next saved crosshair.</small>
        </div>
        <Toggle on={c.enabled} onChange={(enabled) => setCrosshair({ enabled })} label="Crosshair" />
      </div>
      <div className="grid grid-cols-1 gap-5 md:grid-cols-[200px_1fr]">
        <div className="relative grid h-[200px] place-items-center rounded-lg border border-line" style={CHECKER} aria-label="Crosshair preview">
          <CrosshairSvg c={c} scale={1.6} />
          <span className="absolute bottom-2 left-2 rounded bg-black/55 px-1.5 py-0.5 text-[11px] text-white">{c.name || "Custom"}</span>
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
          <Range label="Opacity" value={c.opacity} min={20} max={100} onChange={(opacity) => setCrosshair({ opacity })} />
          <div className="flex flex-wrap items-center gap-6 text-[13px]">
            <label className="flex items-center gap-3">
              <span className="w-[80px] text-mute">Outline</span>
              <Toggle on={c.outline} onChange={(outline) => setCrosshair({ outline })} label="Outline" />
            </label>
            <label className="flex items-center gap-3">
              <span className="text-mute">Centre dot</span>
              <Toggle on={c.centerDot} onChange={(centerDot) => setCrosshair({ centerDot })} label="Centre dot" />
            </label>
          </div>
        </div>
      </div>
      <Presets />
      <WhenItShows />
      <Share />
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
      <label className="flex items-center gap-3 pl-[30px] text-[13px]">
        <span className="flex-1 text-mute">Show the time in the corner too</span>
        <Toggle on={c.statsClock} onChange={(statsClock) => setCrosshair({ statsClock })} label="Show the time" />
      </label>
    </Card>
  );
}

function BackupRow() {
  const [busy, setBusy] = useState(false);
  const run = async (job: () => Promise<void>) => {
    setBusy(true);
    try {
      await job();
    } catch (e) {
      toast({ tone: "bad", title: "That didn't work", body: errorText(e) });
    } finally {
      setBusy(false);
    }
  };
  const backup = () =>
    run(async () => {
      const day = new Date().toISOString().slice(0, 10);
      const path = isTauri() ? await saveDialog({ defaultPath: `Wain Hub backup ${day}.json`, filters: [{ name: "Wain Hub backup", extensions: ["json"] }] }) : "preview.json";
      if (!path) return;
      await hub.backup(path, window.localStorage.getItem(SETTINGS_KEY) ?? "{}");
      toast({ tone: "good", title: "Backup saved", body: "Servers, crosshairs, themes, alerts and game profiles are all in it." });
    });
  const restore = () =>
    run(async () => {
      const picked = isTauri() ? await openDialog({ multiple: false, filters: [{ name: "Wain Hub backup", extensions: ["json"] }] }) : "preview.json";
      if (typeof picked !== "string") return;
      const local = await hub.restore(picked);
      window.localStorage.setItem(SETTINGS_KEY, local);
      toast({ tone: "good", title: "Restored", body: "Reloading with your settings…" });
      window.setTimeout(() => window.location.reload(), 900);
    });
  return (
    <div className="flex items-center gap-4">
      <span className="flex-1">
        <b className="block font-medium">Backup and restore</b>
        <small className="text-xs text-mute">One file with all your settings. Handy for a new PC or a fresh Windows install.</small>
      </span>
      <button type="button" disabled={busy} onClick={() => void backup()} className="flex h-9 items-center gap-1.5 rounded-md bg-raised px-3 text-[13px] hover:text-acc disabled:opacity-50">
        <Download size={14} /> Back up
      </button>
      <button type="button" disabled={busy} onClick={() => void restore()} className="flex h-9 items-center gap-1.5 rounded-md bg-raised px-3 text-[13px] hover:text-acc disabled:opacity-50">
        <Upload size={14} /> Restore
      </button>
    </div>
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
      <BackupRow />
    </Card>
  );
}
