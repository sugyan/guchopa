/*
 * The reader of certificates on a `last-pair`, on a `group-count` and on a
 * chain that uses the first of them, and what it asks of a
 * `cross-pair-count` and of a `line-enumeration` beyond their samples. Every
 * certificate here is built by hand on a board that is written out in the
 * text format; three of them are the examples of the engine contract, to the
 * letter. Each wrong copy differs from a certificate in one detail, and the
 * reader has to name that detail.
 *
 * The boards are no puzzles: a reason is read on the cells and the signs of
 * its own line, so the boards hold nothing else.
 */
import { describe, expect, test } from "vitest";
import { deductionsOf } from "../engine/deductions.js";
import type { Action, Cell, Edge, Hand, Implication, Reason, Step } from "../engine/types.js";
import type { Grid } from "../state/geometry.js";
import { reordered } from "./reorder.js";
import { parseGrid, parsePuzzle } from "./text.js";
import { verifyImplication, verifyStep } from "./verify-step.js";

const R: Hand = 0;
const P: Hand = 1;

const at = (row: number, col: number): Cell => ({ row, col });
const right = (row: number, col: number): Edge => ({ row, col, dir: "right" });
const down = (row: number, col: number): Edge => ({ row, col, dir: "down" });
const place = (row: number, col: number, hand: Hand): Action => ({
  kind: "place",
  cell: at(row, col),
  hand,
});

type ReasonOf<Kind extends Reason["kind"]> = Extract<Reason, { kind: Kind }>;
type LastPair = ReasonOf<"last-pair">;
type GroupCount = ReasonOf<"group-count">;

/**
 * A board of 6 by 6 cells with a line for every case of a `last-pair`:
 *
 * - row 5 is the example of the engine contract, `. . . . P R` with `=`
 *   between columns 1 and 2. The `x` between columns 3 and 4 does not
 *   change it and gives its completion a second flaw;
 * - row 2 needs two more rock and has an `=` pair whose completion keeps
 *   the no-three rule and breaks two signs;
 * - row 3 holds two rock, so it needs one more and not two;
 * - column 4 needs two more paper and has an `=` pair at its end.
 */
const six = parsePuzzle(`
  +-------------+
  | . . . P . . |
  |             |
  | . .=. .x.=R |
  |             |
  | R .=. . . R |
  |             |
  | . . . . . . |
  |             |
  | .=. .x. P R |
  |       =     |
  | . . . . . . |
  +-------------+
`);

/** The first example of the engine contract. */
const lastPairInRow: Step = {
  technique: "last-pair",
  actions: [place(4, 0, P), place(4, 1, P)],
  reason: {
    kind: "last-pair",
    line: { row: 4 },
    edge: right(4, 0),
    hand: R,
    cells: [at(4, 5)],
    witness: { kind: "triple", cells: [at(4, 2), at(4, 3), at(4, 4)], hand: P },
  },
};

/** Paper in the last two cells would leave rock for the three cells above them. */
const lastPairInColumn: Step = {
  technique: "last-pair",
  actions: [place(4, 3, R), place(5, 3, R)],
  reason: {
    kind: "last-pair",
    line: { col: 3 },
    edge: down(4, 3),
    hand: P,
    cells: [at(0, 3)],
    witness: { kind: "triple", cells: [at(1, 3), at(2, 3), at(3, 3)], hand: R },
  },
};

/** Rock in columns 2 and 3 would leave paper on both sides of the `x`. */
const lastPairBySign: Step = {
  technique: "last-pair",
  actions: [place(1, 1, P), place(1, 2, P)],
  reason: {
    kind: "last-pair",
    line: { row: 1 },
    edge: right(1, 1),
    hand: R,
    cells: [at(1, 5)],
    witness: { kind: "sign", edge: right(1, 3) },
  },
};

/** The signs of the boards of 8 by 8 cells; every board below has its own hands. */
const eight = parsePuzzle(`
  +-----------------+
  | . . . . . . . . |
  |       x         |
  | . .x. . . . . . |
  |                 |
  | . . . . . . . . |
  |                 |
  | . . . . . . . . |
  |                 |
  | . . . . . . . . |
  |                 |
  | . . . . . . . . |
  |                 |
  | .=. . . . . . . |
  |                 |
  | . . . . . . . . |
  +-----------------+
`);

