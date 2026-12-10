import { describe, expect, test } from "vitest";
import type { Action, Cell, Hand } from "../engine/types.js";
import { fixtures } from "../testing/fixtures.js";
import { parseGrid } from "../testing/text.js";
import {
  createGame,
  CYCLE_MERGE_MS,
  findMistakes,
  gameReducer,
  hasEntries,
  isGiven,
  MAX_HISTORY,
  revealTarget,
  toBoard,
} from "./reducer.js";
import type { GameAction, GameState } from "./types.js";

const R: Hand = 0;
const P: Hand = 1;
const S: Hand = 2;

const { easy4, threeHands6 } = fixtures;
// The 4x4 fixture:     its solution:
//   . . . .              R R P P
//   . R . .              P R P R
//   . . . .              R P R P
//   P . . .              P P R R
const GIVEN: Cell = { row: 1, col: 1 };
const A: Cell = { row: 0, col: 0 };
const B: Cell = { row: 2, col: 3 };

function freeze<T>(value: T): T {
  if (typeof value === "object" && value !== null && !Object.isFrozen(value)) {
    Object.freeze(value);
    Object.values(value).forEach(freeze);
  }
  return value;
}

/** Runs actions through the reducer; every state is frozen, so a mutation would throw. */
function play(state: GameState, ...actions: GameAction[]): GameState {
  return actions.reduce((current, action) => freeze(gameReducer(current, action)), freeze(state));
}

function start(fixture = easy4): GameState {
  return freeze(createGame(fixture.puzzle, fixture.solution));
}

/** The actions that fill every empty cell with its solution, in row-major order. */
function solvingActions(state: GameState): GameAction[] {
  return state.solution.flatMap((row, r) =>
    row.flatMap((hand, c): GameAction[] =>
      state.cells[r]?.[c] === null ? [{ type: "place", cell: { row: r, col: c }, hand }] : [],
    ),
  );
}

const rows = (state: GameState) =>
  state.cells.map((row) => row.map((hand) => (hand === null ? "." : "RPS"[hand])).join(""));

describe("createGame", () => {
  test("starts with the givens and nothing else", () => {
    const state = start();
    expect(rows(state)).toEqual(["....", ".R..", "....", "P..."]);
    expect(state.notes).toEqual(
      parseGrid(".... / .... / .... / ....").map((row) => row.map(() => 0)),
    );
    expect(state).toMatchObject({
      selected: null,
      flagged: [],
      status: "playing",
      past: [],
      future: [],
      assists: { checks: 0, hints: 0 },
      lastCycle: null,
    });
    expect(hasEntries(state)).toBe(false);
  });

  test("does not share its board with the puzzle", () => {
    const state = createGame(easy4.puzzle, easy4.solution);
    expect(state.cells).not.toBe(easy4.puzzle.givens);
    expect(state.cells[0]).not.toBe(easy4.puzzle.givens[0]);
  });

  test("a puzzle without empty cells starts solved", () => {
    const full = { ...easy4.puzzle, givens: easy4.solution };
    expect(createGame(full, easy4.solution).status).toBe("solved");
  });

  test("rejects a puzzle and a solution that do not belong together", () => {
    const { puzzle, solution } = easy4;
    expect(() => createGame(puzzle, solution.slice(1))).toThrow(/square board/);
    expect(() => createGame({ ...puzzle, size: 5 }, solution)).toThrow(/square board/);
    expect(() =>
      createGame({ ...puzzle, signs: { ...puzzle.signs, right: [] } }, solution),
    ).toThrow(/square board/);

    const scissors = puzzle.givens.map((row, r) => (r === 0 ? [S, null, null, null] : row));
    expect(() => createGame({ ...puzzle, givens: scissors }, solution)).toThrow(/not in play/);

    const wrongGiven = puzzle.givens.map((row, r) => (r === 0 ? [P, null, null, null] : row));
    expect(() => createGame({ ...puzzle, givens: wrongGiven }, solution)).toThrow(
      /differs from the solution/,
    );

    const holes = solution.map((row) => row.map((hand) => hand as Hand | null));
    if (holes[0]) holes[0][3] = null;
    expect(() => createGame(puzzle, holes as Hand[][])).toThrow(/empty cell/);

    const tripled = parseGrid("RRRP / PRPR / RPRP / PPRR") as Hand[][];
    expect(() => createGame(puzzle, tripled)).toThrow(/breaks a rule/);
  });
});

