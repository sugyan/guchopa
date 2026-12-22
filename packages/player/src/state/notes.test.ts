import { describe, expect, test } from "vitest";
import type { Cell, Hand, Puzzle } from "../engine/types.js";
import { allFixtures, fixtures } from "../testing/fixtures.js";
import { parseGrid, parsePuzzle } from "../testing/text.js";
import { handAt } from "./geometry.js";
import {
  allHands,
  handsOf,
  maskOf,
  noteRefusal,
  ruledOut,
  shownNote,
  shownNotes,
  struckNote,
  toggledNote,
} from "./notes.js";
import { createGame, gameReducer, toBoard } from "./reducer.js";
import { signAt, violations } from "./rules.js";
import type { GameState } from "./types.js";

const R: Hand = 0;
const P: Hand = 1;
const S: Hand = 2;
const HANDS = [R, P, S] as const;

/** A mask from the letters of its hands: `mask("RS")`. */
const mask = (hands: string) =>
  Array.from(hands).reduce((all, letter) => all | (1 << "RPS".indexOf(letter)), 0);
/** The letters of the hands of a mask, in ascending order. */
const letters = (value: number) =>
  handsOf(value)
    .map((hand) => "RPS"[hand])
    .join("");
const at = (row: number, col: number): Cell => ({ row, col });

/** An empty board with a tie, a win sign and two "differ" signs, which the solution below keeps. */
const plain: Puzzle = parsePuzzle(`
  hands=3
  +-------------+
  | .x. . . . . |
  |             |
  | . . . . . . |
  |             |
  | .=.<. . . . |
  |       x     |
  | . . . . . . |
  |             |
  | . . . . . . |
  |             |
  | . . . . . . |
  +-------------+
`);
const { solution } = fixtures.threeHands6;

/** A game of `plain` with some hands on the board and stored notes by "row,col", as letters. */
function game(
  board: string,
  { auto = false, notes = {} }: { auto?: boolean; notes?: Record<string, string> } = {},
): GameState {
  const cells = parseGrid(board);
  return {
    ...createGame(plain, solution, { autoCandidates: auto }),
    cells,
    notes: cells.map((row, r) => row.map((_, c) => mask(notes[`${r},${c}`] ?? ""))),
  };
}

/** The board of `plain` with the given rows and otherwise empty ones. */
const rows = (filled: Record<number, string>) =>
  Array.from({ length: 6 }, (_, row) => filled[row] ?? "......").join("/");

describe("masks", () => {
  test("hold one bit for every hand", () => {
    expect(HANDS.map(maskOf)).toEqual([1, 2, 4]);
    expect(allHands({ hands: 3 })).toBe(7);
    expect(allHands({ hands: 2 })).toBe(3);
    expect(handsOf(5)).toEqual([R, S]);
    expect(handsOf(0)).toEqual([]);
  });
});

