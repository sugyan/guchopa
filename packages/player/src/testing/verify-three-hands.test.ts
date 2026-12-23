import { describe, expect, test } from "vitest";
import { chainLength, deductionsOf } from "../engine/deductions.js";
import type {
  Board,
  Cell,
  Contradiction,
  Excluded,
  Exclusion,
  Hand,
  Line,
  Puzzle,
  Reason,
  Step,
} from "../engine/types.js";
import { createGame, gameReducer, toBoard } from "../state/reducer.js";
import { cellKey, handAt, lineCells } from "../state/geometry.js";
import { bruteForceSolutions } from "./brute-force.js";
import { allFixtures } from "./fixtures.js";
import { samplePuzzle, type SampleStep } from "./steps.js";
import { parseGrid, parsePuzzle } from "./text.js";
import { threeHandSampleSteps } from "./three-hand-samples.js";
import { verifyImplication, verifyStep } from "./verify-step.js";
import { wrongCopies } from "./wrong-copies.js";

const samples: readonly SampleStep[] = Object.values(threeHandSampleSteps);
const games = allFixtures.filter(({ puzzle }) => puzzle.rules.hands === 3);

const at = (row: number, col: number): Cell => ({ row, col });

function check({ fixture, cells, notes }: SampleStep, step: Step): () => void {
  return () => {
    verifyStep(fixture.puzzle, cells, step, notes);
  };
}

/** Whether the reader accepts a step on the board of a sample. */
function accepts(sample: SampleStep, step: Step): boolean {
  try {
    check(sample, step)();
    return true;
  } catch {
    return false;
  }
}

type ReasonOf<Kind extends Reason["kind"]> = Extract<Reason, { kind: Kind }>;

function reasonOf<Kind extends Reason["kind"]>(sample: SampleStep, kind: Kind): ReasonOf<Kind> {
  const { reason } = sample.step;
  if (reason.kind !== kind) throw new Error(`${sample.name} is no ${kind}`);
  return reason as ReasonOf<Kind>;
}

/** The step of a sample with some fields of its reason changed. */
function changed({ step }: SampleStep, fields: Partial<Record<string, unknown>>): Step {
  return { ...step, reason: { ...step.reason, ...fields } };
}

/** Every exclusion of a step, with those that others rest on. */
function exclusions(value: unknown): Exclusion[] {
  if (Array.isArray(value)) return value.flatMap(exclusions);
  if (typeof value !== "object" || value === null) return [];
  const own = "why" in value ? [value.why as Exclusion] : [];
  return [...own, ...Object.values(value).flatMap(exclusions)];
}

