import { create } from "zustand";
import type { RouteId } from "./routes";

export type ThemeId = "ice" | "redline" | "mono";

interface Saved {
  theme: ThemeId;
  collapsed: boolean;
}

const KEY = "bpz-hub-settings";

function load(): Saved {
  try {
    const raw = window.localStorage.getItem(KEY);
    if (raw) {
      const parsed = JSON.parse(raw) as Partial<Saved>;
      return {
        theme: parsed.theme === "redline" || parsed.theme === "mono" ? parsed.theme : "ice",
        collapsed: parsed.collapsed === true,
      };
    }
  } catch {
    // Storage unavailable: use defaults.
  }
  return { theme: "ice", collapsed: false };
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
  optimizeTab: "space" | "history";
  paletteOpen: boolean;
  go: (route: RouteId) => void;
  setOptimizeTab: (tab: "space" | "history") => void;
  setTheme: (theme: ThemeId) => void;
  toggleSidebar: () => void;
  setPalette: (open: boolean) => void;
}

const initial = load();

export const useApp = create<AppState>((set, get) => ({
  ...initial,
  route: "home",
  optimizeTab: "space",
  paletteOpen: false,
  go: (route) => set({ route, paletteOpen: false }),
  setOptimizeTab: (optimizeTab) => set({ optimizeTab }),
  setTheme: (theme) => {
    document.documentElement.dataset.theme = theme;
    set({ theme });
    save({ theme, collapsed: get().collapsed });
  },
  toggleSidebar: () => {
    const collapsed = !get().collapsed;
    set({ collapsed });
    save({ theme: get().theme, collapsed });
  },
  setPalette: (paletteOpen) => set({ paletteOpen }),
}));

document.documentElement.dataset.theme = initial.theme;
