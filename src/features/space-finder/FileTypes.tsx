import { Card } from "../../components/ui";
import { formatBytes, formatCount, percent } from "../../lib/format";
import { CategoryIcon } from "./categoryIcon";
import { useSpaceFinder } from "./store";

export function FileTypes() {
  const { overview } = useSpaceFinder();
  if (!overview) {
    return null;
  }
  const total = Math.max(1, overview.stats.bytes);
  const biggest = overview.categories[0]?.bytes ?? 1;

  return (
    <div className="grid gap-4 grid-cols-[minmax(0,1fr)_380px] max-[1100px]:grid-cols-1">
      <Card className="gap-2">
        <div className="flex items-center">
          <h3 className="flex-1 text-[15px] font-semibold">
            {overview.categories[0] ? `${overview.categories[0].label} take up the most space` : "What kind of files"}
          </h3>
          <span className="text-xs text-mute">{formatCount(overview.stats.files)} files</span>
        </div>
        <ul className="mt-2 flex flex-col gap-3">
          {overview.categories.map((cat, i) => (
            <li key={cat.category} className="grid grid-cols-[28px_160px_minmax(0,1fr)_90px_54px] items-center gap-3 text-[13px]">
              <span className="text-mute">
                <CategoryIcon category={cat.category} />
              </span>
              <span className="truncate">{cat.label}</span>
              <span className="h-5 rounded-sm bg-hover overflow-hidden">
                <span
                  className="block h-full rounded-sm"
                  style={{
                    width: `${percent(cat.bytes, biggest)}%`,
                    background: i === 0 ? "var(--acc)" : "color-mix(in srgb, var(--acc2) 60%, var(--card))",
                  }}
                />
              </span>
              <span className="text-right font-mono text-xs">{formatBytes(cat.bytes)}</span>
              <span className="text-right font-mono text-xs text-mute">{percent(cat.bytes, total).toFixed(0)}%</span>
            </li>
          ))}
        </ul>
      </Card>
      <Card className="gap-2">
        <span className="label-caps">Top file extensions</span>
        <table className="w-full text-[13px]">
          <tbody>
            {overview.extensions.slice(0, 14).map((ext) => (
              <tr key={ext.extension} className="border-t border-line first:border-t-0 [&>td]:py-2">
                <td className="font-mono">.{ext.extension}</td>
                <td className="text-right text-mute">{formatCount(ext.files)} files</td>
                <td className="text-right font-mono">{formatBytes(ext.bytes)}</td>
              </tr>
            ))}
          </tbody>
        </table>
        {overview.stats.cloudOnlyBytes > 0 && (
          <p className="mt-2 text-xs text-mute">
            {formatBytes(overview.stats.cloudOnlyBytes)} of OneDrive files are online-only, so they don't use this drive and aren't counted.
          </p>
        )}
      </Card>
    </div>
  );
}
