import { Activity, CarFront, Gamepad2, Headphones, House, PackagePlus, Settings, Wifi, Zap, type LucideIcon } from "lucide-react";

export type RouteId = "home" | "games" | "fivem" | "pc-stats" | "network" | "audio" | "optimize" | "apps" | "settings";

export interface RouteInfo {
  id: RouteId;
  label: string;
  icon: LucideIcon;
  /** Ctrl + this key jumps here. */
  key: string;
  /** Built yet? Unbuilt sections show a "coming next" page. */
  ready: boolean;
  blurb: string;
}

export const ROUTES: RouteInfo[] = [
  { id: "home", label: "Home", icon: House, key: "1", ready: true, blurb: "Your pinned cards." },
  { id: "games", label: "Games", icon: Gamepad2, key: "2", ready: true, blurb: "Steam and Epic library, Pick for me, and game profiles." },
  { id: "fivem", label: "FiveM", icon: CarFront, key: "3", ready: true, blurb: "Server card, restart watch, crew radar, mods, crash doctor, GTA presets." },
  { id: "pc-stats", label: "PC Stats", icon: Activity, key: "4", ready: true, blurb: "Live CPU, GPU, temps, top programs and the bottleneck detector." },
  { id: "network", label: "Network", icon: Wifi, key: "5", ready: true, blurb: "Speed test, ping monitor and the lag finder." },
  { id: "audio", label: "Audio", icon: Headphones, key: "6", ready: true, blurb: "Device and app volumes, Smart Mix and mic cleanup." },
  { id: "optimize", label: "Optimize", icon: Zap, key: "7", ready: true, blurb: "Space Finder, startup apps, power plan, tweaks and Undo history." },
  { id: "apps", label: "Apps", icon: PackagePlus, key: "8", ready: true, blurb: "Install any app, bundles, update everything." },
  { id: "settings", label: "Settings", icon: Settings, key: ",", ready: true, blurb: "Theme and app settings." },
];

export const routeById = (id: RouteId): RouteInfo => ROUTES.find((r) => r.id === id) ?? ROUTES[0]!;
