import { handAt, sameCell } from "./geometry.js";
import { handsOf, noteRefusal, shownNotes, struckNote, toggledNote } from "./notes.js";
import { handsInPlay, violations } from "./rules.js";
// src/state/reducer.ts
/** How many undo steps a game remembers; older steps are dropped. */
var MAX_HISTORY = 200;
/**
* Cycles of one cell that follow each other within this many milliseconds
* count as a single edit: tapping a cell twice to reach the second hand is
* one undo step.
*/
var CYCLE_MERGE_MS = 1200;
/** Whether the puzzle gives the hand of a cell, so that it can never change. */
function isGiven(puzzle, cell) {
	return handAt(puzzle.givens, cell) !== null;
}
function isInside(puzzle, cell) {
	const inRange = (index) => Number.isInteger(index) && index >= 0 && index < puzzle.size;
	return inRange(cell.row) && inRange(cell.col);
}
function isSolution(cells, solution) {
	return solution.every((row, r) => row.every((hand, c) => cells[r]?.[c] === hand));
}
/** The entries that differ from the solution, in row-major order. Givens and empty cells never count. */
function findMistakes(state) {
	const mistakes = [];
	state.cells.forEach((row, r) => {
		row.forEach((hand, c) => {
			const cell = {
				row: r,
				col: c
			};
			if (hand !== null && !isGiven(state.puzzle, cell) && hand !== handAt(state.solution, cell)) mistakes.push(cell);
		});
	});
	return mistakes;
}
/** Whether the player has put a hand on the board. Notes are no entries; see `hasNotes`. */
function hasEntries(state) {
	return state.cells.some((row, r) => row.some((hand, c) => hand !== state.puzzle.givens[r]?.[c]));
}
/** Whether a cell has a note, written by the player or by an accepted hint. */
function hasNotes(state) {
	return state.notes.some((row) => row.some((note) => note !== 0));
}
/**
* Whether two states of one game show the same board: the same hands and the
* same candidates. A hint belongs to the board that it was asked for, so it
* is out of date as soon as this is false.
*/
function sameBoard(a, b) {
	return a.cells === b.cells && a.notes === b.notes && a.autoCandidates === b.autoCandidates;
}
/**
* Why a hand does nothing to the selected cell, or `null` when it can be
* entered: with `noting` as a part of the note of the cell (`toggleNote`),
* otherwise as its content (`toggleHand`). `null` in place of the hand asks
* the same about erasing (`clear`).
*/
function entryRefusal(state, hand, noting) {
	const cell = state.selected;
	if (state.status === "solved") return "solved";
	if (cell === null) return "nothing-selected";
	if (isGiven(state.puzzle, cell)) return "given";
	const isEmpty = handAt(state.cells, cell) === null;
	if (hand === null) return isEmpty && state.notes[cell.row]?.[cell.col] === 0 ? "nothing-to-erase" : null;
	if (!noting) return null;
	return isEmpty ? noteRefusal(state, cell, hand) : "filled";
}
/**
* The cell that a reveal fills when no technique finds a step: the selected
* cell when it is empty, otherwise the first empty cell in row-major order.
* `null` on a full board.
*/
function revealTarget(state) {
	if (state.selected !== null && handAt(state.cells, state.selected) === null) return state.selected;
	for (const [row, hands] of state.cells.entries()) {
		const col = hands.indexOf(null);
		if (col !== -1) return {
			row,
			col
		};
	}
	return null;
}
/**
* The board in the form the engine expects, for `Engine.hint`. With three
* hands the notes are what the cells show (`shownNotes`), with and without
* automatic candidates: the engine has to know what the player sees, because
* it does not repeat an elimination that the notes show. The two-hand game
* has no notes.
*/
function toBoard(state) {
	const cells = state.cells.map((row) => [...row]);
	if (state.puzzle.rules.hands === 2) return { cells };
	return {
		cells,
		notes: shownNotes(state).map((row) => row.map(handsOf))
	};
}
function checkShape(puzzle, solution) {
	const { size } = puzzle;
	const fits = (grid, rows, cols) => grid.length === rows && grid.every((row) => row.length === cols);
	if (!Number.isInteger(size) || size < 2 || !fits(puzzle.givens, size, size) || !fits(puzzle.signs.right, size, size - 1) || !fits(puzzle.signs.down, size - 1, size) || !fits(solution, size, size)) throw new Error("guchopa: the puzzle and its solution do not form a square board");
	const inPlay = (hand) => hand === null || handsInPlay(puzzle.rules).includes(hand);
	if (!puzzle.givens.every((row) => row.every(inPlay))) throw new Error("guchopa: a given holds a hand that is not in play");
	if (!puzzle.givens.every((row, r) => row.every((hand, c) => hand === null || hand === solution[r]?.[c]))) throw new Error("guchopa: a given differs from the solution");
	if (!solution.every((row) => row.every((hand) => hand !== null && inPlay(hand)))) throw new Error("guchopa: the solution has an empty cell or a hand that is not in play");
	if (violations(puzzle, solution).length > 0) throw new Error("guchopa: the solution breaks a rule of the puzzle");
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
function createGame(puzzle, solution, { autoCandidates = false } = {}) {
	checkShape(puzzle, solution);
	const cells = puzzle.givens.map((row) => [...row]);
	return {
		puzzle,
		solution,
		cells,
		notes: puzzle.givens.map((row) => row.map(() => 0)),
		autoCandidates: autoCandidates && puzzle.rules.hands === 3,
		selected: null,
		flagged: [],
		status: isSolution(cells, solution) ? "solved" : "playing",
		past: [],
		future: [],
		assists: {
			checks: 0,
			hints: 0
		},
		lastCycle: null
	};
}
function withSelection(state, cell) {
	if ((cell === null ? state.selected === null : state.selected !== null && sameCell(state.selected, cell)) || cell !== null && !isInside(state.puzzle, cell)) return state;
	return {
		...state,
		selected: cell
	};
}
function moved(state, direction) {
	if (state.selected === null) return {
		row: 0,
		col: 0
	};
	const last = state.puzzle.size - 1;
	const { row, col } = state.selected;
	switch (direction) {
		case "up": return {
			row: Math.max(row - 1, 0),
			col
		};
		case "down": return {
			row: Math.min(row + 1, last),
			col
		};
		case "left": return {
			row,
			col: Math.max(col - 1, 0)
		};
		case "right": return {
			row,
			col: Math.min(col + 1, last)
		};
	}
}
/** Whether a cell can be filled: it lies on the board and is not a given. */
function isEntry(puzzle, cell) {
	return isInside(puzzle, cell) && !isGiven(puzzle, cell);
}
/** The grid with one cell replaced; rows that do not change are shared. */
function replaced(grid, cell, value) {
	return grid.map((row, r) => r === cell.row ? row.map((old, c) => c === cell.col ? value : old) : row);
}
/**
* The state after a move to another board: the flags of cells whose content
* changed are dropped, and the status follows the new board.
*/
function onBoard(state, cells, notes) {
	return {
		...state,
		cells,
		notes,
		flagged: state.flagged.filter((cell) => handAt(cells, cell) === handAt(state.cells, cell)),
		status: isSolution(cells, state.solution) ? "solved" : "playing",
		lastCycle: null
	};
}
/**
* The board with another content in one cell. A hand clears the note of its
* cell. The cells and the notes are those of the given board when nothing
* changes: the cell is no entry cell, the hand is not in play, or the cell
* has that content already.
*/
function withContent(puzzle, { cells, notes }, cell, hand) {
	if (!(isEntry(puzzle, cell) && (hand === null || handsInPlay(puzzle.rules).includes(hand))) || handAt(cells, cell) === hand) return {
		cells,
		notes
	};
	return {
		cells: replaced(cells, cell, hand),
		notes: (notes[cell.row]?.[cell.col] ?? 0) === 0 ? notes : replaced(notes, cell, 0)
	};
}
/** The board with another note in one cell. The notes are the given ones when the cell has that note already. */
function withNote({ cells, notes }, cell, note) {
	return {
		cells,
		notes: notes[cell.row]?.[cell.col] === note ? notes : replaced(notes, cell, note)
	};
}
/**
* The state after an edit that leads to another board. With `record`, the
* board before the edit becomes an undo step and the redo stack is dropped;
* without it, the edit joins the latest undo step.
*/
function edited(state, { cells, notes }, record = true) {
	if (state.status === "solved" || cells === state.cells && notes === state.notes) return state;
	const next = onBoard(state, cells, notes);
	if (!record) return next;
	const snapshot = {
		cells: state.cells,
		notes: state.notes
	};
	return {
		...next,
		past: [...state.past, snapshot].slice(-200),
		future: []
	};
}
/** The state after a new content of one cell. */
function filled(state, cell, hand, record = true) {
	return edited(state, withContent(state.puzzle, state, cell, hand), record);
}
/** The state after the player has toggled a hand in the note of a cell, which has to be empty. */
function noted(state, cell, hand) {
	return state.puzzle.rules.hands === 3 && isEntry(state.puzzle, cell) && handAt(state.cells, cell) === null ? edited(state, withNote(state, cell, toggledNote(state, cell, hand))) : state;
}
/** The state after `clear`: a filled cell loses its hand and an empty one its note. */
function cleared(state, cell) {
	if (!isEntry(state.puzzle, cell)) return state;
	return handAt(state.cells, cell) === null ? edited(state, withNote(state, cell, 0)) : filled(state, cell, null);
}
/**
* The state after an accepted hint. The placements come first: an
* elimination is to be seen in the note of its cell afterwards, and what the
* cell shows depends on the hands on the board.
*/
function withHintApplied(state, actions) {
	const { puzzle } = state;
	let board = state;
	for (const { kind, cell, hand } of actions) if (kind === "place") board = withContent(puzzle, board, cell, hand);
	if (puzzle.rules.hands === 3) for (const { kind, cell, hand } of actions) {
		if (kind !== "eliminate" || !isEntry(puzzle, cell) || handAt(board.cells, cell) !== null) continue;
		board = withNote(board, cell, struckNote({
			...state,
			...board
		}, cell, hand));
	}
	return edited(state, board);
}
function withHint(state) {
	return {
		...state,
		assists: {
			...state.assists,
			hints: state.assists.hints + 1
		}
	};
}
/** The content a cell cycles to: empty, then every hand in play in ascending order, then empty again. */
function nextContent(state, cell) {
	const order = [null, ...handsInPlay(state.puzzle.rules)];
	return order[(order.indexOf(handAt(state.cells, cell)) + 1) % order.length] ?? null;
}
function cycled(state, cell, at) {
	const hand = nextContent(state, cell);
	const run = state.lastCycle;
	const before = state.past.at(-1);
	const joins = run !== null && before !== void 0 && sameCell(run.cell, cell) && at >= run.at && at - run.at <= 1200;
	const next = filled(state, cell, hand, !joins);
	if (next === state) return state;
	if (joins && handAt(before.cells, cell) === hand) return {
		...next,
		notes: before.notes,
		past: state.past.slice(0, -1)
	};
	return {
		...next,
		lastCycle: {
			cell,
			at
		}
	};
}
function restored(state, from) {
	const snapshot = state[from].at(-1);
	if (snapshot === void 0) return state;
	const current = {
		cells: state.cells,
		notes: state.notes
	};
	const next = onBoard(state, snapshot.cells, snapshot.notes);
	return from === "past" ? {
		...next,
		past: state.past.slice(0, -1),
		future: [...state.future, current]
	} : {
		...next,
		past: [...state.past, current],
		future: state.future.slice(0, -1)
	};
}
function withCellChanged(before, action) {
	const state = action.cell === void 0 ? before : withSelection(before, action.cell);
	const cell = action.cell ?? before.selected;
	if (cell === null) return before;
	switch (action.type) {
		case "cycle": return cycled(state, cell, action.at);
		case "place": return filled(state, cell, action.hand);
		case "toggleHand": return filled(state, cell, handAt(state.cells, cell) === action.hand ? null : action.hand);
		case "toggleNote": return noted(state, cell, action.hand);
		case "clear": return cleared(state, cell);
	}
}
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
function gameReducer(state, action) {
	switch (action.type) {
		case "select": return withSelection(state, action.cell);
		case "move": return withSelection(state, moved(state, action.direction));
		case "cycle":
		case "place":
		case "toggleHand":
		case "toggleNote":
		case "clear": return withCellChanged(state, action);
		case "setAutoCandidates": return state.puzzle.rules.hands === 2 || state.autoCandidates === action.on ? state : {
			...state,
			autoCandidates: action.on
		};
		case "undo": return restored(state, "past");
		case "redo": return restored(state, "future");
		case "reset": {
			if (!hasEntries(state) && !hasNotes(state) && state.past.length === 0 && state.future.length === 0) return state;
			const { autoCandidates, selected, assists } = state;
			return {
				...createGame(state.puzzle, state.solution, { autoCandidates }),
				selected,
				assists
			};
		}
		case "check": {
			if (state.status === "solved") return state;
			const assists = {
				...state.assists,
				checks: state.assists.checks + 1
			};
			return {
				...state,
				flagged: findMistakes(state),
				assists
			};
		}
		case "countHint": return state.status === "solved" ? state : withHint(state);
		case "applyHint": return withHintApplied(state, action.actions);
		case "reveal": {
			const hand = handAt(state.solution, action.cell);
			const selected = withSelection(state, action.cell);
			const next = filled(selected, action.cell, hand);
			return next === selected ? state : withHint(next);
		}
	}
}
export { CYCLE_MERGE_MS, MAX_HISTORY, createGame, entryRefusal, findMistakes, gameReducer, hasEntries, hasNotes, isGiven, revealTarget, sameBoard, toBoard };
