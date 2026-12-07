// Guards the line between the UI and Rust: every command the UI calls must
// exist, be registered, and get exactly the argument names Rust expects.
// (A mismatch only shows up at runtime, on the PC, as an error toast.)
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";

const root = resolve(__dirname, "../../..");
const apiSource = readFileSync(resolve(root, "src/features/space-finder/api.ts"), "utf8");
const commandsSource = readFileSync(resolve(root, "src-tauri/src/space_finder/commands.rs"), "utf8");
const libSource = readFileSync(resolve(root, "src-tauri/src/lib.rs"), "utf8");

const camel = (snake: string) => snake.replace(/_([a-z])/g, (_, c: string) => c.toUpperCase());

/** Rust command name -> argument names the frontend must send. */
function rustCommands(): Map<string, string[]> {
  const out = new Map<string, string[]>();
  const re = /#\[tauri::command(?:\(async\))?\]\s*pub (?:async )?fn (sf_\w+)\(([^)]*)\)/g;
  for (const match of commandsSource.matchAll(re)) {
    const params = (match[2] ?? "")
      .split(/,(?![^<]*>)/)
      .map((p) => p.trim())
      .filter(Boolean)
      .filter((p) => !/:\s*(State<|tauri::AppHandle|AppHandle)/.test(p))
      .map((p) => camel(p.split(":")[0]!.trim()));
    out.set(match[1]!, params);
  }
  return out;
}

/** Frontend command name -> argument names it sends. */
function uiCalls(): Map<string, string[]> {
  const out = new Map<string, string[]>();
  const re = /call(?:<[^>]*>)?\("(sf_\w+)"(?:,\s*\{([^}]*)\})?\)/g;
  for (const match of apiSource.matchAll(re)) {
    const keys = (match[2] ?? "")
      .split(",")
      .map((k) => k.split(":")[0]!.trim())
      .filter(Boolean);
    out.set(match[1]!, keys);
  }
  return out;
}

describe("UI ↔ Rust command contract", () => {
  const rust = rustCommands();
  const ui = uiCalls();

  it("finds the commands on both sides", () => {
    expect(rust.size).toBeGreaterThan(15);
    for (const name of rust.keys()) {
      expect(ui.has(name), `${name} isn't called from the UI`).toBe(true);
    }
  });

  it("every UI call has a Rust command with the same arguments", () => {
    for (const [name, keys] of ui) {
      expect(rust.has(name), `${name} missing in commands.rs`).toBe(true);
      expect([...keys].sort(), name).toEqual([...(rust.get(name) ?? [])].sort());
    }
  });

  it("every command is registered with Tauri", () => {
    for (const name of rust.keys()) {
      expect(libSource.includes(`space_finder::commands::${name},`), `${name} not in generate_handler!`).toBe(true);
    }
  });
});

describe("Shell ↔ Rust", () => {
  const systemUi = readFileSync(resolve(root, "src/app/system.ts"), "utf8");
  const systemRs = readFileSync(resolve(root, "src-tauri/src/system.rs"), "utf8");
  const caps = readFileSync(resolve(root, "src-tauri/capabilities/default.json"), "utf8");
  const ui = readFileSync(resolve(root, "src/app/system.ts"), "utf8");

  it("status bar command exists and is registered", () => {
    expect(systemUi).toContain('call<SystemSnapshot>("sys_snapshot")');
    expect(systemRs).toMatch(/#\[tauri::command(?:\(async\))?\]\s*pub fn sys_snapshot\(/);
    expect(libSource).toContain("system::sys_snapshot,");
  });

  it("title bar buttons are allowed by the capabilities", () => {
    for (const [method, permission] of [
      ["minimize()", "core:window:allow-minimize"],
      ["toggleMaximize()", "core:window:allow-toggle-maximize"],
      ["close()", "core:window:allow-close"],
    ] as const) {
      expect(ui).toContain(method);
      expect(caps).toContain(permission);
    }
    expect(caps).toContain("core:window:allow-start-dragging");
  });
});
