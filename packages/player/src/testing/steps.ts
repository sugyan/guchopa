import type {
  Action,
  Cell,
  Edge,
  Hand,
  Implication,
  Puzzle,
  Reason,
  Step,
} from "../engine/types.js";
import { fixtures, type Fixture } from "./fixtures.js";
import { parseGrid } from "./text.js";

/**
 * A hint step on a state of a fixture puzzle, written by hand. The samples
 * cover every kind of reason the engine can give, so that hints can be
 * tested and looked at without a solver. A sample is a valid step for its
 * board; it is not always the step a solver would name first there. One
 * sample has a chain of more than twelve moves, because the chain of a hint
 * has no greatest length. The chain of a what-if sample ends in the one
 * contradiction it names: the assumption alone breaks no rule, and nothing
 * else is broken at the end.
 *
 * The samples of a `last-pair` and of a `group-count`, and the what-if with
 * a `last-pair` in its chain, are built by hand as well and say so: they are
 * no answers of an engine. Three of them are the examples of the engine
 * contract, to the letter.
 */
export interface SampleStep {
  /** A short name for test titles and demo menus. */
  name: string;
  fixture: Fixture;
  /** The board the step is stated on: the givens of the fixture and correct entries. */
  cells: (Hand | null)[][];
  step: Step;
}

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
const implies = (round: number, action: Action, reason: Reason): Implication => ({
  round,
  action,
  reason,
});

/** Two papers side by side in a row: both neighbours are rock. On the first board of the puzzle. */
const pair: SampleStep = {
  name: "pair",
  fixture: fixtures.easy6,
  cells: parseGrid("...... / .R.... / ...PP. / ...... / .R...P / P....."),
  step: {
    technique: "pair",
    actions: [place(2, 2, R), place(2, 5, R)],
    reason: { kind: "pair", line: { row: 2 }, cells: [at(2, 3), at(2, 4)], hand: P },
  },
};

/** An empty cell between two papers of a column. */
const sandwich: SampleStep = {
  name: "sandwich",
  fixture: fixtures.medium6,
  cells: parseGrid("PRRP.. / .P.... / .P...P / .RP..R / .P.... / RRPPR."),
  step: {
    technique: "sandwich",
    actions: [place(4, 2, R)],
    reason: { kind: "sandwich", line: { col: 2 }, cells: [at(3, 2), at(5, 2)], hand: P },
  },
};

/** An x sign in a column whose lower end is known. On the first board of the puzzle. */
const sign: SampleStep = {
  name: "sign",
  fixture: fixtures.medium6,
  cells: parseGrid("..R... / ...... / ...... / .....R / .P.... / R..P.."),
  step: {
    technique: "sign",
    actions: [place(3, 1, R)],
    reason: { kind: "sign", edge: down(3, 1), sign: "differ", from: at(4, 1), hand: P },
  },
};

/** An = sign in a row whose right end is known. */
const signSame: SampleStep = {
  name: "sign, same",
  fixture: fixtures.easy6,
  cells: parseGrid("..PR.. / PRRP.. / ..RPPR / ..PR.. / .R...P / P....."),
  step: {
    technique: "sign",
    actions: [place(3, 1, P)],
    reason: { kind: "sign", edge: right(3, 1), sign: "same", from: at(3, 2), hand: P },
  },
};

/** A row of the smallest board that holds both of its rocks. */
const quotaFull: SampleStep = {
  name: "quota-full",
  fixture: fixtures.easy4,
  cells: parseGrid("RRP. / PR.. / RP.. / P..."),
  step: {
    technique: "quota-full",
    actions: [place(0, 3, P)],
    reason: { kind: "quota-full", line: { row: 0 }, hand: R, cells: [at(0, 0), at(0, 1)] },
  },
};

/** An empty = pair in a column, right above a rock. */
const equalPairCapped: SampleStep = {
  name: "equal-pair-capped",
  fixture: fixtures.medium6,
  cells: parseGrid("..R... / ...... / .....P / .RP..R / .P.... / R..P.."),
  step: {
    technique: "equal-pair-capped",
    actions: [place(1, 1, P), place(2, 1, P)],
    reason: {
      kind: "equal-pair-capped",
      line: { col: 1 },
      edge: down(1, 1),
      cap: at(3, 1),
      hand: R,
    },
  },
};

