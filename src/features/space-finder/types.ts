// Mirrors the Rust types in crates/storage (serde camelCase). Keep in sync.

export type Category =
  | "video"
  | "audio"
  | "images"
  | "archives"
  | "installers"
  | "diskImages"
  | "gameData"
  | "programs"
  | "documents"
  | "code"
  | "logsAndTemp"
  | "other";

export interface DriveInfo {
  root: string;
  label: string;
  total: number;
  free: number;
  kind: "ssd" | "hdd" | "unknown";
  removable: boolean;
  fileSystem: string;
}

export interface FileEntry {
  path: string;
  size: number;
  modified: number | null;
  category: Category;
}

export interface ChildView {
  index: number;
  name: string;
  size: number;
  files: number;
  dirs: number;
  newest: number | null;
  denied: boolean;
  hasChildren: boolean;
}

export interface NodeView {
  indexPath: number[];
  name: string;
  path: string;
  size: number;
  files: number;
  dirs: number;
  newest: number | null;
  denied: boolean;
  ownSize: number;
  ownFiles: number;
  foldedSize: number;
  foldedCount: number;
  children: ChildView[];
  bigFiles: FileEntry[];
  trail: string[];
}

export interface CategoryStat {
  category: Category;
  label: string;
  bytes: number;
  files: number;
}

export interface ExtensionStat {
  extension: string;
  bytes: number;
  files: number;
}

export interface ScanStats {
  files: number;
  dirs: number;
  bytes: number;
  deniedDirs: number;
  deniedExamples: string[];
  skippedLinks: number;
  cloudOnlyBytes: number;
  elapsedMs: number;
}

export interface ScanProgress {
  files: number;
  dirs: number;
  bytes: number;
  denied: number;
  current: string;
}

export interface Change {
  path: string;
  before: number;
  after: number;
  delta: number;
}

export interface Growth {
  since: number;
  totalDelta: number;
  changes: Change[];
}

export interface ScanOverview {
  root: NodeView;
  topFiles: FileEntry[];
  oldFiles: FileEntry[];
  categories: CategoryStat[];
  extensions: ExtensionStat[];
  stats: ScanStats;
  growth: Growth | null;
  finishedAt: number;
}

export type SafetyLevel = "safe" | "review" | "info";

export interface Rule {
  id: string;
  name: string;
  group: string;
  safety: SafetyLevel;
  admin?: boolean;
  paths: string[];
  minAgeDays?: number;
  extensions?: string[];
  keepNames?: string[];
  what: string;
  after: string;
  closeFirst?: string | null;
}

export interface TargetFinding {
  path: string;
  bytes: number;
  files: number;
  items: number;
}

export interface Finding {
  rule: Rule;
  bytes: number;
  files: number;
  targets: TargetFinding[];
}

export interface BinItem {
  original: string;
  stored: string;
  bytes: number;
}

export interface Batch {
  id: string;
  label: string;
  created: number;
  items: BinItem[];
  bytes: number;
}

export interface CleanReport {
  batches: Batch[];
  cleanedBytes: number;
  cleanedItems: number;
  inUseItems: number;
  inUseBytes: number;
  inUseApps: string[];
  refused: string[];
  needsAdmin: string[];
  errors: string[];
}

export interface CleanOutcome {
  report: CleanReport;
  adminReport: CleanReport | null;
  adminError: string | null;
}

export interface RestoreReport {
  restored: number;
  restoredBytes: number;
  renamed: string[];
  failed: string[];
}

export interface RecycleItem {
  id: string;
  drive: string;
  name: string;
  originalPath: string;
  originalFolder: string;
  deletedAt: number | null;
  size: number;
  isFolder: boolean;
  category: Category;
  dataPath: string;
}

export interface BinSummary {
  items: number;
  bytes: number;
  oldest: number | null;
  olderThan30DaysBytes: number;
  olderThan30DaysItems: number;
  biggest: RecycleItem | null;
}

export interface RecycleOverview {
  items: RecycleItem[];
  summary: BinSummary;
  drives: Array<{ drive: string; bytes: number; items: number }>;
}

export interface ItemReport {
  done: number;
  bytes: number;
  renamed: string[];
  failed: string[];
}

export interface DupeFile {
  path: string;
  modified: number | null;
}

export interface DupeGroup {
  size: number;
  hash: string;
  files: DupeFile[];
  wasted: number;
}

export interface DupeProgress {
  phase: number;
  done: number;
  total: number;
}

export interface TrashReport {
  moved: string[];
  bytes: number;
  refused: string[];
  failed: string[];
}

export interface Status {
  elevated: boolean;
  neverTouched: string[];
}

export interface HistoryEntry {
  at: number;
  action: "clean" | "restore" | "trash" | "recycle-restore" | "recycle-delete" | "recycle-empty" | string;
  summary: string;
  bytes: number;
  batchIds: string[];
  undoable: boolean;
}
