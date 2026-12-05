import { Rocket, ShieldCheck } from "lucide-react";
import { Card, Chip, Skeleton } from "../../components/ui";
import { LoadError, Toggle, errorText, useLoad } from "../../components/kit";
import { toast } from "../../components/toasts";
import { hub } from "../hub/api";
import type { StartupApp } from "../hub/types";

const TONE = { high: "bad", medium: "warn", low: "good" } as const;

export function StartupApps() {
  const apps = useLoad(() => hub.startupApps());
  const set = async (app: StartupApp, enabled: boolean) => {
    try {
      await hub.setStartup(app.id, enabled);
      apps.set((apps.data ?? []).map((a) => (a.id === app.id ? { ...a, enabled } : a)));
      toast({ tone: "good", title: `${app.name} ${enabled ? "starts with Windows again" : "won't start with Windows"}`, action: { label: "Undo", run: () => void set(app, !enabled) } });
    } catch (e) {
      toast({ tone: "bad", title: `Couldn't change ${app.name}`, body: errorText(e) });
    }
  };
  if (apps.state === "loading") return <Skeleton className="h-[300px] rounded-lg" />;
  if (!apps.data) return <LoadError error={apps.error ?? ""} onRetry={() => void apps.reload()} />;
  const on = apps.data.filter((a) => a.enabled);
  const heavy = on.filter((a) => a.impact === "high").length;
  return (
    <div className="flex flex-col gap-4">
      <div>
        <h1 className="text-[28px] font-bold leading-tight tracking-tight">Startup apps</h1>
        <p className="text-[13px] text-mute">
          {on.length} apps start with Windows{heavy ? `, ${heavy} of them heavy` : ""}. Turning one off uses the same switch as Task Manager, so it's easy to undo.
        </p>
      </div>
      <Card className="gap-0 p-0">
        <ul>
          {apps.data.map((a) => (
            <li key={a.id} className="flex items-center gap-4 border-t border-line px-5 py-3 first:border-t-0">
              <span className={`grid size-9 shrink-0 place-items-center rounded-lg ${a.advice.startsWith("Keep") ? "bg-good-soft text-good" : "bg-raised text-mute"}`}>
                {a.advice.startsWith("Keep") ? <ShieldCheck size={16} /> : <Rocket size={16} />}
              </span>
              <span className="min-w-0 flex-1">
                <span className="flex items-center gap-2">
                  <b className={`truncate text-[14px] font-medium ${a.enabled ? "" : "text-mute"}`}>{a.name}</b>
                  <Chip tone={TONE[a.impact]}>{a.impact} impact</Chip>
                </span>
                <small className="block truncate text-xs text-mute" title={a.command}>
                  {a.advice} {a.needsAdmin ? "· All users (asks Windows for admin)" : ""}
                </small>
              </span>
              <Toggle on={a.enabled} onChange={(v) => void set(a, v)} label={`${a.name} starts with Windows`} />
            </li>
          ))}
        </ul>
      </Card>
    </div>
  );
}
