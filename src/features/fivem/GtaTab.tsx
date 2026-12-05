import { useState } from "react";
import { Check, RotateCcw, Sliders } from "lucide-react";
import { Button, Card, Skeleton } from "../../components/ui";
import { LoadError, errorText, useLoad } from "../../components/kit";
import { toast } from "../../components/toasts";
import { hub } from "../hub/api";

export function GtaTab() {
  const gta = useLoad(() => hub.gta());
  const [busy, setBusy] = useState<string | null>(null);
  const data = gta.data;
  const apply = async (id: string, name: string) => {
    setBusy(id);
    try {
      const changed = await hub.gtaApply(id);
      toast({ tone: "good", title: `${name} preset applied`, body: `${changed} settings changed. Your old settings.xml is backed up.`, action: { label: "Undo", run: () => void hub.gtaRestore().then(() => gta.reload()) } });
      await gta.reload();
    } catch (e) {
      toast({ tone: "bad", title: "Couldn't change GTA settings", body: errorText(e) });
    } finally {
      setBusy(null);
    }
  };
  if (gta.state === "loading") return <Skeleton className="h-[240px] rounded-lg" />;
  if (!data) return <LoadError error={gta.error ?? ""} onRetry={() => void gta.reload()} />;
  return (
    <div className="flex flex-col gap-4">
      {!data.settingsPath && <Card><p className="text-[13px] text-mute">GTA's settings.xml wasn't found in Documents\Rockstar Games\GTA V. Start GTA or FiveM once and it'll appear.</p></Card>}
      {data.gameRunning && <p className="rounded-md bg-warn-soft px-3 py-2 text-[13px] text-warn">GTA is running. It reads settings when it starts, so close it, apply, then start again.</p>}
      <div className="grid grid-cols-1 gap-4 md:grid-cols-3">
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
              <Button look={current ? "onHighlight" : "primary"} disabled={!data.settingsPath || busy !== null || current} onClick={() => void apply(p.id, p.name)} className="mt-auto">
                {current ? "In use" : busy === p.id ? "Applying…" : `Use ${p.name}`}
              </Button>
            </Card>
          );
        })}
      </div>
      <div className="flex items-center gap-3">
        <p className="flex-1 text-xs text-faint">Only settings already in your file are changed, and the file is backed up first. {data.current ? "" : "Your current settings are custom."}</p>
        {data.hasBackup && (
          <Button look="ghost" icon={<RotateCcw size={15} />} onClick={() => void hub.gtaRestore().then(() => { toast({ tone: "good", title: "Previous settings restored" }); void gta.reload(); }).catch((e) => toast({ tone: "bad", title: "Couldn't restore", body: errorText(e) }))}>
            Restore previous settings
          </Button>
        )}
      </div>
    </div>
  );
}
