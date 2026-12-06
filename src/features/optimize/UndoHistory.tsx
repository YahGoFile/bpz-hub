import { useCallback, useEffect, useState } from "react";
import { History, RefreshCw, RotateCcw, Trash2, Undo2 } from "lucide-react";
import { Button, Card, Chip, Skeleton, StateMessage } from "../../components/ui";
import { toast } from "../../components/toasts";
import { formatBytes, formatDate, timeAgo } from "../../lib/format";
import { api } from "../space-finder/api";
import { useSpaceFinder } from "../space-finder/store";
import type { Batch, HistoryEntry } from "../space-finder/types";

const message = (error: unknown) => (error instanceof Error ? error.message : String(error));

export type UndoState =
  | { kind: "undo"; batchIds: string[]; expiresAt: number }
  | { kind: "recycle" }
  | { kind: "done" }
  | { kind: "none" };

/** Can this entry still be undone right now, and how? */
export function undoStateFor(entry: HistoryEntry, live: Batch[], keepSecs = 86_400): UndoState {
  if (entry.batchIds.length > 0) {
    const alive = live.filter((b) => entry.batchIds.includes(b.id));
    if (alive.length === 0) {
      return { kind: "done" };
    }
    const oldest = Math.min(...alive.map((b) => b.created));
    return { kind: "undo", batchIds: alive.map((b) => b.id), expiresAt: oldest + keepSecs };
  }
  if (entry.action === "trash") {
    return { kind: "recycle" };
  }
  return { kind: "none" };
}

function hoursLeft(expiresAt: number, now: number): string {
  const secs = Math.max(0, expiresAt - now);
  const hours = Math.floor(secs / 3600);
  return hours >= 1 ? `${hours} h left` : `${Math.max(1, Math.floor(secs / 60))} min left`;
}

export function UndoHistory({ onOpenRecycleBin }: { onOpenRecycleBin: () => void }) {
  const [state, setState] = useState<"loading" | "ready" | "error">("loading");
  const [error, setError] = useState<string | null>(null);
  const [entries, setEntries] = useState<HistoryEntry[]>([]);
  const [live, setLive] = useState<Batch[]>([]);
  const [busy, setBusy] = useState<number | null>(null);

  const load = useCallback(async () => {
    setState("loading");
    try {
      const [history, batches] = await Promise.all([api.history(100), api.restoreBinList()]);
      setEntries(history);
      setLive(batches);
      setState("ready");
    } catch (e) {
      setError(message(e));
      setState("error");
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  const undo = async (index: number, batchIds: string[]) => {
    setBusy(index);
    try {
      const report = await api.restoreBatches(batchIds);
      toast({
        tone: report.failed.length > 0 ? "warn" : "good",
        title: `Put back ${formatBytes(report.restoredBytes)}`,
        ...(report.failed.length > 0 ? { body: `${report.failed.length} item(s) couldn't be put back.` } : {}),
      });
      void useSpaceFinder.getState().loadWins();
      await load();
    } catch (e) {
      toast({ tone: "bad", title: "Couldn't undo", body: message(e) });
    } finally {
      setBusy(null);
    }
  };

  if (state === "loading") {
    return (
      <div className="flex flex-col gap-2">
        {[0, 1, 2].map((i) => (
          <Skeleton key={i} className="h-[68px] rounded-lg" />
        ))}
      </div>
    );
  }
  if (state === "error") {
    return (
      <StateMessage
        kind="error"
        icon={<History size={24} />}
        title="Couldn't load the history"
        body="The list of changes couldn't be read. Nothing was changed."
        actions={
          <Button look="primary" icon={<RefreshCw size={16} />} onClick={() => void load()}>
            Try again
          </Button>
        }
        {...(error ? { details: error } : {})}
      />
    );
  }
  if (entries.length === 0) {
    return (
      <StateMessage
        kind="empty"
        icon={<History size={24} />}
        title="Nothing changed yet"
        body="Every clean-up, removal and Recycle Bin action Wain Hub makes shows up here. Clean-ups can be undone for 24 hours."
      />
    );
  }

  const now = Math.floor(Date.now() / 1000);
  const undoable = entries.map((e) => undoStateFor(e, live)).filter((u) => u.kind === "undo").length;

  return (
    <div className="flex flex-col gap-4 animate-in">
      <div className="flex items-center gap-3">
        <p className="flex-1 text-[13px] text-mute">
          {undoable > 0 ? `${undoable} clean-up${undoable === 1 ? "" : "s"} can still be undone.` : "Everything Wain Hub changed on this PC."} Clean-ups are kept 24 hours, removed files sit in the Recycle Bin.
        </p>
        <Button look="ghost" size="s" icon={<RefreshCw size={14} />} onClick={() => void load()}>
          Refresh
        </Button>
      </div>
      <Card className="gap-0 p-0">
        <ul aria-label="Undo history">
          {entries.map((entry, i) => {
            const u = undoStateFor(entry, live);
            return (
              <li key={`${entry.at}-${i}`} className="flex items-center gap-4 border-b border-line px-5 py-3.5 last:border-b-0">
                <span className={`grid size-9 shrink-0 place-items-center rounded-lg ${u.kind === "undo" ? "bg-soft text-acc" : "bg-raised text-mute"}`}>
                  {entry.action === "restore" || entry.action === "recycle-restore" ? <RotateCcw size={16} /> : <Trash2 size={16} />}
                </span>
                <div className="min-w-0 flex-1">
                  <b className="block truncate text-[14px] font-medium">{entry.summary}</b>
                  <small className="text-xs text-faint" title={formatDate(entry.at)}>
                    {timeAgo(entry.at, now)}
                    {entry.bytes > 0 ? ` · ${formatBytes(entry.bytes)}` : ""}
                  </small>
                </div>
                {u.kind === "undo" && (
                  <>
                    <span className="font-mono text-[11px] text-faint">{hoursLeft(u.expiresAt, now)}</span>
                    <Button size="s" look="primary" icon={<Undo2 size={14} />} disabled={busy !== null} onClick={() => void undo(i, u.batchIds)}>
                      {busy === i ? "Undoing…" : "Undo"}
                    </Button>
                  </>
                )}
                {u.kind === "recycle" && (
                  <Button size="s" look="secondary" onClick={onOpenRecycleBin}>
                    In Recycle Bin
                  </Button>
                )}
                {u.kind === "done" && (
                  <Chip tone="neutral" dot={false}>
                    Undone or expired
                  </Chip>
                )}
              </li>
            );
          })}
        </ul>
      </Card>
    </div>
  );
}
