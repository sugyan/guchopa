import { describe, expect, test } from "vitest";
import type { Cell, Hand, Reason, Step } from "../engine/types.js";
import { deductionsOf } from "../engine/deductions.js";
import { handAt } from "../state/geometry.js";
import { violations } from "../state/rules.js";
import { bruteForceSolutions } from "./brute-force.js";
import { reordered } from "./reorder.js";
import { allSampleSteps, samplePuzzle, sampleSteps, type SampleStep } from "./steps.js";
import { verifyImplication, verifyStep } from "./verify-step.js";

function reasons(step: Step): Reason[] {
  return step.reason.kind === "what-if"
    ? [step.reason, ...step.reason.chain.map((item) => item.reason)]
    : [step.reason];
}

describe("sample steps", () => {
  test("have distinct names", () => {
    const names = allSampleSteps.map((sample) => sample.name);
    expect(new Set(names).size).toBe(names.length);
  });

  test.each(allSampleSteps)(
    "$name: the board keeps the givens and agrees with the solution",
    (sample) => {
      const { puzzle, solution } = sample.fixture;
      expect(sample.cells).toHaveLength(puzzle.size);
      sample.cells.forEach((row, r) => {
        expect(row).toHaveLength(puzzle.size);
        row.forEach((hand, c) => {
          if (hand !== null) expect(hand, `${r},${c}`).toBe(solution[r]?.[c]);
          if (puzzle.givens[r]?.[c] !== null) expect(hand, `${r},${c}`).not.toBeNull();
        });
      });
      expect(sample.cells.flat()).toContain(null);
    },
  );

  test.each(allSampleSteps)("$name: the step is a valid certificate for its board", (sample) => {
    expect(() => {
      verifyStep(sample.fixture.puzzle, sample.cells, sample.step);
    }).not.toThrow();
  });

  test.each(allSampleSteps)(
    "$name: every action fills an empty cell as the solution does",
    (sample) => {
      expect(sample.step.actions.length).toBeGreaterThan(0);
      for (const action of sample.step.actions) {
        expect(action.kind).toBe("place");
        expect(handAt(sample.cells, action.cell)).toBeNull();
        expect(action.hand).toBe(handAt(sample.fixture.solution, action.cell));
      }
    },
  );

  test.each(allSampleSteps)(
    "$name: the puzzle that starts on its board has the same solution",
    (sample) => {
      const puzzle = samplePuzzle(sample);
      expect(puzzle.givens).toEqual(sample.cells);
      expect(puzzle.signs).toEqual(sample.fixture.puzzle.signs);
      expect(bruteForceSolutions(puzzle, 2)).toEqual([sample.fixture.solution]);
    },
  );

  test("cover every technique and every kind of reason", () => {
    expect(new Set(allSampleSteps.map((sample) => sample.step.technique))).toEqual(
      new Set([
        "pair",
        "sandwich",
        "sign",
        "quota-full",
        "equal-pair-capped",
        "equal-pair-quota",
        "cross-pair-count",
        "last-one",
        "last-pair",
        "group-count",
        "balanced-block",
        "line-enumeration",
        "what-if-short",
        "what-if-long",
      ]),
    );
    expect(new Set(allSampleSteps.map((sample) => sample.step.reason.kind)).size).toBe(13);
  });

  test("cover both kinds of witness, with a triple of either hand", () => {
    const witnesses = allSampleSteps
      .flatMap((sample) => reasons(sample.step))
      .flatMap((reason) => (reason.kind === "last-one" ? reason.blocked : []))
      .map(({ witness }) => witness);
    expect(witnesses.map((witness) => witness.kind)).toEqual(
      expect.arrayContaining(["triple", "sign"]),
    );
    const { reason } = sampleSteps.lastOne.step;
    const open = sampleSteps.lastOneOpen.step.reason;
    if (reason.kind !== "last-one" || open.kind !== "last-one") throw new Error("not a last-one");
    // The triple is made by the hand itself in one sample and by the other hand in the other.
    expect(
      reason.blocked.map(({ witness }) => witness.kind === "triple" && witness.hand),
    ).toContain(reason.hand);
    expect(open.blocked.map(({ witness }) => witness.kind === "triple" && witness.hand)).toContain(
      1 - open.hand,
    );
    expect(reason.free).toHaveLength(1);
    expect(open.free.length).toBeGreaterThan(1);
  });

  test("hold the three examples of the engine contract for a last-pair and a group-count", () => {
    expect(JSON.stringify(sampleSteps.lastPair.step)).toBe(
      '{"technique":"last-pair","actions":[{"kind":"place","cell":{"row":4,"col":0},"hand":1},' +
        '{"kind":"place","cell":{"row":4,"col":1},"hand":1}],"reason":{"kind":"last-pair",' +
        '"line":{"row":4},"edge":{"row":4,"col":0,"dir":"right"},"hand":0,' +
        '"cells":[{"row":4,"col":5}],"witness":{"kind":"triple","cells":[{"row":4,"col":2},' +
        '{"row":4,"col":3},{"row":4,"col":4}],"hand":1}}}',
    );
    expect(JSON.stringify(sampleSteps.groupCount.step)).toBe(
      '{"technique":"group-count","actions":[{"kind":"place","cell":{"row":2,"col":3},"hand":0}],' +
        '"reason":{"kind":"group-count","line":{"col":3},"hand":1,"cells":[{"row":3,"col":3},' +
        '{"row":7,"col":3}],"pairs":[{"row":0,"col":3,"dir":"down"}],"capped":[{"cells":' +
        '[{"row":5,"col":3},{"row":6,"col":3}],"cap":{"row":4,"col":3}}],"triples":[]}}',
    );
    expect(JSON.stringify(sampleSteps.groupCountTriple.step)).toBe(
      '{"technique":"group-count","actions":[{"kind":"place","cell":{"row":1,"col":7},"hand":0}],' +
        '"reason":{"kind":"group-count","line":{"row":1},"hand":1,"cells":[{"row":1,"col":0},' +
        '{"row":1,"col":3}],"pairs":[{"row":1,"col":1,"dir":"right"}],"capped":[],"triples":' +
        '[[{"row":1,"col":4},{"row":1,"col":5},{"row":1,"col":6}]]}}',
    );
  });

  test("show a last-pair in a row and in a column, with both kinds of witness", () => {
    const pairs = [sampleSteps.lastPair, sampleSteps.lastPairColumn, sampleSteps.lastPairSign].map(
      ({ step }) => {
        if (step.reason.kind !== "last-pair") throw new Error("not a last-pair");
        return step.reason;
      },
    );
    expect(pairs.map(({ line }) => Object.keys(line)[0])).toEqual(["row", "col", "row"]);
    expect(pairs.map(({ witness }) => witness.kind)).toEqual(["triple", "triple", "sign"]);
    expect(new Set(pairs.map(({ hand }) => hand))).toEqual(new Set([0, 1]));
  });

  test("show every kind of group of a group-count, and two capped pairs under one cap", () => {
    const counts = [
      sampleSteps.groupCount,
      sampleSteps.groupCountTriple,
      sampleSteps.groupCountSharedCap,
    ].map(({ step }) => {
      if (step.reason.kind !== "group-count") throw new Error("not a group-count");
      return step.reason;
    });
    expect(
      counts.map(({ pairs, capped, triples }) => [pairs.length, capped.length, triples.length]),
    ).toEqual([
      [1, 1, 0],
      [1, 0, 1],
      [0, 2, 0],
    ]);
    expect(counts[2]?.capped.map(({ cap }) => cap)).toEqual([
      { row: 4, col: 3 },
      { row: 4, col: 3 },
    ]);
    expect(counts.map(({ line }) => Object.keys(line)[0])).toEqual(["col", "row", "row"]);
  });

  test("show two groups of a group-count side by side, with no sign and no filled cell between", () => {
    const { fixture, step } = sampleSteps.groupCountAdjacent;
    if (step.reason.kind !== "group-count") throw new Error("not a group-count");
    const { capped, pairs, triples } = step.reason;
    expect([pairs.length, capped.length, triples.length]).toEqual([0, 2, 0]);
    // Four empty cells in a row between the two rocks that cap them.
    expect(capped.map(({ cap }) => cap.col)).toEqual([1, 6]);
    expect(capped.flatMap(({ cells }) => cells.map((cell) => cell.col))).toEqual([2, 3, 4, 5]);
    expect(fixture.puzzle.signs.right[0]?.slice(1, 6)).toEqual([null, null, null, null, null]);
    // Eight cells have no room for that and a cell to fill: six cells and two papers.
    expect(fixture.puzzle.size).toBe(10);
  });

  test("one chain has a last-pair that fills two cells, as its first deduction of three", () => {
    const { step } = sampleSteps.whatIfLastPair;
    if (step.reason.kind !== "what-if") throw new Error("not a what-if");
    const deductions = deductionsOf(step.reason.chain);
    expect(deductions.map(([first]) => [first.round, first.reason.kind])).toEqual([
      [1, "last-pair"],
      [2, "sign"],
      [2, "sign"],
    ]);
    // The two cells of the pair are implications of their own, one after the other.
    expect(deductions.map((implications) => implications.length)).toEqual([2, 1, 1]);
    expect(step.reason.chain).toHaveLength(4);
    expect(step.technique).toBe("what-if-short");
  });

  test("cover every way a what-if chain can end", () => {
    const ends = allSampleSteps.flatMap(({ step }) => {
      if (step.reason.kind !== "what-if") return [];
      const { contradiction } = step.reason;
      return [contradiction.kind === "rule" ? contradiction.violation.kind : contradiction.kind];
    });
    expect(new Set(ends)).toEqual(new Set(["conflict", "triple", "quota", "sign"]));
  });

  test("use every simple reason inside a what-if chain or as a step, in rows and in columns", () => {
    const all = allSampleSteps.flatMap((sample) => reasons(sample.step));
    const lines = all.flatMap((reason) => ("line" in reason ? [Object.keys(reason.line)[0]] : []));
    expect(new Set(lines)).toEqual(new Set(["row", "col"]));
    const signs = all.flatMap((reason) => (reason.kind === "sign" ? [reason.sign] : []));
    expect(new Set(signs)).toEqual(new Set(["same", "differ"]));
    expect(new Set(all.map((reason) => "hand" in reason && reason.hand))).toEqual(
      new Set([0, 1, false]),
    );
  });

  test.each(allSampleSteps.filter(({ step }) => step.reason.kind === "what-if"))(
    "$name: the chain ends in the one contradiction it names, and not before",
    (sample) => {
      const { reason } = sample.step;
      if (reason.kind !== "what-if") throw new Error("not a what-if");
      const { puzzle } = sample.fixture;
      const cells = sample.cells.map((row) => [...row]);
      const fill = ({ row, col }: Cell, hand: Hand) => {
        const line = cells[row];
        if (line === undefined) throw new Error("outside the board");
        line[col] = hand;
      };
      fill(reason.cell, reason.assumed);
      expect(violations(puzzle, cells)).toEqual([]);

      const demands = new Map<string, Set<Hand>>();
      for (const { action } of reason.chain) {
        if (action.kind !== "place") throw new Error("not a placement");
        const key = `${action.cell.row},${action.cell.col}`;
        demands.set(key, (demands.get(key) ?? new Set<Hand>()).add(action.hand));
        fill(action.cell, action.hand);
      }
      const torn = [...demands].flatMap(([key, hands]) => (hands.size > 1 ? [key] : []));
      for (const key of torn) {
        const [row, col] = key.split(",").map(Number);
        const line = cells[row ?? -1];
        if (line === undefined || col === undefined) throw new Error("outside the board");
        line[col] = null;
      }

      // An engine reports the contradiction with the shortest chain, so a
      // sample ends where nothing else is broken.
      const { contradiction } = reason;
      if (contradiction.kind === "rule") {
        expect(torn).toEqual([]);
        expect(violations(puzzle, cells)).toEqual([contradiction.violation]);
      } else {
        if (contradiction.kind !== "conflict") throw new Error("not of the two-hand game");
        expect(torn).toEqual([`${contradiction.cell.row},${contradiction.cell.col}`]);
        expect(violations(puzzle, cells)).toEqual([]);
      }
    },
  );

  test("one chain is longer than the twelve deductions that a rating follows", () => {
    const { step } = sampleSteps.whatIfBeyond;
    if (step.reason.kind !== "what-if") throw new Error("not a what-if");
    expect(step.technique).toBe("what-if-long");
    const deductions = deductionsOf(step.reason.chain);
    expect(deductions.map(([{ round }, ...more]) => [round, more.length + 1])).toEqual([
      [1, 1],
      [2, 1],
      [2, 2],
      [3, 2],
      [3, 1],
      [4, 1],
      [4, 1],
      [5, 1],
      [5, 1],
      [6, 1],
      [6, 1],
      [7, 1],
      [7, 1],
    ]);
    expect(step.reason.contradiction).toEqual({ kind: "conflict", cell: { row: 3, col: 0 } });
  });

  test("one chain has a last-one whose hand fits no cell, and one that still has room", () => {
    const { step } = sampleSteps.whatIfNoRoom;
    if (step.reason.kind !== "what-if") throw new Error("not a what-if");
    const deductions = deductionsOf(step.reason.chain);
    expect(deductions).toHaveLength(4);
    expect(step.technique).toBe("what-if-short");
    const lastOnes = deductions.flatMap((implications) => {
      const [{ reason }] = implications;
      return reason.kind === "last-one" ? [{ reason, implications }] : [];
    });
    // Neither of them places its hand: every cell that they fill is blocked.
    expect(
      lastOnes.map(({ reason, implications }) => ({
        fills: implications.length,
        blocked: reason.blocked.length,
        free: reason.free.length,
      })),
    ).toEqual([
      { fills: 1, blocked: 2, free: 2 },
      { fills: 3, blocked: 4, free: 0 },
    ]);
    expect(deductions.at(-1)).toBe(lastOnes[1]?.implications);
  });

  test("call a chain short exactly when it has at most four deductions", () => {
    const lengths = new Map(
      allSampleSteps.flatMap(({ name, step }) => {
        if (step.reason.kind !== "what-if") return [];
        const { length } = deductionsOf(step.reason.chain);
        expect(step.technique, name).toBe(length <= 4 ? "what-if-short" : "what-if-long");
        return [[name, length]];
      }),
    );
    // There are chains on both sides of the limit, and one that just keeps it.
    expect(Math.min(...lengths.values())).toBeLessThan(4);
    expect(Math.max(...lengths.values())).toBeGreaterThan(4);
    expect(lengths.get(sampleSteps.whatIfLastOne.name)).toBe(4);
  });

  test("one chain of two rounds has more implications than deductions", () => {
    const { reason } = sampleSteps.whatIfLastOne.step;
    if (reason.kind !== "what-if") throw new Error("not a what-if");
    expect(reason.chain.map((item) => item.round)).toEqual([1, 1, 1, 2, 2]);
    expect(deductionsOf(reason.chain).map(([first]) => first.reason.kind)).toEqual([
      "equal-pair-capped",
      "last-one",
      "pair",
      "sign",
    ]);
  });
});