/** An empty = pair in a column of an 8x8 board that has room for one more paper only. */
const equalPairQuota: SampleStep = {
  name: "equal-pair-quota",
  fixture: fixtures.easy8,
  cells: parseGrid(
    ".....RR. / .P...... / ......P. / ..PR.RP. / PP...... / ....P... / .R...... / .PP.P...",
  ),
  step: {
    technique: "equal-pair-quota",
    actions: [place(2, 1, R), place(3, 1, R)],
    reason: {
      kind: "equal-pair-quota",
      line: { col: 1 },
      edge: down(2, 1),
      hand: P,
      cells: [at(1, 1), at(4, 1), at(7, 1)],
    },
  },
};

/** An empty x pair in a row takes the last paper of the row. */
const crossPairCount: SampleStep = {
  name: "cross-pair-count",
  fixture: fixtures.medium6,
  cells: parseGrid("PRRP.. / .P.... / .P...P / .RP..R / .PR.P. / RRPPRP"),
  step: {
    technique: "cross-pair-count",
    actions: [place(2, 0, R), place(2, 4, R)],
    reason: {
      kind: "cross-pair-count",
      line: { row: 2 },
      pairs: [right(2, 2)],
      hand: P,
      cells: [at(2, 1), at(2, 5)],
    },
  },
};

/** The last paper of a column fits one cell only; both kinds of witness block the others. */
const lastOne: SampleStep = {
  name: "last-one",
  fixture: fixtures.medium6,
  cells: parseGrid("..R... / ...... / .P.... / .....R / .P.... / R..P.."),
  step: {
    technique: "last-one",
    actions: [place(0, 1, R), place(1, 1, P), place(3, 1, R), place(5, 1, R)],
    reason: {
      kind: "last-one",
      line: { col: 1 },
      hand: P,
      cells: [at(2, 1), at(4, 1)],
      blocked: [
        { cell: at(0, 1), witness: { kind: "sign", edge: down(1, 1) } },
        {
          cell: at(3, 1),
          witness: { kind: "triple", cells: [at(2, 1), at(3, 1), at(4, 1)], hand: P },
        },
        { cell: at(5, 1), witness: { kind: "sign", edge: down(1, 1) } },
      ],
      free: [at(1, 1)],
    },
  },
};

/** The last rock of a row is blocked in two cells and still has two cells to choose from. */
const lastOneOpen: SampleStep = {
  name: "last-one, open",
  fixture: fixtures.medium6,
  cells: parseGrid("..R... / ...... / ...... / .R...R / .P.... / R..P.."),
  step: {
    technique: "last-one",
    actions: [place(3, 0, P), place(3, 2, P)],
    reason: {
      kind: "last-one",
      line: { row: 3 },
      hand: R,
      cells: [at(3, 1), at(3, 5)],
      blocked: [
        {
          cell: at(3, 0),
          witness: { kind: "triple", cells: [at(3, 2), at(3, 3), at(3, 4)], hand: P },
        },
        { cell: at(3, 2), witness: { kind: "sign", edge: right(3, 1) } },
      ],
      free: [at(3, 3), at(3, 4)],
    },
  },
};

/**
 * A row that needs two more rocks and starts with an empty = pair: rock in
 * both would leave paper for the three cells after them. Built by hand; the
 * step is the example of the engine contract.
 */
const lastPair: SampleStep = {
  name: "last-pair",
  fixture: fixtures.lastPair6,
  cells: parseGrid("...P.. / .....R / ...... / .R.... / ....PR / ......"),
  step: {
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
  },
};

/**
 * A column that needs two more papers and ends with an empty = pair: paper
 * in both would leave rock for the three cells above them. Built by hand,
 * on the first board of the puzzle.
 */
const lastPairColumn: SampleStep = {
  name: "last-pair, column",
  fixture: fixtures.lastPair6,
  cells: parseGrid("...P.. / .....R / ...... / .R.... / ...... / ......"),
  step: {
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
  },
};

