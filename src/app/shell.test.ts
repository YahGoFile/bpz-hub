import { beforeEach, describe, expect, it } from "vitest";
import { useApp } from "./appStore";
import { commandList, filterCommands } from "./CommandPalette";
import { ROUTES } from "./routes";
import { handleShortcut } from "./Shell";

const key = (k: string, ctrl = true) => ({ key: k, ctrlKey: ctrl, metaKey: false, altKey: false });

describe("keyboard shortcuts", () => {
  beforeEach(() => useApp.setState({ route: "home", paletteOpen: false, collapsed: false }));

  it("Ctrl 1 to 7 and Ctrl , jump to sections", () => {
    expect(handleShortcut(key("7"))).toBe(true);
    expect(useApp.getState().route).toBe("optimize");
    handleShortcut(key(","));
    expect(useApp.getState().route).toBe("settings");
    handleShortcut(key("3"));
    expect(useApp.getState().route).toBe("fivem");
  });

  it("Ctrl K toggles the palette, Ctrl B the sidebar", () => {
    handleShortcut(key("K"));
    expect(useApp.getState().paletteOpen).toBe(true);
    handleShortcut(key("k"));
    expect(useApp.getState().paletteOpen).toBe(false);
    handleShortcut(key("b"));
    expect(useApp.getState().collapsed).toBe(true);
  });

  it("ignores keys without Ctrl, so typing is never hijacked", () => {
    expect(handleShortcut(key("7", false))).toBe(false);
    expect(useApp.getState().route).toBe("home");
  });

  it("every section has its own key", () => {
    expect(new Set(ROUTES.map((r) => r.key)).size).toBe(ROUTES.length);
  });
});

describe("command palette search", () => {
  it("matches every word, in any order", () => {
    const titles = filterCommands(commandList(), "bin recycle").map((c) => c.title);
    expect(titles).toContain("Recycle Bin");
  });

  it("finds themes and pages", () => {
    expect(filterCommands(commandList(), "redline").map((c) => c.title)).toEqual(["Redline theme"]);
    expect(filterCommands(commandList(), "fivem").some((c) => c.group === "Pages")).toBe(true);
  });

  it("theme commands switch the theme", () => {
    filterCommands(commandList(), "mono theme")[0]?.run();
    expect(useApp.getState().theme).toBe("mono");
    expect(document.documentElement.dataset.theme).toBe("mono");
  });
});
