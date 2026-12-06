import { useEffect, useState } from "react";
import { Copy, ExternalLink, Search, Square, Trash2 } from "lucide-react";
import { BigNumber, Button, Card, Chip, Dialog, ProgressBar, StateMessage } from "../../components/ui";
import { toast } from "../../components/toasts";
import { baseName, folderOf, formatBytes, formatCount, sizeParts, timeAgo } from "../../lib/format";
import { api } from "./api";
import { useSpaceFinder } from "./store";
import type { DupeGroup } from "./types";

const PHASES = ["Listing your files", "Quick compare", "Checking contents"];

export function Duplicates() {
  const { dupesState, dupesProgress, dupes, dupesError, startDupes, cancelDupes, setDupes, loadBin } = useSpaceFinder();
  // For each group: which copy to keep (index). Oldest is kept by default.
  const [keep, setKeep] = useState<Record<string, number>>({});
  const [confirm, setConfirm] = useState<DupeGroup | null>(null);
  const [busy, setBusy] = useState(false);
  const nowSecs = Math.floor(Date.now() / 1000);

  useEffect(() => {
    setKeep((old) => {
      const next = { ...old };
      for (const group of dupes) {
        next[group.hash] ??= 0;
      }
      return next;
    });
  }, [dupes]);

  if (dupesState === "idle") {
    return (
      <StateMessage
        kind="empty"
        icon={<Copy size={24} />}
        title="Find files you have twice"
        body="Looks through Desktop, Documents, Downloads, Pictures, Videos and Music for files over 1 MB with exactly the same contents. Nothing is changed until you pick."
        actions={
          <Button look="primary" icon={<Search size={16} />} onClick={() => void startDupes()}>
            Find duplicates
          </Button>
        }
      />
    );
  }
  if (dupesState === "running") {
    const phase = dupesProgress?.phase ?? 0;
    const share = dupesProgress && dupesProgress.total > 0 ? dupesProgress.done / dupesProgress.total : 0;
    return (
      <Card className="max-w-[640px] gap-3">
        <span className="label-caps">Finding duplicates · step {phase + 1} of 3</span>
        <h3 className="text-lg font-semibold">{PHASES[phase] ?? "Working"}…</h3>
        <ProgressBar value={(phase + share) / 3} />
        <p className="text-[13px] text-mute">
          {dupesProgress && dupesProgress.total > 0 ? `${formatCount(dupesProgress.done)} of ${formatCount(dupesProgress.total)} files` : "Getting started"}. Only files with the same size are opened, so this is quick.
        </p>
        <Button size="s" icon={<Square size={13} />} className="self-start" onClick={() => void cancelDupes()}>
          Stop
        </Button>
      </Card>
    );
  }
  if (dupesState === "error") {
    return (
      <StateMessage
        kind="error"
        icon={<Copy size={24} />}
        title="Couldn't finish looking for duplicates"
        body="A folder couldn't be read part-way through. Nothing was changed."
        actions={<Button onClick={() => void startDupes()}>Try again</Button>}
        {...(dupesError ? { details: dupesError } : {})}
      />
    );
  }
  if (dupes.length === 0) {
    return (
      <StateMessage
        kind="empty"
        icon={<Copy size={24} />}
        title="No duplicates found"
        body="Every file over 1 MB in your main folders is one of a kind."
        actions={<Button onClick={() => void startDupes()}>Look again</Button>}
      />
    );
  }

  const wasted = dupes.reduce((s, g) => s + g.wasted, 0);
  const extras = (group: DupeGroup) => group.files.filter((_, i) => i !== (keep[group.hash] ?? 0));

  async function removeCopies(group: DupeGroup) {
    setBusy(true);
    try {
      const remove = extras(group).map((f) => f.path);
      const report = await api.trashDuplicates(group.hash, remove);
      const left = group.files.filter((f) => !report.moved.includes(f.path));
      setDupes(
        left.length > 1
          ? dupes.map((g) => (g.hash === group.hash ? { ...g, files: left, wasted: g.size * (left.length - 1) } : g))
          : dupes.filter((g) => g.hash !== group.hash),
      );
      toast({ tone: "good", title: `Removed ${report.moved.length} ${report.moved.length === 1 ? "copy" : "copies"}`, body: `${formatBytes(report.bytes)} freed. They're in the Recycle Bin if you need them.` });
      void loadBin();
    } catch (error) {
      toast({ tone: "bad", title: "Couldn't remove those copies", body: error instanceof Error ? error.message : String(error) });
    } finally {
      setBusy(false);
      setConfirm(null);
    }
  }

  return (
    <div className="flex flex-col gap-4">
      <div className="flex items-center gap-6">
        <Card highlighted className="gap-1 w-[280px]">
          <span className="label-caps !text-hi-mute">Space taken by extra copies</span>
          <div className="flex items-baseline">
            <span className="num text-[44px]">{sizeParts(wasted).value}</span>
            <span className="unit !text-hi-mute">{sizeParts(wasted).unit}</span>
          </div>
          <p className="text-[13px] text-hi-mute">{dupes.length === 1 ? "1 file you have more than once" : `${dupes.length} files you have more than once`}</p>
        </Card>
        <p className="text-[13px] text-mute max-w-[520px]">
          Pick the copy to keep in each group. The others go to the Recycle Bin. Wain Hub always keeps at least one.
        </p>
        <Button className="ml-auto" icon={<Search size={15} />} onClick={() => void startDupes()}>
          Look again
        </Button>
      </div>

      {dupes.map((group) => (
        <Card key={group.hash} className="gap-2">
          <div className="flex items-center gap-3">
            <h3 className="flex-1 truncate text-[15px] font-semibold">{baseName(group.files[keep[group.hash] ?? 0]?.path ?? "")}</h3>
            <Chip tone="warn">{group.files.length} copies</Chip>
            <span className="font-mono text-xs text-mute">{formatBytes(group.size)} each</span>
          </div>
          <ul className="flex flex-col">
            {group.files.map((file, index) => {
              const kept = (keep[group.hash] ?? 0) === index;
              return (
                <li key={file.path} className={`flex items-center gap-3 rounded-md px-2 py-2 ${kept ? "bg-good-soft" : ""}`}>
                  <input
                    type="radio"
                    name={`keep-${group.hash}`}
                    aria-label={`Keep ${file.path}`}
                    checked={kept}
                    onChange={() => setKeep({ ...keep, [group.hash]: index })}
                    className="size-4 accent-[var(--good)]"
                  />
                  <span className="flex-1 min-w-0">
                    <span className="block truncate font-mono text-xs">{folderOf(file.path)}</span>
                    <span className="text-xs text-mute">
                      {baseName(file.path)} · changed {timeAgo(file.modified, nowSecs)}
                    </span>
                  </span>
                  {kept ? <Chip tone="good">Keep</Chip> : <Chip tone="neutral" dot={false}>Remove</Chip>}
                  <button type="button" aria-label="Show in Explorer" onClick={() => void api.reveal(file.path)} className="text-faint hover:text-ink">
                    <ExternalLink size={14} />
                  </button>
                </li>
              );
            })}
          </ul>
          <div className="flex justify-end">
            <Button look="danger" size="s" icon={<Trash2 size={14} />} disabled={busy} onClick={() => setConfirm(group)}>
              Remove {group.files.length - 1} {group.files.length - 1 === 1 ? "copy" : "copies"} · {formatBytes(group.wasted)}
            </Button>
          </div>
        </Card>
      ))}

      <Dialog
        open={confirm !== null}
        onClose={() => setConfirm(null)}
        icon={<Trash2 size={18} />}
        title="Send the extra copies to the Recycle Bin?"
        description="The copy marked Keep stays where it is."
        footer={
          <>
            <span className="text-xs text-faint">Esc to cancel</span>
            <i className="flex-1" />
            <Button look="ghost" onClick={() => setConfirm(null)}>
              Cancel
            </Button>
            <Button look="primary" disabled={busy} onClick={() => confirm && void removeCopies(confirm)}>
              {busy ? "Moving…" : `Move ${formatBytes(confirm?.wasted ?? 0)}`}
            </Button>
          </>
        }
      >
        {confirm && (
          <div className="flex flex-col gap-2">
            <BigNumber {...sizeParts(confirm.wasted)} size="m" />
            <ul className="flex flex-col gap-1.5 rounded-lg border border-line bg-inset p-3">
              {extras(confirm).map((file) => (
                <li key={file.path} className="font-mono text-xs break-all">
                  {file.path}
                </li>
              ))}
            </ul>
          </div>
        )}
      </Dialog>
    </div>
  );
}
