// Small building blocks that match the Figma components (Design System page).
import { useEffect, useRef, type ButtonHTMLAttributes, type ReactNode } from "react";
import { createPortal } from "react-dom";
import { X } from "lucide-react";

type ButtonStyle = "primary" | "secondary" | "ghost" | "danger" | "onHighlight";

const BUTTON_STYLES: Record<ButtonStyle, string> = {
  primary: "bg-acc text-on hover:brightness-110",
  secondary: "bg-raised text-ink border border-line hover:bg-hover",
  ghost: "text-mute hover:text-ink hover:bg-hover",
  danger: "bg-bad-soft text-bad hover:brightness-125",
  onHighlight: "bg-hi-ink text-acc hover:brightness-110",
};

interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  look?: ButtonStyle;
  size?: "m" | "s";
  icon?: ReactNode;
}

export function Button({ look = "secondary", size = "m", icon, className = "", children, ...rest }: ButtonProps) {
  const sizing = size === "m" ? "min-h-[38px] px-4 gap-2" : "min-h-[30px] px-3 gap-1.5";
  return (
    <button
      type="button"
      className={`inline-flex items-center justify-center rounded-md text-[13px] font-semibold whitespace-nowrap transition active:translate-y-px disabled:opacity-45 disabled:cursor-not-allowed ${sizing} ${BUTTON_STYLES[look]} ${className}`}
      {...rest}
    >
      {icon}
      {children}
    </button>
  );
}

export function Card({
  children,
  highlighted = false,
  className = "",
}: {
  children: ReactNode;
  highlighted?: boolean;
  className?: string;
}) {
  const look = highlighted
    ? "bg-acc text-hi-ink shadow-[0_8px_32px_-4px_color-mix(in_srgb,var(--acc)_40%,transparent)]"
    : "bg-card border border-line";
  return (
    <section data-highlight={highlighted || undefined} className={`rounded-lg flex flex-col ${/(^|\s)p-/.test(className) ? "" : "p-5"} ${/(^|\s)gap-/.test(className) ? "" : "gap-4"} ${look} ${className}`}>
      {children}
    </section>
  );
}

type Tone = "neutral" | "accent" | "good" | "warn" | "bad";
const CHIP_TONES: Record<Tone, string> = {
  neutral: "bg-raised text-mute",
  accent: "bg-soft text-acc",
  good: "bg-good-soft text-good",
  warn: "bg-warn-soft text-warn",
  bad: "bg-bad-soft text-bad",
};

export function Chip({ tone = "neutral", dot = true, children }: { tone?: Tone; dot?: boolean; children: ReactNode }) {
  return (
    <span
      className={`inline-flex items-center gap-1.5 rounded-full py-1 pr-2.5 ${dot ? "pl-2" : "pl-2.5"} text-[10px] font-semibold uppercase tracking-[0.12em] whitespace-nowrap ${CHIP_TONES[tone]}`}
    >
      {dot && <i className="size-1.5 rounded-full bg-current" aria-hidden />}
      {children}
    </span>
  );
}

export function ProgressBar({ value, tone = "accent", className = "" }: { value: number; tone?: Tone | "steel"; className?: string }) {
  const color =
    tone === "good" ? "bg-good" : tone === "warn" ? "bg-warn" : tone === "bad" ? "bg-bad" : tone === "steel" ? "bg-acc2" : "bg-acc";
  const width = `${Math.round(Math.max(0, Math.min(1, value)) * 100)}%`;
  return (
    <div className={`h-1.5 rounded-full bg-hover overflow-hidden ${className}`} role="presentation">
      <div className={`h-full rounded-full transition-[width] duration-500 ${color}`} style={{ width }} />
    </div>
  );
}

export interface TabItem<T extends string> {
  id: T;
  label: string;
  badge?: string;
}

export function Tabs<T extends string>({ items, value, onChange }: { items: TabItem<T>[]; value: T; onChange: (id: T) => void }) {
  return (
    <div role="tablist" className="inline-flex flex-wrap gap-0.5 p-[3px] rounded-md bg-card border border-line">
      {items.map((item) => {
        const active = item.id === value;
        return (
          <button
            key={item.id}
            type="button"
            role="tab"
            aria-selected={active}
            onClick={() => onChange(item.id)}
            className={`px-3.5 py-[5px] rounded-sm text-[13px] whitespace-nowrap flex items-center gap-1.5 ${
              active ? "bg-raised text-ink font-medium shadow-[0_1px_2px_rgba(0,0,0,.35)]" : "text-mute hover:text-ink"
            }`}
          >
            {item.label}
            {item.badge && <span className="font-mono text-[11px] text-faint">{item.badge}</span>}
          </button>
        );
      })}
    </div>
  );
}

