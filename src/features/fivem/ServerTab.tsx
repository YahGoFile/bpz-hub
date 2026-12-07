import { useEffect, useMemo, useState } from "react";
import { BellOff, BellRing, Clock, Flag, Link2, Play, RefreshCw, Rocket, Sparkles, UserPlus, Users, Wrench, X } from "lucide-react";
import { BigNumber, Button, Card, Chip, Dialog, Skeleton } from "../../components/ui";
import { Bars, LoadError, Sparkline, Toggle, countdown, errorText, usePoll, useLoad } from "../../components/kit";
import { toast } from "../../components/toasts";
import { timeAgo } from "../../lib/format";
import { hub, utcOffset } from "../hub/api";
import type { FivemOverview, ServerStatus } from "../hub/types";
import { cleanFivemCache, joinServer } from "./fivemActions";
import { RaceReady } from "./RaceReady";
import { Badges, Heatmap } from "./InsightsRow";
import { useApp } from "../../app/appStore";

const DAYS = ["M", "T", "W", "T", "F", "S", "S"];
const clock = (mins: number) => {
  const d = new Date();
  d.setHours(Math.floor(mins / 60), mins % 60, 0, 0);
  return d.toLocaleTimeString([], { hour: "numeric", minute: "2-digit" }).toLowerCase();
};

/** Paste any link: shows "Found: <name>" before adding, so it's obvious it worked. */
function AddServer({ onDone }: { onDone: () => void }) {
  const [input, setInput] = useState("");
  const [found, setFound] = useState<ServerStatus | null>(null);
  const [looking, setLooking] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    setFound(null);
    setError(null);
    const value = input.trim();
    if (value.length < 4) return;
    let alive = true;
    setLooking(true);
    const timer = window.setTimeout(() => {
      hub
        .fivemLookup(value)
        .then((s) => alive && setFound(s))
        .catch((e) => alive && setError(errorText(e)))
        .finally(() => alive && setLooking(false));
    }, 600);
    return () => {
      alive = false;
      window.clearTimeout(timer);
      setLooking(false);
    };
  }, [input]);

  const save = async () => {
    setSaving(true);
    try {
      const s = await hub.fivemSetServer(input);
      toast({ tone: "good", title: `Added ${s.name}` });
      setInput("");
      onDone();
    } catch (e) {
      toast({ tone: "bad", title: "Couldn't add that server", body: errorText(e) });
    } finally {
      setSaving(false);
    }
  };
  return (
    <div className="flex flex-col gap-2">
      <div className="flex gap-2">
        <input value={input} onChange={(e) => setInput(e.target.value)} onKeyDown={(e) => e.key === "Enter" && found && void save()} placeholder="cfx.re/join/abc123, abc123 or 1.2.3.4:30120" aria-label="Server link, code or IP" className="h-10 flex-1 rounded-md border border-line bg-card px-3 font-mono text-[13px]" />
        <Button look="primary" icon={<Link2 size={16} />} disabled={!found || saving} onClick={() => void save()}>
          {saving ? "Adding…" : "Add server"}
        </Button>
      </div>
      {looking && <small className="text-xs text-mute">Looking it up…</small>}
      {found && (
        <div className="flex items-center gap-3 rounded-md border border-acc/50 bg-soft px-3 py-2">
          <span className="size-2 rounded-full bg-good" />
          <span className="min-w-0 flex-1">
            <b className="block truncate text-[13px] font-medium">Found: {found.name}</b>
            <small className="text-xs text-mute">
              {found.players}/{found.maxPlayers || "?"} players{found.pingMs !== null ? ` · ${Math.round(found.pingMs)} ms` : ""}
            </small>
          </span>
        </div>
      )}
      {error && !looking && <small className="text-xs text-bad">{error}</small>}
      <small className="text-xs text-faint">Works with the cfx.re/join link, the code on its own, "connect …" from the F8 console, the servers.fivem.net page link, or IP:port.</small>
    </div>
  );
}

