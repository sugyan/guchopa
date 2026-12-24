import type { Board, Implication, Puzzle, Step } from "../engine/types.js";
import { type Grid } from "../state/geometry.js";
/** Checks a step of the three-hand game; see `verifyStep`. */
export declare function verifyThreeHandStep(puzzle: Puzzle, cells: Grid, notes: Board["notes"], step: Step): void;
/** Checks one move of a chain of the three-hand game; see `verifyImplication`. */
export declare function verifyThreeHandImplication(puzzle: Puzzle, cells: Grid, notes: Board["notes"], implication: Implication): void;
