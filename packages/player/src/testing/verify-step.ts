import type {
  Action,
  Board,
  Cell,
  Edge,
  Hand,
  Implication,
  Line,
  Puzzle,
  Reason,
  Sign,
  Step,
  TwoHandTechnique,
} from "../engine/types.js";
import { sameValue } from "../engine/equal.js";
import { cellKey, edgeEnds, handAt, lineCells, sameCell, type Grid } from "../state/geometry.js";
import { quota, signAt, violations } from "../state/rules.js";
import { verifyThreeHandImplication, verifyThreeHandStep } from "./verify-three-hands.js";

/** The reason kind that every technique of the two-hand game gives. */
const REASON_KINDS: Record<TwoHandTechnique, Reason["kind"]> = {
  pair: "pair",
  sandwich: "sandwich",
  sign: "sign",
  "quota-full": "quota-full",
  "equal-pair-capped": "equal-pair-capped",
  "equal-pair-quota": "equal-pair-quota",
  "cross-pair-count": "cross-pair-count",
  "last-one": "last-one",
  "last-pair": "last-pair",
  "group-count": "group-count",
  "balanced-block": "balanced-block",
  "line-enumeration": "line-enumeration",
  "what-if-short": "what-if",
  "what-if-long": "what-if",
};

/** The largest number of completions a line enumeration may list; a line with more is left to a what-if. */
const MAX_COMPLETIONS = 3;

function demand(condition: boolean, message: string): asserts condition {
  if (!condition) throw new Error(`hint step: ${message}`);
}

function other(hand: Hand): Hand {
  return hand === 0 ? 1 : 0;
}

/** A row or column as a reason sees it: its cells, their hands and the signs between them. */
interface LineView {
  line: Line;
  cells: Cell[];
  hands: (Hand | null)[];
  /** `signs[i]` joins the positions `i` and `i + 1`. */
  signs: (Sign | null)[];
  /** How often each hand occurs in a full line. */
  half: number;
}

function viewOf(puzzle: Puzzle, grid: Grid, line: Line): LineView {
  const index = "row" in line ? line.row : line.col;
  demand(Number.isInteger(index) && index >= 0 && index < puzzle.size, "the line is off the board");
  const cells = lineCells(line, puzzle.size);
  const dir = "row" in line ? "right" : "down";
  return {
    line,
    cells,
    hands: cells.map((cell) => handAt(grid, cell)),
    signs: cells.slice(0, -1).map((cell) => signAt(puzzle, { ...cell, dir })),
    half: quota(puzzle.rules, puzzle.size),
  };
}

/** The position of a cell in the line. */
function positionOf(view: LineView, cell: Cell): number {
  const position = view.cells.findIndex((item) => sameCell(item, cell));
  demand(position !== -1, `the cell ${cellKey(cell)} is not in the line`);
  return position;
}

/** The position of the first end of an edge that lies in the line. */
function slotOf(view: LineView, edge: Edge): number {
  demand(edge.dir === ("row" in view.line ? "right" : "down"), "an edge does not lie in the line");
  const slot = positionOf(view, edge);
  demand(slot + 1 < view.cells.length, "an edge leaves the board");
  return slot;
}

function emptyPositions(view: LineView): number[] {
  return view.hands.flatMap((hand, position) => (hand === null ? [position] : []));
}

/** Placements of one hand into the empty cells among the given positions, in line order. */
function fill(view: LineView, positions: readonly number[], hand: Hand): Action[] {
  return [...positions]
    .sort((a, b) => a - b)
    .flatMap((position): Action[] => {
      const cell = view.cells[position];
      return cell !== undefined && view.hands[position] === null
        ? [{ kind: "place", cell, hand }]
        : [];
    });
}

/** The positions of two cells of the line, the earlier one first. */
function positionsOf(view: LineView, cells: readonly [Cell, Cell]): [number, number] {
  const first = positionOf(view, cells[0]);
  const second = positionOf(view, cells[1]);
  return first < second ? [first, second] : [second, first];
}

/**
 * Checks that `cells` are exactly the cells of the line that hold `hand`, in
 * any order, and counts them.
 */
function counted(view: LineView, hand: Hand, cells: readonly Cell[]): number {
  const holding = view.cells.filter((_, position) => view.hands[position] === hand);
  demand(
    cells.length === holding.length &&
      holding.every((cell) => cells.some((item) => sameCell(item, cell))),
    "the counted cells are not the cells that hold the hand",
  );
  return holding.length;
}