/** Column 4 of the second example of the engine contract, and a row for a `last-pair` with two triples. */
const cappedBoard = parseGrid(`
  ........ / ........ / ........ / ...P.... /
  ...R.... / ........ / ......RR / ...P....
`);

/** The second example of the engine contract: an x pair and a capped pair. */
const groupsWithCap: Step = {
  technique: "group-count",
  actions: [place(2, 3, R)],
  reason: {
    kind: "group-count",
    line: { col: 3 },
    hand: P,
    cells: [at(3, 3), at(7, 3)],
    pairs: [down(0, 3)],
    capped: [{ cells: [at(5, 3), at(6, 3)], cap: at(4, 3) }],
    triples: [],
  },
};

/** Row 2 of the third example of the engine contract, and row 5 of the worked example `P..R..P.`. */
const tripleBoard = parseGrid(`
  ........ / P..P.... / ........ / ........ /
  P..R..P. / ........ / ........ / ........
`);

/** The third example of the engine contract: an x pair and a triple. */
const groupsWithTriple: Step = {
  technique: "group-count",
  actions: [place(1, 7, R)],
  reason: {
    kind: "group-count",
    line: { row: 1 },
    hand: P,
    cells: [at(1, 0), at(1, 3)],
    pairs: [right(1, 1)],
    capped: [],
    triples: [[at(1, 4), at(1, 5), at(1, 6)]],
  },
};

/** Two capped pairs on either side of the rock that caps them both. */
const groupsWithSharedCap: Step = {
  technique: "group-count",
  actions: [place(4, 7, R)],
  reason: {
    kind: "group-count",
    line: { row: 4 },
    hand: P,
    cells: [at(4, 0), at(4, 6)],
    pairs: [],
    capped: [
      { cells: [at(4, 1), at(4, 2)], cap: at(4, 3) },
      { cells: [at(4, 4), at(4, 5)], cap: at(4, 3) },
    ],
    triples: [],
  },
};

/** A copy of a step with a changed `last-pair` reason. */
function lastPair(step: Step, change: (reason: LastPair) => void): Step {
  const copy = structuredClone(step);
  if (copy.reason.kind !== "last-pair") throw new Error("not a last-pair");
  change(copy.reason);
  return copy;
}

/** A copy of a step with a changed `group-count` reason. */
function groupCount(step: Step, change: (reason: GroupCount) => void): Step {
  const copy = structuredClone(step);
  if (copy.reason.kind !== "group-count") throw new Error("not a group-count");
  change(copy.reason);
  return copy;
}

const onSix = (step: Step) => () => {
  verifyStep(six, six.givens, step);
};
const onEight = (cells: Grid, step: Step) => () => {
  verifyStep(eight, cells, step);
};

