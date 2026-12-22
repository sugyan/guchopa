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
import { loadEngine } from "./module.js";
import { orderFlaws } from "./order.js";
import { pendingTechniques } from "./pending.js";
import { strays } from "./places.js";

const engine = loadEngine();
const info = engine.info();
/** The ladder of the player, which the sample steps are written for. */
const canned = await createFixtureEngine().info();
const ladder = canned.techniques.map(({ technique }) => technique);

/** The tier of the hardest technique among the steps of a game. */
function hardest(used: readonly Technique[]): Difficulty | undefined {
  const tiers = info.techniques.filter(({ technique }) => used.includes(technique));
  return tiers.at(-1)?.difficulty;
}

describe("the fixture engine of the player", () => {
  it("has the ladder of the real engine, and the techniques that the engine does not produce yet", () => {
    const produced = canned.techniques.filter(
      ({ technique }) => !pendingTechniques.includes(technique),
    );
    expect(produced).toEqual(info.techniques);
    // A name leaves the list of what is pending as soon as the engine lists it.
    const listed = info.techniques.map(({ technique }) => technique);
    expect(pendingTechniques.filter((technique) => listed.includes(technique))).toEqual([]);
    expect(pendingTechniques.filter((technique) => !ladder.includes(technique))).toEqual([]);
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
 * their boards, kept in the player because no smaller board shows the same.
 * One has a chain that is longer than a rating follows, the other a move
 * that rests on a line whose last hand fits no cell.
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
      // The entries of the board are right ones, on a puzzle with two clues fewer.
      expect(sample.cells).not.toEqual(puzzle.givens);
    });
  },
);

describe("the sample step with the longest chain", () => {
  it("is longer than the chains that the engine rates a puzzle with", () => {
    const { fixture, step } = sampleSteps.whatIfBeyond;
    if (step.reason.kind !== "what-if") throw new Error("not a what-if");
    // From the givens alone the hint is a shorter what-if: the puzzle is rated without the long one.
    const first = engine.hint(fixture.puzzle, { cells: fixture.puzzle.givens });
    if (first.kind !== "step" || first.step.reason.kind !== "what-if") {
      throw new Error(`the first hint is ${JSON.stringify(first)}`);
    }
    expect(first.step.reason.chain.length).toBeLessThanOrEqual(12);
    expect(step.reason.chain.length).toBeGreaterThan(12);
  });
});
