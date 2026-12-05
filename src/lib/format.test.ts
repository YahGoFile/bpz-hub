import { describe, expect, it } from "vitest";
import {
  baseName,
  folderOf,
  formatBytes,
  formatCount,
  formatDelta,
  plural,
  percent,
  sizeParts,
  timeAgo,
} from "./format";

describe("sizes", () => {
  it("picks a sensible unit and precision", () => {
    expect(formatBytes(0)).toBe("0 B");
    expect(formatBytes(999)).toBe("999 B");
    expect(formatBytes(1_500)).toBe("1.5 KB");
    expect(formatBytes(71_800_000)).toBe("71.8 MB");
    expect(formatBytes(356_000_000_000)).toBe("356 GB");
    expect(formatBytes(2_000_000_000_000)).toBe("2.0 TB");
  });

  it("splits into number and unit for big stat cards", () => {
    expect(sizeParts(18_600_000_000)).toEqual({ value: "18.6", unit: "GB" });
    expect(sizeParts(Number.NaN)).toEqual({ value: "0", unit: "B" });
  });

  it("shows growth with a sign", () => {
    expect(formatDelta(2_400_000_000)).toBe("+2.4 GB");
    expect(formatDelta(-800_000_000)).toBe("\u2212800 MB");
    expect(formatDelta(0)).toBe("0 B");
  });
});

describe("time", () => {
  const now = 1_764_900_000;
  it("reads like a person would say it", () => {
    expect(timeAgo(now - 10, now)).toBe("just now");
    expect(timeAgo(now - 5 * 60, now)).toBe("5 minutes ago");
    expect(timeAgo(now - 3600, now)).toBe("1 hour ago");
    expect(timeAgo(now - 3 * 86_400, now)).toBe("3 days ago");
    expect(timeAgo(now - 400 * 86_400, now)).toBe("1 year ago");
    expect(timeAgo(null, now)).toBe("unknown");
  });
});

describe("paths and numbers", () => {
  it("handles Windows paths", () => {
    expect(baseName("C:\\Users\\Ray\\Videos\\clip.mp4")).toBe("clip.mp4");
    expect(folderOf("C:\\Users\\Ray\\Videos\\clip.mp4")).toBe("C:\\Users\\Ray\\Videos");
    expect(baseName("C:\\")).toBe("C:");
  });

  it("formats counts and percentages", () => {
    expect(formatCount(1_234_567)).toBe("1,234,567");
    expect(percent(50, 200)).toBe(25);
    expect(percent(5, 0)).toBe(0);
    expect(percent(300, 200)).toBe(100);
  });
});

describe("plural", () => {
  it("uses the right word for one and many", () => {
    expect(plural(1, "file")).toBe("1 file");
    expect(plural(0, "file")).toBe("0 files");
    expect(plural(1204, "folder")).toBe("1,204 folders");
    expect(plural(2, "copy", "copies")).toBe("2 copies");
  });
});
