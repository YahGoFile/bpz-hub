import { useEffect, useState, type ReactNode } from "react";
import { ArrowRight, Flag, GripVertical, HardDrive, History, Play, Sparkles, Trash2, Zap } from "lucide-react";
import { BigNumber, Button, Card, Chip, ProgressBar, Skeleton } from "../../components/ui";
import { Bars, Sparkline, countdown, usePoll } from "../../components/kit";
import { useApp } from "../../app/appStore";
import { formatBytes, percent } from "../../lib/format";
import { api } from "../space-finder/api";
import { useSpaceFinder } from "../space-finder/store";
import type { DriveInfo } from "../space-finder/types";
import { hub, utcOffset } from "../hub/api";
import type { FivemOverview, StatsSnapshot, TargetStatus } from "../hub/types";
import { RaceReady } from "../fivem/RaceReady";
import { cleanFivemCache, joinServer } from "../fivem/fivemActions";

function greeting(hour: number): string {
  return hour < 12 ? "Morning" : hour < 18 ? "Afternoon" : "Evening";
}

const DAYS = ["M", "T", "W", "T", "F", "S", "S"];

export function HomePage() {
  const { go, setOptimizeTab, homeOrder, setHomeOrder } = useApp();
  const [drives, setDrives] = useState<DriveInfo[] | null>(null);
  const [binBytes, setBinBytes] = useState<number | null>(null);
  const [fivem, setFivem] = useState<FivemOverview | null>(null);
  const [stats, setStats] = useState<StatsSnapshot | null>(null);
  const [pings, setPings] = useState<TargetStatus[] | null>(null);
  const [race, setRace] = useState(false);
  const [dragging, setDragging] = useState<string | null>(null);

  useEffect(() => {
    api.drives().then(setDrives).catch(() => setDrives([]));
    api.recycleList().then((bin) => setBinBytes(bin.summary.bytes)).catch(() => setBinBytes(null));
  }, []);
  usePoll(async () => setFivem(await hub.fivem(utcOffset())), 20_000);
  usePoll(async () => setStats(await hub.stats()), 3000);
  usePoll(async () => setPings(await hub.pings()), 30_000);

  const openSpace = (tab: Parameters<ReturnType<typeof useSpaceFinder.getState>["setTab"]>[0]) => {
    go("optimize");
    setOptimizeTab("space");
    useSpaceFinder.getState().setTab(tab);
  };
  const now = Math.floor(Date.now() / 1000);
  const s = fivem?.server;

  const cards: Record<string, { span: string; node: ReactNode }> = {
    server: {
      span: "xl:col-span-2",
      node: (
        <Card highlighted={!!s?.online} className="h-full gap-3">
          <div className="flex items-center gap-2">
            <span className={`label-caps flex-1 ${s?.online ? "text-hi-mute" : ""}`}>{fivem?.serverCode ? (s?.online ? "Online now" : "Offline or restarting") : "FiveM"}</span>
            {fivem && fivem.crewOnline.length > 0 && <span className="rounded-full bg-hi-ink/15 px-2 py-0.5 text-[11px] font-semibold">{fivem.crewOnline.length} crew on</span>}
          </div>
          {!fivem ? (
            <Skeleton className="h-20 rounded-md" />
          ) : !fivem.serverCode ? (
            <>
              <p className="text-[13px] text-mute">Pin Metro Networks to see players, ping and restarts here.</p>
              <Button look="primary" className="self-start" onClick={() => go("fivem")}>
                Pin your server
              </Button>
            </>
          ) : (
            <>
              <h2 className="truncate text-2xl font-bold tracking-tight">{s?.name ?? fivem.serverCode}</h2>
              <div className="flex flex-wrap items-end gap-6">
                <BigNumber value={s?.online ? String(s.players) : "–"} unit={s?.online ? `/ ${s.maxPlayers}` : undefined} size="m" />
                <BigNumber value={s?.pingMs ? String(Math.round(s.pingMs)) : "–"} unit="ms" size="m" />
                {fivem.nextRestart && <span className={`text-xs ${s?.online ? "text-hi-mute" : "text-mute"}`}>Restart in {countdown(fivem.nextRestart - now)}</span>}
              </div>
              <div className="mt-auto flex gap-2">
                <Button look={s?.online ? "onHighlight" : "primary"} icon={<Play size={16} />} disabled={!s?.online} onClick={() => void joinServer()}>
                  JOIN
                </Button>
                <Button look={s?.online ? "onHighlight" : "secondary"} onClick={() => go("fivem")}>
                  Open FiveM
                </Button>
              </div>
            </>
          )}
        </Card>
      ),
    },
    race: {
      span: "",
      node: (
        <button type="button" onClick={() => setRace(true)} className="group flex h-full flex-col gap-3 rounded-lg border border-line bg-card p-5 text-left hover:border-acc">
          <span className="grid size-11 place-items-center rounded-xl bg-soft text-acc">
            <Flag size={20} />
          </span>
          <b className="text-lg font-semibold">Get race-ready</b>
          <small className="text-xs text-mute">Checks driver, ping, cache and mods, then sets your PC up for FiveM. All undone when GTA closes.</small>
          <ArrowRight size={16} className="mt-auto text-faint group-hover:text-acc" />
        </button>
      ),
    },
    pc: {
      span: "",
      node: (
        <Card className="h-full cursor-pointer gap-3 hover:border-line2" >
          <button type="button" onClick={() => go("pc-stats")} className="flex flex-col gap-3 text-left">
            <span className="label-caps">PC now</span>
            {stats ? (
              <div className="grid grid-cols-2 gap-3">
                <div>
                  <small className="text-xs text-mute">CPU</small>
                  <BigNumber value={String(Math.round(stats.cpu))} unit="%" size="s" />
                </div>
                <div>
                  <small className="text-xs text-mute">GPU</small>
                  <BigNumber value={stats.gpu ? String(Math.round(stats.gpu.usage)) : "–"} unit="%" size="s" />
                </div>
                <div>
                  <small className="text-xs text-mute">GPU temp</small>
                  <BigNumber value={stats.gpu?.temp ? String(Math.round(stats.gpu.temp)) : "–"} unit="°C" size="s" />
                </div>
                <div>
                  <small className="text-xs text-mute">RAM</small>
                  <BigNumber value={(stats.ramUsed / 1e9).toFixed(1)} unit="GB" size="s" />
                </div>
              </div>
            ) : (
              <Skeleton className="h-24 rounded-md" />
            )}
          </button>
        </Card>
      ),
    },
    network: {
      span: "",
      node: (
        <Card className="h-full gap-3">
          <button type="button" onClick={() => go("network")} className="flex flex-col gap-2 text-left">
            <span className="label-caps">Ping</span>
            {!pings && <Skeleton className="h-20 rounded-md" />}
            {pings?.slice(0, 3).map((t) => (
              <div key={t.target.address} className="flex items-center gap-2 text-[13px]">
                <span className="min-w-0 flex-1 truncate">{t.target.name}</span>
                <Sparkline values={t.history.slice(-30).map(([, p]) => p)} width={70} height={20} />
                <span className="w-14 text-right font-mono text-xs">{t.last !== null ? `${Math.round(t.last)} ms` : "–"}</span>
              </div>
            ))}
          </button>
        </Card>
      ),
    },
    drives: {
      span: "",
      node: (
        <Card className="h-full gap-3">
          <span className="label-caps">Drives</span>
          {drives === null && <Skeleton className="h-20 rounded-md" />}
          {drives?.map((drive) => {
            const usedPct = percent(drive.total - drive.free, drive.total);
            return (
              <button key={drive.root} type="button" onClick={() => openSpace("map")} className="flex flex-col gap-1 text-left">
                <span className="flex items-center gap-2 text-[13px]">
                  <HardDrive size={14} className="text-acc" />
                  <b className="flex-1 truncate font-medium">
                    {drive.root.replace(/\\$/, "")} {drive.label}
                  </b>
                  <span className="font-mono text-xs text-mute">{formatBytes(drive.free)} free</span>
                </span>
                <ProgressBar value={usedPct / 100} tone={usedPct >= 90 ? "warn" : "accent"} />
              </button>
            );
          })}
        </Card>
      ),
    },
    actions: {
      span: "xl:col-span-2",
      node: (
        <div className="grid h-full grid-cols-2 gap-3">
          {[
            { icon: Sparkles, title: "Clear FiveM cache", hint: "Keeps GTA files, Undo 24 h", run: () => void cleanFivemCache() },
            { icon: Zap, title: "Quick wins", hint: "Caches and leftovers", run: () => openSpace("wins") },
            { icon: Trash2, title: "Recycle Bin", hint: binBytes === null ? "Restore or clear it" : `${formatBytes(binBytes)} in it`, run: () => openSpace("bin") },
            { icon: History, title: "Undo history", hint: "Every change, with Undo", run: () => { go("optimize"); setOptimizeTab("history"); } },
          ].map(({ icon: Icon, title, hint, run }) => (
            <button key={title} type="button" onClick={run} className="group flex items-center gap-3 rounded-lg border border-line bg-card p-4 text-left hover:border-acc">
              <span className="grid size-10 place-items-center rounded-lg bg-soft text-acc">
                <Icon size={18} />
              </span>
              <span className="min-w-0 flex-1">
                <b className="block truncate font-medium">{title}</b>
                <small className="block truncate text-xs text-mute">{hint}</small>
              </span>
            </button>
          ))}
        </div>
      ),
    },
    week: {
      span: "",
      node: (
        <Card className="h-full gap-3">
          <div className="flex items-center gap-2">
            <span className="label-caps flex-1">Your Metro week</span>
            {fivem && fivem.week.streak > 1 && <Chip tone="accent">{fivem.week.streak} days</Chip>}
          </div>
          {fivem ? (
            <>
              <BigNumber value={fivem.week.hours.toFixed(1)} unit="h" size="m" />
              <Bars values={fivem.week.perDay} labels={DAYS} highlight={(new Date().getDay() + 6) % 7} height={40} />
            </>
          ) : (
            <Skeleton className="h-20 rounded-md" />
          )}
        </Card>
      ),
    },
  };

  const move = (from: string, to: string) => {
    if (from === to) return;
    const order = homeOrder.filter((c) => c !== from);
    order.splice(order.indexOf(to), 0, from);
    setHomeOrder(order);
  };

  return (
    <div className="flex flex-col gap-6 animate-in">
      <div className="flex items-end gap-4">
        <div className="flex-1">
          <h1 className="text-[28px] font-bold tracking-tight">{greeting(new Date().getHours())}, Ray</h1>
          <p className="text-[13px] text-mute">Drag the cards by their handle to put them in your order.</p>
        </div>
        <Button look="primary" icon={<Flag size={16} />} onClick={() => setRace(true)}>
          Get race-ready
        </Button>
      </div>
      <div className="grid grid-cols-1 gap-4 md:grid-cols-2 xl:grid-cols-4">
        {homeOrder.map((id) => {
          const card = cards[id];
          if (!card) return null;
          return (
            <div
              key={id}
              className={`group relative ${card.span} ${dragging === id ? "opacity-40" : ""}`}
              onDragOver={(e) => e.preventDefault()}
              onDrop={(e) => {
                e.preventDefault();
                const from = e.dataTransfer.getData("text/plain");
                if (from) move(from, id);
                setDragging(null);
              }}
            >
              {card.node}
              <span
                draggable
                onDragStart={(e) => {
                  e.dataTransfer.setData("text/plain", id);
                  setDragging(id);
                }}
                onDragEnd={() => setDragging(null)}
                title="Drag to move"
                aria-label={`Move ${id} card`}
                className="absolute right-2 top-2 cursor-grab rounded p-1 text-faint opacity-0 transition group-hover:opacity-100 hover:bg-hover"
              >
                <GripVertical size={14} />
              </span>
            </div>
          );
        })}
      </div>
      <RaceReady open={race} onClose={() => setRace(false)} />
    </div>
  );
}
