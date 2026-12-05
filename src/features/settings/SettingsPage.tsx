import { Check } from "lucide-react";
import { Card } from "../../components/ui";
import { useApp, type ThemeId } from "../../app/appStore";

const THEMES: Array<{ id: ThemeId; name: string; blurb: string; swatch: [string, string, string] }> = [
  { id: "ice", name: "Ice", blurb: "Cool cyan on deep navy. The default.", swatch: ["#080B10", "#22D3EE", "#7C8CFF"] },
  { id: "redline", name: "Redline", blurb: "Racing red on near black.", swatch: ["#0A0A0C", "#FF1F45", "#A9B0BC"] },
  { id: "mono", name: "Mono", blurb: "Quiet greys, no colour.", swatch: ["#09090A", "#F5F5F5", "#A3A3A3"] },
];

export function SettingsPage() {
  const { theme, setTheme, collapsed, toggleSidebar } = useApp();
  return (
    <div className="flex flex-col gap-6 animate-in">
      <div>
        <h1 className="text-[28px] font-bold tracking-tight">Settings</h1>
        <p className="text-[13px] text-mute">Saved on this PC. Nothing is sent anywhere.</p>
      </div>
      <section className="flex flex-col gap-3">
        <h2 className="label-caps">Theme</h2>
        <div role="radiogroup" aria-label="Theme" className="grid max-w-[820px] grid-cols-3 gap-3">
          {THEMES.map((t) => {
            const on = t.id === theme;
            return (
              <button
                key={t.id}
                type="button"
                role="radio"
                aria-checked={on}
                onClick={() => setTheme(t.id)}
                className={`flex flex-col gap-3 rounded-lg border p-4 text-left ${on ? "border-acc bg-soft" : "border-line bg-card hover:border-line2"}`}
              >
                <span className="flex h-12 overflow-hidden rounded-md border border-line">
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
      </section>
      <section className="flex flex-col gap-3">
        <h2 className="label-caps">Layout</h2>
        <Card className="max-w-[820px] flex-row items-center gap-4">
          <div className="flex-1">
            <b className="block font-medium">Compact sidebar</b>
            <small className="text-xs text-mute">Icons only. Ctrl B switches it any time.</small>
          </div>
          <button
            type="button"
            role="switch"
            aria-checked={collapsed}
            aria-label="Compact sidebar"
            onClick={toggleSidebar}
            className={`relative h-6 w-11 rounded-full transition ${collapsed ? "bg-acc" : "bg-hover"}`}
          >
            <i className={`absolute top-1 size-4 rounded-full bg-white transition-all ${collapsed ? "left-6" : "left-1"}`} />
          </button>
        </Card>
      </section>
      <section className="flex flex-col gap-3">
        <h2 className="label-caps">Shortcuts</h2>
        <Card className="max-w-[820px] gap-2 text-[13px]">
          {[
            ["Ctrl K", "Search pages and actions"],
            ["Ctrl 1 to 7", "Jump to a section"],
            ["Ctrl ,", "Settings"],
            ["Ctrl B", "Compact sidebar"],
          ].map(([keys, what]) => (
            <div key={keys} className="flex items-center gap-3">
              <kbd className="w-[110px] font-mono text-xs text-acc">{keys}</kbd>
              <span className="text-mute">{what}</span>
            </div>
          ))}
        </Card>
      </section>
    </div>
  );
}
