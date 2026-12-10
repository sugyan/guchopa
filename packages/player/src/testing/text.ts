import type { Hand, Puzzle, Sign } from "../engine/types.js";

const HANDS: Readonly<Record<string, Hand | null>> = { ".": null, R: 0, P: 1, S: 2 };
const RIGHT_SIGNS: Readonly<Record<string, Sign | null>> = {
  " ": null,
  "=": "same",
  x: "differ",
  ">": "first-wins",
  "<": "second-wins",
};
const DOWN_SIGNS: Readonly<Record<string, Sign | null>> = {
  " ": null,
  "=": "same",
  x: "differ",
  v: "first-wins",
  "^": "second-wins",
};

function fail(message: string): never {
  throw new Error(`puzzle text: ${message}`);
}

function lookup<T>(table: Readonly<Record<string, T>>, char: string, what: string): T {
  if (!Object.hasOwn(table, char)) fail(`unexpected ${what} ${JSON.stringify(char)}`);
  return table[char] as T;
}

/**
 * Reads a grid of hands written as rows of `R`, `P`, `S` and `.` (an empty
 * cell). Rows are separated by line breaks or `/`; spaces are ignored.
 *
 * ```ts
 * parseGrid("RRPP / PRPR / RPRP / PPRR");
 * ```
 */
export function parseGrid(text: string): (Hand | null)[][] {
  const rows = text
    .split(/[\n/]/)
    .map((row) => row.replace(/\s/g, ""))
    .filter((row) => row !== "");
  for (const row of rows) {
    if (row.length !== rows.length) fail(`a grid of ${rows.length} rows needs square rows`);
  }
  return rows.map((row) => Array.from(row, (char) => lookup(HANDS, char, "cell")));
}

/**
 * Reads a full grid of hands, as `parseGrid` does, and rejects empty cells.
 */
export function parseSolution(text: string): Hand[][] {
  return parseGrid(text).map((row) =>
    row.map((hand) => hand ?? fail("a solution has no empty cells")),
  );
}

/**
 * Reads a puzzle in the text format of the project. Signs between the cells
 * of a row are written between them, signs between two rows on a line of
 * their own, below the upper cell:
 *
 * ```text
 * hands=3
 * +-------------+
 * | . . .=. . . |      = same hand        x different hands
 * |     ^       |      > left beats right < right beats left
 * | . . . . . . |      v upper beats lower ^ lower beats upper
 * ...
 * +-------------+
 * ```
 *
 * The `hands=` line is optional and defaults to two hands. Blank lines
 * around the puzzle and a common indentation are ignored.
 */
export function parsePuzzle(text: string): Puzzle {
  const lines = text
    .split("\n")
    .map((line) => line.trim())
    .filter((line) => line !== "");

  let hands: 2 | 3 = 2;
  const header = /^hands=(.*)$/.exec(lines[0] ?? "");
  if (header) {
    if (header[1] !== "2" && header[1] !== "3") fail(`unknown header ${JSON.stringify(lines[0])}`);
    hands = header[1] === "3" ? 3 : 2;
    lines.shift();
  }

  const size = (lines.length - 1) / 2;
  if (!Number.isInteger(size) || size < 1) fail("expected a border, n rows, n - 1 gaps, a border");
  const border = `+${"-".repeat(2 * size + 1)}+`;
  const body = lines.slice(1, -1).map((line, index) => {
    const match = /^\| (.*) \|$/.exec(line);
    if (match?.[1]?.length !== 2 * size - 1) {
      fail(`line ${index + 1} of the board does not fit a board of size ${size}`);
    }
    return match[1];
  });
  if (lines[0] !== border || lines.at(-1) !== border) fail(`expected the border ${border}`);

  const givens: (Hand | null)[][] = [];
  const right: (Sign | null)[][] = [];
  const down: (Sign | null)[][] = [];
  body.forEach((line, index) => {
    const chars = Array.from(line);
    const even = chars.filter((_, at) => at % 2 === 0);
    const odd = chars.filter((_, at) => at % 2 === 1);
    if (index % 2 === 0) {
      givens.push(even.map((char) => lookup(HANDS, char, "cell")));
      right.push(odd.map((char) => lookup(RIGHT_SIGNS, char, "sign in a row")));
    } else {
      down.push(even.map((char) => lookup(DOWN_SIGNS, char, "sign between rows")));
      if (odd.some((char) => char !== " ")) fail(`misplaced sign in gap ${(index + 1) / 2}`);
    }
  });

  return { rules: { hands }, size, givens, signs: { right, down } };
}