describe("a last-pair", () => {
  test("is accepted in a row, in a column and with a sign for its witness", () => {
    expect(onSix(lastPairInRow)).not.toThrow();
    expect(onSix(lastPairInColumn)).not.toThrow();
    expect(onSix(lastPairBySign)).not.toThrow();
  });

  test("is the example of the engine contract, to the letter", () => {
    expect(JSON.stringify(lastPairInRow)).toBe(
      '{"technique":"last-pair","actions":[{"kind":"place","cell":{"row":4,"col":0},"hand":1},' +
        '{"kind":"place","cell":{"row":4,"col":1},"hand":1}],"reason":{"kind":"last-pair",' +
        '"line":{"row":4},"edge":{"row":4,"col":0,"dir":"right"},"hand":0,' +
        '"cells":[{"row":4,"col":5}],"witness":{"kind":"triple","cells":[{"row":4,"col":2},' +
        '{"row":4,"col":3},{"row":4,"col":4}],"hand":1}}}',
    );
  });

  test("is accepted with its lists in any order", () => {
    expect(onSix(reordered(lastPairInRow))).not.toThrow();
    expect(onSix(reordered(lastPairBySign))).not.toThrow();
  });

  test("is refused with a cell too many or too few among the cells that hold the hand", () => {
    const tooMany = lastPair(lastPairInRow, (reason) => reason.cells.push(at(4, 4)));
    expect(onSix(tooMany)).toThrow("the counted cells are not the cells that hold the hand");
    const tooFew = lastPair(lastPairInRow, (reason) => (reason.cells = []));
    expect(onSix(tooFew)).toThrow("the counted cells are not the cells that hold the hand");
  });

  test("is refused in a line that does not need exactly two more of the hand", () => {
    const step: Step = {
      technique: "last-pair",
      actions: [place(2, 1, P), place(2, 2, P)],
      reason: {
        kind: "last-pair",
        line: { row: 2 },
        edge: right(2, 1),
        hand: R,
        cells: [at(2, 0), at(2, 5)],
        witness: { kind: "triple", cells: [at(2, 0), at(2, 1), at(2, 2)], hand: R },
      },
    };
    expect(onSix(step)).toThrow("the line does not need exactly two more of the hand");
  });

  test("is refused when its edge carries no =, has a filled end or leaves the line", () => {
    const unsigned = lastPair(lastPairInRow, (reason) => (reason.edge = right(4, 1)));
    expect(onSix(unsigned)).toThrow("a pair does not carry the stated sign");
    const crossed = lastPair(lastPairInRow, (reason) => (reason.edge = right(4, 2)));
    expect(onSix(crossed)).toThrow("a pair does not carry the stated sign");
    const filled = lastPair(lastPairBySign, (reason) => (reason.edge = right(1, 4)));
    expect(onSix(filled)).toThrow("a pair is not empty");
    const across = lastPair(lastPairInRow, (reason) => (reason.edge = down(4, 0)));
    expect(onSix(across)).toThrow("an edge does not lie in the line");
  });

  test("is refused when its witness is a flaw of the completion, but not the first", () => {
    // Rock in columns 1 and 2 of row 5: paper in columns 3 to 5, and the x between 3 and 4 broken.
    const sign = lastPair(
      lastPairInRow,
      (reason) => (reason.witness = { kind: "sign", edge: right(4, 2) }),
    );
    expect(onSix(sign)).toThrow("the witness is not the first flaw of the completion");
    // Row 2: the x between columns 4 and 5 breaks before the = between columns 5 and 6.
    const later = lastPair(
      lastPairBySign,
      (reason) => (reason.witness = { kind: "sign", edge: right(1, 4) }),
    );
    expect(onSix(later)).toThrow("the witness is not the first flaw of the completion");

    // Row 7 of the larger board: paper in columns 3 to 6 holds two triples.
    const two: Step = {
      technique: "last-pair",
      actions: [place(6, 0, P), place(6, 1, P)],
      reason: {
        kind: "last-pair",
        line: { row: 6 },
        edge: right(6, 0),
        hand: R,
        cells: [at(6, 6), at(6, 7)],
        witness: { kind: "triple", cells: [at(6, 2), at(6, 3), at(6, 4)], hand: P },
      },
    };
    expect(onEight(cappedBoard, two)).not.toThrow();
    const second = lastPair(two, (reason) => {
      reason.witness = { kind: "triple", cells: [at(6, 3), at(6, 4), at(6, 5)], hand: P };
    });
    expect(onEight(cappedBoard, second)).toThrow(
      "the witness is not the first flaw of the completion",
    );
  });

  test("is refused when its witness is no flaw of the completion", () => {
    const whole = lastPair(
      lastPairInRow,
      (reason) => (reason.witness = { kind: "sign", edge: right(4, 0) }),
    );
    expect(onSix(whole)).toThrow("the witness is no flaw of the completion");
    const mixed = lastPair(lastPairInRow, (reason) => {
      reason.witness = { kind: "triple", cells: [at(4, 1), at(4, 2), at(4, 3)], hand: P };
    });
    expect(onSix(mixed)).toThrow("the witness is no flaw of the completion");
    const otherHand = lastPair(lastPairInRow, (reason) => {
      reason.witness = { kind: "triple", cells: [at(4, 2), at(4, 3), at(4, 4)], hand: R };
    });
    expect(onSix(otherHand)).toThrow("the witness is no flaw of the completion");
    const apart = lastPair(lastPairInRow, (reason) => {
      reason.witness = { kind: "triple", cells: [at(4, 2), at(4, 3), at(4, 5)], hand: P };
    });
    expect(onSix(apart)).toThrow("the witness is not three cells in a row");
    const none = lastPair(lastPairBySign, (reason) => {
      reason.witness = { kind: "triple", cells: [at(1, 2), at(1, 3), at(1, 4)], hand: P };
    });
    expect(onSix(none)).toThrow("the witness is no flaw of the completion");
  });

  test("is refused with a missing, a surplus or a wrong action", () => {
    const message = "the actions are not what follows";
    expect(onSix({ ...lastPairInRow, actions: [place(4, 0, P)] })).toThrow(message);
    expect(
      onSix({ ...lastPairInRow, actions: [...lastPairInRow.actions, place(4, 2, R)] }),
    ).toThrow(message);
    expect(onSix({ ...lastPairInRow, actions: [place(4, 0, R), place(4, 1, R)] })).toThrow(message);
  });

  test("belongs to its own technique", () => {
    expect(onSix({ ...lastPairInRow, technique: "last-one" })).toThrow(
      "the technique last-one does not give a last-pair reason",
    );
  });
});