describe("select and move", () => {
  test("select chooses a cell or nothing", () => {
    const selected = play(start(), { type: "select", cell: B });
    expect(selected.selected).toEqual(B);
    expect(play(selected, { type: "select", cell: null }).selected).toBeNull();
  });

  test("givens can be selected", () => {
    expect(play(start(), { type: "select", cell: GIVEN }).selected).toEqual(GIVEN);
  });

  test("selecting what is selected already, or a cell off the board, changes nothing", () => {
    const state = play(start(), { type: "select", cell: B });
    expect(gameReducer(state, { type: "select", cell: { ...B } })).toBe(state);
    expect(gameReducer(state, { type: "select", cell: { row: 4, col: 0 } })).toBe(state);
    expect(gameReducer(state, { type: "select", cell: { row: 0, col: -1 } })).toBe(state);
    expect(gameReducer(state, { type: "select", cell: { row: 0.5, col: 1 } })).toBe(state);
    const none = start();
    expect(gameReducer(none, { type: "select", cell: null })).toBe(none);
  });

  test("the first move selects the top left cell", () => {
    expect(play(start(), { type: "move", direction: "down" }).selected).toEqual({ row: 0, col: 0 });
  });

  test("moves go one cell in each direction", () => {
    const from = play(start(), { type: "select", cell: { row: 1, col: 1 } });
    expect(play(from, { type: "move", direction: "up" }).selected).toEqual({ row: 0, col: 1 });
    expect(play(from, { type: "move", direction: "down" }).selected).toEqual({ row: 2, col: 1 });
    expect(play(from, { type: "move", direction: "left" }).selected).toEqual({ row: 1, col: 0 });
    expect(play(from, { type: "move", direction: "right" }).selected).toEqual({ row: 1, col: 2 });
  });

  test("the selection stops at the edges of the board", () => {
    const topLeft = play(start(), { type: "select", cell: { row: 0, col: 0 } });
    expect(gameReducer(topLeft, { type: "move", direction: "up" })).toBe(topLeft);
    expect(gameReducer(topLeft, { type: "move", direction: "left" })).toBe(topLeft);
    const bottomRight = play(start(), { type: "select", cell: { row: 3, col: 3 } });
    expect(gameReducer(bottomRight, { type: "move", direction: "down" })).toBe(bottomRight);
    expect(gameReducer(bottomRight, { type: "move", direction: "right" })).toBe(bottomRight);
  });

  test("selecting and moving never touch the board or the history", () => {
    const initial = start();
    const state = play(
      initial,
      { type: "select", cell: B },
      { type: "move", direction: "up" },
      { type: "select", cell: null },
    );
    expect(state.cells).toBe(initial.cells);
    expect(state.past).toBe(initial.past);
  });
});

describe("cycle", () => {
  test("goes from empty to rock to paper and back to empty with two hands", () => {
    let state = start();
    const seen: (Hand | null)[] = [];
    for (let tap = 0; tap < 4; tap++) {
      state = play(state, { type: "cycle", cell: A, at: tap * 10_000 });
      seen.push(state.cells[0]?.[0] ?? null);
    }
    expect(seen).toEqual([R, P, null, R]);
  });

  test("includes scissors with three hands", () => {
    let state = start(threeHands6);
    const seen: (Hand | null)[] = [];
    for (let tap = 0; tap < 5; tap++) {
      state = play(state, { type: "cycle", cell: A, at: tap * 10_000 });
      seen.push(state.cells[0]?.[0] ?? null);
    }
    expect(seen).toEqual([R, P, S, null, R]);
  });

  test("selects the cell it is given", () => {
    const state = play(start(), { type: "cycle", cell: B, at: 0 });
    expect(state.selected).toEqual(B);
    expect(rows(state)[2]).toBe("...R");
  });

  test("acts on the selected cell when no cell is given", () => {
    const state = play(start(), { type: "select", cell: B }, { type: "cycle", at: 0 });
    expect(rows(state)[2]).toBe("...R");
  });

  test("does nothing without a selection", () => {
    const state = start();
    expect(gameReducer(state, { type: "cycle", at: 0 })).toBe(state);
  });

  test("selects a given but leaves it alone", () => {
    const state = play(start(), { type: "cycle", cell: GIVEN, at: 0 });
    expect(state.selected).toEqual(GIVEN);
    expect(rows(state)).toEqual(["....", ".R..", "....", "P..."]);
    expect(state.past).toEqual([]);
  });
});

