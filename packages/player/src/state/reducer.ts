import type { Action, Board, Cell, Hand, Puzzle } from "../engine/types.js";
import { handAt, sameCell, type Grid } from "./geometry.js";
import { handsOf, noteRefusal, shownNotes, struckNote, toggledNote } from "./notes.js";
import type { NoteRefusal } from "./notes.js";
import { handsInPlay, violations } from "./rules.js";
import type { Direction, GameAction, GameState, Snapshot } from "./types.js";

/** How many undo steps a game remembers; older steps are dropped. */
export const MAX_HISTORY = 200;

/**
 * Cycles of one cell that follow each other within this many milliseconds
 * count as a single edit: tapping a cell twice to reach the second hand is
 * one undo step.
 */
export const CYCLE_MERGE_MS = 1200;

/** Whether the puzzle gives the hand of a cell, so that it can never change. */
export function isGiven(puzzle: Puzzle, cell: Cell): boolean {
  return handAt(puzzle.givens, cell) !== null;
}

function isInside(puzzle: Puzzle, cell: Cell): boolean {
  const inRange = (index: number) => Number.isInteger(index) && index >= 0 && index < puzzle.size;
  return inRange(cell.row) && inRange(cell.col);
}

function isSolution(cells: Grid, solution: Grid): boolean {
  return solution.every((row, r) => row.every((hand, c) => cells[r]?.[c] === hand));
}

/** The entries that differ from the solution, in row-major order. Givens and empty cells never count. */
export function findMistakes(state: Pick<GameState, "puzzle" | "solution" | "cells">): Cell[] {
  const mistakes: Cell[] = [];
  state.cells.forEach((row, r) => {
    row.forEach((hand, c) => {
      const cell = { row: r, col: c };
      if (hand !== null && !isGiven(state.puzzle, cell) && hand !== handAt(state.solution, cell)) {
        mistakes.push(cell);
      }
    });
  });
  return mistakes;
}

/** Whether the player has put a hand on the board. Notes are no entries; see `hasNotes`. */
export function hasEntries(state: Pick<GameState, "puzzle" | "cells">): boolean {
  return state.cells.some((row, r) => row.some((hand, c) => hand !== state.puzzle.givens[r]?.[c]));
}

/** Whether a cell has a note, written by the player or by an accepted hint. */
export function hasNotes(state: Pick<GameState, "notes">): boolean {
  return state.notes.some((row) => row.some((note) => note !== 0));
}

/**
 * Whether two states of one game show the same board: the same hands and the
 * same candidates. A hint belongs to the board that it was asked for, so it
 * is out of date as soon as this is false.
 */
export function sameBoard(a: GameState, b: GameState): boolean {
  return a.cells === b.cells && a.notes === b.notes && a.autoCandidates === b.autoCandidates;
}

/** Why an entry does nothing to the selected cell. */
export type EntryRefusal =
  /** The board is solved, and nothing on it changes until that is undone. */
  | "solved"
  | "nothing-selected"
  /** The puzzle gives the hand of the cell. */
  | "given"
  /** The cell holds a hand, and only an empty cell has a note. */
  | "filled"
  /** The cell holds neither a hand nor a note. */
  | "nothing-to-erase"
  | NoteRefusal;

/**
 * Why a hand does nothing to the selected cell, or `null` when it can be
 * entered: with `noting` as a part of the note of the cell (`toggleNote`),
 * otherwise as its content (`toggleHand`). `null` in place of the hand asks
 * the same about erasing (`clear`).
 */
export function entryRefusal(
  state: GameState,
  hand: Hand | null,
  noting: boolean,
): EntryRefusal | null {
  const cell = state.selected;
  if (state.status === "solved") return "solved";
  if (cell === null) return "nothing-selected";
  if (isGiven(state.puzzle, cell)) return "given";
  const isEmpty = handAt(state.cells, cell) === null;
  if (hand === null) {
    return isEmpty && state.notes[cell.row]?.[cell.col] === 0 ? "nothing-to-erase" : null;
  }
  if (!noting) return null;
  return isEmpty ? noteRefusal(state, cell, hand) : "filled";
}

