import { useEffect } from "react";
import { listen } from "@tauri-apps/api/event";
import { isTauri } from "../lib/tauri";
import { toast } from "../components/toasts";
import { AppsPage } from "../features/apps/AppsPage";
import { AudioPage } from "../features/audio/AudioPage";
import { FivemPage } from "../features/fivem/FivemPage";
import { GamesPage } from "../features/games/GamesPage";
import type { HubEvent } from "../features/hub/types";
import { NetworkPage } from "../features/network/NetworkPage";
import { PcStatsPage } from "../features/pc-stats/PcStatsPage";
import { RaceReady } from "../features/fivem/RaceReady";
import { Toaster } from "../components/toasts";
import { HomePage } from "../features/home/HomePage";
import { OptimizePage } from "../features/optimize/OptimizePage";
import { SettingsPage } from "../features/settings/SettingsPage";
import { useApp } from "./appStore";
import { CommandPalette } from "./CommandPalette";
import { ROUTES } from "./routes";
import { Sidebar } from "./Sidebar";
import { StatusBar } from "./StatusBar";
import { TitleBar } from "./TitleBar";

/** Ctrl K, Ctrl 1-8, Ctrl , and Ctrl B. Exported for tests. */
export function handleShortcut(e: Pick<KeyboardEvent, "ctrlKey" | "metaKey" | "key" | "altKey">): boolean {
  if (!(e.ctrlKey || e.metaKey) || e.altKey) {
    return false;
  }
  const app = useApp.getState();
  const key = e.key.toLowerCase();
  if (key === "k") {
    app.setPalette(!app.paletteOpen);
    return true;
  }
  if (key === "b") {
    app.toggleSidebar();
    return true;
  }
  const route = ROUTES.find((r) => r.key === key);
  if (route) {
    app.go(route.id);
    return true;
  }
  return false;
}

function Page() {
  const route = useApp((s) => s.route);
  switch (route) {
    case "home":
      return <HomePage />;
    case "optimize":
      return <OptimizePage />;
    case "settings":
      return <SettingsPage />;
    case "games":
      return <GamesPage />;
    case "fivem":
      return <FivemPage />;
    case "pc-stats":
      return <PcStatsPage />;
    case "network":
      return <NetworkPage />;
    case "audio":
      return <AudioPage />;
    case "apps":
      return <AppsPage />;
  }
}

export function Shell() {
  const collapsed = useApp((s) => s.collapsed);
  const route = useApp((s) => s.route);
  const raceOpen = useApp((s) => s.raceOpen);
  const setRace = useApp((s) => s.setRace);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (handleShortcut(e)) {
        e.preventDefault();
      }
    };
    window.addEventListener("keydown", onKey);
    // Alerts from the background watcher (server back, crew joined, ping spike, hot GPU).
    let unlisten: (() => void) | undefined;
    if (isTauri()) {
      void listen<HubEvent>("hub-event", (e) => toast({ tone: e.payload.tone, title: e.payload.title, ...(e.payload.body ? { body: e.payload.body } : {}) })).then((u) => (unlisten = u));
    }
    return () => {
      window.removeEventListener("keydown", onKey);
      unlisten?.();
    };
  }, []);

  return (
    <div
      className="grid h-screen overflow-hidden transition-[grid-template-columns] duration-200"
      style={{ gridTemplateColumns: `${collapsed ? 72 : 232}px 1fr`, gridTemplateRows: "48px 1fr 32px" }}
    >
      <Sidebar />
      <TitleBar />
      {/* key: each page starts at the top. The page wrapper isn't animated, so portals stay put. */}
      <main key={route} className="min-h-0 overflow-auto scroll-thin px-8 py-7">
        <Page />
      </main>
      <StatusBar />
      <CommandPalette />
      <RaceReady open={raceOpen} onClose={() => setRace(false)} />
      <Toaster />
    </div>
  );
}
