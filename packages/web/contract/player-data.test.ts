// @vitest-environment node
/*
 * The canned data of the player, shown to the built WebAssembly engine.
 * `guchopa-player/testing` has puzzles, hint steps and an engine that
 * serves them, nearly all written by hand so that the player can be
 * developed without the Rust side. Here the real engine says whether they are what
 * they claim to be.
 */
import { createGame, gameReducer, toBoard, type Step } from "guchopa-player";
import {
  allFixtures,
  allSampleSteps,
  createFixtureEngine,
  fixtures,
  samplePuzzle,
  sampleSteps,
  threeHandSampleSteps,
  type Fixture,
} from "guchopa-player/testing";
import { describe, expect, it } from "vitest";
import { chainLength, RATED } from "./chains.js";
import { answered } from "./fixture.js";
import { hardest, techniquesOf } from "./ladder.js";
import { loadEngine } from "./module.js";
import { orderFlaws } from "./order.js";
import { strays } from "./places.js";

const engine = loadEngine();
const info = engine.info();

/** The hints of a game that is played by its hints alone, from the givens to the solution. */
function hintsOf({ puzzle, solution }: Pick<Fixture, "puzzle" | "solution">): Step[] {
  let game = createGame(puzzle, solution);
  const steps: Step[] = [];
  // Every step fills a cell or takes a hand from one.
  for (let turns = puzzle.size ** 2 * puzzle.rules.hands; game.status !== "solved"; turns -= 1) {
    const hint = engine.hint(puzzle, toBoard(game));
    if (hint.kind !== "step" || turns === 0) {
      throw new Error(`step ${steps.length + 1}: the hint is ${JSON.stringify(hint)}`);
    }
    steps.push(hint.step);
    game = gameReducer(game, { type: "applyHint", actions: hint.step.actions });
  }
  expect(game.cells).toEqual(solution);
  expect(engine.hint(puzzle, toBoard(game))).toEqual({ kind: "solved" });
  return steps;
}

describe("the fixture engine of the player", () => {
  it("has the ladders of the real engine", async () => {
    const canned = await createFixtureEngine().info();
    expect(canned.techniques).toEqual(info.techniques);
    expect(canned.games.map(({ rules, techniques }) => ({ rules, techniques }))).toEqual(
      info.games.map(({ rules, techniques }) => ({ rules, techniques })),
    );
  });

  it("has a three-hand puzzle for everything that the real engine offers in that game", async () => {
    const canned = await createFixtureEngine().info();
    const offered = ({ games }: typeof info) => games.filter(({ rules }) => rules.hands === 3);
    expect(offered(canned)).toEqual(offered(info));
  });
});

describe.each(allFixtures)("the fixture $name", (fixture) => {
  const { puzzle, solution, difficulty, steps } = fixture;

  it("has its one solution, which the hints of the engine reach", () => {
    // The engine refuses a puzzle without exactly one solution.
    expect(engine.solve(puzzle)).toEqual(solution);
    const hints = hintsOf(fixture);
    // A fixture is presented with the difficulty that the engine rates it with.
    if (difficulty !== undefined) {
      const used = hints.map(({ technique }) => technique);
      expect(hardest(info, puzzle.rules, used)).toBe(difficulty);
    }
    // A three-hand fixture comes with the hints of the engine, one by one.
    expect(steps !== undefined).toBe(puzzle.rules.hands === 3);
    if (steps !== undefined) expect(hints).toStrictEqual(steps);
  });
});

describe.each([...allSampleSteps, ...Object.values(threeHandSampleSteps)])(
  "the sample step $name",
  (sample) => {
    const puzzle = samplePuzzle(sample);
    const { cells, notes } = sample;
    const board = { cells, ...(notes === undefined ? {} : { notes }) };

    it("stands on a board that the engine finds no mistake on", () => {
      expect(engine.hint(puzzle, board).kind).toBe("step");
    });

    it("keeps the order and the places of the engine contract", () => {
      expect(orderFlaws(sample.step, puzzle, techniquesOf(info, puzzle.rules))).toEqual([]);
      expect(strays(puzzle.size, sample.step)).toEqual([]);
    });
  },
);

/** What stands for the values that tell where a step is and which hand it is about. */
const PLACEHOLDERS: Record<string, string> = {
  row: "a number",
  col: "a number",
  dir: "a direction",
  line: "a line",
  hand: "a hand",
  round: "a number",
};

