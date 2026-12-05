// Sample backend for previewing Space Finder in a browser (no Windows needed).
// Numbers are modelled on Ray's PC: C: is a 500 GB NVMe, D: a 2 TB games SSD.
// Everything here is SAMPLE DATA and the UI says so in preview mode.

import rulesFile from "../../../crates/storage/rules/cleanup_rules.json";
import { plural } from "../../lib/format";
import type { SpaceFinderApi } from "./api";
import type {
  HistoryEntry,
  Batch,
  Category,
  CategoryStat,
  ChildView,
  DriveInfo,
  DupeGroup,
  FileEntry,
  Finding,
  NodeView,
  RecycleItem,
  Rule,
  ScanOverview,
} from "./types";

const GB = 1_000_000_000;
const MB = 1_000_000;
const DAY = 86_400;
const now = () => Math.floor(Date.now() / 1000);
const wait = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

// ---------------------------------------------------------------------------
// A tiny folder tree: [name, size in GB | children, own files]

interface Spec {
  name: string;
  gb?: number;
  children?: Spec[];
  big?: Array<[string, number, number, Category]>; // name, GB, days old, category
  denied?: boolean;
  ageDays?: number;
}

const d = (name: string, gbOrChildren: number | Spec[], extra: Partial<Spec> = {}): Spec =>
  typeof gbOrChildren === "number" ? { name, gb: gbOrChildren, ...extra } : { name, children: gbOrChildren, ...extra };

const C_TREE: Spec = d("C:\\", [
  d("Users", [
    d("Ray", [
      d("AppData", [
        d("Local", [
          d("FiveM", [
            d("FiveM.app", [
              d("data", [d("server-cache", 6.8, { ageDays: 0 }), d("game-storage", 5.2, { ageDays: 40 }), d("cache", 1.1), d("server-cache-priv", 0.4)]),
              d("mods", 1.9),
              d("crashes", 0.6),
              d("plugins", 0.3),
              d("logs", 0.2),
            ], { gb: 0.9 }),
          ]),
          d("Microsoft", 8.2),
          d("Temp", 6.3, { ageDays: 0 }),
          d("Programs", 5.9),
          d("Packages", 4.1),
          d("Spotify", 3.6),
          d("NVIDIA", [d("DXCache", 3.4), d("GLCache", 0.3)]),
          d("Google", [d("Chrome", [d("User Data", [d("Default", [d("Cache", 2.2), d("Code Cache", 0.5)], { gb: 1.4 })])])]),
          d("CrashDumps", 1.4),
          d("npm-cache", 1.3),
          d("D3DSCache", 1.2),
          d("EpicGamesLauncher", 1.1),
          d("Discord", 0.9),
        ]),
        d("Roaming", [d("discord", 2.4), d("Code", 1.1), d("Microsoft", 0.6)], { gb: 0.8 }),
        d("LocalLow", 0.7),
      ]),
      d("Videos", [
        d("Captures", [], {
          big: [
            ["Metro chase 2026-11-30.mp4", 3.9, 5, "video"],
            ["MX Bikes Club race.mp4", 3.1, 12, "video"],
            ["R6 ace clutch.mp4", 2.2, 21, "video"],
            ["FiveM - heist w boys.mp4", 2.8, 9, "video"],
          ],
          gb: 19.2,
        }),
        d("Medal", 6.4),
      ]),
      d("Downloads", [], {
        big: [
          ["Win11_24H2_English_x64.iso", 5.8, 120, "diskImages"],
          ["MXBikes_track_pack.zip", 3.2, 75, "archives"],
          ["eup_metro_pack.zip", 2.1, 64, "archives"],
          ["576.88-desktop-win10-win11-64bit.exe", 0.8, 33, "programs"],
        ],
        gb: 17.5,
      }),
      d("Documents", [d("Visual Studio 2022", 2.0), d("My Games", 1.2), d("Rockstar Games", 0.4)], { gb: 5.5 }),
      d("Pictures", 6.2),
      d("Desktop", [], { big: [["Win11_24H2_English_x64 (1).iso", 5.8, 118, "diskImages"]], gb: 1.1 }),
      d("OneDrive", 0.4),
    ]),
    d("Public", 0.2),
  ]),
  d("Program Files (x86)", [
    d("Steam", [d("steamapps", [d("common", [d("BMX Streets", 14.1), d("MX Bikes", 9.2), d("ScootX", 6.4)]), d("shadercache", 4.8), d("workshop", 3.1), d("temp", 0.4)])], { gb: 1.2 }),
  ], { gb: 2.6 }),
  d("Program Files", [d("WindowsApps", 14.9, { denied: true }), d("Rockstar Games", 3.4), d("Common Files", 3.2), d("NVIDIA Corporation", 2.1), d("Microsoft Office", 4.0)], { gb: 9.8 }),
  d("Windows", [d("WinSxS", 9.8), d("System32", 7.6), d("SoftwareDistribution", 2.6), d("Installer", 4.4), d("Temp", 0.8)], { gb: 6.4 }),
  d("$Recycle.Bin", 14.1),
  d("ProgramData", 7.4),
  d("NVIDIA", 1.9),
  d("System Volume Information", 0, { denied: true }),
], {
  big: [
    ["pagefile.sys", 19.2, 0, "programs"],
    ["hiberfil.sys", 12.7, 0, "programs"],
  ],
});

