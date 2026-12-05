import { useEffect, useMemo, useRef, useState } from "react";
import { Lock } from "lucide-react";
import { formatBytes, formatCount, percent, plural } from "../../lib/format";
import { squarify } from "./squarify";
import type { FileEntry, NodeView } from "./types";

export type Block =
  | { kind: "folder"; index: number; name: string; size: number; denied: boolean; rank: number }
  | { kind: "file"; file: FileEntry; name: string; size: number }
  | { kind: "loose"; name: string; size: number; count: number }
  | { kind: "folded"; name: string; size: number; count: number };

/** What the map shows for one folder: sub-folders, big files, the rest. */
export function blocksFor(folder: NodeView): Block[] {
  const blocks: Block[] = folder.children.map((child, rank) => ({
    kind: "folder",
    index: child.index,
    name: child.name,
    size: child.size,
    denied: child.denied,
    rank,
  }));
  let bigTotal = 0;
  for (const file of folder.bigFiles) {
    bigTotal += file.size;
    const name = file.path.split(/[\\/]/).pop() ?? file.path;
    blocks.push({ kind: "file", file, name, size: file.size });
  }
  const loose = folder.ownSize - bigTotal;
  const looseCount = folder.ownFiles - folder.bigFiles.length;
  if (loose > 0 && looseCount > 0) {
    blocks.push({ kind: "loose", name: looseCount === 1 ? "1 other file here" : `${formatCount(looseCount)} other files here`, size: loose, count: looseCount });
  }
  if (folder.foldedSize > 0) {
    blocks.push({ kind: "folded", name: plural(folder.foldedCount, "small folder"), size: folder.foldedSize, count: folder.foldedCount });
  }
  return blocks;
}

function fill(block: Block): string {
  switch (block.kind) {
    case "folder": {
      const strength = Math.max(14, 46 - block.rank * 4);
      return `color-mix(in srgb, var(--acc) ${strength}%, var(--card))`;
    }
    case "file":
      return "color-mix(in srgb, var(--acc2) 34%, var(--card))";
    case "loose":
      return "color-mix(in srgb, var(--acc2) 16%, var(--card))";
    case "folded":
      return "var(--hover)";
  }
}

export function Treemap({
  folder,
  selected,
  onOpenFolder,
  onSelect,
}: {
  folder: NodeView;
  selected: string | null;
  onOpenFolder: (index: number) => void;
  onSelect: (block: Block) => void;
}) {
  const box = useRef<HTMLDivElement>(null);
  const [size, setSize] = useState({ w: 0, h: 0 });

  useEffect(() => {
    const element = box.current;
    if (!element) {
      return;
    }
    const observer = new ResizeObserver(([entry]) => {
      if (entry) {
        setSize({ w: entry.contentRect.width, h: entry.contentRect.height });
      }
    });
    observer.observe(element);
    return () => observer.disconnect();
  }, []);

  const placed = useMemo(
    () =>
      squarify(
        blocksFor(folder).map((block) => ({ value: block.size, item: block })),
        { x: 0, y: 0, w: size.w, h: size.h },
      ),
    [folder, size.w, size.h],
  );

  return (
    <div ref={box} className="relative h-full w-full overflow-hidden rounded-md" role="group" aria-label={`Map of ${folder.name}`}>
      {placed.map((rect) => {
        const block = rect.item;
        const key = block.kind === "folder" ? `d${block.index}` : block.kind === "file" ? `f${block.file.path}` : block.kind;
        const showName = rect.w > 86 && rect.h > 42;
        const showSize = rect.w > 52 && rect.h > 24;
        const isSelected = selected === key;
        const share = percent(block.size, folder.size).toFixed(1);
        return (
          <button
            key={key}
            type="button"
            title={`${block.name} · ${formatBytes(block.size)} (${share}%)`}
            onClick={() => onSelect(block)}
            onDoubleClick={() => block.kind === "folder" && !block.denied && onOpenFolder(block.index)}
            onKeyDown={(event) => {
              if (event.key === "Enter" && block.kind === "folder" && !block.denied) {
                onOpenFolder(block.index);
              }
            }}
            className={`absolute overflow-hidden text-left transition-[filter] hover:brightness-125 ${isSelected ? "z-10 outline-2 outline-ink -outline-offset-2" : ""}`}
            style={{
              left: rect.x,
              top: rect.y,
              width: Math.max(0, rect.w - 2),
              height: Math.max(0, rect.h - 2),
              background: block.kind === "folder" && block.denied ? "repeating-linear-gradient(45deg, var(--hover) 0 6px, var(--card) 6px 12px)" : fill(block),
              borderRadius: 6,
            }}
          >
            {(showName || showSize) && (
              <span className="absolute inset-x-2 top-1.5 flex flex-col leading-tight">
                {showName && (
                  <b className="flex items-center gap-1 truncate text-[12px] font-semibold text-ink">
                    {block.kind === "folder" && block.denied && <Lock size={11} />}
                    <span className="truncate">{block.name}</span>
                  </b>
                )}
                <span className="font-mono text-[11px] text-ink/70">{formatBytes(block.size)}</span>
              </span>
            )}
          </button>
        );
      })}
      {placed.length === 0 && size.w > 0 && (
        <div className="absolute inset-0 grid place-items-center text-[13px] text-mute">This folder is empty.</div>
      )}
    </div>
  );
}
