import { expect, test, type Page, type Route } from "@playwright/test";
import type { Cell, Hand } from "../../player/src/engine/types.js";
import {
  allGenerated,
  boardNames,
  cellAt,
  cellName,
  consoleProblems,
  emptyCells,
  first,
  foundPuzzles,
  generated,
  handAt,
  HAND_NAMES,
  nearestDifficulty,
  offeredDifficulties,
  offeredSizes,
  queryOf,
  shownNames,
  shownSigns,
  signMarks,
  startSettings,
  STYLE_NAMES,
  TIER_NAMES,
  TIERS,
} from "./contract.js";
import {
  excess,
  expectOneRow,
  expectTouchTargets,
  LAYOUT,
  lines,
  overflow,
  shownBoard,
  shownButtons,
} from "./layout.js";

// Puzzles that the contract file pins, each with the link that leads to it.
const small = generated("generate-with-defaults");
const easy = generated("generate-easy");
const master = generated("generate-master");

const sizes = offeredSizes().map(({ size }) => size);
const largest = Math.max(...sizes);
// What the form starts with. The tests take it from what the engine offers
// and never name a size, a style or a difficulty of their own, so that they
// hold for whatever the engine offers next.
const start = startSettings();

/** The name of a size in the form. */
function sizeName(size: number): string {
  return `${size} × ${size}`;
}

/** The start of the name of a cell: its place and what it holds. */
function holding(cell: Cell, hand: Hand | null): RegExp {
  const held = hand === null ? "empty" : HAND_NAMES[hand];
  return new RegExp(`^Row ${cell.row + 1}, column ${cell.col + 1}, ${held}`);
}

test.describe("the page before its script has run", { tag: LAYOUT }, () => {
  test("shows the header and a line that waits, and has an icon", async ({ page }) => {
    // The script of the page is held back, as on a slow connection.
    const held: Route[] = [];
    await page.route(/\/assets\/index-[^/]*\.js$/, (route) => {
      held.push(route);
    });
    await page.goto("./", { waitUntil: "commit" });
    await expect(page.getByRole("heading", { level: 1, name: "guchopa" })).toBeVisible();
    await expect(page.getByText("Logic puzzles with rock, paper, scissors.")).toBeVisible();
    const line = page.getByText("Loading…");
    await expect(line).toBeVisible();
    const top = (await line.boundingBox())?.y;
    expect(held).toHaveLength(1);

    const icon = (await page.locator('link[rel="icon"]').getAttribute("href")) ?? "";
    const answer = await page.request.get(new URL(icon, page.url()).href);
    expect(answer.ok()).toBe(true);
    expect(answer.headers()["content-type"]).toContain("image/svg+xml");

    // The engine is held back next, so that the app shows its own line: in the same place.
    const engine: Route[] = [];
    await page.route(/\.wasm(\?.*)?$/, (route) => {
      engine.push(route);
    });
    for (const route of held) await route.continue();
    await expect(page.getByRole("status")).toHaveText("Loading…");
    expect((await page.getByRole("status").boundingBox())?.y).toBe(top);
    await expect.poll(() => engine.length).toBe(1);
    for (const route of engine) await route.continue();
    await expect(page.getByRole("form", { name: "New puzzle" })).toBeVisible();
  });
});

