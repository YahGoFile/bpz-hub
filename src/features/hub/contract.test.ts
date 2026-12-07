// Every hub command the UI calls must exist in Rust, be registered, and get
// exactly the argument names Rust expects (otherwise it only fails on the PC).
import { readFileSync, readdirSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";

const root = resolve(__dirname, "../../..");
const hubDir = resolve(root, "src-tauri/src/hub");
const rustSource = readdirSync(hubDir).map((f) => readFileSync(resolve(hubDir, f), "utf8")).join("\n");
const apiSource = readFileSync(resolve(root, "src/features/hub/api.ts"), "utf8");
const libSource = readFileSync(resolve(root, "src-tauri/src/lib.rs"), "utf8");
const camel = (snake: string) => snake.replace(/_([a-z])/g, (_, c: string) => c.toUpperCase());

function rustCommands(): Map<string, string[]> {
  const out = new Map<string, string[]>();
  const re = /#\[tauri::command(?:\(async\))?\]\s*pub (?:async )?fn (\w+)\(([^)]*)\)/g;
  for (const m of rustSource.matchAll(re)) {
    const params = (m[2] ?? "")
      .split(/,(?![^<]*>)/)
      .map((p) => p.trim())
      .filter(Boolean)
      .filter((p) => !/:\s*(State<|tauri::State<|AppHandle|tauri::AppHandle)/.test(p))
      .map((p) => camel(p.split(":")[0]!.trim()));
    out.set(m[1]!, params);
  }
  return out;
}

function uiCalls(): Map<string, string[]> {
  const out = new Map<string, string[]>();
  for (const m of apiSource.matchAll(/call(?:<[^>]*>)?\("(\w+)"(?:,\s*\{([^}]*)\})?\)/g)) {
    const keys = (m[2] ?? "")
      .split(",")
      .map((k) => k.split(":")[0]!.trim())
      .filter(Boolean);
    out.set(m[1]!, keys);
  }
  return out;
}

describe("clean-ups the UI asks for exist", () => {
  const rules = JSON.parse(readFileSync(resolve(root, "crates/storage/rules/cleanup_rules.json"), "utf8")) as { rules: { id: string }[] };
  const ids = new Set(rules.rules.map((r) => r.id));
  const uiFiles = ["src/features/fivem/fivemActions.ts", "src/features/fivem/CrashTab.tsx"].map((f) => readFileSync(resolve(root, f), "utf8")).join("\n");

  it("every rule id used by FiveM buttons is a real rule", () => {
    const used = [...uiFiles.matchAll(/"(fivem-[a-z-]+)"/g)].map((m) => m[1]!);
    expect(used.length).toBeGreaterThan(2);
    for (const id of used) expect(ids.has(id), `${id} isn't in cleanup_rules.json`).toBe(true);
  });
});

describe("hub UI ↔ Rust contract", () => {
  const rust = rustCommands();
  const ui = uiCalls();

  it("finds the commands on both sides", () => {
    expect(rust.size).toBeGreaterThan(50);
    for (const name of rust.keys()) expect(ui.has(name), `${name} isn't called from the UI`).toBe(true);
  });

  it("every UI call has a Rust command with the same arguments", () => {
    for (const [name, keys] of ui) {
      expect(rust.has(name), `${name} missing in src-tauri/src/hub`).toBe(true);
      expect([...keys].sort(), name).toEqual([...(rust.get(name) ?? [])].sort());
    }
  });

  it("every command is registered with Tauri", () => {
    for (const name of rust.keys()) expect(new RegExp(`hub::(\\w+::)?${name},`).test(libSource), `${name} not in generate_handler!`).toBe(true);
  });
});
