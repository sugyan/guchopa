import { expect, test, type Locator, type Page } from "@playwright/test";
import { fixtures } from "../../player/src/testing/fixtures.js";

function cell(page: Page, row: number, col: number): Locator {
  return page.getByRole("gridcell", { name: new RegExp(`^Row ${row + 1}, column ${col + 1},`) });
}

function count(grid: readonly (readonly unknown[])[]): number {
  return grid.flat().filter((item) => item !== null).length;
}

/** The labels of all cells: the hands, the givens and the signs of the board on show. */
function boardLabels(page: Page): Promise<(string | null)[]> {
  return page
    .getByRole("gridcell")
    .evaluateAll((cells) => cells.map((item) => item.getAttribute("aria-label")));
}

function overflow(page: Page): Promise<number> {
  return page.evaluate(
    () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
  );
}

test.describe("the start screen", () => {
  test("shows the form with what the engine offers", async ({ page }) => {
    await page.goto("/");
    await expect(page.getByRole("heading", { level: 1, name: "guchopa" })).toBeVisible();
    const form = page.getByRole("form", { name: "New puzzle" });
    await expect(form).toBeVisible();
    await expect(form.getByRole("group", { name: "Size" }).getByRole("radio")).toHaveCount(4);
    await expect(form.getByRole("radio", { name: "6 × 6" })).toBeChecked();
    await expect(form.getByRole("radio", { name: "Mixed" })).toBeChecked();
    await expect(form.getByRole("radio", { name: "Any" })).toBeChecked();
    await expect(form.getByRole("textbox", { name: "Seed" })).toHaveValue("");
    await expect(page.getByRole("grid")).toHaveCount(0);
    expect(new URL(page.url()).search).toBe("");
  });

  test("offers only the difficulties of the chosen size", async ({ page }) => {
    await page.goto("/");
    const difficulties = page.getByRole("group", { name: "Difficulty" }).getByRole("radio");
    await expect(difficulties).toHaveCount(3);
    await page.getByRole("radio", { name: "Medium" }).check();
    await page.getByRole("radio", { name: "4 × 4" }).check();
    await expect(difficulties).toHaveCount(2);
    await expect(page.getByRole("radio", { name: "Any" })).toBeChecked();
  });

  test("refuses a seed that is not a number", async ({ page }) => {
    await page.goto("/");
    const seed = page.getByRole("textbox", { name: "Seed" });
    await seed.fill("12x");
    await page.getByRole("button", { name: "Generate" }).click();
    await expect(seed).toHaveAttribute("aria-invalid", "true");
    await expect(seed).toBeFocused();
    await expect(page.getByText("A seed is a whole number from 0 to")).toBeVisible();
    await expect(page.getByRole("grid")).toHaveCount(0);
    expect(new URL(page.url()).search).toBe("");
  });

  test.describe("on a phone", () => {
    test.use({ hasTouch: true, viewport: { width: 360, height: 740 } });

    test("fits the window and works by touch", async ({ page }) => {
      await page.goto("/");
      await expect(page.getByRole("form", { name: "New puzzle" })).toBeVisible();
      expect(await overflow(page)).toBe(0);
      await page.getByRole("radio", { name: "4 × 4" }).tap();
      await expect(page.getByRole("radio", { name: "4 × 4" })).toBeChecked();
      await page.getByRole("button", { name: "Generate" }).tap();
      await expect(page.getByRole("grid")).toHaveAccessibleName("Puzzle board, 4 by 4 cells");
      expect(await overflow(page)).toBe(0);
    });
  });
});

