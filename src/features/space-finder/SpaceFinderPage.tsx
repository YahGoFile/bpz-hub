import { useEffect } from "react";
import { HardDrive, Info, Play, RefreshCw, Square } from "lucide-react";
import { BigNumber, Button, Card, Chip, ProgressBar, Skeleton, StateMessage, Tabs, type TabItem } from "../../components/ui";
import { formatBytes, formatDelta, plural, sizeParts, timeAgo } from "../../lib/format";
import { isPreview } from "./api";
import { useSpaceFinder, type Tab } from "./store";
import { ScanProgressCard } from "./ScanProgressCard";
import { MapView } from "./MapView";
import { BiggestFiles } from "./BiggestFiles";
import { FileTypes } from "./FileTypes";
import { QuickWins } from "./QuickWins";
import { RecycleBinView } from "./RecycleBinView";
import { Duplicates } from "./Duplicates";
import { WhatGrew } from "./WhatGrew";

const NEEDS_SCAN: Tab[] = ["map", "files", "types", "grew"];

function driveName(root: string): string {
  return root.replace(/\\$/, "");
}

export function SpaceFinderPage() {
  const s = useSpaceFinder();
  const { loadStart } = s;

  useEffect(() => {
    void loadStart();
  }, [loadStart]);

  const drive = s.drives.find((d) => d.root === s.selectedDrive);
  const scanning = s.scanState === "scanning";
  const scannedThis = s.overview !== null && s.scannedDrive === s.selectedDrive;
  const winsBytes = s.wins.filter((w) => w.rule.safety !== "info").reduce((sum, w) => sum + w.bytes, 0);
  const safeBytes = s.wins.filter((w) => w.rule.safety === "safe").reduce((sum, w) => sum + w.bytes, 0);

  const tabs: TabItem<Tab>[] = [
    { id: "map", label: "Map" },
    { id: "files", label: "Biggest files" },
    { id: "types", label: "File types" },
    { id: "wins", label: "Quick wins", ...(winsBytes > 0 ? { badge: formatBytes(winsBytes) } : {}) },
    { id: "bin", label: "Recycle Bin", ...(s.bin && s.bin.summary.bytes > 0 ? { badge: formatBytes(s.bin.summary.bytes) } : {}) },
    { id: "dupes", label: "Duplicates" },
    { id: "grew", label: "What grew" },
  ];

  return (
    <div className="flex flex-col gap-6 animate-in">
      {isPreview && (
        <div className="flex items-center gap-2.5 rounded-md bg-soft px-3.5 py-2 text-[13px] text-acc">
          <Info size={15} />
          <span>
            <b className="font-semibold">Preview with sample data.</b> <span className="text-ink">Inside Wain Hub on Windows this shows your real drives.</span>
          </span>
        </div>
      )}

      {/* Page header */}
      <header className="flex flex-wrap items-center gap-4">
        <div className="flex-1 flex flex-col gap-1 min-w-[280px]">
          <div className="flex items-center gap-3">
            <h1 className="text-[28px] font-bold tracking-tight leading-tight">Space Finder</h1>
            {scanning ? (
              <Chip tone="accent">Scanning…</Chip>
            ) : scannedThis && s.overview ? (
              <Chip tone="neutral" dot={false}>
                Scanned {timeAgo(s.overview.finishedAt, Math.floor(Date.now() / 1000))}
              </Chip>
            ) : (
              <Chip tone="accent">Not scanned yet</Chip>
            )}
          </div>
          <p className="text-[13px] text-mute">See what's filling your drives and clear it safely. Nothing is deleted without a preview.</p>
        </div>
        <div role="radiogroup" aria-label="Drive" className="flex flex-wrap gap-2">
          {s.drivesState === "loading" && <Skeleton className="h-[52px] w-[190px] rounded-md" />}
          {s.drives.map((d) => {
            const on = d.root === s.selectedDrive;
            return (
              <button
                key={d.root}
                type="button"
                role="radio"
                aria-checked={on}
                disabled={scanning}
                onClick={() => s.selectDrive(d.root)}
                className={`flex items-center gap-2.5 rounded-md border px-3 py-2 text-left transition disabled:opacity-60 ${
                  on ? "border-acc bg-soft" : "border-line bg-card hover:border-line2"
                }`}
              >
                <HardDrive size={18} className={on ? "text-acc" : "text-mute"} />
                <span className="flex flex-col leading-tight max-w-[200px]">
                  <b className="text-[13px] font-semibold truncate">
                    {driveName(d.root)} {d.label && <span className="font-normal text-mute">{d.label}</span>}
                  </b>
                  <small className="font-mono text-[11px] text-mute">
                    {formatBytes(d.total - d.free)} / {formatBytes(d.total)}
                  </small>
                </span>
              </button>
            );
          })}
        </div>
        {scanning ? (
          <Button look="secondary" icon={<Square size={14} />} onClick={() => void s.cancelScan()}>
            Stop
          </Button>
        ) : (
          <Button look="primary" icon={scannedThis ? <RefreshCw size={16} /> : <Play size={16} />} onClick={() => void s.startScan()} disabled={s.drivesState !== "done"}>
            {scannedThis ? "Scan again" : `Scan ${driveName(s.selectedDrive)}`}
          </Button>
        )}
      </header>

      {s.drivesState === "error" && (
        <StateMessage
          kind="error"
          icon={<HardDrive size={24} />}
          title="Couldn't list your drives"
          body="Windows didn't answer when we asked for your drives. Try again in a moment."
          actions={<Button onClick={() => void s.loadStart()}>Try again</Button>}
          {...(s.drivesError ? { details: s.drivesError } : {})}
        />
      )}

      {/* Summary cards */}
      <div className="grid gap-4 grid-cols-[repeat(auto-fit,minmax(250px,1fr))]">
        <Card className="gap-3">
          <div className="flex items-center gap-2.5">
            <span className="label-caps flex-1">
              {driveName(s.selectedDrive)} {drive ? `· ${drive.kind === "hdd" ? "Hard drive" : drive.kind === "ssd" ? "SSD" : "Drive"}` : ""}
            </span>
            <HardDrive size={16} className="text-mute" />
          </div>
          {drive ? (
            <>
              <BigNumber {...sizeParts(drive.total - drive.free)} />
              <p className="text-[13px] text-mute">
                used · {formatBytes(drive.free)} free of {formatBytes(drive.total)}
              </p>
              <ProgressBar value={(drive.total - drive.free) / drive.total} tone={drive.free / drive.total < 0.1 ? "bad" : drive.free / drive.total < 0.2 ? "warn" : "accent"} />
            </>
          ) : (
            <>
              <Skeleton className="h-10 w-32" />
              <Skeleton className="h-2.5 w-44" />
            </>
          )}
        </Card>

        <Card highlighted className="gap-3">
          <span className="label-caps !text-hi-mute">Quick wins</span>
          {s.winsState === "loading" || s.winsState === "idle" ? (
            <>
              <Skeleton className="h-10 w-28 !bg-hi-ink/20" />
              <Skeleton className="h-2.5 w-44 !bg-hi-ink/20" />
            </>
          ) : winsBytes > 0 ? (
            <>
              <div className="flex items-baseline">
                <span className="num text-[44px]">{sizeParts(winsBytes).value}</span>
                <span className="unit !text-hi-mute">{sizeParts(winsBytes).unit}</span>
              </div>
              <p className="text-[13px] text-hi-mute">
                {formatBytes(safeBytes)} is safe to clear now. Undo for 24 hours.
              </p>
              <Button look="onHighlight" size="s" className="self-start" onClick={() => s.setTab("wins")}>
                Review
              </Button>
            </>
          ) : (
            <p className="text-[15px] font-medium mt-2">Nothing worth cleaning right now.</p>
          )}
        </Card>

        <Card className="gap-3">
          <span className="label-caps">Recycle Bin</span>
          {s.bin ? (
            <>
              <BigNumber {...sizeParts(s.bin.summary.bytes)} />
              <p className="text-[13px] text-mute">
                {s.bin.summary.items === 0
                  ? "Empty. Nice."
                  : s.bin.summary.olderThan30DaysBytes > 0
                    ? `${plural(s.bin.summary.items, "item")} · ${formatBytes(s.bin.summary.olderThan30DaysBytes)} deleted over a month ago`
                    : s.bin.summary.items === 1 ? "1 item, deleted in the last month" : `${plural(s.bin.summary.items, "item")}, all deleted in the last month`}
              </p>
              <Button size="s" className="self-start" onClick={() => s.setTab("bin")}>
                Open
              </Button>
            </>
          ) : s.binState === "error" ? (
            <p className="text-[13px] text-mute">Couldn't read the Recycle Bin.</p>
          ) : (
            <>
              <Skeleton className="h-10 w-28" />
              <Skeleton className="h-2.5 w-40" />
            </>
          )}
        </Card>

        <Card className="gap-3">
          <span className="label-caps">Since last scan</span>
          {scannedThis && s.overview?.growth ? (
            <>
              <BigNumber value={formatDelta(s.overview.growth.totalDelta).split(" ")[0] ?? ""} unit={formatDelta(s.overview.growth.totalDelta).split(" ")[1] ?? ""} />
              <p className="text-[13px] text-mute truncate">
                {s.overview.growth.changes[0]
                  ? `Biggest: ${s.overview.growth.changes[0].path.split("\\").slice(-2).join("\\")} ${formatDelta(s.overview.growth.changes[0].delta)}`
                  : "Nothing changed much."}
              </p>
              <Button size="s" className="self-start" onClick={() => s.setTab("grew")}>
                See what grew
              </Button>
            </>
          ) : (
            <p className="text-[13px] text-mute mt-1">
              {scannedThis
                ? `First scan of ${driveName(s.selectedDrive)}. Next time you'll see what grew.`
                : "Scan to start tracking what grows over time."}
            </p>
          )}
        </Card>
      </div>

      <div className="flex items-center gap-3">
        <Tabs items={tabs} value={s.tab} onChange={s.setTab} />
      </div>

      <TabBody />
    </div>
  );
}

