import { useRef, useState } from "react";
import { CheckCircle2, Circle, ExternalLink, Headphones, Mic, Volume2, VolumeX, Wand2 } from "lucide-react";
import { Button, Card, Chip, Skeleton } from "../../components/ui";
import { LoadError, PageHead, Slider, Toggle, errorText, usePoll, useLoad } from "../../components/kit";
import { toast } from "../../components/toasts";
import { hub } from "../hub/api";
import type { AppAudio, AudioDevice, HubSettings } from "../hub/types";

/** Waits until the slider rests before telling Windows (smooth dragging). */
function useDebounced<T>(fn: (v: T) => void, ms = 120) {
  const timer = useRef(0);
  return (v: T) => {
    window.clearTimeout(timer.current);
    timer.current = window.setTimeout(() => fn(v), ms);
  };
}

function DeviceRow({ d, onChange }: { d: AudioDevice; onChange: (d: AudioDevice) => void }) {
  const send = useDebounced((v: number) => void hub.setDeviceVolume(d.id, v).catch((e) => toast({ tone: "bad", title: "Couldn't change the volume", body: errorText(e) })));
  return (
    <li className="flex items-center gap-3 border-t border-line py-2.5 first:border-t-0">
      <button type="button" aria-label={d.muted ? `Unmute ${d.name}` : `Mute ${d.name}`} onClick={() => { onChange({ ...d, muted: !d.muted }); void hub.setDeviceMute(d.id, !d.muted); }} className={d.muted ? "text-bad" : "text-mute hover:text-ink"}>
        {d.muted ? <VolumeX size={16} /> : <Volume2 size={16} />}
      </button>
      <span className="min-w-0 flex-1">
        <b className="block truncate text-[13px] font-medium">{d.name}</b>
      </span>
      {d.isDefault && <Chip tone="accent">Default</Chip>}
      <span className="w-[160px]">
        <Slider value={d.volume} label={`${d.name} volume`} onChange={(v) => { onChange({ ...d, volume: v }); send(v); }} />
      </span>
      <span className="w-9 text-right font-mono text-xs">{Math.round(d.volume * 100)}</span>
    </li>
  );
}

function AppRow({ a, onChange }: { a: AppAudio; onChange: (a: AppAudio) => void }) {
  const send = useDebounced((v: number) => void hub.setAppVolume(a.pid, v));
  return (
    <li className="flex items-center gap-3 border-t border-line py-2.5 first:border-t-0">
      <button type="button" aria-label={a.muted ? `Unmute ${a.name}` : `Mute ${a.name}`} onClick={() => { onChange({ ...a, muted: !a.muted }); void hub.setAppMute(a.pid, !a.muted); }} className={a.muted ? "text-bad" : "text-mute hover:text-ink"}>
        {a.muted ? <VolumeX size={16} /> : <Volume2 size={16} />}
      </button>
      <span className="min-w-0 flex-1">
        <b className="block truncate text-[13px] font-medium">{a.name.replace(/\.exe$/i, "")}</b>
        <span className="mt-1 block h-1 w-full overflow-hidden rounded-full bg-inset">
          <span className="block h-full rounded-full bg-good transition-[width] duration-150" style={{ width: `${Math.min(100, a.peak * 140)}%` }} />
        </span>
      </span>
      {a.group && <Chip tone="neutral" dot={false}>{a.group}</Chip>}
      <span className="w-[160px]">
        <Slider value={a.volume} label={`${a.name} volume`} onChange={(v) => { onChange({ ...a, volume: v }); send(v); }} />
      </span>
      <span className="w-9 text-right font-mono text-xs">{Math.round(a.volume * 100)}</span>
    </li>
  );
}