describe("merging quick cycles of one cell", () => {
  test("two quick cycles are one undo step", () => {
    const state = play(
      start(),
      { type: "cycle", cell: A, at: 1000 },
      { type: "cycle", cell: A, at: 1000 + CYCLE_MERGE_MS },
    );
    expect(rows(state)[0]).toBe("P...");
    expect(state.past).toHaveLength(1);
    expect(rows(play(state, { type: "undo" }))[0]).toBe("....");
  });

  test("the window is measured from the latest cycle", () => {
    const state = play(
      start(threeHands6),
      { type: "cycle", cell: A, at: 0 },
      { type: "cycle", cell: A, at: 1000 },
      { type: "cycle", cell: A, at: 2000 },
    );
    expect(state.cells[0]?.[0]).toBe(S);
    expect(state.past).toHaveLength(1);
  });

  test("slow cycles are separate undo steps", () => {
    const state = play(
      start(),
      { type: "cycle", cell: A, at: 1000 },
      { type: "cycle", cell: A, at: 1001 + CYCLE_MERGE_MS },
    );
    expect(state.past).toHaveLength(2);
    const undone = play(state, { type: "undo" });
    expect(rows(undone)[0]).toBe("R...");
    expect(rows(play(undone, { type: "undo" }))[0]).toBe("....");
  });

  test("cycles of different cells are separate undo steps", () => {
    const state = play(
      start(),
      { type: "cycle", cell: A, at: 0 },
      { type: "cycle", cell: B, at: 10 },
      { type: "cycle", cell: A, at: 20 },
    );
    expect(state.past).toHaveLength(3);
    expect(rows(state)).toEqual(["P...", ".R..", "...R", "P..."]);
  });

  test("another edit in between ends the run", () => {
    const state = play(
      start(),
      { type: "cycle", cell: A, at: 0 },
      { type: "place", cell: B, hand: P },
      { type: "clear", cell: B },
      { type: "cycle", cell: A, at: 20 },
    );
    expect(state.past).toHaveLength(4);
  });

  test("an undo in between ends the run", () => {
    const state = play(
      start(),
      { type: "cycle", cell: A, at: 0 },
      { type: "undo" },
      { type: "cycle", cell: A, at: 20 },
      { type: "cycle", cell: A, at: 40 },
    );
    expect(rows(state)[0]).toBe("P...");
    expect(state.past).toHaveLength(1);
    expect(rows(play(state, { type: "undo" }))[0]).toBe("....");
  });

  test("selecting and checking in between do not end the run", () => {
    const state = play(
      start(),
      { type: "cycle", cell: A, at: 0 },
      { type: "select", cell: B },
      { type: "check" },
      { type: "cycle", cell: A, at: 500 },
    );
    expect(state.past).toHaveLength(1);
  });

  test("a run that returns to where it started leaves nothing to undo", () => {
    const state = play(
      start(),
      { type: "place", cell: B, hand: P },
      { type: "cycle", cell: A, at: 0 },
      { type: "cycle", cell: A, at: 100 },
      { type: "cycle", cell: A, at: 200 },
    );
    expect(rows(state)).toEqual(["....", ".R..", "...P", "P..."]);
    expect(state.past).toHaveLength(1);
    expect(state.lastCycle).toBeNull();
    // The next cycle starts a new run with its own undo step.
    const again = play(state, { type: "cycle", cell: A, at: 300 });
    expect(again.past).toHaveLength(2);
    expect(rows(play(again, { type: "undo" }))[0]).toBe("....");
  });

  test("a clock that runs backwards never merges", () => {
    const state = play(
      start(),
      { type: "cycle", cell: A, at: 5000 },
      { type: "cycle", cell: A, at: 4000 },
    );
    expect(state.past).toHaveLength(2);
  });

  test("the first cycle of a run drops the redo stack, later ones keep the history as it is", () => {
    const state = play(
      start(),
      { type: "place", cell: B, hand: P },
      { type: "undo" },
      { type: "cycle", cell: A, at: 0 },
      { type: "cycle", cell: A, at: 10 },
    );
    expect(state.future).toEqual([]);
    expect(state.past).toHaveLength(1);
  });
});

