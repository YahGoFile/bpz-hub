import { describe, expect, it } from "vitest";
import type { Batch, HistoryEntry } from "../space-finder/types";
import { undoStateFor } from "./UndoHistory";

const entry = (over: Partial<HistoryEntry>): HistoryEntry => ({
  at: 1000,
  action: "clean",
  summary: "x",
  bytes: 1,
  batchIds: [],
  undoable: false,
  ...over,
});
const batch = (id: string, created: number): Batch => ({ id, label: "Quick wins", created, items: [], bytes: 1 });

describe("undoStateFor", () => {
  it("offers Undo while a batch is still in the restore bin", () => {
    const u = undoStateFor(entry({ batchIds: ["a", "b"], undoable: true }), [batch("a", 100), batch("b", 50), batch("z", 1)]);
    expect(u).toEqual({ kind: "undo", batchIds: ["a", "b"], expiresAt: 50 + 86_400 });
  });

  it("only restores the batches that are left", () => {
    const u = undoStateFor(entry({ batchIds: ["a", "b"], undoable: true }), [batch("b", 50)]);
    expect(u).toMatchObject({ kind: "undo", batchIds: ["b"] });
  });

  it("is done once the batches are gone (undone or purged)", () => {
    expect(undoStateFor(entry({ batchIds: ["a"], undoable: true }), [])).toEqual({ kind: "done" });
  });

  it("points removals at the Recycle Bin", () => {
    expect(undoStateFor(entry({ action: "trash", undoable: true }), [])).toEqual({ kind: "recycle" });
  });

  it("offers nothing for things that can't be undone", () => {
    expect(undoStateFor(entry({ action: "recycle-empty" }), [])).toEqual({ kind: "none" });
  });
});