test.describe("the start screen", () => {
  test("shows the form with what the engine offers", async ({ page }) => {
    await page.goto("./");
    await expect(page.getByRole("heading", { level: 1, name: "guchopa" })).toBeVisible();
    const form = page.getByRole("form", { name: "New puzzle" });
    await expect(form).toBeVisible();
    // The sizes are those of the engine, and so are the difficulties of the size and style.
    const offered = form.getByRole("group", { name: "Size" }).getByRole("radio");
    await expect(offered).toHaveCount(sizes.length);
    for (const size of sizes) {
      await expect(form.getByRole("radio", { name: sizeName(size) })).toBeVisible();
    }
    await expect(form.getByRole("radio", { name: sizeName(start.size) })).toBeChecked();
    await expect(form.getByRole("radio", { name: STYLE_NAMES[start.style] })).toBeChecked();
    // The easiest puzzles come first; any difficulty is a choice of its own.
    await expect(form.getByRole("radio", { name: TIER_NAMES[start.difficulty] })).toBeChecked();
    const tiers = start.difficulties.map((tier) => TIER_NAMES[tier]);
    await expect(
      form.getByRole("group", { name: "Difficulty" }).locator(".guchopa-chip"),
    ).toHaveText(["Any", ...tiers]);
    await expect(form.getByRole("textbox", { name: "Seed" })).toHaveValue("");
    await expect(page.getByRole("grid")).toHaveCount(0);
    expect(new URL(page.url()).search).toBe("");
  });

  test("offers only the difficulties of the chosen size", async ({ page }) => {
    // A difficulty that can be asked for with the mixed puzzles of one size and not of another.
    const mixed = sizes.filter((size) => offeredDifficulties(size, "mixed").length > 0);
    const pairs = mixed.flatMap((from) =>
      mixed.flatMap((to) =>
        offeredDifficulties(from, "mixed")
          .filter((tier) => !offeredDifficulties(to, "mixed").includes(tier))
          .map((tier) => ({ from, to, tier })),
      ),
    );
    const [pair] = pairs;
    test.skip(pair === undefined, "every size offers the same difficulties");
    if (pair === undefined) return;

    await page.goto("./");
    const difficulties = page.getByRole("group", { name: "Difficulty" }).getByRole("radio");
    await page.getByRole("radio", { name: sizeName(pair.from) }).check();
    await page.getByRole("radio", { name: STYLE_NAMES.mixed }).check();
    await expect(difficulties).toHaveCount(offeredDifficulties(pair.from, "mixed").length + 1);
    await page.getByRole("radio", { name: TIER_NAMES[pair.tier] }).check();
    await page.getByRole("radio", { name: sizeName(pair.to) }).check();
    await expect(difficulties).toHaveCount(offeredDifficulties(pair.to, "mixed").length + 1);
    await expect(page.getByRole("radio", { name: TIER_NAMES[pair.tier] })).toHaveCount(0);
    // The nearest difficulty takes its place.
    const nearest = nearestDifficulty(offeredDifficulties(pair.to, "mixed"), pair.tier);
    await expect(page.getByRole("radio", { name: TIER_NAMES[nearest] })).toBeChecked();
  });

  test("keeps the keyboard in the form and names the puzzle that arrives", async ({ page }) => {
    await page.goto("./");
    const generate = page.getByRole("button", { name: "Generate" });
    await expect(generate).toBeVisible();
    await expect(page.getByRole("group", { name: "Puzzles" })).toBeVisible();
    await page.getByRole("textbox", { name: "Seed" }).fill(small.request.seed);
    await page.getByRole("radio", { name: sizeName(small.request.size) }).check();
    // The puzzle of the contract file is made without a difficulty.
    await page.getByRole("radio", { name: "Any" }).check();
    await generate.focus();
    await page.keyboard.press("Enter");
    await expect(page.getByRole("grid")).toBeVisible();
    // The button is gone. The focus is on the app, whose name tells which puzzle this is.
    const app = page.locator(".guchopa-app");
    await expect(app).toBeFocused();
    await expect(app).toHaveAccessibleName(
      `Puzzle: ${sizeName(small.request.size)}, Mixed, Any difficulty, seed ${small.request.seed}`,
    );
  });

  test("refuses a seed that is not a number", async ({ page }) => {
    await page.goto("./");
    const seed = page.getByRole("textbox", { name: "Seed" });
    await seed.fill("12x");
    await page.getByRole("button", { name: "Generate" }).click();
    await expect(seed).toHaveAttribute("aria-invalid", "true");
    await expect(seed).toBeFocused();
    await expect(page.getByText("A seed is a whole number from 0 to")).toBeVisible();
    await expect(page.getByRole("grid")).toHaveCount(0);
    expect(new URL(page.url()).search).toBe("");
  });

  test.describe("on a phone", { tag: LAYOUT }, () => {
    test.use({ hasTouch: true, viewport: { width: 360, height: 740 } });

    test("fits the window and works by touch", async ({ page }) => {
      await page.goto("./");
      await expect(page.getByRole("form", { name: "New puzzle" })).toBeVisible();
      expect(await overflow(page)).toBe(0);
      // The whole form is in view for either game, down to the button that sends it.
      const names = page.getByRole("group", { name: "Game" }).getByRole("radio");
      await expect(names).toHaveCount(2);
      for (const game of ["Rock, paper and scissors", "Rock and paper"]) {
        await page.getByRole("radio", { name: game }).tap();
        await expect(page.getByRole("radio", { name: game })).toBeChecked();
        await expect(page.getByRole("button", { name: "Generate" })).toBeInViewport({ ratio: 1 });
        expect(await excess(page)).toBe(0);
        await expectTouchTargets(page.getByRole("form").getByRole("radio"));
      }
      const smallest = Math.min(...sizes);
      await page.getByRole("radio", { name: sizeName(smallest) }).tap();
      await expect(page.getByRole("radio", { name: sizeName(smallest) })).toBeChecked();
      await page.getByRole("button", { name: "Generate" }).tap();
      await expect(page.getByRole("grid")).toHaveAccessibleName(
        `Puzzle board, ${smallest} by ${smallest} cells`,
      );
      expect(await overflow(page)).toBe(0);
    });
  });

  for (const [width, height, text] of [
    [320, 568, "100%"],
    [360, 740, "112.5%"],
  ] as const) {
    test.describe(`in a window of ${width} by ${height}, text at ${text}`, { tag: LAYOUT }, () => {
      test.use({ viewport: { width, height } });

      test("keeps its title and the button of the rules on one line", async ({ page }) => {
        await page.goto("./");
        const form = page.getByRole("form", { name: "New puzzle" });
        await expect(form).toBeVisible();
        // As for a visitor who sets a larger font size.
        await page.addStyleTag({ content: `html { font-size: ${text}; }` });
        expect(await lines(form.getByRole("heading", { name: "New puzzle" }))).toBe(1);
        expect(await lines(form.getByRole("button", { name: "How to play" }))).toBe(1);
        for (const { name, side, space, hidden } of await shownButtons(page)) {
          expect(side, `the shorter side of ${name}`).toBeGreaterThanOrEqual(44);
          expect(space, `the space beside the label of ${name}`).toBeGreaterThan(4);
          expect(hidden, `what ${name} does not show of its label`).toBe(0);
        }
        await expectTouchTargets(form.getByRole("radio"));
        expect(await overflow(page)).toBe(0);
      });
    });
  }
});

