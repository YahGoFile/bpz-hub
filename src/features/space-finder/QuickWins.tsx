import { useEffect, useMemo, useState } from "react";
import { ChevronDown, ShieldCheck, Sparkles, Undo2, Wrench } from "lucide-react";
import { Button, Card, Checkbox, Chip, Dialog, Skeleton, StateMessage } from "../../components/ui";
import { toast } from "../../components/toasts";
import { formatBytes, formatCount } from "../../lib/format";
import { api } from "./api";
import { useSpaceFinder } from "./store";
import type { CleanOutcome, Finding } from "./types";

function summaryFor(outcome: CleanOutcome): { bytes: number; batches: string[]; notes: string[] } {
  const reports = [outcome.report, ...(outcome.adminReport ? [outcome.adminReport] : [])];
  const bytes = reports.reduce((s, r) => s + r.cleanedBytes, 0);
  const batches = reports.flatMap((r) => r.batches.map((b) => b.id));
  const notes: string[] = [];
  const inUse = reports.reduce((s, r) => s + r.inUseBytes, 0);
  const apps = [...new Set(reports.flatMap((r) => r.inUseApps))];
  if (inUse > 0) {
    notes.push(`${formatBytes(inUse)} was in use${apps.length ? ` by ${apps.join(" and ")}` : ""}. Close ${apps.length ? "it" : "those apps"} and clean again to clear the rest.`);
  }
  if (outcome.adminError) {
    notes.push(outcome.adminError);
  } else if (outcome.report.needsAdmin.length > 0 && !outcome.adminReport) {
    notes.push(`Skipped (needs admin): ${outcome.report.needsAdmin.join(", ")}.`);
  }
  return { bytes, batches, notes };
}