describe("place and clear", () => {
  test("place puts a hand into the given cell and selects it", () => {
    const state = play(start(), { type: "place", cell: B, hand: P });
    expect(rows(state)[2]).toBe("...P");
    expect(state.selected).toEqual(B);
    expect(hasEntries(state)).toBe(true);
  });

  test("place and clear act on the selection when no cell is given", () => {
    const placed = play(start(), { type: "select", cell: A }, { type: "place", hand: R });
    expect(rows(placed)[0]).toBe("R...");
    expect(rows(play(placed, { type: "clear" }))[0]).toBe("....");
  });

  test("placing the hand a cell already holds changes nothing", () => {
    const state = play(start(), { type: "place", cell: A, hand: R });
    expect(gameReducer(state, { type: "place", cell: A, hand: R })).toBe(state);
  });

  test("a place replaces the other hand", () => {
    const state = play(
      start(),
      { type: "place", cell: A, hand: R },
      { type: "place", cell: A, hand: P },
    );
    expect(rows(state)[0]).toBe("P...");
    expect(state.past).toHaveLength(2);
  });

  test("scissors cannot be placed in the two-hand game", () => {
    const state = start();
    expect(gameReducer(state, { type: "place", cell: A, hand: S }).cells).toBe(state.cells);
    const three = play(start(threeHands6), { type: "place", cell: A, hand: S });
    expect(three.cells[0]?.[0]).toBe(S);
  });

  test("clearing an empty cell changes nothing", () => {
    const state = play(start(), { type: "select", cell: A });
    expect(gameReducer(state, { type: "clear" })).toBe(state);
  });

  test("without a selection nothing happens", () => {
    const state = start();
    expect(gameReducer(state, { type: "place", hand: R })).toBe(state);
    expect(gameReducer(state, { type: "clear" })).toBe(state);
  });

  test("cells off the board are ignored", () => {
    const state = start();
    expect(gameReducer(state, { type: "place", cell: { row: 9, col: 9 }, hand: R })).toBe(state);
  });
});

describe("givens", () => {
  test("no action changes a given", () => {
    const actions: GameAction[] = [
      { type: "cycle", cell: GIVEN, at: 0 },
      { type: "place", cell: GIVEN, hand: P },
      { type: "clear", cell: GIVEN },
      { type: "applyHint", actions: [{ kind: "place", cell: GIVEN, hand: P }] },
      { type: "reveal", cell: GIVEN },
      { type: "select", cell: GIVEN },
      { type: "cycle", at: 5000 },
      { type: "place", hand: P },
      { type: "clear" },
      { type: "check" },
      { type: "undo" },
      { type: "redo" },
      { type: "reset" },
    ];
    let state = start();
    for (const action of actions) {
      state = play(state, action);
      expect(state.cells[GIVEN.row]?.[GIVEN.col], action.type).toBe(R);
      expect(state.cells[3]?.[0], action.type).toBe(P);
    }
    expect(state.past).toEqual([]);
    expect(isGiven(easy4.puzzle, GIVEN)).toBe(true);
    expect(isGiven(easy4.puzzle, A)).toBe(false);
  });
});