const D_TREE: Spec = d("D:\\", [
  d("SteamLibrary", [
    d("steamapps", [
      d("common", [d("Call of Duty", 148), d("Ready or Not", 93.0), d("PAYDAY 2", 82.6), d("Rainbow Six Siege", 71.4)]),
      d("workshop", 6.2),
      d("shadercache", 2.4),
    ]),
  ]),
  d("Clips", [], {
    big: [
      ["Replay 2025 season (raw).mkv", 48.2, 410, "video"],
      ["Nationals onboard.mkv", 31.7, 380, "video"],
    ],
    gb: 130,
  }),
  d("Backups", [], { big: [["PC backup 2024-03.zip", 118, 620, "archives"], ["Old laptop.vhdx", 41.5, 700, "diskImages"]], gb: 3 }),
  d("Arena Breakout Infinite", 58.7),
  d("ISOs", [], { big: [["Win10_22H2_x64.iso", 5.7, 900, "diskImages"], ["ubuntu-24.04-desktop.iso", 6.1, 540, "diskImages"]], gb: 0.4 }),
  d("Epic Games", [d("ScootX", 6.4)]),
]);

interface MockDir {
  name: string;
  size: number;
  ownSize: number;
  ownFiles: number;
  files: number;
  dirs: number;
  newest: number;
  denied: boolean;
  children: MockDir[];
  big: FileEntry[];
}

function build(spec: Spec, path: string, stamp: number): MockDir {
  const children = (spec.children ?? [])
    .map((child) => build(child, path.endsWith("\\") ? `${path}${child.name}` : `${path}\\${child.name}`, stamp))
    .sort((a, b) => b.size - a.size);
  const big: FileEntry[] = (spec.big ?? []).map(([name, gb, days, category]) => ({
    path: path.endsWith("\\") ? `${path}${name}` : `${path}\\${name}`,
    size: Math.round(gb * GB),
    modified: stamp - days * DAY,
    category,
  }));
  const ownSize = Math.round((spec.gb ?? 0) * GB) + big.reduce((s, f) => s + f.size, 0);
  const ownFiles = spec.gb ? Math.max(1, Math.round((spec.gb * 900) / (1 + spec.gb / 8))) + big.length : big.length;
  const size = ownSize + children.reduce((s, c) => s + c.size, 0);
  return {
    name: spec.name,
    size,
    ownSize,
    ownFiles,
    files: ownFiles + children.reduce((s, c) => s + c.files, 0),
    dirs: children.length + children.reduce((s, c) => s + c.dirs, 0) + (spec.gb ? Math.round(spec.gb * 40) : 0),
    newest: stamp - (spec.ageDays ?? 1) * DAY,
    denied: spec.denied ?? false,
    children,
    big: big.sort((a, b) => b.size - a.size),
  };
}

