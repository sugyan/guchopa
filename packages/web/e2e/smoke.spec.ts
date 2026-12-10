import { expect, test, type Locator, type Page } from "@playwright/test";
import { fixtures } from "../../player/src/testing/fixtures.js";

// The puzzle of the link that every test starts at.
const { puzzle, solution } = fixtures.easy6;
const LINK = "/?size=6&seed=0";
const HAND_NAMES = ["rock", "paper", "scissors"] as const;

function cell(page: Page, row: number, col: number): Locator {
  return page.getByRole("gridcell", { name: new RegExp(`^Row ${row + 1}, column ${col + 1},`) });
}

function count(grid: readonly (readonly unknown[])[]): number {
  return grid.flat().filter((item) => item !== null).length;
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
  expect(offsets).toHaveLength(count(puzzle.signs.right) + count(puzzle.signs.down));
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
  await page.goto(LINK);
  await expect(page.getByRole("grid")).toBeVisible();
});

test("shows the board of the puzzle", async ({ page }) => {
  await expect(page.getByRole("heading", { name: "guchopa" })).toBeVisible();
  await expect(page.getByRole("grid")).toHaveAccessibleName("Puzzle board, 6 by 6 cells");
  await expect(page.getByRole("row")).toHaveCount(6);
  await expect(page.getByRole("gridcell")).toHaveCount(36);
  await expect(page.getByRole("gridcell", { name: /, given/ })).toHaveCount(count(puzzle.givens));

  const signs = page.locator(".guchopa-sign");
  await expect(signs).toHaveCount(count(puzzle.signs.right) + count(puzzle.signs.down));
  await expect(cell(page, 0, 0)).toHaveAccessibleName(
    "Row 1, column 1, empty; same as the cell on its right",
  );
  await expect(cell(page, 1, 1)).toHaveAccessibleName("Row 2, column 2, rock, given");

  // The board fits the window, and every sign sits on the border it belongs to.
  const overflow = await page.evaluate(
    () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
  );
  expect(overflow).toBe(0);
  expectCentred(await signOffsets(page));
});

test("the columns run from the left on a page written from right to left", async ({ page }) => {
  await page.evaluate(() => {
    document.documentElement.dir = "rtl";
  });
  expect(await leftEdge(cell(page, 0, 0))).toBeLessThan(await leftEdge(cell(page, 0, 1)));
  expectCentred(await signOffsets(page));

  // The arrow keys keep their directions on the screen.
  await cell(page, 0, 0).focus();
  await page.keyboard.press("ArrowRight");
  await expect(cell(page, 0, 1)).toBeFocused();
});

test("a click takes an empty cell to rock, to paper and back", async ({ page }) => {
  const target = cell(page, 0, 2);
  await expect(target).toHaveAccessibleName("Row 1, column 3, empty");
  await target.click();
  await expect(target).toHaveAccessibleName("Row 1, column 3, rock");
  await expect(target.locator("svg")).toBeVisible();
  await target.click();
  await expect(target).toHaveAccessibleName("Row 1, column 3, paper");
  await target.click();
  await expect(target).toHaveAccessibleName("Row 1, column 3, empty");

  // A given stays as it is.
  await cell(page, 1, 1).click();
  await expect(cell(page, 1, 1)).toHaveAccessibleName("Row 2, column 2, rock, given");
});