function SmartMix({ settings, onSave }: { settings: HubSettings; onSave: (s: HubSettings) => Promise<void> }) {
  const mix = settings.smartMix;
  const [adding, setAdding] = useState<Record<number, string>>({});
  const update = (change: (m: HubSettings["smartMix"]) => void) => {
    const next = structuredClone(settings);
    change(next.smartMix);
    void onSave(next);
  };
  return (
    <Card className="gap-3">
      <div className="flex items-center gap-2">
        <Wand2 size={16} className="text-acc" />
        <h3 className="flex-1 font-semibold">Smart Mix</h3>
        <Toggle on={mix.enabled} onChange={(v) => update((m) => (m.enabled = v))} label="Smart Mix on" />
      </div>
      <p className="text-xs text-mute">When an app higher up makes sound, everything below it goes quieter, and comes back 1.5 s after. Discord over the game, the game over music.</p>
      <ol className="flex flex-col gap-2">
        {mix.groups.map((g, i) => (
          <li key={g.name} className="rounded-md border border-line p-3">
            <div className="mb-2 flex items-center gap-2">
              <span className="grid size-5 place-items-center rounded-full bg-soft font-mono text-[11px] text-acc">{i + 1}</span>
              <b className="flex-1 text-[13px] font-medium">{g.name}</b>
            </div>
            <div className="flex flex-wrap gap-1.5">
              {g.apps.map((a) => (
                <button key={a} type="button" title="Remove" onClick={() => update((m) => (m.groups[i]!.apps = m.groups[i]!.apps.filter((x) => x !== a)))} className="rounded-full bg-raised px-2 py-0.5 font-mono text-[11px] hover:bg-bad-soft hover:text-bad">
                  {a} ×
                </button>
              ))}
              <input
                value={adding[i] ?? ""}
                onChange={(e) => setAdding({ ...adding, [i]: e.target.value })}
                onKeyDown={(e) => {
                  const v = (adding[i] ?? "").trim().toLowerCase();
                  if (e.key === "Enter" && v) {
                    update((m) => m.groups[i]!.apps.push(v.endsWith(".exe") ? v : `${v}.exe`));
                    setAdding({ ...adding, [i]: "" });
                  }
                }}
                placeholder="+ app.exe"
                aria-label={`Add app to ${g.name}`}
                className="h-6 w-[110px] rounded-full border border-line bg-transparent px-2 font-mono text-[11px]"
              />
            </div>
          </li>
        ))}
      </ol>
      <label className="flex items-center gap-3 text-[13px]">
        <span className="w-[150px] text-mute">Turn lower apps down to</span>
        <Slider value={mix.duckTo} label="Duck level" onChange={(v) => update((m) => (m.duckTo = Math.max(0.05, v)))} />
        <span className="w-10 text-right font-mono text-xs">{Math.round(mix.duckTo * 100)}%</span>
      </label>
    </Card>
  );
}

function MicSetupCard() {
  const mic = useLoad(() => hub.micStatus());
  const [busy, setBusy] = useState(false);
  const m = mic.data;
  const apply = async (remove: boolean) => {
    setBusy(true);
    try {
      await hub.micApply(m?.micName ?? "", remove);
      toast({ tone: "good", title: remove ? "Mic preset removed" : "Mic preset applied", body: remove ? undefined : "Test it in Discord's voice settings." });
      await mic.reload();
    } catch (e) {
      toast({ tone: "bad", title: "Couldn't change the mic preset", body: errorText(e) });
    } finally {
      setBusy(false);
    }
  };
  const step = (done: boolean, title: string, body: string, action?: React.ReactNode) => (
    <li className="flex items-start gap-3">
      {done ? <CheckCircle2 size={18} className="mt-0.5 text-good" /> : <Circle size={18} className="mt-0.5 text-faint" />}
      <span className="flex-1">
        <b className="block text-[13px] font-medium">{title}</b>
        <small className="text-xs text-mute">{body}</small>
      </span>
      {action}
    </li>
  );
  return (
    <Card className="gap-3">
      <div className="flex items-center gap-2">
        <Mic size={16} className="text-acc" />
        <h3 className="flex-1 font-semibold">Mic cleanup</h3>
        {m?.presetApplied && <Chip tone="good">On</Chip>}
      </div>
      {mic.state === "loading" && <Skeleton className="h-24 rounded-md" />}
      {m && (
        <>
          <p className="rounded-md bg-soft px-3 py-2 text-[13px] text-acc">{m.nextStep}</p>
          <ol className="flex flex-col gap-3">
            {step(m.apoInstalled, "Equalizer APO installed", "Free and open source. In its Configurator, tick your mic.", !m.apoInstalled ? <Button size="s" icon={<ExternalLink size={13} />} onClick={() => void hub.audioOpen("apo-download")}>Download</Button> : m.configurator ? <Button size="s" onClick={() => void hub.audioOpen("apo-configurator")}>Configurator</Button> : undefined)}
            {step(m.presetApplied, "Wain mic preset", `Cuts rumble and boominess, adds clarity${m.micName ? ` on ${m.micName}` : ""}. Windows asks for permission once.`, m.apoInstalled ? <Button size="s" look={m.presetApplied ? "ghost" : "primary"} disabled={busy} onClick={() => void apply(m.presetApplied)}>{m.presetApplied ? "Remove" : "Apply"}</Button> : undefined)}
            {step(m.vbCable, "VB-CABLE (optional)", "Only for routing your mic through other apps (voice changers, OBS).", !m.vbCable ? <Button size="s" look="ghost" icon={<ExternalLink size={13} />} onClick={() => void hub.audioOpen("vbcable-download")}>Get it</Button> : undefined)}
          </ol>
          <small className="text-xs text-faint">For background noise (keyboard, fans) also turn on Krisp in Discord's voice settings.</small>
        </>
      )}
    </Card>
  );
}