/** A copy of the step of a sample that a test may change. */
function copyOf(sample: SampleStep): Step {
  return structuredClone(sample.step);
}

function check(sample: SampleStep, step: Step, cells = sample.cells) {
  return () => {
    verifyStep(sample.fixture.puzzle, cells, step);
  };
}

describe("verifyStep", () => {
  const { pair, sandwich, sign, quotaFull, equalPairCapped, crossPairCount } = sampleSteps;
  const { lastOne, balancedBlock, lineEnumeration, whatIfConflict, whatIfTriple, whatIfLastOne } =
    sampleSteps;

  test("rejects actions that are missing, extra, wrong or repeated", () => {
    const missing = copyOf(pair);
    missing.actions.pop();
    expect(check(pair, missing)).toThrow("the actions are not what follows");

    const wrong = copyOf(pair);
    wrong.actions = wrong.actions.map((action) => ({ ...action, hand: 1 }));
    expect(check(pair, wrong)).toThrow("the actions are not what follows");

    const repeated = copyOf(pair);
    const [first] = repeated.actions;
    if (first === undefined) throw new Error("the step has no action");
    repeated.actions = repeated.actions.map(() => structuredClone(first));
    expect(check(pair, repeated)).toThrow("the actions are not what follows");

    const extra = copyOf(sandwich);
    extra.actions.push({ kind: "place", cell: { row: 0, col: 4 }, hand: 0 });
    expect(check(sandwich, extra)).toThrow("the actions are not what follows");
  });

  test.each(allSampleSteps)("$name: accepts the lists of a step in any order", (sample) => {
    const step = reordered(sample.step);
    expect(step.actions).toEqual([...sample.step.actions].reverse());
    expect(JSON.stringify(step)).not.toBe(JSON.stringify(sample.step));
    expect(check(sample, step)).not.toThrow();
  });

  test("rejects a technique that does not fit the reason", () => {
    expect(check(pair, { ...copyOf(pair), technique: "sandwich" })).toThrow(
      "the technique sandwich does not give a pair reason",
    );
  });

  test("rejects a premise that the board does not show", () => {
    const hand = copyOf(pair);
    if (hand.reason.kind !== "pair") throw new Error("not a pair");
    hand.reason.hand = 0;
    expect(check(pair, hand)).toThrow("the cells of a pair do not hold the hand");

    const apart = copyOf(pair);
    if (apart.reason.kind !== "pair") throw new Error("not a pair");
    apart.reason.cells = [
      { row: 2, col: 3 },
      { row: 2, col: 5 },
    ];
    expect(check(pair, apart)).toThrow("the cells of a pair are not adjacent");

    // The same step on the board before the entries it relies on.
    expect(check(sandwich, sandwich.step, sandwich.fixture.puzzle.givens)).toThrow(
      "the cells of a sandwich do not hold the hand",
    );
    expect(check(quotaFull, quotaFull.step, quotaFull.fixture.puzzle.givens)).toThrow(
      "the counted cells are not the cells that hold the hand",
    );
  });

  test("rejects a sign that is not on the board or not next to its placed end", () => {
    const other = copyOf(sign);
    if (other.reason.kind !== "sign") throw new Error("not a sign");
    other.reason.sign = "same";
    expect(check(sign, other)).toThrow("the edge does not carry the stated sign");

    const far = copyOf(sign);
    if (far.reason.kind !== "sign") throw new Error("not a sign");
    far.reason.from = { row: 5, col: 1 };
    expect(check(sign, far)).toThrow("the placed end is not an end of the edge");
  });

  test("rejects pairs and blocks that are not what they claim", () => {
    const cap = copyOf(equalPairCapped);
    if (cap.reason.kind !== "equal-pair-capped") throw new Error("not a capped pair");
    cap.reason.cap = { row: 4, col: 1 };
    expect(check(equalPairCapped, cap)).toThrow("the cap is not next to the pair");

    const count = copyOf(crossPairCount);
    if (count.reason.kind !== "cross-pair-count") throw new Error("not a pair count");
    count.reason.pairs = [];
    expect(check(crossPairCount, count)).toThrow("there is no pair");

    const block = copyOf(balancedBlock);
    if (block.reason.kind !== "balanced-block") throw new Error("not a balanced block");
    block.reason.blocks = [{ row: 6, col: 4, dir: "down" }];
    expect(check(balancedBlock, block)).toThrow("a pair does not carry the stated sign");

    const overlap = copyOf(balancedBlock);
    if (overlap.reason.kind !== "balanced-block") throw new Error("not a balanced block");
    overlap.reason.pairs.push({ row: 6, col: 4, dir: "down" });
    expect(check(balancedBlock, overlap)).toThrow("two groups of cells overlap");
  });

  test("rejects a witness that would not break anything", () => {
    const step = copyOf(lastOne);
    if (step.reason.kind !== "last-one") throw new Error("not a last-one");
    const [first] = step.reason.blocked;
    if (first === undefined) throw new Error("nothing is blocked");
    first.witness = {
      kind: "triple",
      cells: [
        { row: 0, col: 1 },
        { row: 1, col: 1 },
        { row: 2, col: 1 },
      ],
      hand: 1,
    };
    expect(check(lastOne, step)).toThrow("a witness is not three equal hands in a row");

    const free = copyOf(lastOne);
    if (free.reason.kind !== "last-one") throw new Error("not a last-one");
    free.reason.free.unshift(...free.reason.blocked.splice(0, 1).map((item) => item.cell));
    expect(check(lastOne, free)).toThrow("a free cell is blocked");
  });

  test("rejects a list of completions that is not complete", () => {
    const step = copyOf(lineEnumeration);
    if (step.reason.kind !== "line-enumeration") throw new Error("not an enumeration");
    step.reason.completions.pop();
    expect(check(lineEnumeration, step)).toThrow("the completions are not all");
    step.reason.total = 2;
    expect(check(lineEnumeration, step)).toThrow("the total is not the number of completions");
  });

  test("rejects a chain with an implication that does not follow", () => {
    const step = copyOf(whatIfLastOne);
    if (step.reason.kind !== "what-if") throw new Error("not a what-if");
    // Without the first round, the second round has nothing to stand on.
    step.reason.chain = step.reason.chain.filter((item) => item.round === 2);
    step.reason.chain.forEach((item) => (item.round = 1));
    expect(check(whatIfLastOne, step)).toThrow("the cells of a pair do not hold the hand");
  });

  test("rejects a chain that fills a cell that is filled, or that is not sorted", () => {
    const filled = copyOf(whatIfTriple);
    if (filled.reason.kind !== "what-if") throw new Error("not a what-if");
    const [first] = filled.reason.chain;
    if (first === undefined) throw new Error("the chain is empty");
    filled.reason.chain.push({ ...first, round: 2 });
    expect(check(whatIfTriple, filled)).toThrow("an implication fills a cell that is filled");

    const unsorted = copyOf(whatIfLastOne);
    if (unsorted.reason.kind !== "what-if") throw new Error("not a what-if");
    unsorted.reason.chain.reverse();
    expect(check(whatIfLastOne, unsorted)).toThrow("the chain is not sorted by round");
  });

  test("reads a chain of more than twelve deductions to its end", () => {
    const { whatIfBeyond } = sampleSteps;
    expect(check(whatIfBeyond, whatIfBeyond.step)).not.toThrow();

    // A flaw in the last round is found, and so is a move that is missing before it.
    const late = copyOf(whatIfBeyond);
    if (late.reason.kind !== "what-if") throw new Error("not a what-if");
    expect(deductionsOf(late.reason.chain)).toHaveLength(13);
    const pair = late.reason.chain.at(-2);
    if (pair?.reason.kind !== "pair") throw new Error("not the pair");
    pair.reason.hand = 0;
    expect(check(whatIfBeyond, late)).toThrow("the cells of a pair do not hold the hand");

    const gap = copyOf(whatIfBeyond);
    if (gap.reason.kind !== "what-if") throw new Error("not a what-if");
    gap.reason.chain.splice(-4, 1);
    expect(check(whatIfBeyond, gap)).toThrow("hint step:");

    const short = copyOf(whatIfBeyond);
    if (short.reason.kind !== "what-if") throw new Error("not a what-if");
    short.reason.chain.pop();
    expect(check(whatIfBeyond, short)).toThrow("there is no conflict on the cell");
  });

  test("accepts a last-one without a free cell inside a chain, and holds it to its claim", () => {
    const { whatIfNoRoom } = sampleSteps;
    expect(check(whatIfNoRoom, whatIfNoRoom.step)).not.toThrow();

    // The other last-one of the chain has two free cells; it may not hide them.
    const none = copyOf(whatIfNoRoom);
    if (none.reason.kind !== "what-if") throw new Error("not a what-if");
    const [open] = none.reason.chain.flatMap(({ reason }) =>
      reason.kind === "last-one" && reason.free.length > 0 ? [reason] : [],
    );
    if (open === undefined) throw new Error("no last-one with a free cell");
    open.free = [];
    expect(check(whatIfNoRoom, none)).toThrow(
      "blocked and free cells are not the empty cells of the line",
    );
  });

  test("rejects a contradiction that the chain does not reach", () => {
    const rule = copyOf(whatIfTriple);
    if (rule.reason.kind !== "what-if") throw new Error("not a what-if");
    rule.reason.chain.pop();
    expect(check(whatIfTriple, rule)).toThrow("the chain does not break the stated rule");

    const conflict = copyOf(whatIfConflict);
    if (conflict.reason.kind !== "what-if") throw new Error("not a what-if");
    conflict.reason.chain.pop();
    expect(check(whatIfConflict, conflict)).toThrow("there is no conflict on the cell");
  });

  test("rejects an assumption on a filled cell and a what-if inside a chain", () => {
    const given = copyOf(whatIfConflict);
    if (given.reason.kind !== "what-if") throw new Error("not a what-if");
    given.reason.cell = { row: 3, col: 1 };
    expect(check(whatIfConflict, given)).toThrow("the assumed cell is not empty");

    const nested = copyOf(whatIfConflict);
    if (nested.reason.kind !== "what-if") throw new Error("not a what-if");
    const [first] = nested.reason.chain;
    if (first === undefined) throw new Error("the chain is empty");
    first.reason = structuredClone(nested.reason);
    expect(check(whatIfConflict, nested)).toThrow("a what-if chain uses a what-if");
  });

  test("keeps what belongs to one game out of the other", () => {
    const { puzzle } = sampleSteps.pair.fixture;
    expect(() => {
      verifyStep({ ...puzzle, rules: { hands: 3 } }, pair.cells, pair.step);
    }).toThrow("pair is not of the three-hand game");

    const techniqueOnly = structuredClone(pair.step);
    techniqueOnly.technique = "line-count";
    expect(check(pair, techniqueOnly)).toThrow("line-count does not give a pair reason");
    const ending = structuredClone(sampleSteps.whatIfTriple.step);
    if (ending.reason.kind !== "what-if") throw new Error("not a what-if");
    const line = { row: 0 };
    ending.reason.contradiction = { kind: "no-place", line, hand: 0, cells: [], blocked: [] };
    expect(check(sampleSteps.whatIfTriple, ending)).toThrow(
      "the contradiction no-place belongs to the three-hand game",
    );
    const inside = structuredClone(sampleSteps.whatIfTriple.step);
    if (inside.reason.kind !== "what-if") throw new Error("not a what-if");
    const [move] = inside.reason.chain;
    if (move === undefined) throw new Error("the chain is empty");
    move.reason = { kind: "last-place", line, hand: 0, cells: [], blocked: [] };
    expect(check(sampleSteps.whatIfTriple, inside)).toThrow(
      "a last-place belongs to the three-hand game",
    );
  });
});

