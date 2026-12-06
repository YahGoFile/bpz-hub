import { useState } from "react";
import { Globe, RotateCcw, Timer } from "lucide-react";
import { Button, Card, Chip, Skeleton } from "../../components/ui";
import { errorText, useLoad } from "../../components/kit";
import { toast } from "../../components/toasts";
import { useApp } from "../../app/appStore";
import { hub } from "../hub/api";
import type { DnsBench } from "../hub/types";

/** DNS turns names (cfx.re, discord.com) into addresses. A faster one makes every first connection quicker. */
export function DnsCard() {
  const dns = useLoad(() => hub.dns());
  const stream = useApp((s) => s.streamMode);
  const [bench, setBench] = useState<DnsBench[] | null>(null);
  const [testing, setTesting] = useState(false);
  const [busy, setBusy] = useState<string | null>(null);
  const d = dns.data;

  const test = async () => {
    if (!d) return;
    setTesting(true);
    try {
      const servers = [...new Set([...d.current.slice(0, 1), ...d.presets.map((p) => p.servers[0]!)])];
      setBench(await hub.dnsBench(servers));
    } catch (e) {
      toast({ tone: "bad", title: "Couldn't test DNS", body: errorText(e) });
    } finally {
      setTesting(false);
    }
  };

  const use = async (servers: string, label: string) => {
    if (!d?.adapter) return;
    const previous = d.manual ? d.current.join(",") : "auto";
    setBusy(servers);
    try {
      await hub.setDns(d.adapter, servers);
      await dns.reload();
      toast({ tone: "good", title: `DNS: ${label}`, body: "Windows asked for permission once. Already in use.", action: { label: "Undo", run: () => void hub.setDns(d.adapter!, previous).then(() => dns.reload()) } });
    } catch (e) {
      toast({ tone: "bad", title: "Couldn't change DNS", body: errorText(e) });
    } finally {
      setBusy(null);
    }
  };

  const msFor = (ip: string) => bench?.find((b) => b.server === ip);
  const fastest = bench?.filter((b) => b.avgMs !== null).sort((a, b) => a.avgMs! - b.avgMs!)[0]?.server;
  const mask = (ip: string) => (stream ? "•••.•••.•••.•••" : ip);

  return (
    <Card className="gap-3">
      <div className="flex items-center gap-2">
        <Globe size={16} className="text-acc" />
        <h3 className="flex-1 font-semibold">DNS</h3>
        <Button size="s" icon={<Timer size={14} />} disabled={!d || testing} onClick={() => void test()}>
          {testing ? "Testing…" : bench ? "Test again" : "Test speed"}
        </Button>
      </div>
      <p className="text-xs text-mute">Turns names like cfx.re into addresses. A faster one makes every first connection quicker.</p>
      {dns.state === "loading" && <Skeleton className="h-28 rounded-md" />}
      {dns.state === "error" && <p className="text-xs text-mute">{dns.error}</p>}
      {d && (
        <ul className="flex flex-col">
          <li className="flex items-center gap-3 border-t border-line py-2.5 first:border-t-0">
            <span className="min-w-0 flex-1">
              <b className="block text-[13px] font-medium">{d.manual ? "Set by hand" : "From your router (automatic)"}</b>
              <small className="font-mono text-[11px] text-faint">{d.current.map(mask).join(", ") || "–"}</small>
            </span>
            {bench && d.current[0] && <span className="font-mono text-xs">{msFor(d.current[0])?.avgMs?.toFixed(0) ?? "–"} ms</span>}
            <Chip tone="accent">In use</Chip>
          </li>
          {d.presets.map((p) => {
            const inUse = d.manual && p.servers[0] === d.current[0];
            const ms = msFor(p.servers[0]!);
            return (
              <li key={p.id} className="flex items-center gap-3 border-t border-line py-2.5">
                <span className="min-w-0 flex-1">
                  <span className="flex items-center gap-2">
                    <b className="text-[13px] font-medium">{p.name}</b>
                    {fastest === p.servers[0] && <Chip tone="good">Fastest</Chip>}
                  </span>
                  <small className="block text-xs text-mute">{p.blurb}</small>
                </span>
                {ms && <span className="font-mono text-xs">{ms.avgMs !== null ? `${ms.avgMs.toFixed(0)} ms` : "no answer"}</span>}
                <Button size="s" look={inUse ? "secondary" : "primary"} disabled={inUse || busy !== null || !d.adapter} onClick={() => void use(p.servers.join(","), p.name)}>
                  {inUse ? "In use" : busy === p.servers.join(",") ? "Switching…" : "Use"}
                </Button>
              </li>
            );
          })}
        </ul>
      )}
      {d?.manual && (
        <Button size="s" look="ghost" icon={<RotateCcw size={13} />} className="self-start" disabled={busy !== null} onClick={() => void use("auto", "from your router")}>
          Back to automatic
        </Button>
      )}
    </Card>
  );
}
