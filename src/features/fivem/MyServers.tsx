import { useState } from "react";
import { Loader2, Play, Plus, X } from "lucide-react";
import { Button, Card } from "../../components/ui";
import { useLoad, usePoll } from "../../components/kit";
import { hub } from "../hub/api";
import type { SavedServer, ServerRow } from "../hub/types";
import { playServer } from "./fivemActions";

/** Every saved server with its own Play button: one click and you load in. */
export function MyServers({ saved, main, stream, onChanged, onAdd }: { saved: SavedServer[]; main: string | null; stream: boolean; onChanged: () => void; onAdd: () => void }) {
  const live = useLoad(() => hub.fivemServers(), [saved.map((s) => s.id).join(","), main]);
  usePoll(() => live.reload(), 30_000);
  const [busy, setBusy] = useState<string | null>(null);
  const rows: ServerRow[] = saved.map(
    (sv) => live.data?.find((r) => r.id === sv.id) ?? { id: sv.id, name: sv.name, online: false, players: 0, maxPlayers: 0, pingMs: null, main: sv.id === main },
  );
  const checking = !live.data;

  const play = async (row: ServerRow) => {
    setBusy(row.id);
    const ok = await playServer(row.id, row.name);
    setBusy(null);
    if (ok && row.id !== main) onChanged();
  };

  return (
    <Card className="gap-3">
      <div className="flex items-center gap-2">
        <h3 className="flex-1 font-semibold">My servers</h3>
        <Button look="secondary" size="s" icon={<Plus size={14} />} onClick={onAdd}>
          Add server
        </Button>
      </div>
      <ul className="flex flex-col gap-2">
        {rows.map((row) => {
          const full = row.maxPlayers > 0 && row.players >= row.maxPlayers;
          return (
            <li key={row.id} className={`flex items-center gap-3 rounded-md border px-3 py-2.5 ${row.id === main ? "border-acc bg-soft" : "border-line bg-card"}`}>
              <span className={`size-2.5 shrink-0 rounded-full ${checking ? "bg-faint" : row.online ? "bg-good" : "bg-bad"}`} aria-hidden />
              <div className="min-w-0 flex-1">
                <div className="truncate font-medium">{stream && row.id !== main ? "Hidden server" : row.name}</div>
                <div className="text-xs text-mute">
                  {checking
                    ? "Checking…"
                    : row.online
                      ? `${row.players}/${row.maxPlayers} players${row.pingMs !== null ? ` · ${Math.round(row.pingMs)} ms` : ""}${full ? " · full, expect a queue" : ""}`
                      : "Offline or restarting"}
                  {row.id === main && " · main"}
                </div>
              </div>
              <Button
                look="primary"
                size="s"
                icon={busy === row.id ? <Loader2 size={14} className="animate-spin" /> : <Play size={14} />}
                disabled={busy !== null}
                onClick={() => void play(row)}
                className="min-w-[92px]"
              >
                Play
              </Button>
              <button type="button" aria-label={`Remove ${row.name}`} onClick={() => void hub.fivemForget(row.id).then(onChanged)} className="text-faint hover:text-bad">
                <X size={15} />
              </button>
            </li>
          );
        })}
      </ul>
    </Card>
  );
}
