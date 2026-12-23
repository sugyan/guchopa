import type { Cell, Edge, Hand, Puzzle, Rules, Sign, Violation } from "../engine/types.js";
import { type Grid } from "./geometry.js";
/** The hands in play under the given rules, in ascending order. */
export declare function handsInPlay(rules: Rules): Hand[];
/** How often every hand in play occurs in each row and column of a board of the given size. */
export declare function quota(rules: Rules, size: number): number;
/**
 * Whether a sign is satisfied when its first cell holds `first` and its
 * second cell holds `second`. The win signs exist only in the three-hand
 * game; with two hands in play nothing satisfies them.
 */
export declare function signAllows(sign: Sign, first: Hand, second: Hand, rules: Rules): boolean;
/** The sign on an edge of the puzzle, or `null` when the edge carries none. */
export declare function signAt(puzzle: Puzzle, edge: Edge): Sign | null;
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
export declare function violations(puzzle: Puzzle, cells: Grid): Violation[];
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
export declare function violationMarks(found: readonly Violation[], cells: Grid): ViolationMarks;
