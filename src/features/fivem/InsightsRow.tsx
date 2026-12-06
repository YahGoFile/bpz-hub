import { Award, CalendarClock, Lock } from "lucide-react";
import { Card, Skeleton } from "../../components/ui";
import { useLoad } from "../../components/kit";
import { hub, utcOffset } from "../hub/api";

const DAYS = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

/** Best time to play: average players by weekday and hour (4 weeks of polling). */
export function Heatmap() {
  const map = useLoad(() => hub.heatmap(utcOffset()));
  const cells = map.data?.cells ?? [];
  const max = Math.max(1, ...cells.flat().filter((v): v is number => v !== null));
  const seen = cells.flat().some((v) => v !== null);
  return (
    <Card className="gap-3">
      <div className="flex items-center gap-2">
        <CalendarClock size={16} className="text-acc" />
        <h3 className="flex-1 font-semibold">Best time to play</h3>
      </div>
      {map.state === "loading" && <Skeleton className="h-36 rounded-md" />}
      {map.data && !seen && <p className="text-[13px] text-mute">Learning. Each 5 minutes Wain Hub is open adds to the map; after a few days the busy and quiet times show up.</p>}
      {seen && (
        <>
          <div className="grid gap-[3px]" style={{ gridTemplateColumns: "34px repeat(24, minmax(0, 1fr))" }}>
            {cells.map((row, d) => (
              <div key={d} className="contents">
                <span className="text-[10px] leading-[14px] text-faint">{DAYS[d]}</span>
                {row.map((v, h) => (
                  <span
                    key={h}
                    title={v === null ? `${DAYS[d]} ${h}:00, no data` : `${DAYS[d]} ${h}:00, about ${Math.round(v)} players`}
                    className="h-[14px] rounded-[3px]"
                    style={{ background: v === null ? "var(--inset)" : `color-mix(in srgb, var(--acc) ${Math.round(12 + (v / max) * 88)}%, var(--inset))` }}
                  />
                ))}
              </div>
            ))}
            <span />
            {Array.from({ length: 24 }, (_, h) => (
              <span key={h} className="text-center text-[9px] text-faint">
                {h % 6 === 0 ? (h === 0 ? "12a" : h === 12 ? "12p" : h < 12 ? `${h}a` : `${h - 12}p`) : ""}
              </span>
            ))}
          </div>
          <div className="flex flex-col gap-0.5 text-xs text-mute">
            {map.data?.quietest && <span>Quietest: {map.data.quietest}. Walk straight in.</span>}
            {map.data?.busiest && <span>Busiest: {map.data.busiest}. Expect a queue.</span>}
          </div>
        </>
      )}
    </Card>
  );
}

export function Badges() {
  const badges = useLoad(() => hub.badges(utcOffset()));
  const earned = badges.data?.filter((b) => b.earned).length ?? 0;
  return (
    <Card className="gap-3">
      <div className="flex items-center gap-2">
        <Award size={16} className="text-acc" />
        <h3 className="flex-1 font-semibold">Badges</h3>
        {badges.data && <span className="font-mono text-xs text-mute">{earned} of {badges.data.length}</span>}
      </div>
      {badges.state === "loading" && <Skeleton className="h-36 rounded-md" />}
      <ul className="grid grid-cols-2 gap-2">
        {badges.data?.map((b) => (
          <li key={b.id} className={`flex items-start gap-2 rounded-md border p-2.5 ${b.earned ? "border-acc/50 bg-soft" : "border-line"}`} title={b.how}>
            <span className={`mt-0.5 grid size-7 shrink-0 place-items-center rounded-full ${b.earned ? "bg-acc text-on" : "bg-raised text-faint"}`}>{b.earned ? <Award size={14} /> : <Lock size={12} />}</span>
            <span className="min-w-0">
              <b className={`block truncate text-[13px] font-medium ${b.earned ? "" : "text-mute"}`}>{b.name}</b>
              <small className="block text-[11px] leading-tight text-faint">{b.earned ? b.how : (b.progress ?? b.how)}</small>
            </span>
          </li>
        ))}
      </ul>
    </Card>
  );
}
