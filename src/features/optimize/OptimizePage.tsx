import { Tabs } from "../../components/ui";
import { useApp } from "../../app/appStore";
import { SpaceFinderPage } from "../space-finder/SpaceFinderPage";
import { useSpaceFinder } from "../space-finder/store";
import { UndoHistory } from "./UndoHistory";

export function OptimizePage() {
  const { optimizeTab, setOptimizeTab } = useApp();
  return (
    <div className="flex flex-col gap-5">
      <div>
        <Tabs
          items={[
            { id: "space", label: "Space Finder" },
            { id: "history", label: "Undo history" },
          ]}
          value={optimizeTab}
          onChange={setOptimizeTab}
        />
      </div>
      {optimizeTab === "space" ? (
        <SpaceFinderPage />
      ) : (
        <div className="flex flex-col gap-4">
          <div>
            <h1 className="text-[28px] font-bold tracking-tight leading-tight">
              Undo history
            </h1>
            <p className="text-[13px] text-mute">
              Everything BPZ Hub changed, with a way back.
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
