import type { Cell, Hand, Puzzle, Rules } from "../engine/types.js";
import { type Grid } from "./geometry.js";
import type { GameState } from "./types.js";
/** The parts of a game that decide what its cells show. */
type Noted = Pick<GameState, "puzzle" | "cells" | "notes" | "autoCandidates">;
/** The mask that holds one hand. */
export declare function maskOf(hand: Hand): number;
/** The mask of all hands in play. */
export declare function allHands(rules: Rules): number;
/** The hands of a mask, in ascending order. */
export declare function handsOf(mask: number): Hand[];
/**
 * The hands that the filled cells rule out in an empty cell by themselves: a
 * hand that the row or the column of the cell holds as often as it may, a
 * hand that would be the third equal one in a row, and the hand of a
 * neighbour that a "differ" sign joins to the cell. Nothing else counts, and
 * in particular no sign to an empty neighbour.
 */
export declare function ruledOut(puzzle: Puzzle, cells: Grid, cell: Cell): number;
/**
 * What a cell shows: the mask of the hands that it is seen to be able to
 * take. 0 stands for a cell that shows none, which is a filled cell, an empty
 * cell without a note, and, with automatic candidates, a cell that has no
 * hand left. The cells of the two-hand game show none.
 */
export declare function shownNote(state: Noted, cell: Cell): number;
/** What every cell shows, as `shownNote` has it, in the shape of the board. */
export declare function shownNotes(state: Noted): number[][];
/** Why a hand can neither be added to the note of an empty cell nor taken out of it. */
export type NoteRefusal = 
/** The filled cells rule the hand out, so automatic candidates leave it out whatever the note says. */
"ruled-out"
/** It is the only automatic candidate, and a cell keeps at least one. */
 | "last-candidate";
/** Why `toggledNote` leaves the note of an empty cell as it is, or `null` when it does not. */
export declare function noteRefusal(state: Noted, cell: Cell, hand: Hand): NoteRefusal | null;
/**
 * The note to store when the player toggles a hand in an empty cell: a hand
 * that the cell shows is taken out, and one that it does not show is put in.
 * Where `noteRefusal` has a reason against it, the note stays.
 *
 * With automatic candidates, a note that holds every hand strikes out none
 * and is stored as no note, so striking a hand out and taking that back
 * leaves the cell as it was, also after the switch is turned off.
 */
export declare function toggledNote(state: Noted, cell: Cell, hand: Hand): number;
/**
 * The note to store when an accepted hint has shown that an empty cell does
 * not hold a hand. What the cell shows loses the hand. If it showed nothing,
 * or would show nothing without the hand, the note becomes the two other
 * hands.
 *
 * Afterwards the cell shows a note without the hand, whether automatic
 * candidates are on or off, which is how the engine knows that the player has
 * this step. The one exception is a board whose entries rule out both other
 * hands: some of them are wrong then, and such a board has no hints. Where
 * the player has struck out the right hand by mistake, so that only the
 * eliminated one was left, the note that hides it is replaced.
 */
export declare function struckNote(state: Noted, cell: Cell, hand: Hand): number;
export {};