describe("ruledOut", () => {
  const out = (board: string, cell: Cell, puzzle = plain) =>
    letters(ruledOut(puzzle, parseGrid(board), cell));

  test("is nothing on an empty board, whatever the signs", () => {
    for (const row of [0, 1, 2, 3, 4, 5]) {
      for (const col of [0, 1, 2, 3, 4, 5]) expect(out(rows({}), at(row, col))).toBe("");
    }
  });

  test("a hand that the row or the column holds as often as it may", () => {
    expect(out(rows({ 4: "R..R.." }), at(4, 1))).toBe("R");
    expect(out(rows({ 4: "R....." }), at(4, 1))).toBe("");
    expect(out(rows({ 1: ".P....", 4: ".P...." }), at(5, 1))).toBe("P");
    // One hand from the row, another one from the column.
    expect(out(rows({ 0: "..S...", 3: "..S...", 5: "R..R.." }), at(5, 2))).toBe("RS");
  });

  test("a hand that would be the third in a row, wherever the cell lies among the three", () => {
    // On nine cells two equal hands do not use up a line, so this is no question of the count.
    const nine = fixtures.threeClassicEasy9.puzzle;
    const board = (line: string) => [line, ...Array<string>(8).fill(".........")].join("/");
    const turned = (line: string) => Array.from(line, (hand) => `${hand}........`).join("/");
    for (const [line, col, expected] of [
      ["PP.......", 2, "P"],
      ["P.P......", 1, "P"],
      [".PP......", 0, "P"],
      ["......PP.", 8, "P"],
      ["PP.......", 3, ""],
      ["P..P.....", 1, ""],
      ["PS.......", 2, ""],
      ["PP.SS....", 2, "PS"],
    ] as const) {
      expect(out(board(line), at(0, col), nine), line).toBe(expected);
      expect(out(turned(line), at(col, 0), nine), `${line} downwards`).toBe(expected);
    }
  });

  test('the hand of a neighbour behind a "differ" sign, on either side of it', () => {
    expect(out(rows({ 0: "R....." }), at(0, 1))).toBe("R");
    expect(out(rows({ 0: ".S...." }), at(0, 0))).toBe("S");
    expect(out(rows({ 2: "...P.." }), at(3, 3))).toBe("P");
    expect(out(rows({ 3: "...P.." }), at(2, 3))).toBe("P");
  });

  test("nothing that takes a look through an = or a win sign", () => {
    // A filled neighbour decides the cell, and the page leaves that to the player.
    expect(out(rows({ 2: "R....." }), at(2, 1))).toBe("");
    expect(out(rows({ 2: "..P..." }), at(2, 1))).toBe("");
    // The = pair has no room for two more papers, and neither for a third in a row.
    expect(out(rows({ 2: "...P.." }), at(2, 0))).toBe("");
    // The column rules paper out on the left of the = sign, and so it does on the right.
    const column = rows({ 0: "P.....", 5: "P....." });
    expect(out(column, at(2, 0))).toBe("P");
    expect(out(column, at(2, 1))).toBe("");
  });

  test("is what breaks a rule at once, except for the signs that are left to the player", () => {
    const boards: [Puzzle, Hand[][]][] = [
      [plain, solution],
      ...allFixtures.map(({ puzzle, solution: full }): [Puzzle, Hand[][]] => [puzzle, full]),
    ];
    let compared = 0;
    for (const [puzzle, full] of boards) {
      // Parts of the solution, thinned out by a fixed pattern.
      for (const [step, kept] of [
        [3, 1],
        [2, 1],
        [4, 3],
      ] as const) {
        const cells = full.map((row, r) =>
          row.map((hand, c) => ((r * 5 + c * 7) % step < kept ? hand : null)),
        );
        cells.forEach((row, r) => {
          row.forEach((content, c) => {
            if (content !== null) return;
            const broken = HANDS.filter((hand) => hand < puzzle.rules.hands).filter((hand) => {
              const tried = cells.map((line) => [...line]);
              (tried[r] ?? [])[c] = hand;
              return violations(puzzle, tried).some(
                (item) => item.kind !== "sign" || signAt(puzzle, item.edge) === "differ",
              );
            });
            expect(handsOf(ruledOut(puzzle, cells, at(r, c)))).toEqual(broken);
            compared += broken.length;
          });
        });
      }
    }
    expect(compared).toBeGreaterThan(500);
  });
});

describe("what a cell shows", () => {
  const board = rows({ 4: "R..R.." });

  test("without automatic candidates: its stored note, as it is", () => {
    const state = game(board, { notes: { "4,1": "RS", "0,0": "P" } });
    // Rock is ruled out in row 5, but the page does not work that out while the switch is off.
    expect(letters(shownNote(state, at(4, 1)))).toBe("RS");
    expect(letters(shownNote(state, at(0, 0)))).toBe("P");
    expect(shownNote(state, at(4, 2))).toBe(0);
  });

  test("with automatic candidates: the stored note without what the filled cells rule out", () => {
    const state = game(board, { auto: true, notes: { "4,1": "RS", "0,0": "P", "4,4": "R" } });
    expect(letters(shownNote(state, at(4, 1)))).toBe("S");
    expect(letters(shownNote(state, at(0, 0)))).toBe("P");
    // All hands stand in for a note that is not there.
    expect(letters(shownNote(state, at(4, 2)))).toBe("PS");
    expect(letters(shownNote(state, at(1, 1)))).toBe("RPS");
    // The only hand of the note is ruled out: nothing is left.
    expect(shownNote(state, at(4, 4))).toBe(0);
  });

  test("a filled cell shows nothing in either case", () => {
    for (const auto of [false, true]) {
      expect(shownNote(game(board, { auto, notes: { "4,0": "PS" } }), at(4, 0))).toBe(0);
    }
  });

  test("the cells of the two-hand game show nothing", () => {
    const { puzzle, solution: full } = fixtures.easy4;
    const state = { ...createGame(puzzle, full), autoCandidates: true };
    expect(shownNotes(state).flat()).toEqual(Array(16).fill(0));
  });

  test("is what the engine is sent, in both cases", () => {
    for (const auto of [false, true]) {
      const state = game(board, { auto, notes: { "4,1": "RS", "0,0": "P", "4,4": "R" } });
      const { notes = [] } = toBoard(state);
      expect(notes).toHaveLength(6);
      notes.forEach((row, r) => {
        expect(row).toHaveLength(6);
        row.forEach((note, c) => {
          expect(note).toEqual(handsOf(shownNote(state, at(r, c))));
        });
      });
      expect(shownNotes(state)).toEqual(
        state.cells.map((row, r) => row.map((_, c) => shownNote(state, at(r, c)))),
      );
    }
  });
});

