import { useState } from "react";
import { Check, Clock, FileCheck2, Lock, RotateCcw, Sliders } from "lucide-react";
import { Button, Card, Skeleton } from "../../components/ui";
import { LoadError, Toggle, errorText, useLoad, usePoll } from "../../components/kit";
import { toast } from "../../components/toasts";
import { hub } from "../hub/api";

export function GtaTab() {
  const gta = useLoad(() => hub.gta());
  const [busy, setBusy] = useState<string | null>(null);
  const data = gta.data;
  // Picks up "game closed, preset applied" without a manual refresh.
  usePoll(async () => {
    if (data?.pending || data?.gameRunning) await gta.reload();
  }, 5_000);

  const apply = async (id: string, name: string) => {
    setBusy(id);
    try {
      const r = await hub.gtaApply(id);
      if (r.queued) {
        toast({ tone: "info", title: `${name} is lined up`, body: "FiveM or GTA is open and would overwrite it on exit. It goes on the moment the game closes." });
      } else {
        const where = r.files > 1 ? "FiveM and GTA V" : (data?.files[0]?.label ?? "GTA");
        toast({
          tone: "good",
          title: `${name} applied to ${where}`,
          body: r.changed > 0 ? `${r.changed} settings changed. The old files are backed up.` : "Already set like that.",
          action: { label: "Undo", run: () => void hub.gtaRestore().then(() => gta.reload()) },
        });
      }
      await gta.reload();
    } catch (e) {
      toast({ tone: "bad", title: "Couldn't change GTA settings", body: errorText(e) });
    } finally {
      setBusy(null);
    }
  };

  const setKeep = async (id: string | null) => {
    try {
      await hub.gtaKeep(id);
      await gta.reload();
    } catch (e) {
      toast({ tone: "bad", title: "Couldn't lock it in", body: errorText(e) });
    }
  };

  if (gta.state === "loading") return <Skeleton className="h-[240px] rounded-lg" />;
  if (!data) return <LoadError error={gta.error ?? ""} onRetry={() => void gta.reload()} />;
  const found = data.files.length > 0;
  const keepName = data.presets.find((p) => p.id === data.keep)?.name;
  const pendingName = data.presets.find((p) => p.id === data.pending)?.name;

  return (
    <div className="flex flex-col gap-4">
      {!found && (
        <Card>
          <p className="text-[13px] text-mute">No GTA graphics settings found yet. Start FiveM once (and load into a server) so it creates them, then come back.</p>
        </Card>
      )}
      {pendingName ? (
        <p className="flex items-center gap-2 rounded-md bg-good-soft px-3 py-2 text-[13px] text-good">
          <Clock size={15} /> {pendingName} goes on as soon as FiveM / GTA closes.
        </p>
      ) : (
        data.gameRunning && <p className="rounded-md bg-warn-soft px-3 py-2 text-[13px] text-warn">FiveM or GTA is open. Pick a preset now and it goes on the moment the game closes (games only read graphics at start).</p>
      )}

      <div className="grid grid-cols-1 gap-4 md:grid-cols-2 xl:grid-cols-4">
        {data.presets.map((p) => {
          const current = data.current === p.id;
          return (
            <Card key={p.id} highlighted={current} className="gap-3">
              <div className="flex items-center gap-2">
                <Sliders size={16} />
                <h3 className="flex-1 font-semibold">{p.name}</h3>
                {current && <Check size={18} />}
              </div>
              <p className={`text-[13px] ${current ? "text-hi-mute" : "text-mute"}`}>{p.blurb}</p>
              <Button look={current ? "onHighlight" : "primary"} disabled={!found || busy !== null || (current && !data.gameRunning) || data.pending === p.id} onClick={() => void apply(p.id, p.name)} className="mt-auto">
                {data.pending === p.id ? "Lined up" : current ? "In use" : busy === p.id ? "Applying…" : `Use ${p.name}`}
              </Button>
            </Card>
          );
        })}
      </div>

      <Card className="gap-3">
        <div className="flex items-center gap-3">
          <Lock size={18} className="text-acc" />
          <div className="flex-1">
            <b className="block font-medium">Lock it in</b>
            <small className="text-xs text-mute">
              {keepName ? `Keeping ${keepName}. If a server or the game's menu changes your graphics, they're put back after the game closes.` : "Put your preset back automatically if a server or the game's menu changes it."}
            </small>
          </div>
          <select
            value={data.keep ?? ""}
            onChange={(e) => void setKeep(e.target.value || null)}
            disabled={!found}
            aria-label="Preset to keep"
            className="h-9 rounded-md border border-line bg-card px-2 text-[13px]"
          >
            <option value="">Off</option>
            {data.presets.map((p) => (
              <option key={p.id} value={p.id}>
                Keep {p.name}
              </option>
            ))}
          </select>
          <Toggle on={data.keep !== null} onChange={(on) => void setKeep(on ? (data.current ?? data.presets[0]?.id ?? null) : null)} label="Lock it in" />
        </div>
      </Card>

      <div className="flex flex-wrap items-center gap-3">
        <div className="flex flex-1 flex-col gap-1">
          {data.files.map((f) => (
            <span key={f.which} className="flex items-center gap-1.5 text-xs text-faint">
              <FileCheck2 size={13} /> {f.label} settings found
            </span>
          ))}
          <p className="text-xs text-faint">Only settings already in the files are changed, and they're backed up first. {data.current || !found ? "" : "Your current settings are custom."}</p>
        </div>
        {data.hasBackup && (
          <Button
            look="ghost"
            icon={<RotateCcw size={15} />}
            onClick={() =>
              void hub
                .gtaRestore()
                .then(() => {
                  toast({ tone: "good", title: "Previous settings restored" });
                  void gta.reload();
                })
                .catch((e) => toast({ tone: "bad", title: "Couldn't restore", body: errorText(e) }))
            }
          >
            Restore previous settings
          </Button>
        )}
      </div>
    </div>
  );
}