describe("the sample steps of the three-hand game", () => {
  test("have distinct names", () => {
    expect(new Set(samples.map(({ name }) => name)).size).toBe(samples.length);
  });

  test.each(samples)(
    "$name: the board has the one solution of the puzzle",
    (sample) => {
      const { puzzle, solution } = sample.fixture;
      puzzle.givens.forEach((row, r) => {
        row.forEach((hand, c) => {
          if (hand !== null) expect(sample.cells[r]?.[c], `${r},${c}`).toBe(hand);
        });
      });
      expect(bruteForceSolutions(samplePuzzle(sample), 2)).toEqual([solution]);
    },
    // The plain search takes seconds for a 9x9 board with few clues.
    60_000,
  );

  test.each(samples)("$name: every action is true of the solution", (sample) => {
    for (const { kind, cell, hand } of sample.step.actions) {
      expect(handAt(sample.cells, cell)).toBeNull();
      const held = handAt(sample.fixture.solution, cell);
      if (kind === "place") expect(held).toBe(hand);
      else expect(held).not.toBe(hand);
    }
  });

  test("have a step of every technique", () => {
    expect(new Set(samples.map(({ step }) => step.technique))).toEqual(
      new Set([
        "sign",
        "last-hand",
        "last-place",
        "linked-last-hand",
        "linked-last-place",
        "chained-last-hand",
        "chained-last-place",
        "line-count",
        "hand-fit",
        "line-fit",
        "what-if-short",
        "what-if-long",
      ]),
    );
  });

  test("have every kind of exclusion, and signs that lead to each of them but the cross", () => {
    const all = samples.flatMap(({ step }) => exclusions(step.reason));
    const kinds = ["noted", "quota", "triple", "differ", "pair-quota", "pair-capped", "linked"];
    expect(new Set(all.map(({ kind }) => kind))).toEqual(new Set(kinds));
    const inner = all.flatMap((why) => (why.kind === "linked" ? [why.why.kind] : []));
    expect(new Set(inner)).toEqual(new Set(["noted", "quota", "triple", "pair-quota", "linked"]));
  });

  test("have every way in which a what-if ends, with an empty chain and without one", () => {
    const endings = samples.flatMap(({ step: { reason } }) => {
      if (reason.kind !== "what-if") return [];
      const { chain, contradiction } = reason;
      const kind =
        contradiction.kind === "rule" ? contradiction.violation.kind : contradiction.kind;
      return [chain.length === 0 ? `${kind} at once` : kind];
    });
    expect(new Set(endings)).toEqual(
      new Set(["conflict", "triple", "quota", "sign", "no-hand", "no-hand at once", "no-place"]),
    );
  });

  test("have a count, a fit and completions that fill cells, strike hands out and do both", () => {
    const acts = new Set(
      samples.map(({ step: { reason, actions } }) =>
        [reason.kind, ...new Set(actions.map(({ kind }) => kind))].sort().join(" "),
      ),
    );
    for (const both of ["line-count", "hand-fit", "line-fit"]) {
      expect(acts).toContain(["eliminate", "place", both].sort().join(" "));
    }
    expect(acts).toContain("eliminate line-count");
    expect(acts).toContain("line-count place");
    expect(acts).toContain("hand-fit place");
    expect(acts).toContain("eliminate line-fit");
  });

  test("have a move of every technique that a chain of the game follows", () => {
    const moves = samples.flatMap(({ step: { reason } }) =>
      reason.kind === "what-if" ? reason.chain.map((item) => item.reason.kind) : [],
    );
    expect(new Set(moves)).toEqual(new Set(["sign", "last-hand", "last-place"]));
  });
});