test.describe("generating", () => {
  test("shows the puzzle of the form, and the address carries the request", async ({ page }) => {
    await page.goto("/");
    await page.getByRole("radio", { name: "Medium" }).check();
    await page.getByRole("button", { name: "Generate" }).click();

    await expect(page.getByRole("grid")).toHaveAccessibleName("Puzzle board, 6 by 6 cells");
    await expect(page.getByText("Difficulty: Medium")).toBeAttached();
    await expect(page.getByRole("gridcell", { name: /, given/ })).toHaveCount(
      count(fixtures.medium6.puzzle.givens),
    );
    await expect(page.getByRole("form")).toHaveCount(0);

    // The seed was drawn at random; the address and the line under the board name it.
    const query = new URL(page.url()).searchParams;
    expect([...query.keys()]).toEqual(["size", "difficulty", "style", "seed"]);
    expect(query.get("size")).toBe("6");
    expect(query.get("difficulty")).toBe("medium");
    expect(query.get("style")).toBe("mixed");
    const seed = query.get("seed") ?? "";
    expect(seed).toMatch(/^(0|[1-9][0-9]{0,19})$/);
    const summary = page.getByRole("list", { name: "This puzzle" });
    await expect(summary.getByRole("listitem")).toHaveText([
      "6 × 6",
      "Mixed",
      "Medium",
      `Seed ${seed}`,
    ]);
  });

  test("a reload shows the same puzzle again", async ({ page }) => {
    await page.goto("/");
    await page.getByRole("button", { name: "Generate" }).click();
    await expect(page.getByRole("grid")).toBeVisible();
    const address = page.url();
    expect(new URL(address).search).toMatch(/^\?size=6&style=mixed&seed=\d+$/);
    const before = await boardLabels(page);
    expect(before).toHaveLength(36);
    const signs = await page.locator(".guchopa-sign").count();

    // An entry of the game is not part of the puzzle and does not survive.
    await cell(page, 0, 2).click();
    await page.reload();
    await expect(page.getByRole("grid")).toBeVisible();
    expect(page.url()).toBe(address);
    expect(await boardLabels(page)).toEqual(before);
    await expect(page.locator(".guchopa-sign")).toHaveCount(signs);
  });

  test("a link with a seed always leads to the same puzzle", async ({ page }) => {
    // Among the 6x6 fixtures, an odd seed selects the medium one.
    await page.goto("/?size=6&seed=1");
    await expect(page.getByRole("gridcell", { name: /, given/ })).toHaveCount(
      count(fixtures.medium6.puzzle.givens),
    );
    await expect(cell(page, 0, 2)).toHaveAccessibleName("Row 1, column 3, rock, given");
    await expect(page.getByRole("list", { name: "This puzzle" })).toContainText("Seed 1");
    expect(new URL(page.url()).search).toBe("?size=6&seed=1");
  });

  test("a link that cannot be served leads to the nearest puzzle and a corrected address", async ({
    page,
  }) => {
    // No size reaches this difficulty, and no board is that large.
    await page.goto("/?size=12&difficulty=master&seed=1");
    await expect(page.getByRole("grid")).toHaveAccessibleName("Puzzle board, 10 by 10 cells");
    await expect(page.getByRole("alert")).toHaveCount(0);
    expect(new URL(page.url()).search).toBe("?size=10&style=mixed&seed=1");
    await expect(page.getByRole("list", { name: "This puzzle" })).toContainText("Seed 1");

    // The corrected address took the place of the link: there is no way back to it.
    await page.getByRole("button", { name: "New puzzle" }).click();
    await expect(page.getByRole("form", { name: "New puzzle" })).toBeVisible();
    await page.goBack();
    await expect(page.getByRole("grid")).toBeVisible();
    expect(new URL(page.url()).search).toBe("?size=10&style=mixed&seed=1");
  });

  test("a link that makes no sense leads to the form", async ({ page }) => {
    await page.goto("/?size=six&seed=1");
    await expect(page.getByRole("form", { name: "New puzzle" })).toBeVisible();
    await expect(page.getByRole("alert")).toHaveCount(0);
  });
});

test.describe("the buttons of a game on the narrowest phone", () => {
  test.use({ hasTouch: true, viewport: { width: 320, height: 568 } });

  test("share one row under a board that fills the window", async ({ page }) => {
    await page.goto("/?size=10&seed=0");
    const buttons = page.getByRole("group", { name: "Game controls" }).getByRole("button");
    await expect(buttons).toHaveCount(5);
    const tops = await buttons.evaluateAll((all) =>
      all.map((button) => Math.round(button.getBoundingClientRect().top)),
    );
    expect(new Set(tops).size).toBe(1);
    expect(await overflow(page)).toBe(0);
  });
});

