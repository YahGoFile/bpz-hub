import { invoke, Channel } from "@tauri-apps/api/core";

/** True inside the Wain Hub app; false in a normal browser (preview mode). */
export function isTauri(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    // Rust errors arrive as plain-English strings already.
    throw new Error(typeof error === "string" ? error : String(error));
  }
}

export function channel<T>(onMessage: (message: T) => void): Channel<T> {
  const ch = new Channel<T>();
  ch.onmessage = onMessage;
  return ch;
}