/** Checks an edge whose two ends are empty and carry the wanted sign; returns its slot. */
function emptyPair(view: LineView, edge: Edge, sign: Sign): number {
  const slot = slotOf(view, edge);
  demand(view.signs[slot] === sign, "a pair does not carry the stated sign");
  demand(view.hands[slot] === null && view.hands[slot + 1] === null, "a pair is not empty");
  return slot;
}

/** Marks positions as used by a group and checks that no other group uses them. */
function claim(used: Set<number>, positions: readonly number[]): void {
  for (const position of positions) {
    demand(!used.has(position), "two groups of cells overlap");
    used.add(position);
  }
}

/** The position of the first of three cells that have to lie side by side in the line. */
function tripleStart(view: LineView, cells: readonly Cell[], what: string): number {
  const [start, middle, end] = cells.map((cell) => positionOf(view, cell)).sort((a, b) => a - b);
  demand(
    cells.length === 3 && start !== undefined && middle === start + 1 && end === start + 2,
    `${what} is not three cells in a row`,
  );
  return start;
}

/**
 * What is wrong with a full line: the starts of its triples and the slots of
 * its broken signs, each in ascending order.
 */
function flaws(view: LineView, hands: readonly Hand[]): { triples: number[]; signs: number[] } {
  const triples: number[] = [];
  const signs: number[] = [];
  hands.forEach((hand, position) => {
    if (hand === hands[position + 1] && hand === hands[position + 2]) triples.push(position);
    const sign = view.signs[position];
    const next = hands[position + 1];
    if (sign != null && next !== undefined && (sign === "same") !== (hand === next)) {
      signs.push(position);
    }
  });
  return { triples, signs };
}

/** Every way to fill the line that keeps the placed cells and all rules inside the line. */
function completions(view: LineView): Hand[][] {
  const size = view.cells.length;
  const found: Hand[][] = [];
  for (let bits = 0; bits < 2 ** size; bits++) {
    const hands = Array.from(
      { length: size },
      (_, position): Hand => ((bits >> position) & 1) as Hand,
    );
    const fits = hands.every((hand, position) => (view.hands[position] ?? hand) === hand);
    const balanced = hands.filter((hand) => hand === 0).length === view.half;
    const { triples, signs } = flaws(view, hands);
    if (fits && balanced && triples.length === 0 && signs.length === 0) found.push(hands);
  }
  return found;
}

/**
 * Checks a reason against a board and returns the placements that follow
 * from it, in line order. `nested` is set for a reason inside a what-if
 * chain, where only the first nine kinds are allowed: the kinds down to
 * `last-pair`.
 */
