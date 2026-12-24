import type { Board, Cell, Hand, Puzzle } from "../engine/types.js";
import type { NoteRefusal } from "./notes.js";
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
/** Whether the player has put a hand on the board. Notes are no entries; see `hasNotes`. */
export declare function hasEntries(state: Pick<GameState, "puzzle" | "cells">): boolean;
/** Whether a cell has a note, written by the player or by an accepted hint. */
export declare function hasNotes(state: Pick<GameState, "notes">): boolean;
/**
 * Whether two states of one game show the same board: the same hands and the
 * same candidates. A hint belongs to the board that it was asked for, so it
 * is out of date as soon as this is false.
 */
export declare function sameBoard(a: GameState, b: GameState): boolean;
/** Why an entry does nothing to the selected cell. */
export type EntryRefusal = 
/** The board is solved, and nothing on it changes until that is undone. */
"solved" | "nothing-selected"
/** The puzzle gives the hand of the cell. */
 | "given"
/** The cell holds a hand, and only an empty cell has a note. */
 | "filled"
/** The cell holds neither a hand nor a note. */
 | "nothing-to-erase" | NoteRefusal;
/**
 * Why a hand does nothing to the selected cell, or `null` when it can be
 * entered: with `noting` as a part of the note of the cell (`toggleNote`),
 * otherwise as its content (`toggleHand`). `null` in place of the hand asks
 * the same about erasing (`clear`).
 */
export declare function entryRefusal(state: GameState, hand: Hand | null, noting: boolean): EntryRefusal | null;
/**
 * The cell that a reveal fills when no technique finds a step: the selected
 * cell when it is empty, otherwise the first empty cell in row-major order.
 * `null` on a full board.
 */
export declare function revealTarget(state: Pick<GameState, "cells" | "selected">): Cell | null;
/**
 * The board in the form the engine expects, for `Engine.hint`. With three
 * hands the notes are what the cells show (`shownNotes`), with and without
 * automatic candidates: the engine has to know what the player sees, because
 * it does not repeat an elimination that the notes show. The two-hand game
 * has no notes.
 */
export declare function toBoard(state: Pick<GameState, "puzzle" | "cells" | "notes" | "autoCandidates">): Board;
/** How a game can start. */
export interface GameOptions {
    /** Whether empty cells show automatic candidates. Default: `false`. The two-hand game has none. */
    autoCandidates?: boolean | undefined;
}
/**
 * Starts a game: the board shows the givens of the puzzle and nothing else,
 * unless automatic candidates are asked for.
 *
 * Throws when the puzzle and the solution do not belong together: wrong
 * dimensions, a given that differs from the solution, or a solution that
 * breaks a rule. The engine never produces such a pair; the check protects
 * hosts that build puzzles by hand.
 */
export declare function createGame(puzzle: Puzzle, solution: Hand[][], { autoCandidates }?: GameOptions): GameState;
/**
 * The pure state transition of a game. An action that changes nothing
 * returns the state it was given, so callers can compare by identity.
 *
 * - Givens never change, whatever the action.
 * - A solved board ignores edits, checks, hints and reveals until it is
 *   undone or reset.
 * - Every edit of a hand or of a note is one undo step, except that quick
 *   consecutive cycles of the same cell share a step (see `CYCLE_MERGE_MS`).
 * - Editing a cell removes the flag a check gave it.
 * - A hand that is put into a cell clears its note, and undo brings it back.
 *   Notes play no part in a check or in whether the board is solved.
 */
export declare function gameReducer(state: GameState, action: GameAction): GameState;
