// Release builds only: no right-click menu, no dev tools keys, no reload,
// no dragging files in to navigate away. Text fields keep their normal menu.
const BLOCKED = new Set(["F5", "F7", "F12"]);

export function blockedKey(e: Pick<KeyboardEvent, "key" | "ctrlKey" | "shiftKey" | "metaKey">): boolean {
  const k = e.key.length === 1 ? e.key.toLowerCase() : e.key;
  if (BLOCKED.has(k)) return true;
  const mod = e.ctrlKey || e.metaKey;
  if (mod && e.shiftKey && (k === "i" || k === "j" || k === "c")) return true; // dev tools
  if (mod && (k === "r" || k === "u" || k === "p" || k === "s")) return true; // reload, source, print, save
  return false;
}

function isTextField(t: EventTarget | null): boolean {
  return t instanceof HTMLElement && (t.isContentEditable || t.tagName === "INPUT" || t.tagName === "TEXTAREA");
}

export function lockdown(): void {
  window.addEventListener("contextmenu", (e) => {
    if (!isTextField(e.target)) e.preventDefault();
  });
  window.addEventListener(
    "keydown",
    (e) => {
      if (blockedKey(e)) {
        e.preventDefault();
        e.stopPropagation();
      }
    },
    true,
  );
  window.addEventListener("dragover", (e) => e.preventDefault());
  window.addEventListener("drop", (e) => e.preventDefault());
}
