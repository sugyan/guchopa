import { expect, test, type Locator, type Page } from "@playwright/test";
import type { Cell, Hand } from "../../player/src/engine/types.js";
import {
  boardNames,
  cellAt,
  cellName,
  emptyCells,
  first,
  generated,
  givenCells,
  handAt,
  HAND_NAMES,
  shownNames,
  shownSigns,
  signMarks,
  typeSolution,
} from "./contract.js";

// The puzzle of the link that every test starts at: one with hands and signs.
const { puzzle, solution, link } = generated("generate-hard");
const size = puzzle.size;
const empty = emptyCells(puzzle);
const ROCK: Hand = 0;
const PAPER: Hand = 1;

/** The start of the name of a cell: its place and what it holds. */
function holding(cell: Cell, hand: Hand | null): RegExp {
  const held = hand === null ? "empty" : HAND_NAMES[hand];
  return new RegExp(`^Row ${cell.row + 1}, column ${cell.col + 1}, ${held}`);
}

function among(cells: readonly Cell[], cell: Cell): boolean {
  return cells.some((other) => other.row === cell.row && other.col === cell.col);
}

/** The first empty cell whose hand in the solution is the given one. */
function emptyWith(hand: Hand): Cell {
  const cells = empty.filter((cell) => handAt(solution, cell) === hand);
  return first(cells, `empty cell for ${HAND_NAMES[hand]}`);
}

/** Three empty cells side by side in a row. */
function emptyRun(): [Cell, Cell, Cell] {
  for (const { row, col } of empty) {
    const run = [0, 1, 2].map((step) => ({ row, col: col + step }));
    if (run.every((cell) => puzzle.givens[cell.row]?.[cell.col] === null)) {
      return run as [Cell, Cell, Cell];
    }
  }
  throw new Error("the puzzle has no three empty cells side by side");
}

/** Moves the selection with the arrow keys. */
async function move(page: Page, from: Cell, to: Cell) {
  for (let row = from.row; row !== to.row; row += Math.sign(to.row - from.row)) {
    await page.keyboard.press(to.row > from.row ? "ArrowDown" : "ArrowUp");
  }
  for (let col = from.col; col !== to.col; col += Math.sign(to.col - from.col)) {
    await page.keyboard.press(to.col > from.col ? "ArrowRight" : "ArrowLeft");
  }
}

/**
 * How far the centre of every sign is from the middle between the two cells
 * it joins, in pixels; -1 for a sign whose cells are missing.
 */
function signOffsets(page: Page): Promise<number[]> {
  return page.evaluate(() => {
    const centre = (element: Element) => {
      const box = element.getBoundingClientRect();
      return { x: box.left + box.width / 2, y: box.top + box.height / 2 };
    };
    const cellAt = (row: number, col: number) =>
      document.querySelector(`.guchopa-cell[data-row="${row}"][data-col="${col}"]`);
    return [...document.querySelectorAll<HTMLElement>(".guchopa-sign")].map((sign) => {
      const row = Number(sign.dataset.row);
      const col = Number(sign.dataset.col);
      const first = cellAt(row, col);
      const second = sign.dataset.dir === "right" ? cellAt(row, col + 1) : cellAt(row + 1, col);
      if (first === null || second === null) return -1;
      const [a, b, at] = [centre(first), centre(second), centre(sign)];
      return Math.hypot(at.x - (a.x + b.x) / 2, at.y - (a.y + b.y) / 2);
    });
  });
}

function expectCentred(offsets: number[]) {
  expect(offsets).toHaveLength(signMarks(puzzle).length);
  expect(Math.min(...offsets)).toBeGreaterThanOrEqual(0);
  expect(Math.max(...offsets)).toBeLessThan(0.5);
}

/** The left edge of an element in the window, in pixels. */
async function leftEdge(locator: Locator): Promise<number> {
  const box = await locator.boundingBox();
  if (box === null) throw new Error("the element has no box");
  return box.x;
}

test.beforeEach(async ({ page }) => {
  await page.goto(link);
  await expect(page.getByRole("grid")).toBeVisible();
});

