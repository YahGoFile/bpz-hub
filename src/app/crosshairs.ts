// Crosshair looks: styles, ready-made presets, saved ones and share codes.

export const STYLES = ["cross", "t", "dot", "circle", "x", "chevron", "square"] as const;
export type CrosshairStyle = (typeof STYLES)[number];

/** How the crosshair looks (what a preset or share code holds). */
export interface CrosshairLook {
  style: CrosshairStyle;
  color: string;
  size: number;
  thickness: number;
  gap: number;
  outline: boolean;
  /** Extra dot in the middle. */
  centerDot: boolean;
  /** 20 to 100 (%). */
  opacity: number;
}

export interface Crosshair extends CrosshairLook {
  enabled: boolean;
  /** Name of the preset in use, or "" after changing anything. */
  name: string;
  /** Small corner readout: GPU temp, CPU, ping. */
  stats: boolean;
  statsCorner: "top-left" | "top-right" | "bottom-left" | "bottom-right";
  /** Show the time in the corner readout. */
  statsClock: boolean;
  /** Hide the crosshair unless a game (or FiveM) is running. */
  onlyInGame: boolean;
  /** Game id ("fivem" for FiveM) to the name of a preset it switches to. */
  perGame: Record<string, string>;
}

export interface CrosshairPreset {
  name: string;
  look: CrosshairLook;
}

const LOOK_DEFAULT: CrosshairLook = { style: "cross", color: "#22d3ee", size: 10, thickness: 2, gap: 4, outline: true, centerDot: false, opacity: 100 };

export const DEFAULT_CROSSHAIR: Crosshair = {
  ...LOOK_DEFAULT,
  enabled: false,
  name: "Classic",
  stats: false,
  statsCorner: "top-right",
  statsClock: false,
  onlyInGame: false,
  perGame: {},
};

export const BUILT_IN: CrosshairPreset[] = [
  { name: "Classic", look: LOOK_DEFAULT },
  { name: "Tiny dot", look: { ...LOOK_DEFAULT, style: "dot", color: "#3ddc84", thickness: 2 } },
  { name: "Pro T", look: { ...LOOK_DEFAULT, style: "t", color: "#ffffff", size: 7, thickness: 2, gap: 3 } },
  { name: "Cross + dot", look: { ...LOOK_DEFAULT, color: "#ff3ea5", size: 6, gap: 5, centerDot: true } },
  { name: "Sniper", look: { ...LOOK_DEFAULT, style: "circle", color: "#ff4d5e", size: 18, thickness: 1 } },
  { name: "Chevron", look: { ...LOOK_DEFAULT, style: "chevron", color: "#ffd60a", size: 8, gap: 2 } },
  { name: "Diagonal", look: { ...LOOK_DEFAULT, style: "x", size: 7, gap: 3 } },
  { name: "Box", look: { ...LOOK_DEFAULT, style: "square", color: "#ffffff", size: 6, thickness: 1, centerDot: true } },
];

const clamp = (v: unknown, min: number, max: number, fallback: number) =>
  typeof v === "number" && Number.isFinite(v) ? Math.min(max, Math.max(min, Math.round(v))) : fallback;

/** Anything (saved settings, a pasted code) to a safe look. */
export function cleanLook(raw: unknown): CrosshairLook {
  const r = (typeof raw === "object" && raw ? raw : {}) as Record<string, unknown>;
  return {
    style: STYLES.includes(r.style as CrosshairStyle) ? (r.style as CrosshairStyle) : LOOK_DEFAULT.style,
    color: typeof r.color === "string" && /^#[0-9a-f]{6}$/i.test(r.color) ? r.color.toLowerCase() : LOOK_DEFAULT.color,
    size: clamp(r.size, 2, 30, LOOK_DEFAULT.size),
    thickness: clamp(r.thickness, 1, 8, LOOK_DEFAULT.thickness),
    gap: clamp(r.gap, 0, 20, LOOK_DEFAULT.gap),
    outline: typeof r.outline === "boolean" ? r.outline : LOOK_DEFAULT.outline,
    centerDot: r.centerDot === true,
    opacity: clamp(r.opacity, 20, 100, LOOK_DEFAULT.opacity),
  };
}

