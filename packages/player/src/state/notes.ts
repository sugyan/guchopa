/*
 * The notes of the three-hand game: which hands a cell can still take.
 *
 * Three things have to be told apart.
 *
 * - The *stored* note, `GameState.notes`, is what the player and the accepted
 *   hints have written: the hands that are still held possible in the cell.
 *   An empty one means that the cell has no note. It is part of the board
 *   that undo and redo restore.
 * - *Automatic candidates*, `GameState.autoCandidates`, is a switch. While it
 *   is on, the page works out for every empty cell which hands the filled
 *   cells rule out there, and leaves them out of what the cell shows. The
 *   stored note stays as it is, so a hand that was only ruled out comes back
 *   when the cell that ruled it out is emptied.
 * - The *shown* note is what the player sees in the cell. `shownNote` is the
 *   one answer to that question, and everything goes through it: what the
 *   board draws and reads out, what `toBoard` sends to the engine, what a
 *   press of a hand toggles, and what an elimination of a hint starts from.
 *
 * With the switch off, a cell shows its stored note. With the switch on, it
 * shows the stored note, or all hands when there is none, without the hands
 * that the filled cells rule out.
 *
 * The page rules out a hand for three reasons only (`ruledOut`): its row or
 * its column has all it may of the hand, it would be the third equal hand in
 * a row, or a neighbour behind a "differ" sign holds it. It never looks
 * through an = or a win sign, neither to an empty cell nor to a filled one,
 * however plain the conclusion is. The engine relies on this limit: it takes
 * a hand that is missing from a note for one that the player knows to be out.
 * No hint is ever about a hand that these three reasons rule out, but one can
 * be about any other, and it would be passed over if the page had already
 * left that hand out.
 *
 * A mask is a set of hands as a bit mask: bit `h` stands for hand `h`.
 */
import type { Cell, Hand, Puzzle, Rules } from "../engine/types.js";
import { edgeEnds, handAt, lineCells, sameCell, type Grid } from "./geometry.js";
import { handsInPlay, quota, signAt } from "./rules.js";
import type { GameState } from "./types.js";

/** The parts of a game that decide what its cells show. */
type Noted = Pick<GameState, "puzzle" | "cells" | "notes" | "autoCandidates">;

/** The mask that holds one hand. */
export function maskOf(hand: Hand): number {
  return 1 << hand;
}

/** The mask of all hands in play. */
export function allHands(rules: Rules): number {
  return (1 << rules.hands) - 1;
}

/** The hands of a mask, in ascending order. */
export function handsOf(mask: number): Hand[] {
  return handsInPlay({ hands: 3 }).filter((hand) => (mask & maskOf(hand)) !== 0);
}

/** Pairs of positions, relative to a cell, that are three in a row with it. */
const TRIPLES = [
  [-2, -1],
  [-1, 1],
  [1, 2],
] as const;

/**
 * The hands that the filled cells rule out in an empty cell by themselves: a
 * hand that the row or the column of the cell holds as often as it may, a
 * hand that would be the third equal one in a row, and the hand of a
 * neighbour that a "differ" sign joins to the cell. Nothing else counts, and
 * in particular no sign to an empty neighbour.
 */
export function ruledOut(puzzle: Puzzle, cells: Grid, cell: Cell): number {
  const { rules, size } = puzzle;
  let mask = 0;
  for (const line of [{ row: cell.row }, { col: cell.col }]) {
    const hands = lineCells(line, size).map((item) => handAt(cells, item));
    const position = "row" in line ? cell.col : cell.row;
    for (const hand of handsInPlay(rules)) {
      const full = hands.filter((item) => item === hand).length >= quota(rules, size);
      const third = TRIPLES.some(
        ([one, other]) => hands[position + one] === hand && hands[position + other] === hand,
      );
      if (full || third) mask |= maskOf(hand);
    }
  }
  const { row, col } = cell;
  for (const edge of [
    { row, col: col - 1, dir: "right" },
    { row, col, dir: "right" },
    { row: row - 1, col, dir: "down" },
    { row, col, dir: "down" },
  ] as const) {
    if (signAt(puzzle, edge) !== "differ") continue;
    const neighbour = edgeEnds(edge).find((end) => !sameCell(end, cell));
    const hand = neighbour === undefined ? null : handAt(cells, neighbour);
    if (hand !== null) mask |= maskOf(hand);
  }
  return mask;
}

/** The hands that are left of the stored note, or of all hands when there is none. */
function held(state: Noted, { row, col }: Cell): number {
  const note = state.notes[row]?.[col] ?? 0;
  return note === 0 ? allHands(state.puzzle.rules) : note;
}

/**
 * What a cell shows: the mask of the hands that it is seen to be able to
 * take. 0 stands for a cell that shows none, which is a filled cell, an empty
 * cell without a note, and, with automatic candidates, a cell that has no
 * hand left. The cells of the two-hand game show none.
 */
export function shownNote(state: Noted, cell: Cell): number {
  if (state.puzzle.rules.hands === 2 || handAt(state.cells, cell) !== null) return 0;
  if (!state.autoCandidates) return state.notes[cell.row]?.[cell.col] ?? 0;
  return held(state, cell) & ~ruledOut(state.puzzle, state.cells, cell);
}

/** What every cell shows, as `shownNote` has it, in the shape of the board. */
export function shownNotes(state: Noted): number[][] {
  return state.cells.map((hands, row) => hands.map((_, col) => shownNote(state, { row, col })));
}

/** Why a hand can neither be added to the note of an empty cell nor taken out of it. */
export type NoteRefusal =
  /** The filled cells rule the hand out, so automatic candidates leave it out whatever the note says. */
  | "ruled-out"
  /** It is the only automatic candidate, and a cell keeps at least one. */
  | "last-candidate";

/** Why `toggledNote` leaves the note of an empty cell as it is, or `null` when it does not. */
export function noteRefusal(state: Noted, cell: Cell, hand: Hand): NoteRefusal | null {
  if (!state.autoCandidates) return null;
  const shown = shownNote(state, cell);
  if (shown === maskOf(hand)) return "last-candidate";
  const out = ruledOut(state.puzzle, state.cells, cell);
  return (out & maskOf(hand)) !== 0 ? "ruled-out" : null;
}

/**
 * The note to store when the player toggles a hand in an empty cell: a hand
 * that the cell shows is taken out, and one that it does not show is put in.
 * Where `noteRefusal` has a reason against it, the note stays.
 *
 * With automatic candidates, a note that holds every hand strikes out none
 * and is stored as no note, so striking a hand out and taking that back
 * leaves the cell as it was, also after the switch is turned off.
 */
export function toggledNote(state: Noted, cell: Cell, hand: Hand): number {
  const stored = state.notes[cell.row]?.[cell.col] ?? 0;
  if (noteRefusal(state, cell, hand) !== null) return stored;
  if (!state.autoCandidates) return stored ^ maskOf(hand);
  const next = held(state, cell) ^ maskOf(hand);
  return next === allHands(state.puzzle.rules) ? 0 : next;
}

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
export function struckNote(state: Noted, cell: Cell, hand: Hand): number {
  const rest = ~maskOf(hand);
  return (shownNote(state, cell) & rest) === 0
    ? allHands(state.puzzle.rules) & rest
    : held(state, cell) & rest;
}