test.describe("the history", () => {
  test("back returns to the form and forward to the puzzle", async ({ page }) => {
    await page.goto("/");
    await page.getByRole("textbox", { name: "Seed" }).fill("0");
    await page.getByRole("button", { name: "Generate" }).click();
    await expect(page.getByRole("grid")).toBeVisible();
    expect(new URL(page.url()).search).toBe("?size=6&style=mixed&seed=0");
    const puzzle = await boardLabels(page);

    await page.goBack();
    await expect(page.getByRole("form", { name: "New puzzle" })).toBeVisible();
    await expect(page.getByRole("grid")).toHaveCount(0);
    expect(new URL(page.url()).search).toBe("");

    await page.goForward();
    await expect(page.getByRole("grid")).toBeVisible();
    expect(new URL(page.url()).search).toBe("?size=6&style=mixed&seed=0");
    expect(await boardLabels(page)).toEqual(puzzle);
  });

  test("a new puzzle is a step that can be taken back", async ({ page }) => {
    await page.goto("/?size=4&seed=3");
    await expect(page.getByRole("grid")).toHaveAccessibleName("Puzzle board, 4 by 4 cells");

    await page.getByRole("button", { name: "New puzzle" }).click();
    const form = page.getByRole("form", { name: "New puzzle" });
    await expect(form).toBeVisible();
    expect(new URL(page.url()).search).toBe("");
    // The form remembers the settings of the puzzle that was on show.
    await expect(form.getByRole("radio", { name: "4 × 4" })).toBeChecked();

    await page.goBack();
    await expect(page.getByRole("grid")).toHaveAccessibleName("Puzzle board, 4 by 4 cells");
    expect(new URL(page.url()).search).toBe("?size=4&seed=3");
  });
});

test.describe("a game in progress", () => {
  test("is left for a new puzzle only after a question", async ({ page }) => {
    await page.goto("/?size=4&seed=3");
    await cell(page, 0, 2).click();
    await expect(cell(page, 0, 2)).toHaveAccessibleName("Row 1, column 3, rock");

    await page.getByRole("button", { name: "New puzzle" }).click();
    const dialog = page.getByRole("dialog", { name: "Leave this puzzle?" });
    await expect(dialog).toBeVisible();
    await dialog.getByRole("button", { name: "Cancel" }).click();
    await expect(dialog).toHaveCount(0);
    await expect(cell(page, 0, 2)).toHaveAccessibleName("Row 1, column 3, rock");
    expect(new URL(page.url()).search).toBe("?size=4&seed=3");

    await page.getByRole("button", { name: "New puzzle" }).click();
    await dialog.getByRole("button", { name: "New puzzle" }).click();
    await expect(page.getByRole("form", { name: "New puzzle" })).toBeVisible();
    expect(new URL(page.url()).search).toBe("");
  });
});

