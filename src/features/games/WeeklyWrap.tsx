import { useEffect, useRef, useState } from "react";
import { Copy, Download, Share2, Trophy } from "lucide-react";
import { save as saveDialog } from "@tauri-apps/plugin-dialog";
import { BigNumber, Button, Card, Dialog, Skeleton } from "../../components/ui";
import { Bars, errorText, formatMins, useLoad } from "../../components/kit";
import { toast } from "../../components/toasts";
import { isTauri } from "../../lib/tauri";
import { hub, utcOffset } from "../hub/api";
import type { Wrap } from "../hub/types";

const DAYS = ["M", "T", "W", "T", "F", "S", "S"];

/** Draws the shareable card (1080 x 1350, Instagram/Discord friendly). */
export async function drawWrap(canvas: HTMLCanvasElement, w: Wrap): Promise<void> {
  await document.fonts.ready;
  const css = getComputedStyle(document.documentElement);
  const v = (name: string) => css.getPropertyValue(name).trim() || "#22d3ee";
  const [W, H] = [1080, 1350];
  canvas.width = W;
  canvas.height = H;
  const g = canvas.getContext("2d");
  if (!g) return;
  const bg = g.createLinearGradient(0, 0, W, H);
  bg.addColorStop(0, v("--bg"));
  bg.addColorStop(1, v("--card"));
  g.fillStyle = bg;
  g.fillRect(0, 0, W, H);
  // Accent glow.
  const glow = g.createRadialGradient(W * 0.85, H * 0.1, 0, W * 0.85, H * 0.1, 700);
  glow.addColorStop(0, `${v("--acc")}55`);
  glow.addColorStop(1, "transparent");
  g.fillStyle = glow;
  g.fillRect(0, 0, W, H);

  const start = new Date(w.weekStart * 1000);
  const range = `${start.toLocaleDateString([], { day: "numeric", month: "short" })} to ${new Date((w.weekStart + 6 * 86400) * 1000).toLocaleDateString([], { day: "numeric", month: "short" })}`;
  g.fillStyle = v("--acc");
  g.font = "600 34px 'Geist', sans-serif";
  g.fillText("MY WEEK IN GAMES", 90, 150);
  g.fillStyle = v("--mute");
  g.font = "400 30px 'Geist', sans-serif";
  g.fillText(range, 90, 200);

  g.fillStyle = v("--ink");
  g.font = "700 260px 'Barlow Condensed', sans-serif";
  const hours = w.hours >= 10 ? w.hours.toFixed(0) : w.hours.toFixed(1);
  g.fillText(hours, 80, 470);
  const hw = g.measureText(hours).width;
  g.fillStyle = v("--mute");
  g.font = "600 70px 'Barlow Condensed', sans-serif";
  g.fillText("HOURS", 100 + hw, 470);

  const stat = (label: string, value: string, x: number, y: number) => {
    g.fillStyle = v("--faint");
    g.font = "600 26px 'Geist', sans-serif";
    g.fillText(label.toUpperCase(), x, y);
    g.fillStyle = v("--ink");
    g.font = "700 64px 'Barlow Condensed', sans-serif";
    g.fillText(value, x, y + 66);
  };
  stat("Top game", w.topGame ? w.topGame[0] : "–", 90, 600);
  stat("Longest session", w.longest ? formatMins(w.longest[1]) : "–", 90, 760);
  stat("Sessions", String(w.sessions), 600, 760);
  stat("On Metro", `${w.fivemHours.toFixed(1)} h`, 600, 600);

  // Per-day bars.
  const top = Math.max(1, ...w.perDay);
  const [bx, by, bw, bh, gap] = [90, 1170, 110, 230, 18];
  w.perDay.forEach((h, i) => {
    const x = bx + i * (bw + gap);
    g.fillStyle = v("--inset");
    g.fillRect(x, by - bh, bw, bh);
    const height = h > 0 ? Math.max(8, (h / top) * bh) : 0;
    g.fillStyle = v("--acc");
    g.fillRect(x, by - height, bw, height);
    g.fillStyle = v("--faint");
    g.font = "600 26px 'Geist', sans-serif";
    g.fillText(DAYS[i]!, x + bw / 2 - 8, by + 40);
  });
  g.fillStyle = v("--faint");
  g.font = "500 26px 'Geist', sans-serif";
  g.fillText("Wain Hub", 90, H - 60);
}