/**
 * A row that needs two more rocks, where rock in both cells of an empty =
 * pair breaks no three in a row: it leaves paper on both sides of an x sign.
 * Built by hand, on the first board of the puzzle.
 */
const lastPairSign: SampleStep = {
  name: "last-pair, sign",
  fixture: fixtures.lastPair6,
  cells: parseGrid("...P.. / .....R / ...... / .R.... / ...... / ......"),
  step: {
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
  },
};

/**
 * A column of an 8x8 board with two papers, an empty x pair and two empty
 * cells under a rock: each group needs a paper, which makes four. Built by
 * hand, on the first board of the puzzle; the step is an example of the
 * engine contract.
 */
const groupCount: SampleStep = {
  name: "group-count",
  fixture: fixtures.groupCount8,
  cells: parseGrid(
    "......R. / P....... / ..P....P / ..RP.... / P..R..P. / P.R...R. / ....R.R. / ...P....",
  ),
  step: {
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
  },
};

/**
 * A row of an 8x8 board with two papers, an empty x pair and four empty
 * cells in a row, of which the first three need a paper. Built by hand; the
 * step is an example of the engine contract.
 */
const groupCountTriple: SampleStep = {
  name: "group-count, triple",
  fixture: fixtures.groupCount8,
  cells: parseGrid(
    "......R. / P..P.... / ..P....P / ..RP.... / P..R..P. / P.R...R. / ....R.R. / ...P....",
  ),
  step: {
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
  },
};

/**
 * A row of an 8x8 board with two papers and a rock that has two empty cells
 * on either side: the rock caps both pairs. Built by hand, on the first
 * board of the puzzle.
 */
const groupCountSharedCap: SampleStep = {
  name: "group-count, shared cap",
  fixture: fixtures.groupCount8,
  cells: parseGrid(
    "......R. / P....... / ..P....P / ..RP.... / P..R..P. / P.R...R. / ....R.R. / ...P....",
  ),
  step: {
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
  },
};

/**
 * A row of a 10x10 board with three papers and four empty cells between two
 * rocks: two pairs side by side, each next to one of the rocks, with no sign
 * between them. A line of eight cells has no room for that and a cell to
 * fill. Built by hand; a solver finds the rock of the last cell sooner, by
 * the two papers next to it.
 */
const groupCountAdjacent: SampleStep = {
  name: "group-count, side by side",
  fixture: fixtures.easy10,
  cells: parseGrid(`
    PR....RPP. / ...R.....P / ..R....PRP / .R........ / ...R...R.. /
    .R....R..P / ...R..P.R. / ..PR...... / ...PP..... / ...RP.....
  `),
  step: {
    technique: "group-count",
    actions: [place(0, 9, R)],
    reason: {
      kind: "group-count",
      line: { row: 0 },
      hand: P,
      cells: [at(0, 0), at(0, 7), at(0, 8)],
      pairs: [],
      capped: [
        { cells: [at(0, 2), at(0, 3)], cap: at(0, 1) },
        { cells: [at(0, 4), at(0, 5)], cap: at(0, 6) },
      ],
      triples: [],
    },
  },
};

/** A block of four and an x pair in a column of a 10x10 board use up its papers. */
const balancedBlock: SampleStep = {
  name: "balanced-block",
  fixture: fixtures.easy10,
  cells: parseGrid(`
    .......PP. / ...R.....P / ..R....PRP / .R........ / ...R...R.. /
    .R....R..P / ...R..P.R. / ..PR...... / ...PP..... / ...RP.....
  `),
  step: {
    technique: "balanced-block",
    actions: [place(0, 4, R), place(1, 4, R)],
    reason: {
      kind: "balanced-block",
      line: { col: 4 },
      blocks: [down(3, 4)],
      pairs: [down(6, 4)],
      hand: P,
      cells: [at(8, 4), at(9, 4)],
    },
  },
};