describe("a group-count", () => {
  test("is accepted with a capped pair, with a triple and with two pairs under one cap", () => {
    expect(onEight(cappedBoard, groupsWithCap)).not.toThrow();
    expect(onEight(tripleBoard, groupsWithTriple)).not.toThrow();
    expect(onEight(tripleBoard, groupsWithSharedCap)).not.toThrow();
  });

  test("is the two examples of the engine contract, to the letter", () => {
    expect(JSON.stringify(groupsWithCap)).toBe(
      '{"technique":"group-count","actions":[{"kind":"place","cell":{"row":2,"col":3},"hand":0}],' +
        '"reason":{"kind":"group-count","line":{"col":3},"hand":1,"cells":[{"row":3,"col":3},' +
        '{"row":7,"col":3}],"pairs":[{"row":0,"col":3,"dir":"down"}],"capped":[{"cells":' +
        '[{"row":5,"col":3},{"row":6,"col":3}],"cap":{"row":4,"col":3}}],"triples":[]}}',
    );
    expect(JSON.stringify(groupsWithTriple)).toBe(
      '{"technique":"group-count","actions":[{"kind":"place","cell":{"row":1,"col":7},"hand":0}],' +
        '"reason":{"kind":"group-count","line":{"row":1},"hand":1,"cells":[{"row":1,"col":0},' +
        '{"row":1,"col":3}],"pairs":[{"row":1,"col":1,"dir":"right"}],"capped":[],"triples":' +
        '[[{"row":1,"col":4},{"row":1,"col":5},{"row":1,"col":6}]]}}',
    );
  });

  test("is accepted with its lists in any order", () => {
    expect(onEight(cappedBoard, reordered(groupsWithCap))).not.toThrow();
    expect(onEight(tripleBoard, reordered(groupsWithTriple))).not.toThrow();
    expect(onEight(tripleBoard, reordered(groupsWithSharedCap))).not.toThrow();
  });

  test("is accepted with groups that the walks of the engine do not build", () => {
    // The triple one cell further on: the fourth paper is in columns 6 to 8, so column 5 is rock.
    const shifted = groupCount(groupsWithTriple, (reason) => {
      reason.triples = [[at(1, 5), at(1, 6), at(1, 7)]];
    });
    expect(onEight(tripleBoard, { ...shifted, actions: [place(1, 4, R)] })).not.toThrow();
    // A pair whose cap is the cell after it and not the cell before it.
    const board = parseGrid(`
      ........ / ........ / ........ / ...P.... /
      ...P.... / ........ / ........ / ...R....
    `);
    const cappedBehind: Step = {
      technique: "group-count",
      actions: [place(2, 3, R)],
      reason: {
        kind: "group-count",
        line: { col: 3 },
        hand: P,
        cells: [at(3, 3), at(4, 3)],
        pairs: [down(0, 3)],
        capped: [{ cells: [at(5, 3), at(6, 3)], cap: at(7, 3) }],
        triples: [],
      },
    };
    expect(onEight(board, cappedBehind)).not.toThrow();
  });

  test("is refused with a cell too many or too few among the cells that hold the hand", () => {
    const message = "the counted cells are not the cells that hold the hand";
    const tooMany = groupCount(groupsWithCap, (reason) => reason.cells.push(at(4, 3)));
    expect(onEight(cappedBoard, tooMany)).toThrow(message);
    const tooFew = groupCount(groupsWithCap, (reason) => reason.cells.pop());
    expect(onEight(cappedBoard, tooFew)).toThrow(message);
  });

  test("is refused with an x pair that carries no x or has a filled end", () => {
    const unsigned = groupCount(groupsWithCap, (reason) => (reason.pairs = [down(1, 3)]));
    expect(onEight(cappedBoard, unsigned)).toThrow("a pair does not carry the stated sign");
    // Row 2 of the example with rock in the first cell of its x pair.
    const board = parseGrid(`
      ........ / PR.P.... / ........ / ........ /
      ........ / ........ / ........ / ........
    `);
    expect(onEight(board, groupsWithTriple)).toThrow("a pair is not empty");
  });

  test("is refused with a cap that holds the wrong hand, is empty or is not next to its pair", () => {
    const wrongHand = groupCount(groupsWithCap, (reason) => {
      reason.capped = [{ cells: [at(5, 3), at(6, 3)], cap: at(7, 3) }];
    });
    expect(onEight(cappedBoard, wrongHand)).toThrow("a cap does not hold the other hand");
    const empty = groupCount(groupsWithCap, (reason) => {
      reason.pairs = [];
      reason.capped = [{ cells: [at(1, 3), at(2, 3)], cap: at(0, 3) }];
    });
    expect(onEight(cappedBoard, empty)).toThrow("a cap is empty");
    const apart = groupCount(groupsWithCap, (reason) => {
      reason.capped = [{ cells: [at(5, 3), at(6, 3)], cap: at(3, 3) }];
    });
    expect(onEight(cappedBoard, apart)).toThrow("a cap is not next to its pair");
    const across = groupCount(groupsWithCap, (reason) => {
      reason.capped = [{ cells: [at(5, 3), at(6, 3)], cap: at(5, 4) }];
    });
    expect(onEight(cappedBoard, across)).toThrow("the cell 5,4 is not in the line");
  });

  test("is refused with a capped pair that is not two adjacent empty cells", () => {
    const apart = groupCount(groupsWithCap, (reason) => {
      reason.capped = [{ cells: [at(5, 3), at(2, 3)], cap: at(4, 3) }];
    });
    expect(onEight(cappedBoard, apart)).toThrow("the cells of a capped pair are not adjacent");
    const filled = groupCount(groupsWithSharedCap, (reason) => {
      reason.capped = [{ cells: [at(4, 2), at(4, 3)], cap: at(4, 4) }];
    });
    expect(onEight(tripleBoard, filled)).toThrow("a capped pair is not empty");
  });

  test("is refused with groups that overlap", () => {
    const triples = groupCount(groupsWithTriple, (reason) => {
      reason.triples.push([at(1, 5), at(1, 6), at(1, 7)]);
    });
    expect(onEight(tripleBoard, triples)).toThrow("two groups of cells overlap");
    const pairAndTriple = groupCount(groupsWithCap, (reason) => {
      reason.triples.push([at(0, 3), at(1, 3), at(2, 3)]);
    });
    expect(onEight(cappedBoard, pairAndTriple)).toThrow("two groups of cells overlap");
    const twice = groupCount(groupsWithSharedCap, (reason) => {
      const [first] = reason.capped;
      if (first !== undefined) reason.capped.push(structuredClone(first));
    });
    expect(onEight(tripleBoard, twice)).toThrow("two groups of cells overlap");
  });

  test("is refused with a triple that has a filled cell or is not three cells in a row", () => {
    const filled = groupCount(groupsWithTriple, (reason) => {
      reason.triples = [[at(1, 3), at(1, 4), at(1, 5)]];
    });
    expect(onEight(tripleBoard, filled)).toThrow("a triple is not empty");
    const apart = groupCount(groupsWithTriple, (reason) => {
      reason.triples = [[at(1, 4), at(1, 5), at(1, 7)]];
    });
    expect(onEight(tripleBoard, apart)).toThrow("a triple is not three cells in a row");
  });

  test("is refused without a capped pair and without a triple", () => {
    const pairsOnly = groupCount(groupsWithTriple, (reason) => (reason.triples = []));
    expect(onEight(tripleBoard, pairsOnly)).toThrow("there is no capped pair and no triple");
  });

  test("is refused when the cells and the groups do not make the quota", () => {
    const short = groupCount(groupsWithTriple, (reason) => (reason.pairs = []));
    expect(onEight(tripleBoard, short)).toThrow("the groups do not use up the quota");
    const one = groupCount(groupsWithSharedCap, (reason) => reason.capped.pop());
    expect(onEight(tripleBoard, one)).toThrow("the groups do not use up the quota");
  });

  test("is refused with a missing, a surplus or a wrong action", () => {
    const message = "the actions are not what follows";
    expect(onEight(tripleBoard, { ...groupsWithTriple, actions: [] })).toThrow(message);
    expect(
      onEight(tripleBoard, {
        ...groupsWithTriple,
        actions: [place(1, 4, R), ...groupsWithTriple.actions],
      }),
    ).toThrow(message);
    expect(onEight(tripleBoard, { ...groupsWithTriple, actions: [place(1, 7, P)] })).toThrow(
      message,
    );
  });

  test("belongs to its own technique", () => {
    expect(onEight(cappedBoard, { ...groupsWithCap, technique: "cross-pair-count" })).toThrow(
      "the technique cross-pair-count does not give a group-count reason",
    );
  });
});