export function AudioPage() {
  const devices = useLoad(() => hub.audioDevices());
  const settings = useLoad(() => hub.settings());
  const [apps, setApps] = useState<AppAudio[] | null>(null);
  const [appsError, setAppsError] = useState<string | null>(null);
  usePoll(async () => {
    try {
      setApps(await hub.audioApps());
      setAppsError(null);
    } catch (e) {
      setAppsError(errorText(e));
    }
  }, 500);

  const saveSettings = async (s: HubSettings) => {
    settings.set(s);
    try {
      await hub.saveSettings(s);
    } catch (e) {
      toast({ tone: "bad", title: "Couldn't save", body: errorText(e) });
    }
  };
  const setDevice = (d: AudioDevice) => devices.data && devices.set(devices.data.map((x) => (x.id === d.id ? d : x)));

  return (
    <div className="flex flex-col gap-5 animate-in">
      <PageHead title="Audio" blurb="Every device and app volume in one place, Smart Mix, and a cleaner mic." actions={<Button icon={<Headphones size={16} />} onClick={() => void hub.audioOpen("sound-settings")}>Windows sound settings</Button>} />
      <div className="grid grid-cols-1 gap-4 xl:grid-cols-2">
        <div className="flex flex-col gap-4">
          <Card className="gap-2">
            <h3 className="font-semibold">Outputs</h3>
            {devices.state === "loading" && <Skeleton className="h-24 rounded-md" />}
            {devices.state === "error" && !devices.data && <LoadError error={devices.error} onRetry={() => void devices.reload()} />}
            <ul>{devices.data?.filter((d) => d.kind === "output").map((d) => <DeviceRow key={d.id} d={d} onChange={setDevice} />)}</ul>
            <h3 className="mt-2 font-semibold">Microphones</h3>
            <ul>{devices.data?.filter((d) => d.kind === "input").map((d) => <DeviceRow key={d.id} d={d} onChange={setDevice} />)}</ul>
            <small className="text-xs text-faint">To change the default device, use Windows sound settings.</small>
          </Card>
          <Card className="gap-2">
            <h3 className="font-semibold">Apps playing sound</h3>
            {appsError && <p className="text-xs text-mute">{appsError}</p>}
            {!apps && !appsError && <Skeleton className="h-24 rounded-md" />}
            {apps?.length === 0 && <p className="text-[13px] text-mute">Nothing is playing sound right now.</p>}
            <ul>{apps?.map((a) => <AppRow key={a.pid} a={a} onChange={(x) => setApps(apps.map((y) => (y.pid === x.pid ? x : y)))} />)}</ul>
          </Card>
        </div>
        <div className="flex flex-col gap-4">
          {settings.data && <SmartMix settings={settings.data} onSave={saveSettings} />}
          <MicSetupCard />
        </div>
      </div>
    </div>
  );
}