/** A row of an 8x8 board with five completions that agree in three empty cells. */
const lineEnumeration: SampleStep = {
  name: "line-enumeration",
  fixture: fixtures.easy8,
  cells: parseGrid(
    ".....RR. / ........ / ......P. / ..PR.RP. / PP...... / ....P... / .R...... / ..P.P...",
  ),
  step: {
    technique: "line-enumeration",
    actions: [place(6, 0, P), place(6, 2, R), place(6, 3, P)],
    reason: {
      kind: "line-enumeration",
      line: { row: 6 },
      total: 5,
      completions: [
        [P, R, R, P, R, R, P, P],
        [P, R, R, P, R, P, R, P],
        [P, R, R, P, R, P, P, R],
        [P, R, R, P, P, R, R, P],
        [P, R, R, P, P, R, P, R],
      ],
    },
  },
};

/** A short chain that ends with two demands on one cell. */
const whatIfConflict: SampleStep = {
  name: "what-if, conflict",
  fixture: fixtures.medium6,
  cells: parseGrid("..R... / ...... / ...... / .R...R / .P.... / R..P.."),
  step: {
    technique: "what-if-short",
    actions: [place(1, 1, P)],
    reason: {
      kind: "what-if",
      cell: at(1, 1),
      assumed: R,
      chain: [
        implies(1, place(2, 1, P), {
          kind: "sandwich",
          line: { col: 1 },
          cells: [at(1, 1), at(3, 1)],
          hand: R,
        }),
        implies(1, place(2, 1, R), {
          kind: "sign",
          edge: down(1, 1),
          sign: "same",
          from: at(1, 1),
          hand: R,
        }),
      ],
      contradiction: { kind: "conflict", cell: at(2, 1) },
    },
  },
};

/** A short chain that ends with three papers in a row. */
const whatIfTriple: SampleStep = {
  name: "what-if, triple",
  fixture: fixtures.medium6,
  cells: parseGrid("..R... / ...... / ...... / .R...R / .P.... / R..P.."),
  step: {
    technique: "what-if-short",
    actions: [place(3, 0, P)],
    reason: {
      kind: "what-if",
      cell: at(3, 0),
      assumed: R,
      chain: [
        implies(1, place(3, 2, P), {
          kind: "pair",
          line: { row: 3 },
          cells: [at(3, 0), at(3, 1)],
          hand: R,
        }),
        ...[3, 4].map((col) =>
          implies(1, place(3, col, P), {
            kind: "quota-full",
            line: { row: 3 },
            hand: R,
            cells: [at(3, 0), at(3, 1), at(3, 5)],
          }),
        ),
      ],
      contradiction: {
        kind: "rule",
        violation: { kind: "triple", line: { row: 3 }, start: 2, hand: P },
      },
    },
  },
};

/** A short chain that ends with too many papers in a row; nothing else is broken there. */
const whatIfQuota: SampleStep = {
  name: "what-if, quota",
  fixture: fixtures.easy6,
  cells: parseGrid("...R.P / .R.... / ...PP. / ...... / .R...P / P....."),
  step: {
    technique: "what-if-short",
    actions: [place(0, 2, P)],
    reason: {
      kind: "what-if",
      cell: at(0, 2),
      assumed: R,
      chain: [
        ...[1, 4].map((col) =>
          implies(1, place(0, col, P), {
            kind: "pair",
            line: { row: 0 },
            cells: [at(0, 2), at(0, 3)],
            hand: R,
          }),
        ),
        implies(1, place(0, 0, P), {
          kind: "equal-pair-capped",
          line: { row: 0 },
          edge: right(0, 0),
          cap: at(0, 2),
          hand: R,
        }),
      ],
      contradiction: {
        kind: "rule",
        violation: { kind: "quota", line: { row: 0 }, hand: P, count: 4 },
      },
    },
  },
};

/** A short chain that ends with a broken x sign; nothing else is broken there. */
const whatIfSign: SampleStep = {
  name: "what-if, sign",
  fixture: fixtures.easy6,
  cells: parseGrid("...... / .R.... / ...PP. / ...... / .R...P / P.R..R"),
  step: {
    technique: "what-if-short",
    actions: [place(5, 1, P)],
    reason: {
      kind: "what-if",
      cell: at(5, 1),
      assumed: R,
      chain: [
        implies(1, place(5, 3, P), {
          kind: "pair",
          line: { row: 5 },
          cells: [at(5, 1), at(5, 2)],
          hand: R,
        }),
        implies(1, place(5, 4, P), {
          kind: "quota-full",
          line: { row: 5 },
          hand: R,
          cells: [at(5, 1), at(5, 2), at(5, 5)],
        }),
      ],
      contradiction: { kind: "rule", violation: { kind: "sign", edge: right(5, 3) } },
    },
  },
};

