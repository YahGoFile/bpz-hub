import { useState } from "react";
import { Check, RotateCcw } from "lucide-react";
import { Button, Card } from "../../components/ui";
import { Toggle, errorText, useLoad } from "../../components/kit";
import { toast } from "../../components/toasts";
import { useApp, type ThemeId } from "../../app/appStore";
import { hub } from "../hub/api";
import type { Alerts, HubSettings } from "../hub/types";
import { CrosshairSettings, DesktopSettings } from "./OverlaySettings";

const THEMES: Array<{ id: ThemeId; name: string; blurb: string; swatch: [string, string, string] }> = [
  { id: "ice", name: "Ice", blurb: "Cool cyan on deep navy. The default.", swatch: ["#080B10", "#22D3EE", "#7C8CFF"] },
  { id: "redline", name: "Redline", blurb: "Racing red on near black.", swatch: ["#0A0A0C", "#FF1F45", "#A9B0BC"] },
  { id: "vibrant", name: "Vibrant", blurb: "Hot pink and electric blue.", swatch: ["#0B0916", "#FF3EA5", "#3EE0FF"] },
  { id: "toxic", name: "Toxic", blurb: "Acid green, warning yellow.", swatch: ["#070A07", "#A3FF12", "#FFD60A"] },
  { id: "ember", name: "Ember", blurb: "Warm orange glow.", swatch: ["#0C0907", "#FF7A1A", "#FFC857"] },
  { id: "violet", name: "Violet", blurb: "Soft purple and mint.", swatch: ["#09080F", "#9D7BFF", "#5EEAD4"] },
  { id: "mono", name: "Mono", blurb: "Quiet greys, no colour.", swatch: ["#09090A", "#F5F5F5", "#A3A3A3"] },
];

const ALERTS: Array<{ key: keyof Alerts; label: string; hint: string }> = [
  { key: "serverOnline", label: "Server back online", hint: "When your FiveM server comes back after a restart." },
  { key: "crew", label: "Crew joined", hint: "When someone from your crew joins the server." },
  { key: "pingSpike", label: "Ping spikes", hint: "While you play, when ping to a watched server jumps." },
  { key: "temps", label: "Hot temperatures", hint: "When the graphics card or processor runs very hot." },
];

