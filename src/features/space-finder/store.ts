import { create } from "zustand";
import { api } from "./api";
import type {
  DriveInfo,
  DupeGroup,
  DupeProgress,
  Finding,
  NodeView,
  RecycleOverview,
  ScanOverview,
  ScanProgress,
  Status,
} from "./types";

export type Tab = "map" | "files" | "types" | "wins" | "bin" | "dupes" | "grew";
type Load = "idle" | "loading" | "done" | "error";

interface State {
  status: Status | null;
  drives: DriveInfo[];
  drivesState: Load;
  drivesError: string | null;
  selectedDrive: string;

  scanState: "idle" | "scanning" | "done" | "error";
  scanProgress: ScanProgress | null;
  scanStartedAt: number | null;
  scanError: string | null;
  overview: ScanOverview | null;
  scannedDrive: string | null;
  folder: NodeView | null;
  folderLoading: boolean;

  tab: Tab;

  winsState: Load;
  wins: Finding[];
  winsError: string | null;

  binState: Load;
  bin: RecycleOverview | null;
  binError: string | null;

  dupesState: "idle" | "running" | "done" | "error";
  dupesProgress: DupeProgress | null;
  dupes: DupeGroup[];
  dupesError: string | null;

  loadStart: () => Promise<void>;
  selectDrive: (root: string) => void;
  startScan: () => Promise<void>;
  cancelScan: () => Promise<void>;
  openFolder: (indexPath: number[]) => Promise<void>;
  openPath: (path: string) => Promise<void>;
  setTab: (tab: Tab) => void;
  loadWins: () => Promise<void>;
  loadBin: () => Promise<void>;
  startDupes: () => Promise<void>;
  cancelDupes: () => Promise<void>;
  setDupes: (groups: DupeGroup[]) => void;
}

const message = (error: unknown) => (error instanceof Error ? error.message : String(error));

export const useSpaceFinder = create<State>((set, get) => ({
  status: null,
  drives: [],
  drivesState: "idle",
  drivesError: null,
  selectedDrive: "C:\\",

  scanState: "idle",
  scanProgress: null,
  scanStartedAt: null,
  scanError: null,
  overview: null,
  scannedDrive: null,
  folder: null,
  folderLoading: false,

  tab: "map",

  winsState: "idle",
  wins: [],
  winsError: null,

  binState: "idle",
  bin: null,
  binError: null,

  dupesState: "idle",
  dupesProgress: null,
  dupes: [],
  dupesError: null,

  async loadStart() {
    // Already loading or loaded (React runs effects twice in development).
    if (get().drivesState === "loading" || get().drivesState === "done") {
      return;
    }
    set({ drivesState: "loading", drivesError: null });
    try {
      const [drives, status] = await Promise.all([api.drives(), api.status()]);
      const system = drives.find((d) => d.root.toUpperCase().startsWith("C:")) ?? drives[0];
      set({ drives, status, drivesState: "done", selectedDrive: system?.root ?? get().selectedDrive });
    } catch (error) {
      set({ drivesState: "error", drivesError: message(error) });
    }
    // Quick wins and the Recycle Bin don't need a scan, so load them straight away.
    void get().loadWins();
    void get().loadBin();
  },

  selectDrive(root) {
    if (get().scanState === "scanning") {
      return;
    }
    set({ selectedDrive: root });
  },

  async startScan() {
    const root = get().selectedDrive;
    set({ scanState: "scanning", scanProgress: null, scanError: null, scanStartedAt: Date.now() });
    try {
      const overview = await api.scan(root, (progress) => set({ scanProgress: progress }));
      set({ overview, folder: overview.root, scannedDrive: root, scanState: "done" });
    } catch (error) {
      const text = message(error);
      // Stopping isn't an error: go back to how it was.
      if (text.includes("stopped")) {
        set({ scanState: get().overview ? "done" : "idle" });
      } else {
        set({ scanState: "error", scanError: text });
      }
    }
  },

  async cancelScan() {
    await api.cancelScan();
  },

  async openFolder(indexPath) {
    set({ folderLoading: true });
    try {
      const folder = await api.folder(indexPath);
      set({ folder, folderLoading: false });
    } catch {
      set({ folderLoading: false });
    }
  },

  async openPath(path) {
    const indexPath = await api.locate(path);
    set({ tab: "map" });
    await get().openFolder(indexPath);
  },

  setTab(tab) {
    set({ tab });
  },

  async loadWins() {
    set({ winsState: "loading", winsError: null });
    try {
      set({ wins: await api.quickWins(), winsState: "done" });
    } catch (error) {
      set({ winsState: "error", winsError: message(error) });
    }
  },

  async loadBin() {
    set({ binState: "loading", binError: null });
    try {
      set({ bin: await api.recycleList(), binState: "done" });
    } catch (error) {
      set({ binState: "error", binError: message(error) });
    }
  },

  async startDupes() {
    set({ dupesState: "running", dupesProgress: null, dupesError: null });
    try {
      const groups = await api.findDuplicates((progress) => set({ dupesProgress: progress }));
      set({ dupes: groups, dupesState: "done" });
    } catch (error) {
      const text = message(error);
      set(text.includes("stopped") ? { dupesState: "idle" } : { dupesState: "error", dupesError: text });
    }
  },

  async cancelDupes() {
    await api.cancelDuplicates();
  },

  setDupes(groups) {
    set({ dupes: groups });
  },
}));
