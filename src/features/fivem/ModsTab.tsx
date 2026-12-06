import { useState } from "react";
import { Archive, Layers, RotateCcw, Save, Trash2 } from "lucide-react";
import { Button, Card, Chip, Skeleton } from "../../components/ui";
import { LoadError, Toggle, errorText, useLoad } from "../../components/kit";
import { toast } from "../../components/toasts";
import { formatBytes, timeAgo } from "../../lib/format";
import { hub } from "../hub/api";

function Backups({ running, onRestored }: { running: boolean; onRestored: () => void }) {
  const backups = useLoad(() => hub.modBackups());
  const [busy, setBusy] = useState(false);
  const now = Math.floor(Date.now() / 1000);
  const run = async (job: () => Promise<unknown>, done: string) => {
    setBusy(true);
    try {
      await job();
      await backups.reload();
      onRestored();
      toast({ tone: "good", title: done });
    } catch (e) {
      toast({ tone: "bad", title: "Backup didn't work", body: errorText(e) });
    } finally {
      setBusy(false);
    }
  };
  return (
    <Card className="gap-3 self-start">
      <div className="flex items-center gap-2">
        <Archive size={16} className="text-acc" />
        <h3 className="flex-1 font-semibold">Mod backups</h3>
        <Button size="s" disabled={busy} onClick={() => void run(() => hub.backupMods(), "Mods backed up")}>
          {busy ? "Working…" : "Back up now"}
        </Button>
      </div>
      <p className="text-xs text-mute">A full copy of mods and plugins. Restoring backs up what's there first, so it's undoable. Keeps the newest 5.</p>
      <ul className="flex flex-col gap-1.5">
        {backups.data?.map((b) => (
          <li key={b.id} className="flex items-center gap-2 rounded-md border border-line px-3 py-2">
            <span className="min-w-0 flex-1">
              <b className="block text-[13px] font-medium">{timeAgo(b.created, now)}</b>
              <small className="text-xs text-faint">{formatBytes(b.size)}</small>
            </span>
            <Button size="s" look="ghost" icon={<RotateCcw size={13} />} disabled={busy || running} onClick={() => void run(() => hub.restoreMods(b.id), "Backup restored")}>
              Restore
            </Button>
          </li>
        ))}
        {backups.data?.length === 0 && <li className="text-xs text-faint">No backups yet.</li>}
      </ul>
    </Card>
  );
}

export function ModsTab() {
  const mods = useLoad(() => hub.mods());
  const [name, setName] = useState("");
  const data = mods.data;

  const run = async (job: () => Promise<unknown>, fail: string) => {
    try {
      await job();
      await mods.reload();
    } catch (e) {
      toast({ tone: "bad", title: fail, body: errorText(e) });
    }
  };

  const applySet = async (set: string) => {
    try {
      const before = await hub.modSetApply(set);
      await mods.reload();
      toast({ tone: "good", title: `Switched to ${set}`, action: { label: "Undo", run: () => void hub.modsRestore(before).then(() => mods.reload()) } });
    } catch (e) {
      toast({ tone: "bad", title: "Couldn't switch sets", body: errorText(e) });
    }
  };

  if (mods.state === "loading") return <Skeleton className="h-[320px] rounded-lg" />;
  if (!data) return <LoadError error={mods.error ?? ""} onRetry={() => void mods.reload()} />;
  if (!data.appDir) return <Card><p className="text-[13px] text-mute">FiveM isn't installed in the usual place (AppData\Local\FiveM), so there are no mods to show.</p></Card>;

  const on = data.items.filter((m) => m.enabled).map((m) => m.id);
  const kinds = [
    { kind: "mods" as const, title: "Mods", hint: "The mods folder (.rpf). Pure-mode servers ignore car and weapon mods." },
    { kind: "plugins" as const, title: "Plugins", hint: "The plugins folder: ReShade, ENB and similar." },
  ];

  return (
    <div className="grid grid-cols-1 items-start gap-4 xl:grid-cols-[minmax(0,2fr)_minmax(0,1fr)]">
      <div className="flex flex-col gap-4 xl:row-span-2">
        {data.fivemRunning && <p className="rounded-md bg-warn-soft px-3 py-2 text-[13px] text-warn">FiveM is open. Close it to switch mods; files in use can't be moved.</p>}
        {kinds.map(({ kind, title, hint }) => {
          const items = data.items.filter((m) => m.kind === kind);
          return (
            <Card key={kind} className="gap-2 p-0">
              <div className="px-5 pt-4">
                <h3 className="font-semibold">{title}</h3>
                <p className="text-xs text-mute">{hint}</p>
              </div>
              <ul>
                {items.map((m) => (
                  <li key={m.id} className="flex items-center gap-3 border-t border-line px-5 py-2.5">
                    <span className="min-w-0 flex-1">
                      <b className={`block truncate text-[13px] font-medium ${m.enabled ? "" : "text-mute"}`}>{m.name}</b>
                      <small className="text-xs text-faint">
                        {formatBytes(m.size)} · changed {timeAgo(m.modified, Math.floor(Date.now() / 1000))}
                      </small>
                    </span>
                    <Toggle on={m.enabled} disabled={data.fivemRunning} onChange={(v) => void run(() => hub.modToggle(m.id, v), "Couldn't switch that mod")} label={`${m.name} on`} />
                  </li>
                ))}
                {items.length === 0 && <li className="border-t border-line px-5 py-3 text-xs text-faint">Nothing here.</li>}
              </ul>
            </Card>
          );
        })}
      </div>
      <Card className="gap-3 self-start">
        <div className="flex items-center gap-2">
          <Layers size={16} className="text-acc" />
          <h3 className="flex-1 font-semibold">Mod sets</h3>
        </div>
        <p className="text-xs text-mute">Save what's on now as a set, then switch in one click. Turned-off mods move to FiveM.app\wain-disabled, nothing is deleted.</p>
        <ul className="flex flex-col gap-1.5">
          {Object.entries(data.sets.sets).map(([set, ids]) => (
            <li key={set} className="flex items-center gap-2 rounded-md border border-line px-3 py-2">
              <span className="min-w-0 flex-1">
                <b className="block truncate text-[13px] font-medium">{set}</b>
                <small className="text-xs text-faint">{ids.length} on</small>
              </span>
              {data.sets.active === set ? <Chip tone="accent">Active</Chip> : <Button size="s" disabled={data.fivemRunning} onClick={() => void applySet(set)}>Use</Button>}
              <button type="button" aria-label={`Delete ${set}`} onClick={() => void run(() => hub.modSetDelete(set), "Couldn't delete the set")} className="text-faint hover:text-bad">
                <Trash2 size={14} />
              </button>
            </li>
          ))}
        </ul>
        <div className="flex gap-2">
          <input value={name} onChange={(e) => setName(e.target.value)} placeholder="Set name, e.g. Clean" aria-label="Set name" className="h-9 min-w-0 flex-1 rounded-md border border-line bg-card px-3 text-[13px]" />
          <Button icon={<Save size={15} />} disabled={!name.trim()} onClick={() => void run(() => hub.modSetSave(name, on), "Couldn't save the set").then(() => { setName(""); toast({ tone: "good", title: "Set saved" }); })}>
            Save
          </Button>
        </div>
        <small className="text-xs text-faint">Tip: make a "Clean" set with nothing on for pure-mode servers.</small>
      </Card>
      <div className="xl:col-start-2">
        <Backups running={data.fivemRunning} onRestored={() => void mods.reload()} />
      </div>
    </div>
  );
}
