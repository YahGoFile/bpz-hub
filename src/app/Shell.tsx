import { useEffect } from "react";
import { Toaster } from "../components/toasts";
import { HomePage } from "../features/home/HomePage";
import { OptimizePage } from "../features/optimize/OptimizePage";
import { SettingsPage } from "../features/settings/SettingsPage";
import { useApp } from "./appStore";
import { CommandPalette } from "./CommandPalette";
import { ComingSoon } from "./ComingSoon";
import { ROUTES, routeById } from "./routes";
import { Sidebar } from "./Sidebar";
import { StatusBar } from "./StatusBar";
import { TitleBar } from "./TitleBar";

/** Ctrl K, Ctrl 1-7, Ctrl , and Ctrl B. Exported for tests. */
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
    default:
      return <ComingSoon route={routeById(route)} />;
  }
}

export function Shell() {
  const collapsed = useApp((s) => s.collapsed);
  const route = useApp((s) => s.route);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (handleShortcut(e)) {
        e.preventDefault();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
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
      <Toaster />
    </div>
  );
}