/**
 * A board for a chain. Paper in the first cell of column 1 is one of two:
 * the = pair at the foot of the column cannot take the other one, the two =
 * signs to the right pass its rock on, and column 2 then holds three rock.
 */
const chainBoard = parsePuzzle(`
  +-------------+
  | . . . . . . |
  |             |
  | R . . . . . |
  |             |
  | . . . . . . |
  |             |
  | . R . . . . |
  |             |
  | .=. . . . . |
  | =           |
  | .=. . . . . |
  +-------------+
`);

const pairOfTheChain: LastPair = {
  kind: "last-pair",
  line: { col: 0 },
  edge: down(4, 0),
  hand: P,
  cells: [at(0, 0)],
  witness: { kind: "triple", cells: [at(1, 0), at(2, 0), at(3, 0)], hand: R },
};

const passedOn = (row: number): Implication => ({
  round: 2,
  action: place(row, 1, R),
  reason: { kind: "sign", edge: right(row, 0), sign: "same", from: at(row, 0), hand: R },
});

const chain: Step = {
  technique: "what-if-short",
  actions: [place(0, 0, R)],
  reason: {
    kind: "what-if",
    cell: at(0, 0),
    assumed: P,
    chain: [
      { round: 1, action: place(4, 0, R), reason: pairOfTheChain },
      { round: 1, action: place(5, 0, R), reason: pairOfTheChain },
      passedOn(4),
      passedOn(5),
    ],
    contradiction: {
      kind: "rule",
      violation: { kind: "triple", line: { col: 1 }, start: 3, hand: R },
    },
  },
};