describe("undo and redo", () => {
  test("undo steps back through the edits and redo forward again", () => {
    const state = play(
      start(),
      { type: "place", cell: A, hand: R },
      { type: "place", cell: B, hand: P },
      { type: "clear", cell: A },
    );
    const history = [rows(state)];
    let current = state;
    for (let step = 0; step < 3; step++) {
      current = play(current, { type: "undo" });
      history.push(rows(current));
    }
    expect(history).toEqual([
      ["....", ".R..", "...P", "P..."],
      ["R...", ".R..", "...P", "P..."],
      ["R...", ".R..", "....", "P..."],
      ["....", ".R..", "....", "P..."],
    ]);
    expect(current.past).toEqual([]);
    expect(current.future).toHaveLength(3);
    for (let step = 0; step < 3; step++) current = play(current, { type: "redo" });
    expect(rows(current)).toEqual(rows(state));
    expect(current.future).toEqual([]);
    expect(current.past).toHaveLength(3);
  });

  test("undo and redo with nothing to do change nothing", () => {
    const state = start();
    expect(gameReducer(state, { type: "undo" })).toBe(state);
    expect(gameReducer(state, { type: "redo" })).toBe(state);
  });

  test("a new edit drops the redo stack", () => {
    const state = play(
      start(),
      { type: "place", cell: A, hand: R },
      { type: "undo" },
      { type: "place", cell: B, hand: P },
    );
    expect(state.future).toEqual([]);
    expect(gameReducer(state, { type: "redo" })).toBe(state);
  });

  test("the history is capped", () => {
    let state = start();
    for (let edit = 0; edit < MAX_HISTORY + 25; edit++) {
      state = play(state, { type: "place", cell: A, hand: edit % 2 === 0 ? R : P });
    }
    expect(state.past).toHaveLength(MAX_HISTORY);
    // The oldest steps are gone: undoing everything does not reach the empty board.
    for (let step = 0; step < MAX_HISTORY; step++) state = play(state, { type: "undo" });
    expect(state.past).toEqual([]);
    expect(state.cells[0]?.[0]).not.toBeNull();
  });
});

describe("check", () => {
  // The first row of the solution is R R P P.
  const mistakes: GameAction[] = [
    { type: "place", cell: { row: 0, col: 3 }, hand: R },
    { type: "place", cell: { row: 0, col: 0 }, hand: R },
    { type: "place", cell: { row: 0, col: 1 }, hand: P },
  ];

  test("flags the entries that differ from the solution, in row-major order", () => {
    const state = play(start(), ...mistakes, { type: "check" });
    expect(state.flagged).toEqual([
      { row: 0, col: 1 },
      { row: 0, col: 3 },
    ]);
    expect(state.assists).toEqual({ checks: 1, hints: 0 });
    expect(findMistakes(state)).toEqual(state.flagged);
  });

  test("finds nothing on a board without mistakes, and still counts", () => {
    const state = play(
      start(),
      { type: "place", cell: A, hand: R },
      { type: "check" },
      { type: "check" },
    );
    expect(state.flagged).toEqual([]);
    expect(state.assists.checks).toBe(2);
  });

  test("is no edit: nothing to undo", () => {
    const state = play(start(), ...mistakes, { type: "check" });
    expect(state.past).toHaveLength(3);
  });

  test("editing a flagged cell removes its flag and no other", () => {
    const checked = play(start(), ...mistakes, { type: "check" });
    const cycled = play(checked, { type: "cycle", cell: { row: 0, col: 1 }, at: 0 });
    expect(cycled.flagged).toEqual([{ row: 0, col: 3 }]);
    const cleared = play(checked, { type: "clear", cell: { row: 0, col: 3 } });
    expect(cleared.flagged).toEqual([{ row: 0, col: 1 }]);
    const elsewhere = play(checked, { type: "place", cell: B, hand: P });
    expect(elsewhere.flagged).toEqual(checked.flagged);
  });

  test("an undo removes the flags of the cells it changes", () => {
    const checked = play(start(), ...mistakes, { type: "check" });
    const undone = play(checked, { type: "undo" });
    expect(rows(undone)[0]).toBe("R..R");
    expect(undone.flagged).toEqual([{ row: 0, col: 3 }]);
    // Redoing brings the wrong entry back, but not its flag.
    expect(play(undone, { type: "redo" }).flagged).toEqual([{ row: 0, col: 3 }]);
  });

  test("a later check replaces the flags", () => {
    const state = play(
      start(),
      ...mistakes,
      { type: "check" },
      { type: "place", cell: { row: 0, col: 1 }, hand: R },
      { type: "place", cell: B, hand: R },
      { type: "check" },
    );
    expect(state.flagged).toEqual([{ row: 0, col: 3 }, B]);
  });
});

