import { useEffect, useState } from "react";
import { ArrowRight, HardDrive, History, Sparkles, Trash2 } from "lucide-react";
import { BigNumber, Button, Card, Chip, ProgressBar, Skeleton } from "../../components/ui";
import { useApp } from "../../app/appStore";
import { ROUTES } from "../../app/routes";
import { formatBytes, percent, sizeParts } from "../../lib/format";
import { api } from "../space-finder/api";
import { useSpaceFinder } from "../space-finder/store";
import type { DriveInfo } from "../space-finder/types";

function greeting(hour: number): string {
  return hour < 12 ? "Morning" : hour < 18 ? "Afternoon" : "Evening";
}

export function HomePage() {
  const { go, setOptimizeTab } = useApp();
  const [drives, setDrives] = useState<DriveInfo[] | null>(null);
  const [binBytes, setBinBytes] = useState<number | null>(null);

  useEffect(() => {
    api.drives().then(setDrives).catch(() => setDrives([]));
    api
      .recycleList()
      .then((bin) => setBinBytes(bin.summary.bytes))
      .catch(() => setBinBytes(null));
  }, []);

  const openSpace = (tab: Parameters<ReturnType<typeof useSpaceFinder.getState>["setTab"]>[0]) => {
    go("optimize");
    setOptimizeTab("space");
    useSpaceFinder.getState().setTab(tab);
  };

  return (
    <div className="flex flex-col gap-6 animate-in">
      <div>
        <h1 className="text-[28px] font-bold tracking-tight">{greeting(new Date().getHours())}, Ray</h1>
        <p className="text-[13px] text-mute">Space Finder is ready. The rest of the hub is coming one section at a time.</p>
      </div>

      <section className="flex flex-col gap-3">
        <h2 className="label-caps">Drives</h2>
        <div className="grid grid-cols-[repeat(auto-fill,minmax(260px,1fr))] gap-3">
          {drives === null &&
            [0, 1].map((i) => <Skeleton key={i} className="h-[124px] rounded-lg" />)}
          {drives?.map((drive) => {
            const used = drive.total - drive.free;
            const usedPct = percent(used, drive.total);
            const free = sizeParts(drive.free);
            return (
              <Card key={drive.root} className="gap-3">
                <div className="flex items-center gap-2">
                  <HardDrive size={16} className="text-acc" />
                  <b className="flex-1 truncate font-medium">
                    {drive.root.replace(/\\$/, "")} {drive.label}
                  </b>
                  {usedPct >= 90 && <Chip tone="warn">Nearly full</Chip>}
                </div>
                <div className="flex items-baseline gap-2">
                  <BigNumber value={free.value} unit={free.unit} size="m" />
                  <span className="text-xs text-mute">free of {formatBytes(drive.total)}</span>
                </div>
                <ProgressBar value={usedPct / 100} tone={usedPct >= 90 ? "warn" : "accent"} />
              </Card>
            );
          })}
        </div>
      </section>

      <section className="flex flex-col gap-3">
        <h2 className="label-caps">Quick actions</h2>
        <div className="grid grid-cols-[repeat(auto-fill,minmax(220px,1fr))] gap-3">
          {[
            { icon: HardDrive, title: "Scan a drive", hint: "See what's using space", run: () => openSpace("map") },
            { icon: Sparkles, title: "Quick wins", hint: "Clear caches safely", run: () => openSpace("wins") },
            {
              icon: Trash2,
              title: "Recycle Bin",
              hint: binBytes === null ? "Restore or clear it" : `${formatBytes(binBytes)} in it`,
              run: () => openSpace("bin"),
            },
            {
              icon: History,
              title: "Undo history",
              hint: "Every change, with Undo",
              run: () => {
                go("optimize");
                setOptimizeTab("history");
              },
            },
          ].map(({ icon: Icon, title, hint, run }) => (
            <button key={title} type="button" onClick={run} className="group flex items-center gap-3 rounded-lg border border-line bg-card p-4 text-left hover:border-acc">
              <span className="grid size-10 place-items-center rounded-lg bg-soft text-acc">
                <Icon size={18} />
              </span>
              <span className="min-w-0 flex-1">
                <b className="block font-medium">{title}</b>
                <small className="text-xs text-mute">{hint}</small>
              </span>
              <ArrowRight size={16} className="text-faint group-hover:text-acc" />
            </button>
          ))}
        </div>
      </section>

      <section className="flex flex-col gap-3">
        <h2 className="label-caps">Coming next</h2>
        <div className="flex flex-wrap gap-2">
          {ROUTES.filter((r) => !r.ready).map((r) => (
            <Button key={r.id} look="secondary" size="s" icon={<r.icon size={14} />} onClick={() => go(r.id)}>
              {r.label}
            </Button>
          ))}
        </div>
      </section>
    </div>
  );
}