/** A copy of the chain with other implications. */
function chained(change: (implications: Implication[]) => Implication[]): Step {
  const copy = structuredClone(chain);
  if (copy.reason.kind !== "what-if") throw new Error("not a what-if");
  copy.reason.chain = change(copy.reason.chain);
  return copy;
}

const onChainBoard = (step: Step) => () => {
  verifyStep(chainBoard, chainBoard.givens, step);
};

describe("a chain with a last-pair", () => {
  test("is accepted: the pair is read on the board with the assumed hand alone", () => {
    expect(onChainBoard(chain)).not.toThrow();
  });

  test("has three deductions, one of which gives two cells", () => {
    if (chain.reason.kind !== "what-if") throw new Error("not a what-if");
    const deductions = deductionsOf(chain.reason.chain);
    expect(deductions.map((implications) => implications.length)).toEqual([2, 1, 1]);
    expect(deductions.map(([first]) => first.reason.kind)).toEqual(["last-pair", "sign", "sign"]);
  });

  test("is refused when the pair is not what the board with the assumed hand shows", () => {
    // With the assumed paper in another column, column 1 holds none and needs three more.
    const elsewhere = structuredClone(chain);
    if (elsewhere.reason.kind !== "what-if") throw new Error("not a what-if");
    elsewhere.reason.cell = at(0, 5);
    expect(onChainBoard(elsewhere)).toThrow(
      "the counted cells are not the cells that hold the hand",
    );
  });

  test("is refused when a move rests on a hand of its own round", () => {
    const early = chained((implications) => implications.map((item) => ({ ...item, round: 1 })));
    expect(onChainBoard(early)).toThrow("the placed end does not hold the hand");
  });

  test("is refused when the witness of the pair is no flaw of its completion", () => {
    const other = chained((implications) =>
      implications.map((item) =>
        item.reason.kind === "last-pair"
          ? { ...item, reason: { ...item.reason, witness: { kind: "sign", edge: down(4, 0) } } }
          : item,
      ),
    );
    expect(onChainBoard(other)).toThrow("the witness is no flaw of the completion");
  });

  test.each<[string, Reason]>([
    [
      "a what-if chain uses a group count",
      {
        kind: "group-count",
        line: { col: 0 },
        hand: P,
        cells: [],
        pairs: [],
        capped: [],
        triples: [],
      },
    ],
    [
      "a what-if chain uses a balanced block",
      { kind: "balanced-block", line: { col: 0 }, blocks: [], pairs: [], hand: P, cells: [] },
    ],
    [
      "a what-if chain uses a line enumeration",
      { kind: "line-enumeration", line: { col: 0 }, total: 0, completions: [] },
    ],
  ])("is refused with a reason that no chain follows: %s", (message, reason) => {
    const step = chained(([first, ...rest]) =>
      first === undefined ? rest : [{ ...first, reason }, ...rest],
    );
    expect(onChainBoard(step)).toThrow(message);
  });

  test("is refused with a what-if inside it", () => {
    const step = chained(([first, ...rest]) =>
      first === undefined ? rest : [{ ...first, reason: structuredClone(chain.reason) }, ...rest],
    );
    expect(onChainBoard(step)).toThrow("a what-if chain uses a what-if");
  });
});