/**
 * A short chain of three deductions, the first of which is a `last-pair`
 * that fills two cells: with the assumed paper the first column needs two
 * more, and its = pair cannot take them. Built by hand.
 */
const whatIfLastPair: SampleStep = {
  name: "what-if, last pair",
  fixture: fixtures.lastPair6,
  cells: parseGrid("...P.. / R....R / ...... / .R.... / ...... / ......"),
  step: {
    technique: "what-if-short",
    actions: [place(0, 0, R)],
    reason: {
      kind: "what-if",
      cell: at(0, 0),
      assumed: P,
      chain: [
        ...[4, 5].map((row) =>
          implies(1, place(row, 0, R), {
            kind: "last-pair",
            line: { col: 0 },
            edge: down(4, 0),
            hand: P,
            cells: [at(0, 0)],
            witness: { kind: "triple", cells: [at(1, 0), at(2, 0), at(3, 0)], hand: R },
          }),
        ),
        ...[4, 5].map((row) =>
          implies(2, place(row, 1, R), {
            kind: "sign",
            edge: right(row, 0),
            sign: "same",
            from: at(row, 0),
            hand: R,
          }),
        ),
      ],
      contradiction: {
        kind: "rule",
        violation: { kind: "triple", line: { col: 1 }, start: 3, hand: R },
      },
    },
  },
};

/** A chain of five implications over two rounds. */
const whatIfLong: SampleStep = {
  name: "what-if, long",
  fixture: fixtures.easy6,
  cells: parseGrid("...... / .R..R. / ...PP. / R..... / .R...P / P.R..."),
  step: {
    technique: "what-if-long",
    actions: [place(3, 4, P)],
    reason: {
      kind: "what-if",
      cell: at(3, 4),
      assumed: R,
      chain: [
        ...[4, 5].map((row) =>
          implies(1, place(row, 4, P), {
            kind: "equal-pair-capped",
            line: { col: 4 },
            edge: down(4, 4),
            cap: at(3, 4),
            hand: R,
          }),
        ),
        implies(1, place(3, 3, R), {
          kind: "last-one",
          line: { row: 3 },
          hand: R,
          cells: [at(3, 0), at(3, 4)],
          blocked: [
            { cell: at(3, 1), witness: { kind: "sign", edge: right(3, 1) } },
            { cell: at(3, 2), witness: { kind: "sign", edge: right(3, 1) } },
            {
              cell: at(3, 5),
              witness: { kind: "triple", cells: [at(3, 1), at(3, 2), at(3, 3)], hand: P },
            },
          ],
          free: [at(3, 3)],
        }),
        implies(2, place(4, 3, R), {
          kind: "pair",
          line: { row: 4 },
          cells: [at(4, 4), at(4, 5)],
          hand: P,
        }),
        implies(2, place(5, 3, R), {
          kind: "sign",
          edge: right(5, 3),
          sign: "differ",
          from: at(5, 4),
          hand: P,
        }),
      ],
      contradiction: {
        kind: "rule",
        violation: { kind: "triple", line: { col: 3 }, start: 3, hand: R },
      },
    },
  },
};

/**
 * A chain whose last move rests on a row that cannot be completed: no empty
 * cell can take the last paper of the first row. The move fills one of the
 * blocked cells, and two cells of that row are filled in the same round.
 * Its first round fills a blocked cell of a row whose last paper still has
 * two cells to go to. An engine gives this step on this board.
 */
