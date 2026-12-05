import { useEffect, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { call, isTauri } from "../lib/tauri";

export interface SystemSnapshot {
  cpu: number;
  ramUsed: number;
  ramTotal: number;
  gpu: number | null;
  gpuTemp: number | null;
  serverPing: number | null;
  serverOnline: boolean | null;
}

/** Live CPU and memory, every 2 seconds. Sample numbers in the browser preview. */
export function useSystemSnapshot(): SystemSnapshot | null {
  const [snapshot, setSnapshot] = useState<SystemSnapshot | null>(null);
  useEffect(() => {
    let alive = true;
    const tick = async () => {
      try {
        const next = isTauri()
          ? await call<SystemSnapshot>("sys_snapshot")
          : { cpu: 18 + Math.random() * 12, ramUsed: 11.2e9 + Math.random() * 3e8, ramTotal: 34.3e9, gpu: 90 + Math.random() * 8, gpuTemp: 70 + Math.random() * 3, serverPing: 26 + Math.random() * 6, serverOnline: true };
        if (alive) {
          setSnapshot(next);
        }
      } catch {
        // Keep the last numbers; the bar never shows an error.
      }
    };
    void tick();
    const timer = window.setInterval(() => void tick(), 2000);
    return () => {
      alive = false;
      window.clearInterval(timer);
    };
  }, []);
  return snapshot;
}

/** Title-bar buttons. No-ops in the browser preview. */
export const windowControls = {
  minimize: () => (isTauri() ? void getCurrentWindow().minimize() : undefined),
  toggleMaximize: () => (isTauri() ? void getCurrentWindow().toggleMaximize() : undefined),
  close: () => (isTauri() ? void getCurrentWindow().close() : undefined),
};
