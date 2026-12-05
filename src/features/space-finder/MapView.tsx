import { useState } from "react";
import { ChevronRight, ExternalLink, Folder, FolderOpen, Lock, Trash2 } from "lucide-react";
import { BigNumber, Button, Card, Chip, Dialog, ProgressBar } from "../../components/ui";
import { toast } from "../../components/toasts";
import { formatBytes, formatCount, percent, sizeParts, timeAgo } from "../../lib/format";
import { api } from "./api";
import { isProtectedPath } from "./protect";
import { useSpaceFinder } from "./store";
import { Treemap, type Block } from "./Treemap";

function childPath(parent: string, name: string): string {
  return parent.endsWith("\\") || parent.endsWith("/") ? `${parent}${name}` : `${parent}\\${name}`;
}

export function MapView() {
  const { folder, folderLoading, openFolder, overview } = useSpaceFinder();
  const [selected, setSelected] = useState<Block | null>(null);
  const [confirm, setConfirm] = useState<{ path: string; size: number } | null>(null);
  const [busy, setBusy] = useState(false);

  if (!folder || !overview) {
    return null;
  }
  const nowSecs = Math.floor(Date.now() / 1000);
  const key = (block: Block | null) =>
    !block ? null : block.kind === "folder" ? `d${block.index}` : block.kind === "file" ? `f${block.file.path}` : block.kind;

  const selectedPath =
    selected?.kind === "folder" ? childPath(folder.path, selected.name) : selected?.kind === "file" ? selected.file.path : null;

  async function sendToBin(path: string) {
    setBusy(true);
    try {
      const report = await api.trash([path]);
      if (report.moved.length > 0) {
        toast({ tone: "good", title: `Sent to the Recycle Bin`, body: `${formatBytes(report.bytes)} freed. Restore it from the Recycle Bin tab any time.` });
        void openFolder(folder?.indexPath ?? []);
        void useSpaceFinder.getState().loadBin();
      }
      for (const reason of [...report.refused, ...report.failed]) {
        toast({ tone: "warn", title: "Left alone", body: reason });
      }
    } catch (error) {
      toast({ tone: "bad", title: "Couldn't move that", body: error instanceof Error ? error.message : String(error) });
    } finally {
      setBusy(false);
      setConfirm(null);
      setSelected(null);
    }
  }

  return (
    <div className="grid gap-4 grid-cols-[minmax(0,1fr)_360px] max-[1100px]:grid-cols-1">
      <Card className="gap-3">
        <nav aria-label="Folder path" className="flex flex-wrap items-center gap-1 text-[13px]">
          {folder.trail.map((name, i) => {
            const last = i === folder.trail.length - 1;
            return (
              <span key={`${name}-${i}`} className="flex items-center gap-1">
                {i > 0 && <ChevronRight size={14} className="text-faint" />}
                <button
                  type="button"
                  disabled={last}
                  onClick={() => {
                    setSelected(null);
                    void openFolder(folder.indexPath.slice(0, i));
                  }}
                  className={`rounded px-1.5 py-0.5 ${last ? "font-semibold text-ink" : "text-mute hover:bg-hover hover:text-ink"}`}
                >
                  {name.replace(/\\$/, "")}
                </button>
              </span>
            );
          })}
          <span className="ml-auto text-xs text-faint">Click to select · double-click a folder to go in</span>
        </nav>
        <div className={`h-[520px] transition-opacity ${folderLoading ? "opacity-60" : ""}`}>
          <Treemap
            folder={folder}
            selected={key(selected)}
            onSelect={setSelected}
            onOpenFolder={(index) => {
              setSelected(null);
              void openFolder([...folder.indexPath, index]);
            }}
          />
        </div>
      </Card>

      <div className="flex flex-col gap-4">
        <Card className="gap-3">
          <div className="flex items-center gap-2.5">
            <span className="label-caps flex-1 truncate">{selected ? "Selected" : "This folder"}</span>
            {selected?.kind === "folder" && selected.denied && <Chip tone="warn">Needs admin to look inside</Chip>}
          </div>
          <div className="flex items-start gap-2">
            {selected?.kind === "file" ? <FolderOpen size={18} className="mt-1 text-acc2" /> : <Folder size={18} className="mt-1 text-acc" />}
            <h3 className="text-[15px] font-semibold break-all">{selected ? selected.name : folder.name.replace(/\\$/, "")}</h3>
          </div>
          <BigNumber {...sizeParts(selected ? selected.size : folder.size)} />
          <p className="text-[13px] text-mute">
            {selected
              ? `${percent(selected.size, folder.size).toFixed(1)}% of ${folder.name.replace(/\\$/, "")}`
              : `${formatCount(folder.files)} files in ${formatCount(folder.dirs)} folders · changed ${timeAgo(folder.newest, nowSecs)}`}
          </p>
          <div className="flex flex-wrap gap-2">
            {selected?.kind === "folder" && !selected.denied && (
              <Button look="primary" size="s" onClick={() => void openFolder([...folder.indexPath, selected.index])}>
                Open
              </Button>
            )}
            {(selectedPath ?? folder.path) && (
              <Button size="s" icon={<ExternalLink size={14} />} onClick={() => void api.reveal(selectedPath ?? folder.path)}>
                Show in Explorer
              </Button>
            )}
            {selectedPath &&
              (isProtectedPath(selectedPath) ? (
                <span className="inline-flex items-center gap-1.5 text-xs text-faint">
                  <Lock size={13} /> Windows or program files, left alone
                </span>
              ) : (
                <Button look="danger" size="s" icon={<Trash2 size={14} />} onClick={() => setConfirm({ path: selectedPath, size: selected?.size ?? 0 })}>
                  Recycle Bin
                </Button>
              ))}
          </div>
        </Card>

        <Card className="gap-2 flex-1">
          <span className="label-caps">Biggest inside</span>
          <ul className="flex flex-col">
            {folder.children.slice(0, 9).map((child) => (
              <li key={child.index}>
                <button
                  type="button"
                  onClick={() => (child.denied ? undefined : void openFolder([...folder.indexPath, child.index]))}
                  className="w-full rounded-md px-2 py-1.5 text-left hover:bg-hover flex flex-col gap-1"
                >
                  <span className="flex items-center gap-2 text-[13px]">
                    {child.denied ? <Lock size={13} className="text-faint" /> : <Folder size={13} className="text-mute" />}
                    <span className="flex-1 truncate">{child.name}</span>
                    <span className="font-mono text-xs text-mute">{formatBytes(child.size)}</span>
                  </span>
                  <ProgressBar value={child.size / Math.max(1, folder.size)} tone="steel" className="!h-1" />
                </button>
              </li>
            ))}
            {folder.children.length === 0 && <li className="px-2 py-1.5 text-[13px] text-mute">No folders inside, just files.</li>}
          </ul>
        </Card>
      </div>

      <Dialog
        open={confirm !== null}
        onClose={() => setConfirm(null)}
        icon={<Trash2 size={18} />}
        title="Send this to the Recycle Bin?"
        description="You can put it back from the Recycle Bin tab (or Windows' Recycle Bin) any time."
        footer={
          <>
            <span className="text-xs text-faint">Esc to cancel</span>
            <i className="flex-1" />
            <Button look="ghost" onClick={() => setConfirm(null)}>
              Cancel
            </Button>
            <Button look="primary" disabled={busy} onClick={() => confirm && void sendToBin(confirm.path)}>
              {busy ? "Moving…" : `Move ${formatBytes(confirm?.size ?? 0)}`}
            </Button>
          </>
        }
      >
        <div className="rounded-lg border border-line bg-inset p-3 flex justify-between gap-3 text-[13px]">
          <span className="font-mono text-xs break-all">{confirm?.path}</span>
          <span className="font-mono text-xs text-mute whitespace-nowrap">{formatBytes(confirm?.size ?? 0)}</span>
        </div>
      </Dialog>
    </div>
  );
}
