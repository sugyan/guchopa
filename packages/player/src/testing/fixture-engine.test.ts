import { describe, expect, test } from "vitest";
import { engineErrorCode } from "../engine/errors.js";
import { isSeed } from "../engine/seed.js";
import type { Board, Difficulty, GenerateRequest, Hint, Step, Style } from "../engine/types.js";
import { createGame, gameReducer, toBoard } from "../state/reducer.js";
import { createFixtureEngine } from "./fixture-engine.js";
import { allFixtures, fixtures } from "./fixtures.js";
import { allSampleSteps, samplePuzzle, sampleSteps } from "./steps.js";

const request = (overrides: Partial<GenerateRequest> = {}): GenerateRequest => ({
  rules: { hands: 2 },
  size: 6,
  seed: "0",
  ...overrides,
});

/** The error code a call is rejected with. */
async function rejection(call: Promise<unknown>): Promise<string> {
  try {
    await call;
  } catch (error) {
    expect(error).toBeInstanceOf(Error);
    return engineErrorCode(error);
  }
  throw new Error("the call was not rejected");
}

describe("info", () => {
  test("lists what the fixtures can serve", async () => {
    const info = await createFixtureEngine().info();
    expect(info.generatorVersion).toBe(0);
    expect(info.games).toHaveLength(2);
    expect(info.games.slice(0, 1)).toStrictEqual([
      {
        rules: { hands: 2 },
        sizes: [
          { size: 4, styles: [{ style: "mixed", difficulties: ["easy"] }] },
          {
            size: 6,
            styles: [{ style: "mixed", difficulties: ["easy", "medium", "expert", "master"] }],
          },
          { size: 8, styles: [{ style: "mixed", difficulties: ["easy", "hard"] }] },
          { size: 10, styles: [{ style: "mixed", difficulties: ["easy"] }] },
        ],
      },
    ]);
  });

  test("lists the three-hand game as an engine offers it, with a ladder of its own", async () => {
    const { games } = await createFixtureEngine().info();
    const offer = (style: Style, ...difficulties: Difficulty[]) => ({ style, difficulties });
    expect(games[1]).toMatchObject({
      rules: { hands: 3 },
      sizes: [
        {
          size: 6,
          styles: [
            offer("mixed", "easy", "medium", "hard", "expert"),
            offer("sign-heavy", "easy", "medium", "hard", "expert"),
            offer("classic", "easy"),
          ],
        },
        {
          size: 9,
          styles: [
            offer("mixed", "easy", "medium", "hard", "expert"),
            offer("sign-heavy", "easy", "medium", "hard", "expert"),
            offer("classic", "easy", "hard", "expert"),
          ],
        },
      ],
    });
    expect(games[1]?.techniques?.map((rung) => `${rung.technique} ${rung.difficulty}`)).toEqual([
      "sign easy",
      "last-hand easy",
      "last-place easy",
      "linked-last-hand medium",
      "linked-last-place medium",
      "chained-last-hand hard",
      "chained-last-place hard",
      "line-count hard",
      "hand-fit hard",
      "line-fit hard",
      "what-if-short expert",
      "what-if-long master",
    ]);
  });

  test("lists the ladder of techniques, cheapest first", async () => {
    const { techniques } = await createFixtureEngine().info();
    expect(techniques).toHaveLength(14);
    expect(techniques.slice(7, 11)).toEqual([
      { technique: "last-one", difficulty: "medium" },
      { technique: "last-pair", difficulty: "medium" },
      { technique: "group-count", difficulty: "hard" },
      { technique: "balanced-block", difficulty: "hard" },
    ]);
    expect(techniques[0]).toEqual({ technique: "pair", difficulty: "easy" });
    expect(techniques.at(-1)).toEqual({ technique: "what-if-long", difficulty: "master" });
    const tiers = ["easy", "medium", "hard", "expert", "master"];
    const order = techniques.map(({ difficulty }) => tiers.indexOf(difficulty));
    expect(order).toEqual([...order].sort((a, b) => a - b));
  });
});