/** What a step says and how much of it, without its places and its hands. */
function shapeOf(value: unknown): unknown {
  if (Array.isArray(value)) return value.map(shapeOf);
  if (typeof value !== "object" || value === null) return value;
  return Object.fromEntries(
    Object.entries(value).map(([key, item]) => [key, PLACEHOLDERS[key] ?? shapeOf(item)]),
  );
}

/** The step that a call of the contract file is answered with. */
function stepOf(name: string): Step {
  const [found] = answered("hint").filter(([title]) => title === name);
  if (found?.[1].result.kind !== "step") throw new Error(`there is no step ${name}`);
  return found[1].result.step;
}

describe("the sample steps of a last-pair and of a group-count, which are built by hand", () => {
  it.each([
    ["lastPairColumn", "hint-last-pair"],
    ["lastPairSign", "hint-last-pair-with-a-broken-sign"],
    ["groupCount", "hint-group-count"],
    ["groupCountTriple", "hint-group-count-with-a-triple"],
  ] as const)("%s has the shape of %s in the contract file", (name, call) => {
    expect(shapeOf(sampleSteps[name].step)).toEqual(shapeOf(stepOf(call)));
  });

  it("whatIfLastPair has the move of a last-pair as the contract file has it", () => {
    /** The first move by a last-pair in the chain of a step, without what the trial breaks. */
    const move = ({ reason }: Step) => {
      const chain = reason.kind === "what-if" ? reason.chain : [];
      const found = chain.find((item) => item.reason.kind === "last-pair");
      if (found?.reason.kind !== "last-pair") throw new Error("the chain has no last-pair");
      const { witness, ...rest } = found.reason;
      expect(["triple", "sign"]).toContain(witness.kind);
      return shapeOf({ ...found, reason: rest });
    };
    const answer = stepOf("hint-what-if-with-a-last-pair-in-the-chain");
    expect(move(sampleSteps.whatIfLastPair.step)).toEqual(move(answer));
  });

  it.each([
    // From the first board of the puzzle, or from the board of the sample.
    ["lastPairSign", fixtures.lastPair6.puzzle.givens],
    ["lastPairColumn", fixtures.lastPair6.puzzle.givens],
    ["lastPair", sampleSteps.lastPair.cells],
    ["groupCount", fixtures.groupCount8.puzzle.givens],
  ] as const)("%s is a step of the engine in a game that follows its hints", (name, cells) => {
    const { fixture, step } = sampleSteps[name];
    const steps = hintsOf({
      puzzle: { ...fixture.puzzle, givens: cells },
      solution: fixture.solution,
    });
    expect(steps.filter(({ technique }) => technique === step.technique)).toContainEqual(step);
  });
});

/*
 * Two samples of the two-hand game are no work of a hand: they are what the
 * engine answers on their boards, kept in the player because no board that is
 * made by hand shows the same. One has a chain that is longer than a rating follows, the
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

/*
 * All samples of the three-hand game are answers of the engine, for their
 * boards and the notes on them, also the one whose puzzle is made by hand.
 * After a change to the solver that moves them, take the steps of the fixtures
 * (`three-hand-steps.ts`) and those that are written out next to the samples
 * from what the engine answers, and see whether each sample still shows what
 * its name says.
 */
describe.each(Object.values(threeHandSampleSteps))("the sample step $name", (sample) => {
  it("is the hint of the engine for its board and its notes", () => {
    const { fixture, cells, notes, step } = sample;
    const board = { cells, ...(notes === undefined ? {} : { notes }) };
    expect(engine.hint(fixture.puzzle, board)).toStrictEqual({ kind: "step", step });
  });
});

describe("the sample step with the longest chain", () => {
  it("is longer than the chains that the engine rates a puzzle with", () => {
    const { fixture, step } = sampleSteps.whatIfBeyond;
    expect(chainLength(step)).toBeGreaterThan(RATED);
    // The puzzle is rated without it: the hints from the givens alone, which
    // are the steps of the rating, have no chain of that length.
    const lengths = hintsOf(fixture).map(chainLength);
    expect(Math.max(...lengths)).toBeGreaterThan(0);
    expect(Math.max(...lengths)).toBeLessThanOrEqual(RATED);
  });
});
