import { Stethoscope, Trash2 } from "lucide-react";
import { Button, Card, Chip, Skeleton, StateMessage } from "../../components/ui";
import { LoadError, errorText, useLoad } from "../../components/kit";
import { toast } from "../../components/toasts";
import { formatBytes, formatDate, timeAgo } from "../../lib/format";
import { api as spaceApi } from "../space-finder/api";
import { hub } from "../hub/api";

export function CrashTab() {
  const crashes = useLoad(() => hub.crashes());
  const data = crashes.data;
  const clean = async () => {
    try {
      const outcome = await spaceApi.clean(["fivem-crashes", "fivem-logs"], false);
      const batches = outcome.report.batches.map((b) => b.id);
      toast({ tone: "good", title: `Cleared ${formatBytes(outcome.report.cleanedBytes)} of crash files`, ...(batches.length ? { action: { label: "Undo", run: () => void spaceApi.restoreBatches(batches) } } : {}) });
      await crashes.reload();
    } catch (e) {
      toast({ tone: "bad", title: "Couldn't clear crash files", body: errorText(e) });
    }
  };
  if (crashes.state === "loading") return <Skeleton className="h-[280px] rounded-lg" />;
  if (!data) return <LoadError error={crashes.error ?? ""} onRetry={() => void crashes.reload()} />;
  const now = Math.floor(Date.now() / 1000);
  return (
    <div className="flex flex-col gap-4">
      <Card className="flex-row items-center gap-4">
        <span className="grid size-10 place-items-center rounded-lg bg-soft text-acc">
          <Stethoscope size={18} />
        </span>
        <div className="flex-1">
          <b className="font-medium">{data.reports.length === 0 ? "No crashes in recent sessions" : `${data.reports.length} recent problem${data.reports.length === 1 ? "" : "s"} found`}</b>
          <p className="text-xs text-mute">Reads FiveM's own logs. {data.dumps > 0 ? `${data.dumps} crash dump files use ${formatBytes(data.dumpBytes)}.` : ""}</p>
        </div>
        {data.dumps > 0 && (
          <Button icon={<Trash2 size={15} />} onClick={() => void clean()}>
            Clear crash files
          </Button>
        )}
      </Card>
      {data.reports.length === 0 && <StateMessage kind="empty" icon={<Stethoscope size={24} />} title="Clean machine" body="Your recent FiveM sessions ended normally. If it crashes, come back here for the cause and the fix." />}
      {data.reports.map((r) => (
        <Card key={r.file} className="gap-3">
          <div className="flex items-start gap-3">
            <div className="flex-1">
              <div className="flex items-center gap-2">
                <h3 className="font-semibold">{r.title}</h3>
                <Chip tone={r.title.includes("not a crash") ? "neutral" : "bad"}>{timeAgo(r.when, now)}</Chip>
              </div>
              <p className="text-[13px] text-mute">{r.detail}</p>
            </div>
          </div>
          <div>
            <span className="label-caps">Try this</span>
            <ol className="mt-1 flex list-decimal flex-col gap-1 pl-5 text-[13px]">
              {r.fixes.map((f) => (
                <li key={f}>{f}</li>
              ))}
            </ol>
          </div>
          {r.evidence && (
            <details className="text-xs text-faint">
              <summary className="cursor-pointer">From the log ({formatDate(r.when)})</summary>
              <pre className="mt-2 whitespace-pre-wrap rounded-md border border-line bg-inset p-2.5 font-mono text-[11px] text-mute">{r.evidence}</pre>
            </details>
          )}
        </Card>
      ))}
    </div>
  );
}
