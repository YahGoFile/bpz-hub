import { useEffect, useState } from "react";
import { Square } from "lucide-react";
import { Button, Card, Skeleton } from "../../components/ui";
import { formatCount, sizeParts } from "../../lib/format";
import { useSpaceFinder } from "./store";

export function ScanProgressCard() {
  const { scanProgress, scanStartedAt, cancelScan, selectedDrive } = useSpaceFinder();
  const [nowMs, setNowMs] = useState(Date.now());
  useEffect(() => {
    const timer = window.setInterval(() => setNowMs(Date.now()), 250);
    return () => window.clearInterval(timer);
  }, []);
  const seconds = scanStartedAt ? Math.max(0, Math.floor((nowMs - scanStartedAt) / 1000)) : 0;
  const found = sizeParts(scanProgress?.bytes ?? 0);

  return (
    <div className="grid gap-4 grid-cols-[minmax(0,1fr)_360px]">
      <Card className="min-h-[520px]">
        <div className="flex items-center gap-3">
          <span className="label-caps flex-1">Scanning {selectedDrive.replace(/\\$/, "")}</span>
          <span className="font-mono text-xs text-mute">{seconds}s</span>
        </div>
        <div className="grid flex-1 grid-cols-6 grid-rows-4 gap-1.5" aria-hidden>
          {[
            "col-span-3 row-span-4",
            "col-span-2 row-span-2",
            "col-span-1 row-span-2",
            "col-span-2 row-span-1",
            "col-span-1 row-span-1",
            "col-span-1 row-span-1",
            "col-span-1 row-span-1",
          ].map((span, i) => (
            <Skeleton key={i} className={`${span} rounded-md`} />
          ))}
        </div>
      </Card>
      <Card highlighted className="gap-3 self-start">
        <span className="label-caps !text-hi-mute">Found so far</span>
        <div className="flex items-baseline">
          <span className="num text-[64px]">{found.value}</span>
          <span className="unit !text-hi-mute">{found.unit}</span>
        </div>
        <div className="grid grid-cols-2 gap-3">
          <div>
            <div className="label-caps !text-hi-mute">Files</div>
            <div className="num text-2xl">{formatCount(scanProgress?.files ?? 0)}</div>
          </div>
          <div>
            <div className="label-caps !text-hi-mute">Folders</div>
            <div className="num text-2xl">{formatCount(scanProgress?.dirs ?? 0)}</div>
          </div>
        </div>
        <p className="font-mono text-[11px] text-hi-mute truncate" title={scanProgress?.current ?? ""}>
          {scanProgress?.current || "Starting…"}
        </p>
        <p className="text-[13px]">Nothing is changed while it looks. You can keep using your PC.</p>
        <Button look="onHighlight" size="s" icon={<Square size={13} />} className="self-start" onClick={() => void cancelScan()}>
          Stop
        </Button>
      </Card>
    </div>
  );
}
