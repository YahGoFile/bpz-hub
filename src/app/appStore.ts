import { create } from "zustand";
import type { RouteId } from "./routes";
import { DEFAULT_CROSSHAIR, cleanCrosshair, cleanLook, cleanPresets, nextPreset, type Crosshair, type CrosshairLook, type CrosshairPreset } from "./crosshairs";

export type ThemeId = "ice" | "redline" | "mono" | "vibrant" | "toxic" | "ember" | "violet";
export type OptimizeTab = "space" | "fps" | "startup" | "power" | "tweaks" | "history";

interface Saved {
  theme: ThemeId;
  collapsed: boolean;
  /** Custom accent colour (#rrggbb), or null for the theme's own. */
  accent: string | null;
  /** Home cards in Ray's order. */
  homeOrder: string[];
  streamMode: boolean;
  crosshair: Crosshair;
  /** Crosshairs Ray saved himself. */
  crosshairPresets: CrosshairPreset[];
}

export type { Crosshair, CrosshairLook, CrosshairPreset } from "./crosshairs";
export { DEFAULT_CROSSHAIR } from "./crosshairs";

export const THEME_IDS: ThemeId[] = ["ice", "redline", "mono", "vibrant", "toxic", "ember", "violet"];
export const HOME_CARDS = ["server", "race", "pc", "network", "drives", "actions", "week"];

export const SETTINGS_KEY = "bpz-hub-settings";
const KEY = SETTINGS_KEY;

export function load(): Saved {
  try {
    const raw = window.localStorage.getItem(KEY);
    if (raw) {
      const parsed = JSON.parse(raw) as Partial<Saved>;
      const order = Array.isArray(parsed.homeOrder) ? parsed.homeOrder.filter((c) => HOME_CARDS.includes(c)) : [];
      return {
        theme: THEME_IDS.includes(parsed.theme as ThemeId) ? (parsed.theme as ThemeId) : "ice",
        collapsed: parsed.collapsed === true,
        accent: typeof parsed.accent === "string" && /^#[0-9a-f]{6}$/i.test(parsed.accent) ? parsed.accent : null,
        homeOrder: [...order, ...HOME_CARDS.filter((c) => !order.includes(c))],
        streamMode: parsed.streamMode === true,
        crosshair: parsed.crosshair ? cleanCrosshair(parsed.crosshair) : DEFAULT_CROSSHAIR,
        crosshairPresets: cleanPresets(parsed.crosshairPresets),
      };
    }
  } catch {
    // Storage unavailable: use defaults.
  }
  return { theme: "ice", collapsed: false, accent: null, homeOrder: HOME_CARDS, streamMode: false, crosshair: DEFAULT_CROSSHAIR, crosshairPresets: [] };
}

function save(saved: Saved) {
  try {
    window.localStorage.setItem(KEY, JSON.stringify(saved));
  } catch {
    // Not fatal: the setting just won't survive a restart.
  }
}

interface AppState extends Saved {
  route: RouteId;
  optimizeTab: OptimizeTab;
  paletteOpen: boolean;
  raceOpen: boolean;
  /** Stream mode: hides addresses, player names and the crew on screen. */
  streamMode: boolean;
  setStreamMode: (on: boolean) => void;
  setCrosshair: (change: Partial<Crosshair>) => void;
  /** Switch to a look by name (a preset or a pasted code). */
  applyCrosshair: (name: string, look: CrosshairLook) => void;
  saveCrosshair: (name: string) => void;
  deleteCrosshair: (name: string) => void;
  /** Hotkey: next saved crosshair. Returns its name. */
  cycleCrosshair: () => string;
  setRace: (open: boolean) => void;
  go: (route: RouteId) => void;
  setOptimizeTab: (tab: OptimizeTab) => void;
  setTheme: (theme: ThemeId) => void;
  setAccent: (accent: string | null) => void;
  setHomeOrder: (order: string[]) => void;
  toggleSidebar: () => void;
  setPalette: (open: boolean) => void;
}

