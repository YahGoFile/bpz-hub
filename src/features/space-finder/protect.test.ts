import { describe, expect, it } from "vitest";
import { isProtectedPath } from "./protect";
import { blocksFor } from "./Treemap";
import type { NodeView } from "./types";

describe("isProtectedPath (matches the Rust safety rules)", () => {
  it("protects Windows, programs, drives, system files and main folders", () => {
    for (const path of [
      "C:\\",
      "D:\\",
      "C:\\Windows\\System32",
      "c:\\program files\\Steam",
      "C:\\pagefile.sys",
      "C:\\Users",
      "C:\\Users\\Ray",
      "C:\\Users\\Ray\\Downloads",
      "C:\\Users\\Ray\\AppData\\Local\\FiveM\\FiveM.app\\data\\game-storage",
    ]) {
      expect(isProtectedPath(path), path).toBe(true);
    }
  });

  it("allows your own files and folders", () => {
    for (const path of [
      "C:\\Users\\Ray\\Downloads\\Win11.iso",
      "C:\\Users\\Ray\\Videos\\Captures",
      "D:\\Clips\\old.mkv",
      "D:\\Backups",
    ]) {
      expect(isProtectedPath(path), path).toBe(false);
    }
  });
});

describe("blocksFor", () => {
  const folder: NodeView = {
    indexPath: [],
    name: "Downloads",
    path: "C:\\Users\\Ray\\Downloads",
    size: 1000,
    files: 12,
    dirs: 1,
    newest: null,
    denied: false,
    ownSize: 700,
    ownFiles: 10,
    foldedSize: 100,
    foldedCount: 4,
    children: [{ index: 0, name: "mods", size: 200, files: 2, dirs: 0, newest: null, denied: false, hasChildren: true }],
    bigFiles: [{ path: "C:\\Users\\Ray\\Downloads\\win.iso", size: 500, modified: null, category: "diskImages" }],
    trail: ["C:\\", "Users", "Ray", "Downloads"],
  };

  it("shows folders, big files, other files and folded folders", () => {
    const blocks = blocksFor(folder);
    expect(blocks.map((b) => b.kind)).toEqual(["folder", "file", "loose", "folded"]);
    const loose = blocks.find((b) => b.kind === "loose");
    expect(loose?.size).toBe(200);
    expect(blocks.reduce((s, b) => s + b.size, 0)).toBe(folder.size);
  });
});
