import type { Board, Cell, Hand, Puzzle } from "../engine/types.js";
import { handAt, sameCell, type Grid } from "./geometry.js";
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

/** Whether the player has put anything on the board. */
export function hasEntries(state: Pick<GameState, "puzzle" | "cells">): boolean {
  return state.cells.some((row, r) => row.some((hand, c) => hand !== state.puzzle.givens[r]?.[c]));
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
 * The board in the form the engine expects, for `Engine.hint`. Notes are
 * part of the three-hand game only.
 */
export function toBoard(state: Pick<GameState, "puzzle" | "cells" | "notes">): Board {
  const cells = state.cells.map((row) => [...row]);
  if (state.puzzle.rules.hands === 2) return { cells };
  const hands = handsInPlay(state.puzzle.rules);
  const notes = state.notes.map((row) =>
    row.map((mask) => hands.filter((hand) => (mask & (1 << hand)) !== 0)),
  );
  return { cells, notes };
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

/**
 * Starts a game: the board shows the givens of the puzzle and nothing else.
 *
 * Throws when the puzzle and the solution do not belong together: wrong
 * dimensions, a given that differs from the solution, or a solution that
 * breaks a rule. The engine never produces such a pair; the check protects
 * hosts that build puzzles by hand.
 */
export function createGame(puzzle: Puzzle, solution: Hand[][]): GameState {
  checkShape(puzzle, solution);
  const cells = puzzle.givens.map((row) => [...row]);
  return {
    puzzle,
    solution,
    cells,
    notes: puzzle.givens.map((row) => row.map(() => 0)),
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

interface Change {
  cell: Cell;
  hand: Hand | null;
}

/** Whether a change would alter the board: the cell is an entry cell and does not hold that content yet. */
function alters(state: GameState, { cell, hand }: Change): boolean {
  return (
    isInside(state.puzzle, cell) &&
    !isGiven(state.puzzle, cell) &&
    (hand === null || handsInPlay(state.puzzle.rules).includes(hand)) &&
    handAt(state.cells, cell) !== hand
  );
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
 * Applies changes to the board as one edit. With `record`, the board before
 * the edit becomes an undo step and the redo stack is dropped; without it,
 * the edit joins the latest undo step.
 */
function edited(state: GameState, changes: readonly Change[], record: boolean): GameState {
  const effective = changes.filter((change) => alters(state, change));
  if (state.status === "solved" || effective.length === 0) return state;
  let { cells, notes } = state;
  for (const { cell, hand } of effective) {
    cells = replaced(cells, cell, hand);
    if ((notes[cell.row]?.[cell.col] ?? 0) !== 0) notes = replaced(notes, cell, 0);
  }
  const next = onBoard(state, cells, notes);
  if (!record) return next;
  const snapshot: Snapshot = { cells: state.cells, notes: state.notes };
  return { ...next, past: [...state.past, snapshot].slice(-MAX_HISTORY), future: [] };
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
  const change = { cell, hand: nextContent(state, cell) };
  const run = state.lastCycle;
  const before = state.past.at(-1);
  const joins =
    run !== null &&
    before !== undefined &&
    sameCell(run.cell, cell) &&
    at >= run.at &&
    at - run.at <= CYCLE_MERGE_MS;
  const next = edited(state, [change], !joins);
  if (next === state) return state;
  if (joins && handAt(before.cells, cell) === change.hand) {
    // The run has brought the cell back to where it started: nothing to undo.
    return { ...next, past: state.past.slice(0, -1) };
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
export function gameReducer(state: GameState, action: GameAction): GameState {
  switch (action.type) {
    case "select":
      return withSelection(state, action.cell);
    case "move":
      return withSelection(state, moved(state, action.direction));
    case "cycle":
    case "place":
    case "clear": {
      const selected = action.cell === undefined ? state : withSelection(state, action.cell);
      const cell = action.cell ?? state.selected;
      if (cell === null) return state;
      if (action.type === "cycle") return cycled(selected, cell, action.at);
      const hand = action.type === "place" ? action.hand : null;
      return edited(selected, [{ cell, hand }], true);
    }
    case "undo":
      return restored(state, "past");
    case "redo":
      return restored(state, "future");
    case "reset": {
      if (state.past.length === 0 && state.future.length === 0 && !hasEntries(state)) return state;
      const fresh = createGame(state.puzzle, state.solution);
      return { ...fresh, selected: state.selected, assists: state.assists };
    }
    case "check": {
      if (state.status === "solved") return state;
      const assists = { ...state.assists, checks: state.assists.checks + 1 };
      return { ...state, flagged: findMistakes(state), assists };
    }
    case "countHint":
      return state.status === "solved" ? state : withHint(state);
    case "applyHint": {
      const changes = action.actions.flatMap((item) =>
        item.kind === "place" ? [{ cell: item.cell, hand: item.hand }] : [],
      );
      return edited(state, changes, true);
    }
    case "reveal": {
      const hand = handAt(state.solution, action.cell);
      const selected = withSelection(state, action.cell);
      const next = edited(selected, [{ cell: action.cell, hand }], true);
      // Nothing to reveal: a given, a cell that is right already, a solved board.
      return next === selected ? state : withHint(next);
    }
  }
}
