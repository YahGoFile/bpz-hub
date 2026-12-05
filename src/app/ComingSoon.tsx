import { HardDrive } from "lucide-react";
import { Button, Card, Chip } from "../components/ui";
import { useApp } from "./appStore";
import type { RouteInfo } from "./routes";

/** Sections that aren't built yet: say what's coming instead of a blank page. */
export function ComingSoon({ route }: { route: RouteInfo }) {
  const go = useApp((s) => s.go);
  const Icon = route.icon;
  return (
    <div className="flex flex-col gap-6 animate-in">
      <div className="flex items-center gap-3">
        <h1 className="text-[28px] font-bold tracking-tight">{route.label}</h1>
        <Chip tone="accent">Coming next</Chip>
      </div>
      <Card className="max-w-[640px] gap-3">
        <span className="grid size-12 place-items-center rounded-full bg-soft text-acc">
          <Icon size={22} />
        </span>
        <h2 className="text-lg font-semibold">This part of BPZ Hub is being built</h2>
        <p className="text-[13px] text-mute">{route.blurb} The design is done in the prototype; it gets built one section at a time.</p>
        <div className="flex gap-2">
          <Button look="primary" icon={<HardDrive size={16} />} onClick={() => go("optimize")}>
            Open Space Finder
          </Button>
        </div>
      </Card>
    </div>
  );
}