describe("generate", () => {
  test("serves a fixture with the shape of a generated puzzle", async () => {
    const result = await createFixtureEngine().generate(request({ seed: "0", difficulty: "easy" }));
    expect(result).toEqual({
      puzzle: fixtures.easy6.puzzle,
      solution: fixtures.easy6.solution,
      difficulty: "easy",
      seed: "0",
      style: "mixed",
      stats: { givens: 6, signs: 8, attempts: 1 },
      generatorVersion: 0,
    });
  });

  test("hands out copies, so callers cannot damage the fixtures", async () => {
    const result = await createFixtureEngine().generate(request());
    expect(result.puzzle).not.toBe(fixtures.easy6.puzzle);
    expect(result.puzzle.givens).not.toBe(fixtures.easy6.puzzle.givens);
    expect(result.solution[0]).not.toBe(fixtures.easy6.solution[0]);
  });

  test("picks among the matching fixtures by seed, reproducibly", async () => {
    const engine = createFixtureEngine();
    const puzzles = await Promise.all(
      ["0", "1", "2", "18446744073709551615"].map((seed) => engine.generate(request({ seed }))),
    );
    // Four fixtures of that size, in their order.
    expect(puzzles.map((result) => result.difficulty)).toEqual([
      "easy",
      "medium",
      "master",
      "expert",
    ]);
    expect(puzzles[1]?.puzzle).toEqual(fixtures.medium6.puzzle);
    expect(puzzles[3]?.seed).toBe("18446744073709551615");
  });

  test("honours the requested difficulty", async () => {
    const engine = createFixtureEngine();
    for (const seed of ["0", "1", "5"]) {
      const result = await engine.generate(request({ seed, difficulty: "medium" }));
      expect(result.puzzle).toEqual(fixtures.medium6.puzzle);
    }
  });

  test("rejects a malformed seed as an invalid request", async () => {
    const engine = createFixtureEngine();
    for (const seed of ["", "-1", "1.5", "0x1f", "18446744073709551616"]) {
      expect(await rejection(engine.generate(request({ seed })))).toBe("invalid-request");
    }
  });

  test("rejects what no fixture covers as unsupported", async () => {
    const engine = createFixtureEngine();
    expect(await rejection(engine.generate(request({ size: 12 })))).toBe("unsupported");
    expect(await rejection(engine.generate(request({ difficulty: "hard" })))).toBe("unsupported");
    expect(await rejection(engine.generate(request({ style: "classic" })))).toBe("unsupported");
    const three = request({ rules: { hands: 3 } });
    expect(await rejection(engine.generate({ ...three, size: 12 }))).toBe("unsupported");
    expect(await rejection(engine.generate({ ...three, difficulty: "master" }))).toBe(
      "unsupported",
    );
    expect(
      await rejection(engine.generate({ ...three, style: "classic", difficulty: "hard" })),
    ).toBe("unsupported");
  });

  test("serves a puzzle for everything that it lists", async () => {
    const engine = createFixtureEngine();
    for (const { rules, sizes } of (await engine.info()).games) {
      for (const { size, styles } of sizes) {
        for (const { style, difficulties } of styles) {
          for (const difficulty of difficulties) {
            const result = await engine.generate({ rules, size, style, difficulty, seed: "9" });
            expect(result).toMatchObject({ style, difficulty, puzzle: { rules, size } });
          }
        }
      }
    }
  });

  test("serves only the fixtures it is given", async () => {
    const engine = createFixtureEngine({ fixtures: [fixtures.easy4] });
    expect((await engine.generate(request({ size: 4, seed: "7" }))).puzzle).toEqual(
      fixtures.easy4.puzzle,
    );
    expect(await rejection(engine.generate(request({ size: 6 })))).toBe("unsupported");
  });
});