test.describe("generating", () => {
  test("shows the puzzle of the form, and the address carries the request", async ({ page }) => {
    // A difficulty of the settings that the form starts with, not the chosen one if there is another.
    const { size, style, difficulty, difficulties } = start;
    const tier = difficulties[1] ?? difficulty;
    await page.goto("./");
    await page.getByRole("radio", { name: TIER_NAMES[tier] }).check();
    await page.getByRole("button", { name: "Generate" }).click();

    await expect(page.getByRole("grid")).toHaveAccessibleName(
      `Puzzle board, ${size} by ${size} cells`,
    );
    await expect(page.getByText(`Difficulty: ${TIER_NAMES[tier]}`)).toBeAttached();
    await expect(page.getByRole("form")).toHaveCount(0);

    // The seed was drawn at random; the address and the line under the board name it.
    const query = new URL(page.url()).searchParams;
    expect([...query.keys()]).toEqual(["size", "difficulty", "style", "seed"]);
    expect(query.get("size")).toBe(String(size));
    expect(query.get("difficulty")).toBe(tier);
    expect(query.get("style")).toBe(style);
    const seed = query.get("seed") ?? "";
    expect(seed).toMatch(/^(0|[1-9][0-9]{0,19})$/);
    const summary = page.getByRole("list", { name: "This puzzle" });
    await expect(summary.getByRole("listitem")).toHaveText([
      sizeName(size),
      STYLE_NAMES[style],
      TIER_NAMES[tier],
      `Seed ${seed}`,
    ]);
  });

  test("a reload shows the same puzzle again", async ({ page }) => {
    await page.goto("./");
    await page.getByRole("button", { name: "Generate" }).click();
    await expect(page.getByRole("grid")).toBeVisible();
    const address = page.url();
    expect(new URL(address).search).toMatch(
      new RegExp(
        `^\\?size=${start.size}&difficulty=${start.difficulty}&style=${start.style}&seed=\\d+$`,
      ),
    );
    const before = await shownNames(page);
    expect(before).toHaveLength(start.size ** 2);
    const signs = await shownSigns(page);

    // An entry of the game is not part of the puzzle and does not survive.
    // The seed is a random one, so the entry can break a rule: the test asks
    // only that a cell was filled.
    const empty = page.getByRole("gridcell", { name: /, empty/ });
    const count = await empty.count();
    await empty.first().click();
    await expect(empty).toHaveCount(count - 1);
    await page.reload();
    await expect(page.getByRole("grid")).toBeVisible();
    expect(page.url()).toBe(address);
    expect(await shownNames(page)).toEqual(before);
    expect(await shownSigns(page)).toEqual(signs);
  });

  test("a link with a seed always leads to the same puzzle", async ({ page }) => {
    // The puzzle that the engine makes for this request natively, from the contract file.
    await page.goto(small.link);
    await expect(page.getByRole("grid")).toBeVisible();
    expect(await shownNames(page)).toEqual(boardNames(small.puzzle));
    expect(await shownSigns(page)).toEqual(signMarks(small.puzzle));
    await expect(
      page.getByText(`Difficulty: ${TIER_NAMES[small.result.difficulty]}`),
    ).toBeAttached();
    await expect(page.getByRole("list", { name: "This puzzle" })).toContainText(
      `Seed ${small.request.seed}`,
    );
    expect(new URL(page.url()).search).toBe(queryOf(small.request));
  });

  test("a link to a size that is not offered leads to the nearest one and a corrected address", async ({
    page,
  }) => {
    const style = offeredDifficulties(largest, "mixed").length > 0 ? "mixed" : null;
    test.skip(style === null, "the largest size has no mixed puzzles");
    const corrected = `?size=${largest}&style=mixed&seed=1`;

    await page.goto(`./?size=${largest + 4}&seed=1`);
    await expect(page.getByRole("grid")).toHaveAccessibleName(
      `Puzzle board, ${largest} by ${largest} cells`,
    );
    await expect(page.getByRole("alert")).toHaveCount(0);
    expect(new URL(page.url()).search).toBe(corrected);
    await expect(page.getByRole("list", { name: "This puzzle" })).toContainText("Seed 1");

    // The corrected address took the place of the link: there is no way back to it.
    await page.getByRole("button", { name: "New puzzle" }).click();
    await expect(page.getByRole("form", { name: "New puzzle" })).toBeVisible();
    await page.goBack();
    await expect(page.getByRole("grid")).toBeVisible();
    expect(new URL(page.url()).search).toBe(corrected);
  });

  test("a link to a difficulty that is not offered leads to a puzzle of the nearest one", async ({
    page,
  }) => {
    // A size, a style and a difficulty that the engine does not offer together.
    const gaps = offeredSizes().flatMap(({ size, styles }) =>
      styles.flatMap(({ style, difficulties }) =>
        TIERS.filter((tier) => difficulties.length > 0 && !difficulties.includes(tier)).map(
          (tier) => ({ size, style, tier, nearest: nearestDifficulty(difficulties, tier) }),
        ),
      ),
    );
    const [gap] = gaps;
    test.skip(gap === undefined, "every size and style offers every difficulty");
    if (gap === undefined) return;

    await page.goto(`./?size=${gap.size}&difficulty=${gap.tier}&style=${gap.style}&seed=1`);
    await expect(page.getByRole("grid")).toHaveAccessibleName(
      `Puzzle board, ${gap.size} by ${gap.size} cells`,
    );
    await expect(page.getByRole("alert")).toHaveCount(0);
    expect(new URL(page.url()).search).toBe(
      `?size=${gap.size}&difficulty=${gap.nearest}&style=${gap.style}&seed=1`,
    );
    await expect(page.getByText(`Difficulty: ${TIER_NAMES[gap.nearest]}`)).toBeAttached();
    await expect(page.getByRole("list", { name: "This puzzle" })).toContainText(
      TIER_NAMES[gap.nearest],
    );
  });

  test("a link without a difficulty can lead to a rating that the form does not offer", async ({
    page,
  }) => {
    // The difficulties of the engine are those that can be asked for. Without
    // one, a seed gives whatever came up, now and then a rating outside them.
    const problems = consoleProblems(page);
    for (const { request, rating } of foundPuzzles().unlisted) {
      const { size, style } = request;
      const offered = offeredDifficulties(size, style);
      expect(offered).not.toContain(rating);

      const link = queryOf(request);
      await page.goto(`./${link}`);
      await expect(page.getByRole("grid")).toHaveAccessibleName(
        `Puzzle board, ${size} by ${size} cells`,
      );
      await expect(page.getByText(`Difficulty: ${TIER_NAMES[rating]}`)).toBeAttached();
      await expect(page).toHaveTitle(new RegExp(TIER_NAMES[rating]));
      await expect(page.getByRole("alert")).toHaveCount(0);
      // The address and the line under the board tell what was asked for.
      expect(new URL(page.url()).search).toBe(link);
      await expect(
        page.getByRole("list", { name: "This puzzle" }).getByRole("listitem"),
      ).toHaveText([sizeName(size), STYLE_NAMES[style], "Any difficulty", `Seed ${request.seed}`]);
      await page.reload();
      await expect(page.getByText(`Difficulty: ${TIER_NAMES[rating]}`)).toBeAttached();
      expect(new URL(page.url()).search).toBe(link);

      // The form for the next puzzle starts from the request, not from the rating.
      await page.getByRole("button", { name: "New puzzle" }).click();
      const form = page.getByRole("form", { name: "New puzzle" });
      await expect(form.getByRole("radio", { name: sizeName(size) })).toBeChecked();
      await expect(form.getByRole("radio", { name: STYLE_NAMES[style] })).toBeChecked();
      await expect(form.getByRole("radio", { name: "Any" })).toBeChecked();
      await expect(
        form.getByRole("group", { name: "Difficulty" }).locator(".guchopa-chip"),
      ).toHaveText(["Any", ...offered.map((tier) => TIER_NAMES[tier])]);
      await expect(form.getByRole("radio", { name: TIER_NAMES[rating] })).toHaveCount(0);
    }
    expect(problems).toEqual([]);
  });

  test("a link that makes no sense leads to the form, which says so", async ({ page }) => {
    await page.goto("./?size=six&seed=1");
    const form = page.getByRole("form", { name: "New puzzle" });
    await expect(form).toBeVisible();
    const line = page.getByText("This link does not lead to a puzzle.");
    await expect(line).toBeVisible();
    await expect(page.getByRole("alert")).toHaveCount(0);
    // The address stays, for the visitor to see what is wrong with it.
    expect(new URL(page.url()).search).toBe("?size=six&seed=1");

    await form.getByRole("button", { name: "Generate" }).click();
    await expect(page.getByRole("grid")).toBeVisible();
    await expect(line).toHaveCount(0);
  });

  test("a link without a request leads to the form, without a word about the link", async ({
    page,
  }) => {
    await page.goto("./?utm_source=somewhere");
    await expect(page.getByRole("form", { name: "New puzzle" })).toBeVisible();
    await expect(page.getByText("This link does not lead to a puzzle.")).toHaveCount(0);
  });
});

