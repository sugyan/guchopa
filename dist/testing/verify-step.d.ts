import type { Implication, Puzzle, Step } from "../engine/types.js";
import { type Grid } from "../state/geometry.js";
/**
 * Checks one move of a what-if chain on the board that it is said to start
 * from: its reason has to hold on `cells` by its own fields, and its action
 * has to fill an empty cell and be among what follows from the reason. The
 * board of a move is the board of the hint with the assumed hand and the
 * moves of the earlier rounds; the other moves of its own round are not on
 * it. A reason may give further actions on that board: a chain lists only
 * the moves that its contradiction rests on.
 *
 * Throws an error that names the first flaw it finds.
 */
export declare function verifyImplication(puzzle: Puzzle, cells: Grid, implication: Implication): void;
/**
 * Checks a hint step as a certificate: from the board the step was computed
 * on and the fields of its reason alone, the premise must hold and exactly
 * the actions of the step must follow. A what-if chain is replayed round by
 * round: every implication has to follow from the board, the assumption and
 * the implications of earlier rounds, and the contradiction has to be real
 * at the end.
 *
 * The check is about what a step says and not about the order of its
 * lists, which the engine contract fixes as well: the cells of a pair, the
 * cells that hold a hand, blocked and free cells, the completions and the
 * actions of a step are accepted in any order. A chain has to be sorted by
 * round.
 *
 * The check shares no code with a solver. It covers the two-hand game.
 *
 * Throws an error that names the first flaw it finds.
 */
export declare function verifyStep(puzzle: Puzzle, cells: Grid, step: Step): void;