function follows(puzzle: Puzzle, grid: Grid, reason: Reason, nested: boolean): Action[] {
  switch (reason.kind) {
    case "pair": {
      const view = viewOf(puzzle, grid, reason.line);
      const [first, second] = positionsOf(view, reason.cells);
      demand(second === first + 1, "the cells of a pair are not adjacent");
      demand(
        view.hands[first] === reason.hand && view.hands[second] === reason.hand,
        "the cells of a pair do not hold the hand",
      );
      return fill(view, [first - 1, second + 1], other(reason.hand));
    }
    case "sandwich": {
      const view = viewOf(puzzle, grid, reason.line);
      const [first, second] = positionsOf(view, reason.cells);
      demand(second === first + 2, "the cells of a sandwich are not one cell apart");
      demand(
        view.hands[first] === reason.hand && view.hands[second] === reason.hand,
        "the cells of a sandwich do not hold the hand",
      );
      demand(view.hands[first + 1] === null, "the middle of a sandwich is not empty");
      return fill(view, [first + 1], other(reason.hand));
    }
    case "sign": {
      const sign = signAt(puzzle, reason.edge);
      demand(sign === reason.sign, "the edge does not carry the stated sign");
      demand(sign === "same" || sign === "differ", "win signs belong to the three-hand game");
      const ends = edgeEnds(reason.edge);
      const to = ends.find((cell) => !sameCell(cell, reason.from));
      demand(
        to !== undefined && ends.some((cell) => sameCell(cell, reason.from)),
        "the placed end is not an end of the edge",
      );
      demand(handAt(grid, reason.from) === reason.hand, "the placed end does not hold the hand");
      demand(handAt(grid, to) === null, "the other end of the sign is not empty");
      return [
        { kind: "place", cell: to, hand: sign === "same" ? reason.hand : other(reason.hand) },
      ];
    }
    case "quota-full": {
      const view = viewOf(puzzle, grid, reason.line);
      demand(counted(view, reason.hand, reason.cells) === view.half, "the quota is not used up");
      return fill(view, emptyPositions(view), other(reason.hand));
    }
    case "equal-pair-capped": {
      const view = viewOf(puzzle, grid, reason.line);
      const slot = emptyPair(view, reason.edge, "same");
      const cap = positionOf(view, reason.cap);
      demand(cap === slot - 1 || cap === slot + 2, "the cap is not next to the pair");
      demand(view.hands[cap] === reason.hand, "the cap does not hold the hand");
      return fill(view, [slot, slot + 1], other(reason.hand));
    }
    case "equal-pair-quota": {
      const view = viewOf(puzzle, grid, reason.line);
      const slot = emptyPair(view, reason.edge, "same");
      demand(
        counted(view, reason.hand, reason.cells) === view.half - 1,
        "the line has room for more than one further hand",
      );
      return fill(view, [slot, slot + 1], other(reason.hand));
    }
    case "cross-pair-count":
    case "balanced-block": {
      demand(!nested || reason.kind !== "balanced-block", "a what-if chain uses a balanced block");
      const view = viewOf(puzzle, grid, reason.line);
      const used = new Set<number>();
      const blocks = reason.kind === "balanced-block" ? reason.blocks : [];
      demand(reason.kind === "cross-pair-count" || blocks.length > 0, "there is no block");
      for (const edge of blocks) {
        const slot = emptyPair(view, edge, "same");
        const cells = [slot - 1, slot, slot + 1, slot + 2];
        demand(
          cells.every((position) => position in view.hands && view.hands[position] === null),
          "a block is not four empty cells",
        );
        claim(used, cells);
      }
      demand(blocks.length + reason.pairs.length > 0, "there is no pair");
      for (const edge of reason.pairs) {
        const slot = emptyPair(view, edge, "differ");
        claim(used, [slot, slot + 1]);
      }
      demand(
        counted(view, reason.hand, reason.cells) + 2 * blocks.length + reason.pairs.length ===
          view.half,
        "the groups do not use up the quota",
      );
      return fill(
        view,
        emptyPositions(view).filter((position) => !used.has(position)),
        other(reason.hand),
      );
    }
    case "last-one": {
      const view = viewOf(puzzle, grid, reason.line);
      demand(
        counted(view, reason.hand, reason.cells) === view.half - 1,
        "the line does not need exactly one more hand",
      );
      const empty = emptyPositions(view);
      demand(empty.length >= 2, "the line has fewer than two empty cells");
      const blocked = reason.blocked.map((item) => positionOf(view, item.cell));
      const free = reason.free.map((cell) => positionOf(view, cell));
      demand(
        sameValue(
          [...blocked, ...free].sort((a, b) => a - b),
          empty,
        ),
        "blocked and free cells are not the empty cells of the line",
      );
      for (const position of empty) {
        const filled = view.hands.map(
          (hand, at) => hand ?? (at === position ? reason.hand : other(reason.hand)),
        );
        const { triples, signs } = flaws(view, filled);
        const witness = reason.blocked[blocked.indexOf(position)]?.witness;
        if (witness === undefined) {
          demand(triples.length + signs.length === 0, "a free cell is blocked");
        } else if (witness.kind === "triple") {
          const [start, middle, end] = witness.cells
            .map((cell) => positionOf(view, cell))
            .sort((a, b) => a - b);
          demand(
            start !== undefined &&
              middle === start + 1 &&
              end === start + 2 &&
              triples.includes(start) &&
              filled[start] === witness.hand,
            "a witness is not three equal hands in a row",
          );
        } else {
          demand(signs.includes(slotOf(view, witness.edge)), "a witness sign is not broken");
        }
      }
      return [
        ...fill(view, blocked, other(reason.hand)),
        ...(free.length === 1 ? fill(view, free, reason.hand) : []),
      ].sort((a, b) => positionOf(view, a.cell) - positionOf(view, b.cell));
    }
    case "last-pair": {
      const view = viewOf(puzzle, grid, reason.line);
      demand(
        counted(view, reason.hand, reason.cells) === view.half - 2,
        "the line does not need exactly two more of the hand",
      );
      const slot = emptyPair(view, reason.edge, "same");
      // The hand in both ends of the pair and the other hand in every other empty cell.
      const filled = view.hands.map(
        (hand, at) => hand ?? (at === slot || at === slot + 1 ? reason.hand : other(reason.hand)),
      );
      const { triples, signs } = flaws(view, filled);
      const { witness } = reason;
      // Three equal hands come before a broken sign, and the earlier of two comes first.
      if (witness.kind === "triple") {
        const start = tripleStart(view, witness.cells, "the witness");
        demand(
          triples.includes(start) && filled[start] === witness.hand,
          "the witness is no flaw of the completion",
        );
        demand(triples[0] === start, "the witness is not the first flaw of the completion");
      } else {
        const broken = slotOf(view, witness.edge);
        demand(signs.includes(broken), "the witness is no flaw of the completion");
        demand(
          triples.length === 0 && signs[0] === broken,
          "the witness is not the first flaw of the completion",
        );
      }
      return fill(view, [slot, slot + 1], other(reason.hand));
    }
    case "group-count": {
      demand(!nested, "a what-if chain uses a group count");
      const view = viewOf(puzzle, grid, reason.line);
      const placed = counted(view, reason.hand, reason.cells);
      const used = new Set<number>();
      for (const edge of reason.pairs) {
        const slot = emptyPair(view, edge, "differ");
        claim(used, [slot, slot + 1]);
      }
      for (const { cells, cap } of reason.capped) {
        const [first, second] = positionsOf(view, cells);
        demand(second === first + 1, "the cells of a capped pair are not adjacent");
        demand(
          view.hands[first] === null && view.hands[second] === null,
          "a capped pair is not empty",
        );
        const at = positionOf(view, cap);
        demand(at === first - 1 || at === second + 1, "a cap is not next to its pair");
        demand(view.hands[at] !== null, "a cap is empty");
        demand(view.hands[at] === other(reason.hand), "a cap does not hold the other hand");
        claim(used, [first, second]);
      }
      for (const cells of reason.triples) {
        const start = tripleStart(view, cells, "a triple");
        const positions = [start, start + 1, start + 2];
        demand(
          positions.every((position) => view.hands[position] === null),
          "a triple is not empty",
        );
        claim(used, positions);
      }
      demand(
        reason.capped.length + reason.triples.length > 0,
        "there is no capped pair and no triple",
      );
      const groups = reason.pairs.length + reason.capped.length + reason.triples.length;
      demand(placed + groups === view.half, "the groups do not use up the quota");
      return fill(
        view,
        emptyPositions(view).filter((position) => !used.has(position)),
        other(reason.hand),
      );
    }
    case "line-enumeration": {
      demand(!nested, "a what-if chain uses a line enumeration");
      const view = viewOf(puzzle, grid, reason.line);
      const all = completions(view);
      demand(all.length > 0, "the line has no completion");
      demand(all.length <= MAX_COMPLETIONS, "the line has too many completions for an enumeration");
      demand(reason.total === all.length, "the total is not the number of completions");
      const sorted = (list: Hand[][]) => list.map((hands) => hands.join("")).sort();
      demand(sameValue(sorted(reason.completions), sorted(all)), "the completions are not all");
      return emptyPositions(view).flatMap((position) => {
        const hand = all[0]?.[position];
        return hand !== undefined && all.every((hands) => hands[position] === hand)
          ? fill(view, [position], hand)
          : [];
      });
    }
    case "last-hand":
    case "last-place":
    case "line-count":
    case "hand-fit":
    case "line-fit":
      throw new Error(`hint step: a ${reason.kind} belongs to the three-hand game`);
    case "what-if": {
      demand(!nested, "a what-if chain uses a what-if");
      demand(handAt(grid, reason.cell) === null, "the assumed cell is not empty");
      demand(reason.assumed === 0 || reason.assumed === 1, "the assumed hand is not in play");
      const state = grid.map((row) => [...row]);
      const put = (cell: Cell, hand: Hand) => {
        const row = state[cell.row];
        demand(row !== undefined && cell.col in row, "a cell is off the board");
        row[cell.col] = hand;
      };
      put(reason.cell, reason.assumed);

      const last = reason.chain.at(-1)?.round ?? 0;
      demand(last >= 1, "the chain is empty");
      let conflicts = new Set<string>();
      for (let round = 1; round <= last; round++) {
        demand(conflicts.size === 0, "the chain goes on after a conflict");
        const implications = reason.chain.filter((item) => item.round === round);
        demand(implications.length > 0, `round ${round} is empty`);
        const hands = new Map<string, { cell: Cell; hands: Hand[] }>();
        for (const implication of implications) {
          const { action } = implication;
          implied(puzzle, state, implication);
          const entry = hands.get(cellKey(action.cell)) ?? { cell: action.cell, hands: [] };
          demand(!entry.hands.includes(action.hand), "an implication is listed twice");
          entry.hands.push(action.hand);
          hands.set(cellKey(action.cell), entry);
        }
        conflicts = new Set();
        for (const [
          key,
          {
            cell,
            hands: [hand, clash],
          },
        ] of hands) {
          if (clash !== undefined) conflicts.add(key);
          else if (hand !== undefined) put(cell, hand);
        }
      }
      demand(
        reason.chain.every((item, at) => (reason.chain[at - 1]?.round ?? 1) <= item.round),
        "the chain is not sorted by round",
      );
      demand(
        reason.chain.every((item) => Number.isInteger(item.round) && item.round >= 1),
        "a round is not a positive number",
      );

      if (reason.contradiction.kind === "conflict") {
        demand(
          conflicts.has(cellKey(reason.contradiction.cell)),
          "there is no conflict on the cell",
        );
      } else {
        demand(
          reason.contradiction.kind === "rule",
          `the contradiction ${reason.contradiction.kind} belongs to the three-hand game`,
        );
        const { violation } = reason.contradiction;
        demand(
          violations(puzzle, state).some((item) => sameValue(item, violation)),
          "the chain does not break the stated rule",
        );
      }
      return [{ kind: "place", cell: reason.cell, hand: other(reason.assumed) }];
    }
  }
}