/**
 * The cell that a reveal fills when no technique finds a step: the selected
 * cell when it is empty, otherwise the first empty cell in row-major order.
 * `null` on a full board.
 */
export function revealTarget(state: Pick<GameState, "cells" | "selected">): Cell | null {
  if (state.selected !== null && handAt(state.cells, state.selected) === null) {
    return state.selected;
  }
  for (const [row, hands] of state.cells.entries()) {
    const col = hands.indexOf(null);
    if (col !== -1) return { row, col };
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
export function toBoard(
  state: Pick<GameState, "puzzle" | "cells" | "notes" | "autoCandidates">,
): Board {
  const cells = state.cells.map((row) => [...row]);
  if (state.puzzle.rules.hands === 2) return { cells };
  return { cells, notes: shownNotes(state).map((row) => row.map(handsOf)) };
}

function checkShape(puzzle: Puzzle, solution: Hand[][]): void {
  const { size } = puzzle;
  const fits = (grid: readonly (readonly unknown[])[], rows: number, cols: number) =>
    grid.length === rows && grid.every((row) => row.length === cols);
  if (
    !Number.isInteger(size) ||
    size < 2 ||
    !fits(puzzle.givens, size, size) ||
    !fits(puzzle.signs.right, size, size - 1) ||
    !fits(puzzle.signs.down, size - 1, size) ||
    !fits(solution, size, size)
  ) {
    throw new Error("guchopa: the puzzle and its solution do not form a square board");
  }
  const inPlay = (hand: Hand | null) => hand === null || handsInPlay(puzzle.rules).includes(hand);
  if (!puzzle.givens.every((row) => row.every(inPlay))) {
    throw new Error("guchopa: a given holds a hand that is not in play");
  }
  if (
    !puzzle.givens.every((row, r) =>
      row.every((hand, c) => hand === null || hand === solution[r]?.[c]),
    )
  ) {
    throw new Error("guchopa: a given differs from the solution");
  }
  if (
    !solution.every((row) => row.every((hand) => (hand as Hand | null) !== null && inPlay(hand)))
  ) {
    throw new Error("guchopa: the solution has an empty cell or a hand that is not in play");
  }
  if (violations(puzzle, solution).length > 0) {
    throw new Error("guchopa: the solution breaks a rule of the puzzle");
  }
}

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
export function createGame(
  puzzle: Puzzle,
  solution: Hand[][],
  { autoCandidates = false }: GameOptions = {},
): GameState {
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
    assists: { checks: 0, hints: 0 },
    lastCycle: null,
  };
}

function withSelection(state: GameState, cell: Cell | null): GameState {
  const unchanged =
    cell === null
      ? state.selected === null
      : state.selected !== null && sameCell(state.selected, cell);
  if (unchanged || (cell !== null && !isInside(state.puzzle, cell))) return state;
  return { ...state, selected: cell };
}

function moved(state: GameState, direction: Direction): Cell {
  if (state.selected === null) return { row: 0, col: 0 };
  const last = state.puzzle.size - 1;
  const { row, col } = state.selected;
  switch (direction) {
    case "up":
      return { row: Math.max(row - 1, 0), col };
    case "down":
      return { row: Math.min(row + 1, last), col };
    case "left":
      return { row, col: Math.max(col - 1, 0) };
    case "right":
      return { row, col: Math.min(col + 1, last) };
  }
}

/** Whether a cell can be filled: it lies on the board and is not a given. */
function isEntry(puzzle: Puzzle, cell: Cell): boolean {
  return isInside(puzzle, cell) && !isGiven(puzzle, cell);
}

/** The grid with one cell replaced; rows that do not change are shared. */
function replaced<T>(grid: readonly T[][], cell: Cell, value: T): T[][] {
  return grid.map((row, r) =>
    r === cell.row ? row.map((old, c) => (c === cell.col ? value : old)) : row,
  );
}

/**
 * The state after a move to another board: the flags of cells whose content
 * changed are dropped, and the status follows the new board.
 */
function onBoard(state: GameState, cells: (Hand | null)[][], notes: number[][]): GameState {
  return {
    ...state,
    cells,
    notes,
    flagged: state.flagged.filter((cell) => handAt(cells, cell) === handAt(state.cells, cell)),
    status: isSolution(cells, state.solution) ? "solved" : "playing",
    lastCycle: null,
  };
}

/**
 * The board with another content in one cell. A hand clears the note of its
 * cell. The cells and the notes are those of the given board when nothing
 * changes: the cell is no entry cell, the hand is not in play, or the cell
 * has that content already.
 */
function withContent(
  puzzle: Puzzle,
  { cells, notes }: Snapshot,
  cell: Cell,
  hand: Hand | null,
): Snapshot {
  const allowed =
    isEntry(puzzle, cell) && (hand === null || handsInPlay(puzzle.rules).includes(hand));
  if (!allowed || handAt(cells, cell) === hand) return { cells, notes };
  return {
    cells: replaced(cells, cell, hand),
    notes: (notes[cell.row]?.[cell.col] ?? 0) === 0 ? notes : replaced(notes, cell, 0),
  };
}

/** The board with another note in one cell. The notes are the given ones when the cell has that note already. */
function withNote({ cells, notes }: Snapshot, cell: Cell, note: number): Snapshot {
  return {
    cells,
    notes: notes[cell.row]?.[cell.col] === note ? notes : replaced(notes, cell, note),
  };
}

/**
 * The state after an edit that leads to another board. With `record`, the
 * board before the edit becomes an undo step and the redo stack is dropped;
 * without it, the edit joins the latest undo step.
 */
function edited(state: GameState, { cells, notes }: Snapshot, record = true): GameState {
  if (state.status === "solved" || (cells === state.cells && notes === state.notes)) return state;
  const next = onBoard(state, cells, notes);
  if (!record) return next;
  const snapshot: Snapshot = { cells: state.cells, notes: state.notes };
  return { ...next, past: [...state.past, snapshot].slice(-MAX_HISTORY), future: [] };
}

/** The state after a new content of one cell. */
function filled(state: GameState, cell: Cell, hand: Hand | null, record = true): GameState {
  return edited(state, withContent(state.puzzle, state, cell, hand), record);
}

/** The state after the player has toggled a hand in the note of a cell, which has to be empty. */
function noted(state: GameState, cell: Cell, hand: Hand): GameState {
  const possible =
    state.puzzle.rules.hands === 3 &&
    isEntry(state.puzzle, cell) &&
    handAt(state.cells, cell) === null;
  return possible ? edited(state, withNote(state, cell, toggledNote(state, cell, hand))) : state;
}

/** The state after `clear`: a filled cell loses its hand and an empty one its note. */
function cleared(state: GameState, cell: Cell): GameState {
  if (!isEntry(state.puzzle, cell)) return state;
  return handAt(state.cells, cell) === null
    ? edited(state, withNote(state, cell, 0))
    : filled(state, cell, null);
}

/**
 * The state after an accepted hint. The placements come first: an
 * elimination is to be seen in the note of its cell afterwards, and what the
 * cell shows depends on the hands on the board.
 */
function withHintApplied(state: GameState, actions: readonly Action[]): GameState {
  const { puzzle } = state;
  let board: Snapshot = state;
  for (const { kind, cell, hand } of actions) {
    if (kind === "place") board = withContent(puzzle, board, cell, hand);
  }
  if (puzzle.rules.hands === 3) {
    for (const { kind, cell, hand } of actions) {
      if (kind !== "eliminate" || !isEntry(puzzle, cell) || handAt(board.cells, cell) !== null) {
        continue;
      }
      board = withNote(board, cell, struckNote({ ...state, ...board }, cell, hand));
    }
  }
  return edited(state, board);
}

function withHint(state: GameState): GameState {
  return { ...state, assists: { ...state.assists, hints: state.assists.hints + 1 } };
}

/** The content a cell cycles to: empty, then every hand in play in ascending order, then empty again. */
function nextContent(state: GameState, cell: Cell): Hand | null {
  const order: (Hand | null)[] = [null, ...handsInPlay(state.puzzle.rules)];
  return order[(order.indexOf(handAt(state.cells, cell)) + 1) % order.length] ?? null;
}

function cycled(state: GameState, cell: Cell, at: number): GameState {
  const hand = nextContent(state, cell);
  const run = state.lastCycle;
  const before = state.past.at(-1);
  const joins =
    run !== null &&
    before !== undefined &&
    sameCell(run.cell, cell) &&
    at >= run.at &&
    at - run.at <= CYCLE_MERGE_MS;
  const next = filled(state, cell, hand, !joins);
  if (next === state) return state;
  if (joins && handAt(before.cells, cell) === hand) {
    // The run has brought the cell back to where it started, with the note
    // that it had then: nothing to undo.
    return { ...next, notes: before.notes, past: state.past.slice(0, -1) };
  }
  return { ...next, lastCycle: { cell, at } };
}

function restored(state: GameState, from: "past" | "future"): GameState {
  const snapshot = state[from].at(-1);
  if (snapshot === undefined) return state;
  const current: Snapshot = { cells: state.cells, notes: state.notes };
  const next = onBoard(state, snapshot.cells, snapshot.notes);
  return from === "past"
    ? { ...next, past: state.past.slice(0, -1), future: [...state.future, current] }
    : { ...next, past: [...state.past, current], future: state.future.slice(0, -1) };
}

/** The actions that change one cell: the given one, which they select, or else the selected one. */
type CellAction = Extract<
  GameAction,
  { type: "cycle" | "place" | "toggleHand" | "toggleNote" | "clear" }
>;

function withCellChanged(before: GameState, action: CellAction): GameState {
  const state = action.cell === undefined ? before : withSelection(before, action.cell);
  const cell = action.cell ?? before.selected;
  if (cell === null) return before;
  switch (action.type) {
    case "cycle":
      return cycled(state, cell, action.at);
    case "place":
      return filled(state, cell, action.hand);
    case "toggleHand":
      return filled(state, cell, handAt(state.cells, cell) === action.hand ? null : action.hand);
    case "toggleNote":
      return noted(state, cell, action.hand);
    case "clear":
      return cleared(state, cell);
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
export function gameReducer(state: GameState, action: GameAction): GameState {
  switch (action.type) {
    case "select":
      return withSelection(state, action.cell);
    case "move":
      return withSelection(state, moved(state, action.direction));
    case "cycle":
    case "place":
    case "toggleHand":
    case "toggleNote":
    case "clear":
      return withCellChanged(state, action);
    case "setAutoCandidates":
      return state.puzzle.rules.hands === 2 || state.autoCandidates === action.on
        ? state
        : { ...state, autoCandidates: action.on };
    case "undo":
      return restored(state, "past");
    case "redo":
      return restored(state, "future");
    case "reset": {
      const fresh = !hasEntries(state) && !hasNotes(state);
      if (fresh && state.past.length === 0 && state.future.length === 0) return state;
      const { autoCandidates, selected, assists } = state;
      return { ...createGame(state.puzzle, state.solution, { autoCandidates }), selected, assists };
    }
    case "check": {
      if (state.status === "solved") return state;
      const assists = { ...state.assists, checks: state.assists.checks + 1 };
      return { ...state, flagged: findMistakes(state), assists };
    }
    case "countHint":
      return state.status === "solved" ? state : withHint(state);
    case "applyHint":
      return withHintApplied(state, action.actions);
    case "reveal": {
      const hand = handAt(state.solution, action.cell);
      const selected = withSelection(state, action.cell);
      const next = filled(selected, action.cell, hand);
      // Nothing to reveal: a given, a cell that is right already, a solved board.
      return next === selected ? state : withHint(next);
    }
  }
}
