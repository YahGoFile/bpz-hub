import { PanelLeft } from "lucide-react";
import { useApp } from "./appStore";
import { ROUTES, type RouteInfo } from "./routes";

function NavItem({ route, collapsed }: { route: RouteInfo; collapsed: boolean }) {
  const { route: current, go } = useApp();
  const active = current === route.id;
  const Icon = route.icon;
  return (
    <button
      type="button"
      onClick={() => go(route.id)}
      title={`${route.label} (Ctrl ${route.key})`}
      aria-current={active ? "page" : undefined}
      className={`relative flex h-10 w-full items-center gap-3 rounded-md text-left font-medium whitespace-nowrap ${
        collapsed ? "justify-center" : "px-3"
      } ${active ? "bg-soft text-ink" : "text-mute hover:bg-hover hover:text-ink"}`}
    >
      {active && <i className="absolute left-0 top-[11px] h-[18px] w-[3px] rounded-sm bg-acc" aria-hidden />}
      <Icon size={18} className={active ? "text-acc" : ""} />
      {!collapsed && (
        <>
          <span className="flex-1">{route.label}</span>
          <kbd className="font-mono text-[11px] text-faint">{route.key}</kbd>
        </>
      )}
    </button>
  );
}

export function Sidebar() {
  const { collapsed, toggleSidebar } = useApp();
  const main = ROUTES.filter((r) => r.id !== "settings");
  const settings = ROUTES.find((r) => r.id === "settings");
  return (
    <aside className="row-span-2 flex flex-col overflow-hidden border-r border-line bg-side">
      <div data-tauri-drag-region className={`flex h-12 shrink-0 items-center gap-2.5 ${collapsed ? "justify-center" : "pl-5 pr-3"}`}>
        <div className="grid size-7 shrink-0 place-items-center rounded-[7px] bg-acc text-on font-display text-[19px] font-bold leading-none">W</div>
        {!collapsed && (
          <>
            <div data-tauri-drag-region className="flex-1 whitespace-nowrap font-display text-[22px] font-bold leading-none">
              WAIN<small className="ml-1 font-sans text-[10px] font-semibold tracking-[0.12em] text-mute">HUB</small>
            </div>
            <button type="button" onClick={toggleSidebar} aria-label="Collapse sidebar (Ctrl B)" className="grid size-8 place-items-center rounded-md text-faint hover:bg-hover hover:text-ink">
              <PanelLeft size={16} />
            </button>
          </>
        )}
      </div>
      <nav aria-label="Sections" className={`flex flex-col gap-0.5 py-2 ${collapsed ? "px-3" : "px-3"}`}>
        {main.map((route) => (
          <NavItem key={route.id} route={route} collapsed={collapsed} />
        ))}
      </nav>
      <div className="flex-1" />
      <div className="flex flex-col gap-1 px-3 pb-3">
        {collapsed && (
          <button type="button" onClick={toggleSidebar} aria-label="Expand sidebar (Ctrl B)" className="grid h-10 place-items-center rounded-md text-faint hover:bg-hover hover:text-ink">
            <PanelLeft size={16} />
          </button>
        )}
        {settings && <NavItem route={settings} collapsed={collapsed} />}
        <div className={`flex items-center gap-2.5 pt-2 ${collapsed ? "justify-center" : "px-3"}`}>
          <div className="grid size-[30px] shrink-0 place-items-center rounded-full bg-soft font-semibold text-acc">R</div>
          {!collapsed && (
            <div className="leading-tight">
              <b className="block text-[13px] font-medium">Ray</b>
              <small className="text-xs text-faint">Wain Hub 0.1.0</small>
            </div>
          )}
        </div>
      </div>
    </aside>
  );
}