describe("deductionsOf", () => {
  const first = passedOn(4);
  const second = passedOn(5);

  test("gives no deduction for an empty chain", () => {
    expect(deductionsOf([])).toEqual([]);
  });

  test("joins the implications of one reason in one round, whatever the order of the keys", () => {
    const { witness, cells, hand, edge, line, kind } = pairOfTheChain;
    const sameReason: LastPair = { witness, cells, hand, edge, line, kind };
    const implications: Implication[] = [
      { round: 1, action: place(4, 0, R), reason: pairOfTheChain },
      { round: 1, action: place(5, 0, R), reason: sameReason },
    ];
    expect(deductionsOf(implications)).toEqual([implications]);
  });

  test("keeps one reason in two rounds apart", () => {
    const again = { ...first, round: 3 };
    expect(deductionsOf([first, again])).toEqual([[first], [again]]);
  });

  test("joins only implications that follow each other", () => {
    const pair: Implication = { round: 2, action: place(4, 0, R), reason: pairOfTheChain };
    const rest: Implication = { round: 2, action: place(5, 0, R), reason: pairOfTheChain };
    expect(deductionsOf([pair, first, rest, second])).toEqual([[pair], [first], [rest], [second]]);
  });
});

describe("verifyImplication", () => {
  const assumed = chainBoard.givens.map((row) => [...row]);
  const top = assumed[0];
  if (top === undefined) throw new Error("the board has no first row");
  top[0] = P;

  test("accepts each move of a last-pair on the board that the pair is read on", () => {
    for (const row of [4, 5]) {
      expect(() => {
        verifyImplication(chainBoard, assumed, {
          round: 1,
          action: place(row, 0, R),
          reason: pairOfTheChain,
        });
      }).not.toThrow();
    }
  });

  test("refuses a move of a last-pair into another cell or with the hand of the pair", () => {
    expect(() => {
      verifyImplication(chainBoard, assumed, {
        round: 1,
        action: place(2, 0, R),
        reason: pairOfTheChain,
      });
    }).toThrow("the last-pair of round 1 does not give its action");
    expect(() => {
      verifyImplication(chainBoard, assumed, {
        round: 1,
        action: place(4, 0, P),
        reason: pairOfTheChain,
      });
    }).toThrow("the last-pair of round 1 does not give its action");
  });

  test("refuses a group count, which no chain follows", () => {
    if (groupsWithCap.reason.kind !== "group-count") throw new Error("not a group-count");
    expect(() => {
      verifyImplication(eight, cappedBoard, {
        round: 1,
        action: place(2, 3, R),
        reason: groupsWithCap.reason,
      });
    }).toThrow("a what-if chain uses a group count");
  });
});