describe("the reader of the three-hand game", () => {
  test.each(samples)("accepts $name and refuses it with one wrong detail", (sample) => {
    expect(check(sample, sample.step)).not.toThrow();
    const copies = wrongCopies(sample.step, sample.fixture.puzzle.size);
    expect(copies.length).toBeGreaterThan(0);
    for (const { change, step } of copies) expect(check(sample, step), change).toThrow("hint step");
  });

  test.each(games)(
    "accepts every step of the game of $name",
    ({ puzzle, solution, steps = [] }) => {
      let game = createGame(puzzle, solution);
      for (const step of steps) {
        const { cells, notes } = toBoard(game);
        verifyStep(puzzle, cells, step, notes);
        for (const copy of wrongCopies(step, puzzle.size)) {
          expect(() => {
            verifyStep(puzzle, cells, copy.step, notes);
          }, copy.change).toThrow("hint step");
        }
        game = gameReducer(game, { type: "applyHint", actions: step.actions });
      }
      expect(game.status).toBe("solved");
    },
  );

  test("takes a noted hand from the note of its cell", () => {
    const { threeLastHandNoted: sample } = threeHandSampleSteps;
    const { cell, excluded } = reasonOf(sample, "last-hand");
    const noted = excluded.find(({ why }) => why.kind === "noted")?.hand;
    if (noted === undefined) throw new Error("no hand is noted");
    const { puzzle } = sample.fixture;
    const withNote = (note: Hand[]): Board["notes"] =>
      sample.cells.map((row, r) =>
        row.map((_, c) => (r === cell.row && c === cell.col ? note : [])),
      );
    const read = (notes: Board["notes"]) => () => {
      verifyStep(puzzle, sample.cells, sample.step, notes);
    };
    const others = ([0, 1, 2] as const).filter((hand) => hand !== noted);
    expect(read(withNote(others))).not.toThrow();
    expect(read(withNote(others.slice(1)))).not.toThrow();
    // A cell without a note shows nothing, and so does a board without notes.
    expect(read(withNote([]))).toThrow("the note does not rule the hand out");
    expect(read(withNote([0, 1, 2]))).toThrow("the note does not rule the hand out");
    expect(read(undefined)).toThrow("the note does not rule the hand out");
  });

  test("holds a technique to how far its exclusions reach", () => {
    const { threeLastHand, threeLinkedLastHand, threeChainedLastHand } = threeHandSampleSteps;
    const { threeLastPlace, threeLinkedLastPlace, threeChainedLastPlace } = threeHandSampleSteps;
    for (const family of [
      [threeLastHand, threeLinkedLastHand, threeChainedLastHand],
      [threeLastPlace, threeLinkedLastPlace, threeChainedLastPlace],
    ]) {
      for (const sample of family) {
        for (const { step } of family) {
          const renamed = { ...sample.step, technique: step.technique };
          if (step === sample.step) expect(check(sample, renamed)).not.toThrow();
          else expect(check(sample, renamed)).toThrow("do not reach as far as it says");
        }
      }
    }
    const renamed = { ...threeLastHand.step, technique: "last-place" as const };
    expect(check(threeLastHand, renamed)).toThrow("last-place does not give a last-hand");
    const foreign = { ...threeLastHand.step, technique: "pair" as const };
    expect(check(threeLastHand, foreign)).toThrow("pair is not of the three-hand game");
  });

  test("counts the length of a chain, and one more for a contradiction that is worked out", () => {
    const { threeWhatIfNoHandAtOnce, threeWhatIfNoPlace, threeWhatIfConflict, threeWhatIfLong } =
      threeHandSampleSteps;
    const length = (sample: SampleStep) => chainLength(reasonOf(sample, "what-if"));
    expect(length(threeWhatIfNoHandAtOnce)).toBe(1);
    // Three moves, of which one deduction gives two.
    expect(reasonOf(threeWhatIfNoPlace, "what-if").chain).toHaveLength(3);
    expect(length(threeWhatIfNoPlace)).toBe(3);
    expect(length(threeWhatIfConflict)).toBe(2);
    expect(length(threeWhatIfLong)).toBe(12);
    expect(deductionsOf(reasonOf(threeWhatIfLong, "what-if").chain)).toHaveLength(12);
    const long = { ...threeWhatIfNoPlace.step, technique: "what-if-long" as const };
    expect(check(threeWhatIfNoPlace, long)).toThrow("does not go with the length of the chain");
    const short = { ...threeWhatIfLong.step, technique: "what-if-short" as const };
    expect(check(threeWhatIfLong, short)).toThrow("does not go with the length of the chain");
  });

  test("accepts an assumption that breaks a rule by itself, which no hint has", () => {
    const puzzle = parsePuzzle(`
      hands=3
      +-------------+
      | . S=. .=. . |
      |             |
      | .<. .>. R P |
      | =     ^     |
      | . . . . .>. |
      |     ^       |
      | . . . . . . |
      |           ^ |
      | . . .=.>.=. |
      |             |
      | . . . . S . |
      +-------------+
    `);
    const step: Step = {
      technique: "what-if-short",
      actions: [{ kind: "eliminate", cell: at(0, 2), hand: 0 }],
      reason: {
        kind: "what-if",
        cell: at(0, 2),
        assumed: 0,
        chain: [],
        contradiction: {
          kind: "rule",
          violation: { kind: "sign", edge: { row: 0, col: 1, dir: "right" } },
        },
      },
    };
    expect(() => {
      verifyStep(puzzle, puzzle.givens, step);
    }).not.toThrow();
    expect(chainLength(step.reason as ReasonOf<"what-if">)).toBe(0);
  });

  describe("a list that is shorter than it could be is right under a condition", () => {
    test.each(samples.filter(({ step }) => step.reason.kind === "line-fit"))(
      "$name: an exclusion of a line-fit",
      (sample) => {
        const reason = reasonOf(sample, "line-fit");
        const { puzzle } = sample.fixture;
        reason.excluded.forEach((left, index) => {
          const excluded = reason.excluded.filter((_, other) => other !== index);
          // The line can be filled as before when no filling has the hand in the
          // cell that keeps the rest, and the cell must not have to lose it.
          const fillings = fillingsOf(puzzle, sample.cells, reason.line, excluded);
          const placed = sample.step.actions.some(
            ({ kind, cell }) => kind === "place" && cellKey(cell) === cellKey(left.cell),
          );
          expect(accepts(sample, changed(sample, { excluded }))).toBe(
            fillings === reason.total && placed,
          );
        });
      },
    );

    test("a blocked cell of a line without the places for a hand", () => {
      const { threeWhatIfNoPlace: sample } = threeHandSampleSteps;
      const { contradiction } = reasonOf(sample, "what-if");
      if (contradiction.kind !== "no-place") throw new Error("the line has places");
      contradiction.blocked.forEach((_, index) => {
        const blocked = contradiction.blocked.filter((__, other) => other !== index);
        const shorter: Contradiction = { ...contradiction, blocked };
        expect(accepts(sample, changed(sample, { contradiction: shorter }))).toBe(false);
      });
    });
  });

  describe("reads an exclusion by its own fields", () => {
    /** The sample with the exclusion of one hand replaced. */
    function withWhy(sample: SampleStep, index: number, why: Exclusion): Step {
      const { excluded } = reasonOf(sample, "last-hand");
      return changed(sample, {
        excluded: excluded.map((item, other) => (other === index ? { ...item, why } : item)),
      });
    }

    function whyOf<Kind extends Exclusion["kind"]>(
      sample: SampleStep,
      kind: Kind,
    ): [number, Extract<Exclusion, { kind: Kind }>] {
      const { excluded } = reasonOf(sample, "last-hand");
      const index = excluded.findIndex(({ why }) => why.kind === kind);
      const why = excluded[index]?.why;
      if (why?.kind !== kind) throw new Error(`${sample.name} has no ${kind}`);
      return [index, why as Extract<Exclusion, { kind: Kind }>];
    }

    test("a full line that does not hold the cell, or that is counted wrong", () => {
      const { threeLastHand: sample } = threeHandSampleSteps;
      const [index, why] = whyOf(sample, "quota");
      const other: Line = "row" in why.line ? { row: 0 } : { col: 0 };
      expect(check(sample, withWhy(sample, index, { ...why, line: other }))).toThrow(
        "a full line does not hold the cell",
      );
      const cells = why.cells.slice(1);
      expect(check(sample, withWhy(sample, index, { ...why, cells }))).toThrow(
        "the counted cells are not the cells that hold the hand",
      );
      const reversed = { ...why, cells: why.cells.toReversed() };
      expect(check(sample, withWhy(sample, index, reversed))).toThrow("the counted cells");
    });

    test("two cells that are no three in a row with the cell, or not in order", () => {
      const { threeLastHandTriple: sample } = threeHandSampleSteps;
      const [index, why] = whyOf(sample, "triple");
      const [first, second] = why.cells;
      expect(check(sample, withWhy(sample, index, { ...why, cells: [second, first] }))).toThrow(
        "the cells of a triple are not in order",
      );
      expect(check(sample, withWhy(sample, index, { ...why, cells: [first, first] }))).toThrow(
        "a triple is not in a row",
      );
      // A third cell that repeats one of the two leaves the set of cells as it was.
      const placed: readonly Cell[] = why.cells;
      for (const cells of [[...placed, first], [...placed, second], [first]]) {
        const step = withWhy(sample, index, { ...why, cells } as unknown as Exclusion);
        expect(check(sample, step)).toThrow("a triple does not name two cells");
      }
    });

    test("a cross that is none, or whose other end holds another hand", () => {
      const { threeLastHandDiffer: sample } = threeHandSampleSteps;
      const [index, why] = whyOf(sample, "differ");
      const edge = { ...why.edge, col: why.edge.col - 1 };
      // The cell has a × sign on either side, and only one of them leads to scissors.
      expect(check(sample, withWhy(sample, index, { ...why, edge }))).toThrow(
        "the neighbour holds another hand",
      );
      const down = { ...why.edge, dir: "down" as const };
      expect(check(sample, withWhy(sample, index, { ...why, edge: down }))).toThrow(
        "an edge does not carry an x",
      );
    });

    test("a pair without room that is in another line, or whose line has more room", () => {
      const { threeLinkedLastHandPair: sample } = threeHandSampleSteps;
      const [index, why] = whyOf(sample, "pair-quota");
      const across: Line = "row" in why.line ? { col: why.edge.col } : { row: why.edge.row };
      expect(check(sample, withWhy(sample, index, { ...why, line: across }))).toThrow(
        "a pair does not lie in its line",
      );
      expect(check(sample, withWhy(sample, index, { ...why, cells: [] }))).toThrow(
        "the counted cells",
      );
    });

    test("a cap that is not next to its pair", () => {
      const { threeLinkedLastHandCapped: sample } = threeHandSampleSteps;
      const [index, why] = whyOf(sample, "pair-capped");
      const far = lineCells(
        why.edge.dir === "right" ? { row: why.edge.row } : { col: why.edge.col },
        sample.fixture.puzzle.size,
      ).find(
        (cell) =>
          cellKey(cell) !== cellKey(why.cap) &&
          handAt(sample.cells, cell) === handAt(sample.cells, why.cap),
      );
      if (far !== undefined) {
        expect(check(sample, withWhy(sample, index, { ...why, cap: far }))).toThrow(
          "a cap is not next to its pair",
        );
      }
      expect(check(sample, withWhy(sample, index, { ...why, cap: why.edge }))).toThrow(
        "a cap is not next to its pair",
      );
    });

    test("a link that leads elsewhere or forces another hand", () => {
      const { threeLinkedLastHand: sample } = threeHandSampleSteps;
      const [index, why] = whyOf(sample, "linked");
      expect(
        check(sample, withWhy(sample, index, { ...why, via: at(why.via.row, why.via.col + 1) })),
      ).toThrow("a link does not lead to the stated cell");
      const hand = ((why.hand + 1) % 3) as Hand;
      expect(check(sample, withWhy(sample, index, { ...why, hand }))).toThrow(
        "a link does not force the stated hand",
      );
    });
  });

  test("allows no more than one sign inside a what-if", () => {
    // The move of a chained-last-hand holds on its board, and no chain follows it.
    const { threeChainedLastHand: sample } = threeHandSampleSteps;
    const { step, fixture, cells, notes } = sample;
    const [action] = step.actions;
    if (action === undefined) throw new Error("the step does nothing");
    expect(() => {
      verifyImplication(fixture.puzzle, cells, { round: 1, action, reason: step.reason }, notes);
    }).toThrow("a what-if chain looks through more than one sign");
    const { threeLinkedLastHand: near } = threeHandSampleSteps;
    const [first] = near.step.actions;
    if (first === undefined) throw new Error("the step does nothing");
    expect(() => {
      verifyImplication(
        near.fixture.puzzle,
        near.cells,
        { round: 1, action: first, reason: near.step.reason },
        near.notes,
      );
    }).not.toThrow();
    const { threeLineFit: line } = threeHandSampleSteps;
    expect(() => {
      verifyImplication(
        line.fixture.puzzle,
        line.cells,
        { round: 1, action: { ...first, kind: "place" }, reason: line.step.reason },
        line.notes,
      );
    }).toThrow("a what-if chain uses a line-fit");
  });

  test("replays a chain on the board of the rounds before", () => {
    const { threeWhatIfLong: sample } = threeHandSampleSteps;
    const { chain } = reasonOf(sample, "what-if");
    // All moves in one round: those that rest on earlier ones do not hold.
    const flat = chain.map((item) => ({ ...item, round: 1 }));
    expect(check(sample, changed(sample, { chain: flat }))).toThrow("hint step");
    const [first, ...rest] = chain;
    if (first === undefined) throw new Error("the chain is empty");
    expect(check(sample, changed(sample, { chain: [first, first, ...rest] }))).toThrow(
      "an implication is listed twice",
    );
    expect(check(sample, changed(sample, { chain: chain.toReversed() }))).toThrow(
      "the rounds of the chain do not follow each other",
    );
  });

  test("asks that the implications of one deduction stand together, whatever its place in the round", () => {
    const { threeWhatIfNoPlace: sample } = threeHandSampleSteps;
    const { chain } = reasonOf(sample, "what-if");
    const [first, second, other] = chain;
    if (first === undefined || second === undefined || other === undefined) {
      throw new Error("the chain is too short");
    }
    // One deduction gives two cells, and another one of the same round follows.
    expect(deductionsOf(chain).map(({ length }) => length)).toEqual([2, 1]);
    expect(new Set(chain.map(({ round }) => round)).size).toBe(1);
    expect(check(sample, changed(sample, { chain: [first, other, second] }))).toThrow(
      "the implications of one deduction do not follow each other",
    );
    expect(check(sample, changed(sample, { chain: [other, first, second] }))).not.toThrow();
  });
});

