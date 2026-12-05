// Squarified treemap layout (Bruls, Huizing & van Wijk). Turns sizes into
// rectangles that are as close to square as possible, biggest first.

export interface Rect {
  x: number;
  y: number;
  w: number;
  h: number;
}

export interface Weighted<T> {
  value: number;
  item: T;
}

export type Placed<T> = Rect & { item: T; value: number };

function worstRatio(row: number[], side: number): number {
  const sum = row.reduce((a, b) => a + b, 0);
  if (sum === 0 || side === 0) {
    return Number.POSITIVE_INFINITY;
  }
  const max = Math.max(...row);
  const min = Math.min(...row);
  const s2 = side * side;
  const sum2 = sum * sum;
  return Math.max((s2 * max) / sum2, sum2 / (s2 * min));
}

/** Lays `items` out inside `bounds`. Items with no size are left out. */
export function squarify<T>(items: Weighted<T>[], bounds: Rect): Placed<T>[] {
  const usable = items.filter((entry) => entry.value > 0).sort((a, b) => b.value - a.value);
  const total = usable.reduce((sum, entry) => sum + entry.value, 0);
  const area = bounds.w * bounds.h;
  if (total <= 0 || area <= 0) {
    return [];
  }
  const scale = area / total;
  const areas = usable.map((entry) => entry.value * scale);

  const placed: Placed<T>[] = [];
  let free: Rect = { ...bounds };
  let start = 0;

  while (start < areas.length) {
    const side = Math.min(free.w, free.h);
    let end = start + 1;
    let current = [areas[start] ?? 0];
    while (end < areas.length) {
      const next = [...current, areas[end] ?? 0];
      if (worstRatio(next, side) > worstRatio(current, side)) {
        break;
      }
      current = next;
      end += 1;
    }

    const rowArea = current.reduce((a, b) => a + b, 0);
    const horizontal = free.w >= free.h; // lay the row down the short side
    const thickness = horizontal ? rowArea / free.h : rowArea / free.w;
    let offset = 0;
    for (let i = start; i < end; i += 1) {
      const entry = usable[i];
      const a = areas[i] ?? 0;
      if (!entry) {
        continue;
      }
      const length = thickness > 0 ? a / thickness : 0;
      placed.push(
        horizontal
          ? { x: free.x, y: free.y + offset, w: thickness, h: length, item: entry.item, value: entry.value }
          : { x: free.x + offset, y: free.y, w: length, h: thickness, item: entry.item, value: entry.value },
      );
      offset += length;
    }
    free = horizontal
      ? { x: free.x + thickness, y: free.y, w: Math.max(0, free.w - thickness), h: free.h }
      : { x: free.x, y: free.y + thickness, w: free.w, h: Math.max(0, free.h - thickness) };
    start = end;
  }
  return placed;
}