export function QuickWins() {
  const { wins, winsState, winsError, loadWins, status } = useSpaceFinder();
  const [picked, setPicked] = useState<Set<string>>(new Set());
  const [open, setOpen] = useState<Set<string>>(new Set());
  const [confirming, setConfirming] = useState(false);
  const [busy, setBusy] = useState(false);

  // Safe items start ticked; "review" items are the user's call.
  useEffect(() => {
    // Admin ones too are left to the user, so a normal clean never pops up a Windows prompt.
    setPicked(new Set(wins.filter((w) => w.rule.safety === "safe" && !w.rule.admin).map((w) => w.rule.id)));
  }, [wins]);

  const groups = useMemo(() => {
    const map = new Map<string, Finding[]>();
    for (const finding of wins) {
      const list = map.get(finding.rule.group) ?? [];
      list.push(finding);
      map.set(finding.rule.group, list);
    }
    const cleanable = (list: Finding[]) => sum(list.filter((f) => f.rule.safety !== "info"));
    return [...map.entries()].sort((a, b) => cleanable(b[1]) - cleanable(a[1]));
  }, [wins]);

  if (winsState === "loading" || winsState === "idle") {
    return (
      <Card className="gap-3">
        {Array.from({ length: 6 }, (_, i) => (
          <div key={i} className="flex items-center gap-4 py-2">
            <Skeleton className="size-4" />
            <div className="flex-1 flex flex-col gap-2">
              <Skeleton className="h-3 w-56" />
              <Skeleton className="h-2.5 w-96" />
            </div>
            <Skeleton className="h-5 w-16" />
          </div>
        ))}
      </Card>
    );
  }
  if (winsState === "error") {
    return (
      <StateMessage
        kind="error"
        icon={<Sparkles size={24} />}
        title="Couldn't check for quick wins"
        body="Something went wrong while measuring caches and temp files. Nothing was changed."
        actions={<Button onClick={() => void loadWins()}>Try again</Button>}
        {...(winsError ? { details: winsError } : {})}
      />
    );
  }
  const cleanable = wins.filter((w) => w.rule.safety !== "info");
  if (cleanable.length === 0) {
    return (
      <StateMessage
        kind="empty"
        icon={<ShieldCheck size={24} />}
        title="Nothing worth cleaning right now"
        body="Caches, temp files and leftovers are all small. We'll keep an eye on them."
        actions={<Button onClick={() => void loadWins()}>Check again</Button>}
      />
    );
  }

  const chosen = wins.filter((w) => picked.has(w.rule.id) && w.rule.safety !== "info");
  const chosenBytes = sum(chosen);
  const adminCount = chosen.filter((w) => w.rule.admin).length;

  async function runClean() {
    setBusy(true);
    try {
      const outcome = await api.clean(
        chosen.map((w) => w.rule.id),
        true,
      );
      const { bytes, batches, notes } = summaryFor(outcome);
      toast({
        tone: bytes > 0 ? "good" : "warn",
        title: bytes > 0 ? `Freed ${formatBytes(bytes)}` : "Nothing was cleaned",
        body: [bytes > 0 ? "In the restore bin for 24 hours." : "", ...notes].filter(Boolean).join(" "),
        ...(batches.length > 0
          ? {
              action: {
                label: "Undo",
                run: () => {
                  void api.restoreBatches(batches).then((report) => {
                    toast({ tone: "good", title: "Put back", body: `${formatBytes(report.restoredBytes)} restored to where it was.` });
                    void loadWins();
                  });
                },
              },
            }
          : {}),
      });
      void loadWins();
    } catch (error) {
      toast({ tone: "bad", title: "Clean-up didn't run", body: error instanceof Error ? error.message : String(error) });
    } finally {
      setBusy(false);
      setConfirming(false);
    }
  }

  return (
    <div className="flex flex-col gap-4">
      {groups.map(([group, findings]) => (
        <Card key={group} className="gap-1">
          <div className="flex items-center mb-1">
            <h3 className="flex-1 text-[15px] font-semibold">{group}</h3>
            <span className="font-mono text-xs text-mute">
              {sum(findings.filter((f) => f.rule.safety !== "info")) > 0 ? `${formatBytes(sum(findings.filter((f) => f.rule.safety !== "info")))} to clear` : "info only"}
            </span>
          </div>
          {findings.map((finding) => {
            const id = finding.rule.id;
            const info = finding.rule.safety === "info";
            const expanded = open.has(id);
            return (
              <div key={id} className="border-t border-line first-of-type:border-t-0">
                <div className="flex items-start gap-4 py-3">
                  <div className="pt-1 w-4">
                    {!info && (
                      <Checkbox
                        label={`Clean ${finding.rule.name}`}
                        checked={picked.has(id)}
                        onChange={(on) => {
                          const next = new Set(picked);
                          if (on) next.add(id);
                          else next.delete(id);
                          setPicked(next);
                        }}
                      />
                    )}
                  </div>
                  <div className="flex-1 flex flex-col gap-1">
                    <div className="flex flex-wrap items-center gap-2">
                      <b className="text-[14px] font-medium">{finding.rule.name}</b>
                      {finding.rule.safety === "safe" && <Chip tone="good">Safe</Chip>}
                      {finding.rule.safety === "review" && <Chip tone="warn">Your call</Chip>}
                      {info && <Chip dot={false}>Info only</Chip>}
                      {finding.rule.admin && <Chip tone="accent" dot={false}>Asks for admin</Chip>}
                      {finding.rule.closeFirst && <span className="text-xs text-faint">Best with {finding.rule.closeFirst} closed</span>}
                    </div>
                    <p className="text-[13px] text-mute">{finding.rule.what}</p>
                    <p className="text-xs text-faint">After: {finding.rule.after}</p>
                    {expanded && (
                      <ul className="mt-2 flex flex-col gap-1 rounded-md border border-line bg-inset p-2.5">
                        {finding.targets.map((target) => (
                          <li key={target.path} className="flex justify-between gap-3 text-xs">
                            <span className="font-mono break-all">{target.path}</span>
                            <span className="font-mono text-mute whitespace-nowrap">
                              {formatBytes(target.bytes)} · {formatCount(target.files)} files
                            </span>
                          </li>
                        ))}
                      </ul>
                    )}
                  </div>
                  <div className="flex flex-col items-end gap-1">
                    <span className="whitespace-nowrap">
                      <span className="num text-2xl">{formatBytes(finding.bytes).split(" ")[0]}</span>
                      <span className="unit !text-[13px]">{formatBytes(finding.bytes).split(" ")[1]}</span>
                    </span>
                    <button
                      type="button"
                      onClick={() => {
                        const next = new Set(open);
                        if (expanded) next.delete(id);
                        else next.add(id);
                        setOpen(next);
                      }}
                      className="flex items-center gap-1 text-xs text-mute hover:text-ink"
                      aria-expanded={expanded}
                    >
                      Where <ChevronDown size={13} className={expanded ? "rotate-180" : ""} />
                    </button>
                    {info && finding.rule.id === "windows-old" && (
                      <Button size="s" icon={<Wrench size={13} />} onClick={() => void api.openDiskCleanup()}>
                        Disk Cleanup
                      </Button>
                    )}
                  </div>
                </div>
              </div>
            );
          })}
        </Card>
      ))}

      {status && (
        <p className="text-xs text-faint">
          Never touched, whatever is ticked: {status.neverTouched.join(", ")}, FiveM's game-storage, and anything a program has open.
        </p>
      )}

      <div className="sticky bottom-4 z-20 flex items-center gap-4 rounded-lg border border-line2 bg-raised px-5 py-3 shadow-[0_12px_40px_rgba(0,0,0,.5)]">
        <div className="flex-1">
          <b className="text-[15px] font-semibold">
            {chosen.length} picked · {formatBytes(chosenBytes)}
          </b>
          <p className="text-xs text-mute">Moves to the restore bin first. Undo for 24 hours, then it's deleted for good.</p>
        </div>
        <Button look="ghost" onClick={() => setPicked(new Set())} disabled={chosen.length === 0}>
          Clear picks
        </Button>
        <Button look="primary" icon={<Sparkles size={16} />} disabled={chosen.length === 0} onClick={() => setConfirming(true)}>
          Preview clean-up
        </Button>
      </div>

      <Dialog
        open={confirming}
        wide
        onClose={() => setConfirming(false)}
        icon={<Sparkles size={18} />}
        title={`Free ${formatBytes(chosenBytes)}?`}
        description="Here's exactly what goes. It's moved to the restore bin, so Undo puts everything back for the next 24 hours."
        footer={
          <>
            <span className="flex items-center gap-1.5 text-xs text-faint">
              <Undo2 size={13} /> Undo for 24 hours
            </span>
            <i className="flex-1" />
            <Button look="ghost" onClick={() => setConfirming(false)}>
              Cancel
            </Button>
            <Button look="primary" disabled={busy} onClick={() => void runClean()}>
              {busy ? "Cleaning…" : `Clean ${formatBytes(chosenBytes)}`}
            </Button>
          </>
        }
      >
        <ul className="flex flex-col gap-2">
          {chosen.map((finding) => (
            <li key={finding.rule.id} className="rounded-md border border-line bg-inset px-3 py-2.5">
              <div className="flex justify-between gap-3 text-[13px]">
                <b className="font-medium">{finding.rule.name}</b>
                <span className="font-mono text-xs text-mute">{formatBytes(finding.bytes)}</span>
              </div>
              {finding.targets.map((target) => (
                <div key={target.path} className="font-mono text-[11px] text-mute break-all">
                  {target.path}
                </div>
              ))}
            </li>
          ))}
        </ul>
        {adminCount > 0 && !status?.elevated && (
          <p className="rounded-md bg-soft px-3 py-2 text-[13px] text-acc">
            Windows will ask for admin permission for {adminCount} of these. Only that part runs as admin.
          </p>
        )}
      </Dialog>
    </div>
  );
}

function sum(findings: Finding[]): number {
  return findings.reduce((total, f) => total + f.bytes, 0);
}