/** The number of ways to fill a line that keep its hands and avoid the excluded ones, by brute force. */
function fillingsOf(
  puzzle: Puzzle,
  cells: SampleStep["cells"],
  line: Line,
  excluded: readonly Excluded[],
): number {
  // The other lines are left empty: a puzzle of one line says nothing about them.
  const along = lineCells(line, puzzle.size);
  const out = new Set(excluded.map(({ cell, hand }) => `${cellKey(cell)} ${hand}`));
  const fill = (hands: Hand[]): number => {
    const cell = along[hands.length];
    if (cell === undefined) return 1;
    const placed = handAt(cells, cell);
    return ([0, 1, 2] as const).reduce<number>((sum, hand) => {
      if (placed !== null ? placed !== hand : out.has(`${cellKey(cell)} ${hand}`)) return sum;
      const next = [...hands, hand];
      const full = next.filter((item) => item === hand).length > puzzle.size / 3;
      const three = hands.at(-1) === hand && hands.at(-2) === hand;
      const before = hands.at(-1);
      const sign =
        "row" in line
          ? puzzle.signs.right[cell.row]?.[cell.col - 1]
          : puzzle.signs.down[cell.row - 1]?.[cell.col];
      const steps = { same: [0], differ: [1, 2], "second-wins": [1], "first-wins": [2] };
      const kept =
        sign == null || before === undefined || steps[sign].includes((hand - before + 3) % 3);
      return full || three || !kept ? sum : sum + fill(next);
    }, 0);
  };
  return fill([]);
}

test("the fillings of an empty line without signs are all lines of the game", () => {
  const cells = parseGrid("...... / ...... / ...... / ...... / ...... / ......");
  const puzzle = parsePuzzle(`
    hands=3
    +-------------+
    | . . . . . . |
    |             |
    | . . . . . . |
    |             |
    | . . . . . . |
    |             |
    | . . . . . . |
    |             |
    | . . . . . . |
    |             |
    | . . . . . . |
    +-------------+
  `);
  // Two of each hand in six cells: 90 orders, and none has three in a row.
  expect(fillingsOf(puzzle, cells, { row: 0 }, [])).toBe(90);
});