const initial = load();

export const useApp = create<AppState>((set, get) => ({
  ...initial,
  route: "home",
  optimizeTab: "space",
  paletteOpen: false,
  raceOpen: false,
  streamMode: initial.streamMode,
  crosshair: initial.crosshair,
  setCrosshair: (change) => {
    // Changing how it looks means it's no longer a named preset.
    const looks = Object.keys(change).some((k) => k in DEFAULT_LOOK_KEYS);
    set({ crosshair: { ...get().crosshair, ...(looks ? { name: "" } : {}), ...change } });
    persist();
  },
  applyCrosshair: (name, look) => {
    set({ crosshair: { ...get().crosshair, ...cleanLook(look), name } });
    persist();
  },
  saveCrosshair: (rawName) => {
    const name = rawName.trim().slice(0, 32) || "My crosshair";
    const c = get().crosshair;
    const others = get().crosshairPresets.filter((p) => p.name !== name);
    set({ crosshairPresets: [...others, { name, look: cleanLook(c) }].slice(-30), crosshair: { ...c, name } });
    persist();
  },
  deleteCrosshair: (name) => {
    set({ crosshairPresets: get().crosshairPresets.filter((p) => p.name !== name) });
    persist();
  },
  cycleCrosshair: () => {
    const next = nextPreset(get().crosshair, get().crosshairPresets);
    get().applyCrosshair(next.name, next.look);
    return next.name;
  },
  setStreamMode: (streamMode) => {
    set({ streamMode });
    persist();
  },
  setRace: (raceOpen) => set({ raceOpen, paletteOpen: false }),
  go: (route) => set({ route, paletteOpen: false }),
  setOptimizeTab: (optimizeTab) => set({ optimizeTab }),
  setTheme: (theme) => {
    document.documentElement.dataset.theme = theme;
    set({ theme });
    persist();
  },
  setAccent: (accent) => {
    applyAccent(accent);
    set({ accent });
    persist();
  },
  setHomeOrder: (homeOrder) => {
    set({ homeOrder });
    persist();
  },
  toggleSidebar: () => {
    set({ collapsed: !get().collapsed });
    persist();
  },
  setPalette: (paletteOpen) => set({ paletteOpen }),
}));

function persist() {
  const { theme, collapsed, accent, homeOrder, streamMode, crosshair, crosshairPresets } = useApp.getState();
  save({ theme, collapsed, accent, homeOrder, streamMode, crosshair, crosshairPresets });
}

const DEFAULT_LOOK_KEYS: Record<keyof CrosshairLook, true> = {
  style: true,
  color: true,
  size: true,
  thickness: true,
  gap: true,
  outline: true,
  centerDot: true,
  opacity: true,
};

/** Black or white text on the accent, whichever reads better. */
export function inkFor(hex: string): string {
  const n = parseInt(hex.slice(1), 16);
  const [r, g, b] = [(n >> 16) & 255, (n >> 8) & 255, n & 255].map((c) => {
    const v = c / 255;
    return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
  }) as [number, number, number];
  const lum = 0.2126 * r + 0.7152 * g + 0.0722 * b;
  return lum > 0.35 ? "#0a0a0a" : "#ffffff";
}

function applyAccent(accent: string | null) {
  const style = document.documentElement.style;
  if (accent) {
    style.setProperty("--acc", accent);
    style.setProperty("--on", inkFor(accent));
    style.setProperty("--hi-ink", inkFor(accent));
    style.setProperty("--hi-mute", `color-mix(in srgb, ${inkFor(accent)} 60%, ${accent})`);
  } else {
    ["--acc", "--on", "--hi-ink", "--hi-mute"].forEach((p) => style.removeProperty(p));
  }
}

document.documentElement.dataset.theme = initial.theme;
applyAccent(initial.accent);
