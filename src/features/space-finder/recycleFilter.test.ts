import { describe, expect, it } from "vitest";
import { filterBin } from "./recycleFilter";
import type { RecycleItem } from "./types";

const now = 1_765_000_000;
const item = (name: string, size: number, daysAgo: number, isFolder = false, folder = "C:\\Users\\Ray\\Downloads"): RecycleItem => ({
  id: `$I${name}`,
  drive: "C:",
  name,
  originalPath: `${folder}\\${name}`,
  originalFolder: folder,
  deletedAt: now - daysAgo * 86_400,
  size,
  isFolder,
  category: "other",
  dataPath: `$R${name}`,
});

const items = [
  item("Win10.iso", 5_700_000_000, 41),
  item("old-mods", 2_100_000_000, 63, true, "C:\\FiveM"),
  item("notes.txt", 300, 2),
  item("clip.mp4", 900_000_000, 12, false, "D:\\Clips"),
];

describe("filterBin", () => {
  it("filters by age, size and folders", () => {
    expect(filterBin(items, { query: "", filter: "old", sort: "name", now }).map((i) => i.name)).toEqual(["old-mods", "Win10.iso"]);
    expect(filterBin(items, { query: "", filter: "big", sort: "biggest", now }).map((i) => i.name)).toEqual(["Win10.iso", "old-mods"]);
    expect(filterBin(items, { query: "", filter: "folders", sort: "name", now }).map((i) => i.name)).toEqual(["old-mods"]);
  });

  it("searches names and original folders", () => {
    expect(filterBin(items, { query: "clips", filter: "all", sort: "name", now }).map((i) => i.name)).toEqual(["clip.mp4"]);
    expect(filterBin(items, { query: "WIN10", filter: "all", sort: "name", now })).toHaveLength(1);
  });

  it("sorts newest and oldest deleted", () => {
    expect(filterBin(items, { query: "", filter: "all", sort: "newest", now })[0]?.name).toBe("notes.txt");
    expect(filterBin(items, { query: "", filter: "all", sort: "oldest", now })[0]?.name).toBe("old-mods");
  });
});
