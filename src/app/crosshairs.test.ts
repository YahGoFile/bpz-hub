import { describe, expect, it } from "vitest";
import { BUILT_IN as ALL, DEFAULT_CROSSHAIR, cleanCrosshair, cleanPresets, nextPreset, overlayLook, readShareCode, shareCode } from "./crosshairs";

const BUILT_IN = ALL as [(typeof ALL)[number], (typeof ALL)[number], (typeof ALL)[number], ...(typeof ALL)];

describe("crosshairs", () => {
  it("round-trips every ready-made look through a share code", () => {
    for (const p of BUILT_IN) {
      expect(readShareCode(shareCode(p.look))).toEqual(p.look);
    }
    expect(shareCode(BUILT_IN[0].look)).toBe("WAIN-cross.22d3ee.10.2.4.1.0.100");
  });

  it("reads codes with stray spaces or lower case, rejects junk", () => {
    expect(readShareCode("  wain-dot.3DDC84.10.2.4.1.0.100 ")?.color).toBe("#3ddc84");
    expect(readShareCode("hello")).toBeNull();
    expect(readShareCode("WAIN-laser.22d3ee.10.2.4.1.0.100")).toBeNull();
    expect(readShareCode("WAIN-cross.zzzzzz.10.2.4.1.0.100")).toBeNull();
    expect(readShareCode("WAIN-cross.22d3ee.10.2.4.1.0")).toBeNull();
    expect(readShareCode("WAIN-cross.22d3ee.ten.2.4.1.0.100")).toBeNull();
  });

  it("keeps pasted numbers in range", () => {
    const l = readShareCode("WAIN-cross.ffffff.999.0.-5.1.1.5");
    expect(l).toMatchObject({ size: 30, thickness: 1, gap: 0, opacity: 20, centerDot: true });
  });

  it("fills in new options for older saved settings", () => {
    const old = { enabled: true, style: "t", color: "#ffffff", size: 8, thickness: 2, gap: 3, outline: false, stats: true, statsCorner: "top-left" };
    expect(cleanCrosshair(old)).toMatchObject({ enabled: true, style: "t", opacity: 100, centerDot: false, statsClock: false, statsCorner: "top-left" });
    expect(cleanCrosshair(null)).toEqual({ ...DEFAULT_CROSSHAIR, name: "" });
  });

  it("cleans saved presets", () => {
    expect(cleanPresets([{ name: "  ", look: { style: "dot" } }, { nope: 1 }, "x"])).toEqual([
      { name: "My crosshair", look: expect.objectContaining({ style: "dot" }) },
    ]);
    expect(cleanPresets("bad")).toEqual([]);
  });

  it("picks what the overlay draws", () => {
    const on = { ...DEFAULT_CROSSHAIR, enabled: true };
    const mine = [{ name: "FiveM one", look: BUILT_IN[1].look }];
    expect(overlayLook({ ...on, enabled: false }, mine, ["fivem"])).toBeNull();
    expect(overlayLook({ ...on, onlyInGame: true }, mine, [])).toBeNull();
    expect(overlayLook({ ...on, onlyInGame: true }, mine, ["steam:1"])?.name).toBe("Classic");
    const perGame = { ...on, perGame: { fivem: "FiveM one", "steam:1": "Sniper", "steam:2": "Deleted" } };
    expect(overlayLook(perGame, mine, ["fivem"])).toMatchObject({ name: "FiveM one", style: "dot" });
    expect(overlayLook(perGame, mine, ["steam:1"])).toMatchObject({ name: "Sniper", style: "circle" });
    expect(overlayLook(perGame, mine, ["steam:2"])?.name).toBe("Classic");
    expect(cleanCrosshair({ perGame: { a: "X", b: 5, c: "" } }).perGame).toEqual({ a: "X" });
  });

  it("cycles your own presets, or the ready-made ones", () => {
    const a = { name: "A", look: BUILT_IN[1].look };
    const b = { name: "B", look: BUILT_IN[2].look };
    const mine = [a, b];
    expect(nextPreset({ ...DEFAULT_CROSSHAIR, ...a.look, name: "A" }, mine).name).toBe("B");
    expect(nextPreset({ ...DEFAULT_CROSSHAIR, ...b.look, name: "B" }, mine).name).toBe("A");
    expect(nextPreset({ ...DEFAULT_CROSSHAIR, name: "" }, mine).name).toBe("A");
    expect(nextPreset(DEFAULT_CROSSHAIR, []).name).toBe(BUILT_IN[1].name);
  });
});
