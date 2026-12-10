import { describe, expect, it } from "vitest";
import type { EngineInfo, GameInfo } from "../engine/types.js";
import { requestFor, settingsOf, settle } from "./options.js";

function info(...games: GameInfo[]): EngineInfo {
  return { engineVersion: "0.0.0", generatorVersion: 1, techniques: [], games };
}

const twoHands: GameInfo = {
  rules: { hands: 2 },
  sizes: [
    { size: 4, styles: [{ style: "mixed", difficulties: ["easy"] }] },
    {
      size: 6,
      styles: [
        { style: "mixed", difficulties: ["easy", "medium", "hard"] },
        { style: "sign-heavy", difficulties: ["easy", "medium"] },
        { style: "classic", difficulties: ["medium", "hard", "expert"] },
      ],
    },
    {
      size: 10,
      styles: [
        { style: "classic", difficulties: ["easy"] },
        { style: "sign-heavy", difficulties: ["easy", "hard"] },
      ],
    },
  ],
};

const threeHands: GameInfo = {
  rules: { hands: 3 },
  sizes: [{ size: 9, styles: [{ style: "mixed", difficulties: ["easy"] }] }],
};

describe("settle", () => {
  it("starts with the first game, the favourite size, mixed clues and any difficulty", () => {
    expect(settle(info(twoHands, threeHands), {})).toEqual({
      settings: { hands: 2, size: 6, style: "mixed", difficulty: null },
      options: {
        games: [2, 3],
        sizes: [4, 6, 10],
        styles: ["mixed", "sign-heavy", "classic"],
        difficulties: ["easy", "medium", "hard"],
      },
    });
  });

  it("keeps what is wanted and offered", () => {
    const wanted = { hands: 2, size: 6, style: "classic", difficulty: "expert" } as const;
    const settled = settle(info(twoHands), wanted);
    expect(settled?.settings).toEqual(wanted);
    expect(settled?.options.difficulties).toEqual(["medium", "hard", "expert"]);
  });

  it("drops a difficulty that the size and style do not reach", () => {
    const hard = { hands: 2, size: 6, style: "mixed", difficulty: "hard" } as const;
    expect(settle(info(twoHands), hard)?.settings.difficulty).toBe("hard");
    expect(settle(info(twoHands), { ...hard, style: "sign-heavy" })?.settings).toEqual({
      ...hard,
      style: "sign-heavy",
      difficulty: null,
    });
    expect(settle(info(twoHands), { ...hard, size: 4 })?.settings.difficulty).toBeNull();
  });

  it("replaces a style that the size does not offer by the first one it does", () => {
    const settled = settle(info(twoHands), { size: 10, style: "mixed", difficulty: "easy" });
    expect(settled?.settings).toEqual({ hands: 2, size: 10, style: "classic", difficulty: "easy" });
    expect(settled?.options.styles).toEqual(["classic", "sign-heavy"]);
  });

  it("takes the nearest size, and the one listed first of two that are equally near", () => {
    expect(settle(info(twoHands), { size: 12 })?.settings.size).toBe(10);
    expect(settle(info(twoHands), { size: 5 })?.settings.size).toBe(4);
    expect(settle(info(twoHands), { size: 8 })?.settings.size).toBe(6);
    expect(settle(info(threeHands), {})?.settings.size).toBe(9);
  });

  it("switches the game and adapts everything below it", () => {
    const wanted = { hands: 3, size: 6, style: "classic", difficulty: "hard" } as const;
    expect(settle(info(twoHands, threeHands), wanted)).toEqual({
      settings: { hands: 3, size: 9, style: "mixed", difficulty: null },
      options: { games: [2, 3], sizes: [9], styles: ["mixed"], difficulties: ["easy"] },
    });
    // A game that is not offered gives way to the first one.
    expect(settle(info(twoHands), wanted)?.settings.hands).toBe(2);
  });

  it("leaves out what cannot be asked for", () => {
    const sparse: GameInfo = {
      rules: { hands: 2 },
      sizes: [
        { size: 6, styles: [] },
        {
          size: 8,
          styles: [
            { style: "mixed", difficulties: [] },
            { style: "classic", difficulties: ["easy"] },
          ],
        },
      ],
    };
    const empty: GameInfo = { rules: { hands: 3 }, sizes: [{ size: 6, styles: [] }] };
    expect(settle(info(empty, sparse), {})).toEqual({
      settings: { hands: 2, size: 8, style: "classic", difficulty: null },
      options: { games: [2], sizes: [8], styles: ["classic"], difficulties: ["easy"] },
    });
  });

  it("has nothing to settle on when the engine offers nothing", () => {
    expect(settle(info(), {})).toBeNull();
    expect(settle(info({ rules: { hands: 2 }, sizes: [] }), { size: 6 })).toBeNull();
  });
});

describe("requests", () => {
  it("carry the settings and the seed, and no difficulty for any difficulty", () => {
    const settings = { hands: 2, size: 8, style: "classic", difficulty: null } as const;
    expect(requestFor(settings, "42")).toEqual({
      rules: { hands: 2 },
      size: 8,
      seed: "42",
      style: "classic",
    });
    expect(requestFor({ ...settings, difficulty: "hard" }, "42")).toEqual({
      rules: { hands: 2 },
      size: 8,
      seed: "42",
      difficulty: "hard",
      style: "classic",
    });
  });

  it("stand for settings, with the defaults of the engine for what they leave out", () => {
    expect(settingsOf({ rules: { hands: 2 }, size: 6, seed: "1" })).toEqual({
      hands: 2,
      size: 6,
      style: "mixed",
      difficulty: null,
    });
    const settings = { hands: 3, size: 9, style: "sign-heavy", difficulty: "master" } as const;
    expect(settingsOf(requestFor(settings, "7"))).toEqual(settings);
  });
});
