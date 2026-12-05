import { useState } from "react";
import { Tabs } from "../../components/ui";
import { PageHead } from "../../components/kit";
import { CrashTab } from "./CrashTab";
import { GtaTab } from "./GtaTab";
import { ModsTab } from "./ModsTab";
import { ServerTab } from "./ServerTab";

type Tab = "server" | "mods" | "crash" | "gta";

export function FivemPage() {
  const [tab, setTab] = useState<Tab>("server");
  return (
    <div className="flex flex-col gap-5 animate-in">
      <PageHead title="FiveM" blurb="Your server live, restart watch, crew radar, mods, crash doctor and GTA presets." />
      <div>
        <Tabs
          items={[
            { id: "server", label: "Server" },
            { id: "mods", label: "Mods" },
            { id: "crash", label: "Crash doctor" },
            { id: "gta", label: "GTA graphics" },
          ]}
          value={tab}
          onChange={setTab}
        />
      </div>
      {tab === "server" && <ServerTab />}
      {tab === "mods" && <ModsTab />}
      {tab === "crash" && <CrashTab />}
      {tab === "gta" && <GtaTab />}
    </div>
  );
}