function view(root: MockDir, indexPath: number[]): NodeView {
  let node = root;
  const trail = [root.name];
  let path = root.name;
  for (const index of indexPath) {
    const next = node.children[index];
    if (!next) {
      throw new Error("Couldn't find that folder in the last scan.");
    }
    node = next;
    trail.push(node.name);
    path = path.endsWith("\\") ? `${path}${node.name}` : `${path}\\${node.name}`;
  }
  const children: ChildView[] = node.children.map((child, index) => ({
    index,
    name: child.name,
    size: child.size,
    files: child.files,
    dirs: child.dirs,
    newest: child.newest,
    denied: child.denied,
    hasChildren: child.children.length > 0 || child.ownFiles > 0,
  }));
  return {
    indexPath,
    name: node.name,
    path,
    size: node.size,
    files: node.files,
    dirs: node.dirs,
    newest: node.newest,
    denied: node.denied,
    ownSize: node.ownSize,
    ownFiles: node.ownFiles,
    foldedSize: 0,
    foldedCount: 0,
    children,
    bigFiles: node.big,
    trail,
  };
}

function allBig(node: MockDir): FileEntry[] {
  return [...node.big, ...node.children.flatMap(allBig)];
}

function locate(root: MockDir, path: string): number[] {
  const rest = path.toLowerCase().replace(root.name.toLowerCase(), "");
  const parts = rest.split("\\").filter(Boolean);
  const out: number[] = [];
  let node = root;
  for (const part of parts) {
    const index = node.children.findIndex((child) => child.name.toLowerCase() === part);
    if (index < 0) {
      break;
    }
    out.push(index);
    node = node.children[index]!;
  }
  return out;
}

const CATEGORY_SPLIT: Record<string, Array<[Category, string, number]>> = {
  "C:\\": [
    ["gameData", "Game files", 0.24],
    ["programs", "Programs", 0.22],
    ["video", "Videos", 0.13],
    ["other", "Other", 0.12],
    ["logsAndTemp", "Logs and temp files", 0.08],
    ["diskImages", "Disk images", 0.05],
    ["archives", "Zip files", 0.04],
    ["code", "Code and dev files", 0.04],
    ["images", "Pictures", 0.03],
    ["documents", "Documents", 0.02],
    ["audio", "Music and audio", 0.02],
    ["installers", "Installers", 0.01],
  ],
  "D:\\": [
    ["gameData", "Game files", 0.47],
    ["video", "Videos", 0.24],
    ["archives", "Zip files", 0.13],
    ["diskImages", "Disk images", 0.06],
    ["programs", "Programs", 0.05],
    ["other", "Other", 0.05],
  ],
};

// ---------------------------------------------------------------------------

const QUICK_WIN_BYTES: Record<string, number> = {
  "fivem-cache": 8.3 * GB,
  "windows-temp-user": 6.3 * GB,
  "steam-shader-cache": 4.8 * GB,
  "nvidia-shader-cache": 3.7 * GB,
  "old-installers": 3.1 * GB,
  "chrome-cache": 2.7 * GB,
  "windows-update-downloads": 2.6 * GB,
  "discord-cache": 2.4 * GB,
  "nvidia-installers": 1.9 * GB,
  "crash-dumps": 1.4 * GB,
  "dev-caches": 1.3 * GB,
  "directx-shader-cache": 1.2 * GB,
  "windows-temp-system": 0.8 * GB,
  "fivem-crashes": 0.6 * GB,
  "epic-webcache": 0.4 * GB,
  "steam-leftovers": 0.4 * GB,
  "fivem-logs": 0.2 * GB,
  "hibernation-file": 12.7 * GB,
  "page-file": 19.2 * GB,
};

function samplePath(template: string): string {
  return template
    .replace("{fivem}", "C:\\Users\\Ray\\AppData\\Local\\FiveM\\FiveM.app")
    .replace("{steam}", "C:\\Program Files (x86)\\Steam")
    .replace("{locallow}", "C:\\Users\\Ray\\AppData\\LocalLow")
    .replace("%LOCALAPPDATA%", "C:\\Users\\Ray\\AppData\\Local")
    .replace("%APPDATA%", "C:\\Users\\Ray\\AppData\\Roaming")
    .replace("%USERPROFILE%", "C:\\Users\\Ray")
    .replace("%TEMP%", "C:\\Users\\Ray\\AppData\\Local\\Temp")
    .replace("%windir%", "C:\\Windows")
    .replace("%SystemDrive%", "C:")
    .replace("\\*\\", "\\Default\\")
    .replace("webcache*", "webcache_4430");
}

