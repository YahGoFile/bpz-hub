import { useEffect, useState } from "react";
import { CheckCircle2, Flag, Play, TriangleAlert, Undo2, Wrench } from "lucide-react";
import { Button, Dialog, Skeleton } from "../../components/ui";
import { errorText } from "../../components/kit";
import { toast } from "../../components/toasts";
import { hub } from "../hub/api";
import type { Check } from "../hub/types";
import { cleanFivemCache, joinServer } from "./fivemActions";

const ICON = {
  ok: <CheckCircle2 size={18} className="text-good" />,
  warn: <TriangleAlert size={18} className="text-warn" />,
  fix: <Wrench size={18} className="text-acc" />,
};

/** Get race-ready: checks, then sets the PC up for FiveM. Undone when GTA closes. */
export function RaceReady({ open, onClose }: { open: boolean; onClose: () => void }) {
  const [checks, setChecks] = useState<Check[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [cleanCache, setCleanCache] = useState(true);
  const [phase, setPhase] = useState<"check" | "busy" | "ready">("check");
  const [done, setDone] = useState<string[]>([]);

  useEffect(() => {
    if (!open) return;
    setChecks(null);
    setError(null);
    setPhase("check");
    hub.raceCheck().then(setChecks).catch((e) => setError(errorText(e)));
  }, [open]);

  const go = async () => {
    setPhase("busy");
    const lines: string[] = [];
    try {
      if (cleanCache && checks?.some((c) => c.id === "cache" && c.status === "fix")) {
        const bytes = await cleanFivemCache();
        if (bytes > 0) lines.push("FiveM cache cleared (Undo for 24 h)");
      }
      const session = await hub.raceGo();
      if (session.previousPlan) lines.push("Power plan switched");
      session.closed.forEach(([name]) => lines.push(`${name} closed`));
      if (session.smartMixWas === false) lines.push("Smart Mix on");
      setDone(lines);
      setPhase("ready");
    } catch (e) {
      toast({ tone: "bad", title: "Couldn't finish getting ready", body: errorText(e) });
      setPhase("check");
    }
  };

  return (
    <Dialog
      open={open}
      title={phase === "ready" ? "You're race-ready" : "Get race-ready"}
      description={phase === "ready" ? "Everything goes back automatically when GTA closes." : "Checks your PC for FiveM, then sets it up. Nothing changes until you press Get ready."}
      icon={<Flag size={18} />}
      onClose={onClose}
      footer={
        phase === "ready" ? (
          <>
            <Button
              look="ghost"
              icon={<Undo2 size={16} />}
              onClick={async () => {
                const undone = await hub.raceUndo();
                toast({ tone: "good", title: "PC set back", body: undone.join(", ") || undefined });
                onClose();
              }}
            >
              Undo
            </Button>
            <span className="flex-1" />
            <Button
              look="primary"
              icon={<Play size={16} />}
              onClick={() => {
                void joinServer();
                onClose();
              }}
            >
              Join server
            </Button>
          </>
        ) : (
          <>
            <span className="flex-1" />
            <Button look="ghost" onClick={onClose}>
              Cancel
            </Button>
            <Button look="primary" icon={<Flag size={16} />} disabled={!checks || phase === "busy"} onClick={() => void go()}>
              {phase === "busy" ? "Getting ready…" : "Get ready"}
            </Button>
          </>
        )
      }
    >
      {phase === "ready" ? (
        <ul className="flex flex-col gap-2">
          {(done.length ? done : ["Already set up. Nothing needed changing."]).map((l) => (
            <li key={l} className="flex items-center gap-2.5 text-[13px]">
              <CheckCircle2 size={16} className="text-good" />
              {l}
            </li>
          ))}
        </ul>
      ) : error ? (
        <p className="text-[13px] text-bad">{error}</p>
      ) : !checks ? (
        <div className="flex flex-col gap-2">
          {[0, 1, 2, 3, 4].map((i) => (
            <Skeleton key={i} className="h-12 rounded-md" />
          ))}
        </div>
      ) : (
        <ul className="flex flex-col gap-1">
          {checks.map((c) => (
            <li key={c.id} className="flex items-start gap-3 rounded-md px-1 py-2">
              <span className="mt-0.5">{ICON[c.status]}</span>
              <span className="flex-1">
                <b className="block text-[14px] font-medium">{c.label}</b>
                <small className="text-xs text-mute">{c.detail}</small>
              </span>
              {c.id === "cache" && c.status === "fix" && (
                <label className="flex items-center gap-2 text-xs text-mute">
                  <input type="checkbox" checked={cleanCache} onChange={(e) => setCleanCache(e.target.checked)} className="accent-[var(--acc)]" />
                  Clear it
                </label>
              )}
            </li>
          ))}
        </ul>
      )}
    </Dialog>
  );
}