test("shows the board of the puzzle", async ({ page }) => {
  await expect(page.getByRole("heading", { name: "guchopa" })).toBeVisible();
  await expect(page.getByRole("grid")).toHaveAccessibleName(
    `Puzzle board, ${size} by ${size} cells`,
  );
  await expect(page.getByRole("row")).toHaveCount(size);
  await expect(page.getByRole("gridcell")).toHaveCount(size * size);
  await expect(page.getByRole("gridcell", { name: /, given/ })).toHaveCount(
    givenCells(puzzle).length,
  );

  // Every given and every sign of the puzzle, each in its place and nothing else.
  expect(signMarks(puzzle).length).toBeGreaterThan(0);
  expect(await shownSigns(page)).toEqual(signMarks(puzzle));
  expect(await shownNames(page)).toEqual(boardNames(puzzle));

  // The board fits the window, and every sign sits on the border it belongs to.
  const overflow = await page.evaluate(
    () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
  );
  expect(overflow).toBe(0);
  expectCentred(await signOffsets(page));
});

test("loads the page, the worker and the engine from under its own address", async ({
  page,
  baseURL,
}) => {
  // Where the app is served: the root of the server, or a path under it.
  const home = new URL("./", baseURL).href;
  const requested: string[] = [];
  page.on("request", (request) => requested.push(request.url()));
  await page.goto(link);
  await expect(page.getByRole("grid")).toBeVisible();

  expect(requested.filter((address) => !address.startsWith(home))).toEqual([]);
  const files = requested.map((address) => new URL(address).pathname);
  expect(files.filter((file) => file.endsWith(".wasm"))).toHaveLength(1);
  // The engine runs in the one worker of the page.
  const workers = page.workers().map((worker) => worker.url());
  expect(workers).toHaveLength(1);
  expect(workers.filter((address) => !address.startsWith(home))).toEqual([]);
});

test("the columns run from the left on a page written from right to left", async ({ page }) => {
  await page.evaluate(() => {
    document.documentElement.dir = "rtl";
  });
  const corner = cellAt(page, { row: 0, col: 0 });
  const next = cellAt(page, { row: 0, col: 1 });
  expect(await leftEdge(corner)).toBeLessThan(await leftEdge(next));
  expectCentred(await signOffsets(page));

  // The arrow keys keep their directions on the screen.
  await corner.focus();
  await page.keyboard.press("ArrowRight");
  await expect(next).toBeFocused();
});

test("a click takes an empty cell to rock, to paper and back", async ({ page }) => {
  const place = first(empty, "empty cell");
  const target = cellAt(page, place);
  await expect(target).toHaveAccessibleName(cellName(puzzle, place));
  await target.click();
  await expect(target).toHaveAccessibleName(holding(place, ROCK));
  await expect(target.locator("svg")).toBeVisible();
  await target.click();
  await expect(target).toHaveAccessibleName(holding(place, PAPER));
  await target.click();
  await expect(target).toHaveAccessibleName(cellName(puzzle, place));

  // A given stays as it is.
  const given = first(givenCells(puzzle), "given");
  await cellAt(page, given).click();
  await expect(cellAt(page, given)).toHaveAccessibleName(cellName(puzzle, given));
});

test.describe("on a touch screen", () => {
  test.use({ hasTouch: true, viewport: { width: 360, height: 740 } });

  test("every tap counts once, also in quick succession", async ({ page }) => {
    // In the solution the first of these cells holds rock and the second paper.
    const right = emptyWith(ROCK);
    const wrong = emptyWith(PAPER);
    const place = first(
      empty.filter((cell) => !among([right, wrong], cell)),
      "third empty cell",
    );
    const target = cellAt(page, place);
    await target.tap();
    await expect(target).toHaveAccessibleName(holding(place, ROCK));
    await target.tap();
    await target.tap();
    await expect(target).toHaveAccessibleName(cellName(puzzle, place));

    // Two cells one after the other, then a button.
    await cellAt(page, right).tap();
    await cellAt(page, wrong).tap();
    await expect(cellAt(page, right)).toHaveAccessibleName(holding(right, ROCK));
    await expect(cellAt(page, wrong)).toHaveAccessibleName(holding(wrong, ROCK));
    await page.getByRole("button", { name: "Check" }).tap();
    await expect(page.getByRole("status")).toHaveText("1 entry is incorrect.");
    await expect(cellAt(page, wrong)).toHaveAccessibleName(/, rock, incorrect/);
    await expect(cellAt(page, right)).not.toHaveAccessibleName(/incorrect/);

    const overflow = await page.evaluate(
      () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
    );
    expect(overflow).toBe(0);
    expectCentred(await signOffsets(page));
  });
});