const whatIfNoRoom: SampleStep = {
  name: "what-if, no cell for the last one",
  fixture: fixtures.master6,
  cells: parseGrid("...... / ..P..R / ...... / ...... / P..... / ......"),
  step: {
    technique: "what-if-long",
    actions: [place(4, 5, R)],
    reason: {
      kind: "what-if",
      cell: at(4, 5),
      assumed: P,
      chain: [
        implies(1, place(5, 5, R), {
          kind: "sign",
          edge: down(4, 5),
          sign: "differ",
          from: at(4, 5),
          hand: P,
        }),
        implies(1, place(4, 4, R), {
          kind: "last-one",
          line: { row: 4 },
          hand: P,
          cells: [at(4, 0), at(4, 5)],
          blocked: [
            {
              cell: at(4, 1),
              witness: { kind: "triple", cells: [at(4, 2), at(4, 3), at(4, 4)], hand: R },
            },
            {
              cell: at(4, 4),
              witness: { kind: "triple", cells: [at(4, 1), at(4, 2), at(4, 3)], hand: R },
            },
          ],
          free: [at(4, 2), at(4, 3)],
        }),
        implies(2, place(5, 4, R), {
          kind: "sign",
          edge: down(4, 4),
          sign: "same",
          from: at(4, 4),
          hand: R,
        }),
        implies(2, place(0, 5, P), {
          kind: "last-one",
          line: { col: 5 },
          hand: R,
          cells: [at(1, 5), at(5, 5)],
          blocked: [
            {
              cell: at(0, 5),
              witness: { kind: "triple", cells: [at(2, 5), at(3, 5), at(4, 5)], hand: P },
            },
          ],
          free: [at(2, 5), at(3, 5)],
        }),
        implies(3, place(0, 4, P), {
          kind: "cross-pair-count",
          line: { col: 4 },
          pairs: [down(2, 4)],
          hand: R,
          cells: [at(4, 4), at(5, 4)],
        }),
        implies(4, place(0, 1, R), {
          kind: "equal-pair-quota",
          line: { row: 0 },
          edge: right(0, 1),
          hand: P,
          cells: [at(0, 4), at(0, 5)],
        }),
        implies(4, place(0, 2, R), {
          kind: "equal-pair-quota",
          line: { row: 0 },
          edge: right(0, 1),
          hand: P,
          cells: [at(0, 4), at(0, 5)],
        }),
        implies(4, place(0, 0, R), {
          kind: "last-one",
          line: { row: 0 },
          hand: P,
          cells: [at(0, 4), at(0, 5)],
          blocked: [
            {
              cell: at(0, 0),
              witness: { kind: "triple", cells: [at(0, 1), at(0, 2), at(0, 3)], hand: R },
            },
            { cell: at(0, 1), witness: { kind: "sign", edge: right(0, 1) } },
            { cell: at(0, 2), witness: { kind: "sign", edge: right(0, 1) } },
            {
              cell: at(0, 3),
              witness: { kind: "triple", cells: [at(0, 0), at(0, 1), at(0, 2)], hand: R },
            },
          ],
          free: [],
        }),
      ],
      contradiction: {
        kind: "rule",
        violation: { kind: "triple", line: { row: 0 }, start: 0, hand: R },
      },
    },
  },
};

/**
 * A chain of fourteen implications over seven rounds, which is longer than
 * the twelve that a rating follows. An engine gives this step on this board:
 * the puzzle is rated without it, and one right entry of a player, the paper
 * in the third row, leaves no shorter way on.
 */