test.describe("the buttons of a game on the narrowest phone", { tag: LAYOUT }, () => {
  test.use({ hasTouch: true, viewport: { width: 320, height: 568 } });

  test("share one row under the largest board", async ({ page }) => {
    await page.goto(`./?size=${largest}&seed=0`);
    await expect(page.getByRole("grid")).toBeVisible();
    await expectOneRow(page);
    expect(await overflow(page)).toBe(0);
  });
});

test.describe("the board of a game", { tag: LAYOUT }, () => {
  /** The least width of a cell, in pixels. */
  const LEAST = 32;

  for (const [width, height] of [
    [360, 740],
    [390, 844],
    [1280, 800],
  ] as const) {
    test.describe(`in a window of ${width} by ${height}`, () => {
      test.use({ viewport: { width, height } });

      test("has cells for a finger in every size, and scrolls in its frame where it is wider", async ({
        page,
      }) => {
        for (const size of sizes) {
          await page.goto(`./?size=${size}&seed=0`);
          await expect(page.getByRole("grid")).toHaveAccessibleName(
            `Puzzle board, ${size} by ${size} cells`,
          );
          const { cell, frame, beyond } = await shownBoard(page);
          expect(cell, `a cell of ${size} by ${size}`).toBeGreaterThanOrEqual(LEAST);
          expect(frame.left).toBeGreaterThanOrEqual(0);
          expect(frame.right).toBeLessThanOrEqual(width);
          expect(beyond.down).toBe(0);
          // Cells of this size and the space between them, 4 pixels each.
          const least = size * LEAST + (size - 1) * 4;
          if (least <= width) expect(beyond.across, `${size} by ${size}`).toBe(0);
          else expect(beyond.across, `${size} by ${size}`).toBeGreaterThanOrEqual(least - width);

          // The page is as wide as the window, and everything down to the controls is in view.
          await expectOneRow(page);
          expect(await overflow(page)).toBe(0);
          expect(await excess(page)).toBe(0);
        }
      });
    });
  }

  test.describe("that is wider than a phone", () => {
    test.use({ hasTouch: true, viewport: { width: 360, height: 740 } });

    test("scrolls to the cell that the keyboard selects, and the page stays", async ({ page }) => {
      await page.goto(`./?size=${largest}&seed=0`);
      await expect(page.getByRole("grid")).toBeVisible();
      expect((await shownBoard(page)).beyond.across).toBeGreaterThan(0);
      const corner = cellAt(page, { row: 0, col: 0 });
      const end = cellAt(page, { row: 0, col: largest - 1 });
      await corner.focus();
      for (let step = 1; step < largest; step += 1) await page.keyboard.press("ArrowRight");
      await expect(end).toBeFocused();
      await expect(end).toBeInViewport({ ratio: 1 });
      await expect(corner).not.toBeInViewport();
      for (let step = 1; step < largest; step += 1) await page.keyboard.press("ArrowLeft");
      await expect(corner).toBeFocused();
      await expect(corner).toBeInViewport({ ratio: 1 });
      expect(await overflow(page)).toBe(0);
      expect(await page.evaluate(() => [window.scrollX, window.scrollY])).toEqual([0, 0]);
    });

    // A hint on a board with a wrong entry is a check: it marks the entry and tells of it.
    const tap = (name: string) => (page: Page) =>
      page.getByRole("button", { name, exact: true }).tap();
    for (const [name, ask] of [
      ["the button of the check", tap("Check")],
      ["the button of a hint", tap("Hint")],
      ["the key of a hint", (page: Page) => page.keyboard.press("h")],
    ] as const) {
      test(`scrolls to a wrong entry out of sight that ${name} finds`, async ({ page }) => {
        const { puzzle, solution, link } = first(
          allGenerated().filter(
            ({ puzzle: { rules, size } }) => rules.hands === 2 && size === largest,
          ),
          "puzzle of the largest size",
        );
        const emptyIn = (column: number) =>
          first(
            emptyCells(puzzle).filter(({ col }) => col === column),
            `empty cell in column ${column + 1}`,
          );
        const enter = async (cell: Cell, hand: Hand) => {
          // Rock comes with the first tap and paper with the second one.
          for (let taps = 0; taps <= hand; taps += 1) await cellAt(page, cell).tap();
          await expect(cellAt(page, cell)).toHaveAccessibleName(holding(cell, hand));
        };
        const [near, far] = [emptyIn(0), emptyIn(largest - 1)];
        await page.goto(link);
        await expect(page.getByRole("grid")).toBeVisible();
        await enter(far, handAt(solution, far) === 0 ? 1 : 0);
        await enter(near, handAt(solution, near));

        // The cell in the first column has the focus. It does so each time that it is asked.
        for (let times = 0; times < 2; times += 1) {
          await cellAt(page, { row: far.row, col: 0 }).scrollIntoViewIfNeeded();
          await expect(cellAt(page, far)).not.toBeInViewport();
          await ask(page);
          await expect(page.getByRole("status")).toHaveText(/^1 entry is incorrect\./);
          await expect(cellAt(page, far)).toHaveAccessibleName(/, incorrect/);
          await expect(cellAt(page, far)).toBeInViewport({ ratio: 1 });
          expect(await overflow(page)).toBe(0);
          expect(await page.evaluate(() => [window.scrollX, window.scrollY])).toEqual([0, 0]);
        }
      });
    }

    test("starts with its first columns, also on a page written from right to left", async ({
      page,
    }) => {
      for (const direction of ["ltr", "rtl"]) {
        await page.addInitScript((dir) => {
          document.addEventListener("DOMContentLoaded", () => {
            document.documentElement.dir = dir;
          });
        }, direction);
        await page.goto(`./?size=${largest}&seed=0`);
        await expect(page.getByRole("grid")).toBeVisible();
        const { scrolled, beyond } = await shownBoard(page);
        expect(beyond.across).toBeGreaterThan(0);
        expect(scrolled, direction).toBe(0);
        await expect(cellAt(page, { row: 0, col: 0 })).toBeInViewport({ ratio: 1 });
        expect(await overflow(page)).toBe(0);
      }
    });
  });
});

