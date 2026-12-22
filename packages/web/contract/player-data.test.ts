// @vitest-environment node
/*
 * The canned data of the player, shown to the built WebAssembly engine.
 * `guchopa-player/testing` has puzzles, hint steps and an engine that
 * serves them, nearly all written by hand so that the player can be
 * developed without the Rust side. Here the real engine says whether they are what
 * they claim to be.
 */
import {
  createGame,
  gameReducer,
  hasHints,
  toBoard,
  type Difficulty,
  type Technique,
} from "guchopa-player";
import {
  allFixtures,
  allSampleSteps,
  createFixtureEngine,
  samplePuzzle,
  sampleSteps,
} from "guchopa-player/testing";
import { describe, expect, it } from "vitest";
import { chainLength, RATED } from "./chains.js";
import { loadEngine } from "./module.js";
import { orderFlaws } from "./order.js";
import { strays } from "./places.js";

const engine = loadEngine();
const info = engine.info();
const ladder = info.techniques.map(({ technique }) => technique);

/** The tier of the hardest technique among the steps of a game. */
function hardest(used: readonly Technique[]): Difficulty | undefined {
  const tiers = info.techniques.filter(({ technique }) => used.includes(technique));
  return tiers.at(-1)?.difficulty;
}

describe("the fixture engine of the player", () => {
  it("has the ladder of the real engine", async () => {
    const canned = await createFixtureEngine().info();
    expect(canned.techniques).toEqual(info.techniques);
  });
});

describe.each(allFixtures.filter(({ puzzle }) => hasHints(puzzle.rules)))(
  "the fixture $name",
  ({ puzzle, solution, difficulty }) => {
    it("has its one solution, which the hints of the engine reach", () => {
      // The engine refuses a puzzle without exactly one solution.
      let game = createGame(puzzle, solution);
      const used: Technique[] = [];
      for (let turns = puzzle.size ** 2; game.status !== "solved"; turns -= 1) {
        const hint = engine.hint(puzzle, toBoard(game));
        if (hint.kind !== "step" || turns === 0) {
          throw new Error(`step ${used.length + 1}: the hint is ${JSON.stringify(hint)}`);
        }
        game = gameReducer(game, { type: "applyHint", actions: hint.step.actions });
        used.push(hint.step.technique);
      }
      expect(game.cells).toEqual(solution);
      expect(engine.hint(puzzle, toBoard(game))).toEqual({ kind: "solved" });
      // A fixture is presented with the difficulty that the engine rates it with.
      if (difficulty !== undefined) expect(hardest(used)).toBe(difficulty);
    });
  },
);

describe.each(allFixtures.filter(({ puzzle }) => !hasHints(puzzle.rules)))(
  "the fixture $name",
  ({ puzzle }) => {
    it("is of a game that the engine has no hints for either", () => {
      expect(() => engine.hint(puzzle, { cells: puzzle.givens })).toThrow(
        expect.objectContaining({ code: "unsupported" }),
      );
    });
  },
);

describe.each(allSampleSteps)("the sample step $name", (sample) => {
  const puzzle = samplePuzzle(sample);

  it("stands on a board that the engine finds no mistake on", () => {
    expect(engine.hint(puzzle, { cells: sample.cells }).kind).toBe("step");
  });

  it("keeps the order and the places of the engine contract", () => {
    expect(orderFlaws(sample.step, ladder, puzzle.size)).toEqual([]);
    expect(strays(puzzle.size, sample.step)).toEqual([]);
  });
});

/*
 * Two samples are no work of a hand: they are what the engine answers on
 * their boards, kept in the player because no board that is made by hand
 * shows the same. One has a chain that is longer than a rating follows, the
 * other a deduction from a line whose last hand fits no cell. After a change
 * to the solver that moves them, take new ones from what the engine answers
 * and say in the player where they come from.
 */
describe.each([sampleSteps.whatIfNoRoom, sampleSteps.whatIfBeyond])(
  "the sample step $name",
  (sample) => {
    it("is the hint of the engine for its board", () => {
      const { puzzle } = sample.fixture;
      expect(engine.hint(puzzle, { cells: sample.cells })).toStrictEqual({
        kind: "step",
        step: sample.step,
      });
      // The board has an entry of a player, a right one.
      expect(sample.cells).not.toEqual(puzzle.givens);
    });
  },
);

describe("the sample step with the longest chain", () => {
  it("is longer than the chains that the engine rates a puzzle with", () => {
    const { fixture, step } = sampleSteps.whatIfBeyond;
    expect(chainLength(step)).toBeGreaterThan(RATED);
    // The puzzle is rated without it: the hints from the givens alone, which
    // are the steps of the rating, have no chain of that length.
    let game = createGame(fixture.puzzle, fixture.solution);
    const lengths: number[] = [];
    while (game.status !== "solved") {
      const hint = engine.hint(fixture.puzzle, toBoard(game));
      if (hint.kind !== "step") throw new Error(`the hint is ${JSON.stringify(hint)}`);
      lengths.push(chainLength(hint.step));
      game = gameReducer(game, { type: "applyHint", actions: hint.step.actions });
    }
    expect(Math.max(...lengths)).toBeGreaterThan(0);
    expect(Math.max(...lengths)).toBeLessThanOrEqual(RATED);
  });
});
