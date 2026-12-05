import { useMemo, useState } from "react";
import { CalendarClock, RotateCcw, Search, Trash2 } from "lucide-react";
import { BigNumber, Button, Card, Checkbox, Chip, Dialog, Skeleton, StateMessage } from "../../components/ui";
import { toast } from "../../components/toasts";
import { formatBytes, formatDate, plural, sizeParts, timeAgo } from "../../lib/format";
import { api } from "./api";
import { CategoryIcon } from "./categoryIcon";
import { filterBin, type BinFilter, type BinSort } from "./recycleFilter";
import { useSpaceFinder } from "./store";
import type { RecycleItem } from "./types";

type Confirm = { kind: "delete"; items: RecycleItem[] } | { kind: "empty" } | null;

const FILTERS: Array<{ id: BinFilter; label: string }> = [
  { id: "all", label: "All" },
  { id: "old", label: "Over a month old" },
  { id: "big", label: "Over 1 GB" },
  { id: "folders", label: "Folders" },
];

export function RecycleBinView() {
  const { bin, binState, binError, loadBin } = useSpaceFinder();
  const [query, setQuery] = useState("");
  const [filter, setFilter] = useState<BinFilter>("all");
  const [sort, setSort] = useState<BinSort>("newest");
  const [picked, setPicked] = useState<Set<string>>(new Set());
  const [confirm, setConfirm] = useState<Confirm>(null);
  const [busy, setBusy] = useState(false);
  const nowSecs = Math.floor(Date.now() / 1000);

  const shown = useMemo(() => filterBin(bin?.items ?? [], { query, filter, sort, now: nowSecs }), [bin, query, filter, sort, nowSecs]);

  if (binState === "loading" && !bin) {
    return (
      <Card className="gap-3">
        {Array.from({ length: 7 }, (_, i) => (
          <div key={i} className="flex items-center gap-4 py-1.5">
            <Skeleton className="size-4" />
            <Skeleton className="size-8 rounded-sm" />
            <div className="flex-1 flex flex-col gap-2">
              <Skeleton className="h-3 w-60" />
              <Skeleton className="h-2.5 w-80" />
            </div>
            <Skeleton className="h-4 w-20" />
          </div>
        ))}
      </Card>
    );
  }
  if (binState === "error" || !bin) {
    return (
      <StateMessage
        kind="error"
        icon={<Trash2 size={24} />}
        title="Couldn't read the Recycle Bin"
        body="Windows didn't let us look inside it just now. Try again in a moment."
        actions={<Button onClick={() => void loadBin()}>Try again</Button>}
        {...(binError ? { details: binError } : {})}
      />
    );
  }
  if (bin.items.length === 0) {
    return (
      <StateMessage
        kind="empty"
        icon={<Trash2 size={24} />}
        title="Your Recycle Bin is empty"
        body="Anything you delete in Windows, or send here from Space Finder, shows up here first, so you can get it back."
      />
    );
  }

  const pickedItems = shown.filter((item) => picked.has(item.id));
  const pickedBytes = pickedItems.reduce((s, i) => s + i.size, 0);
  const allPicked = shown.length > 0 && shown.every((item) => picked.has(item.id));
  const oldItems = filterBin(bin.items, { query: "", filter: "old", sort: "biggest", now: nowSecs });

  const after = async (title: string, run: () => Promise<{ done: number; bytes: number; failed: string[]; renamed: string[] }>) => {
    setBusy(true);
    try {
      const report = await run();
      setPicked(new Set());
      toast({
        tone: report.failed.length ? "warn" : "good",
        title: `${title} ${report.done} ${report.done === 1 ? "item" : "items"}`,
        body: [
          report.bytes ? formatBytes(report.bytes) : "",
          report.renamed.length ? `${report.renamed.length} came back as "(restored)" because a newer copy was already there.` : "",
          report.failed.length ? `${report.failed.length} couldn't be done: ${report.failed[0]}` : "",
        ]
          .filter(Boolean)
          .join(" · "),
      });
    } catch (error) {
      toast({ tone: "bad", title: "That didn't work", body: error instanceof Error ? error.message : String(error) });
    } finally {
      setBusy(false);
      setConfirm(null);
      void loadBin();
    }
  };

  return (
    <div className="flex flex-col gap-4">
      <div className="grid gap-4 grid-cols-[repeat(auto-fit,minmax(220px,1fr))]">
        <Card className="gap-2">
          <span className="label-caps">In the Recycle Bin</span>
          <BigNumber {...sizeParts(bin.summary.bytes)} />
          <p className="text-[13px] text-mute">
            {plural(bin.summary.items, "item")}{bin.drives.length > 1 ? ` on ${bin.drives.map((d) => d.drive).join(" and ")}` : ""}
          </p>
        </Card>
        <Card highlighted className="gap-2">
          <span className="label-caps !text-hi-mute">Deleted over a month ago</span>
          <div className="flex items-baseline">
            <span className="num text-[44px]">{sizeParts(bin.summary.olderThan30DaysBytes).value}</span>
            <span className="unit !text-hi-mute">{sizeParts(bin.summary.olderThan30DaysBytes).unit}</span>
          </div>
          <p className="text-[13px] text-hi-mute">{plural(bin.summary.olderThan30DaysItems, "item")} you probably won't miss.</p>
          <Button look="onHighlight" size="s" className="self-start" disabled={oldItems.length === 0} onClick={() => setConfirm({ kind: "delete", items: oldItems })}>
            Clear these
          </Button>
        </Card>
        <Card className="gap-2">
          <span className="label-caps">Biggest item</span>
          {bin.summary.biggest ? (
            <>
              <BigNumber {...sizeParts(bin.summary.biggest.size)} />
              <p className="text-[13px] text-mute truncate">{bin.summary.biggest.name}</p>
            </>
          ) : (
            <p className="text-[13px] text-mute">None</p>
          )}
        </Card>
        <Card className="gap-2">
          <span className="label-caps">Oldest</span>
          <div className="flex items-center gap-2 mt-1">
            <CalendarClock size={18} className="text-mute" />
            <b className="text-[15px] font-semibold">{bin.summary.oldest ? timeAgo(bin.summary.oldest, nowSecs) : "Unknown"}</b>
          </div>
          <p className="text-[13px] text-mute">{bin.summary.oldest ? `Deleted ${formatDate(bin.summary.oldest)}` : ""}</p>
        </Card>
      </div>

      <Card className="gap-3">
        <div className="flex flex-wrap items-center gap-3">
          <label className="flex items-center gap-2 h-9 w-[280px] rounded-md border border-line bg-inset px-3 text-mute focus-within:border-acc">
            <Search size={15} />
            <input
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder="Search names and folders"
              aria-label="Search the Recycle Bin"
              className="flex-1 bg-transparent text-[13px] text-ink outline-none placeholder:text-faint"
            />
          </label>
          <div className="flex gap-1.5">
            {FILTERS.map((f) => (
              <button
                key={f.id}
                type="button"
                aria-pressed={filter === f.id}
                onClick={() => setFilter(f.id)}
                className={`rounded-full px-3 py-1 text-xs border ${filter === f.id ? "border-acc bg-soft text-acc" : "border-line text-mute hover:text-ink"}`}
              >
                {f.label}
              </button>
            ))}
          </div>
          <label className="flex items-center gap-2 text-xs text-mute ml-auto">
            Sort
            <select
              value={sort}
              onChange={(e) => setSort(e.target.value as BinSort)}
              className="h-8 rounded-md border border-line bg-raised px-2 text-[13px] text-ink"
            >
              <option value="newest">Newest deleted</option>
              <option value="oldest">Oldest deleted</option>
              <option value="biggest">Biggest</option>
              <option value="name">Name</option>
            </select>
          </label>
        </div>

        <div className="overflow-x-auto max-h-[460px] overflow-y-auto scroll-thin">
          <table className="w-full border-collapse text-[13px]">
            <thead className="sticky top-0 bg-card z-10">
              <tr className="label-caps text-left [&>th]:px-3 [&>th]:py-2 [&>th]:font-semibold">
                <th className="w-8">
                  <Checkbox
                    label="Pick everything shown"
                    checked={allPicked}
                    onChange={(on) => setPicked(on ? new Set(shown.map((i) => i.id)) : new Set())}
                  />
                </th>
                <th>Name</th>
                <th>Came from</th>
                <th>Deleted</th>
                <th className="text-right">Size</th>
              </tr>
            </thead>
            <tbody>
              {shown.map((item) => (
                <tr key={item.id} className="border-t border-line hover:bg-hover [&>td]:px-3 [&>td]:py-2">
                  <td>
                    <Checkbox
                      label={`Pick ${item.name}`}
                      checked={picked.has(item.id)}
                      onChange={(on) => {
                        const next = new Set(picked);
                        if (on) next.add(item.id);
                        else next.delete(item.id);
                        setPicked(next);
                      }}
                    />
                  </td>
                  <td>
                    <div className="flex items-center gap-3">
                      <span className="size-8 shrink-0 rounded-sm bg-raised text-mute grid place-items-center">
                        <CategoryIcon category={item.category} folder={item.isFolder} />
                      </span>
                      <b className="truncate font-medium">{item.name}</b>
                      {item.isFolder && <Chip dot={false}>Folder</Chip>}
                    </div>
                  </td>
                  <td className="max-w-[320px] truncate font-mono text-xs text-mute" title={item.originalFolder}>
                    {item.originalFolder}
                  </td>
                  <td className="whitespace-nowrap text-mute" title={formatDate(item.deletedAt)}>
                    {timeAgo(item.deletedAt, nowSecs)}
                  </td>
                  <td className="text-right font-mono text-xs whitespace-nowrap">{formatBytes(item.size)}</td>
                </tr>
              ))}
              {shown.length === 0 && (
                <tr>
                  <td colSpan={5} className="py-10 text-center text-mute">
                    Nothing matches. Try another search or filter.
                  </td>
                </tr>
              )}
            </tbody>
          </table>
        </div>

        <div className="flex flex-wrap items-center gap-2 border-t border-line pt-3">
          <span className="text-[13px] text-mute flex-1">
            {pickedItems.length > 0 ? `${pickedItems.length} picked · ${formatBytes(pickedBytes)}` : "Pick items to restore them or delete them for good."}
          </span>
          <Button look="ghost" icon={<Trash2 size={14} />} onClick={() => setConfirm({ kind: "empty" })}>
            Empty Recycle Bin
          </Button>
          <Button look="danger" icon={<Trash2 size={15} />} disabled={pickedItems.length === 0 || busy} onClick={() => setConfirm({ kind: "delete", items: pickedItems })}>
            Delete for good
          </Button>
          <Button
            look="primary"
            icon={<RotateCcw size={15} />}
            disabled={pickedItems.length === 0 || busy}
            onClick={() => void after("Restored", () => api.recycleRestore(pickedItems.map((i) => i.id)))}
          >
            Restore
          </Button>
        </div>
      </Card>

      <Dialog
        open={confirm !== null}
        onClose={() => setConfirm(null)}
        icon={<Trash2 size={18} />}
        title={
          confirm?.kind === "empty"
            ? `Empty the Recycle Bin (${formatBytes(bin.summary.bytes)})?`
            : `Delete ${confirm?.items.length ?? 0} ${confirm?.items.length === 1 ? "item" : "items"} for good?`
        }
        description="This one can't be undone: once they're gone from the Recycle Bin, they're gone."
        footer={
          <>
            <span className="text-xs text-faint">Esc to cancel</span>
            <i className="flex-1" />
            <Button look="ghost" onClick={() => setConfirm(null)}>
              Cancel
            </Button>
            <Button
              look="danger"
              disabled={busy}
              onClick={() => {
                if (confirm?.kind === "empty") {
                  void after("Emptied", async () => {
                    const bytes = await api.recycleEmpty();
                    return { done: bin.summary.items, bytes, failed: [], renamed: [] };
                  });
                } else if (confirm?.kind === "delete") {
                  void after("Deleted", () => api.recycleDelete(confirm.items.map((i) => i.id)));
                }
              }}
            >
              {busy ? "Deleting…" : "Delete for good"}
            </Button>
          </>
        }
      >
        {confirm?.kind === "delete" && (
          <ul className="flex flex-col gap-1.5 rounded-lg border border-line bg-inset p-3 max-h-60 overflow-auto scroll-thin">
            {confirm.items.map((item) => (
              <li key={item.id} className="flex justify-between gap-3 text-[13px]">
                <span className="truncate">{item.name}</span>
                <span className="font-mono text-xs text-mute whitespace-nowrap">{formatBytes(item.size)}</span>
              </li>
            ))}
          </ul>
        )}
      </Dialog>
    </div>
  );
}
