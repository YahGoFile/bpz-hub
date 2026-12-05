import { useMemo, useState } from "react";
import { ExternalLink, Lock, Map as MapIcon, Trash2 } from "lucide-react";
import { Button, Card, Checkbox, Chip, Dialog, Tabs } from "../../components/ui";
import { toast } from "../../components/toasts";
import { baseName, folderOf, formatBytes, timeAgo } from "../../lib/format";
import { api } from "./api";
import { CategoryIcon } from "./categoryIcon";
import { isProtectedPath } from "./protect";
import { useSpaceFinder } from "./store";
import type { FileEntry } from "./types";

type View = "biggest" | "old";

export function BiggestFiles() {
  const { overview, openPath, loadBin } = useSpaceFinder();
  const [view, setView] = useState<View>("biggest");
  const [picked, setPicked] = useState<Set<string>>(new Set());
  const [removed, setRemoved] = useState<Set<string>>(new Set());
  const [confirming, setConfirming] = useState(false);
  const [busy, setBusy] = useState(false);
  const nowSecs = Math.floor(Date.now() / 1000);

  const rows = useMemo(() => {
    const list = view === "biggest" ? overview?.topFiles ?? [] : overview?.oldFiles ?? [];
    return list.filter((file) => !removed.has(file.path)).slice(0, 100);
  }, [overview, view, removed]);

  if (!overview) {
    return null;
  }
  const pickedFiles = rows.filter((file) => picked.has(file.path));
  const pickedBytes = pickedFiles.reduce((sum, file) => sum + file.size, 0);

  const toggle = (file: FileEntry, on: boolean) => {
    const next = new Set(picked);
    if (on) {
      next.add(file.path);
    } else {
      next.delete(file.path);
    }
    setPicked(next);
  };

  async function sendToBin() {
    setBusy(true);
    try {
      const report = await api.trash(pickedFiles.map((f) => f.path));
      setRemoved(new Set([...removed, ...report.moved]));
      setPicked(new Set());
      if (report.moved.length > 0) {
        toast({
          tone: "good",
          title: `${report.moved.length} ${report.moved.length === 1 ? "file" : "files"} sent to the Recycle Bin`,
          body: `${formatBytes(report.bytes)} freed. Changed your mind? Restore from the Recycle Bin tab.`,
        });
        void loadBin();
      }
      for (const reason of [...report.refused, ...report.failed]) {
        toast({ tone: "warn", title: "Left alone", body: reason });
      }
    } catch (error) {
      toast({ tone: "bad", title: "Couldn't move those files", body: error instanceof Error ? error.message : String(error) });
    } finally {
      setBusy(false);
      setConfirming(false);
    }
  }

  return (
    <Card className="gap-3">
      <div className="flex flex-wrap items-center gap-3">
        <Tabs
          items={[
            { id: "biggest" as View, label: "Biggest files" },
            { id: "old" as View, label: "Big and not touched in a year", badge: String(overview.oldFiles.length) },
          ]}
          value={view}
          onChange={(v) => {
            setView(v);
            setPicked(new Set());
          }}
        />
        <span className="text-xs text-mute flex-1">
          {view === "old" ? "Files over 100 MB that haven't changed in 12 months. Old backups and recordings usually hide here." : "The biggest single files on the drive."}
        </span>
        <Button look="danger" icon={<Trash2 size={15} />} disabled={pickedFiles.length === 0} onClick={() => setConfirming(true)}>
          {pickedFiles.length === 0 ? "Pick files to remove" : `Recycle ${pickedFiles.length} · ${formatBytes(pickedBytes)}`}
        </Button>
      </div>

      {rows.length === 0 ? (
        <p className="py-10 text-center text-[13px] text-mute">
          {view === "old" ? "No big files have sat untouched for a year. Nice." : "No files found."}
        </p>
      ) : (
        <div className="overflow-x-auto">
          <table className="w-full border-collapse text-[13px]">
            <thead>
              <tr className="label-caps text-left [&>th]:px-3 [&>th]:py-2 [&>th]:font-semibold">
                <th className="w-8" aria-label="Pick" />
                <th>File</th>
                <th className="text-right">Size</th>
                <th>Last changed</th>
                <th className="text-right" aria-label="Actions" />
              </tr>
            </thead>
            <tbody>
              {rows.map((file) => {
                const locked = isProtectedPath(file.path);
                return (
                  <tr key={file.path} className="border-t border-line hover:bg-hover [&>td]:px-3 [&>td]:py-2">
                    <td>
                      {locked ? (
                        <Lock size={14} className="text-faint" aria-label="Managed by Windows" />
                      ) : (
                        <Checkbox label={`Pick ${baseName(file.path)}`} checked={picked.has(file.path)} onChange={(on) => toggle(file, on)} />
                      )}
                    </td>
                    <td>
                      <div className="flex items-center gap-3">
                        <span className="size-8 shrink-0 rounded-sm bg-raised text-mute grid place-items-center">
                          <CategoryIcon category={file.category} />
                        </span>
                        <span className="flex flex-col min-w-0">
                          <b className="truncate font-medium text-[14px]">{baseName(file.path)}</b>
                          <small className="truncate font-mono text-[11px] text-mute">{folderOf(file.path)}</small>
                        </span>
                        {locked && <Chip dot={false}>Windows</Chip>}
                      </div>
                    </td>
                    <td className="text-right whitespace-nowrap">
                      <span className="num text-xl">{formatBytes(file.size).split(" ")[0]}</span>
                      <span className="unit !text-[13px]">{formatBytes(file.size).split(" ")[1]}</span>
                    </td>
                    <td className="whitespace-nowrap text-mute">{timeAgo(file.modified, nowSecs)}</td>
                    <td className="text-right whitespace-nowrap">
                      <Button look="ghost" size="s" icon={<MapIcon size={14} />} onClick={() => void openPath(file.path)}>
                        Map
                      </Button>
                      <Button look="ghost" size="s" icon={<ExternalLink size={14} />} onClick={() => void api.reveal(file.path)}>
                        Explorer
                      </Button>
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      )}

      <Dialog
        open={confirming}
        onClose={() => setConfirming(false)}
        icon={<Trash2 size={18} />}
        title={`Send ${pickedFiles.length} ${pickedFiles.length === 1 ? "file" : "files"} to the Recycle Bin?`}
        description="They stay in the Recycle Bin until you empty it, so you can still get them back."
        footer={
          <>
            <span className="text-xs text-faint">Esc to cancel</span>
            <i className="flex-1" />
            <Button look="ghost" onClick={() => setConfirming(false)}>
              Cancel
            </Button>
            <Button look="primary" disabled={busy} onClick={() => void sendToBin()}>
              {busy ? "Moving…" : `Move ${formatBytes(pickedBytes)}`}
            </Button>
          </>
        }
      >
        <ul className="flex flex-col gap-1.5 rounded-lg border border-line bg-inset p-3">
          {pickedFiles.map((file) => (
            <li key={file.path} className="flex justify-between gap-3 text-[13px]">
              <span className="truncate">{baseName(file.path)}</span>
              <span className="font-mono text-xs text-mute whitespace-nowrap">{formatBytes(file.size)}</span>
            </li>
          ))}
        </ul>
      </Dialog>
    </Card>
  );
}