test.describe("the history", () => {
  test("back returns to the form and forward to the puzzle", async ({ page }) => {
    await page.goto("./");
    await page.getByRole("textbox", { name: "Seed" }).fill("0");
    await page.getByRole("button", { name: "Generate" }).click();
    await expect(page.getByRole("grid")).toBeVisible();
    const { size, difficulty, style } = start;
    const query = `?size=${size}&difficulty=${difficulty}&style=${style}&seed=0`;
    expect(new URL(page.url()).search).toBe(query);
    const puzzle = await shownNames(page);
    // The title of the page tells the entries of the history apart.
    const title = new RegExp(`^${size}\\s×\\s${size} ${TIER_NAMES[difficulty]}, seed 0 · guchopa$`);
    await expect(page).toHaveTitle(title);

    await page.goBack();
    await expect(page.getByRole("form", { name: "New puzzle" })).toBeVisible();
    await expect(page.getByRole("grid")).toHaveCount(0);
    expect(new URL(page.url()).search).toBe("");
    await expect(page).toHaveTitle("guchopa");

    await page.goForward();
    await expect(page.getByRole("grid")).toBeVisible();
    expect(new URL(page.url()).search).toBe(query);
    expect(await shownNames(page)).toEqual(puzzle);
    await expect(page).toHaveTitle(title);
  });

  test("a new puzzle is a step that can be taken back", async ({ page }) => {
    // A link of the contract file, which the engine is sure to serve as it is.
    const { size } = small.request;
    const board = `Puzzle board, ${size} by ${size} cells`;
    await page.goto(small.link);
    await expect(page.getByRole("grid")).toHaveAccessibleName(board);

    await page.getByRole("button", { name: "New puzzle" }).click();
    const form = page.getByRole("form", { name: "New puzzle" });
    await expect(form).toBeVisible();
    expect(new URL(page.url()).search).toBe("");
    // The form remembers the settings of the puzzle that was on show.
    await expect(form.getByRole("radio", { name: sizeName(size) })).toBeChecked();

    await page.goBack();
    await expect(page.getByRole("grid")).toHaveAccessibleName(board);
    expect(new URL(page.url()).search).toBe(queryOf(small.request));
  });
});

