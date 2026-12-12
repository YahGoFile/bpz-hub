import { useState } from "react";
import { Gauge, Play, Rocket, RotateCcw, Zap } from "lucide-react";
import { Button, Chip, Skeleton } from "../../components/ui";
import { LoadError, Toggle, errorText, useLoad } from "../../components/kit";
import { toast } from "../../components/toasts";
import { hub } from "../hub/api";
import type { FpsApplied, FpsGame } from "../hub/types";

function said(g: FpsGame, done: FpsApplied, playing: boolean) {
  if (done.queued) return { title: `${g.name}: Max FPS is queued`, body: "The game is open, so it's applied the moment you close it." };
  const what = done.changed > 0 ? `${done.changed} settings turned down, textures left alone.` : "Already on Max FPS.";
  return { title: playing ? `Boosted ${g.name}, starting it` : `${g.name} is on Max FPS`, body: what };
}

/** Pick a game: every graphics setting goes to the fastest option except textures. */
export function MaxFps() {
  const games = useLoad(() => hub.fpsGames());
  const settings = useLoad(() => hub.settings());
  const setBoost = async (on: boolean) => {
    try {
      await hub.fpsSetBoost(on);
      await settings.reload();
      toast({ tone: "good", title: on ? "Game boost on" : "Game boost off", body: on ? "Your game gets priority the next time it starts." : "Graphics card choices Wain Hub made were taken back." });
    } catch (e) {
      toast({ tone: "bad", title: "Couldn't change game boost", body: errorText(e) });
    }
  };
  const [busy, setBusy] = useState<string | null>(null);

  const run = async (g: FpsGame, play: boolean) => {
    setBusy(g.id);
    try {
      const done = play ? await hub.fpsBoostPlay(g.id) : await hub.fpsApply(g.id);
      toast({ tone: "good", ...said(g, done, play), ...(done.changed > 0 ? { action: { label: "Undo", run: () => void undo(g) } } : {}) });
    } catch (e) {
      toast({ tone: "bad", title: `Couldn't boost ${g.name}`, body: errorText(e) });
    } finally {
      setBusy(null);
      void games.reload();
    }
  };

  const undo = async (g: FpsGame) => {
    try {
      await hub.fpsRestore(g.id);
      toast({ tone: "good", title: `${g.name} settings put back` });
    } catch (e) {
      toast({ tone: "bad", title: "Couldn't put them back", body: errorText(e) });
    }
    void games.reload();
  };

  if (games.state === "loading") return <Skeleton className="h-[260px] rounded-lg" />;
  if (!games.data) return <LoadError error={games.error ?? ""} onRetry={() => void games.reload()} />;
  const found = games.data.filter((g) => g.found);
  const missing = games.data.filter((g) => !g.found);

  return (
    <div className="flex flex-col gap-4">
      <div>
        <h1 className="text-[28px] font-bold leading-tight tracking-tight">Max FPS</h1>
        <p className="text-[13px] text-mute">Pick the game you're about to play. Every graphics setting goes to the fastest option except textures, which stay how you set them. Backed up first, Undo any time.</p>
      </div>
      <div className="flex max-w-[1000px] items-start gap-3 rounded-lg border border-line bg-card p-4">
        <Rocket size={18} className="mt-0.5 text-acc" />
        <div className="flex-1">
          <b className="font-semibold">Game boost while playing</b>
          <p className="text-[13px] text-mute">
            Whatever game you start gets High priority and the fast graphics card. Only the game itself, never Realtime, and on CPUs with 4 cores or fewer it goes to Above normal so Discord and your mouse never stutter. Priority ends when the game closes.
          </p>
        </div>
        {settings.data && <Toggle on={settings.data.gameBoost} onChange={(v) => void setBoost(v)} label="Game boost while playing" />}
      </div>
      {found.length === 0 && <p className="text-[13px] text-mute">None of these games have saved settings yet. Start one once so it creates them, then come back.</p>}
      <div className="grid max-w-[1000px] grid-cols-1 gap-3 md:grid-cols-2">
        {found.map((g) => (
          <div key={g.id} className={`flex flex-col gap-3 rounded-lg border p-4 ${g.applied ? "border-acc bg-soft" : "border-line bg-card"}`}>
            <div className="flex items-center gap-2">
              <Gauge size={16} className={g.applied ? "text-acc" : "text-faint"} />
              <b className="flex-1 font-semibold">{g.name}</b>
              {g.running ? <Chip>Open now</Chip> : g.applied ? <Chip tone="good">On Max FPS</Chip> : null}
            </div>
            <p className="text-[13px] text-mute">{g.blurb}</p>
            <div className="mt-auto flex flex-wrap gap-2">
              {(g.libraryId || g.id === "gta") && (
                <Button look="primary" size="s" icon={<Play size={14} />} disabled={busy !== null || g.running} onClick={() => void run(g, true)}>
                  {g.id === "gta" ? "Boost and open FiveM" : "Boost and play"}
                </Button>
              )}
              <Button look="secondary" size="s" icon={<Zap size={14} />} disabled={busy !== null || (g.running && g.id !== "gta")} onClick={() => void run(g, false)}>
                {g.applied ? "Apply again" : "Max FPS"}
              </Button>
              {g.hasBackup && (
                <Button look="ghost" size="s" icon={<RotateCcw size={14} />} disabled={busy !== null || g.running} onClick={() => void undo(g)}>
                  Undo
                </Button>
              )}
            </div>
            {g.running && <small className="text-xs text-mute">{g.id === "gta" ? "The game is open: Max FPS waits until it closes." : "Close the game first. It saves its own settings when it quits."}</small>}
          </div>
        ))}
      </div>
      {missing.length > 0 && (
        <p className="max-w-[1000px] text-xs text-faint">
          Also works with {missing.map((g) => g.name).join(", ")} once they've been started at least once.
        </p>
      )}
    </div>
  );
}
