import { call, channel, isTauri } from "../../lib/tauri";
import { createMockApi } from "./mock";
import type {
  CleanOutcome,
  DriveInfo,
  DupeGroup,
  DupeProgress,
  Finding,
  ItemReport,
  NodeView,
  RecycleOverview,
  RestoreReport,
  ScanOverview,
  ScanProgress,
  Status,
  TrashReport,
} from "./types";

/** Everything the Space Finder screen can ask the backend to do. */
export interface SpaceFinderApi {
  status(): Promise<Status>;
  drives(): Promise<DriveInfo[]>;
  scan(root: string, onProgress: (progress: ScanProgress) => void, threads?: number): Promise<ScanOverview>;
  cancelScan(): Promise<void>;
  folder(indexPath: number[]): Promise<NodeView>;
  locate(path: string): Promise<number[]>;
  quickWins(): Promise<Finding[]>;
  clean(ruleIds: string[], includeAdmin: boolean): Promise<CleanOutcome>;
  restoreBatches(ids: string[]): Promise<RestoreReport>;
  recycleList(): Promise<RecycleOverview>;
  recycleRestore(ids: string[]): Promise<ItemReport>;
  recycleDelete(ids: string[]): Promise<ItemReport>;
  recycleEmpty(): Promise<number>;
  findDuplicates(onProgress: (progress: DupeProgress) => void, roots?: string[], minSize?: number): Promise<DupeGroup[]>;
  cancelDuplicates(): Promise<void>;
  trash(paths: string[]): Promise<TrashReport>;
  trashDuplicates(hash: string, remove: string[]): Promise<TrashReport>;
  reveal(path: string): Promise<void>;
  openDiskCleanup(): Promise<void>;
}

const tauriApi: SpaceFinderApi = {
  status: () => call("sf_status"),
  drives: () => call("sf_drives"),
  scan: (root, onProgress, threads) => call("sf_scan", { root, threads: threads ?? null, onProgress: channel(onProgress) }),
  cancelScan: () => call("sf_cancel_scan"),
  folder: (indexPath) => call("sf_folder", { indexPath }),
  locate: (path) => call("sf_locate", { path }),
  quickWins: () => call("sf_quick_wins"),
  clean: (ruleIds, includeAdmin) => call("sf_clean", { ruleIds, includeAdmin }),
  restoreBatches: (ids) => call("sf_restore_batches", { ids }),
  recycleList: () => call("sf_recycle_list"),
  recycleRestore: (ids) => call("sf_recycle_restore", { ids }),
  recycleDelete: (ids) => call("sf_recycle_delete", { ids }),
  recycleEmpty: () => call("sf_recycle_empty"),
  findDuplicates: (onProgress, roots, minSize) =>
    call("sf_find_duplicates", { roots: roots ?? null, minSize: minSize ?? null, onProgress: channel(onProgress) }),
  cancelDuplicates: () => call("sf_cancel_duplicates"),
  trash: (paths) => call("sf_trash", { pathsToTrash: paths }),
  trashDuplicates: (hash, remove) => call("sf_trash_duplicates", { hash, remove }),
  reveal: (path) => call("sf_reveal", { path }),
  openDiskCleanup: () => call("sf_open_disk_cleanup"),
};

/** Real backend in the app; realistic sample data in a normal browser. */
export const api: SpaceFinderApi = isTauri() ? tauriApi : createMockApi();
export const isPreview = !isTauri();
