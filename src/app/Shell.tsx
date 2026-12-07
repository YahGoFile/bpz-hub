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
import { joinServer } from "../features/fivem/fivemActions";
import { hub } from "../features/hub/api";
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
  const overlayOn = useApp((s) => s.crosshair.enabled || s.crosshair.stats);

  // Show the overlay window while the crosshair or stats corner is on.
  useEffect(() => {
    if (isTauri()) void hub.overlayShow(overlayOn).catch((e) => toast({ tone: "bad", title: "Couldn't show the overlay", body: String(e) }));
  }, [overlayOn]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (handleShortcut(e)) {
        e.preventDefault();
      }
    };
    window.addEventListener("keydown", onKey);
    // Alerts from the background watcher (server back, crew joined, ping spike, hot GPU).
    // Both listeners are removed on unmount (StrictMode mounts twice in dev).
    const stops: Array<() => void> = [];
    let gone = false;
    const keep = (u: () => void) => (gone ? u() : stops.push(u));
    if (isTauri()) {
      // Tray menu and the Ctrl+Shift+X / Ctrl+Alt+X hotkeys.
      void listen<string>("tray-action", (e) => {
        const app = useApp.getState();
        if (e.payload === "join") void joinServer();
        else if (e.payload === "race") app.setRace(true);
        else if (e.payload === "stream") app.setStreamMode(!app.streamMode);
        else if (e.payload === "crosshair") {
          const on = !app.crosshair.enabled;
          app.setCrosshair({ enabled: on });
          toast({ tone: "info", title: on ? "Crosshair on" : "Crosshair off", body: "Ctrl+Shift+X switches it from inside games." });
        } else if (e.payload === "crosshair-next") {
          // The overlay flashes the name, so no toast over the game.
          app.cycleCrosshair();
          if (!useApp.getState().crosshair.enabled) app.setCrosshair({ enabled: true });
        }
      }).then(keep);
      void listen<HubEvent>("hub-event", (e) => toast({ tone: e.payload.tone, title: e.payload.title, ...(e.payload.body ? { body: e.payload.body } : {}) })).then(keep);
    }
    return () => {
      window.removeEventListener("keydown", onKey);
      gone = true;
      stops.forEach((u) => u());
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
