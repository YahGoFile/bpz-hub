import { describe, expect, it } from "vitest";
import { blockedKey } from "./lockdown";

const key = (key: string, mods: Partial<{ ctrlKey: boolean; shiftKey: boolean; metaKey: boolean }> = {}) => ({
  key,
  ctrlKey: false,
  shiftKey: false,
  metaKey: false,
  ...mods,
});

describe("lockdown", () => {
  it("blocks dev tools, reload and view source", () => {
    expect(blockedKey(key("F12"))).toBe(true);
    expect(blockedKey(key("I", { ctrlKey: true, shiftKey: true }))).toBe(true);
    expect(blockedKey(key("r", { ctrlKey: true }))).toBe(true);
    expect(blockedKey(key("u", { ctrlKey: true }))).toBe(true);
  });

  it("keeps the app's own shortcuts working", () => {
    expect(blockedKey(key("k", { ctrlKey: true }))).toBe(false);
    expect(blockedKey(key("1", { ctrlKey: true }))).toBe(false);
    expect(blockedKey(key("X", { ctrlKey: true, shiftKey: true }))).toBe(false);
    expect(blockedKey(key("c", { ctrlKey: true }))).toBe(false);
    expect(blockedKey(key("a"))).toBe(false);
  });
});