describe("solving", () => {
  test("the board is solved when every cell equals the solution", () => {
    const actions = solvingActions(start());
    const almost = play(start(), ...actions.slice(0, -1));
    expect(almost.status).toBe("playing");
    const solved = play(almost, ...actions.slice(-1));
    expect(solved.status).toBe("solved");
    expect(solved.cells).toEqual(easy4.solution);
  });

  test("a full board with a mistake is not solved", () => {
    const actions = solvingActions(start());
    const full = play(start(), ...actions.slice(0, -1), {
      type: "place",
      cell: { row: 3, col: 3 },
      hand: P,
    });
    expect(full.cells.flat()).not.toContain(null);
    expect(full.status).toBe("playing");
    expect(play(full, { type: "cycle", cell: { row: 3, col: 3 }, at: 0 }).status).toBe("playing");
    expect(play(full, { type: "place", cell: { row: 3, col: 3 }, hand: R }).status).toBe("solved");
  });

  test("a solved board ignores edits, checks, hints and reveals", () => {
    const solved = play(start(), ...solvingActions(start()));
    for (const action of [
      { type: "cycle", cell: A, at: 99_999 },
      { type: "place", cell: A, hand: P },
      { type: "clear", cell: A },
      { type: "check" },
      { type: "countHint" },
      { type: "applyHint", actions: [{ kind: "place", cell: A, hand: P }] },
      { type: "reveal", cell: A },
    ] satisfies GameAction[]) {
      const next = play(solved, action);
      expect(next.cells, action.type).toBe(solved.cells);
      expect(next.assists, action.type).toBe(solved.assists);
      expect(next.past, action.type).toBe(solved.past);
      expect(next.status, action.type).toBe("solved");
    }
    // The selection still moves.
    expect(play(solved, { type: "select", cell: B }).selected).toEqual(B);
  });

  test("undo reopens a solved board and redo solves it again", () => {
    const solved = play(start(), ...solvingActions(start()));
    const reopened = play(solved, { type: "undo" });
    expect(reopened.status).toBe("playing");
    expect(play(reopened, { type: "redo" }).status).toBe("solved");
    expect(play(reopened, { type: "place", cell: { row: 3, col: 3 }, hand: P }).status).toBe(
      "playing",
    );
  });

  test("reset reopens a solved board", () => {
    const solved = play(start(), ...solvingActions(start()));
    const reset = play(solved, { type: "reset" });
    expect(reset.status).toBe("playing");
    expect(rows(reset)).toEqual(["....", ".R..", "....", "P..."]);
  });
});

describe("reset", () => {
  test("removes every entry, the history and the flags, and keeps the selection and the assists", () => {
    const state = play(
      start(),
      { type: "place", cell: A, hand: P },
      { type: "place", cell: B, hand: P },
      { type: "undo" },
      { type: "check" },
      { type: "reset" },
    );
    expect(rows(state)).toEqual(["....", ".R..", "....", "P..."]);
    expect(state).toMatchObject({
      flagged: [],
      past: [],
      future: [],
      selected: B,
      assists: { checks: 1, hints: 0 },
      lastCycle: null,
    });
  });

  test("changes nothing on a fresh board", () => {
    const state = play(start(), { type: "select", cell: A });
    expect(gameReducer(state, { type: "reset" })).toBe(state);
  });

  test("forgets the history even when the board shows no entry", () => {
    const state = play(
      start(),
      { type: "place", cell: A, hand: P },
      { type: "undo" },
      { type: "reset" },
    );
    expect(state.future).toEqual([]);
  });
});

describe("hints", () => {
  const actions: Action[] = [
    { kind: "place", cell: { row: 0, col: 0 }, hand: R },
    { kind: "place", cell: { row: 2, col: 0 }, hand: R },
    { kind: "eliminate", cell: { row: 2, col: 2 }, hand: P },
  ];

  test("countHint counts a hint and touches nothing else", () => {
    const before = start();
    const state = play(before, { type: "countHint" }, { type: "countHint" });
    expect(state.assists).toEqual({ checks: 0, hints: 2 });
    expect(state.cells).toBe(before.cells);
    expect(state.past).toEqual([]);
  });

  test("applyHint applies every placement as one undo step, without counting", () => {
    const state = play(start(), { type: "applyHint", actions });
    expect(rows(state)).toEqual(["R...", ".R..", "R...", "P..."]);
    expect(state.past).toHaveLength(1);
    expect(state.assists).toEqual({ checks: 0, hints: 0 });
    expect(rows(play(state, { type: "undo" }))).toEqual(["....", ".R..", "....", "P..."]);
  });

  test("applyHint leaves eliminations to the three-hand game", () => {
    const state = play(start(), { type: "applyHint", actions });
    expect(state.cells[2]?.[2]).toBeNull();
    expect(state.notes[2]?.[2]).toBe(0);
  });

  test("applyHint removes the flags of the cells it fills", () => {
    const state = play(
      start(),
      { type: "place", cell: { row: 0, col: 0 }, hand: P },
      { type: "check" },
      { type: "applyHint", actions },
    );
    expect(state.flagged).toEqual([]);
    expect(state.cells[0]?.[0]).toBe(R);
  });

  test("applyHint with nothing left to place changes nothing", () => {
    const state = play(start(), { type: "applyHint", actions });
    expect(gameReducer(state, { type: "applyHint", actions })).toBe(state);
  });

  test("applyHint can solve the board", () => {
    const state = start();
    const whole = solvingActions(state).flatMap((action): Action[] =>
      action.type === "place" && action.cell
        ? [{ kind: "place", cell: action.cell, hand: action.hand }]
        : [],
    );
    expect(play(state, { type: "applyHint", actions: whole }).status).toBe("solved");
  });
});