describe("a cross-pair-count", () => {
  test("is refused without a pair, although its count holds", () => {
    // A row with its three rock: the full count gives this step, not the count of pairs.
    const full = parseGrid("...... / ...... / ...... / ...... / RR.R.. / ......");
    const step: Step = {
      technique: "cross-pair-count",
      actions: [place(4, 2, P), place(4, 4, P), place(4, 5, P)],
      reason: {
        kind: "cross-pair-count",
        line: { row: 4 },
        pairs: [],
        hand: R,
        cells: [at(4, 0), at(4, 1), at(4, 3)],
      },
    };
    expect(() => {
      verifyStep(chainBoard, full, step);
    }).toThrow("there is no pair");
    const asFullCount: Step = {
      technique: "quota-full",
      actions: step.actions,
      reason: {
        kind: "quota-full",
        line: { row: 4 },
        hand: R,
        cells: [at(4, 0), at(4, 1), at(4, 3)],
      },
    };
    expect(() => {
      verifyStep(chainBoard, full, asFullCount);
    }).not.toThrow();
  });
});

describe("a line-enumeration", () => {
  // Rows 1 and 2 of the board hold two rocks in the middle. The cells beside
  // them take paper, and so each half has two ways left. The rock at the
  // end of row 2 settles one of the halves.
  const board = parsePuzzle(`
    +-----------------+
    | . . . R R . . . |
    |                 |
    | . . . R R . . R |
    |                 |
    | . . . . . . . . |
    |                 |
    | . . . . . . . . |
    |                 |
    | . . . . . . . . |
    |                 |
    | . . . . . . . . |
    |                 |
    | . . . . . . . . |
    |                 |
    | . . . . . . . . |
    +-----------------+
  `);
  const enumeration = (row: number, placed: Action[], completions: Hand[][]): Step => ({
    technique: "line-enumeration",
    actions: placed,
    reason: { kind: "line-enumeration", line: { row }, total: completions.length, completions },
  });

  test("is accepted with every completion of its line", () => {
    const two = enumeration(
      1,
      [place(1, 2, P), place(1, 5, P), place(1, 6, P)],
      [
        [R, P, P, R, R, P, P, R],
        [P, R, P, R, R, P, P, R],
      ],
    );
    expect(() => {
      verifyStep(board, board.givens, two);
    }).not.toThrow();
  });

  test("is refused with four completions, although they are all and agree in two cells", () => {
    const four = enumeration(
      0,
      [place(0, 2, P), place(0, 5, P)],
      [
        [R, P, P, R, R, P, R, P],
        [R, P, P, R, R, P, P, R],
        [P, R, P, R, R, P, R, P],
        [P, R, P, R, R, P, P, R],
      ],
    );
    expect(() => {
      verifyStep(board, board.givens, four);
    }).toThrow("the line has too many completions for an enumeration");
  });
});
