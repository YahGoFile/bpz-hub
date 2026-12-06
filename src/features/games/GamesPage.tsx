import { useEffect, useMemo, useState } from "react";
import { Dices, FolderOpen, Gamepad2, Play, Plus, Search, Settings2, Trash2, Undo2 } from "lucide-react";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { Button, Card, Chip, Dialog, Skeleton, StateMessage } from "../../components/ui";
import { LoadError, PageHead, Toggle, errorText, formatMins, useLoad } from "../../components/kit";
import { toast } from "../../components/toasts";
import { formatBytes, timeAgo } from "../../lib/format";
import { isTauri } from "../../lib/tauri";
import { hub } from "../hub/api";
import type { Game, GameProfile, PowerPlan } from "../hub/types";
import { WeeklyWrapCard } from "./WeeklyWrap";

/** Gradient + initials when there's no cover art (decided 2026-11-28). */
function Cover({ game }: { game: Game }) {
  const [src, setSrc] = useState<string | null>(null);
  useEffect(() => {
    let alive = true;
    if (game.cover) hub.cover(game.cover).then((s) => alive && setSrc(s)).catch(() => undefined);
    return () => {
      alive = false;
    };
  }, [game.cover]);
  const hue = [...game.name].reduce((h, c) => (h * 31 + c.charCodeAt(0)) % 360, 7);
  const initials = game.name.split(/\s+/).filter((w) => /^[A-Za-z0-9]/.test(w)).slice(0, 2).map((w) => w[0]).join("").toUpperCase();
  return src ? (
    <img src={src} alt="" className="aspect-[2/3] w-full rounded-md object-cover" />
  ) : (
    <div className="grid aspect-[2/3] w-full place-items-center rounded-md" style={{ background: `linear-gradient(150deg, hsl(${hue} 55% 32%), hsl(${(hue + 50) % 360} 60% 14%))` }}>
      <span className="font-display text-5xl font-bold text-white/85">{initials}</span>
    </div>
  );
}

const SOURCE: Record<Game["source"], string> = { steam: "Steam", epic: "Epic", custom: "Added" };

function ProfileEditor({ game, onClose }: { game: Game; onClose: () => void }) {
  const [profile, setProfile] = useState<GameProfile>({ enabled: false, closeApps: [], powerPlan: null, smartMix: false });
  const [plans, setPlans] = useState<PowerPlan[]>([]);
  const [appText, setAppText] = useState("");
  useEffect(() => {
    hub.settings().then((s) => setProfile(s.profiles.games[game.id] ?? { enabled: true, closeApps: [], powerPlan: null, smartMix: true })).catch(() => undefined);
    hub.powerPlans().then(setPlans).catch(() => setPlans([]));
  }, [game.id]);
  const save = async () => {
    try {
      await hub.setProfile(game.id, profile);
      toast({ tone: "good", title: profile.enabled ? `${game.name} profile saved` : "Profile turned off", body: profile.enabled ? "It switches on when the game starts and everything goes back when it closes." : undefined });
      onClose();
    } catch (e) {
      toast({ tone: "bad", title: "Couldn't save the profile", body: errorText(e) });
    }
  };
  const addApp = () => {
    const name = appText.trim();
    if (!name) return;
    const exe = name.toLowerCase().endsWith(".exe") ? name : `${name}.exe`;
    if (!profile.closeApps.includes(exe)) setProfile({ ...profile, closeApps: [...profile.closeApps, exe] });
    setAppText("");
  };
  return (
    <Dialog
      open
      title={`${game.name} profile`}
      description="When the game starts, Wain Hub sets your PC up like this. When it closes, everything goes back."
      icon={<Settings2 size={18} />}
      onClose={onClose}
      footer={
        <>
          <span className="flex-1" />
          <Button look="ghost" onClick={onClose}>
            Cancel
          </Button>
          <Button look="primary" onClick={() => void save()}>
            Save profile
          </Button>
        </>
      }
    >
      <label className="flex items-center gap-3">
        <span className="flex-1">
          <b className="block font-medium">Use this profile</b>
          <small className="text-xs text-mute">Off = the game starts without changing anything.</small>
        </span>
        <Toggle on={profile.enabled} onChange={(enabled) => setProfile({ ...profile, enabled })} label="Use this profile" />
      </label>
      <div className="flex flex-col gap-1.5">
        <span className="label-caps">Power plan while playing</span>
        <select
          value={profile.powerPlan ?? ""}
          onChange={(e) => setProfile({ ...profile, powerPlan: e.target.value || null })}
          className="h-9 rounded-md border border-line bg-card px-2 text-[13px]"
          aria-label="Power plan while playing"
        >
          <option value="">Don't change</option>
          {plans.map((p) => (
            <option key={p.guid} value={p.guid}>
              {p.name}
            </option>
          ))}
        </select>
      </div>
      <div className="flex flex-col gap-1.5">
        <span className="label-caps">Close while playing (reopened after)</span>
        <div className="flex flex-wrap gap-1.5">
          {profile.closeApps.map((a) => (
            <button key={a} type="button" onClick={() => setProfile({ ...profile, closeApps: profile.closeApps.filter((x) => x !== a) })} className="rounded-full bg-raised px-2.5 py-1 font-mono text-xs hover:bg-bad-soft hover:text-bad" title="Remove">
              {a} ×
            </button>
          ))}
          {profile.closeApps.length === 0 && <span className="text-xs text-faint">Nothing. Add apps like chrome.exe.</span>}
        </div>
        <div className="flex gap-2">
          <input value={appText} onChange={(e) => setAppText(e.target.value)} onKeyDown={(e) => e.key === "Enter" && addApp()} placeholder="chrome.exe" className="h-9 flex-1 rounded-md border border-line bg-card px-3 font-mono text-[13px]" aria-label="App to close" />
          <Button onClick={addApp}>Add</Button>
        </div>
        <small className="text-xs text-faint">Windows parts are never closed. Apps are asked to close politely, like clicking their X.</small>
      </div>
      <label className="flex items-center gap-3">
        <span className="flex-1">
          <b className="block font-medium">Smart Mix on while playing</b>
          <small className="text-xs text-mute">Discord stays clear over the game and music.</small>
        </span>
        <Toggle on={profile.smartMix} onChange={(smartMix) => setProfile({ ...profile, smartMix })} label="Smart Mix on while playing" />
      </label>
    </Dialog>
  );
}