export function Skeleton({ className = "" }: { className?: string }) {
  return <i className={`block rounded-sm bg-hover animate-pulse-soft ${className}`} aria-hidden />;
}

export function Checkbox({ checked, onChange, label, disabled }: { checked: boolean; onChange: (next: boolean) => void; label: string; disabled?: boolean }) {
  return (
    <input
      type="checkbox"
      aria-label={label}
      checked={checked}
      disabled={disabled}
      onChange={(event) => onChange(event.target.checked)}
      className="size-4 accent-[var(--acc)] cursor-pointer disabled:cursor-not-allowed"
    />
  );
}

export function StateMessage({
  kind,
  icon,
  title,
  body,
  actions,
  details,
}: {
  kind: "empty" | "error";
  icon: ReactNode;
  title: string;
  body: string;
  actions?: ReactNode;
  details?: string;
}) {
  return (
    <div className="mx-auto mt-6 w-[460px] max-w-full rounded-xl border border-line bg-card px-8 py-10 flex flex-col items-center gap-3 text-center animate-in">
      <div className={`size-14 rounded-full grid place-items-center mb-1 ${kind === "error" ? "bg-bad-soft text-bad" : "bg-raised text-mute"}`}>{icon}</div>
      <h2 className="text-lg font-semibold tracking-tight">{title}</h2>
      <p className="text-[13px] text-mute max-w-[360px]">{body}</p>
      {actions && <div className="flex gap-2 mt-2">{actions}</div>}
      {details && (
        <details className="w-full text-left text-xs text-faint mt-1">
          <summary className="cursor-pointer">Technical details</summary>
          <pre className="mt-2 whitespace-pre-wrap rounded-md border border-line bg-inset p-2.5 font-mono text-[11px] text-mute">{details}</pre>
        </details>
      )}
    </div>
  );
}

export function Dialog({
  open,
  title,
  description,
  icon,
  children,
  footer,
  onClose,
  wide = false,
}: {
  open: boolean;
  title: string;
  description?: string;
  icon?: ReactNode;
  children?: ReactNode;
  footer: ReactNode;
  onClose: () => void;
  wide?: boolean;
}) {
  const panel = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!open) {
      return;
    }
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        onClose();
      }
    };
    window.addEventListener("keydown", onKey);
    panel.current?.querySelector<HTMLElement>("button, [href], input")?.focus();
    return () => window.removeEventListener("keydown", onKey);
  }, [open, onClose]);

  if (!open) {
    return null;
  }
  // Rendered at the top of the page: an animated parent would otherwise trap
  // a fixed overlay (see vault Fixes/"Panel trapped by page animation").
  return createPortal(
    <div className="fixed inset-0 z-40 grid place-items-center bg-black/60 backdrop-blur-[2px] p-6" onMouseDown={(e) => e.target === e.currentTarget && onClose()}>
      <div
        ref={panel}
        role="dialog"
        aria-modal="true"
        aria-label={title}
        className={`${wide ? "w-[760px]" : "w-[620px]"} max-w-full max-h-[90vh] flex flex-col overflow-hidden rounded-xl border border-line2 bg-raised shadow-[0_24px_64px_rgba(0,0,0,.55)] animate-pop`}
      >
        <div className="flex gap-3.5 px-6 pt-5 pb-1">
          {icon && <span className="size-9 shrink-0 rounded-[9px] bg-soft text-acc grid place-items-center">{icon}</span>}
          <div className="flex-1">
            <h2 className="text-lg font-semibold tracking-tight">{title}</h2>
            {description && <p className="text-[13px] text-mute mt-1">{description}</p>}
          </div>
          <button type="button" onClick={onClose} aria-label="Close" className="size-8 grid place-items-center rounded-md text-faint hover:bg-hover hover:text-ink">
            <X size={16} />
          </button>
        </div>
        <div className="px-6 py-4 flex flex-col gap-3.5 overflow-auto scroll-thin">{children}</div>
        <div className="px-6 py-3.5 border-t border-line bg-card flex items-center gap-2">{footer}</div>
      </div>
    </div>,
    document.body,
  );
}

/** Big number + small unit, as on every stat card. */
export function BigNumber({ value, unit, size = "l" }: { value: string; unit?: string; size?: "xl" | "l" | "m" | "s" }) {
  const sizes = { xl: "text-[64px]", l: "text-[44px]", m: "text-[32px]", s: "text-2xl" };
  return (
    <div className="flex items-baseline">
      <span className={`num ${sizes[size]}`}>{value}</span>
      {unit && <span className="unit">{unit}</span>}
    </div>
  );
}
