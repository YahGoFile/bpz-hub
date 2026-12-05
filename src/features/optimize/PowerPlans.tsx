import { Plus, Zap } from "lucide-react";
import { Button, Card, Skeleton } from "../../components/ui";
import { LoadError, errorText, useLoad } from "../../components/kit";
import { toast } from "../../components/toasts";
import { hub } from "../hub/api";

const BLURB: Record<string, string> = {
  balanced: "Windows' default. Saves power when idle.",
  "high performance": "Keeps the CPU ready. Smoother in games, a bit more power.",
  "ultimate performance": "No power saving at all. Best for gaming desktops.",
  "power saver": "Slows things down to save power. Not for gaming.",
};

export function PowerPlans() {
  const plans = useLoad(() => hub.powerPlans());
  const choose = async (guid: string, name: string) => {
    const previous = plans.data?.find((p) => p.active);
    try {
      await hub.setPower(guid);
      await plans.reload();
      toast({ tone: "good", title: `Power plan: ${name}`, ...(previous ? { action: { label: "Undo", run: () => void hub.setPower(previous.guid).then(() => plans.reload()) } } : {}) });
    } catch (e) {
      toast({ tone: "bad", title: "Couldn't switch plans", body: errorText(e) });
    }
  };
  if (plans.state === "loading") return <Skeleton className="h-[200px] rounded-lg" />;
  if (!plans.data) return <LoadError error={plans.error ?? ""} onRetry={() => void plans.reload()} />;
  const hasUltimate = plans.data.some((p) => p.name.toLowerCase().includes("ultimate"));
  return (
    <div className="flex flex-col gap-4">
      <div>
        <h1 className="text-[28px] font-bold leading-tight tracking-tight">Power plan</h1>
        <p className="text-[13px] text-mute">Game profiles and Get race-ready switch this for you while playing and put it back after.</p>
      </div>
      <div role="radiogroup" aria-label="Power plan" className="grid max-w-[900px] grid-cols-1 gap-3 md:grid-cols-2">
        {plans.data.map((p) => (
          <button key={p.guid} type="button" role="radio" aria-checked={p.active} onClick={() => !p.active && void choose(p.guid, p.name)} className={`flex flex-col gap-1 rounded-lg border p-4 text-left ${p.active ? "border-acc bg-soft" : "border-line bg-card hover:border-line2"}`}>
            <span className="flex items-center gap-2">
              <Zap size={16} className={p.active ? "text-acc" : "text-faint"} />
              <b className="flex-1 font-semibold">{p.name}</b>
              {p.active && <span className="text-xs text-acc">In use</span>}
            </span>
            <small className="text-xs text-mute">{BLURB[p.name.toLowerCase()] ?? "A custom plan."}</small>
          </button>
        ))}
      </div>
      {!hasUltimate && (
        <Card className="max-w-[900px] flex-row items-center gap-4">
          <div className="flex-1">
            <b className="font-medium">Add Ultimate Performance</b>
            <p className="text-xs text-mute">Windows has it built in but hidden. Adding it changes nothing until you pick it.</p>
          </div>
          <Button icon={<Plus size={15} />} onClick={() => void hub.addUltimate().then((p) => plans.set(p)).catch((e) => toast({ tone: "bad", title: "Couldn't add it", body: errorText(e) }))}>
            Add it
          </Button>
        </Card>
      )}
    </div>
  );
}