const whatIfBeyond: SampleStep = {
  name: "what-if, beyond twelve",
  fixture: fixtures.master6,
  cells: parseGrid("...... / ..P..R / .....P / ...... / ...... / ......"),
  step: {
    technique: "what-if-long",
    actions: [place(4, 4, R)],
    reason: {
      kind: "what-if",
      cell: at(4, 4),
      assumed: P,
      chain: [
        implies(1, place(5, 4, P), {
          kind: "sign",
          edge: down(4, 4),
          sign: "same",
          from: at(4, 4),
          hand: P,
        }),
        implies(2, place(5, 3, R), {
          kind: "sign",
          edge: right(5, 3),
          sign: "differ",
          from: at(5, 4),
          hand: P,
        }),
        implies(2, place(1, 4, R), {
          kind: "cross-pair-count",
          line: { col: 4 },
          pairs: [down(2, 4)],
          hand: P,
          cells: [at(4, 4), at(5, 4)],
        }),
        implies(2, place(2, 4, P), {
          kind: "last-one",
          line: { col: 4 },
          hand: P,
          cells: [at(4, 4), at(5, 4)],
          blocked: [
            {
              cell: at(0, 4),
              witness: { kind: "triple", cells: [at(1, 4), at(2, 4), at(3, 4)], hand: R },
            },
            { cell: at(1, 4), witness: { kind: "sign", edge: down(2, 4) } },
            {
              cell: at(3, 4),
              witness: { kind: "triple", cells: [at(0, 4), at(1, 4), at(2, 4)], hand: R },
            },
          ],
          free: [at(2, 4)],
        }),
        implies(3, place(2, 3, R), {
          kind: "pair",
          line: { row: 2 },
          cells: [at(2, 4), at(2, 5)],
          hand: P,
        }),
        implies(3, place(1, 1, R), {
          kind: "last-one",
          line: { row: 1 },
          hand: R,
          cells: [at(1, 4), at(1, 5)],
          blocked: [
            {
              cell: at(1, 0),
              witness: { kind: "triple", cells: [at(1, 1), at(1, 2), at(1, 3)], hand: P },
            },
            {
              cell: at(1, 3),
              witness: { kind: "triple", cells: [at(1, 0), at(1, 1), at(1, 2)], hand: P },
            },
          ],
          free: [at(1, 1)],
        }),
        implies(4, place(0, 1, P), {
          kind: "sign",
          edge: down(0, 1),
          sign: "differ",
          from: at(1, 1),
          hand: R,
        }),
        implies(4, place(2, 1, P), {
          kind: "sign",
          edge: down(1, 1),
          sign: "differ",
          from: at(1, 1),
          hand: R,
        }),
        implies(5, place(0, 2, P), {
          kind: "sign",
          edge: right(0, 1),
          sign: "same",
          from: at(0, 1),
          hand: P,
        }),
        implies(5, place(2, 2, R), {
          kind: "quota-full",
          line: { row: 2 },
          hand: P,
          cells: [at(2, 1), at(2, 4), at(2, 5)],
        }),
        implies(6, place(0, 3, R), {
          kind: "pair",
          line: { row: 0 },
          cells: [at(0, 1), at(0, 2)],
          hand: P,
        }),
        implies(6, place(4, 2, P), {
          kind: "last-one",
          line: { col: 2 },
          hand: P,
          cells: [at(0, 2), at(1, 2)],
          blocked: [
            { cell: at(3, 2), witness: { kind: "sign", edge: down(4, 2) } },
            {
              cell: at(5, 2),
              witness: { kind: "triple", cells: [at(2, 2), at(3, 2), at(4, 2)], hand: R },
            },
          ],
          free: [at(4, 2)],
        }),
        implies(7, place(4, 3, R), {
          kind: "sandwich",
          line: { row: 4 },
          cells: [at(4, 2), at(4, 4)],
          hand: P,
        }),
        implies(7, place(4, 3, P), {
          kind: "quota-full",
          line: { col: 3 },
          hand: R,
          cells: [at(0, 3), at(2, 3), at(5, 3)],
        }),
      ],
      contradiction: { kind: "conflict", cell: at(4, 3) },
    },
  },
};

/** The sample steps by name: at least one for every kind of reason, witness and contradiction. */
export const sampleSteps = {
  pair,
  sandwich,
  sign,
  signSame,
  quotaFull,
  equalPairCapped,
  equalPairQuota,
  crossPairCount,
  lastOne,
  lastOneOpen,
  lastPair,
  lastPairColumn,
  lastPairSign,
  groupCount,
  groupCountTriple,
  groupCountSharedCap,
  groupCountAdjacent,
  balancedBlock,
  lineEnumeration,
  whatIfConflict,
  whatIfTriple,
  whatIfQuota,
  whatIfSign,
  whatIfLastPair,
  whatIfLong,
  whatIfNoRoom,
  whatIfBeyond,
};

/** The sample steps as a list, cheapest technique first. */
export const allSampleSteps: readonly SampleStep[] = Object.values(sampleSteps);

/**
 * The puzzle that starts on the board of a sample: the fixture with the
 * entries of the sample as further givens. It has the solution of the
 * fixture and no other, because it only adds clues.
 */
export function samplePuzzle(sample: SampleStep): Puzzle {
  return { ...sample.fixture.puzzle, givens: sample.cells.map((row) => [...row]) };
}
