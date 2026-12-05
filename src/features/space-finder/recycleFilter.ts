import type { RecycleItem } from "./types";

export type BinFilter = "all" | "old" | "big" | "folders";
export type BinSort = "newest" | "oldest" | "biggest" | "name";

const DAY = 86_400;
const BIG = 1_000_000_000;

export function filterBin(
  items: RecycleItem[],
  options: { query: string; filter: BinFilter; sort: BinSort; now: number },
): RecycleItem[] {
  const query = options.query.trim().toLowerCase();
  const out = items.filter((item) => {
    if (query && !item.name.toLowerCase().includes(query) && !item.originalFolder.toLowerCase().includes(query)) {
      return false;
    }
    switch (options.filter) {
      case "old":
        return item.deletedAt !== null && item.deletedAt < options.now - 30 * DAY;
      case "big":
        return item.size >= BIG;
      case "folders":
        return item.isFolder;
      case "all":
        return true;
    }
  });
  out.sort((a, b) => {
    switch (options.sort) {
      case "newest":
        return (b.deletedAt ?? 0) - (a.deletedAt ?? 0);
      case "oldest":
        return (a.deletedAt ?? 0) - (b.deletedAt ?? 0);
      case "biggest":
        return b.size - a.size;
      case "name":
        return a.name.localeCompare(b.name);
    }
  });
  return out;
}
