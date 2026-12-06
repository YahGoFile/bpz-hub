import { Eye, EyeOff, Minus, Search, Square, X } from "lucide-react";
import { useApp } from "./appStore";
import { windowControls } from "./system";

/** Custom title bar: the empty space drags the window. */
export function TitleBar() {
  const setPalette = useApp((s) => s.setPalette);
  const streamMode = useApp((s) => s.streamMode);
  const setStreamMode = useApp((s) => s.setStreamMode);
  return (
    <header data-tauri-drag-region className="flex h-12 items-center gap-2 border-b border-line pl-8">
      <button
        type="button"
        onClick={() => setPalette(true)}
        className="flex h-[34px] w-[440px] max-w-[50%] items-center gap-2.5 rounded-md border border-line bg-card pl-3 pr-2 text-left text-faint hover:border-line2"
      >
        <Search size={16} />
        <span className="flex-1 text-[13px]">Search pages and actions</span>
        <kbd className="rounded-[5px] border border-line2 bg-raised px-1.5 font-mono text-[11px] text-mute">Ctrl K</kbd>
      </button>
      <div data-tauri-drag-region className="flex-1 self-stretch" />
      <button
        type="button"
        onClick={() => setStreamMode(!streamMode)}
        aria-pressed={streamMode}
        title={streamMode ? "Stream mode on: names and addresses hidden" : "Stream mode: hide names and addresses on screen"}
        className={`mr-2 flex h-8 items-center gap-1.5 rounded-md px-2.5 text-xs font-semibold ${streamMode ? "bg-bad text-white" : "text-mute hover:bg-hover hover:text-ink"}`}
      >
        {streamMode ? <EyeOff size={15} /> : <Eye size={15} />}
        {streamMode ? "LIVE" : "Stream"}
      </button>
      <div className="flex self-stretch">
        <button type="button" aria-label="Minimise" onClick={windowControls.minimize} className="grid w-[46px] place-items-center text-mute hover:bg-hover hover:text-ink">
          <Minus size={16} />
        </button>
        <button type="button" aria-label="Maximise" onClick={windowControls.toggleMaximize} className="grid w-[46px] place-items-center text-mute hover:bg-hover hover:text-ink">
          <Square size={12} />
        </button>
        <button type="button" aria-label="Close" onClick={windowControls.close} className="grid w-[46px] place-items-center text-mute hover:bg-[#E81123] hover:text-white">
          <X size={16} />
        </button>
      </div>
    </header>
  );
}