describe("hint", () => {
  const { puzzle, solution } = fixtures.easy4;
  const board = (edit?: (cells: Board["cells"]) => void): Board => {
    const cells = puzzle.givens.map((row) => [...row]);
    edit?.(cells);
    return { cells };
  };

  test("reports the entries that differ from the solution, in row-major order", async () => {
    const hint = await createFixtureEngine().hint(
      puzzle,
      board((cells) => {
        if (cells[2]) cells[2][2] = 1;
        if (cells[0]) cells[0][0] = 1;
        if (cells[0]) cells[0][1] = 0;
      }),
    );
    expect(hint).toEqual({
      kind: "mistakes",
      cells: [
        { row: 0, col: 0 },
        { row: 2, col: 2 },
      ],
    });
  });

  test("recognises the solved board", async () => {
    expect(await createFixtureEngine().hint(puzzle, { cells: solution })).toEqual({
      kind: "solved",
    });
  });

  test("has no solver, so an unfinished board without mistakes is stuck", async () => {
    expect(await createFixtureEngine().hint(puzzle, board())).toEqual({ kind: "stuck" });
  });

  test("answers with a sample step on the board of that sample", async () => {
    const engine = createFixtureEngine();
    const { pair, sandwich } = sampleSteps;
    expect(await engine.hint(pair.fixture.puzzle, { cells: pair.cells })).toEqual({
      kind: "step",
      step: pair.step,
    });
    expect(await engine.hint(sandwich.fixture.puzzle, { cells: sandwich.cells })).toEqual({
      kind: "step",
      step: sandwich.step,
    });
    // One entry further, the sample no longer applies.
    const further = sandwich.cells.map((row, r) =>
      row.map((hand, c) =>
        r === 5 && c === 5 ? (sandwich.fixture.solution[r]?.[c] ?? null) : hand,
      ),
    );
    expect(further).not.toEqual(sandwich.cells);
    expect(await engine.hint(sandwich.fixture.puzzle, { cells: further })).toEqual({
      kind: "stuck",
    });
  });

  test("hands out copies of the sample steps", async () => {
    const { pair } = sampleSteps;
    const hint = await createFixtureEngine().hint(pair.fixture.puzzle, { cells: pair.cells });
    expect(hint.kind === "step" && hint.step).not.toBe(pair.step);
  });

  test("answers with the first of the samples that share a board", async () => {
    const { lastOneOpen, whatIfConflict, whatIfTriple } = sampleSteps;
    expect(whatIfConflict.cells).toEqual(lastOneOpen.cells);
    const { puzzle: shared } = lastOneOpen.fixture;
    const cells = lastOneOpen.cells;
    expect(await createFixtureEngine().hint(shared, { cells })).toEqual({
      kind: "step",
      step: lastOneOpen.step,
    });
    const scripted = createFixtureEngine({ steps: [whatIfTriple, whatIfConflict] });
    expect(await scripted.hint(shared, { cells })).toEqual({
      kind: "step",
      step: whatIfTriple.step,
    });
    expect(await createFixtureEngine({ steps: [] }).hint(shared, { cells })).toEqual({
      kind: "stuck",
    });
  });

  test.each(allSampleSteps)(
    "knows the puzzle that starts on the board of $name",
    async (sample) => {
      const engine = createFixtureEngine({ steps: [sample] });
      const start = samplePuzzle(sample);
      expect(await engine.hint(start, { cells: sample.cells })).toEqual({
        kind: "step",
        step: sample.step,
      });
      expect(await engine.hint(start, { cells: sample.fixture.solution })).toEqual({
        kind: "solved",
      });
    },
  );

  test("rejects puzzles it does not know", async () => {
    const engine = createFixtureEngine();
    const fewer = { ...puzzle, givens: puzzle.givens.map((row) => row.map(() => null)) };
    expect(await rejection(engine.hint(fewer, board()))).toBe("unsupported");
    // A further given has to agree with the solution of the fixture.
    const wrong = {
      ...puzzle,
      givens: board((cells) => {
        if (cells[0]) cells[0][0] = 1;
      }).cells,
    };
    expect(await rejection(engine.hint(wrong, board()))).toBe("unsupported");
    const signs = { ...puzzle.signs, right: puzzle.signs.right.map((row) => row.map(() => null)) };
    expect(await rejection(engine.hint({ ...puzzle, signs }, board()))).toBe("unsupported");
    const only = createFixtureEngine({ fixtures: [fixtures.easy6] });
    expect(await rejection(only.hint(puzzle, board()))).toBe("unsupported");
  });

  test("can be scripted", async () => {
    const scripted: Hint = {
      kind: "step",
      step: {
        technique: "sign",
        actions: [{ kind: "place", cell: { row: 1, col: 0 }, hand: 1 }],
        reason: {
          kind: "sign",
          edge: { row: 1, col: 0, dir: "right" },
          sign: "differ",
          from: { row: 1, col: 1 },
          hand: 0,
        },
      },
    };
    const calls: Board[] = [];
    const engine = createFixtureEngine({
      hint: (_, current) => {
        calls.push(current);
        return scripted;
      },
    });
    expect(await engine.hint(puzzle, board())).toBe(scripted);
    expect(calls).toHaveLength(1);
  });
});

