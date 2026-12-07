import type { Crosshair } from "./appStore";

/** Draws the crosshair as SVG (also used for the preview in Settings). */
export function CrosshairSvg({ c, scale = 1 }: { c: Crosshair; scale?: number }) {
  const s = c.size * scale;
  const t = Math.max(1, c.thickness * scale);
  const g = c.gap * scale;
  const box = (s + g) * 2 + t * 4 + 8;
  const mid = box / 2;
  const stroke = c.outline ? "rgba(0,0,0,0.85)" : "none";
  const ow = c.outline ? t + 2 * scale : 0;
  const lines: [number, number, number, number][] =
    c.style === "dot"
      ? []
      : c.style === "t"
        ? [
            [mid - g - s, mid, mid - g, mid],
            [mid + g, mid, mid + g + s, mid],
            [mid, mid + g, mid, mid + g + s],
          ]
        : c.style === "cross"
          ? [
              [mid - g - s, mid, mid - g, mid],
              [mid + g, mid, mid + g + s, mid],
              [mid, mid - g - s, mid, mid - g],
              [mid, mid + g, mid, mid + g + s],
            ]
          : [];
  return (
    <svg width={box} height={box} viewBox={`0 0 ${box} ${box}`} aria-hidden>
      {c.outline &&
        lines.map(([x1, y1, x2, y2], i) => <line key={`o${i}`} x1={x1} y1={y1} x2={x2} y2={y2} stroke={stroke} strokeWidth={ow} strokeLinecap="square" />)}
      {lines.map(([x1, y1, x2, y2], i) => (
        <line key={i} x1={x1} y1={y1} x2={x2} y2={y2} stroke={c.color} strokeWidth={t} strokeLinecap="square" />
      ))}
      {c.style === "circle" && (
        <>
          {c.outline && <circle cx={mid} cy={mid} r={s} fill="none" stroke={stroke} strokeWidth={ow} />}
          <circle cx={mid} cy={mid} r={s} fill="none" stroke={c.color} strokeWidth={t} />
        </>
      )}
      {(c.style === "dot" || c.style === "circle") && (
        <circle cx={mid} cy={mid} r={Math.max(1.5, t * (c.style === "dot" ? 1.2 : 0.8))} fill={c.color} stroke={stroke} strokeWidth={c.outline ? scale : 0} />
      )}
    </svg>
  );
}
