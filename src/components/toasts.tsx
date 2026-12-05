import { create } from "zustand";
import { CircleAlert, CircleCheck, Info, TriangleAlert, X } from "lucide-react";
import { Button } from "./ui";

export type ToastTone = "info" | "good" | "warn" | "bad";

export interface Toast {
  id: number;
  tone: ToastTone;
  title: string;
  body?: string;
  action?: { label: string; run: () => void };
}

interface ToastStore {
  toasts: Toast[];
  push: (toast: Omit<Toast, "id">) => void;
  dismiss: (id: number) => void;
}

let nextId = 1;

export const useToasts = create<ToastStore>((set, get) => ({
  toasts: [],
  push: (toast) => {
    const id = nextId++;
    set({ toasts: [...get().toasts, { ...toast, id }].slice(-4) });
    // Toasts with an Undo stay longer, so there's time to press it.
    window.setTimeout(() => get().dismiss(id), toast.action ? 12_000 : 5_200);
  },
  dismiss: (id) => set({ toasts: get().toasts.filter((t) => t.id !== id) }),
}));

export const toast = (t: Omit<Toast, "id">) => useToasts.getState().push(t);

const ICONS = {
  info: <Info size={20} className="text-acc2" />,
  good: <CircleCheck size={20} className="text-good" />,
  warn: <TriangleAlert size={20} className="text-warn" />,
  bad: <CircleAlert size={20} className="text-bad" />,
};

export function Toaster() {
  const { toasts, dismiss } = useToasts();
  return (
    <div className="fixed right-5 bottom-12 z-50 flex w-[380px] max-w-[calc(100vw-40px)] flex-col gap-2.5" aria-live="polite">
      {toasts.map((t) => (
        <div key={t.id} className="flex gap-3 rounded-lg border border-line2 bg-raised p-3.5 pl-4 shadow-[0_24px_64px_rgba(0,0,0,.55)] animate-in">
          <span className="mt-0.5">{ICONS[t.tone]}</span>
          <div className="flex-1">
            <b className="block text-[15px] font-semibold">{t.title}</b>
            {t.body && <small className="text-[13px] text-mute">{t.body}</small>}
            {t.action && (
              <div className="mt-2">
                <Button
                  size="s"
                  onClick={() => {
                    t.action?.run();
                    dismiss(t.id);
                  }}
                >
                  {t.action.label}
                </Button>
              </div>
            )}
          </div>
          <button type="button" aria-label="Dismiss" onClick={() => dismiss(t.id)} className="text-faint hover:text-ink self-start">
            <X size={16} />
          </button>
        </div>
      ))}
    </div>
  );
}
