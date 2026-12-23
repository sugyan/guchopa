import { describe, expect, it } from "vitest";
import type { EngineInfo, GameInfo, GenerateRequest } from "../engine/types.js";
import { nearestRequest, requestFor, settingsOf, settle } from "./options.js";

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
  it("starts with the first game, the favourite size, mixed clues and the easiest puzzles", () => {
    expect(settle(info(twoHands, threeHands), {})).toEqual({
      settings: { hands: 2, size: 6, style: "mixed", difficulty: "easy" },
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

  it("starts with the easiest difficulty that the size and style offer, whatever that is", () => {
    const offer = info(twoHands);
    // The classic puzzles of this engine start at medium.
    expect(settle(offer, { style: "classic" })?.settings.difficulty).toBe("medium");
    expect(settle(offer, { size: 4 })?.settings.difficulty).toBe("easy");
    // Also for an engine that does not list the easiest one first.
    const unsorted: GameInfo = {
      rules: { hands: 2 },
      sizes: [{ size: 6, styles: [{ style: "mixed", difficulties: ["expert", "medium"] }] }],
    };
    expect(settle(info(unsorted), {})?.settings.difficulty).toBe("medium");
  });

  it("takes any difficulty where that is wanted, and only there", () => {
    const any = { hands: 2, size: 6, style: "mixed", difficulty: null } as const;
    expect(settle(info(twoHands), any)?.settings).toEqual(any);
    expect(settle(info(twoHands), { ...any, size: 4 })?.settings.difficulty).toBeNull();
    expect(settle(info(twoHands), { ...any, style: "classic" })?.settings.difficulty).toBeNull();
  });

  it("takes the hardest difficulty below one that the size and style do not offer", () => {
    const hard = { hands: 2, size: 6, style: "mixed", difficulty: "hard" } as const;
    expect(settle(info(twoHands), hard)?.settings.difficulty).toBe("hard");
    expect(settle(info(twoHands), { ...hard, style: "sign-heavy" })?.settings).toEqual({
      ...hard,
      style: "sign-heavy",
      difficulty: "medium",
    });
    expect(settle(info(twoHands), { ...hard, size: 4 })?.settings.difficulty).toBe("easy");
    // A gap in what is offered: easy and hard, but no medium.
    const gap = { hands: 2, size: 10, style: "sign-heavy" } as const;
    expect(settle(info(twoHands), { ...gap, difficulty: "medium" })?.settings.difficulty).toBe(
      "easy",
    );
    expect(settle(info(twoHands), { ...gap, difficulty: "master" })?.settings.difficulty).toBe(
      "hard",
    );
  });

  it("takes the easiest difficulty where none below the wanted one is offered", () => {
    const easy = { hands: 2, size: 6, style: "classic", difficulty: "easy" } as const;
    expect(settle(info(twoHands), easy)?.settings.difficulty).toBe("medium");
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
      settings: { hands: 3, size: 9, style: "mixed", difficulty: "easy" },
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
      settings: { hands: 2, size: 8, style: "classic", difficulty: "easy" },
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

describe("nearestRequest", () => {
  const offer = info(twoHands, threeHands);

  it("is the request itself when the engine offers it", () => {
    const plain: GenerateRequest = { rules: { hands: 2 }, size: 4, seed: "7" };
    expect(nearestRequest(offer, plain)).toBe(plain);
    const full: GenerateRequest = {
      rules: { hands: 2 },
      size: 6,
      seed: "8",
      style: "classic",
      difficulty: "expert",
    };
    expect(nearestRequest(offer, full)).toBe(full);
    const other: GenerateRequest = { rules: { hands: 3 }, size: 9, seed: "9", difficulty: "easy" };
    expect(nearestRequest(offer, other)).toBe(other);
  });

  it("takes the nearest size and keeps the seed and what is still offered", () => {
    expect(
      nearestRequest(offer, { rules: { hands: 2 }, size: 12, seed: "5", style: "sign-heavy" }),
    ).toEqual({ rules: { hands: 2 }, size: 10, seed: "5", style: "sign-heavy" });
    expect(nearestRequest(offer, { rules: { hands: 2 }, size: 7, seed: "5" })).toEqual({
      rules: { hands: 2 },
      size: 6,
      seed: "5",
      style: "mixed",
    });
  });

  it("takes the nearest difficulty for one that the size and the style do not offer", () => {
    expect(
      nearestRequest(offer, { rules: { hands: 2 }, size: 4, seed: "1", difficulty: "hard" }),
    ).toEqual({ rules: { hands: 2 }, size: 4, seed: "1", style: "mixed", difficulty: "easy" });
  });

  it("asks for no difficulty where the request names none, whatever else gives way", () => {
    // An old link has to lead to the puzzle that it always led to.
    const old: GenerateRequest = { rules: { hands: 2 }, size: 6, seed: "4", style: "mixed" };
    expect(nearestRequest(offer, old)).toBe(old);
    expect(nearestRequest(offer, { ...old, size: 5 })).not.toHaveProperty("difficulty");
  });

  it("takes another style where the size does not have the wanted one", () => {
    expect(
      nearestRequest(offer, {
        rules: { hands: 2 },
        size: 4,
        seed: "1",
        style: "classic",
        difficulty: "easy",
      }),
    ).toEqual({ rules: { hands: 2 }, size: 4, seed: "1", style: "mixed", difficulty: "easy" });
    // A request without a style asks for mixed clues.
    expect(nearestRequest(offer, { rules: { hands: 2 }, size: 10, seed: "1" })).toEqual({
      rules: { hands: 2 },
      size: 10,
      seed: "1",
      style: "classic",
    });
  });

  it("takes the first game in place of one that is not offered", () => {
    expect(nearestRequest(info(twoHands), { rules: { hands: 3 }, size: 9, seed: "3" })).toEqual({
      rules: { hands: 2 },
      size: 10,
      seed: "3",
      style: "classic",
    });
  });

  it("is nothing when the engine offers nothing", () => {
    expect(nearestRequest(info(), { rules: { hands: 2 }, size: 6, seed: "1" })).toBeNull();
  });
});