export function SettingsPage() {
  const { theme, setTheme, accent, setAccent, collapsed, toggleSidebar, streamMode, setStreamMode } = useApp();
  const hubSettings = useLoad(() => hub.settings());
  const [appText, setAppText] = useState("");

  const save = async (change: (s: HubSettings) => void) => {
    if (!hubSettings.data) return;
    const next = structuredClone(hubSettings.data);
    change(next);
    hubSettings.set(next);
    try {
      await hub.saveSettings(next);
    } catch (e) {
      toast({ tone: "bad", title: "Couldn't save", body: errorText(e) });
    }
  };

  return (
    <div className="flex flex-col gap-6 animate-in">
      <div>
        <h1 className="text-[28px] font-bold tracking-tight">Settings</h1>
        <p className="text-[13px] text-mute">Saved on this PC. Nothing is sent anywhere.</p>
      </div>

      <section className="flex flex-col gap-3">
        <h2 className="label-caps">Theme</h2>
        <div role="radiogroup" aria-label="Theme" className="grid max-w-[1000px] grid-cols-2 gap-3 md:grid-cols-4">
          {THEMES.map((t) => {
            const on = t.id === theme;
            return (
              <button key={t.id} type="button" role="radio" aria-checked={on} onClick={() => setTheme(t.id)} className={`flex flex-col gap-3 rounded-lg border p-4 text-left ${on ? "border-acc bg-soft" : "border-line bg-card hover:border-line2"}`}>
                <span className="flex h-10 overflow-hidden rounded-md border border-line">
                  <i className="flex-[3]" style={{ background: t.swatch[0] }} />
                  <i className="flex-1" style={{ background: t.swatch[1] }} />
                  <i className="flex-1" style={{ background: t.swatch[2] }} />
                </span>
                <span className="flex items-center gap-2">
                  <b className="flex-1 font-semibold">{t.name}</b>
                  {on && <Check size={16} className="text-acc" />}
                </span>
                <small className="text-xs text-mute">{t.blurb}</small>
              </button>
            );
          })}
        </div>
        <Card className="max-w-[1000px] flex-row items-center gap-4">
          <div className="flex-1">
            <b className="block font-medium">Custom accent colour</b>
            <small className="text-xs text-mute">Replaces the theme's main colour everywhere. Text on it switches to black or white so it stays readable.</small>
          </div>
          <input type="color" value={accent ?? "#22d3ee"} onChange={(e) => setAccent(e.target.value)} aria-label="Accent colour" className="h-9 w-14 cursor-pointer rounded-md border border-line bg-card" />
          {accent && (
            <Button look="ghost" icon={<RotateCcw size={15} />} onClick={() => setAccent(null)}>
              Theme's own
            </Button>
          )}
        </Card>
      </section>

      <section className="flex flex-col gap-3">
        <h2 className="label-caps">Crosshair and overlay</h2>
        <CrosshairSettings />
      </section>

      <section className="flex flex-col gap-3">
        <h2 className="label-caps">Desktop</h2>
        <DesktopSettings />
      </section>

      <section className="flex flex-col gap-3">
        <h2 className="label-caps">Alerts</h2>
        <Card className="max-w-[1000px] gap-3">
          {ALERTS.map((a) => (
            <div key={a.key} className="flex items-center gap-4">
              <span className="flex-1">
                <b className="block font-medium">{a.label}</b>
                <small className="text-xs text-mute">{a.hint}</small>
              </span>
              <Toggle on={hubSettings.data?.alerts[a.key] ?? true} disabled={!hubSettings.data} onChange={(v) => void save((s) => (s.alerts[a.key] = v))} label={a.label} />
            </div>
          ))}
        </Card>
      </section>

      <section className="flex flex-col gap-3">
        <h2 className="label-caps">Get race-ready closes</h2>
        <Card className="max-w-[1000px] gap-3">
          <p className="text-xs text-mute">It always shows the list and asks first, and reopens them when GTA closes.</p>
          <div className="flex flex-wrap gap-1.5">
            {hubSettings.data?.raceReadyClose.map((a) => (
              <button key={a} type="button" title="Remove" onClick={() => void save((s) => (s.raceReadyClose = s.raceReadyClose.filter((x) => x !== a)))} className="rounded-full bg-raised px-2.5 py-1 font-mono text-xs hover:bg-bad-soft hover:text-bad">
                {a} ×
              </button>
            ))}
          </div>
          <div className="flex gap-2">
            <input value={appText} onChange={(e) => setAppText(e.target.value)} placeholder="app.exe" aria-label="App to close" className="h-9 w-[260px] rounded-md border border-line bg-card px-3 font-mono text-[13px]" />
            <Button
              disabled={!appText.trim()}
              onClick={() => {
                const v = appText.trim();
                void save((s) => (s.raceReadyClose = [...new Set([...s.raceReadyClose, v.toLowerCase().endsWith(".exe") ? v : `${v}.exe`])]));
                setAppText("");
              }}
            >
              Add
            </Button>
          </div>
        </Card>
      </section>

      <section className="flex flex-col gap-3">
        <h2 className="label-caps">Stream mode</h2>
        <Card className="max-w-[1000px] flex-row items-center gap-4">
          <div className="flex-1">
            <b className="block font-medium">Hide names and addresses on screen</b>
            <small className="text-xs text-mute">Server addresses, your IP, Wi-Fi name, player names and your crew are hidden while you stream. Also in the title bar.</small>
          </div>
          <Toggle on={streamMode} onChange={setStreamMode} label="Stream mode" />
        </Card>
      </section>

      <section className="flex flex-col gap-3">
        <h2 className="label-caps">Layout</h2>
        <Card className="max-w-[1000px] flex-row items-center gap-4">
          <div className="flex-1">
            <b className="block font-medium">Compact sidebar</b>
            <small className="text-xs text-mute">Icons only. Ctrl B switches it any time.</small>
          </div>
          <Toggle on={collapsed} onChange={toggleSidebar} label="Compact sidebar" />
        </Card>
      </section>

      <section className="flex flex-col gap-3">
        <h2 className="label-caps">Shortcuts</h2>
        <Card className="max-w-[1000px] gap-2 text-[13px]">
          {[
            ["Ctrl K", "Search pages and actions (join server, speed test, clear FiveM cache...)"],
            ["Ctrl 1 to 8", "Jump to a section"],
            ["Ctrl ,", "Settings"],
            ["Ctrl B", "Compact sidebar"],
            ["Ctrl Shift X", "Crosshair on/off (works inside games)"],
          ].map(([keys, what]) => (
            <div key={keys} className="flex items-center gap-3">
              <kbd className="w-[110px] font-mono text-xs text-acc">{keys}</kbd>
              <span className="text-mute">{what}</span>
            </div>
          ))}
        </Card>
      </section>

      <section className="flex flex-col gap-3">
        <h2 className="label-caps">Updates</h2>
        <Card className="max-w-[1000px] gap-1 text-[13px]">
          <b className="font-medium">Wain Hub 0.1.0</b>
          <p className="text-xs text-mute">Every change is built on GitHub. To update, double-click "Install Wain Hub.bat" again; your settings stay.</p>
        </Card>
      </section>
    </div>
  );
}