/** One move of a chain on the board it starts from: the reason holds and gives the action. */
function implied(puzzle: Puzzle, grid: Grid, { round, action, reason }: Implication): void {
  demand(action.kind === "place", "an implication does not place a hand");
  demand(handAt(grid, action.cell) === null, "an implication fills a cell that is filled");
  demand(
    follows(puzzle, grid, reason, true).some((item) => sameValue(item, action)),
    `the ${reason.kind} of round ${round} does not give its action`,
  );
}

/**
 * Checks one move of a what-if chain on the board that it is said to start
 * from: its reason has to hold on `cells` by its own fields, and its action
 * has to fill an empty cell and be among what follows from the reason. The
 * board of a move is the board of the hint with the assumed hand and the
 * moves of the earlier rounds; the other moves of its own round are not on
 * it. A reason may give further actions on that board: a chain lists only
 * the moves that its contradiction rests on. `notes` are those of the board
 * that the hint was computed on, as for `verifyStep`.
 *
 * Throws an error that names the first flaw it finds.
 */
export function verifyImplication(
  puzzle: Puzzle,
  cells: Grid,
  implication: Implication,
  notes?: Board["notes"],
): void {
  if (puzzle.rules.hands === 3) verifyThreeHandImplication(puzzle, cells, notes, implication);
  else implied(puzzle, cells, implication);
}

