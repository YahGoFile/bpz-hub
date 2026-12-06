import { RotateCcw, ShieldAlert, Sparkles, Wand2 } from "lucide-react";
import { Button, Card, Chip, Skeleton } from "../../components/ui";
import { LoadError, Toggle, errorText, useLoad } from "../../components/kit";
import { toast } from "../../components/toasts";
import { timeAgo } from "../../lib/format";
import { hub } from "../hub/api";
import type { HubSettings, TweakState } from "../hub/types";

function AutoCleanCard() {
  const settings = useLoad(() => hub.settings());
  const s = settings.data;
  const save = async (change: (x: HubSettings) => void) => {
    if (!s) return;
    const next = structuredClone(s);
    change(next);
    settings.set(next);
    await hub.saveSettings(next).catch((e) => toast({ tone: "bad", title: "Couldn't save", body: errorText(e) }));
  };
  return (
    <Card className="flex-row items-center gap-4">
      <span className="grid size-10 place-items-center rounded-lg bg-soft text-acc">
        <Sparkles size={18} />
      </span>
      <div className="flex-1">
        <b className="block font-medium">Weekly auto clean</b>
        <small className="text-xs text-mute">
          Clears safe caches and temp files once a week, only while nothing's being played and the PC is quiet. FiveM's server cache is left alone. Undo in Undo history.
          {s?.autoClean.lastRun ? ` Last run ${timeAgo(s.autoClean.lastRun, Math.floor(Date.now() / 1000))}.` : ""}
        </small>
      </div>
      <select value={s?.autoClean.everyDays ?? 7} disabled={!s} onChange={(e) => void save((x) => (x.autoClean.everyDays = Number(e.target.value)))} aria-label="How often" className="h-9 rounded-md border border-line bg-card px-2 text-[13px]">
        <option value={3}>Every 3 days</option>
        <option value={7}>Every week</option>
        <option value={14}>Every 2 weeks</option>
        <option value={30}>Every month</option>
      </select>
      <Toggle on={s?.autoClean.enabled ?? false} disabled={!s} onChange={(v) => void save((x) => (x.autoClean.enabled = v))} label="Weekly auto clean" />
    </Card>
  );
}

export function Tweaks() {
  const tweaks = useLoad(() => hub.tweaks());
  const set = async (t: TweakState, on: boolean) => {
    try {
      await hub.setTweak(t.id, on);
      await tweaks.reload();
      toast({
        tone: "good",
        title: `${t.name}: ${on ? "on" : "put back"}`,
        ...(t.restart ? { body: "Takes effect after a restart." } : {}),
        ...(on ? { action: { label: "Undo", run: () => void set(t, false) } } : {}),
      });
    } catch (e) {
      toast({ tone: "bad", title: `Couldn't change ${t.name}`, body: errorText(e) });
    }
  };
  const groups = ["Gaming", "Network", "Windows"];
  return (
    <div className="flex flex-col gap-4">
      <div>
        <h1 className="text-[28px] font-bold leading-tight tracking-tight">Tweaks</h1>
        <p className="text-[13px] text-mute">Windows settings that matter for gaming, each with an honest rating. Turning one off puts back exactly what was there before.</p>
      </div>
      <AutoCleanCard />
      {tweaks.state === "loading" && <Skeleton className="h-[300px] rounded-lg" />}
      {tweaks.state === "error" && !tweaks.data && <LoadError error={tweaks.error} onRetry={() => void tweaks.reload()} />}
      {tweaks.data &&
        groups.map((g) => (
          <section key={g} className="flex flex-col gap-2">
            <h2 className="label-caps">{g}</h2>
            <Card className="gap-0 p-0">
              <ul>
                {(tweaks.data ?? [])
                  .filter((t) => t.category === g)
                  .map((t) => (
                    <li key={t.id} className="flex items-center gap-4 border-t border-line px-5 py-3.5 first:border-t-0">
                      <span className={`grid size-9 shrink-0 place-items-center rounded-lg ${t.on ? "bg-soft text-acc" : "bg-raised text-mute"}`}>
                        <Wand2 size={16} />
                      </span>
                      <span className="min-w-0 flex-1">
                        <span className="flex flex-wrap items-center gap-2">
                          <b className="text-[14px] font-medium">{t.name}</b>
                          <Chip tone="neutral" dot={false}>{t.impact}</Chip>
                          {t.admin && (
                            <span className="flex items-center gap-1 text-[11px] text-faint">
                              <ShieldAlert size={12} /> asks for admin
                            </span>
                          )}
                          {t.restart && <span className="text-[11px] text-faint">· restart to apply</span>}
                        </span>
                        <small className="block text-xs text-mute">{t.blurb}</small>
                      </span>
                      {t.canUndo && (
                        <Button size="s" look="ghost" icon={<RotateCcw size={13} />} onClick={() => void set(t, false)}>
                          Put back
                        </Button>
                      )}
                      <Toggle on={t.on} onChange={(v) => void set(t, v)} label={t.name} />
                    </li>
                  ))}
              </ul>
            </Card>
          </section>
        ))}
    </div>
  );
}
