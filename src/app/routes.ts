import { Activity, CarFront, Gamepad2, Headphones, House, Settings, Wifi, Zap, type LucideIcon } from "lucide-react";

export type RouteId = "home" | "games" | "fivem" | "pc-stats" | "network" | "audio" | "optimize" | "settings";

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
  { id: "games", label: "Games", icon: Gamepad2, key: "2", ready: false, blurb: "Steam and Epic library, game profiles that set up your PC and undo it when the game closes." },
  { id: "fivem", label: "FiveM", icon: CarFront, key: "3", ready: false, blurb: "Metro Networks server card, mod sets, smart cache clean, crash doctor, restart watch and crew radar." },
  { id: "pc-stats", label: "PC Stats", icon: Activity, key: "4", ready: false, blurb: "Live CPU, GPU, temps and storage, plus the bottleneck detector." },
  { id: "network", label: "Network", icon: Wifi, key: "5", ready: false, blurb: "Speed test, game server ping, and the lag finder." },
  { id: "audio", label: "Audio", icon: Headphones, key: "6", ready: false, blurb: "Mic clean-up setup and Smart Mix." },
  { id: "optimize", label: "Optimize", icon: Zap, key: "7", ready: true, blurb: "Space Finder, Recycle Bin, Quick wins and Undo history." },
  { id: "settings", label: "Settings", icon: Settings, key: ",", ready: true, blurb: "Theme and app settings." },
];

export const routeById = (id: RouteId): RouteInfo => ROUTES.find((r) => r.id === id) ?? ROUTES[0]!;
