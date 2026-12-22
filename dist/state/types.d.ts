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
     * Candidate notes per cell as a bit mask: bit `h` is set when hand `h` is
     * noted. The two-hand game has no notes; the mask is always 0 there.
     */
    readonly notes: number[][];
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
/** Empties a cell. */
 | {
    type: "clear";
    cell?: Cell;
} | {
    type: "undo";
} | {
    type: "redo";
}
/** Removes every entry and forgets the history. */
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
 * Applies the actions of a hint step to the board as one edit. Eliminations
 * concern the notes of the three-hand game and are left alone.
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
