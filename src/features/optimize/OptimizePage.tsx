import { Tabs } from "../../components/ui";
import { useApp } from "../../app/appStore";
import { SpaceFinderPage } from "../space-finder/SpaceFinderPage";
import { useSpaceFinder } from "../space-finder/store";
import { MaxFps } from "./MaxFps";
import { PowerPlans } from "./PowerPlans";
import { StartupApps } from "./StartupApps";
import { Tweaks } from "./Tweaks";
import { UndoHistory } from "./UndoHistory";

export function OptimizePage() {
  const { optimizeTab, setOptimizeTab } = useApp();
  return (
    <div className="flex flex-col gap-5">
      <div>
        <Tabs
          items={[
            { id: "fps", label: "Max FPS" },
            { id: "space", label: "Space Finder" },
            { id: "startup", label: "Startup apps" },
            { id: "power", label: "Power plan" },
            { id: "tweaks", label: "Tweaks" },
            { id: "history", label: "Undo history" },
          ]}
          value={optimizeTab}
          onChange={setOptimizeTab}
        />
      </div>
      {optimizeTab === "fps" ? (
        <MaxFps />
      ) : optimizeTab === "space" ? (
        <SpaceFinderPage />
      ) : optimizeTab === "startup" ? (
        <StartupApps />
      ) : optimizeTab === "power" ? (
        <PowerPlans />
      ) : optimizeTab === "tweaks" ? (
        <Tweaks />
      ) : (
        <div className="flex flex-col gap-4">
          <div>
            <h1 className="text-[28px] font-bold tracking-tight leading-tight">
              Undo history
            </h1>
            <p className="text-[13px] text-mute">
              Everything Wain Hub changed, with a way back.
            </p>
          </div>
          <UndoHistory
            onOpenRecycleBin={() => {
              setOptimizeTab("space");
              useSpaceFinder.getState().setTab("bin");
            }}
          />
        </div>
      )}
    </div>
  );
}