describe("a toggle by the player", () => {
  const toggled = (state: GameState, cell: Cell, hand: Hand) =>
    letters(toggledNote(state, cell, hand));

  test("without automatic candidates writes the note hand by hand", () => {
    const cell = at(1, 1);
    expect(toggled(game(rows({})), cell, P)).toBe("P");
    expect(toggled(game(rows({}), { notes: { "1,1": "P" } }), cell, S)).toBe("PS");
    expect(toggled(game(rows({}), { notes: { "1,1": "PS" } }), cell, P)).toBe("S");
    // The last hand can go as well: the cell has no note then.
    expect(toggled(game(rows({}), { notes: { "1,1": "S" } }), cell, S)).toBe("");
    // Nothing is refused, also not a hand that the filled cells rule out.
    const full = game(rows({ 1: "R..R.." }));
    expect(noteRefusal(full, cell, R)).toBeNull();
    expect(toggled(full, cell, R)).toBe("R");
  });

  test("with automatic candidates strikes a hand out and brings it back", () => {
    const cell = at(1, 1);
    const fresh = game(rows({}), { auto: true });
    expect(toggled(fresh, cell, P)).toBe("RS");
    // Back to no note at all, so that nothing is left of it when the switch is turned off.
    expect(toggled(game(rows({}), { auto: true, notes: { "1,1": "RS" } }), cell, P)).toBe("");
    expect(toggled(game(rows({}), { auto: true, notes: { "1,1": "RS" } }), cell, R)).toBe("S");
  });

  test("stores what was struck out and not what the filled cells rule out", () => {
    const state = game(rows({ 1: "R..R.." }), { auto: true });
    // The cell shows paper and scissors. Rock comes back when one of the rocks goes.
    expect(toggled(state, at(1, 1), P)).toBe("RS");
    const struck = gameReducer(state, { type: "toggleNote", cell: at(1, 1), hand: P });
    expect(letters(shownNote(struck, at(1, 1)))).toBe("S");
    const emptied = gameReducer(struck, { type: "clear", cell: at(1, 0) });
    expect(letters(shownNote(emptied, at(1, 1)))).toBe("RS");
  });

  test("never leaves a cell without an automatic candidate", () => {
    const cell = at(1, 1);
    const state = game(rows({ 1: "R..R.." }), { auto: true, notes: { "1,1": "RS" } });
    expect(noteRefusal(state, cell, S)).toBe("last-candidate");
    expect(toggled(state, cell, S)).toBe("RS");
    expect(noteRefusal(state, cell, P)).toBeNull();
    expect(toggled(state, cell, P)).toBe("");
  });

  test("cannot bring back an automatic candidate that is ruled out", () => {
    const state = game(rows({ 1: "R..R.." }), { auto: true });
    expect(noteRefusal(state, at(1, 1), R)).toBe("ruled-out");
    expect(toggled(state, at(1, 1), R)).toBe("");
    // Also where the cell has no candidate left at all, and one can come back.
    const none = game(rows({ 1: "R..R.." }), { auto: true, notes: { "1,1": "R" } });
    expect(shownNote(none, at(1, 1))).toBe(0);
    expect(noteRefusal(none, at(1, 1), R)).toBe("ruled-out");
    expect(noteRefusal(none, at(1, 1), S)).toBeNull();
    expect(toggled(none, at(1, 1), S)).toBe("RS");
  });
});