test.describe("a dialog on a touch screen", () => {
  test.use({ hasTouch: true, viewport: { width: 360, height: 740 } });

  test("survives the tap that opens it, and its answers do not reach the board", async ({
    page,
  }) => {
    const place = first(empty, "empty cell");
    const target = cellAt(page, place);
    await target.tap();
    await expect(target).toHaveAccessibleName(holding(place, ROCK));

    // The Reset button lies outside the dialog, under its backdrop.
    await page.getByRole("button", { name: "Reset" }).tap();
    const dialog = page.getByRole("dialog", { name: "Reset the puzzle?" });
    await expect(dialog).toBeVisible();
    const cancel = dialog.getByRole("button", { name: "Cancel" });
    await expect(cancel).toBeFocused();

    // The buttons of the dialog lie over the board; the tap ends with the dialog.
    await cancel.tap();
    await expect(dialog).toHaveCount(0);
    await expect(target).toHaveAccessibleName(holding(place, ROCK));
    await expect(page.locator(".guchopa-cell[data-selected]")).toHaveCount(1);
    await expect(target).toHaveAttribute("data-selected");
    await expect(target).toBeFocused();

    await page.getByRole("button", { name: "Reset" }).tap();
    await expect(dialog).toBeVisible();
    await dialog.getByRole("button", { name: "Reset" }).tap();
    await expect(dialog).toHaveCount(0);
    await expect(target).toHaveAccessibleName(cellName(puzzle, place));
    expect(await shownNames(page)).toEqual(boardNames(puzzle));
  });
});

test("the keyboard moves the selection and places hands", async ({ page }) => {
  // Past the two buttons above the board.
  await page.keyboard.press("Tab");
  await page.keyboard.press("Tab");
  await page.keyboard.press("Tab");
  const corner = { row: 0, col: 0 };
  await expect(cellAt(page, corner)).toBeFocused();

  const [place, other] = empty;
  if (place === undefined || other === undefined) throw new Error("the puzzle is nearly full");
  await move(page, corner, place);
  await expect(cellAt(page, place)).toBeFocused();
  await page.keyboard.press("2");
  await expect(cellAt(page, place)).toHaveAccessibleName(holding(place, PAPER));
  await page.keyboard.press("r");
  await expect(cellAt(page, place)).toHaveAccessibleName(holding(place, ROCK));
  await page.keyboard.press("Backspace");
  await expect(cellAt(page, place)).toHaveAccessibleName(cellName(puzzle, place));

  await move(page, place, other);
  await expect(cellAt(page, other)).toBeFocused();
  await page.keyboard.press("Space");
  await expect(cellAt(page, other)).toHaveAccessibleName(holding(other, ROCK));
  await page.keyboard.press("Control+z");
  await expect(cellAt(page, other)).toHaveAccessibleName(cellName(puzzle, other));
});

test("three hands in a row are marked as a violation", async ({ page }) => {
  const run = emptyRun();
  for (const cell of run) {
    await cellAt(page, cell).click();
  }
  for (const cell of run) {
    await expect(cellAt(page, cell)).toHaveAccessibleName(/, rock, breaks a rule/);
    await expect(cellAt(page, cell)).toHaveAttribute("aria-invalid", "true");
  }
  // An empty cell breaks no rule.
  const apart = first(
    empty.filter((cell) => !among(run, cell)),
    "fourth empty cell",
  );
  await expect(cellAt(page, apart)).not.toHaveAttribute("aria-invalid");
});

test("solving the puzzle shows the completion banner", async ({ page }) => {
  await expect(page.getByText("Solved!")).toHaveCount(0);
  await typeSolution(page, solution);

  await expect(page.getByText("Solved!")).toBeVisible();
  await expect(page.getByText("Without any checks or hints.")).toBeVisible();
  await expect(page.getByRole("status")).toHaveText("Puzzle solved.");
  await expect(page.getByRole("button", { name: "Check" })).toHaveAttribute(
    "aria-disabled",
    "true",
  );

  // A solved board ignores further input.
  const place = first(empty, "empty cell");
  await cellAt(page, place).click();
  await expect(cellAt(page, place)).toHaveAccessibleName(holding(place, handAt(solution, place)));
});