test.describe("a game in progress", () => {
  test("is left for a new puzzle only after a question", async ({ page }) => {
    const place = first(emptyCells(small.puzzle), "empty cell");
    await page.goto(small.link);
    await cellAt(page, place).click();
    await expect(cellAt(page, place)).toHaveAccessibleName(holding(place, 0));

    await page.getByRole("button", { name: "New puzzle" }).click();
    const dialog = page.getByRole("dialog", { name: "Leave this puzzle?" });
    await expect(dialog).toBeVisible();
    await dialog.getByRole("button", { name: "Cancel" }).click();
    await expect(dialog).toHaveCount(0);
    await expect(cellAt(page, place)).toHaveAccessibleName(holding(place, 0));
    expect(new URL(page.url()).search).toBe(queryOf(small.request));

    await page.getByRole("button", { name: "New puzzle" }).click();
    await dialog.getByRole("button", { name: "New puzzle" }).click();
    await expect(page.getByRole("form", { name: "New puzzle" })).toBeVisible();
    expect(new URL(page.url()).search).toBe("");
  });
});

test.describe("the rules of the game", () => {
  test("open from the start screen and close with their button", async ({ page }) => {
    await page.goto("./");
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
    const place = first(emptyCells(easy.puzzle), "empty cell");
    await page.goto(easy.link);
    await cellAt(page, place).click();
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
    await expect(cellAt(page, place)).toHaveAccessibleName(holding(place, 0));
  });

  test.describe("on a phone", { tag: LAYOUT }, () => {
    test.use({ hasTouch: true, viewport: { width: 360, height: 740 } });

    test("fit the window, with the button that closes them in view", async ({ page }) => {
      await page.goto("./");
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

    test("have the same pictures whatever the size of the board", async ({ page }) => {
      const pictures = async (link: string) => {
        await page.goto(link);
        await page.getByRole("button", { name: "How to play" }).tap();
        const boards = page.getByRole("dialog").locator(".guchopa-board-frame");
        await expect(boards).toHaveCount(3);
        return boards.evaluateAll((frames) =>
          frames.map((frame) => {
            const { left, right } = frame.getBoundingClientRect();
            return { left, right, beyond: frame.scrollWidth - frame.clientWidth };
          }),
        );
      };
      const [small, large] = [Math.min(...sizes), largest].map((size) => `./?size=${size}&seed=0`);
      const shown = await pictures(small ?? "");
      expect(shown.map(({ beyond }) => beyond)).toEqual([0, 0, 0]);
      expect(await pictures(large ?? "")).toEqual(shown);
    });
  });
});

test.describe("in a dialog of the site around it", () => {
  // The browser closes the first one on an Escape that nobody has used, and the second one is made
  // of other elements, for which a script of the site does the same.
  for (const kind of ["dialog", "div"] as const) {
    test(`a game uses the Escape key first, and the ${kind} closes last`, async ({ page }) => {
      const place = first(emptyCells(easy.puzzle), "empty cell");
      await page.goto(easy.link);
      await expect(page.getByRole("grid")).toBeVisible();
      await page.locator("#root").evaluate((app, name) => {
        const around = document.createElement(name);
        around.id = "around";
        app.before(around);
        around.append(app);
        if (around instanceof HTMLDialogElement) around.showModal();
        else {
          document.addEventListener("keydown", (event) => {
            if (event.key === "Escape" && !event.defaultPrevented) around.hidden = true;
          });
        }
      }, kind);
      const around = page.locator("#around");
      await expect(around).toBeVisible();
      await cellAt(page, place).click();

      for (const [opener, title] of [
        ["How to play", "How to play"],
        ["Reset", "Reset the puzzle?"],
        ["New puzzle", "Leave this puzzle?"],
      ] as const) {
        const button = around.getByRole("button", { name: opener });
        const dialog = page.getByRole("dialog", { name: title });
        // The second time a press on the title of the dialog has taken the focus from its content.
        for (const pressed of [false, true]) {
          await button.click();
          await expect(dialog).toBeVisible();
          if (pressed) await dialog.getByRole("heading").first().click();
          await page.keyboard.press("Escape");
          await expect(dialog).toHaveCount(0);
          await expect(button).toBeFocused();
          await expect(around).toBeVisible();
        }
      }

      const hint = page.getByRole("region", { name: "Hint" });
      await around.getByRole("button", { name: "Hint", exact: true }).click();
      await expect(hint).toBeVisible();
      await page.keyboard.press("Escape");
      await expect(hint).toBeHidden();
      await expect(around).toBeVisible();
      const selected = page.locator(".guchopa-cell[data-selected]");
      await expect(selected).toHaveCount(1);
      await page.keyboard.press("Escape");
      await expect(selected).toHaveCount(0);
      await expect(around).toBeVisible();
      // The game has nothing left that the key could close.
      await page.keyboard.press("Escape");
      await expect(around).toBeHidden();
    });
  }
});

test.describe("the rules of the game on a tablet", () => {
  test.use({ hasTouch: true, viewport: { width: 768, height: 1024 } });

  test("stay open after the tap on their button", async ({ page }) => {
    // The board is wide enough for the button to lie beside the dialog.
    await page.goto(`./?size=${largest}&seed=0`);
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

/** The cells that the hint on show is about to fill, from the marks of the board. */
function targets(page: Page): Promise<Cell[]> {
  return page.locator('.guchopa-cell[data-highlight="target"]').evaluateAll((cells) =>
    cells.map((cell) => ({
      row: Number(cell.getAttribute("data-row")),
      col: Number(cell.getAttribute("data-col")),
    })),
  );
}

/** How many frames the hint on show has, from its "Step 1 of n". */
async function frameCount(page: Page): Promise<number> {
  const progress = await page
    .getByRole("region", { name: "Hint" })
    .getByText(/^Step 1 of \d+$/)
    .innerText();
  return Number(progress.replace("Step 1 of ", ""));
}

test.describe("a hint", () => {
  test("is stepped through and applied", async ({ page }) => {
    // An easy puzzle: each of its steps looks at one row or column.
    const { puzzle, solution, link } = easy;
    await page.goto(link);
    await expect(page.getByRole("grid")).toBeVisible();
    await page.getByRole("button", { name: "Hint" }).click();

    const panel = page.getByRole("region", { name: "Hint" });
    await expect(panel).toBeVisible();
    const frames = await frameCount(page);
    expect(frames).toBeGreaterThan(1);
    // The first frame points at the row or column and gives nothing away.
    await expect(panel).toContainText(/Look at (row|column) \d+\./);
    await expect(page.locator('.guchopa-cell[data-highlight="line"]')).toHaveCount(puzzle.size);
    await expect(page.locator(".guchopa-hand[data-ghost]")).toHaveCount(0);
    await expect(panel.getByRole("button", { name: "Apply" })).toHaveCount(0);

    for (let frame = 2; frame <= frames; frame += 1) {
      await panel.getByRole("button", { name: "Next" }).click();
      await expect(panel).toContainText(`Step ${frame} of ${frames}`);
    }
    // The last frame shows what the step places, and only there can it be applied.
    const filled = await targets(page);
    expect(filled.length).toBeGreaterThan(0);
    await expect(page.locator(".guchopa-hand[data-ghost]")).toHaveCount(filled.length);
    for (const place of filled) {
      await expect(cellAt(page, place)).toHaveAccessibleName(cellName(puzzle, place));
    }

    await panel.getByRole("button", { name: "Back" }).click();
    await expect(panel).toContainText(`Step ${frames - 1} of ${frames}`);
    await panel.getByRole("button", { name: "Next" }).click();
    await panel.getByRole("button", { name: "Apply" }).click();

    // The step filled its cells with the hands of the solution.
    await expect(panel).toBeHidden();
    for (const place of filled) {
      await expect(cellAt(page, place)).toHaveAccessibleName(
        holding(place, handAt(solution, place)),
      );
    }
    await expect(page.locator(".guchopa-hand[data-ghost]")).toHaveCount(0);

    // The step is one move.
    await page.getByRole("button", { name: "Undo" }).click();
    expect(await shownNames(page)).toEqual(boardNames(puzzle));
  });

  test.describe("that is longer than a short phone leaves room for", { tag: LAYOUT }, () => {
    test.use({ viewport: { width: 360, height: 640 }, hasTouch: true });

    test("stays in view together with the cells it explains", async ({ page }) => {
      // The hardest puzzle of the contract file: some step of it needs a long explanation.
      await page.goto(master.link);
      await expect(page.getByRole("grid")).toBeVisible();
      const panel = page.getByRole("region", { name: "Hint" });
      const text = panel.locator(".guchopa-hint-text");
      const scrolls = () => text.evaluate((element) => element.scrollHeight > element.clientHeight);

      // Follows the hints until one has a frame whose text is longer than its room.
      const longFrame = async (): Promise<boolean> => {
        for (let frame = 1, frames = await frameCount(page); ; frame += 1) {
          if (await scrolls()) return true;
          if (frame === frames) return false;
          await panel.getByRole("button", { name: "Next" }).tap();
          await expect(panel).toContainText(`Step ${frame + 1} of ${frames}`);
        }
      };
      const cells = emptyCells(master.puzzle).length;
      let found = false;
      for (let step = 0; step < cells && !found; step += 1) {
        await page.getByRole("button", { name: "Hint" }).tap();
        await expect(panel).toBeVisible();
        found = await longFrame();
        if (!found) {
          await panel.getByRole("button", { name: "Apply" }).tap();
          await expect(panel).toBeHidden();
        }
      }
      expect(found, "a hint of the puzzle has a text that is longer than its room").toBe(true);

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

      // The text scrolls inside the panel, also by keyboard, down to its last line.
      await expect(text).toHaveAttribute("tabindex", "0");
      // How far the end of the text lies under the edge of its room, in pixels.
      const hidden = () =>
        text.evaluate((element) => {
          const end = element.querySelector(".guchopa-hint-frame > :last-child");
          if (end === null) throw new Error("the hint has no text");
          return end.getBoundingClientRect().bottom - element.getBoundingClientRect().bottom;
        });
      expect(await hidden()).toBeGreaterThan(1);
      await text.evaluate((element) => {
        element.scrollTop = element.scrollHeight;
      });
      await expect.poll(hidden).toBeLessThanOrEqual(1);
      expect(await cutOff()).toEqual([]);
      expect(await overflow(page)).toBe(0);
    });
  });

  test(
    "lies beside the board on a wide window and under it on a phone",
    { tag: LAYOUT },
    async ({ page }) => {
      await page.goto(easy.link);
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
    },
  );
});