describe("an elimination of a hint", () => {
  /** What the cell shows after the elimination, with the switch as it is and with the other setting. */
  const after = (state: GameState, cell: Cell, hand: Hand) => {
    const next = gameReducer(state, {
      type: "applyHint",
      actions: [{ kind: "eliminate", cell, hand }],
    });
    expect(next.notes[cell.row]?.[cell.col]).toBe(struckNote(state, cell, hand));
    return [state.autoCandidates, !state.autoCandidates].map((autoCandidates) =>
      letters(shownNote({ ...next, autoCandidates }, cell)),
    );
  };

  test("takes the hand out of the note", () => {
    const cell = at(1, 1);
    expect(after(game(rows({}), { notes: { "1,1": "RPS" } }), cell, R)).toEqual(["PS", "PS"]);
    expect(after(game(rows({}), { notes: { "1,1": "RP" } }), cell, R)).toEqual(["P", "P"]);
    // The note shows the elimination already.
    expect(after(game(rows({}), { notes: { "1,1": "P" } }), cell, R)).toEqual(["P", "P"]);
    expect(after(game(rows({}), { auto: true }), cell, R)).toEqual(["PS", "PS"]);
    expect(after(game(rows({}), { auto: true, notes: { "1,1": "RS" } }), cell, R)).toEqual([
      "S",
      "S",
    ]);
  });

  test("writes the two other hands where there was no note, or only the hand", () => {
    const cell = at(1, 1);
    expect(after(game(rows({})), cell, S)).toEqual(["RP", "RP"]);
    expect(after(game(rows({}), { notes: { "1,1": "S" } }), cell, S)).toEqual(["RP", "RP"]);
    expect(after(game(rows({}), { auto: true, notes: { "1,1": "S" } }), cell, S)).toEqual([
      "RP",
      "RP",
    ]);
  });

  test("replaces a note that hides a hand which the player has struck out by mistake", () => {
    // Rock is ruled out, scissors is struck out, so only paper is shown, and that is wrong.
    const state = game(rows({ 1: "R..R.." }), { auto: true, notes: { "1,1": "RP" } });
    expect(letters(shownNote(state, at(1, 1)))).toBe("P");
    expect(after(state, at(1, 1), P)).toEqual(["S", "RS"]);
  });

  test("shows on every board that agrees with the solution, whatever the note was", () => {
    // Every note, every hand that the solution does not have, both settings, on thinned out boards.
    let looked = 0;
    for (const { puzzle, solution: full } of [fixtures.threeHands6, fixtures.threeMixedHard9]) {
      for (const step of [2, 3, 5]) {
        const cells = full.map((row, r) =>
          row.map((hand, c) =>
            (r * 5 + c * 7) % step === 0 ? hand : handAt(puzzle.givens, at(r, c)),
          ),
        );
        for (const autoCandidates of [false, true]) {
          const base = { ...createGame(puzzle, full, { autoCandidates }), cells };
          for (let note = 0; note < 8; note++) {
            const state = { ...base, notes: cells.map((row) => row.map(() => note)) };
            cells.forEach((row, r) => {
              row.forEach((content, c) => {
                if (content !== null) return;
                for (const hand of HANDS.filter((item) => item !== full[r]?.[c])) {
                  // A hand that the filled cells rule out is never eliminated by a hint.
                  if ((ruledOut(puzzle, cells, at(r, c)) & maskOf(hand)) !== 0) continue;
                  const [now = "", switched = ""] = after(state, at(r, c), hand);
                  expect(now).not.toBe("");
                  expect(now + switched).not.toContain("RPS"[hand]);
                  // Turning the switch off never hides the elimination. Turning it on
                  // does where the player noted only hands that the filled cells rule out.
                  if (autoCandidates) expect(switched).not.toBe("");
                  looked += 1;
                }
              });
            });
          }
        }
      }
    }
    expect(looked).toBeGreaterThan(1000);
  });
});