function makeRecycle(stamp: number): RecycleItem[] {
  const rows: Array<[string, string, number, number, Category, boolean]> = [
    ["Win10_22H2_x64.iso", "C:\\Users\\Ray\\Downloads", 5.7 * GB, 41, "diskImages", false],
    ["old-metro-mods", "C:\\Users\\Ray\\AppData\\Local\\FiveM\\FiveM.app", 2.1 * GB, 63, "other", true],
    ["FiveM - first heist.mp4", "C:\\Users\\Ray\\Videos\\Captures", 1.9 * GB, 12, "video", false],
    ["target", "C:\\Users\\Ray\\Documents\\fish-macro", 1.3 * GB, 3, "other", true],
    ["MXB_beta_track.zip", "C:\\Users\\Ray\\Downloads", 940 * MB, 88, "archives", false],
    ["GTA5 graphics backup", "C:\\Users\\Ray\\Documents\\Rockstar Games", 420 * MB, 33, "other", true],
    ["DiscordSetup.exe", "C:\\Users\\Ray\\Downloads", 112 * MB, 2, "programs", false],
    ["Screenshot 2026-11-29.png", "C:\\Users\\Ray\\Pictures\\Screenshots", 4.2 * MB, 1, "images", false],
    ["Aurora rules draft.docx", "C:\\Users\\Ray\\Documents", 0.3 * MB, 6, "documents", false],
    ["Nationals onboard (copy).mkv", "D:\\Clips", 1.5 * GB, 140, "video", false],
  ];
  return rows.map(([name, folder, size, days, category, isFolder], i) => ({
    id: `${folder.slice(0, 2)}\\$Recycle.Bin\\S-1-5-21\\$I${(100000 + i).toString(36).toUpperCase()}`,
    drive: folder.slice(0, 2),
    name,
    originalPath: `${folder}\\${name}`,
    originalFolder: folder,
    deletedAt: stamp - days * DAY,
    size,
    isFolder,
    category,
    dataPath: `${folder.slice(0, 2)}\\$Recycle.Bin\\S-1-5-21\\$R${(100000 + i).toString(36).toUpperCase()}`,
  }));
}

const DUPES: DupeGroup[] = [
  {
    size: 5.8 * GB,
    hash: "a1",
    wasted: 5.8 * GB,
    files: [
      { path: "C:\\Users\\Ray\\Downloads\\Win11_24H2_English_x64.iso", modified: now() - 120 * DAY },
      { path: "C:\\Users\\Ray\\Desktop\\Win11_24H2_English_x64 (1).iso", modified: now() - 118 * DAY },
    ],
  },
  {
    size: 2.8 * GB,
    hash: "b2",
    wasted: 2.8 * GB,
    files: [
      { path: "C:\\Users\\Ray\\Videos\\Captures\\FiveM - heist w boys.mp4", modified: now() - 9 * DAY },
      { path: "C:\\Users\\Ray\\Videos\\Medal\\Clips\\heist w boys.mp4", modified: now() - 9 * DAY },
    ],
  },
  {
    size: 2.1 * GB,
    hash: "c3",
    wasted: 4.2 * GB,
    files: [
      { path: "C:\\Users\\Ray\\Downloads\\eup_metro_pack.zip", modified: now() - 64 * DAY },
      { path: "C:\\Users\\Ray\\Downloads\\eup_metro_pack (1).zip", modified: now() - 64 * DAY },
      { path: "C:\\Users\\Ray\\Desktop\\mods\\eup_metro_pack.zip", modified: now() - 60 * DAY },
    ],
  },
  {
    size: 186 * MB,
    hash: "d4",
    wasted: 186 * MB,
    files: [
      { path: "C:\\Users\\Ray\\Pictures\\wallpapers\\metro-skyline-8k.png", modified: now() - 200 * DAY },
      { path: "C:\\Users\\Ray\\Desktop\\metro-skyline-8k.png", modified: now() - 190 * DAY },
    ],
  },
];