function TabBody() {
  const s = useSpaceFinder();
  const scannedThis = s.overview !== null && s.scannedDrive === s.selectedDrive;
  const name = driveName(s.selectedDrive);

  if (NEEDS_SCAN.includes(s.tab)) {
    if (s.scanState === "scanning") {
      return <ScanProgressCard />;
    }
    if (s.scanState === "error") {
      return (
        <StateMessage
          kind="error"
          icon={<HardDrive size={24} />}
          title={`Couldn't scan ${name}`}
          body="Something stopped the scan before it finished. Nothing was changed. Try again, or pick another drive."
          actions={<Button onClick={() => void s.startScan()}>Try again</Button>}
          {...(s.scanError ? { details: s.scanError } : {})}
        />
      );
    }
    if (!scannedThis) {
      return (
        <StateMessage
          kind="empty"
          icon={<HardDrive size={24} />}
          title={`Scan ${name} to see what's using space`}
          body="Takes under a minute on an SSD. Nothing is changed while it looks. Quick wins and the Recycle Bin already work without a scan."
          actions={
            <Button look="primary" icon={<Play size={16} />} onClick={() => void s.startScan()}>
              Scan {name}
            </Button>
          }
        />
      );
    }
  }

  switch (s.tab) {
    case "map":
      return <MapView />;
    case "files":
      return <BiggestFiles />;
    case "types":
      return <FileTypes />;
    case "wins":
      return <QuickWins />;
    case "bin":
      return <RecycleBinView />;
    case "dupes":
      return <Duplicates />;
    case "grew":
      return <WhatGrew />;
  }
}