/**
 * Checks a hint step as a certificate: from the board the step was computed
 * on and the fields of its reason alone, the premise must hold and exactly
 * the actions of the step must follow. A what-if chain is replayed round by
 * round: every implication has to follow from the board, the assumption and
 * the implications of earlier rounds, and the contradiction has to be real
 * at the end.
 *
 * In the three-hand game a reason also tells why cells cannot hold a hand.
 * Each of these exclusions is checked by its own fields, down to the one
 * that it rests on, and so is how far they reach, which tells the techniques
 * of a family apart. An exclusion that calls a hand `noted` has to be shown
 * by the note of its cell: pass as `notes` those that the engine was asked
 * with. For a step of a list that the engine solves a puzzle by, where no
 * player has written notes, they are the hands that the eliminations of the
 * earlier steps have left. The units, the fits and the completions of a line
 * are found anew and compared.
 *
 * The check is about what a step says. For the two-hand game the order of
 * its lists, which the engine contract fixes as well, is left out: the cells
 * of a pair, the cells that hold a hand, blocked and free cells, the
 * completions and the actions of a step are accepted in any order. The lists
 * of a three-hand step have to be in the order of the contract. A chain has
 * to be sorted by round in both. In the three-hand game the implications of
 * one deduction have to follow each other as well, because the length of the
 * chain counts them as one. In which order the deductions of a round come is
 * left out: that takes a comparison with the answer of the engine.
 *
 * The check shares no code with a solver, and none with the frames that tell
 * a step to the player. What it has in common with them are the plain helpers
 * for the cells, the signs and the rules of a board.
 *
 * Throws an error that names the first flaw it finds.
 */
export function verifyStep(puzzle: Puzzle, cells: Grid, step: Step, notes?: Board["notes"]): void {
  if (puzzle.rules.hands === 3) {
    verifyThreeHandStep(puzzle, cells, notes, step);
    return;
  }
  demand(
    step.technique in REASON_KINDS &&
      REASON_KINDS[step.technique as TwoHandTechnique] === step.reason.kind,
    `the technique ${step.technique} does not give a ${step.reason.kind} reason`,
  );
  const expected = follows(puzzle, cells, step.reason, false);
  demand(expected.length > 0, "nothing follows from the reason");
  demand(
    step.actions.length === expected.length &&
      expected.every((action) => step.actions.some((item) => sameValue(item, action))),
    `the actions are not what follows: expected ${JSON.stringify(expected)}`,
  );
}