export function createMockApi(): SpaceFinderApi {
  const stamp = now();
  const trees: Record<string, MockDir> = {
    "C:\\": build(C_TREE, "C:\\", stamp),
    "D:\\": build(D_TREE, "D:\\", stamp),
  };
  let current: MockDir = trees["C:\\"]!;
  let cancelled = false;
  let dupesCancelled = false;
  const cleaned = new Set<string>();
  const batches: Array<{ batch: Batch; ruleIds: string[] }> = [];
  const log: HistoryEntry[] = [
    { at: now() - 3 * DAY, action: "recycle-empty", summary: "Emptied the Recycle Bin", bytes: 2.1 * GB, batchIds: [], undoable: false },
  ];
  const record = (action: string, summary: string, bytes: number, batchIds: string[] = []) =>
    log.unshift({ at: now(), action, summary, bytes, batchIds, undoable: batchIds.length > 0 || action === "trash" });
  let recycle = makeRecycle(stamp);
  const rules = (rulesFile as { rules: Rule[] }).rules;

  const drives: DriveInfo[] = [
    { root: "C:\\", label: "Windows", total: 500 * GB, free: 500 * GB - trees["C:\\"]!.size - 8 * GB, kind: "ssd", removable: false, fileSystem: "NTFS" },
    { root: "D:\\", label: "Games", total: 2000 * GB, free: 2000 * GB - trees["D:\\"]!.size, kind: "ssd", removable: false, fileSystem: "NTFS" },
  ];

  return {
    async status() {
      return { elevated: false, neverTouched: ["C:\\Windows", "C:\\Program Files", "C:\\Program Files (x86)", "C:\\ProgramData"] };
    },
    async drives() {
      await wait(250);
      return drives;
    },
    async scan(root, onProgress) {
      const tree = trees[root];
      if (!tree) {
        throw new Error(`Couldn't read ${root}: the drive isn't ready.`);
      }
      cancelled = false;
      const steps = root === "D:\\" ? 26 : 20;
      const folders = ["Users\\Ray\\AppData\\Local", "Program Files (x86)\\Steam\\steamapps", "Windows\\WinSxS", "Users\\Ray\\Videos\\Captures", "ProgramData\\Microsoft", "SteamLibrary\\steamapps\\common"];
      for (let i = 1; i <= steps; i += 1) {
        await wait(140);
        if (cancelled) {
          throw new Error("The scan was stopped.");
        }
        const f = i / steps;
        onProgress({
          files: Math.round(tree.files * f),
          dirs: Math.round(tree.dirs * f),
          bytes: Math.round(tree.size * f),
          denied: i > steps / 2 ? 3 : 0,
          current: `${root}${folders[i % folders.length]}`,
        });
      }
      current = tree;
      const tops = allBig(tree).sort((a, b) => b.size - a.size);
      const categories: CategoryStat[] = (CATEGORY_SPLIT[root] ?? []).map(([category, label, share]) => ({
        category,
        label,
        bytes: Math.round(tree.size * share),
        files: Math.round(tree.files * share),
      }));
      const overview: ScanOverview = {
        root: view(tree, []),
        topFiles: tops.slice(0, 50),
        oldFiles: tops.filter((f) => (f.modified ?? stamp) < stamp - 365 * DAY),
        categories,
        extensions: [
          { extension: "rpf", bytes: tree.size * 0.14, files: 4100 },
          { extension: "mp4", bytes: tree.size * 0.11, files: 260 },
          { extension: "pak", bytes: tree.size * 0.09, files: 980 },
          { extension: "dll", bytes: tree.size * 0.06, files: 31_000 },
          { extension: "iso", bytes: tree.size * 0.04, files: 4 },
        ],
        stats: {
          files: tree.files,
          dirs: tree.dirs,
          bytes: tree.size,
          deniedDirs: 3,
          deniedExamples: [`${root}System Volume Information`, `${root}Program Files\\WindowsApps`],
          skippedLinks: 41,
          cloudOnlyBytes: root === "C:\\" ? 18.4 * GB : 0,
          elapsedMs: steps * 140,
        },
        growth:
          root === "C:\\"
            ? {
                since: stamp - 6 * DAY,
                totalDelta: 13.9 * GB,
                changes: [
                  { path: "C:\\Users\\Ray\\Videos\\Captures", before: 22.8 * GB, after: 31.2 * GB, delta: 8.4 * GB },
                  { path: "C:\\Users\\Ray\\AppData\\Local\\FiveM\\FiveM.app\\data\\server-cache", before: 3.7 * GB, after: 6.8 * GB, delta: 3.1 * GB },
                  { path: "C:\\Users\\Ray\\Downloads", before: 27.0 * GB, after: 29.4 * GB, delta: 2.4 * GB },
                  { path: "C:\\Users\\Ray\\AppData\\Local\\Temp", before: 5.2 * GB, after: 6.3 * GB, delta: 1.1 * GB },
                  { path: "C:\\Users\\Ray\\AppData\\Local\\D3DSCache", before: 2.3 * GB, after: 1.2 * GB, delta: -1.1 * GB },
                ],
              }
            : null,
        finishedAt: now(),
      };
      return overview;
    },
    async cancelScan() {
      cancelled = true;
    },
    async folder(indexPath) {
      await wait(30);
      return view(current, indexPath);
    },
    async locate(path) {
      return locate(current, path);
    },
    async quickWins() {
      await wait(700);
      const findings: Finding[] = rules
        .filter((rule) => QUICK_WIN_BYTES[rule.id] && !cleaned.has(rule.id))
        .map((rule) => {
          const bytes = QUICK_WIN_BYTES[rule.id] ?? 0;
          const targets = rule.paths.slice(0, 3).map((path, i, all) => ({
            path: samplePath(path),
            bytes: Math.round(bytes / all.length),
            files: Math.round((bytes / MB) * 0.8) + i,
            items: 12 + i * 5,
          }));
          return { rule, bytes, files: targets.reduce((s, t) => s + t.files, 0), targets };
        })
        .sort((a, b) => b.bytes - a.bytes);
      return findings;
    },
    async clean(ruleIds, includeAdmin) {
      await wait(900);
      const picked = rules.filter((r) => ruleIds.includes(r.id) && r.safety !== "info");
      const normal = picked.filter((r) => !r.admin);
      const admin = includeAdmin ? picked.filter((r) => r.admin) : [];
      const report = (list: Rule[], label: string) => {
        const id = `${now()}-${batches.length}`;
        const bytes = list.reduce((s, r) => s + (QUICK_WIN_BYTES[r.id] ?? 0) * (r.id === "discord-cache" ? 0.75 : 1), 0);
        list.forEach((r) => cleaned.add(r.id));
        const batch: Batch = { id, label, created: now(), bytes, items: [] };
        if (list.length > 0) {
          batches.push({ batch, ruleIds: list.map((r) => r.id) });
        }
        const discordOpen = list.some((r) => r.id === "discord-cache");
        return {
          batches: list.length > 0 ? [batch] : [],
          cleanedBytes: bytes,
          cleanedItems: list.length * 37,
          inUseItems: discordOpen ? 14 : 0,
          inUseBytes: discordOpen ? 0.6 * GB : 0,
          inUseApps: discordOpen ? ["Discord"] : [],
          refused: [],
          needsAdmin: includeAdmin ? [] : picked.filter((r) => r.admin).map((r) => r.name),
          errors: [],
        };
      };
      const outcome = {
        report: report(normal, "Quick wins"),
        adminReport: admin.length > 0 ? report(admin, "Quick wins (admin)") : null,
        adminError: null,
      };
      const done = [outcome.report, ...(outcome.adminReport ? [outcome.adminReport] : [])];
      record(
        "clean",
        `Quick wins: ${plural(ruleIds.length, "clean-up")}`,
        done.reduce((sum, r) => sum + r.cleanedBytes, 0),
        done.flatMap((r) => r.batches.map((b) => b.id)),
      );
      return outcome;
    },
    async restoreBatches(ids) {
      await wait(500);
      let bytes = 0;
      for (const id of ids) {
        const index = batches.findIndex((b) => b.batch.id === id);
        const entry = batches[index];
        if (entry) {
          bytes += entry.batch.bytes;
          entry.ruleIds.forEach((r) => cleaned.delete(r));
          batches.splice(index, 1);
        }
      }
      record("restore", `Undid ${plural(ids.length, "clean-up")}`, bytes);
      return { restored: ids.length * 37, restoredBytes: bytes, renamed: [], failed: [] };
    },
    async recycleList() {
      await wait(400);
      const t = now();
      const bytes = recycle.reduce((s, i) => s + i.size, 0);
      const old = recycle.filter((i) => (i.deletedAt ?? t) < t - 30 * DAY);
      const biggest = [...recycle].sort((a, b) => b.size - a.size)[0] ?? null;
      return {
        items: [...recycle].sort((a, b) => (b.deletedAt ?? 0) - (a.deletedAt ?? 0)),
        summary: {
          items: recycle.length,
          bytes,
          oldest: recycle.reduce<number | null>((o, i) => (o === null || (i.deletedAt ?? t) < o ? i.deletedAt : o), null),
          olderThan30DaysBytes: old.reduce((s, i) => s + i.size, 0),
          olderThan30DaysItems: old.length,
          biggest,
        },
        drives: ["C:", "D:"].map((drive) => {
          const mine = recycle.filter((i) => i.drive === drive);
          return { drive, bytes: mine.reduce((s, i) => s + i.size, 0), items: mine.length };
        }),
      };
    },
    async recycleRestore(ids) {
      await wait(400);
      const picked = recycle.filter((i) => ids.includes(i.id));
      recycle = recycle.filter((i) => !ids.includes(i.id));
      const bytes = picked.reduce((s, i) => s + i.size, 0);
      record("recycle-restore", `Restored ${plural(picked.length, "item")} from the Recycle Bin`, bytes);
      return { done: picked.length, bytes, renamed: [], failed: [] };
    },
    async recycleDelete(ids) {
      await wait(400);
      const picked = recycle.filter((i) => ids.includes(i.id));
      recycle = recycle.filter((i) => !ids.includes(i.id));
      const bytes = picked.reduce((s, i) => s + i.size, 0);
      record("recycle-delete", `Deleted ${plural(picked.length, "item")} from the Recycle Bin for good`, bytes);
      return { done: picked.length, bytes, renamed: [], failed: [] };
    },
    async recycleEmpty() {
      await wait(600);
      const bytes = recycle.reduce((s, i) => s + i.size, 0);
      recycle = [];
      record("recycle-empty", "Emptied the Recycle Bin", bytes);
      return bytes;
    },
    async findDuplicates(onProgress) {
      dupesCancelled = false;
      const total = 1840;
      for (let phase = 0; phase < 3; phase += 1) {
        for (let i = 0; i <= 6; i += 1) {
          await wait(110);
          if (dupesCancelled) {
            throw new Error("The scan was stopped.");
          }
          onProgress({ phase, done: Math.round((total / 6) * i), total });
        }
      }
      return DUPES.map((group) => ({ ...group, files: [...group.files] }));
    },
    async cancelDuplicates() {
      dupesCancelled = true;
    },
    async trash(paths) {
      await wait(450);
      const refused = paths.filter((p) => /\\(pagefile|hiberfil)\.sys$/i.test(p)).map((p) => `${p} is managed by Windows. Change it in Windows settings instead.`);
      const moved = paths.filter((p) => !/\\(pagefile|hiberfil)\.sys$/i.test(p));
      const sizes = allBig(current);
      const bytes = moved.reduce((s, p) => s + (sizes.find((f) => f.path === p)?.size ?? 0), 0);
      record("trash", `Sent ${plural(moved.length, "item")} to the Recycle Bin`, bytes);
      return { moved, bytes, refused, failed: [] };
    },
    async trashDuplicates(hash, remove) {
      await wait(450);
      const group = DUPES.find((g) => g.hash === hash);
      if (!group) {
        throw new Error("Couldn't find that duplicate group. Search again.");
      }
      if (remove.length >= group.files.length) {
        throw new Error("Keep at least one copy.");
      }
      record("trash", `Removed ${plural(remove.length, "duplicate copy", "duplicate copies")}`, group.size * remove.length);
      return { moved: remove, bytes: group.size * remove.length, refused: [], failed: [] };
    },
    async reveal() {
      await wait(50);
    },
    async openDiskCleanup() {
      await wait(50);
    },
    async history(limit) {
      await wait(250);
      return log.slice(0, limit ?? 50).map((e) => ({ ...e, batchIds: [...e.batchIds] }));
    },
    async restoreBinList() {
      await wait(200);
      return batches.map((b) => b.batch);
    },
  };
}
