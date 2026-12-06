import { useMemo, useState } from "react";
import { ArrowDown, ArrowUp, Gauge, Plus, Route, Square, Trash2, Wifi, Zap } from "lucide-react";
import { BigNumber, Button, Card, Chip, Skeleton } from "../../components/ui";
import { PageHead, Sparkline, errorText, usePoll, useLoad } from "../../components/kit";
import { toast } from "../../components/toasts";
import { formatDate } from "../../lib/format";
import { hub } from "../hub/api";
import { useApp } from "../../app/appStore";
import { DnsCard } from "./DnsCard";
import type { Hop, SpeedProgress, SpeedResult, TargetStatus, TraceResult } from "../hub/types";

const ms = (v: number | null | undefined) => (v === null || v === undefined ? "–" : `${Math.round(v)} ms`);
const ZONE: Record<string, string> = { router: "Your router", isp: "Your provider", internet: "Internet", server: "Server", hidden: "Doesn't answer" };

function SpeedTest() {
  const history = useLoad(() => hub.speedHistory());
  const [progress, setProgress] = useState<SpeedProgress | null>(null);
  const [live, setLive] = useState<{ ping?: number; down?: number; up?: number }>({});
  const [result, setResult] = useState<SpeedResult | null>(null);
  const running = progress !== null;

  const run = async () => {
    setResult(null);
    setLive({});
    setProgress({ phase: "ping", value: 0, done: 0 });
    try {
      const r = await hub.speedTest((p) => {
        setProgress(p);
        setLive((l) => ({ ...l, [p.phase === "ping" ? "ping" : p.phase === "download" ? "down" : "up"]: p.value }));
      });
      setResult(r);
      void history.reload();
    } catch (e) {
      toast({ tone: "bad", title: "Speed test didn't finish", body: errorText(e) });
    } finally {
      setProgress(null);
    }
  };

  const shown = result ? { ping: result.pingMs, down: result.downloadMbps, up: result.uploadMbps } : live;
  const last = history.data?.[0];
  return (
    <Card className="gap-4">
      <div className="flex items-center gap-2">
        <Gauge size={16} className="text-acc" />
        <h3 className="flex-1 font-semibold">Speed test</h3>
        {running ? (
          <Button icon={<Square size={14} />} onClick={() => void hub.cancelSpeed()}>
            Stop
          </Button>
        ) : (
          <Button look="primary" icon={<Zap size={16} />} onClick={() => void run()}>
            {result || last ? "Test again" : "Start test"}
          </Button>
        )}
      </div>
      <div className="grid grid-cols-3 gap-4">
        {[
          { key: "down", label: "Download", icon: <ArrowDown size={14} />, unit: "Mbps", v: shown.down ?? (running ? undefined : last?.downloadMbps) },
          { key: "up", label: "Upload", icon: <ArrowUp size={14} />, unit: "Mbps", v: shown.up ?? (running ? undefined : last?.uploadMbps) },
          { key: "ping", label: "Ping", icon: <Zap size={14} />, unit: "ms", v: shown.ping ?? (running ? undefined : last?.pingMs) },
        ].map((x) => (
          <div key={x.key} className={`flex flex-col gap-1 ${running && progress?.phase === (x.key === "down" ? "download" : x.key === "up" ? "upload" : "ping") ? "text-acc" : ""}`}>
            <span className="label-caps flex items-center gap-1">
              {x.icon}
              {x.label}
            </span>
            <BigNumber value={x.v === undefined ? "–" : x.v >= 100 ? String(Math.round(x.v)) : x.v.toFixed(1)} unit={x.unit} size="m" />
          </div>
        ))}
      </div>
      {running && (
        <div className="h-1.5 overflow-hidden rounded-full bg-hover">
          <div className="h-full rounded-full bg-acc transition-[width] duration-300" style={{ width: `${Math.round((progress?.done ?? 0) * 100)}%` }} />
        </div>
      )}
      <small className="text-xs text-faint">
        {result ? `${result.server} · jitter ${result.jitterMs.toFixed(1)} ms` : last ? `Last test ${formatDate(last.at)} · ${last.server}` : "Uses Cloudflare's speed test servers. About 20 seconds."}
      </small>
      {(history.data?.length ?? 0) > 1 && (
        <table className="w-full text-[13px]">
          <thead>
            <tr className="text-left text-xs text-faint">
              <th className="py-1 font-medium">When</th>
              <th className="py-1 font-medium">Down</th>
              <th className="py-1 font-medium">Up</th>
              <th className="py-1 font-medium">Ping</th>
            </tr>
          </thead>
          <tbody>
            {history.data!.slice(0, 6).map((h) => (
              <tr key={h.at} className="border-t border-line font-mono text-xs">
                <td className="py-1.5 font-sans">{formatDate(h.at)}</td>
                <td>{h.downloadMbps.toFixed(1)}</td>
                <td>{h.uploadMbps.toFixed(1)}</td>
                <td>{h.pingMs.toFixed(0)} ms</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </Card>
  );
}

function ConnectionCard() {
  const conn = useLoad(() => hub.connection());
  const stream = useApp((s) => s.streamMode);
  const m = (v: string) => (stream ? "hidden" : v);
  const a = conn.data?.active;
  return (
    <Card className="gap-3">
      <div className="flex items-center gap-2">
        <Wifi size={16} className="text-acc" />
        <h3 className="flex-1 font-semibold">Connection</h3>
        {a && <Chip tone="good">{a.kind.includes("Wireless") ? "Wi-Fi" : "Cable"}</Chip>}
      </div>
      {conn.state === "loading" && <Skeleton className="h-28 rounded-md" />}
      {conn.state === "error" && <p className="text-xs text-mute">{conn.error}</p>}
      {conn.data && !a && <p className="text-[13px] text-mute">No active connection found.</p>}
      {a && (
        <dl className="grid grid-cols-[110px_1fr] gap-x-3 gap-y-1.5 text-[13px]">
          <dt className="text-mute">Adapter</dt>
          <dd className="truncate">{a.description}</dd>
          <dt className="text-mute">IP address</dt>
          <dd className="font-mono text-xs">{m(a.ipv4.join(", ")) || "–"}</dd>
          <dt className="text-mute">Router</dt>
          <dd className="font-mono text-xs">{m(a.gateway.filter((g) => g.includes(".")).join(", ")) || "–"}</dd>
          <dt className="text-mute">DNS</dt>
          <dd className="font-mono text-xs">{a.dns.join(", ") || "–"}</dd>
          {conn.data?.wifi && (
            <>
              <dt className="text-mute">Wi-Fi</dt>
              <dd className="text-xs">
                {m(conn.data.wifi.ssid)} · {conn.data.wifi.band || conn.data.wifi.radio} · {conn.data.wifi.signal ?? "?"}% signal
              </dd>
            </>
          )}
        </dl>
      )}
      {conn.data?.tip && <p className="rounded-md bg-soft px-3 py-2 text-xs text-acc">{conn.data.tip}</p>}
    </Card>
  );
}

function PingMonitor() {
  const stream = useApp((s) => s.streamMode);
  const [targets, setTargets] = useState<TargetStatus[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [name, setName] = useState("");
  const [address, setAddress] = useState("");
  usePoll(async () => {
    try {
      setTargets(await hub.pings());
      setError(null);
    } catch (e) {
      setError(errorText(e));
    }
  }, 30_000);

  const save = async (next: { name: string; address: string }[]) => {
    try {
      await hub.setTargets(next);
      setTargets(await hub.pings());
    } catch (e) {
      toast({ tone: "bad", title: "Couldn't save", body: errorText(e) });
    }
  };
  const custom = async () => (await hub.settings()).pingTargets;

  return (
    <Card className="gap-3">
      <div>
        <h3 className="font-semibold">Ping monitor</h3>
        <p className="text-xs text-mute">Every 30 seconds. While you play, a jump gets a toast.</p>
      </div>
      {error && <p className="text-xs text-bad">{error}</p>}
      {!targets && !error && <Skeleton className="h-24 rounded-md" />}
      <ul className="flex flex-col">
        {targets?.map((t, i) => (
          <li key={t.target.address} className="flex items-center gap-3 border-t border-line py-2.5 first:border-t-0">
            <span className="min-w-0 flex-1">
              <b className="block truncate text-[13px] font-medium">{t.target.name}</b>
              <small className="font-mono text-[11px] text-faint">{stream ? "address hidden" : t.target.address}</small>
            </span>
            <Sparkline values={t.history.map(([, p]) => p)} />
            <span className="w-[120px] text-right">
              <b className="block font-mono text-[13px]">{ms(t.last)}</b>
              <small className="text-[11px] text-mute">
                avg {ms(t.stats.avg)} · ±{Math.round(t.stats.jitter ?? 0)} · {Math.round(t.stats.loss * 100)}% lost
              </small>
            </span>
            {i > 0 || !t.target.address.endsWith(":30120") ? (
              <button type="button" aria-label={`Stop watching ${t.target.name}`} className="text-faint hover:text-bad" onClick={() => void custom().then((all) => save(all.filter((x) => x.address !== t.target.address)))}>
                <Trash2 size={14} />
              </button>
            ) : (
              <span className="w-[14px]" />
            )}
          </li>
        ))}
      </ul>
      <div className="flex gap-2">
        <input value={name} onChange={(e) => setName(e.target.value)} placeholder="Name" aria-label="Target name" className="h-9 w-[140px] rounded-md border border-line bg-card px-3 text-[13px]" />
        <input value={address} onChange={(e) => setAddress(e.target.value)} placeholder="host:port, e.g. 1.2.3.4:30120" aria-label="Target address" className="h-9 min-w-0 flex-1 rounded-md border border-line bg-card px-3 font-mono text-[13px]" />
        <Button
          icon={<Plus size={15} />}
          disabled={!address.trim()}
          onClick={() =>
            void custom().then((all) => save([...all, { name: name.trim() || address.trim(), address: address.trim() }])).then(() => {
              setName("");
              setAddress("");
            })
          }
        >
          Add
        </Button>
      </div>
    </Card>
  );
}

function LagFinder() {
  const fivem = useLoad(() => hub.fivem(0));
  const [host, setHost] = useState("");
  const [hops, setHops] = useState<Hop[]>([]);
  const [result, setResult] = useState<TraceResult | null>(null);
  const [running, setRunning] = useState(false);
  const target = host.trim() || fivem.data?.server?.endpoint?.split(":")[0] || "1.1.1.1";

  const run = async () => {
    setRunning(true);
    setHops([]);
    setResult(null);
    try {
      const r = await hub.trace(target, (h) => setHops((x) => [...x, h]));
      setResult(r);
      setHops(r.hops);
    } catch (e) {
      toast({ tone: "bad", title: "Lag finder stopped", body: errorText(e) });
    } finally {
      setRunning(false);
    }
  };
  const b = result?.breakdown;
  const parts = useMemo(() => (b ? [{ label: "Home", v: b.homeMs, c: "var(--good)" }, { label: "Provider", v: b.ispMs, c: "var(--warn)" }, { label: "To the server", v: b.internetMs, c: "var(--acc2)" }] : []), [b]);

  return (
    <Card className="gap-3">
      <div className="flex items-center gap-2">
        <Route size={16} className="text-acc" />
        <h3 className="flex-1 font-semibold">Lag finder</h3>
      </div>
      <p className="text-xs text-mute">Follows the route to a server and shows where the milliseconds come from. Takes up to 30 seconds.</p>
      <div className="flex gap-2">
        <input value={host} onChange={(e) => setHost(e.target.value)} placeholder={fivem.data?.server?.endpoint ? `${fivem.data.server.name} (${fivem.data.server.endpoint.split(":")[0]})` : "Server address"} aria-label="Server address" className="h-9 min-w-0 flex-1 rounded-md border border-line bg-card px-3 font-mono text-[13px]" />
        <Button look="primary" disabled={running} onClick={() => void run()}>
          {running ? "Tracing…" : "Find the lag"}
        </Button>
      </div>
      {b && (
        <>
          <div className="flex h-3 overflow-hidden rounded-full">
            {parts.map((p) => (
              <div key={p.label} style={{ width: `${(p.v / Math.max(1, b.totalMs)) * 100}%`, background: p.c }} title={`${p.label}: ${Math.round(p.v)} ms`} />
            ))}
          </div>
          <div className="flex flex-wrap gap-4 text-xs text-mute">
            {parts.map((p) => (
              <span key={p.label} className="flex items-center gap-1.5">
                <i className="size-2 rounded-full" style={{ background: p.c }} />
                {p.label} <b className="font-mono text-ink">{Math.round(p.v)} ms</b>
              </span>
            ))}
          </div>
          <p className="rounded-md bg-soft px-3 py-2 text-[13px]">{b.verdict}</p>
        </>
      )}
      {hops.length > 0 && (
        <ol className="flex flex-col text-[13px]">
          {hops.map((h) => (
            <li key={h.n} className="flex items-center gap-3 border-t border-line py-1.5 first:border-t-0">
              <span className="w-5 font-mono text-xs text-faint">{h.n}</span>
              <span className="w-[110px] text-xs text-mute">{ZONE[h.zone] ?? ""}</span>
              <span className="flex-1 truncate font-mono text-xs">{h.address ?? "*"}</span>
              <span className="font-mono text-xs">{ms(h.avg)}</span>
            </li>
          ))}
        </ol>
      )}
    </Card>
  );
}

export function NetworkPage() {
  return (
    <div className="flex flex-col gap-5 animate-in">
      <PageHead title="Network" blurb="Speed test, ping to your servers, and where lag comes from." />
      <div className="grid grid-cols-1 gap-4 xl:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
        <SpeedTest />
        <ConnectionCard />
      </div>
      <div className="grid grid-cols-1 gap-4 xl:grid-cols-2">
        <PingMonitor />
        <LagFinder />
      </div>
      <div className="grid grid-cols-1 gap-4 xl:grid-cols-2">
        <DnsCard />
      </div>
    </div>
  );
}

