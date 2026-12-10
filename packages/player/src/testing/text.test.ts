import { describe, expect, test } from "vitest";
import { parseGrid, parsePuzzle, parseSolution } from "./text.js";

describe("parseGrid", () => {
  test("reads rows separated by slashes or line breaks", () => {
    const expected = [
      [0, 1, null],
      [null, 2, 0],
      [1, null, null],
    ];
    expect(parseGrid("RP. / .SR / P..")).toEqual(expected);
    expect(parseGrid("\n  R P .\n  . S R\n  P . .\n")).toEqual(expected);
  });

  test("rejects unknown cells and ragged rows", () => {
    expect(() => parseGrid("RP / RX")).toThrow(/unexpected cell "X"/);
    expect(() => parseGrid("RPR / RP")).toThrow(/square rows/);
  });
});

describe("parseSolution", () => {
  test("reads a full grid and rejects empty cells", () => {
    expect(parseSolution("RP / PR")).toEqual([
      [0, 1],
      [1, 0],
    ]);
    expect(() => parseSolution("R. / PR")).toThrow(/no empty cells/);
  });
});

describe("parsePuzzle", () => {
  test("reads givens and signs of a two-hand puzzle", () => {
    const puzzle = parsePuzzle(`
      +---------+
      | .=. . . |
      |         |
      | .xR . . |
      |         |
      | . . . . |
      |       x |
      | P . . . |
      +---------+
    `);
    expect(puzzle).toEqual({
      rules: { hands: 2 },
      size: 4,
      givens: [
        [null, null, null, null],
        [null, 0, null, null],
        [null, null, null, null],
        [1, null, null, null],
      ],
      signs: {
        right: [
          ["same", null, null],
          ["differ", null, null],
          [null, null, null],
          [null, null, null],
        ],
        down: [
          [null, null, null, null],
          [null, null, null, null],
          [null, null, null, "differ"],
        ],
      },
    });
  });

  test("reads the header and the win signs of a three-hand puzzle", () => {
    const puzzle = parsePuzzle(`
      hands=3
      +-------------+
      | . . .=. . . |
      |     ^       |
      | . . . . . . |
      |       v   = |
      | . . . S . . |
      |             |
      | . . . .x. S |
      |             |
      | . R . . . . |
      |             |
      | R>. .<. S . |
      +-------------+
    `);
    expect(puzzle.rules).toEqual({ hands: 3 });
    expect(puzzle.size).toBe(6);
    expect(puzzle.givens[2]).toEqual([null, null, null, 2, null, null]);
    expect(puzzle.givens[5]).toEqual([0, null, null, null, 2, null]);
    expect(puzzle.signs.right[0]).toEqual([null, null, "same", null, null]);
    expect(puzzle.signs.right[3]).toEqual([null, null, null, "differ", null]);
    expect(puzzle.signs.right[5]).toEqual(["first-wins", null, "second-wins", null, null]);
    expect(puzzle.signs.down[0]).toEqual([null, null, "second-wins", null, null, null]);
    expect(puzzle.signs.down[1]).toEqual([null, null, null, "first-wins", null, "same"]);
    expect(puzzle.signs.down[4]).toEqual([null, null, null, null, null, null]);
  });

  test("keeps the shape the engine contract demands", () => {
    const puzzle = parsePuzzle(`
      +-----+
      | . . |
      |     |
      | . . |
      +-----+
    `);
    expect(puzzle.givens).toHaveLength(2);
    expect(puzzle.signs.right).toEqual([[null], [null]]);
    expect(puzzle.signs.down).toEqual([[null, null]]);
  });

  test("rejects malformed text", () => {
    const board = (lines: string[]) => lines.join("\n");
    expect(() => parsePuzzle("hands=4\n+---+\n| . |\n+---+")).toThrow(/unknown header/);
    expect(() => parsePuzzle(board(["+-----+", "| . . |", "| . . |", "+-----+"]))).toThrow(
      /expected a border/,
    );
    expect(() =>
      parsePuzzle(board(["+-----+", "| . . |", "|     |", "| . . |", "+----+"])),
    ).toThrow(/expected the border/);
    expect(() =>
      parsePuzzle(board(["+-----+", "| . .  |", "|     |", "| . . |", "+-----+"])),
    ).toThrow(/does not fit/);
    expect(() =>
      parsePuzzle(board(["+-----+", "| . Q |", "|     |", "| . . |", "+-----+"])),
    ).toThrow(/unexpected cell "Q"/);
    expect(() =>
      parsePuzzle(board(["+-----+", "| .v. |", "|     |", "| . . |", "+-----+"])),
    ).toThrow(/unexpected sign in a row "v"/);
    expect(() =>
      parsePuzzle(board(["+-----+", "| . . |", "| >   |", "| . . |", "+-----+"])),
    ).toThrow(/unexpected sign between rows ">"/);
    expect(() =>
      parsePuzzle(board(["+-----+", "| . . |", "|  =  |", "| . . |", "+-----+"])),
    ).toThrow(/misplaced sign/);
  });
});
