import { Archive, Code, Cpu, Disc, File, FileText, Film, Folder, Gamepad2, Image, Music, Package, ScrollText } from "lucide-react";
import type { Category } from "./types";

export function CategoryIcon({ category, folder = false, size = 16 }: { category: Category; folder?: boolean; size?: number }) {
  if (folder) {
    return <Folder size={size} />;
  }
  switch (category) {
    case "video":
      return <Film size={size} />;
    case "audio":
      return <Music size={size} />;
    case "images":
      return <Image size={size} />;
    case "archives":
      return <Archive size={size} />;
    case "installers":
      return <Package size={size} />;
    case "diskImages":
      return <Disc size={size} />;
    case "gameData":
      return <Gamepad2 size={size} />;
    case "programs":
      return <Cpu size={size} />;
    case "documents":
      return <FileText size={size} />;
    case "code":
      return <Code size={size} />;
    case "logsAndTemp":
      return <ScrollText size={size} />;
    case "other":
      return <File size={size} />;
  }
}