describe("verifyImplication", () => {
  // The = pair of the quota sample: both of its cells are empty on the
  // board with the assumed hand, and the first move of the chain fills one.
  const { fixture, cells, step } = sampleSteps.whatIfQuota;
  if (step.reason.kind !== "what-if") throw new Error("not a what-if");
  const { cell, assumed, chain } = step.reason;
  const [pair, , capped] = chain;
  if (pair === undefined || capped === undefined) throw new Error("the chain is too short");

  function board(...moves: { cell: Cell; hand: Hand }[]): (Hand | null)[][] {
    const grid = cells.map((row) => [...row]);
    for (const move of [{ cell, hand: assumed }, ...moves]) {
      const row = grid[move.cell.row];
      if (row !== undefined) row[move.cell.col] = move.hand;
    }
    return grid;
  }

  test("accepts a move on the board that its round starts from", () => {
    expect(() => {
      verifyImplication(fixture.puzzle, board(), pair);
      verifyImplication(fixture.puzzle, board(), capped);
    }).not.toThrow();
  });

  test("rejects a move on a board that another move of its round has changed", () => {
    expect(() => {
      verifyImplication(fixture.puzzle, board(pair.action), capped);
    }).toThrow("a pair is not empty");
  });

  test("rejects a move without its premise, into a filled cell or with another hand", () => {
    expect(() => {
      verifyImplication(fixture.puzzle, cells, capped);
    }).toThrow("hint step:");
    expect(() => {
      verifyImplication(fixture.puzzle, board(capped.action), capped);
    }).toThrow("an implication fills a cell that is filled");
    expect(() => {
      verifyImplication(fixture.puzzle, board(), {
        ...capped,
        action: { ...capped.action, hand: assumed },
      });
    }).toThrow("does not give its action");
  });

  test("refuses a move that the chains of the other game do not have", () => {
    expect(() => {
      verifyImplication({ ...fixture.puzzle, rules: { hands: 3 } }, board(), pair);
    }).toThrow("a what-if chain uses a pair");
  });
});
