import { useEffect, useMemo, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { Crosshair as CrosshairIcon, ArrowUpCircle, Copy, Dices, EyeOff, Flag, PackagePlus, Wand2, Gauge, HardDrive, History, Palette, Play, Rocket, Route, Search, Sparkles, Stethoscope, Trash2, Wrench, type LucideIcon } from "lucide-react";
import { cleanFivemCache, joinServer } from "../features/fivem/fivemActions";
import { useSpaceFinder } from "../features/space-finder/store";
import { useApp, type ThemeId } from "./appStore";
import { ROUTES } from "./routes";

interface Command {
  group: "Actions" | "Pages" | "Themes";
  title: string;
  hint: string;
  icon: LucideIcon;
  keys?: string;
  run: () => void;
}

export function commandList(): Command[] {
  const app = useApp.getState();
  const sf = useSpaceFinder.getState();
  const openSpace = (tab: Parameters<typeof sf.setTab>[0]) => {
    app.go("optimize");
    app.setOptimizeTab("space");
    sf.setTab(tab);
  };
  const theme = (id: ThemeId, label: string): Command => ({
    group: "Themes",
    title: `${label} theme`,
    hint: "Changes colours straight away",
    icon: Palette,
    run: () => {
      app.setTheme(id);
      app.setPalette(false);
    },
  });
  const page = (route: Parameters<typeof app.go>[0]) => () => app.go(route);
  return [
    { group: "Actions", title: "Join server", hint: "Open FiveM and join your pinned server", icon: Play, run: () => void joinServer() },
    { group: "Actions", title: "Get race-ready", hint: "Check and set up the PC for FiveM (undone when GTA closes)", icon: Flag, run: () => app.setRace(true) },
    { group: "Actions", title: "Clear FiveM cache", hint: "Server downloads only, GTA files stay. Undo for 24 h", icon: Sparkles, run: () => void cleanFivemCache() },
    { group: "Actions", title: "One-click fix", hint: "FiveM stuck on the Rockstar launcher", icon: Wrench, run: page("fivem") },
    { group: "Actions", title: "Crash doctor", hint: "Why FiveM crashed and how to fix it", icon: Stethoscope, run: page("fivem") },
    { group: "Actions", title: "Speed test", hint: "Download, upload and ping", icon: Gauge, run: page("network") },
    { group: "Actions", title: "Lag finder", hint: "Where your ping comes from", icon: Route, run: page("network") },
    { group: "Actions", title: "Pick a game for me", hint: "Suggests what to play tonight", icon: Dices, run: page("games") },
    { group: "Actions", title: app.crosshair.enabled ? "Crosshair off" : "Crosshair on", hint: "Your own crosshair over the game (Ctrl+Shift+X)", icon: CrosshairIcon, run: () => app.setCrosshair({ enabled: !app.crosshair.enabled }) },
    { group: "Actions", title: "Design my crosshair", hint: "Style, colour, size and the stats corner", icon: CrosshairIcon, run: page("settings") },
    { group: "Actions", title: "Install an app", hint: "Search any app, or install a bundle", icon: PackagePlus, run: page("apps") },
    { group: "Actions", title: "Update all apps", hint: "See which apps have updates and update them", icon: ArrowUpCircle, run: page("apps") },
    { group: "Actions", title: "Windows tweaks", hint: "Game Mode, mouse acceleration, GPU scheduling…", icon: Wand2, run: () => { app.go("optimize"); app.setOptimizeTab("tweaks"); } },
    { group: "Actions", title: "Test DNS speed", hint: "Find the fastest DNS and switch to it", icon: Gauge, run: page("network") },
    { group: "Actions", title: app.streamMode ? "Stream mode off" : "Stream mode on", hint: "Hide names and addresses on screen", icon: EyeOff, run: () => app.setStreamMode(!app.streamMode) },
    { group: "Actions", title: "Share my week", hint: "Weekly wrap picture for Discord", icon: Dices, run: page("games") },
    { group: "Actions", title: "Startup apps", hint: "Turn off apps that slow Windows down", icon: Rocket, run: () => { app.go("optimize"); app.setOptimizeTab("startup"); } },
    {
      group: "Actions",
      title: "Scan a drive",
      hint: "Space Finder: see what's using space",
      icon: HardDrive,
      run: () => {
        openSpace("map");
        void sf.startScan();
      },
    },
    { group: "Actions", title: "Quick wins", hint: "Caches, temp files and leftovers you can clear safely", icon: Sparkles, run: () => openSpace("wins") },
    { group: "Actions", title: "Recycle Bin", hint: "See, restore or clear what's in it", icon: Trash2, run: () => openSpace("bin") },
    { group: "Actions", title: "Find duplicates", hint: "Files you have twice", icon: Copy, run: () => openSpace("dupes") },
    {
      group: "Actions",
      title: "Undo history",
      hint: "Everything Wain Hub changed, with Undo",
      icon: History,
      run: () => {
        app.go("optimize");
        app.setOptimizeTab("history");
      },
    },
    ...ROUTES.map(
      (route): Command => ({
        group: "Pages",
        title: route.label,
        hint: route.blurb,
        icon: route.icon,
        keys: `Ctrl ${route.key}`,
        run: () => app.go(route.id),
      }),
    ),
    theme("ice", "Ice"),
    theme("redline", "Redline"),
    theme("vibrant", "Vibrant"),
    theme("toxic", "Toxic"),
    theme("ember", "Ember"),
    theme("violet", "Violet"),
    theme("mono", "Mono"),
  ];
}

export function filterCommands(commands: Command[], query: string): Command[] {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  return commands.filter((c) => words.every((w) => `${c.title} ${c.hint} ${c.group}`.toLowerCase().includes(w)));
}

export function CommandPalette() {
  const { paletteOpen, setPalette } = useApp();
  const [query, setQuery] = useState("");
  const [index, setIndex] = useState(0);
  const input = useRef<HTMLInputElement>(null);
  const results = useMemo(() => (paletteOpen ? filterCommands(commandList(), query) : []), [paletteOpen, query]);

  useEffect(() => {
    if (paletteOpen) {
      setQuery("");
      setIndex(0);
      window.setTimeout(() => input.current?.focus(), 10);
    }
  }, [paletteOpen]);

  if (!paletteOpen) {
    return null;
  }

  const runAt = (i: number) => {
    const command = results[i];
    if (command) {
      setPalette(false);
      command.run();
    }
  };

  let lastGroup = "";
  return createPortal(
    <div className="fixed inset-0 z-50 bg-black/60 backdrop-blur-[2px]" onMouseDown={(e) => e.target === e.currentTarget && setPalette(false)}>
      <div role="dialog" aria-label="Command palette" className="mx-auto mt-[110px] w-[640px] max-w-[calc(100vw-32px)] overflow-hidden rounded-xl border border-line2 bg-raised shadow-[0_24px_64px_rgba(0,0,0,.55)] animate-pop">
        <div className="flex items-center gap-3 border-b border-line px-5 py-4 text-acc">
          <Search size={20} />
          <input
            ref={input}
            value={query}
            onChange={(e) => {
              setQuery(e.target.value);
              setIndex(0);
            }}
            onKeyDown={(e) => {
              if (e.key === "ArrowDown") {
                e.preventDefault();
                setIndex((i) => Math.min(results.length - 1, i + 1));
              } else if (e.key === "ArrowUp") {
                e.preventDefault();
                setIndex((i) => Math.max(0, i - 1));
              } else if (e.key === "Enter") {
                e.preventDefault();
                runAt(index);
              } else if (e.key === "Escape") {
                setPalette(false);
              }
            }}
            placeholder="Type a page or action"
            aria-label="Search pages and actions"
            className="flex-1 bg-transparent text-lg font-semibold text-ink placeholder:text-faint"
            style={{ outline: "none" }}
          />
          <kbd className="rounded-[5px] border border-line2 bg-hover px-1.5 font-mono text-[11px] text-mute">Esc</kbd>
        </div>
        <div className="max-h-[430px] overflow-auto p-2 scroll-thin">
          {results.length === 0 && <p className="px-4 py-8 text-center text-[13px] text-mute">Nothing matches “{query}”. Try “scan”, “recycle” or “theme”.</p>}
          {results.map((command, i) => {
            const header = command.group !== lastGroup ? command.group : null;
            lastGroup = command.group;
            const Icon = command.icon;
            const on = i === index;
            return (
              <div key={`${command.group}-${command.title}`}>
                {header && <div className="px-3 pb-1.5 pt-2.5 text-[10px] font-semibold uppercase tracking-[0.12em] text-faint">{header}</div>}
                <button
                  type="button"
                  onMouseEnter={() => setIndex(i)}
                  onClick={() => runAt(i)}
                  className={`flex w-full items-center gap-3 rounded-md px-3 py-2 text-left ${on ? "bg-soft" : ""}`}
                >
                  <span className={`grid size-8 shrink-0 place-items-center rounded-lg ${on ? "bg-acc text-on" : "bg-hover text-mute"}`}>
                    <Icon size={16} />
                  </span>
                  <span className="flex-1 min-w-0">
                    <b className="block text-[14px] font-medium">{command.title}</b>
                    <small className="block truncate text-xs text-mute">{command.hint}</small>
                  </span>
                  {command.keys && <kbd className="rounded-[5px] border border-line2 bg-hover px-1.5 font-mono text-[11px] text-mute">{command.keys}</kbd>}
                </button>
              </div>
            );
          })}
        </div>
      </div>
    </div>,
    document.body,
  );
}
