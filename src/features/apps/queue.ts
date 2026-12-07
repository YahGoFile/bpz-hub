// Install queue: apps install one at a time (winget can't do two at once).
import { create } from "zustand";
import { toast } from "../../components/toasts";
import { errorText } from "../../components/kit";
import { hub } from "../hub/api";

export type Action = "install" | "upgrade" | "uninstall";

export interface Job {
  key: string;
  id: string;
  name: string;
  action: Action;
  status: "queued" | "running" | "done" | "error";
  percent: number;
  line: string;
  message: string;
}

interface QueueState {
  jobs: Job[];
  /** Bumped when something finished, so lists reload. */
  version: number;
  add: (items: { id: string; name: string; action: Action }[]) => void;
  clearDone: () => void;
}

let running = false;

const VERB: Record<Action, [string, string]> = {
  install: ["Installing", "Installed"],
  upgrade: ["Updating", "Updated"],
  uninstall: ["Removing", "Removed"],
};
export const verb = (a: Action, done = false) => VERB[a][done ? 1 : 0];

export const useQueue = create<QueueState>((set, get) => ({
  jobs: [],
  version: 0,
  add: (items) => {
    const active = get().jobs.filter((j) => j.status === "queued" || j.status === "running");
    const fresh = items
      .filter((i) => !active.some((j) => j.id === i.id))
      .map((i): Job => ({ ...i, key: `${i.id}-${Date.now()}-${Math.random()}`, status: "queued", percent: 0, line: "", message: "" }));
    set({ jobs: [...get().jobs, ...fresh] });
    void work();
  },
  clearDone: () => set({ jobs: get().jobs.filter((j) => j.status === "queued" || j.status === "running") }),
}));

function update(key: string, patch: Partial<Job>) {
  useQueue.setState((s) => ({ jobs: s.jobs.map((j) => (j.key === key ? { ...j, ...patch } : j)) }));
}

async function work() {
  if (running) return;
  running = true;
  const finished: Job[] = [];
  try {
    for (;;) {
      const next = useQueue.getState().jobs.find((j) => j.status === "queued");
      if (!next) break;
      update(next.key, { status: "running" });
      try {
        const message = await hub.runApp(next.action, next.id, (p) => update(next.key, p.percent >= 0 ? { percent: p.percent } : { line: p.line }));
        update(next.key, { status: "done", percent: 100, message });
        finished.push(next);
      } catch (e) {
        update(next.key, { status: "error", message: errorText(e) });
        toast({ tone: "bad", title: `${next.name} didn't ${next.action === "uninstall" ? "uninstall" : next.action === "upgrade" ? "update" : "install"}`, body: errorText(e) });
      }
      useQueue.setState((s) => ({ version: s.version + 1 }));
    }
    // One message for this batch only.
    if (finished.length === 1) toast({ tone: "good", title: `${finished[0]!.name} ${verb(finished[0]!.action, true).toLowerCase()}` });
    else if (finished.length > 1) toast({ tone: "good", title: `${finished.length} apps done` });
  } finally {
    running = false;
  }
}