describe("hint along a game that is played by hints", () => {
  const engine = createFixtureEngine();
  const threeHands = allFixtures.filter(({ puzzle }) => puzzle.rules.hands === 3);

  describe.each([false, true])("with automatic candidates %s", (autoCandidates) => {
    test.each(threeHands)("$name: the hints are the steps of the fixture", async (fixture) => {
      const { puzzle, solution, steps = [] } = fixture;
      let game = createGame(puzzle, solution, { autoCandidates });
      const given: Step[] = [];
      for (;;) {
        const hint = await engine.hint(puzzle, toBoard(game));
        if (hint.kind !== "step") {
          expect(hint).toEqual({ kind: "solved" });
          break;
        }
        given.push(hint.step);
        const next = gameReducer(game, { type: "applyHint", actions: hint.step.actions });
        expect(next).not.toBe(game);
        game = next;
      }
      expect(given).toEqual(steps);
      expect(game.status).toBe("solved");
      expect(game.past).toHaveLength(steps.length);
    });
  });

  // The game of this fixture up to the first hint that only takes a hand away.
  const { puzzle, solution, steps = [] } = fixtures.threeMixedExpert6;
  const at = steps.findIndex(({ actions }) => actions.every(({ kind }) => kind === "eliminate"));
  const before = steps
    .slice(0, at)
    .reduce(
      (game, { actions }) => gameReducer(game, { type: "applyHint", actions }),
      createGame(puzzle, solution),
    );
  const elimination = steps[at];

  test("an elimination is repeated until the notes show it", async () => {
    if (elimination === undefined) throw new Error("the game has no elimination");
    const { cells } = toBoard(before);
    const [action] = elimination.actions;
    if (action === undefined) throw new Error("the step has no action");
    const { cell, hand } = action;
    const withNote = (note: Board["cells"][number]) => ({
      cells,
      notes: cells.map((row, r) =>
        row.map((_, c) =>
          r === cell.row && c === cell.col ? note.filter((item) => item !== null) : [],
        ),
      ),
    });
    const others = ([0, 1, 2] as const).filter((item) => item !== hand);
    // Without notes at all, with an empty note, and with one that still holds the hand.
    expect(await engine.hint(puzzle, { cells })).toEqual({ kind: "step", step: elimination });
    expect(await engine.hint(puzzle, withNote([]))).toEqual({ kind: "step", step: elimination });
    expect(await engine.hint(puzzle, withNote([0, 1, 2]))).toEqual({
      kind: "step",
      step: elimination,
    });
    // Once the note shows the elimination, the game goes on.
    expect(elimination.actions).toHaveLength(1);
    expect(await engine.hint(puzzle, withNote(others))).toEqual({
      kind: "step",
      step: steps[at + 1],
    });
  });

  test("a board that the hints do not lead over has no step", async () => {
    // The last cell that the hints fill, filled first.
    const last = steps.at(-1)?.actions.at(-1);
    if (last === undefined) throw new Error("the game has no steps");
    const { cell, hand } = last;
    const ahead = gameReducer(createGame(puzzle, solution), { type: "place", cell, hand });
    expect(await engine.hint(puzzle, toBoard(ahead))).toEqual({ kind: "stuck" });
  });

  test("notes that are no notes of the board are refused, and wrong ones are no mistakes", async () => {
    const { cells, notes = [] } = toBoard(before);
    const refused = async (wrong: unknown) =>
      rejection(engine.hint(puzzle, { cells, notes: wrong } as Board));
    expect(await refused(notes.slice(1))).toBe("invalid-request");
    expect(await refused(notes.map((row) => row.slice(1)))).toBe("invalid-request");
    expect(await refused(notes.map((row) => row.map(() => [3])))).toBe("invalid-request");
    // A note that has lost the hand of the solution.
    const wrong = solution.map((row) => row.map((hand) => [((hand + 1) % 3) as 0 | 1 | 2]));
    expect((await engine.hint(puzzle, { cells, notes: wrong })).kind).not.toBe("mistakes");
  });
});

describe("randomSeed and timing", () => {
  test("draws valid random seeds", () => {
    expect(isSeed(createFixtureEngine().randomSeed())).toBe(true);
  });

  test("uses the seeds it is given", () => {
    const seeds = ["3", "4"];
    const engine = createFixtureEngine({ randomSeed: () => seeds.shift() ?? "0" });
    expect([engine.randomSeed(), engine.randomSeed(), engine.randomSeed()]).toEqual([
      "3",
      "4",
      "0",
    ]);
  });

  test("answers asynchronously, after the delay it is given", async () => {
    const engine = createFixtureEngine({ delay: 30 });
    let settled = false;
    const started = performance.now();
    const pending = engine.info().then(() => {
      settled = true;
    });
    await Promise.resolve();
    expect(settled).toBe(false);
    await pending;
    expect(performance.now() - started).toBeGreaterThanOrEqual(25);
  });
});
