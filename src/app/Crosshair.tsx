import type { CrosshairLook } from "./crosshairs";

type Seg = [number, number, number, number];

function segments(c: CrosshairLook, mid: number, s: number, g: number): Seg[] {
  const d = (n: number) => n / Math.SQRT2; // diagonal step
  switch (c.style) {
    case "cross":
      return [
        [mid - g - s, mid, mid - g, mid],
        [mid + g, mid, mid + g + s, mid],
        [mid, mid - g - s, mid, mid - g],
        [mid, mid + g, mid, mid + g + s],
      ];
    case "t":
      return [
        [mid - g - s, mid, mid - g, mid],
        [mid + g, mid, mid + g + s, mid],
        [mid, mid + g, mid, mid + g + s],
      ];
    case "x":
      return [
        [mid - d(g + s), mid - d(g + s), mid - d(g), mid - d(g)],
        [mid + d(g), mid + d(g), mid + d(g + s), mid + d(g + s)],
        [mid + d(g + s), mid - d(g + s), mid + d(g), mid - d(g)],
        [mid - d(g), mid + d(g), mid - d(g + s), mid + d(g + s)],
      ];
    case "chevron":
      // A "^" with its tip just under the centre.
      return [
        [mid - s, mid + g + s, mid, mid + g],
        [mid, mid + g, mid + s, mid + g + s],
      ];
    case "square": {
      const h = g + s / 2;
      return [
        [mid - h, mid - h, mid + h, mid - h],
        [mid + h, mid - h, mid + h, mid + h],
        [mid + h, mid + h, mid - h, mid + h],
        [mid - h, mid + h, mid - h, mid - h],
      ];
    }
    default:
      return [];
  }
}

/** Draws the crosshair as SVG (also used for previews in Settings). */
export function CrosshairSvg({ c, scale = 1 }: { c: CrosshairLook; scale?: number }) {
  const s = c.size * scale;
  const t = Math.max(1, c.thickness * scale);
  const g = c.gap * scale;
  const box = Math.ceil((s + g) * 2 + t * 4 + 8);
  const mid = box / 2;
  const black = "rgba(0,0,0,0.85)";
  const ow = t + 2 * scale;
  const lines = segments(c, mid, s, g);
  const dot = c.style === "dot" || c.style === "circle" || c.centerDot;
  const dotR = Math.max(1.5, t * (c.style === "dot" ? 1.2 : 0.8));
  const cap = c.style === "chevron" ? "round" : "square";
  return (
    <svg width={box} height={box} viewBox={`0 0 ${box} ${box}`} aria-hidden style={{ opacity: (c.opacity ?? 100) / 100 }}>
      {c.outline && lines.map(([x1, y1, x2, y2], i) => <line key={`o${i}`} x1={x1} y1={y1} x2={x2} y2={y2} stroke={black} strokeWidth={ow} strokeLinecap={cap} />)}
      {lines.map(([x1, y1, x2, y2], i) => (
        <line key={i} x1={x1} y1={y1} x2={x2} y2={y2} stroke={c.color} strokeWidth={t} strokeLinecap={cap} />
      ))}
      {c.style === "circle" && (
        <>
          {c.outline && <circle cx={mid} cy={mid} r={s} fill="none" stroke={black} strokeWidth={ow} />}
          <circle cx={mid} cy={mid} r={s} fill="none" stroke={c.color} strokeWidth={t} />
        </>
      )}
      {dot && <circle cx={mid} cy={mid} r={dotR} fill={c.color} stroke={black} strokeWidth={c.outline ? scale : 0} />}
    </svg>
  );
}
