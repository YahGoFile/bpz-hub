import { describe, expect, it } from "vitest";
import { squarify, type Rect } from "./squarify";

const bounds: Rect = { x: 0, y: 0, w: 800, h: 500 };
const close = (a: number, b: number) => Math.abs(a - b) < 1e-6;

function overlaps(a: Rect, b: Rect): boolean {
  const eps = 1e-6;
  return a.x + eps < b.x + b.w && b.x + eps < a.x + a.w && a.y + eps < b.y + b.h && b.y + eps < a.y + a.h;
}

describe("squarify", () => {
  const items = [500, 300, 120, 80, 60, 25, 10, 5].map((value, i) => ({ value, item: `f${i}` }));
  const placed = squarify(items, bounds);

  it("fills the whole box, in proportion to size", () => {
    const area = placed.reduce((sum, r) => sum + r.w * r.h, 0);
    expect(close(area, bounds.w * bounds.h)).toBe(true);
    const total = items.reduce((s, i) => s + i.value, 0);
    for (const r of placed) {
      expect(close(r.w * r.h, (r.value / total) * bounds.w * bounds.h)).toBe(true);
    }
  });

  it("stays inside the box and nothing overlaps", () => {
    for (const r of placed) {
      expect(r.x).toBeGreaterThanOrEqual(-1e-6);
      expect(r.y).toBeGreaterThanOrEqual(-1e-6);
      expect(r.x + r.w).toBeLessThanOrEqual(bounds.w + 1e-6);
      expect(r.y + r.h).toBeLessThanOrEqual(bounds.h + 1e-6);
    }
    for (let i = 0; i < placed.length; i += 1) {
      for (let j = i + 1; j < placed.length; j += 1) {
        expect(overlaps(placed[i]!, placed[j]!)).toBe(false);
      }
    }
  });

  it("keeps the big blocks close to square", () => {
    const biggest = placed[0]!;
    const ratio = Math.max(biggest.w / biggest.h, biggest.h / biggest.w);
    expect(ratio).toBeLessThan(2.5);
    expect(biggest.item).toBe("f0");
  });

  it("ignores empty items and empty boxes", () => {
    expect(squarify([{ value: 0, item: "a" }], bounds)).toEqual([]);
    expect(squarify([{ value: 5, item: "a" }], { x: 0, y: 0, w: 0, h: 10 })).toEqual([]);
    const one = squarify([{ value: 5, item: "a" }], bounds);
    expect(one).toHaveLength(1);
    expect(one[0]).toMatchObject({ x: 0, y: 0, w: 800, h: 500 });
  });
});
