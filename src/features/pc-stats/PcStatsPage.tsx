import { useState } from "react";
import { Cpu, Gauge, HardDrive, Lock, MemoryStick, MonitorCog, Thermometer, X } from "lucide-react";
import { BigNumber, Button, Card, Chip, Dialog, ProgressBar, Skeleton, Tabs } from "../../components/ui";
import { Bars, LineChart, LoadError, PageHead, Stat, errorText, usePoll, useLoad } from "../../components/kit";
import { toast } from "../../components/toasts";
import { formatBytes, percent } from "../../lib/format";
import { hub } from "../hub/api";
import type { ProcInfo, StatsPoint, StatsSnapshot, Verdict } from "../hub/types";

const temp = (c: number | null | undefined) => (c === null || c === undefined ? "–" : `${Math.round(c)} °C`);
const tempTone = (c: number | null | undefined) => (c === null || c === undefined ? "neutral" : c >= 85 ? "bad" : c >= 75 ? "warn" : "good");
const uptime = (s: number) => `${Math.floor(s / 86400) ? `${Math.floor(s / 86400)} d ` : ""}${Math.floor((s % 86400) / 3600)} h ${Math.floor((s % 3600) / 60)} min`;

export function PcStatsPage() {
  const [snap, setSnap] = useState<StatsSnapshot | null>(null);
  const [history, setHistory] = useState<StatsPoint[]>([]);
  const [verdicts, setVerdicts] = useState<Verdict[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [sortBy, setSortBy] = useState<"cpu" | "memory">("cpu");
  const [ending, setEnding] = useState<ProcInfo | null>(null);
  const cards = useLoad(() => hub.gpuCards());

  usePoll(async () => {
    try {
      const [s, h] = await Promise.all([hub.stats(), hub.statsHistory()]);
      setSnap(s);
      setHistory(h);
      setError(null);
    } catch (e) {
      setError(errorText(e));
    }
  }, 2000);
  usePoll(async () => setVerdicts(await hub.bottleneck()), 10_000);

  const end = async (p: ProcInfo, force: boolean) => {
    try {
      await hub.endProcess(p.pid, p.name, force);
      toast({ tone: "good", title: `${p.name} ${force ? "ended" : "asked to close"}` });
      setEnding(null);
    } catch (e) {
      toast({ tone: "bad", title: `Couldn't close ${p.name}`, body: errorText(e) });
    }
  };

  if (!snap) {
    return error ? (
      <LoadError error={error} onRetry={() => setError(null)} />
    ) : (
      <div className="grid grid-cols-4 gap-4">
        {[0, 1, 2, 3].map((i) => (
          <Skeleton key={i} className="h-[180px] rounded-lg" />
        ))}
      </div>
    );
  }

  const g = snap.gpu;
  const procs = sortBy === "cpu" ? snap.topCpu : snap.topMemory;
  const card = cards.data?.[0];
  const range: [string, string] | undefined = history.length > 1 ? [`${Math.round((history[history.length - 1]!.at - history[0]!.at) / 60)} min ago`, "now"] : undefined;

  return (
    <div className="flex flex-col gap-5 animate-in">
      <PageHead title="PC Stats" blurb="Live numbers, temperatures and what's holding your FPS back." chip={<Chip tone="neutral" dot={false}>Up {uptime(snap.uptimeSecs)}</Chip>} />

      <div className="grid grid-cols-1 gap-4 md:grid-cols-2 xl:grid-cols-4">
        <Card className="gap-3">
          <div className="flex items-center gap-2">
            <Cpu size={16} className="text-acc" />
            <span className="label-caps flex-1">Processor</span>
            <Chip tone={tempTone(snap.cpuTemp)}>{temp(snap.cpuTemp)}</Chip>
          </div>
          <BigNumber value={String(Math.round(snap.cpu))} unit="%" />
          <small className="truncate text-xs text-mute" title={snap.cpuName}>
            {snap.cpuName} · {(snap.cpuMhz / 1000).toFixed(2)} GHz
          </small>
          <Bars values={snap.cores} max={100} height={36} />
        </Card>
        <Card className="gap-3">
          <div className="flex items-center gap-2">
            <MonitorCog size={16} className="text-acc" />
            <span className="label-caps flex-1">Graphics</span>
            {g && <Chip tone={tempTone(g.temp)}>{temp(g.temp)}</Chip>}
          </div>
          {g ? (
            <>
              <BigNumber value={String(Math.round(g.usage))} unit="%" />
              <small className="truncate text-xs text-mute">{g.name}</small>
              <div className="flex flex-col gap-1">
                <div className="flex justify-between text-xs text-mute">
                  <span>Video memory</span>
                  <span className="font-mono">
                    {formatBytes(g.vramUsed)} / {formatBytes(g.vramTotal)}
                  </span>
                </div>
                <ProgressBar value={g.vramUsed / Math.max(1, g.vramTotal)} tone={g.vramUsed / g.vramTotal > 0.92 ? "warn" : "steel"} />
              </div>
              <div className="flex gap-4 text-xs text-mute">
                {g.powerWatts !== null && <span>{Math.round(g.powerWatts)} W</span>}
                {g.clockMhz !== null && <span>{g.clockMhz} MHz</span>}
                {g.fan !== null && <span>Fan {Math.round(g.fan)}%</span>}
              </div>
            </>
          ) : (
            <p className="text-[13px] text-mute">Live graphics numbers need an NVIDIA card for now. {card ? `Found: ${card.info.name}.` : ""}</p>
          )}
        </Card>
        <Card className="gap-3">
          <div className="flex items-center gap-2">
            <MemoryStick size={16} className="text-acc" />
            <span className="label-caps flex-1">Memory</span>
          </div>
          <BigNumber value={(snap.ramUsed / 1e9).toFixed(1)} unit={`/ ${Math.round(snap.ramTotal / 1e9)} GB`} />
          <ProgressBar value={snap.ramUsed / Math.max(1, snap.ramTotal)} tone={snap.ramUsed / snap.ramTotal > 0.9 ? "warn" : "accent"} />
          <small className="text-xs text-mute">
            {snap.processCount} programs running{snap.swapTotal > 0 ? ` · page file ${formatBytes(snap.swapUsed)}` : ""}
          </small>
        </Card>
        <Card className="gap-3">
          <div className="flex items-center gap-2">
            <Gauge size={16} className="text-acc" />
            <span className="label-caps flex-1">What's holding FPS back</span>
          </div>
          {verdicts.slice(0, 1).map((v) => (
            <div key={v.kind} className="flex flex-col gap-1.5">
              <b className="text-[15px] font-semibold">{v.title}</b>
              <p className="text-xs text-mute">{v.detail}</p>
              <p className="text-xs">
                <span className="text-acc">Fix: </span>
                {v.fix}
              </p>
            </div>
          ))}
          {verdicts.length > 1 && <small className="text-xs text-faint">+ {verdicts.slice(1).map((v) => v.title.toLowerCase()).join(", ")}</small>}
          {verdicts.length === 0 && <p className="text-xs text-mute">Watching… it needs about 10 seconds.</p>}
        </Card>
      </div>

      <div className="grid grid-cols-1 gap-4 xl:grid-cols-2">
        <Card className="gap-3">
          <h3 className="font-semibold">Usage</h3>
          <LineChart max={100} unit="%" labels={range} series={[{ label: "CPU", color: "var(--acc)", values: history.map((p) => p.cpu) }, { label: "GPU", color: "var(--acc2)", values: history.map((p) => p.gpu) }, { label: "RAM", color: "var(--faint)", values: history.map((p) => p.ram) }]} />
        </Card>
        <Card className="gap-3">
          <div className="flex items-center gap-2">
            <Thermometer size={16} className="text-acc" />
            <h3 className="flex-1 font-semibold">Temperatures</h3>
            <small className="text-xs text-faint">Toast if the GPU passes 88 °C</small>
          </div>
          <LineChart max={100} unit="°" labels={range} series={[{ label: "CPU", color: "var(--warn)", values: history.map((p) => p.cpuTemp) }, { label: "GPU", color: "var(--bad)", values: history.map((p) => p.gpuTemp) }]} />
          {history.every((p) => p.cpuTemp === null) && <small className="text-xs text-faint">Windows doesn't share the CPU temperature on this PC without extra drivers.</small>}
        </Card>
      </div>

      <div className="grid grid-cols-1 gap-4 xl:grid-cols-[minmax(0,2fr)_minmax(0,1fr)]">
        <Card className="gap-0 p-0">
          <div className="flex items-center gap-3 px-5 pt-4 pb-3">
            <h3 className="flex-1 font-semibold">Top programs</h3>
            <Tabs items={[{ id: "cpu", label: "By CPU" }, { id: "memory", label: "By memory" }]} value={sortBy} onChange={setSortBy} />
          </div>
          <table className="w-full text-[13px]">
            <thead>
              <tr className="border-t border-line text-left text-xs text-faint">
                <th className="px-5 py-2 font-medium">Program</th>
                <th className="py-2 font-medium">CPU</th>
                <th className="py-2 font-medium">Memory</th>
                <th className="py-2" />
              </tr>
            </thead>
            <tbody>
              {procs.map((p) => (
                <tr key={p.pid} className="border-t border-line">
                  <td className="max-w-[280px] truncate px-5 py-2">{p.name}</td>
                  <td className="py-2 font-mono">{p.cpu.toFixed(1)}%</td>
                  <td className="py-2 font-mono">{formatBytes(p.memory)}</td>
                  <td className="py-2 pr-4 text-right">
                    {p.protected ? (
                      <span className="inline-flex items-center gap-1 text-xs text-faint" title="Part of Windows: Wain Hub never closes it">
                        <Lock size={12} /> Windows
                      </span>
                    ) : (
                      <Button size="s" look="ghost" icon={<X size={13} />} onClick={() => setEnding(p)}>
                        Close
                      </Button>
                    )}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </Card>
        <div className="flex flex-col gap-4">
          <Card className="gap-3">
            <h3 className="font-semibold">Graphics driver</h3>
            {cards.state === "loading" && <Skeleton className="h-12 rounded-md" />}
            {cards.state === "error" && <p className="text-xs text-mute">Couldn't read it: {cards.error}</p>}
            {card && (
              <>
                <Stat label={card.info.name} value={card.friendlyVersion ?? card.info.driverVersion} hint={card.info.driverDate ? `Released ${new Date(card.info.driverDate * 1000).toLocaleDateString()}` : undefined} />
                {card.advice ? <p className="rounded-md bg-warn-soft px-3 py-2 text-xs text-warn">{card.advice}</p> : <p className="text-xs text-good">Recent driver. Nothing to do.</p>}
              </>
            )}
          </Card>
          <Card className="gap-3">
            <div className="flex items-center gap-2">
              <HardDrive size={16} className="text-acc" />
              <h3 className="font-semibold">Storage</h3>
            </div>
            {snap.disks.map((d) => (
              <div key={d.mount} className="flex flex-col gap-1">
                <div className="flex justify-between text-[13px]">
                  <span>
                    {d.mount.replace(/\\$/, "")} {d.name}
                  </span>
                  <span className="font-mono text-xs text-mute">{formatBytes(d.free)} free</span>
                </div>
                <ProgressBar value={percent(d.total - d.free, d.total) / 100} tone={d.free / d.total < 0.1 ? "warn" : "accent"} />
              </div>
            ))}
          </Card>
        </div>
      </div>

      <Dialog
        open={ending !== null}
        title={`Close ${ending?.name ?? ""}?`}
        description="It's asked to close politely, like clicking its X, so it can save. Force only if it won't close."
        onClose={() => setEnding(null)}
        footer={
          <>
            <Button look="danger" onClick={() => ending && void end(ending, true)}>
              Force close
            </Button>
            <span className="flex-1" />
            <Button look="ghost" onClick={() => setEnding(null)}>
              Cancel
            </Button>
            <Button look="primary" onClick={() => ending && void end(ending, false)}>
              Close it
            </Button>
          </>
        }
      />
    </div>
  );
}