test.describe("the rules of the game", () => {
  test("open from the start screen and close with their button", async ({ page }) => {
    await page.goto("/");
    await page.getByRole("button", { name: "How to play" }).click();
    const dialog = page.getByRole("dialog", { name: "How to play" });
    await expect(dialog).toBeVisible();
    await expect(dialog.getByRole("listitem")).toHaveCount(3);
    // Each picture is named by what it shows.
    await expect(dialog.getByRole("img")).toHaveCount(3);
    await expect(
      dialog.getByRole("img", { name: "Row 1 is fine. Row 3 holds paper three times in a row." }),
    ).toBeVisible();
    await expect(dialog.getByRole("img", { name: /^Puzzle board/ })).toHaveCount(0);
    // The pictures mark their violations as the board of a game does.
    await expect(dialog.locator(".guchopa-cell[data-conflict]")).toHaveCount(6);

    await dialog.getByRole("button", { name: "Got it" }).click();
    await expect(dialog).toHaveCount(0);
    await expect(page.getByRole("button", { name: "How to play" })).toBeFocused();
  });

  test("open from the player and close with Escape, and the game goes on", async ({ page }) => {
    await page.goto("/?size=6&seed=0");
    await cell(page, 0, 2).click();
    await page.getByRole("button", { name: "How to play" }).click();
    const dialog = page.getByRole("dialog", { name: "How to play" });
    await expect(dialog).toBeVisible();
    await expect(dialog.getByText(/^Hint explains the next step/)).toBeAttached();

    // The text has the focus and scrolls with the keyboard; keys are no moves.
    await page.keyboard.press("End");
    await expect(dialog.getByText(/^Hint explains the next step/)).toBeInViewport();
    await page.keyboard.press("2");
    await page.keyboard.press("Escape");
    await expect(dialog).toHaveCount(0);
    await expect(cell(page, 0, 2)).toHaveAccessibleName("Row 1, column 3, rock");
  });

  test.describe("on a phone", () => {
    test.use({ hasTouch: true, viewport: { width: 360, height: 740 } });

    test("fit the window, with the button that closes them in view", async ({ page }) => {
      await page.goto("/");
      await page.getByRole("button", { name: "How to play" }).tap();
      const dialog = page.getByRole("dialog", { name: "How to play" });
      await expect(dialog).toBeVisible();
      const box = await dialog.boundingBox();
      expect(box?.x).toBeGreaterThanOrEqual(0);
      expect((box?.x ?? 0) + (box?.width ?? 0)).toBeLessThanOrEqual(360);
      expect((box?.y ?? 0) + (box?.height ?? 0)).toBeLessThanOrEqual(740);
      const close = dialog.getByRole("button", { name: "Got it" });
      await expect(close).toBeInViewport();
      await close.tap();
      await expect(dialog).toHaveCount(0);
    });
  });
});

test.describe("the rules of the game on a tablet", () => {
  test.use({ hasTouch: true, viewport: { width: 768, height: 1024 } });

  test("stay open after the tap on their button", async ({ page }) => {
    // The board is wide enough for the button to lie beside the dialog.
    await page.goto("/?size=10&seed=0");
    await expect(page.getByRole("grid")).toBeVisible();
    await page.getByRole("button", { name: "How to play" }).tap();
    const dialog = page.getByRole("dialog", { name: "How to play" });
    await expect(dialog).toBeVisible();
    await expect(dialog.locator(".guchopa-help-body")).toBeFocused();
    await dialog.getByRole("button", { name: "Got it" }).tap();
    await expect(dialog).toHaveCount(0);
    await expect(page.locator(".guchopa-cell[data-selected]")).toHaveCount(0);
  });
});

