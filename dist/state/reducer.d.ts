import type { Board, Cell, Hand, Puzzle } from "../engine/types.js";
import type { GameAction, GameState } from "./types.js";
/** How many undo steps a game remembers; older steps are dropped. */
export declare const MAX_HISTORY = 200;
/**
 * Cycles of one cell that follow each other within this many milliseconds
 * count as a single edit: tapping a cell twice to reach the second hand is
 * one undo step.
 */
export declare const CYCLE_MERGE_MS = 1200;
/** Whether the puzzle gives the hand of a cell, so that it can never change. */
export declare function isGiven(puzzle: Puzzle, cell: Cell): boolean;
/** The entries that differ from the solution, in row-major order. Givens and empty cells never count. */
export declare function findMistakes(state: Pick<GameState, "puzzle" | "solution" | "cells">): Cell[];
/** Whether the player has put anything on the board. */
export declare function hasEntries(state: Pick<GameState, "puzzle" | "cells">): boolean;
/**
 * The cell that a reveal fills when no technique finds a step: the selected
 * cell when it is empty, otherwise the first empty cell in row-major order.
 * `null` on a full board.
 */
export declare function revealTarget(state: Pick<GameState, "cells" | "selected">): Cell | null;
/**
 * The board in the form the engine expects, for `Engine.hint`. Notes are
 * part of the three-hand game only.
 */
export declare function toBoard(state: Pick<GameState, "puzzle" | "cells" | "notes">): Board;
/**
 * Starts a game: the board shows the givens of the puzzle and nothing else.
 *
 * Throws when the puzzle and the solution do not belong together: wrong
 * dimensions, a given that differs from the solution, or a solution that
 * breaks a rule. The engine never produces such a pair; the check protects
 * hosts that build puzzles by hand.
 */
export declare function createGame(puzzle: Puzzle, solution: Hand[][]): GameState;
/**
 * The pure state transition of a game. An action that changes nothing
 * returns the state it was given, so callers can compare by identity.
 *
 * - Givens never change, whatever the action.
 * - A solved board ignores edits, checks, hints and reveals until it is
 *   undone or reset.
 * - Every edit is one undo step, except that quick consecutive cycles of the
 *   same cell share a step (see `CYCLE_MERGE_MS`).
 * - Editing a cell removes the flag a check gave it.
 */
export declare function gameReducer(state: GameState, action: GameAction): GameState;
