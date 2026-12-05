import { Map as MapIcon, TrendingUp } from "lucide-react";
import { Button, Card, StateMessage } from "../../components/ui";
import { formatBytes, formatDate, formatDelta, percent } from "../../lib/format";
import { useSpaceFinder } from "./store";

export function WhatGrew() {
  const { overview, openPath, selectedDrive } = useSpaceFinder();
  const growth = overview?.growth;
  if (!growth) {
    return (
      <StateMessage
        kind="empty"
        icon={<TrendingUp size={24} />}
        title={`This is the first scan of ${selectedDrive.replace(/\\$/, "")}`}
        body="Every scan is remembered (just folder sizes, nothing else). Scan again in a few days to see exactly which folders grew."
      />
    );
  }
  const biggest = Math.max(1, ...growth.changes.map((c) => Math.abs(c.delta)));

  return (
    <Card className="gap-2">
      <div className="flex items-center">
        <h3 className="flex-1 text-[15px] font-semibold">
          {growth.totalDelta >= 0 ? `${formatBytes(growth.totalDelta)} more used` : `${formatBytes(-growth.totalDelta)} freed`} since {formatDate(growth.since)}
        </h3>
        <span className="text-xs text-mute">Folders that changed by over 500 MB</span>
      </div>
      {growth.changes.length === 0 ? (
        <p className="py-8 text-center text-[13px] text-mute">Nothing changed much. Nice and steady.</p>
      ) : (
        <ul className="mt-1 flex flex-col">
          {growth.changes.map((change) => {
            const grew = change.delta > 0;
            return (
              <li key={change.path} className="grid grid-cols-[minmax(0,1fr)_220px_110px_80px] items-center gap-4 border-t border-line py-2.5 first:border-t-0">
                <span className="min-w-0">
                  <span className="block truncate font-mono text-xs">{change.path}</span>
                  <span className="text-xs text-mute">
                    {formatBytes(change.before)} → {formatBytes(change.after)}
                  </span>
                </span>
                <span className="h-2.5 rounded-full bg-hover overflow-hidden">
                  <span className={`block h-full rounded-full ${grew ? "bg-warn" : "bg-good"}`} style={{ width: `${percent(Math.abs(change.delta), biggest)}%` }} />
                </span>
                <span className={`text-right font-mono text-[13px] ${grew ? "text-warn" : "text-good"}`}>{formatDelta(change.delta)}</span>
                <Button look="ghost" size="s" icon={<MapIcon size={14} />} onClick={() => void openPath(change.path)}>
                  Map
                </Button>
              </li>
            );
          })}
        </ul>
      )}
    </Card>
  );
}