describe("reveal", () => {
  test("fills the cell from the solution as one undo step, selects it and counts a hint", () => {
    const state = play(start(), { type: "reveal", cell: B });
    expect(rows(state)).toEqual(["....", ".R..", "...P", "P..."]);
    expect(state.selected).toEqual(B);
    expect(state.assists).toEqual({ checks: 0, hints: 1 });
    expect(rows(play(state, { type: "undo" }))).toEqual(["....", ".R..", "....", "P..."]);
  });

  test("replaces a wrong entry", () => {
    const state = play(start(), { type: "place", cell: A, hand: P }, { type: "reveal", cell: A });
    expect(state.cells[0]?.[0]).toBe(R);
  });

  test("changes nothing for a given, a cell that is right already or a cell off the board", () => {
    const state = play(start(), { type: "place", cell: A, hand: R });
    for (const cell of [GIVEN, A, { row: 9, col: 0 }]) {
      expect(gameReducer(state, { type: "reveal", cell })).toBe(state);
    }
  });
});

describe("revealTarget", () => {
  test("is the selected cell when it is empty", () => {
    expect(revealTarget(play(start(), { type: "select", cell: B }))).toEqual(B);
  });

  test("is the first empty cell when nothing is selected or the selection is filled", () => {
    expect(revealTarget(start())).toEqual({ row: 0, col: 0 });
    expect(revealTarget(play(start(), { type: "select", cell: GIVEN }))).toEqual({
      row: 0,
      col: 0,
    });
    const state = play(start(), { type: "place", cell: A, hand: R });
    expect(revealTarget(state)).toEqual({ row: 0, col: 1 });
  });

  test("is nothing on a full board", () => {
    expect(revealTarget(play(start(), ...solvingActions(start())))).toBeNull();
  });
});

describe("toBoard", () => {
  test("gives the engine a copy of the cells, without notes in the two-hand game", () => {
    const state = play(start(), { type: "place", cell: A, hand: P });
    const board = toBoard(state);
    expect(board).toEqual({ cells: parseGrid("P... / .R.. / .... / P...") });
    expect(board.cells).not.toBe(state.cells);
    expect(board.cells[0]).not.toBe(state.cells[0]);
  });

  test("lists the notes of every cell in the three-hand game", () => {
    const state = start(threeHands6);
    const noted = {
      ...state,
      notes: state.notes.map((row, r) => row.map((mask, c) => (r === 0 && c === 1 ? 0b101 : mask))),
    };
    const board = toBoard(noted);
    expect(board.cells).toEqual(threeHands6.puzzle.givens);
    expect(board.notes?.[0]?.[1]).toEqual([R, S]);
    expect(board.notes?.[0]?.[0]).toEqual([]);
    expect(board.notes).toHaveLength(6);
  });

  test("filling a cell drops its notes", () => {
    const state = start(threeHands6);
    const noted = {
      ...state,
      notes: state.notes.map((row, r) => row.map((mask, c) => (r === 0 && c === 1 ? 0b011 : mask))),
    };
    const placed = play(noted, { type: "place", cell: { row: 0, col: 1 }, hand: P });
    expect(placed.notes[0]?.[1]).toBe(0);
    // Undo brings the notes back with the empty cell.
    expect(play(placed, { type: "undo" }).notes[0]?.[1]).toBe(0b011);
  });
});
