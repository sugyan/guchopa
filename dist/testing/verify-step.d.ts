import type { Board, Implication, Puzzle, Step } from "../engine/types.js";
import { type Grid } from "../state/geometry.js";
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
export declare function verifyImplication(puzzle: Puzzle, cells: Grid, implication: Implication, notes?: Board["notes"]): void;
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
export declare function verifyStep(puzzle: Puzzle, cells: Grid, step: Step, notes?: Board["notes"]): void;