export function GamesPage() {
  const games = useLoad(() => hub.games());
  const active = useLoad(() => hub.activeSession());
  const [query, setQuery] = useState("");
  const [source, setSource] = useState<"all" | Game["source"]>("all");
  const [editing, setEditing] = useState<Game | null>(null);
  const [picked, setPicked] = useState<{ game: Game; reason: string } | null>(null);
  const [seed, setSeed] = useState(() => Math.floor(Math.random() * 1000));
  const [profiles, setProfiles] = useState<Record<string, GameProfile>>({});

  useEffect(() => {
    hub.settings().then((s) => setProfiles(s.profiles.games)).catch(() => undefined);
  }, [editing]);

  const list = useMemo(() => {
    const q = query.trim().toLowerCase();
    return (games.data ?? []).filter((g) => (source === "all" || g.source === source) && (!q || g.name.toLowerCase().includes(q)));
  }, [games.data, query, source]);

  const play = async (game: Game) => {
    try {
      await hub.launch(game.id);
      toast({ tone: "good", title: `Starting ${game.name}`, body: profiles[game.id]?.enabled ? "Your profile switches on when it's running." : undefined });
    } catch (e) {
      toast({ tone: "bad", title: "Couldn't start it", body: errorText(e) });
    }
  };

  const pickForMe = async () => {
    try {
      const crew = await hub.fivem(0).then((f) => f.crewOnline.length).catch(() => 0);
      const next = seed + 1;
      setSeed(next);
      const p = await hub.pick(crew, next);
      const game = games.data?.find((g) => g.id === p?.gameId);
      if (p && game) setPicked({ game, reason: p.reason });
      else toast({ tone: "info", title: "No games found to pick from" });
    } catch (e) {
      toast({ tone: "bad", title: "Couldn't pick", body: errorText(e) });
    }
  };

  const addGame = async () => {
    if (!isTauri()) {
      toast({ tone: "info", title: "Adding a game works in the app", body: "In the preview there's no file picker." });
      return;
    }
    try {
      const file = await openDialog({ multiple: false, directory: false, filters: [{ name: "Game", extensions: ["exe"] }], title: "Pick the game's .exe" });
      if (typeof file === "string") {
        await hub.addGame(file, null);
        await games.reload();
        toast({ tone: "good", title: "Game added" });
      }
    } catch (e) {
      toast({ tone: "bad", title: "Couldn't add it", body: errorText(e) });
    }
  };

  const totalHours = (games.data ?? []).reduce((s, g) => s + (g.playtimeMins ?? 0), 0);

  return (
    <div className="flex flex-col gap-6 animate-in">
      <PageHead
        title="Games"
        blurb="Steam and Epic in one place. Game profiles set your PC up when a game starts and put it back when it closes."
        chip={games.data && <Chip tone="neutral" dot={false}>{games.data.length} games · {formatMins(totalHours)} played</Chip>}
        actions={
          <>
            <Button icon={<Plus size={16} />} onClick={() => void addGame()}>
              Add a game
            </Button>
            <Button look="primary" icon={<Dices size={16} />} onClick={() => void pickForMe()} disabled={!games.data?.length}>
              Pick for me
            </Button>
          </>
        }
      />

      {active.data && (
        <Card className="flex-row items-center gap-4 border-acc/40">
          <span className="grid size-10 place-items-center rounded-lg bg-soft text-acc">
            <Gamepad2 size={18} />
          </span>
          <div className="flex-1">
            <b className="font-medium">{active.data.gameName} profile is on</b>
            <p className="text-xs text-mute">Started {timeAgo(active.data.started, Math.floor(Date.now() / 1000))}. Everything goes back when the game closes.</p>
          </div>
          <Button
            icon={<Undo2 size={16} />}
            onClick={async () => {
              const undone = await hub.raceUndo();
              toast({ tone: "good", title: "PC set back", body: undone.join(", ") || undefined });
              void active.reload();
            }}
          >
            Undo now
          </Button>
        </Card>
      )}

      <WeeklyWrapCard />

      <div className="flex flex-wrap items-center gap-3">
        <label className="flex h-9 w-[320px] items-center gap-2 rounded-md border border-line bg-card px-3 text-faint">
          <Search size={15} />
          <input value={query} onChange={(e) => setQuery(e.target.value)} placeholder="Search games" className="flex-1 bg-transparent text-[13px] text-ink outline-none" aria-label="Search games" />
        </label>
        <div role="radiogroup" aria-label="Launcher" className="flex gap-1">
          {(["all", "steam", "epic", "custom"] as const).map((s) => (
            <button key={s} type="button" role="radio" aria-checked={source === s} onClick={() => setSource(s)} className={`h-9 rounded-md px-3 text-[13px] ${source === s ? "bg-raised text-ink" : "text-mute hover:text-ink"}`}>
              {s === "all" ? "All" : SOURCE[s]}
            </button>
          ))}
        </div>
      </div>

      {games.state === "loading" && (
        <div className="grid grid-cols-[repeat(auto-fill,minmax(170px,1fr))] gap-4">
          {Array.from({ length: 8 }, (_, i) => (
            <Skeleton key={i} className="aspect-[2/3] rounded-md" />
          ))}
        </div>
      )}
      {games.state === "error" && !games.data && <LoadError error={games.error} onRetry={() => void games.reload()} title="Couldn't read your games" />}
      {games.data && games.data.length === 0 && (
        <StateMessage kind="empty" icon={<Gamepad2 size={24} />} title="No games found" body="Wain Hub looks in Steam and the Epic Games Launcher. Add any other game with its .exe." actions={<Button look="primary" icon={<Plus size={16} />} onClick={() => void addGame()}>Add a game</Button>} />
      )}
      {games.data && games.data.length > 0 && list.length === 0 && <p className="text-[13px] text-mute">Nothing matches “{query}”.</p>}

      <div className="grid grid-cols-[repeat(auto-fill,minmax(170px,1fr))] gap-4">
        {list.map((game) => (
          <div key={game.id} className="group flex flex-col gap-2">
            <div className="relative">
              <Cover game={game} />
              <div className="absolute inset-0 flex items-end justify-center gap-1.5 rounded-md bg-gradient-to-t from-black/80 via-black/10 to-transparent p-3 opacity-0 transition group-hover:opacity-100 group-focus-within:opacity-100">
                <Button look="primary" size="s" icon={<Play size={14} />} onClick={() => void play(game)}>
                  Play
                </Button>
                <Button size="s" aria-label={`${game.name} profile`} icon={<Settings2 size={14} />} onClick={() => setEditing(game)} />
                <Button size="s" aria-label={`Open ${game.name} folder`} icon={<FolderOpen size={14} />} onClick={() => void hub.openFolder(game.id).catch((e) => toast({ tone: "bad", title: "Couldn't open it", body: errorText(e) }))} />
                {game.source === "custom" && (
                  <Button size="s" aria-label={`Remove ${game.name}`} icon={<Trash2 size={14} />} onClick={() => void hub.removeGame(game.id).then(() => games.reload())} />
                )}
              </div>
              {profiles[game.id]?.enabled && (
                <span className="absolute right-2 top-2">
                  <Chip tone="accent">Profile</Chip>
                </span>
              )}
            </div>
            <div className="min-w-0">
              <b className="block truncate text-[14px] font-medium" title={game.name}>
                {game.name}
              </b>
              <small className="block truncate text-xs text-mute">
                {SOURCE[game.source]}
                {game.playtimeMins ? ` · ${formatMins(game.playtimeMins)}` : ""}
                {game.lastPlayed ? ` · ${timeAgo(game.lastPlayed, Math.floor(Date.now() / 1000))}` : ""}
                {game.size ? ` · ${formatBytes(game.size)}` : ""}
              </small>
            </div>
          </div>
        ))}
      </div>

      {editing && <ProfileEditor game={editing} onClose={() => setEditing(null)} />}
      {picked && (
        <Dialog
          open
          title={`Tonight: ${picked.game.name}`}
          description={picked.reason}
          icon={<Dices size={18} />}
          onClose={() => setPicked(null)}
          footer={
            <>
              <Button look="ghost" icon={<Dices size={16} />} onClick={() => void pickForMe()}>
                Pick again
              </Button>
              <span className="flex-1" />
              <Button
                look="primary"
                icon={<Play size={16} />}
                onClick={() => {
                  void play(picked.game);
                  setPicked(null);
                }}
              >
                Play
              </Button>
            </>
          }
        >
          <div className="mx-auto w-[160px]">
            <Cover game={picked.game} />
          </div>
        </Dialog>
      )}
    </div>
  );
}