export function ServerTab() {
  const overview = useLoad(() => hub.fivem(utcOffset()));
  const [race, setRace] = useState(false);
  const [editing, setEditing] = useState(false);
  const [fix, setFix] = useState<string[] | null>(null);
  const [fixBusy, setFixBusy] = useState(false);
  const [crewName, setCrewName] = useState("");
  const [who, setWho] = useState("");
  const [now, setNow] = useState(() => Math.floor(Date.now() / 1000));
  const stream = useApp((x) => x.streamMode);
  /** Stream mode: names become "Player 12", crew becomes "Crew 1". */
  const hide = (name: string, i: number, what = "Player") => (stream ? `${what} ${i + 1}` : name);

  usePoll(async () => {
    setNow(Math.floor(Date.now() / 1000));
    const next = await hub.fivem(utcOffset());
    overview.set(next);
  }, 15_000);

  const refresh = async () => {
    try {
      await hub.fivemRefresh();
      await overview.reload();
    } catch (e) {
      toast({ tone: "bad", title: "Couldn't reach the server list", body: errorText(e) });
    }
  };

  const saveSettings = async (change: (s: Awaited<ReturnType<typeof hub.settings>>) => void) => {
    const s = await hub.settings();
    change(s);
    await hub.saveSettings(s);
    await overview.reload();
  };

  const [slotWatch, setSlotWatch] = useState(false);
  useEffect(() => {
    void hub.slotWatching().then(setSlotWatch).catch(() => undefined);
  }, []);
  // The watcher turns it off itself once a slot opens; keep the button in step.
  usePoll(async () => setSlotWatch(await hub.slotWatching()), 5_000);
  const toggleSlot = async () => {
    try {
      const on = await hub.slotWatch(!slotWatch);
      setSlotWatch(on);
      if (on) toast({ tone: "info", title: "Waiting for a slot", body: "Keep Wain Hub open (the tray is fine)." });
    } catch (e) {
      toast({ tone: "bad", title: "Couldn't start watching", body: errorText(e) });
    }
  };

  const startFix = async () => setFix(await hub.fixPlan());
  const runFix = async () => {
    setFixBusy(true);
    try {
      const closed = await hub.fixClose();
      await cleanFivemCache();
      await hub.fivemLaunch();
      toast({ tone: "good", title: "Fixed and relaunching", body: `${closed} FiveM/Rockstar programs closed, cache cleared, FiveM starting.` });
      setFix(null);
    } catch (e) {
      toast({ tone: "bad", title: "One-click fix stopped", body: errorText(e) });
    } finally {
      setFixBusy(false);
    }
  };

  const data: FivemOverview | null = overview.data;
  const s = data?.server ?? null;
  const players = useMemo(() => {
    const q = who.trim().toLowerCase();
    return (s?.playerList ?? []).filter((p) => !q || p.name.toLowerCase().includes(q)).slice(0, 60);
  }, [s, who]);

  if (overview.state === "loading") {
    return (
      <div className="grid grid-cols-[2fr_1fr] gap-4">
        <Skeleton className="h-[260px] rounded-lg" />
        <Skeleton className="h-[260px] rounded-lg" />
      </div>
    );
  }
  if (!data) return <LoadError error={overview.error ?? ""} onRetry={() => void overview.reload()} />;

  if (!data.serverCode || editing) {
    return (
      <Card className="max-w-[720px]">
        <div>
          <h2 className="text-lg font-semibold">{editing ? "Add another server" : "Add your server"}</h2>
          <p className="text-[13px] text-mute">Paste any FiveM server's link. Wain Hub reads its real name, then shows players, ping and restarts, and joins you in one click.</p>
        </div>
        <AddServer onDone={() => { setEditing(false); void overview.reload(); }} />
        {editing && (
          <Button look="ghost" className="self-start" onClick={() => setEditing(false)}>
            Cancel
          </Button>
        )}
      </Card>
    );
  }

  const fill = s && s.maxPlayers > 0 ? s.players / s.maxPlayers : 0;
  const untilRestart = data.nextRestart ? data.nextRestart - now : null;

  return (
    <div className="flex flex-col gap-4">
      {data.servers.length > 1 && (
        <div role="radiogroup" aria-label="Saved servers" className="flex flex-wrap items-center gap-2">
          {data.servers.map((sv) => {
            const on = sv.id === data.serverCode;
            return (
              <span key={sv.id} className={`flex items-center rounded-full border ${on ? "border-acc bg-soft" : "border-line bg-card"}`}>
                <button
                  type="button"
                  role="radio"
                  aria-checked={on}
                  onClick={() => !on && void hub.fivemPin(sv.id).then(() => overview.reload()).catch((e) => toast({ tone: "bad", title: "Couldn't switch", body: errorText(e) }))}
                  className={`h-8 pl-3 pr-2 text-[13px] ${on ? "text-ink" : "text-mute hover:text-ink"}`}
                >
                  {sv.name}
                </button>
                <button type="button" aria-label={`Forget ${sv.name}`} onClick={() => void hub.fivemForget(sv.id).then(() => overview.reload())} className="pr-2.5 text-faint hover:text-bad">
                  <X size={13} />
                </button>
              </span>
            );
          })}
        </div>
      )}
      <div className="grid grid-cols-1 gap-4 xl:grid-cols-[minmax(0,2fr)_minmax(0,1fr)]">
        {/* Server card */}
        <Card highlighted={!!s?.online} className="gap-5">
          <div className="flex items-start gap-3">
            <div className="min-w-0 flex-1">
              <div className="flex items-center gap-2">
                <span className={`size-2.5 rounded-full ${s?.online ? "bg-hi-ink" : "bg-bad"}`} />
                <span className={`label-caps`}>{s?.online ? "Online" : data.serverError ? "Can't reach the server list" : "Offline or restarting"}</span>
              </div>
              <h2 className="mt-1 truncate text-2xl font-bold tracking-tight">{s?.name ?? "Your server"}</h2>
              {s?.description && <p className={`truncate text-[13px] ${s.online ? "text-hi-mute" : "text-mute"}`}>{s.description}</p>}
            </div>
            <Button look={s?.online ? "onHighlight" : "secondary"} size="s" icon={<RefreshCw size={14} />} onClick={() => void refresh()}>
              Refresh
            </Button>
          </div>
          {s?.online ? (
            <>
              <div className="flex flex-wrap items-end gap-8">
                <div>
                  <span className="label-caps">Players</span>
                  <BigNumber value={String(s.players)} unit={`/ ${s.maxPlayers}`} size="l" />
                </div>
                <div>
                  <span className="label-caps">Ping</span>
                  <BigNumber value={s.pingMs !== null ? String(Math.round(s.pingMs)) : "–"} unit="ms" size="l" />
                </div>
                <div>
                  <span className="label-caps">Build</span>
                  <BigNumber value={s.gameBuild ?? "–"} size="m" />
                </div>
                <div className="min-w-[120px] flex-1">
                  <div className="h-2 overflow-hidden rounded-full bg-hi-ink/20">
                    <div className="h-full rounded-full bg-hi-ink" style={{ width: `${Math.round(fill * 100)}%` }} />
                  </div>
                  <small className="text-xs text-hi-mute">{fill >= 0.95 ? "Full: expect a queue" : `${Math.round(fill * 100)}% full`}</small>
                </div>
              </div>
              {s.pureNote && <p className="rounded-md bg-hi-ink/10 px-3 py-2 text-[13px]">{s.pureNote}</p>}
              <div className="flex flex-wrap gap-2">
                <Button look="onHighlight" icon={<Play size={16} />} onClick={() => void joinServer()} className="min-w-[160px]">
                  JOIN
                </Button>
                <Button look="onHighlight" icon={<Flag size={16} />} onClick={() => setRace(true)}>
                  Get race-ready
                </Button>
                {(s.maxPlayers > 0 && s.players >= s.maxPlayers) || slotWatch ? (
                  <Button look="onHighlight" icon={slotWatch ? <BellOff size={16} /> : <BellRing size={16} />} onClick={() => void toggleSlot()}>
                    {slotWatch ? "Stop waiting for a slot" : "Tell me when there's a slot"}
                  </Button>
                ) : null}
              </div>
              {slotWatch && (
                <p className="text-[13px] text-hi-mute">
                  Watching every 10 seconds. {data.autoJoin ? "Auto-join is on, so FiveM opens and joins you the moment a slot frees up." : "You'll get a heads-up the moment a slot frees up."}
                </p>
              )}
            </>
          ) : (
            <div className="flex flex-col gap-3">
              <p className="text-[13px] text-mute">{data.serverError ?? "The server isn't in FiveM's list right now. That's usually a restart. Restart watch checks every 5 seconds and tells you the moment it's back."}</p>
              <label className="flex items-center gap-3">
                <Toggle on={data.autoJoin} onChange={(v) => void saveSettings((x) => (x.autoJoin = v))} label="Join automatically when it's back" />
                <span className="text-[13px]">Join me automatically when it's back</span>
              </label>
            </div>
          )}
          {stream && <span className={`text-xs ${s?.online ? "text-hi-mute" : "text-faint"}`}>Stream mode: names and addresses hidden.</span>}
          <button type="button" onClick={() => setEditing(true)} className={`self-start text-xs underline-offset-2 hover:underline ${s?.online ? "text-hi-mute" : "text-faint"}`}>
            Add another server
          </button>
        </Card>

        {/* Restart watch */}
        <Card className="gap-3">
          <div className="flex items-center gap-2">
            <Clock size={16} className="text-acc" />
            <h3 className="flex-1 font-semibold">Restart watch</h3>
            <Toggle on={data.autoJoin} onChange={(v) => void saveSettings((x) => (x.autoJoin = v))} label="Auto-join after restarts" />
          </div>
          {untilRestart !== null ? (
            <>
              <span className="label-caps">Next restart in</span>
              <BigNumber value={countdown(untilRestart)} size="m" />
              <p className="text-xs text-mute">Usually at {data.restartSchedule.map(clock).join(" and ")}. Learned from what Wain Hub has seen.</p>
            </>
          ) : (
            <p className="text-[13px] text-mute">Learning when the server restarts. After it's seen the same restart time on two days, the countdown shows here.</p>
          )}
          <p className="text-xs text-mute">{data.autoJoin ? "Auto-join is on: when the server comes back, FiveM opens and joins you." : "Turn on auto-join to be first in after a restart."}</p>
          {data.players24h.length > 4 && (
            <div className="mt-auto">
              <span className="label-caps">Players, last 24 h</span>
              <Sparkline values={data.players24h.map(([, p]) => p)} width={300} height={44} />
            </div>
          )}
        </Card>
      </div>

      <div className="grid grid-cols-1 gap-4 xl:grid-cols-3">
        {/* Crew radar */}
        <Card className="gap-3">
          <div className="flex items-center gap-2">
            <Users size={16} className="text-acc" />
            <h3 className="flex-1 font-semibold">Crew radar</h3>
            <Chip tone={data.crewOnline.length ? "good" : "neutral"}>{data.crewOnline.length} on</Chip>
          </div>
          <ul className="flex flex-col gap-1">
            {data.crew.map((c, ci) => {
              const on = data.crewOnline.some((x) => x.toLowerCase() === c.toLowerCase());
              return (
                <li key={c} className="flex items-center gap-2 text-[13px]">
                  <i className={`size-2 rounded-full ${on ? "bg-good" : "bg-hover"}`} />
                  <span className="flex-1">{hide(c, ci, "Crew")}</span>
                  <span className="text-xs text-mute">{on ? "Online" : "Offline"}</span>
                  <button type="button" aria-label={`Remove ${c}`} onClick={() => void saveSettings((x) => (x.crew = x.crew.filter((n) => n !== c)))} className="text-faint hover:text-bad">
                    <X size={14} />
                  </button>
                </li>
              );
            })}
            {data.crew.length === 0 && <li className="text-xs text-faint">Add friends by their in-game name. You'll get a toast when one joins.</li>}
          </ul>
          <div className="mt-auto flex gap-2">
            <input value={crewName} onChange={(e) => setCrewName(e.target.value)} onKeyDown={(e) => e.key === "Enter" && crewName.trim() && void saveSettings((x) => { x.crew = [...new Set([...x.crew, crewName.trim()])]; }).then(() => setCrewName(""))} placeholder="Name in game" aria-label="Crew member name" className="h-9 min-w-0 flex-1 rounded-md border border-line bg-card px-3 text-[13px]" />
            <Button icon={<UserPlus size={15} />} disabled={!crewName.trim()} onClick={() => void saveSettings((x) => { x.crew = [...new Set([...x.crew, crewName.trim()])]; }).then(() => setCrewName(""))}>
              Add
            </Button>
          </div>
          {s?.online && s.playerList === null && <small className="text-xs text-faint">This server hides its player list, so the radar can't see who's on.</small>}
        </Card>

        {/* Your week */}
        <Card className="gap-3">
          <div className="flex items-center gap-2">
            <Rocket size={16} className="text-acc" />
            <h3 className="flex-1 font-semibold">Your FiveM week</h3>
            {data.week.streak > 1 && <Chip tone="accent">{data.week.streak} day streak</Chip>}
          </div>
          <div className="flex gap-6">
            <BigNumber value={data.week.hours.toFixed(1)} unit="h" size="m" />
            <div className="flex flex-col justify-center text-xs text-mute">
              <span>{data.week.sessions} sessions</span>
              <span>Longest {Math.floor(data.week.longestMins / 60)} h {data.week.longestMins % 60} min</span>
            </div>
          </div>
          <Bars values={data.week.perDay} labels={DAYS} highlight={(new Date().getDay() + 6) % 7} height={56} />
        </Card>

        {/* Tools */}
        <Card className="gap-3">
          <div className="flex items-center gap-2">
            <Wrench size={16} className="text-acc" />
            <h3 className="flex-1 font-semibold">Quick fixes</h3>
          </div>
          <button type="button" onClick={() => void cleanFivemCache()} className="flex items-center gap-3 rounded-md border border-line p-3 text-left hover:border-acc">
            <Sparkles size={18} className="text-acc" />
            <span className="flex-1">
              <b className="block text-[13px] font-medium">Smart cache clean</b>
              <small className="text-xs text-mute">Server downloads only. GTA files stay. Undo for 24 h.</small>
            </span>
          </button>
          <button type="button" onClick={() => void startFix()} className="flex items-center gap-3 rounded-md border border-line p-3 text-left hover:border-acc">
            <Wrench size={18} className="text-acc" />
            <span className="flex-1">
              <b className="block text-[13px] font-medium">One-click fix</b>
              <small className="text-xs text-mute">Stuck on "Waiting on the Rockstar Games Launcher"? Closes it all, clears cache, relaunches.</small>
            </span>
          </button>
          <Button icon={<Play size={16} />} onClick={() => void hub.fivemLaunch().catch((e) => toast({ tone: "bad", title: "Couldn't start FiveM", body: errorText(e) }))}>
            Start FiveM
          </Button>
        </Card>
      </div>

      <div className="grid grid-cols-1 gap-4 xl:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
        <Heatmap />
        <Badges />
      </div>

      {/* Who's on */}
      {s?.online && s.playerList && (
        <Card className="gap-3">
          <div className="flex items-center gap-3">
            <h3 className="flex-1 font-semibold">Who's on ({s.playerList.length})</h3>
            <input value={who} onChange={(e) => setWho(e.target.value)} placeholder="Find a player" aria-label="Find a player" className="h-8 w-[220px] rounded-md border border-line bg-card px-3 text-[13px]" />
          </div>
          <div className="grid grid-cols-[repeat(auto-fill,minmax(190px,1fr))] gap-x-4 gap-y-1">
            {players.map((p, pi) => (
              <div key={p.id} className="flex items-center gap-2 truncate text-[13px]">
                <span className="flex-1 truncate">{hide(p.name, pi)}</span>
                <span className="font-mono text-[11px] text-faint">{p.ping} ms</span>
              </div>
            ))}
          </div>
          <small className="text-xs text-faint">Checked {timeAgo(s.checkedAt, now)} from FiveM's public server list.</small>
        </Card>
      )}

      <RaceReady open={race} onClose={() => setRace(false)} />
      <Dialog
        open={fix !== null}
        title="One-click fix"
        description="Closes FiveM, GTA and Rockstar's launcher, clears FiveM's server downloads (Undo for 24 h) and starts FiveM again."
        icon={<Wrench size={18} />}
        onClose={() => setFix(null)}
        footer={
          <>
            <span className="flex-1" />
            <Button look="ghost" onClick={() => setFix(null)}>
              Cancel
            </Button>
            <Button look="primary" disabled={fixBusy} onClick={() => void runFix()}>
              {fixBusy ? "Fixing…" : "Fix it"}
            </Button>
          </>
        }
      >
        {fix && fix.length > 0 ? (
          <>
            <span className="label-caps">These will be closed</span>
            <ul className="flex flex-col gap-1 font-mono text-[13px]">
              {fix.map((n) => (
                <li key={n}>{n}</li>
              ))}
            </ul>
          </>
        ) : (
          <p className="text-[13px] text-mute">Nothing from FiveM or Rockstar is running, so it'll just clear the cache and start FiveM.</p>
        )}
      </Dialog>
    </div>
  );
}

