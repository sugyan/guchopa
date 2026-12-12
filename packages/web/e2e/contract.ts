/*
 * What the browser tests know about the engine: the calls of the contract
 * file with their answers, which the Rust side pins, and what follows from
 * them for the page. A test opens the link of a call and finds its puzzle
 * and its solution here, so no test carries a board of its own, and the
 * tests keep passing when the Rust side writes the file anew.
 */
import { expect, type Locator, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import type {
  Cell,
  Difficulty,
  EngineInfo,
  GenerateRequest,
  GenerateResult,
  Hand,
  Puzzle,
  SizeInfo,
  Style,
} from "../../player/src/engine/types.js";
import { defaultMessages, type SignRelation } from "../../player/src/messages.js";

interface Entry {
  method: string;
  params: unknown;
  result?: unknown;
}

const FILE = new URL("../../../crates/guchopa-wasm/tests/fixtures/contract.json", import.meta.url);

const entries = JSON.parse(readFileSync(FILE, "utf8")) as Record<string, Entry | undefined>;

function answered(name: string, method: string): Required<Entry> {
  const entry = entries[name];
  if (entry?.method !== method || entry.result === undefined) {
    throw new Error(`the contract file has no call "${name}" of ${method} with a result`);
  }
  return { ...entry, result: entry.result };
}

/** The names of the hands as the board reads them out. */
export const HAND_NAMES = ["rock", "paper", "scissors"] as const;

/** A puzzle of the contract file. */
export interface Generated {
  request: GenerateRequest;
  result: GenerateResult;
  puzzle: Puzzle;
  solution: Hand[][];
  /**
   * The link that opens the puzzle in the app. It is relative, like every
   * address of these tests, so that it also leads to an app that is served
   * under a sub-path.
   */
  link: string;
}

/** The query of the link to a request, as the app writes it. */
export function queryOf(request: GenerateRequest): string {
  const query = new URLSearchParams();
  if (request.rules.hands !== 2) query.set("hands", String(request.rules.hands));
  query.set("size", String(request.size));
  if (request.difficulty !== undefined) query.set("difficulty", request.difficulty);
  if (request.style !== undefined) query.set("style", request.style);
  query.set("seed", request.seed);
  return `?${query.toString()}`;
}

/** The call of `generate` with the given name in the contract file. */
export function generated(name: string): Generated {
  const entry = answered(name, "generate");
  const request = entry.params as GenerateRequest;
  const result = entry.result as GenerateResult;
  return {
    request,
    result,
    puzzle: result.puzzle,
    solution: result.solution,
    link: `./${queryOf(request)}`,
  };
}

/** Every call of `generate` in the contract file that has a puzzle, with its name. */
export function allGenerated(): (Generated & { name: string })[] {
  return Object.entries(entries).flatMap(([name, entry]) =>
    entry?.method === "generate" && entry.result !== undefined
      ? [{ name, ...generated(name) }]
      : [],
  );
}

/**
 * Two puzzles that the contract file does not hold. Each shows something
 * that only some seeds show, so the tests name the seed; both were found
 * with one version of the generator, and `foundPuzzles` says so plainly
 * when the engine has another one, instead of letting a test fail on a
 * board that is no longer there.
 */
const FOUND = {
  generatorVersion: 2,
  /**
   * A puzzle that is made without a difficulty and rated with one that
   * cannot be asked for with its size and style.
   */
  unlisted: {
    request: { rules: { hands: 2 }, size: 4, style: "mixed", seed: "1025" },
    rating: "master",
  },
  /**
   * A puzzle and a right entry after which every what-if of the board is
   * longer than the chains that a rating follows: the hint is a chain of
   * `moves` moves all the same, and it places `placed`.
   */
  beyond: {
    request: { rules: { hands: 2 }, size: 6, difficulty: "master", style: "mixed", seed: "214" },
    entry: { cell: { row: 2, col: 5 }, hand: 1 },
    moves: 14,
    placed: { cell: { row: 4, col: 4 }, hand: 0 },
  },
} as const satisfies {
  generatorVersion: number;
  unlisted: { request: GenerateRequest; rating: Difficulty };
  beyond: {
    request: GenerateRequest;
    entry: { cell: Cell; hand: Hand };
    moves: number;
    placed: { cell: Cell; hand: Hand };
  };
};

/** The puzzles that the tests know by their seeds, for the generator that they were found with. */
export function foundPuzzles(): Omit<typeof FOUND, "generatorVersion"> {
  expect(
    engineInfo().generatorVersion,
    "the seeds of e2e/contract.ts were chosen for another version of the generator: " +
      "look for new ones and write the version down with them",
  ).toBe(FOUND.generatorVersion);
  return FOUND;
}

/** The difficulties whose techniques include a what-if, from the ladder of the engine. */
export function whatIfDifficulties(): Difficulty[] {
  return engineInfo()
    .techniques.filter(({ technique }) => technique.startsWith("what-if"))
    .map(({ difficulty }) => difficulty);
}

/** What the engine offers, from the call of `info` in the contract file. */
export function engineInfo(): EngineInfo {
  return answered("info", "info").result as EngineInfo;
}

/** The sizes of the two-hand game that the engine offers, in its order. */
export function offeredSizes(): SizeInfo[] {
  const game = engineInfo().games.find(({ rules }) => rules.hands === 2);
  if (game === undefined) throw new Error("the engine offers no two-hand game");
  return game.sizes;
}

/** The difficulties that the engine offers for a size and a style; none where it has no such puzzles. */
export function offeredDifficulties(size: number, style: Style): Difficulty[] {
  const styles = offeredSizes().find((item) => item.size === size)?.styles ?? [];
  return styles.find((item) => item.style === style)?.difficulties ?? [];
}

/** The size that the form starts with where the engine offers it. */
const FAVOURITE_SIZE = 6;

/**
 * The settings that the form starts with, with the difficulties that go
 * with them: the size nearest to the favourite one, of two that are equally
 * near the one that the engine lists first, and its mixed puzzles or, where
 * it has none, those of its first style. Sizes and styles without a
 * difficulty do not count.
 */
export function startSettings(): { size: number; style: Style; difficulties: Difficulty[] } {
  const playable = offeredSizes()
    .map(({ size, styles }) => ({
      size,
      styles: styles.filter(({ difficulties }) => difficulties.length > 0),
    }))
    .filter(({ styles }) => styles.length > 0);
  const near = (size: number) => Math.abs(size - FAVOURITE_SIZE);
  const { size, styles } = first(
    [...playable].sort((a, b) => near(a.size) - near(b.size)),
    "size with a difficulty in what the engine offers",
  );
  const { style, difficulties } =
    styles.find((item) => item.style === "mixed") ?? first(styles, "style");
  return { size, style, difficulties };
}

/** The cell of the board on show at a place. */
export function cellAt(page: Page, { row, col }: Cell): Locator {
  return page.getByRole("gridcell", { name: new RegExp(`^Row ${row + 1}, column ${col + 1},`) });
}

function cellsOf(puzzle: Puzzle): Cell[] {
  return puzzle.givens.flatMap((cells, row) => cells.map((_, col) => ({ row, col })));
}

/** The cells without a given, in row-major order. */
export function emptyCells(puzzle: Puzzle): Cell[] {
  return cellsOf(puzzle).filter(({ row, col }) => puzzle.givens[row]?.[col] == null);
}

/** The cells with a given, in row-major order. */
export function givenCells(puzzle: Puzzle): Cell[] {
  return cellsOf(puzzle).filter(({ row, col }) => puzzle.givens[row]?.[col] != null);
}

/** The first item of a list that the test cannot do without. */
export function first<T>(items: readonly T[], what: string): T {
  const [item] = items;
  if (item === undefined) throw new Error(`there is no ${what}`);
  return item;
}

/** The hand of a cell in a full board. */
export function handAt(solution: readonly (readonly Hand[])[], { row, col }: Cell): Hand {
  const hand = solution[row]?.[col];
  if (hand === undefined) throw new Error(`the solution has no cell in row ${row}, column ${col}`);
  return hand;
}

/** The signs around a cell from its own point of view: left, right, above, below. */
function signsAround(puzzle: Puzzle, { row, col }: Cell): SignRelation[] {
  const { right, down } = puzzle.signs;
  const around: [SignRelation["neighbour"], string | null | undefined][] = [
    ["left", right[row]?.[col - 1]],
    ["right", right[row]?.[col]],
    ["above", down[row - 1]?.[col]],
    ["below", down[row]?.[col]],
  ];
  return around.flatMap(([neighbour, sign]) =>
    sign === "same" || sign === "differ" ? [{ relation: sign, neighbour }] : [],
  );
}

/**
 * The accessible name of a cell of the two-hand game that holds `hand`,
 * which is the given of the puzzle unless the test says what was entered.
 */
export function cellName(puzzle: Puzzle, cell: Cell, entered?: Hand | null): string {
  const given = puzzle.givens[cell.row]?.[cell.col] ?? null;
  const hand = given ?? entered ?? null;
  return defaultMessages.cellLabel({
    ...cell,
    hand: hand === null ? null : HAND_NAMES[hand],
    given: given !== null,
    flagged: false,
    conflict: false,
    signs: signsAround(puzzle, cell),
  });
}

/** The accessible names of all cells of a puzzle without entries, in row-major order. */
export function boardNames(puzzle: Puzzle): string[] {
  return cellsOf(puzzle).map((cell) => cellName(puzzle, cell));
}

/** The accessible names of all cells of a puzzle with its solution entered, in row-major order. */
export function solvedNames(puzzle: Puzzle, solution: readonly (readonly Hand[])[]): string[] {
  return cellsOf(puzzle).map((cell) => cellName(puzzle, cell, handAt(solution, cell)));
}

/** The accessible names of all cells of the board on show, in row-major order. */
export function shownNames(page: Page): Promise<(string | null)[]> {
  return page
    .getByRole("gridcell")
    .evaluateAll((cells) => cells.map((item) => item.getAttribute("aria-label")));
}

/** The signs of a puzzle as the board marks them: "row,col,dir,sign", sorted. */
export function signMarks(puzzle: Puzzle): string[] {
  const marks = (grid: readonly (readonly (string | null)[])[], dir: string) =>
    grid.flatMap((signs, row) =>
      signs.flatMap((sign, col) => (sign === null ? [] : [`${row},${col},${dir},${sign}`])),
    );
  return [...marks(puzzle.signs.right, "right"), ...marks(puzzle.signs.down, "down")].sort();
}

/** The signs of the board on show, in the form of `signMarks`. */
export async function shownSigns(page: Page): Promise<string[]> {
  const marks = await page
    .locator(".guchopa-sign")
    .evaluateAll((signs) =>
      signs.map((sign) =>
        ["row", "col", "dir", "sign"].map((name) => sign.getAttribute(`data-${name}`)).join(","),
      ),
    );
  return marks.sort();
}

/**
 * Types the whole solution into the board, starting with the focus on the
 * top left cell: the selection walks the rows like a snake, and every cell
 * gets the key of its hand. Givens ignore the keys.
 */
export async function typeFromCorner(page: Page, solution: readonly (readonly Hand[])[]) {
  for (const [row, hands] of solution.entries()) {
    const leftToRight = row % 2 === 0;
    const columns = hands.map((_, col) => (leftToRight ? col : hands.length - 1 - col));
    for (const [step, col] of columns.entries()) {
      if (step > 0) await page.keyboard.press(leftToRight ? "ArrowRight" : "ArrowLeft");
      const hand = handAt(solution, { row, col });
      await page.keyboard.press(String(hand + 1));
      await expect(cellAt(page, { row, col })).toHaveAccessibleName(
        new RegExp(`^Row ${row + 1}, column ${col + 1}, ${HAND_NAMES[hand]}`),
      );
    }
    await page.keyboard.press("ArrowDown");
  }
}

/** Types the whole solution into the board with the keys of `typeFromCorner`. */
export async function typeSolution(page: Page, solution: readonly (readonly Hand[])[]) {
  await cellAt(page, { row: 0, col: 0 }).focus();
  await typeFromCorner(page, solution);
}

/**
 * What the page and its workers put on the console as an error or a
 * warning, and what the page threw, from now on. The list fills while the
 * test goes on.
 */
export function consoleProblems(page: Page): string[] {
  const problems: string[] = [];
  page.on("console", (message) => {
    if (message.type() === "error" || message.type() === "warning") {
      problems.push(`${message.type()}: ${message.text()}`);
    }
  });
  page.on("pageerror", (error) => {
    problems.push(`thrown: ${error.message}`);
  });
  return problems;
}
