import { edgeEnds, handAt, lineCells, sameCell } from "./geometry.js";
import { handsInPlay, quota, signAt } from "./rules.js";
// src/state/notes.ts
/** The mask that holds one hand. */
function maskOf(hand) {
	return 1 << hand;
}
/** The mask of all hands in play. */
function allHands(rules) {
	return (1 << rules.hands) - 1;
}
/** The hands of a mask, in ascending order. */
function handsOf(mask) {
	return handsInPlay({ hands: 3 }).filter((hand) => (mask & maskOf(hand)) !== 0);
}
/** Pairs of positions, relative to a cell, that are three in a row with it. */
var TRIPLES = [
	[-2, -1],
	[-1, 1],
	[1, 2]
];
/**
* The hands that the filled cells rule out in an empty cell by themselves: a
* hand that the row or the column of the cell holds as often as it may, a
* hand that would be the third equal one in a row, and the hand of a
* neighbour that a "differ" sign joins to the cell. Nothing else counts, and
* in particular no sign to an empty neighbour.
*/
function ruledOut(puzzle, cells, cell) {
	const { rules, size } = puzzle;
	let mask = 0;
	for (const line of [{ row: cell.row }, { col: cell.col }]) {
		const hands = lineCells(line, size).map((item) => handAt(cells, item));
		const position = "row" in line ? cell.col : cell.row;
		for (const hand of handsInPlay(rules)) {
			const full = hands.filter((item) => item === hand).length >= quota(rules, size);
			const third = TRIPLES.some(([one, other]) => hands[position + one] === hand && hands[position + other] === hand);
			if (full || third) mask |= maskOf(hand);
		}
	}
	const { row, col } = cell;
	for (const edge of [
		{
			row,
			col: col - 1,
			dir: "right"
		},
		{
			row,
			col,
			dir: "right"
		},
		{
			row: row - 1,
			col,
			dir: "down"
		},
		{
			row,
			col,
			dir: "down"
		}
	]) {
		if (signAt(puzzle, edge) !== "differ") continue;
		const neighbour = edgeEnds(edge).find((end) => !sameCell(end, cell));
		const hand = neighbour === void 0 ? null : handAt(cells, neighbour);
		if (hand !== null) mask |= maskOf(hand);
	}
	return mask;
}
/** The hands that are left of the stored note, or of all hands when there is none. */
function held(state, { row, col }) {
	const note = state.notes[row]?.[col] ?? 0;
	return note === 0 ? allHands(state.puzzle.rules) : note;
}
/**
* What a cell shows: the mask of the hands that it is seen to be able to
* take. 0 stands for a cell that shows none, which is a filled cell, an empty
* cell without a note, and, with automatic candidates, a cell that has no
* hand left. The cells of the two-hand game show none.
*/
function shownNote(state, cell) {
	if (state.puzzle.rules.hands === 2 || handAt(state.cells, cell) !== null) return 0;
	if (!state.autoCandidates) return state.notes[cell.row]?.[cell.col] ?? 0;
	return held(state, cell) & ~ruledOut(state.puzzle, state.cells, cell);
}
/** What every cell shows, as `shownNote` has it, in the shape of the board. */
function shownNotes(state) {
	return state.cells.map((hands, row) => hands.map((_, col) => shownNote(state, {
		row,
		col
	})));
}
/** Why `toggledNote` leaves the note of an empty cell as it is, or `null` when it does not. */
function noteRefusal(state, cell, hand) {
	if (!state.autoCandidates) return null;
	if (shownNote(state, cell) === maskOf(hand)) return "last-candidate";
	return (ruledOut(state.puzzle, state.cells, cell) & maskOf(hand)) !== 0 ? "ruled-out" : null;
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
function toggledNote(state, cell, hand) {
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
function struckNote(state, cell, hand) {
	const rest = ~maskOf(hand);
	return (shownNote(state, cell) & rest) === 0 ? allHands(state.puzzle.rules) & rest : held(state, cell) & rest;
}
export { allHands, handsOf, maskOf, noteRefusal, ruledOut, shownNote, shownNotes, struckNote, toggledNote };