export function cleanCrosshair(raw: unknown): Crosshair {
  const r = (typeof raw === "object" && raw ? raw : {}) as Record<string, unknown>;
  const corners: Crosshair["statsCorner"][] = ["top-left", "top-right", "bottom-left", "bottom-right"];
  return {
    ...cleanLook(r),
    enabled: r.enabled === true,
    name: typeof r.name === "string" ? r.name.slice(0, 32) : "",
    stats: r.stats === true,
    statsCorner: corners.includes(r.statsCorner as Crosshair["statsCorner"]) ? (r.statsCorner as Crosshair["statsCorner"]) : "top-right",
    statsClock: r.statsClock === true,
    onlyInGame: r.onlyInGame === true,
    perGame: cleanPerGame(r.perGame),
  };
}

function cleanPerGame(raw: unknown): Record<string, string> {
  if (typeof raw !== "object" || raw === null || Array.isArray(raw)) return {};
  const out: Record<string, string> = {};
  for (const [game, name] of Object.entries(raw).slice(0, 200)) {
    if (typeof name === "string" && name && game.length <= 200) out[game] = name.slice(0, 32);
  }
  return out;
}

/** Finds a preset by name: yours first, then the ready-made ones. */
export function findPreset(name: string, mine: CrosshairPreset[]): CrosshairPreset | undefined {
  return mine.find((p) => p.name === name) ?? BUILT_IN.find((p) => p.name === name);
}

/**
 * What the overlay draws right now: nothing when the crosshair is off (or
 * "only in game" and no game is open), a game's own crosshair when one is
 * set for a running game, otherwise the current one.
 */
export function overlayLook(c: Crosshair, mine: CrosshairPreset[], running: string[]): (CrosshairLook & { name: string }) | null {
  if (!c.enabled) return null;
  if (c.onlyInGame && running.length === 0) return null;
  for (const game of running) {
    const name = c.perGame[game];
    const preset = name ? findPreset(name, mine) : undefined;
    if (preset) return { ...preset.look, name: preset.name };
  }
  return { ...cleanLook(c), name: c.name };
}

export function cleanPresets(raw: unknown): CrosshairPreset[] {
  if (!Array.isArray(raw)) return [];
  return raw
    .filter((p): p is { name: string; look: unknown } => typeof p === "object" && p !== null && typeof (p as { name?: unknown }).name === "string")
    .slice(0, 30)
    .map((p) => ({ name: p.name.trim().slice(0, 32) || "My crosshair", look: cleanLook(p.look) }));
}

export function lookOf(c: CrosshairLook): CrosshairLook {
  return cleanLook(c);
}

export function sameLook(a: CrosshairLook, b: CrosshairLook): boolean {
  return JSON.stringify(cleanLook(a)) === JSON.stringify(cleanLook(b));
}

// Share codes: "WAIN-" then the look packed into a short dotted string,
// e.g. WAIN-cross.22d3ee.10.2.4.1.0.100. Plain text, so it pastes anywhere.
const PREFIX = "WAIN-";

export function shareCode(l: CrosshairLook): string {
  const c = cleanLook(l);
  return PREFIX + [c.style, c.color.slice(1), c.size, c.thickness, c.gap, c.outline ? 1 : 0, c.centerDot ? 1 : 0, c.opacity].join(".");
}

export function readShareCode(code: string): CrosshairLook | null {
  const text = code.trim();
  if (!text.toUpperCase().startsWith(PREFIX)) return null;
  const parts = text.slice(PREFIX.length).split(".");
  if (parts.length !== 8) return null;
  const [style = "", color = "", size, thickness, gap, outline, dot, opacity] = parts;
  if (!STYLES.includes(style.toLowerCase() as CrosshairStyle) || !/^[0-9a-f]{6}$/i.test(color)) return null;
  const nums = [size, thickness, gap, opacity].map(Number);
  if (nums.some((n) => !Number.isFinite(n)) || ![outline, dot].every((b) => b === "0" || b === "1")) return null;
  return cleanLook({
    style: style.toLowerCase(),
    color: `#${color}`,
    size: nums[0],
    thickness: nums[1],
    gap: nums[2],
    outline: outline === "1",
    centerDot: dot === "1",
    opacity: nums[3],
  });
}

/** The hotkey cycles your own saved crosshairs, or the ready-made ones if you have none. */
export function nextPreset(current: Crosshair, mine: CrosshairPreset[]): CrosshairPreset {
  const list = mine.length > 0 ? mine : BUILT_IN;
  const at = list.findIndex((p) => p.name === current.name && sameLook(p.look, current));
  return list[(at + 1) % list.length] ?? BUILT_IN[0]!;
}
