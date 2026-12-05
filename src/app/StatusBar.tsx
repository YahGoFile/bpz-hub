import { useEffect, useState } from "react";
import { Cpu, HardDrive, MemoryStick, MonitorCog, Radio } from "lucide-react";
import { formatBytes } from "../lib/format";
import { api } from "../features/space-finder/api";
import type { DriveInfo } from "../features/space-finder/types";
import { useSystemSnapshot } from "./system";

function Stat({ icon, label, value }: { icon: React.ReactNode; label: string; value: string }) {
  return (
    <span className="flex items-center gap-1.5">
      <span className="text-faint">{icon}</span>
      <em className="not-italic font-sans text-[10px] font-semibold tracking-[0.12em] text-faint">{label}</em>
      <span>{value}</span>
    </span>
  );
}

/** Always-visible live numbers: CPU, RAM, GPU, server ping, C: free. */
export function StatusBar() {
  const snapshot = useSystemSnapshot();
  const [system, setSystem] = useState<DriveInfo | null>(null);
  const [clock, setClock] = useState(() => new Date());

  useEffect(() => {
    api
      .drives()
      .then((drives) => setSystem(drives.find((d) => d.root.toUpperCase().startsWith("C:")) ?? drives[0] ?? null))
      .catch(() => setSystem(null));
    const timer = window.setInterval(() => setClock(new Date()), 15_000);
    return () => window.clearInterval(timer);
  }, []);

  return (
    <footer className="col-span-2 flex items-center gap-5 whitespace-nowrap border-t border-line bg-side px-4 font-mono text-[11px]">
      <Stat icon={<Cpu size={12} />} label="CPU" value={snapshot ? `${Math.round(snapshot.cpu)}%` : "…"} />
      <Stat
        icon={<MemoryStick size={12} />}
        label="RAM"
        value={snapshot ? `${(snapshot.ramUsed / 1e9).toFixed(1)} / ${Math.round(snapshot.ramTotal / 1e9)} GB` : "…"}
      />
      {snapshot?.gpu !== null && snapshot?.gpu !== undefined && (
        <Stat icon={<MonitorCog size={12} />} label="GPU" value={`${Math.round(snapshot.gpu)}%${snapshot.gpuTemp ? ` · ${Math.round(snapshot.gpuTemp)} °C` : ""}`} />
      )}
      {snapshot?.serverOnline !== null && snapshot?.serverOnline !== undefined && (
        <Stat icon={<Radio size={12} />} label="SERVER" value={snapshot.serverOnline ? `${snapshot.serverPing ? Math.round(snapshot.serverPing) : "–"} ms` : "offline"} />
      )}
      {system && <Stat icon={<HardDrive size={12} />} label={system.root.replace(/\\$/, "")} value={`${formatBytes(system.free)} free`} />}
      <span className="flex-1" />
      <span>{clock.toLocaleTimeString([], { hour: "numeric", minute: "2-digit" }).toLowerCase()}</span>
      <span className="text-faint">v0.1.0</span>
    </footer>
  );
}
