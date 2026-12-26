import type { Action, Cell, Hand, Puzzle } from "../engine/types.js";
/** What undo and redo restore: the hands and the notes of every cell. */
export interface Snapshot {
    readonly cells: (Hand | null)[][];
    readonly notes: number[][];
}
/** How much help the player has asked for on this puzzle. */
export interface Assists {
    /** How often the board was checked against the solution. */
    readonly checks: number;
    /** How many hints the player was shown; revealing a cell counts as one. */
    readonly hints: number;
}
/** The latest cycle of a cell; quick further cycles of the same cell join its undo step. */
export interface CycleRun {
    readonly cell: Cell;
    /** The timestamp of the cycle, in milliseconds. */
    readonly at: number;
}
/**
 * Everything about a game in progress, as plain data that can be serialised.
 * The state is never mutated: every action produces a new state that shares
 * the parts it did not change.
 */
export interface GameState {
    readonly puzzle: Puzzle;
    readonly solution: Hand[][];
    /** The board: givens and entries together, `null` where a cell is empty. */
    readonly cells: (Hand | null)[][];
    /**
     * The stored note of every cell as a bit mask: bit `h` is set while hand
     * `h` is held possible there, and 0 means that the cell has no note. A
     * filled cell has none, and neither has any cell of the two-hand game.
     *
     * This is what was written down, by the player or by an accepted hint, and
     * not always what a cell shows: `shownNote` tells that.
     */
    readonly notes: number[][];
    /**
     * Whether empty cells show automatic candidates: their stored note, or all
     * hands when they have none, without the hands that the filled cells rule
     * out. A setting of the page and no part of the board, so undo, redo and
     * reset leave it alone. Always `false` in the two-hand game.
     */
    readonly autoCandidates: boolean;
    /** The cell that keyboard input goes to. */
    readonly selected: Cell | null;
    /**
     * The entries the last check found to differ from the solution, in
     * row-major order. A cell leaves the list as soon as it is edited.
     */
    readonly flagged: Cell[];
    /** `solved` once every cell is filled and equal to the solution. */
    readonly status: "playing" | "solved";
    /** The undo stack, oldest snapshot first. */
    readonly past: Snapshot[];
    /** The redo stack, the snapshot to redo first at the end. */
    readonly future: Snapshot[];
    readonly assists: Assists;
    readonly lastCycle: CycleRun | null;
}
/** A direction in which the selection can move. */
export type Direction = "up" | "down" | "left" | "right";
/**
 * What can happen to a game. Actions that take an optional `cell` act on the
 * selected cell when it is omitted, and select the cell when it is given.
 */
export type GameAction = 
/** Selects a cell, or nothing. */
{
    type: "select";
    cell: Cell | null;
}
/** Moves the selection by one cell; it stops at the edge of the board. */
 | {
    type: "move";
    direction: Direction;
}
/**
 * Advances a cell to its next content: empty, rock, paper (then scissors
 * with three hands) and back to empty. `at` is the time of the input in
 * milliseconds; the reducer never reads a clock.
 */
 | {
    type: "cycle";
    cell?: Cell;
    at: number;
}
/** Puts a hand into a cell. */
 | {
    type: "place";
    cell?: Cell;
    hand: Hand;
}
/** Puts a hand into a cell, or empties the cell when it holds that hand already. */
 | {
    type: "toggleHand";
    cell?: Cell;
    hand: Hand;
}
/**
 * Three hands only: puts a hand into the note of an empty cell, or takes it
 * out when the cell shows it. Changes nothing where `noteRefusal` has a
 * reason against it.
 */
 | {
    type: "toggleNote";
    cell?: Cell;
    hand: Hand;
}
/** Empties a filled cell, and clears the note of an empty one. */
 | {
    type: "clear";
    cell?: Cell;
}
/** Three hands only: turns automatic candidates on or off. No edit, so there is nothing to undo. */
 | {
    type: "setAutoCandidates";
    on: boolean;
} | {
    type: "undo";
} | {
    type: "redo";
}
/** Removes every entry and every note and forgets the history. */
 | {
    type: "reset";
}
/** Flags the entries that differ from the solution. */
 | {
    type: "check";
}
/** Counts a hint that the player was shown. */
 | {
    type: "countHint";
}
/**
 * Applies the actions of a hint step to the board as one edit: first the
 * placements, then the eliminations, each of which takes its hand out of
 * the note of its cell (see `struckNote`). The two-hand game has no notes,
 * and eliminations are left alone there.
 */
 | {
    type: "applyHint";
    actions: readonly Action[];
}
/** Fills a cell with its hand from the solution and selects it. Counts as a hint. */
 | {
    type: "reveal";
    cell: Cell;
};