export function WeeklyWrapCard() {
  const wrap = useLoad(() => hub.wrap(utcOffset()));
  const [open, setOpen] = useState(false);
  const canvas = useRef<HTMLCanvasElement>(null);
  const w = wrap.data;

  useEffect(() => {
    if (open && w && canvas.current) void drawWrap(canvas.current, w);
  }, [open, w]);

  const png = () => canvas.current?.toDataURL("image/png") ?? "";
  const savePng = async () => {
    try {
      if (!isTauri()) {
        const a = document.createElement("a");
        a.href = png();
        a.download = "my-week-in-games.png";
        a.click();
        return;
      }
      const path = await saveDialog({ defaultPath: "my-week-in-games.png", filters: [{ name: "Picture", extensions: ["png"] }] });
      if (path) {
        await hub.savePng(path, png());
        toast({ tone: "good", title: "Saved", body: "Ready to post in Discord." });
      }
    } catch (e) {
      toast({ tone: "bad", title: "Couldn't save it", body: errorText(e) });
    }
  };
  const copy = async () => {
    try {
      const blob = await new Promise<Blob | null>((r) => canvas.current?.toBlob(r, "image/png"));
      if (!blob) throw new Error("No picture");
      await navigator.clipboard.write([new ClipboardItem({ "image/png": blob })]);
      toast({ tone: "good", title: "Copied", body: "Paste it straight into Discord with Ctrl V." });
    } catch (e) {
      toast({ tone: "bad", title: "Couldn't copy the picture", body: errorText(e) });
    }
  };

  return (
    <Card className="gap-3">
      <div className="flex items-center gap-2">
        <Trophy size={16} className="text-acc" />
        <h3 className="flex-1 font-semibold">Your week in games</h3>
        <Button size="s" icon={<Share2 size={14} />} disabled={!w || w.sessions === 0} onClick={() => setOpen(true)}>
          Share
        </Button>
      </div>
      {wrap.state === "loading" && <Skeleton className="h-24 rounded-md" />}
      {w && w.sessions === 0 && <p className="text-[13px] text-mute">Nothing played yet this week. Wain Hub logs each game you play while it's open.</p>}
      {w && w.sessions > 0 && (
        <div className="grid grid-cols-[auto_1fr] items-end gap-6">
          <div className="flex flex-col gap-1">
            <BigNumber value={w.hours.toFixed(1)} unit="h" size="m" />
            <small className="text-xs text-mute">
              {w.topGame ? `Mostly ${w.topGame[0]}` : ""} · {w.sessions} sessions
            </small>
          </div>
          <Bars values={w.perDay} labels={DAYS} height={48} highlight={(new Date().getDay() + 6) % 7} />
        </div>
      )}
      <Dialog
        open={open}
        title="Share your week"
        description="Save the picture or copy it and paste into Discord."
        icon={<Share2 size={18} />}
        onClose={() => setOpen(false)}
        footer={
          <>
            <span className="flex-1" />
            <Button icon={<Copy size={16} />} onClick={() => void copy()}>
              Copy picture
            </Button>
            <Button look="primary" icon={<Download size={16} />} onClick={() => void savePng()}>
              Save as PNG
            </Button>
          </>
        }
      >
        <canvas ref={canvas} className="mx-auto w-full max-w-[360px] rounded-lg border border-line" aria-label="Weekly wrap picture" />
      </Dialog>
    </Card>
  );
}
