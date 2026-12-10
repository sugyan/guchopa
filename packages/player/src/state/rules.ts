import type { Cell, Edge, Hand, Puzzle, Rules, Sign, Violation } from "../engine/types.js";
import {
  allEdges,
  allLines,
  cellKey,
  edgeEnds,
  edgeKey,
  handAt,
  lineCells,
  type Grid,
} from "./geometry.js";

const HANDS: readonly Hand[] = [0, 1, 2];

/** The hands in play under the given rules, in ascending order. */
export function handsInPlay(rules: Rules): Hand[] {
  return HANDS.filter((hand) => hand < rules.hands);
}

/** How often every hand in play occurs in each row and column of a board of the given size. */
export function quota(rules: Rules, size: number): number {
  return size / rules.hands;
}

/** Whether `winner` beats `loser`: paper beats rock, scissors beat paper, rock beats scissors. */
function beats(winner: Hand, loser: Hand): boolean {
  return (winner - loser + 3) % 3 === 1;
}

/**
 * Whether a sign is satisfied when its first cell holds `first` and its
 * second cell holds `second`. The win signs exist only in the three-hand
 * game; with two hands in play nothing satisfies them.
 */
export function signAllows(sign: Sign, first: Hand, second: Hand, rules: Rules): boolean {
  switch (sign) {
    case "same":
      return first === second;
    case "differ":
      return first !== second;
    case "first-wins":
      return rules.hands === 3 && beats(first, second);
    case "second-wins":
      return rules.hands === 3 && beats(second, first);
  }
}

/** The sign on an edge of the puzzle, or `null` when the edge carries none. */
export function signAt(puzzle: Puzzle, edge: Edge): Sign | null {
  const signs = edge.dir === "right" ? puzzle.signs.right : puzzle.signs.down;
  return signs[edge.row]?.[edge.col] ?? null;
}

/**
 * Lists the definite rule breaks among the filled cells of a board. Empty
 * cells never break a rule, so an empty list means that nothing is wrong so
 * far; on a full board it means that every rule holds.
 *
 * The list has the same fixed order as the engine's rule checker:
 *
 * 1. every triple, by line (rows from the top, then columns from the left)
 *    and then by start position; a run of four equal hands holds two triples;
 * 2. every exceeded quota, by line in the same order and then by hand; a hand
 *    that is not in play has a quota of zero;
 * 3. every broken sign: edges that point right in row-major order, then edges
 *    that point down in row-major order.
 */
export function violations(puzzle: Puzzle, cells: Grid): Violation[] {
  const { rules, size } = puzzle;
  const lines = allLines(size);
  const found: Violation[] = [];

  for (const line of lines) {
    const hands = lineCells(line, size).map((cell) => handAt(cells, cell));
    for (let start = 0; start + 2 < size; start++) {
      const hand = hands[start] ?? null;
      if (hand !== null && hands[start + 1] === hand && hands[start + 2] === hand) {
        found.push({ kind: "triple", line, start, hand });
      }
    }
  }

  for (const line of lines) {
    const hands = lineCells(line, size).map((cell) => handAt(cells, cell));
    for (const hand of HANDS) {
      const count = hands.filter((other) => other === hand).length;
      const allowed = hand < rules.hands ? quota(rules, size) : 0;
      if (count > allowed) found.push({ kind: "quota", line, hand, count });
    }
  }

  for (const edge of allEdges(size)) {
    const sign = signAt(puzzle, edge);
    if (sign === null) continue;
    const [first, second] = edgeEnds(edge).map((cell) => handAt(cells, cell));
    if (first == null || second == null) continue;
    if (!signAllows(sign, first, second, rules)) found.push({ kind: "sign", edge });
  }

  return found;
}

/** What to mark on a board to show a list of violations. */
export interface ViolationMarks {
  /** The cells that take part in a violation, in row-major order. */
  cells: Cell[];
  /** The edges whose sign is broken: edges that point right first, each group in row-major order. */
  edges: Edge[];
}

/**
 * Maps violations to the cells and edges to mark: the three cells of a
 * triple, every cell of a line that holds the hand exceeding its quota, and a
 * broken sign together with its two cells. `cells` is the board the
 * violations were found on.
 */
export function violationMarks(found: readonly Violation[], cells: Grid): ViolationMarks {
  const size = cells.length;
  const markedCells = new Map<string, Cell>();
  const markedEdges = new Map<string, Edge>();
  const mark = (cell: Cell) => markedCells.set(cellKey(cell), cell);

  for (const violation of found) {
    switch (violation.kind) {
      case "triple":
        lineCells(violation.line, size)
          .slice(violation.start, violation.start + 3)
          .forEach(mark);
        break;
      case "quota":
        lineCells(violation.line, size)
          .filter((cell) => handAt(cells, cell) === violation.hand)
          .forEach(mark);
        break;
      case "sign":
        markedEdges.set(edgeKey(violation.edge), violation.edge);
        edgeEnds(violation.edge).forEach(mark);
        break;
    }
  }

  return {
    cells: [...markedCells.values()].sort((a, b) => a.row - b.row || a.col - b.col),
    edges: allEdges(size).filter((edge) => markedEdges.has(edgeKey(edge))),
  };
}