test.describe("a hint", () => {
  test("is stepped through and applied", async ({ page }) => {
    // On the first board of this puzzle the engine answers with a prepared step.
    await page.goto("/?size=6&seed=0");
    await expect(cell(page, 2, 2)).toHaveAccessibleName(/^Row 3, column 3, empty/);
    await page.getByRole("button", { name: "Hint" }).click();

    const panel = page.getByRole("region", { name: "Hint" });
    await expect(panel).toBeVisible();
    await expect(panel).toContainText("Pair");
    await expect(panel).toContainText("Step 1 of 2");
    await expect(panel).toContainText("Look at row 3.");
    // The first frame points at the row and gives nothing away.
    await expect(page.locator('.guchopa-cell[data-highlight="line"]')).toHaveCount(6);
    await expect(page.locator(".guchopa-hand[data-ghost]")).toHaveCount(0);
    await expect(panel.getByRole("button", { name: "Apply" })).toHaveCount(0);

    await panel.getByRole("button", { name: "Next" }).click();
    await expect(panel).toContainText("Step 2 of 2");
    await expect(panel).toContainText("So the cells in columns 3 and 6 must be rock.");
    await expect(page.locator(".guchopa-hand[data-ghost]")).toHaveCount(2);
    await expect(page.locator('.guchopa-cell[data-highlight="target"]')).toHaveCount(2);

    await panel.getByRole("button", { name: "Back" }).click();
    await expect(panel).toContainText("Step 1 of 2");
    await panel.getByRole("button", { name: "Next" }).click();
    await panel.getByRole("button", { name: "Apply" }).click();

    await expect(panel).toBeHidden();
    await expect(cell(page, 2, 2)).toHaveAccessibleName(/^Row 3, column 3, rock/);
    await expect(cell(page, 2, 5)).toHaveAccessibleName(/^Row 3, column 6, rock/);
    await expect(page.locator(".guchopa-hand[data-ghost]")).toHaveCount(0);

    // The step is one move, and the hint was counted.
    await page.getByRole("button", { name: "Undo" }).click();
    await expect(cell(page, 2, 2)).toHaveAccessibleName(/^Row 3, column 3, empty/);
    await expect(cell(page, 2, 5)).toHaveAccessibleName(/^Row 3, column 6, empty/);
  });

  test.describe("that is longer than a short phone leaves room for", () => {
    test.use({ viewport: { width: 360, height: 640 }, hasTouch: true });

    test("stays in view together with the cells it explains", async ({ page }) => {
      // One entry leads to a board for which the engine has a step with a long explanation.
      await page.goto("/?size=6&seed=1");
      await cell(page, 2, 1).tap();
      await cell(page, 2, 1).tap();
      await expect(cell(page, 2, 1)).toHaveAccessibleName(/^Row 3, column 2, paper/);
      await page.getByRole("button", { name: "Hint" }).tap();
      const panel = page.getByRole("region", { name: "Hint" });
      await panel.getByRole("button", { name: "Next" }).tap();
      await expect(panel).toContainText("Step 2 of 2");
      await expect(page.locator('.guchopa-cell[data-highlight="target"]')).toHaveCount(4);

      // What is cut off by the window, once the page has settled.
      const cutOff = () =>
        page.evaluate(() => {
          const marked =
            '.guchopa-cell[data-highlight="target"], .guchopa-cell[data-highlight="cell"]';
          const parts = `${marked}, [role="grid"], .guchopa-hint, .guchopa-hint-actions button`;
          return [...document.querySelectorAll(parts)]
            .filter((element) => {
              const box = element.getBoundingClientRect();
              return box.top < 0 || box.bottom > window.innerHeight;
            })
            .map((element) => element.getAttribute("aria-label") ?? element.className);
        });
      await expect.poll(cutOff).toEqual([]);

      // The text is longer than its room: it scrolls inside the panel, also by keyboard.
      const text = panel.locator(".guchopa-hint-text");
      await expect(text).toHaveAttribute("tabindex", "0");
      await expect(
        panel.getByText(/^So the cells in rows 1, 4 and 6 must be rock/),
      ).not.toBeInViewport();
      await text.evaluate((element) => {
        element.scrollTop = element.scrollHeight;
      });
      await expect(
        panel.getByText(/^So the cells in rows 1, 4 and 6 must be rock/),
      ).toBeInViewport();
      expect(await cutOff()).toEqual([]);
      expect(await overflow(page)).toBe(0);
    });
  });

  test("lies beside the board on a wide window and under it on a phone", async ({ page }) => {
    await page.goto("/?size=6&seed=0");
    await page.getByRole("button", { name: "Hint" }).click();
    const panel = page.getByRole("region", { name: "Hint" });
    await expect(panel).toBeVisible();
    const grid = page.getByRole("grid");
    const wide = { panel: await panel.boundingBox(), grid: await grid.boundingBox() };
    expect(wide.panel?.x).toBeGreaterThan((wide.grid?.x ?? 0) + (wide.grid?.width ?? 0));
    expect(await overflow(page)).toBe(0);

    await page.setViewportSize({ width: 360, height: 740 });
    const narrow = { panel: await panel.boundingBox(), grid: await grid.boundingBox() };
    expect(narrow.panel?.y).toBeGreaterThan((narrow.grid?.y ?? 0) + (narrow.grid?.height ?? 0));
    expect(await overflow(page)).toBe(0);
  });
});