test.describe("on a touch screen", () => {
  test.use({ hasTouch: true, viewport: { width: 360, height: 740 } });

  test("every tap counts once, also in quick succession", async ({ page }) => {
    const target = cell(page, 0, 2);
    await target.tap();
    await expect(target).toHaveAccessibleName("Row 1, column 3, rock");
    await target.tap();
    await target.tap();
    await expect(target).toHaveAccessibleName("Row 1, column 3, empty");

    // Two cells one after the other, then a button. The solution has rock in
    // the first cell and paper in the second.
    await cell(page, 3, 3).tap();
    await cell(page, 3, 4).tap();
    await expect(cell(page, 3, 3)).toHaveAccessibleName("Row 4, column 4, rock");
    await expect(cell(page, 3, 4)).toHaveAccessibleName("Row 4, column 5, rock");
    await page.getByRole("button", { name: "Check" }).tap();
    await expect(page.getByRole("status")).toHaveText("1 entry is incorrect.");
    await expect(cell(page, 3, 4)).toHaveAccessibleName("Row 4, column 5, rock, incorrect");
    await expect(cell(page, 3, 3)).toHaveAccessibleName("Row 4, column 4, rock");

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
    const target = cell(page, 0, 2);
    await target.tap();
    await expect(target).toHaveAccessibleName("Row 1, column 3, rock");

    // The Reset button lies outside the dialog, under its backdrop.
    await page.getByRole("button", { name: "Reset" }).tap();
    const dialog = page.getByRole("dialog", { name: "Reset the puzzle?" });
    await expect(dialog).toBeVisible();
    const cancel = dialog.getByRole("button", { name: "Cancel" });
    await expect(cancel).toBeFocused();

    // The buttons of the dialog lie over the board; the tap ends with the dialog.
    await cancel.tap();
    await expect(dialog).toHaveCount(0);
    await expect(target).toHaveAccessibleName("Row 1, column 3, rock");
    await expect(page.locator(".guchopa-cell[data-selected]")).toHaveCount(1);
    await expect(target).toHaveAttribute("data-selected");
    await expect(target).toBeFocused();

    await page.getByRole("button", { name: "Reset" }).tap();
    await expect(dialog).toBeVisible();
    await dialog.getByRole("button", { name: "Reset" }).tap();
    await expect(dialog).toHaveCount(0);
    await expect(target).toHaveAccessibleName("Row 1, column 3, empty");
    await expect(page.getByRole("gridcell", { name: /, (rock|paper)$/ })).toHaveCount(0);
  });
});

test("the keyboard moves the selection and places hands", async ({ page }) => {
  // Past the two buttons above the board.
  await page.keyboard.press("Tab");
  await page.keyboard.press("Tab");
  await page.keyboard.press("Tab");
  await expect(cell(page, 0, 0)).toBeFocused();

  await page.keyboard.press("ArrowRight");
  await page.keyboard.press("ArrowRight");
  await expect(cell(page, 0, 2)).toBeFocused();
  await page.keyboard.press("2");
  await expect(cell(page, 0, 2)).toHaveAccessibleName("Row 1, column 3, paper");
  await page.keyboard.press("r");
  await expect(cell(page, 0, 2)).toHaveAccessibleName("Row 1, column 3, rock");
  await page.keyboard.press("Backspace");
  await expect(cell(page, 0, 2)).toHaveAccessibleName("Row 1, column 3, empty");

  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Space");
  await expect(cell(page, 1, 2)).toHaveAccessibleName(/^Row 2, column 3, rock/);
  await page.keyboard.press("Control+z");
  await expect(cell(page, 1, 2)).toHaveAccessibleName(/^Row 2, column 3, empty/);
});

test("three hands in a row are marked as a violation", async ({ page }) => {
  for (const col of [2, 3, 4]) {
    await cell(page, 0, col).click();
  }
  for (const col of [2, 3, 4]) {
    await expect(cell(page, 0, col)).toHaveAccessibleName(
      `Row 1, column ${col + 1}, rock, breaks a rule`,
    );
    await expect(cell(page, 0, col)).toHaveAttribute("aria-invalid", "true");
  }
  await expect(cell(page, 0, 5)).not.toHaveAttribute("aria-invalid");
});

test("solving the puzzle shows the completion banner", async ({ page }) => {
  await expect(page.getByText("Solved!")).toHaveCount(0);

  // Walks the board like a snake and types every hand; givens ignore the keys.
  await cell(page, 0, 0).focus();
  for (const [row, hands] of solution.entries()) {
    const leftToRight = row % 2 === 0;
    const columns = hands.map((_, col) => (leftToRight ? col : hands.length - 1 - col));
    for (const [step, col] of columns.entries()) {
      if (step > 0) await page.keyboard.press(leftToRight ? "ArrowRight" : "ArrowLeft");
      const hand = hands[col];
      if (hand === undefined) throw new Error("the solution has a hole");
      await page.keyboard.press(String(hand + 1));
      await expect(cell(page, row, col)).toHaveAccessibleName(
        new RegExp(`^Row ${row + 1}, column ${col + 1}, ${HAND_NAMES[hand]}`),
      );
    }
    await page.keyboard.press("ArrowDown");
  }

  await expect(page.getByText("Solved!")).toBeVisible();
  await expect(page.getByText("Without any checks or hints.")).toBeVisible();
  await expect(page.getByRole("status")).toHaveText("Puzzle solved.");
  await expect(page.getByRole("button", { name: "Check" })).toHaveAttribute(
    "aria-disabled",
    "true",
  );

  // A solved board ignores further input.
  await cell(page, 0, 2).click();
  await expect(cell(page, 0, 2)).toHaveAccessibleName(/^Row 1, column 3, paper/);
});
