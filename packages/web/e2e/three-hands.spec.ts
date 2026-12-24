/*
 * The three-hand game on the page, with the real engine: its puzzles come
 * out of the form and of links, whole games are played by touch with the
 * palette and with notes, by hints alone and by the keyboard alone, nothing
 * of one game is left on the page of the other, and the palette, the notes
 * and long hints find their room on a phone.
 */
import { expect, test, type Page } from "@playwright/test";
import type { Cell, Hand } from "../../player/src/engine/types.js";
import {
  allGenerated,
  boardNames,
  cellAt,
  consoleProblems,
  emptyCells,
  first,
  foundPuzzles,
  generated,
  handAt,
  HAND_NAMES,
  offeredSizes,
  queryOf,
  shownNames,
  shownSigns,
  signMarks,
  solvedNames,
  startSettings,
  STYLE_NAMES,
  TIER_NAMES,
  typeFromCorner,
  typeSolution,
} from "./contract.js";
import { askForHint, followHints, hintPanel, kindsOf, stepThrough, type Press } from "./hints.js";
import {
  atRest,
  changeHeight,
  excess,
  expectOneRow,
  expectRow,
  HOSTS,
  inHost,
  LAYOUT,
  overflow,
  settled,
  spareRoom,
  withoutDoctype,
} from "./layout.js";

const TWO = "Rock and paper";
const THREE = "Rock, paper and scissors";

const puzzles = allGenerated().filter(({ puzzle }) => puzzle.rules.hands === 3);
const medium = generated("generate-three-hands-size-6-mixed-medium");
const largest = generated("generate-three-hands-size-9-sign-heavy-expert");

/** The start of the name of a cell: its place and what it holds or shows. */
function holding(cell: Cell, content: string): RegExp {
  return new RegExp(`^Row ${cell.row + 1}, column ${cell.col + 1}, ${content}(;|$)`);
}

/** The other two hands. */
function others(hand: Hand): [Hand, Hand] {
  return [((hand + 1) % 3) as Hand, ((hand + 2) % 3) as Hand];
}

/** The buttons of the palette and the switches under them. */
function paletteOf(page: Page) {
  const group = page.getByRole("group", { name: "Fill the selected cell" });
  const button = (name: string) => group.getByRole("button", { name, exact: true });
  return {
    group,
    hand: (hand: Hand) => button(["Rock", "Paper", "Scissors"][hand] ?? ""),
    note: (hand: Hand) => button(`Note ${HAND_NAMES[hand]}`),
    erase: button("Erase"),
    notes: group.getByRole("switch", { name: "Notes" }),
    auto: group.getByRole("switch", { name: "Auto candidates" }),
  };
}

test.describe("the form", () => {
  // The contract file has a puzzle of every size and style with a difficulty.
  const lines = offeredSizes(3).flatMap(({ size, styles }) =>
    styles.map(({ style, difficulties }) => ({ size, style, difficulties })),
  );
  for (const { size, style, difficulties } of lines) {
    test(`makes a ${size} by ${size} puzzle, ${style}`, async ({ page }) => {
      const { puzzle, request, result, link } = first(
        puzzles.filter(
          ({ request }) =>
            request.size === size && request.style === style && request.difficulty !== undefined,
        ),
        `three-hand puzzle of ${size} by ${size} cells, ${style}`,
      );
      const problems = consoleProblems(page);
      await page.goto("./");
      const form = page.getByRole("form", { name: "New puzzle" });
      await expect(form.getByRole("radio", { name: TWO, exact: true })).toBeChecked();
      await form.getByRole("radio", { name: THREE }).check();
      await form.getByRole("radio", { name: `${size} × ${size}` }).check();
      await form.getByRole("radio", { name: STYLE_NAMES[style] }).check();
      await expect(
        form.getByRole("group", { name: "Difficulty" }).locator(".guchopa-chip"),
      ).toHaveText(["Any", ...difficulties.map((tier) => TIER_NAMES[tier])]);
      await form.getByRole("radio", { name: TIER_NAMES[result.difficulty] }).check();
      await form.getByRole("textbox", { name: "Seed" }).fill(request.seed);
      await form.getByRole("button", { name: "Generate" }).click();

      await expect(page.getByRole("grid")).toHaveAccessibleName(
        `Puzzle board, ${size} by ${size} cells`,
      );
      expect(await shownNames(page)).toEqual(boardNames(puzzle));
      expect(await shownSigns(page)).toEqual(signMarks(puzzle));
      await expect(paletteOf(page).group).toBeVisible();
      // The page says which game this is, in its address, its title and the line under the player.
      expect(`./${new URL(page.url()).search}`).toBe(link);
      const rating = TIER_NAMES[result.difficulty];
      await expect(page).toHaveTitle(
        new RegExp(`^${size}\\s×\\s${size} ${rating} with three hands, seed ${request.seed} · `),
      );
      await expect(
        page.getByRole("list", { name: "This puzzle" }).getByRole("listitem"),
      ).toHaveText([
        "Three hands",
        `${size} × ${size}`,
        STYLE_NAMES[style],
        rating,
        `Seed ${request.seed}`,
      ]);
      expect(problems).toEqual([]);
    });
  }

  test("settles on what each game offers, and a game leaves nothing behind for the other", async ({
    page,
  }) => {
    const problems = consoleProblems(page);
    await page.goto("./");
    const form = page.getByRole("form", { name: "New puzzle" });
    const chips = (name: string) => form.getByRole("group", { name }).locator(".guchopa-chip");
    const sizes = (hands: 2 | 3) => offeredSizes(hands).map(({ size }) => `${size} × ${size}`);
    const start = startSettings();
    await expect(chips("Size")).toHaveText(sizes(2));

    // The hardest puzzles of the largest two-hand board: neither is there with three hands.
    await form.getByRole("radio", { name: "8 × 8" }).check();
    await form.getByRole("radio", { name: "Master" }).check();
    await form.getByRole("radio", { name: THREE }).check();
    await expect(chips("Size")).toHaveText(sizes(3));
    await expect(form.getByRole("radio", { name: "9 × 9" })).toBeChecked();
    await expect(form.getByRole("radio", { name: "Expert" })).toBeChecked();
    await expect(form.getByRole("radio", { name: "Master" })).toHaveCount(0);
    await form.getByRole("radio", { name: "6 × 6" }).check();
    await form.getByRole("radio", { name: "Easy" }).check();
    await form.getByRole("button", { name: "Generate" }).click();
    await expect(page.getByRole("grid")).toBeVisible();

    // A game with everything that only this one has.
    const palette = paletteOf(page);
    await palette.auto.click();
    await palette.notes.click();
    await expect(page.locator(".guchopa-note").first()).toBeVisible();
    await page.getByRole("button", { name: "New puzzle" }).click();

    // Back to two hands: the form is the one it was, and so is the page of the puzzle.
    await form.getByRole("radio", { name: TWO, exact: true }).check();
    await expect(chips("Size")).toHaveText(sizes(2));
    await expect(chips("Difficulty")).toHaveText([
      "Any",
      ...start.difficulties.map((tier) => TIER_NAMES[tier]),
    ]);
    await form.getByRole("textbox", { name: "Seed" }).fill("7");
    await form.getByRole("button", { name: "Generate" }).click();
    await expect(page.getByRole("grid")).toBeVisible();
    expect(new URL(page.url()).search).toBe("?size=6&difficulty=easy&style=mixed&seed=7");
    await expect(page).toHaveTitle(/^6\s×\s6 Easy, seed 7 · guchopa$/);
    await expect(page.getByRole("list", { name: "This puzzle" })).not.toContainText("hands");
    await expect(palette.group).toHaveCount(0);
    await expect(page.getByRole("switch")).toHaveCount(0);
    await expect(page.locator(".guchopa-note")).toHaveCount(0);
    expect(
      (await shownNames(page)).filter((name) => /candidate|scissors/.test(name ?? "")),
    ).toEqual([]);
    // A tap goes through the hands of this game.
    const cell = page.getByRole("gridcell", { name: /, empty/ }).first();
    const place = (await cell.getAttribute("aria-label"))?.split(", empty")[0] ?? "";
    const tapped = page.getByRole("gridcell", { name: new RegExp(`^${place},`) });
    for (const content of ["rock", "paper", "empty"]) {
      await tapped.click();
      await expect(tapped).toHaveAccessibleName(new RegExp(`^${place}, ${content}`));
    }
    expect(problems).toEqual([]);
  });
});

test.describe("by touch on a phone", () => {
  test.use({ hasTouch: true, viewport: { width: 360, height: 740 } });

  test("a puzzle is solved with the palette and with notes", async ({ page }) => {
    const { puzzle, solution, link } = medium;
    const problems = consoleProblems(page);
    await page.goto(link);
    await expect(page.getByRole("grid")).toBeVisible();
    const { hand, note, erase, notes } = paletteOf(page);
    const status = page.getByRole("status");
    const cells = emptyCells(puzzle);

    // Nothing is selected yet, and the palette says so. The button is disabled, which the test passes over.
    await hand(0).tap({ force: true });
    await expect(status).toHaveText("Select a cell first.");

    // Two hands are noted in some cells, and one of them is struck out again.
    await notes.tap();
    for (const cell of cells.slice(0, 4)) {
      const right = handAt(solution, cell);
      const [wrong] = others(right);
      await cellAt(page, cell).tap();
      await note(right).tap();
      await note(wrong).tap();
      const both = [right, wrong].sort().map((item) => HAND_NAMES[item]);
      await expect(cellAt(page, cell)).toHaveAccessibleName(
        holding(cell, `empty, candidates ${both.join(" and ")}`),
      );
      await note(wrong).tap();
      await expect(cellAt(page, cell)).toHaveAccessibleName(
        holding(cell, `empty, candidate ${HAND_NAMES[right]}`),
      );
    }
    await notes.tap();

    // A tap selects a cell and changes nothing. A wrong hand is erased, or replaced by the right one.
    const [one, two] = cells;
    if (one === undefined || two === undefined) throw new Error("the puzzle has no empty cells");
    for (const cell of [one, two]) {
      const [wrong] = others(handAt(solution, cell));
      await cellAt(page, cell).tap();
      await hand(wrong).tap();
      await expect(hand(wrong)).toHaveAttribute("aria-pressed", "true");
      await expect(cellAt(page, cell)).toHaveAccessibleName(
        new RegExp(`^Row ${cell.row + 1}, column ${cell.col + 1}, ${HAND_NAMES[wrong]}`),
      );
      if (cell === one) {
        await erase.tap();
        await expect(cellAt(page, cell)).toHaveAccessibleName(holding(cell, "empty"));
      }
    }

    for (const cell of cells) {
      const right = handAt(solution, cell);
      await cellAt(page, cell).tap();
      await hand(right).tap();
      await expect(cellAt(page, cell)).toHaveAccessibleName(
        new RegExp(`^Row ${cell.row + 1}, column ${cell.col + 1}, ${HAND_NAMES[right]}`),
      );
    }
    await expect(page.getByText("Solved!")).toBeVisible();
    await expect(page.getByText("Without any checks or hints.")).toBeVisible();
    expect(await shownNames(page)).toEqual(solvedNames(puzzle, solution));
    expect(problems).toEqual([]);
  });
});

test.describe("by hints alone", () => {
  // Hundreds of frames, each of which waits for the page.
  test.describe.configure({ timeout: 180_000 });

  for (const index of [0, 1] as const) {
    for (const candidates of [false, true]) {
      const how = candidates ? "with automatic candidates" : "without a note";
      test(`the ${index === 0 ? "small" : "large"} expert puzzle is solved ${how}`, async ({
        page,
      }) => {
        const request = foundPuzzles().hinted[index];
        const problems = consoleProblems(page);
        await page.goto(`./${queryOf(request)}`);
        await expect(page.getByRole("grid")).toBeVisible();
        await expect(page.getByText("Difficulty: Expert")).toBeAttached();
        const { auto } = paletteOf(page);
        if (candidates) await auto.click();

        const hints = await followHints(page);
        // Every hint starts with a nudge and has more to say.
        for (const frames of hints) {
          expect(frames[0]?.kind).toBe("nudge");
          expect(frames.length).toBeGreaterThan(1);
        }
        // The what-if that makes the puzzle an expert one is told from its assumption to its end.
        const whatIfs = hints.map(kindsOf).filter((kinds) => kinds.includes("assumption"));
        expect(whatIfs.length).toBeGreaterThan(0);
        for (const kinds of whatIfs) {
          expect(kinds[1]).toBe("assumption");
          expect(kinds.at(-1)).toBe("conclusion");
          expect(kinds).toContain("contradiction");
        }
        expect(hints.some((frames) => frames[0]?.title === "Counting ways")).toBe(true);

        const names = await shownNames(page);
        expect(names.filter((name) => /empty|incorrect|breaks/.test(name ?? ""))).toEqual([]);
        await expect(page.getByText(new RegExp(`^With ${hints.length} hints\\.$`))).toBeVisible();
        expect(problems).toEqual([]);
      });
    }
  }
});

test.describe("by the keyboard alone", () => {
  test("a puzzle is made in the form, played with notes and a hint, and solved", async ({
    page,
  }) => {
    const { puzzle, request, solution, link } = medium;
    const problems = consoleProblems(page);
    const press = (...keys: string[]) =>
      keys.reduce((before, key) => before.then(() => page.keyboard.press(key)), Promise.resolve());
    await page.goto("./");
    const form = page.getByRole("form", { name: "New puzzle" });
    await expect(form).toBeVisible();

    // Tab stops once at every choice, where the arrow keys choose.
    const tabTo = async (name: string) => {
      const choice = form.getByRole("radio", { name, exact: true });
      for (let presses = 0; presses < 10; presses += 1) {
        await press("Tab");
        if (await choice.evaluate((element) => element === document.activeElement)) return;
      }
      throw new Error(`Tab does not lead to "${name}"`);
    };
    await tabTo(TWO);
    await press("ArrowRight");
    await expect(form.getByRole("radio", { name: THREE })).toBeChecked();
    await tabTo("Easy");
    await press("ArrowRight");
    await expect(form.getByRole("radio", { name: "Medium" })).toBeChecked();
    await press("Tab");
    await page.keyboard.type(request.seed);
    await press("Enter");
    await expect(page.getByRole("grid")).toBeVisible();
    expect(`./${new URL(page.url()).search}`).toBe(link);

    // From the app, which has the focus now, Tab leads to the board.
    const focused = page.locator(".guchopa-cell:focus");
    for (let presses = 0; presses < 10 && (await focused.count()) === 0; presses += 1) {
      await press("Tab");
    }
    await expect(focused).toHaveCount(1);
    for (let step = 1; step < puzzle.size; step += 1) await press("ArrowUp", "ArrowLeft");
    const corner: Cell = { row: 0, col: 0 };
    expect(emptyCells(puzzle)).toContainEqual(corner);
    await expect(cellAt(page, corner)).toBeFocused();

    // N turns the notes on: the keys of the hands write and take back then.
    const status = page.getByRole("status");
    await press("n");
    await expect(status).toHaveText("Notes are on: hands are written small.");
    await press("1", "3");
    await expect(cellAt(page, corner)).toHaveAccessibleName(
      /^Row 1, column 1, empty, candidates rock and scissors/,
    );
    await press("1", "n");
    await expect(status).toHaveText("Notes are off: a hand fills the cell.");
    await expect(cellAt(page, corner)).toHaveAccessibleName(
      /^Row 1, column 1, empty, candidate scissors/,
    );

    // H opens a hint. The focus goes to its button and stays there to the end.
    await press("h");
    const panel = hintPanel(page);
    await expect(panel).toBeVisible();
    const enter: Press = async (button) => {
      await expect(button).toBeFocused();
      await press("Enter");
    };
    await stepThrough(page, undefined, enter);
    const before = await page.getByRole("gridcell", { name: /, empty/ }).count();
    await enter(panel.getByRole("button", { name: "Apply" }));
    await expect(panel).toBeHidden();
    await expect(page.getByRole("gridcell", { name: /, empty/ })).not.toHaveCount(before);
    // The focus is back on the board. What the hint did and the notes are undone.
    await expect(cellAt(page, corner)).toBeFocused();
    await press("Control+z", "Control+z", "Control+z", "Control+z");
    expect(await shownNames(page)).toEqual(boardNames(puzzle));

    await typeFromCorner(page, solution);
    await expect(page.getByText("Solved!")).toBeVisible();
    await expect(page.getByText("With 1 hint.")).toBeVisible();
    expect(await shownNames(page)).toEqual(solvedNames(puzzle, solution));
    expect(problems).toEqual([]);
  });
});

test.describe("the buttons under the board", () => {
  test("undo and redo entries, notes and a hint, and reset them all", async ({ page }) => {
    const { puzzle, solution, link } = medium;
    await page.goto(link);
    await expect(page.getByRole("grid")).toBeVisible();
    const { hand, note, notes, auto } = paletteOf(page);
    const undo = page.getByRole("button", { name: "Undo" });
    const redo = page.getByRole("button", { name: "Redo" });
    const [one, two] = emptyCells(puzzle);
    if (one === undefined || two === undefined) throw new Error("the puzzle has no empty cells");

    const boards = [await shownNames(page)];
    const right = handAt(solution, one);
    await cellAt(page, one).click();
    await hand(right).click();
    boards.push(await shownNames(page));
    await notes.click();
    await cellAt(page, two).click();
    for (const item of others(handAt(solution, two))) {
      await note(item).click();
      boards.push(await shownNames(page));
    }
    await askForHint(page);
    await stepThrough(page);
    await hintPanel(page).getByRole("button", { name: "Apply" }).click();
    await expect(hintPanel(page)).toBeHidden();
    boards.push(await shownNames(page));
    expect(new Set(boards.map((names) => names.join("\n"))).size).toBe(5);

    for (const names of boards.slice(0, -1).reverse()) {
      await undo.click();
      expect(await shownNames(page)).toEqual(names);
    }
    await expect(undo).toHaveAttribute("aria-disabled", "true");
    for (const names of boards.slice(1)) {
      await redo.click();
      expect(await shownNames(page)).toEqual(names);
    }
    await expect(redo).toHaveAttribute("aria-disabled", "true");

    // The switch of the automatic candidates is no entry: a reset leaves it as it is.
    await auto.click();
    await page.getByRole("button", { name: "Reset" }).click();
    const dialog = page.getByRole("dialog", { name: "Reset the puzzle?" });
    await expect(dialog).toContainText("All your entries and notes will be removed.");
    await dialog.getByRole("button", { name: "Reset" }).click();
    await expect(dialog).toHaveCount(0);
    await expect(auto).toHaveAttribute("aria-checked", "true");
    await expect(cellAt(page, one)).toHaveAccessibleName(/, empty, candidates? /);
    await auto.click();
    expect(await shownNames(page)).toEqual(boardNames(puzzle));
    await expect(undo).toHaveAttribute("aria-disabled", "true");
  });

  test("check the entries and never the notes", async ({ page }) => {
    const { puzzle, solution, link } = medium;
    await page.goto(link);
    await expect(page.getByRole("grid")).toBeVisible();
    const { hand, note, notes } = paletteOf(page);
    const status = page.getByRole("status");
    const check = page.getByRole("button", { name: "Check" });
    const [one, two, three] = emptyCells(puzzle);
    if (one === undefined || two === undefined || three === undefined) {
      throw new Error("the puzzle has no three empty cells");
    }

    // A right entry, and a note that misses the right hand.
    await cellAt(page, one).click();
    await hand(handAt(solution, one)).click();
    await notes.click();
    await cellAt(page, two).click();
    await note(others(handAt(solution, two))[0]).click();
    await notes.click();
    await check.click();
    await expect(status).toHaveText("No mistakes so far.");

    await cellAt(page, three).click();
    await hand(others(handAt(solution, three))[0]).click();
    await check.click();
    await expect(status).toHaveText("1 entry is incorrect.");
    await expect(cellAt(page, three)).toHaveAccessibleName(/, incorrect/);
    await expect(page.locator(".guchopa-cell[data-flagged]")).toHaveCount(1);

    // A hint on such a board is a check. The right hand takes the mark away and is the way to a hint.
    await page.getByRole("button", { name: "Hint" }).click();
    await expect(status).toHaveText(/^1 entry is incorrect\./);
    await expect(hintPanel(page)).toHaveCount(0);
    await cellAt(page, three).click();
    await hand(handAt(solution, three)).click();
    await expect(page.locator(".guchopa-cell[data-flagged]")).toHaveCount(0);
    await askForHint(page);
  });
});

test.describe("the address", () => {
  test("carries the game, survives a reload and leads back and forth between the games", async ({
    page,
  }) => {
    const { puzzle, request, link } = medium;
    const problems = consoleProblems(page);
    await page.goto(link);
    const grid = page.getByRole("grid");
    await expect(grid).toBeVisible();
    const query = queryOf(request);
    expect(query).toMatch(/^\?hands=3&/);
    expect(new URL(page.url()).search).toBe(query);
    await page.reload();
    await expect(grid).toBeVisible();
    expect(new URL(page.url()).search).toBe(query);
    expect(await shownNames(page)).toEqual(boardNames(puzzle));

    // The form goes on with the game of the link.
    await page.getByRole("button", { name: "New puzzle" }).click();
    const form = page.getByRole("form", { name: "New puzzle" });
    await expect(form.getByRole("radio", { name: THREE })).toBeChecked();
    expect(new URL(page.url()).search).toBe("");
    await form.getByRole("radio", { name: TWO, exact: true }).check();
    await form.getByRole("button", { name: "Generate" }).click();
    await expect(grid).toBeVisible();
    const other = new URL(page.url()).search;
    expect(other).toMatch(/^\?size=6&difficulty=medium&style=mixed&seed=\d+$/);
    await expect(paletteOf(page).group).toHaveCount(0);

    await page.goBack();
    await expect(form).toBeVisible();
    await page.goBack();
    await expect(paletteOf(page).group).toBeVisible();
    expect(new URL(page.url()).search).toBe(query);
    expect(await shownNames(page)).toEqual(boardNames(puzzle));
    await page.goForward();
    await page.goForward();
    await expect(grid).toBeVisible();
    await expect(paletteOf(page).group).toHaveCount(0);
    expect(new URL(page.url()).search).toBe(other);
    expect(problems).toEqual([]);
  });

  test("leads to the nearest puzzle of the same game where it asks for what is not offered", async ({
    page,
  }) => {
    await page.goto("./?hands=3&size=12&difficulty=master&seed=1");
    await expect(page.getByRole("grid")).toHaveAccessibleName("Puzzle board, 9 by 9 cells");
    expect(new URL(page.url()).search).toBe("?hands=3&size=9&difficulty=expert&style=mixed&seed=1");
    await expect(page.getByText("Difficulty: Expert")).toBeAttached();
  });
});

for (const width of [320, 360, 390]) {
  test.describe(`on a phone that is ${width} pixels wide`, { tag: LAYOUT }, () => {
    test.use({ hasTouch: true, viewport: { width, height: 740 } });

    test("the palette, the switches and the controls have a row each", async ({ page }) => {
      for (const { link } of [medium, largest]) {
        await page.goto(link);
        await expect(page.getByRole("grid")).toBeVisible();
        await expectRow(page, ".guchopa-palette-hands .guchopa-button", 4);
        await expectRow(page, ".guchopa-palette-switches .guchopa-button", 2);
        await expectOneRow(page);
        expect(await overflow(page)).toBe(0);
      }
    });
  });
}

/** The browser scrolls by whole pixels, so what follows the scrolling can be off by less than one. */
const PIXEL = 1;

/** The edges of the first element that matches a selector, in the window. */
function edges(page: Page, selector: string): Promise<{ top: number; bottom: number }> {
  return page
    .locator(selector)
    .first()
    .evaluate((element) => {
      const { top, bottom } = element.getBoundingClientRect();
      return { top, bottom };
    });
}

test.describe("the page of a game", { tag: LAYOUT }, () => {
  test.use({ reducedMotion: "reduce" });

  for (const [width, height] of [
    [360, 740],
    [1280, 800],
  ] as const) {
    test.describe(`in a window of ${width} by ${height}`, () => {
      test.use({ viewport: { width, height } });

      test("is in view as a whole, and what is under the board stays there to the end", async ({
        page,
      }) => {
        for (const { link, solution } of [medium, largest]) {
          await page.goto(link);
          await expect(page.getByRole("grid")).toBeVisible();
          expect(await excess(page)).toBe(0);
          const parts = [".guchopa-palette", ".guchopa-controls"];
          const places = () => Promise.all(parts.map((part) => edges(page, part)));
          const before = await places();

          await typeSolution(page, solution);
          await expect(page.getByText("Solved!")).toBeVisible();
          expect(await places()).toEqual(before);
          // The banner with its button is in view, on a wide window with all that is under it.
          expect((await edges(page, ".guchopa-banner")).bottom).toBeLessThanOrEqual(height);
          if (width > 1000) expect(await excess(page)).toBe(0);
          expect(await page.evaluate(() => window.scrollY)).toBe(0);
        }
      });
    });
  }

  // What a phone leaves under the bars of its browser, and the window on a common laptop.
  for (const [width, height, hasTouch] of [
    [360, 612, true],
    [1366, 641, false],
  ] as const) {
    test.describe(`in a low window of ${width} by ${height}`, () => {
      test.use({ hasTouch, viewport: { width, height } });

      test("shows the line that answers a tap, and the banner under a board that stays whole", async ({
        page,
      }) => {
        for (const { link, solution, puzzle } of [medium, largest]) {
          await page.goto(link);
          await expect(page.getByRole("grid")).toBeVisible();
          // Cells for a finger on the small board, and the least that the large one may have.
          const cell = await page.getByRole("gridcell").first().boundingBox();
          expect(cell?.width).toBeGreaterThanOrEqual(puzzle.size === 6 ? 44 : 32);

          // Nothing is selected: the palette refuses a hand and says why, in view.
          await paletteOf(page).hand(0).click({ force: true });
          await expect(page.getByRole("status")).toHaveText("Select a cell first.");
          const line = await edges(page, ".guchopa-status");
          expect(line.top).toBeGreaterThanOrEqual(0);
          expect(line.bottom).toBeLessThan(height + PIXEL);
          // The small board leaves room for the line: the page has not moved for it.
          if (puzzle.size === 6) expect(await page.evaluate(() => window.scrollY)).toBe(0);

          await typeSolution(page, solution);
          await expect(page.getByText("Solved!")).toBeVisible();
          await expect
            .poll(async () => (await edges(page, ".guchopa-banner")).bottom)
            .toBeLessThan(height + PIXEL);
          await expect(page.getByRole("button", { name: "New puzzle" }).last()).toBeInViewport({
            ratio: 1,
          });
          expect((await edges(page, ".guchopa-board")).top).toBeGreaterThanOrEqual(0);
        }
      });
    });
  }

  for (const [host, rules] of [
    ["", ""],
    [" of a site that scrolls smoothly", HOSTS.smooth],
  ] as const) {
    test.describe(`in a window that is lower than the board and the controls${host}`, () => {
      // Without its animations the browser does not scroll smoothly either.
      test.use({ viewport: { width: 740, height: 360 }, reducedMotion: "no-preference" });

      test("keeps the cell that has the focus in view while a key is answered, and ends at the banner", async ({
        page,
      }) => {
        await inHost(page, rules);
        await page.goto(medium.link);
        const corner = cellAt(page, { row: 0, col: 0 });
        await corner.focus();
        await atRest(page);
        await page.keyboard.press("n");
        await expect(page.getByRole("status")).toHaveText("Notes are on: hands are written small.");
        await expect(corner).toBeFocused();
        await atRest(page);
        // The page scrolls by whole pixels, so an edge of the cell can be off by less than one.
        await expect(corner).toBeInViewport({ ratio: 0.95 });
        // The end of the game is what counts then, wherever the last cell was.
        await page.keyboard.press("n");
        await typeSolution(page, medium.solution);
        const next = page.getByRole("button", { name: "New puzzle" }).last();
        await expect(page.getByText("Solved!")).toBeVisible();
        await atRest(page);
        await expect(next).toBeInViewport({ ratio: 1 });

        // A hint fills that cell once more, and gives the focus back to the cell it came from.
        await page.keyboard.press("Control+z");
        for (let step = 1; step < medium.puzzle.size; step += 1) {
          await page.keyboard.press("ArrowUp");
          await page.keyboard.press("ArrowLeft");
        }
        await expect(corner).toBeFocused();
        await page.keyboard.press("h");
        await expect(hintPanel(page)).toBeVisible();
        await stepThrough(page, undefined, () => page.keyboard.press("Enter"));
        await atRest(page);
        await page.keyboard.press("Enter");
        await expect(page.getByText("Solved!")).toBeVisible();
        await expect(corner).toBeFocused();
        await atRest(page);
        await expect(next).toBeInViewport({ ratio: 1 });
      });
    });
  }

  test.describe("on a phone", () => {
    test.use({ hasTouch: true, viewport: { width: 360, height: 740 } });

    test.describe("with its animations", () => {
      test.use({ reducedMotion: "no-preference" });

      test("does not scroll to a banner that fits, however it is drawn on its way", async ({
        page,
      }) => {
        await page.goto(largest.link);
        await expect(page.getByRole("grid")).toBeVisible();
        await typeSolution(page, largest.solution);
        await expect(page.getByText("Solved!")).toBeVisible();
        expect(await page.evaluate(() => window.scrollY)).toBe(0);
      });
    });

    test("shows the candidates of the largest board, each in its place", async ({ page }) => {
      await page.goto(largest.link);
      await expect(page.getByRole("grid")).toBeVisible();
      await paletteOf(page).auto.tap();
      await expect(page.locator(".guchopa-note").first()).toBeVisible();
      const cells = await page.getByRole("gridcell").evaluateAll((all) =>
        all.map((cell) => {
          const box = cell.getBoundingClientRect();
          const hands = [...cell.querySelectorAll(".guchopa-note .guchopa-hand")].map((hand) => {
            const { left, right, top, bottom, width } = hand.getBoundingClientRect();
            return { left, right, top, bottom, width };
          });
          return { left: box.left, right: box.right, top: box.top, bottom: box.bottom, hands };
        }),
      );
      expect(cells).toHaveLength(81);
      const shown = cells.filter(({ hands }) => hands.length > 0);
      expect(shown).toHaveLength(emptyCells(largest.puzzle).length);
      expect(shown.some(({ hands }) => hands.length === 3)).toBe(true);
      for (const { hands, ...cell } of shown) {
        expect(cell.right - cell.left).toBeGreaterThanOrEqual(32);
        for (const [index, hand] of hands.entries()) {
          expect(hand.width).toBeGreaterThanOrEqual(12.5);
          expect(hand.left).toBeGreaterThanOrEqual(cell.left);
          expect(hand.right).toBeLessThanOrEqual(cell.right);
          expect(hand.top).toBeGreaterThanOrEqual(cell.top);
          expect(hand.bottom).toBeLessThanOrEqual(cell.bottom);
          for (const other of hands.slice(index + 1)) {
            // The boxes of two hands can touch: a drawing leaves the edge of its box free.
            const shared = Math.min(
              hand.right - other.left,
              other.right - hand.left,
              hand.bottom - other.top,
              other.bottom - hand.top,
            );
            expect(shared, "what two hands of a cell share").toBeLessThan(1.5);
          }
        }
      }
      expect(await excess(page)).toBe(0);
      expect(await overflow(page)).toBe(0);
    });
  });
});

/** Where a frame of a hint puts things in the window, in pixels. */
interface Places {
  /** How far the page is scrolled. */
  scrolled: number;
  board: { top: number; bottom: number };
  panel: number;
  buttons: { top: number; bottom: number };
  /** The height that the text of the frame needs, what the panel has for it, and what it hides. */
  text: number;
  room: number;
  hidden: number;
}

function placesOf(page: Page): Promise<Places> {
  return page.evaluate(() => {
    const box = (selector: string) => {
      const element = document.querySelector(selector);
      if (element === null) throw new Error(`the page has no ${selector}`);
      return element.getBoundingClientRect();
    };
    const region = document.querySelector(".guchopa-hint-text");
    const board = box(".guchopa-board");
    const buttons = box(".guchopa-hint-actions");
    return {
      scrolled: window.scrollY,
      board: { top: board.top, bottom: board.bottom },
      panel: box(".guchopa-hint").height,
      buttons: { top: buttons.top, bottom: buttons.bottom },
      text: box(".guchopa-hint-frame").height,
      room: box(".guchopa-hint-text").height,
      hidden: (region?.scrollHeight ?? 0) - (region?.clientHeight ?? 0),
    };
  });
}

/** Expects a frame to have left everything but its text where the frame before had it. */
function expectSamePlaces(now: Places, before: Places) {
  expect(now.scrolled).toBe(before.scrolled);
  expect(now.board).toEqual(before.board);
  expect(now.panel).toBeCloseTo(before.panel, 1);
  expect(now.buttons.top).toBeCloseTo(before.buttons.top, 1);
}

test.describe("the panel of a long hint", { tag: LAYOUT }, () => {
  // Both fonts follow a few hints first, which a slow machine takes its time for.
  test.describe.configure({ timeout: 90_000 });
  test.use({ hasTouch: true, reducedMotion: "reduce" });

  const tap: Press = (button) => button.tap();
  const enter: Press = (button) => button.press("Enter");

  /** Opens the long hint of each game. */
  const games = {
    "two hands": async (page: Page) => {
      const { request, entry } = foundPuzzles().beyond;
      await page.goto(`./${queryOf(request)}`);
      await cellAt(page, entry.cell).click();
      await page.keyboard.press(String(entry.hand + 1));
      await askForHint(page);
    },
    "three hands": async (page: Page) => {
      const { request, followed } = foundPuzzles().long;
      await page.goto(`./${queryOf(request)}`);
      await expect(page.getByRole("grid")).toBeVisible();
      await followHints(page, { most: followed });
      await askForHint(page);
    },
  };

  for (const [game, open] of Object.entries(games)) {
    for (const [width, height, press, how] of [
      [360, 740, tap, "by touch"],
      [390, 844, tap, "by touch"],
      [1280, 800, enter, "by keyboard"],
    ] as const) {
      test.describe(`with ${game} in a window of ${width} by ${height}`, () => {
        test.use({ viewport: { width, height } });

        test(`keeps its buttons in place ${how}, and the board in view`, async ({ page }) => {
          await open(page);
          const panel = hintPanel(page);
          const seen: Places[] = [];
          await stepThrough(
            page,
            async () => {
              seen.push(await placesOf(page));
            },
            press,
          );

          for (const [index, now] of seen.entries()) {
            // The board and the buttons are in view together with every frame.
            expect(now.board.top).toBeGreaterThanOrEqual(0);
            expect(now.board.bottom).toBeLessThanOrEqual(height);
            expect(now.buttons.top).toBeGreaterThan(0);
            expect(now.buttons.bottom).toBeLessThanOrEqual(height);
            const before = seen[index - 1];
            if (before === undefined) continue;
            // The panel only grows, which moves its buttons down and nothing else:
            // the page has made room for the longest frame when the hint opened.
            const grown = now.panel - before.panel;
            expect(grown).toBeGreaterThan(-PIXEL / 10);
            expect(now.buttons.top - before.buttons.top).toBeCloseTo(grown, 1);
            expect(now.scrolled).toBe(before.scrolled);
            expect(now.board).toEqual(before.board);
          }
          // The panel opens as high as its first text needs, although it has measured them all.
          expect(seen[0]?.room).toBeCloseTo(seen[0]?.text ?? NaN, 1);
          // The frames of this hint do differ: without that, the test would say nothing.
          const needs = seen.map(({ text }) => text);
          expect(Math.max(...needs) - (needs.at(-1) ?? 0)).toBeGreaterThan(40);
          if (game === "three hands" && width === 360) {
            // The longest text scrolls inside the panel, down to its last line.
            expect(Math.max(...seen.map(({ hidden }) => hidden))).toBeGreaterThan(100);
          }

          // On the way back nothing moves at all.
          const last = await placesOf(page);
          for (let at = seen.length - 1; at >= 1; at -= 1) {
            await press(panel.getByRole("button", { name: "Back" }));
            await expect(panel).toContainText(`Step ${at} of ${seen.length}`);
            expectSamePlaces(await placesOf(page), last);
          }

          // The height goes with the hint: opened once more, it starts as low as before.
          await press(panel.getByRole("button", { name: "Close" }));
          await expect(panel).toBeHidden();
          await askForHint(page, press);
          expect((await placesOf(page)).panel).toBeCloseTo(seen[0]?.panel ?? NaN, 1);
          expect(await overflow(page)).toBe(0);
        });
      });
    }
  }

  for (const [host, rules, bar, limit, doctype = true] of [
    ["in an app that scrolls under a bar of its own", HOSTS.app, HOSTS.bar, 50],
    ["on a site with a bar that lies over the page", HOSTS.sticky, HOSTS.bar, 50],
    ["in a wrapper that cuts off what lies under it", HOSTS.wrapper, 0, 1],
    ["on a page that no hand can scroll", HOSTS.still, 0, 100],
    ["on a page without a doctype", HOSTS.alone, 0, 100, false],
    ["on such a page with an overflow of its own", HOSTS.sideways, 0, 100, false],
    ["in a section that hides a decoration at its lower edge", HOSTS.section, 0, 100],
    ["on a page that hides what sticks out at its sides", HOSTS.decorated, 0, 100],
  ] as const) {
    test.describe(host, () => {
      test.use({ viewport: { width: 390, height: 844 } });

      test("leaves the board where it is, whole and with its buttons", async ({ page }) => {
        if (!doctype) await withoutDoctype(page);
        await inHost(page, rules);
        await games["three hands"](page);
        const seen: Places[] = [];
        await stepThrough(
          page,
          async () => {
            seen.push(await placesOf(page));
          },
          tap,
        );
        const [opened] = seen;
        for (const now of seen) {
          expect(now.board).toEqual(opened?.board);
          expect(now.board.top).toBeGreaterThanOrEqual(bar);
          expect(now.buttons.bottom).toBeLessThanOrEqual(844);
        }
        expect(Math.max(...seen.map(({ panel }) => panel))).toBeGreaterThan(
          (opened?.panel ?? NaN) + 100,
        );
        // Room under the controls is there only as far as the page lacks it for that, and it stays
        // while the bar of the browser comes and goes.
        const room = await spareRoom(page);
        expect(room).toBeLessThan(limit);
        await changeHeight(page, 788);
        await changeHeight(page, 844);
        expect(await spareRoom(page)).toBe(room);
        // The host finds nothing of it on the player once the hint is closed.
        await tap(hintPanel(page).getByRole("button", { name: "Close" }));
        await expect(hintPanel(page)).toBeHidden();
        expect(await spareRoom(page)).toBe(0);
        for (const part of ["stage", "hint", "outcome"]) {
          await expect(page.locator(`.guchopa-${part}`)).toHaveAttribute("style", "");
        }
        expect(await page.evaluate(() => document.compatMode)).toBe(
          doctype ? "CSS1Compat" : "BackCompat",
        );
      });
    });
  }

  test.describe("on a site with a transition on everything", () => {
    test.use({ viewport: { width: 360, height: 740 } });

    test("leaves the board where it is in every hint, with its buttons in view", async ({
      page,
    }) => {
      await inHost(page, HOSTS.gradual);
      // Every hint of this puzzle has more to say in its second frame than in its first.
      await page.goto(`./${queryOf(foundPuzzles().staged["last-pair"])}`);
      await expect(page.getByRole("grid")).toBeVisible();
      const hints: Places[][] = [];
      await followHints(page, {
        most: 4,
        press: tap,
        look: async (_, at) => {
          await settled(page);
          if (at === 1) hints.push([]);
          hints.at(-1)?.push(await placesOf(page));
          expect(await spareRoom(page)).toBeLessThan(100);
        },
      });
      expect(hints).toHaveLength(4);
      for (const [first, ...others] of hints) {
        expect(others.length).toBeGreaterThan(0);
        for (const { board, buttons } of others) {
          expect(board.top).toBeCloseTo(first?.board.top ?? NaN, 0);
          expect(buttons.bottom).toBeLessThanOrEqual(740);
        }
      }
    });
  });

  test.describe("in a list that starts at its end", () => {
    test.use({ viewport: { width: 390, height: 844 } });

    test("leaves the board where it is when the bar of the browser has come and gone", async ({
      page,
    }) => {
      await inHost(page, HOSTS.reversed);
      await games["three hands"](page);
      const next = hintPanel(page).getByRole("button", { name: "Next" });
      const { panel: opened } = await placesOf(page);
      // The list counts from another place once the panel has grown.
      while ((await placesOf(page)).panel < opened + 50) await next.tap();
      const before = await placesOf(page);
      expect(before.board.top).toBeGreaterThanOrEqual(0);
      expect(before.buttons.bottom).toBeLessThanOrEqual(844);
      // The end of the list, from which it counts, goes up with the edge of the window.
      await changeHeight(page, 788);
      const lower = await placesOf(page);
      expect(lower.board.top).toBeCloseTo(before.board.top - 56, 0);
      expect(lower.buttons.bottom).toBeLessThanOrEqual(788);
      await changeHeight(page, 844);
      expectSamePlaces(await placesOf(page), before);
    });
  });

  test.describe("at the end of a page in a low window", () => {
    test.use({ viewport: { width: 360, height: 470 } });

    test("leaves the board where it is when the window has been higher for a while", async ({
      page,
    }) => {
      await inHost(page, HOSTS.below, 5000);
      await games["three hands"](page);
      const before = await placesOf(page);
      expect(before.board.top).toBeGreaterThanOrEqual(0);
      expect(before.buttons.bottom).toBeLessThanOrEqual(470);
      // The page cannot be scrolled as far then, also with a panel that has room for all of its text.
      // The browser remembers how far it was, unless a script scrolls it.
      await changeHeight(page, 844);
      expect((await placesOf(page)).board.top).toBeGreaterThan(before.board.top + 50);
      await changeHeight(page, 470);
      expectSamePlaces(await placesOf(page), before);
    });
  });

  test.describe("in a dialog with a fixed place over a page that is scrolled to its end", () => {
    test.use({ viewport: { width: 390, height: 844 } });

    test("keeps its buttons under the finger, and the board where the dialog puts it", async ({
      page,
    }) => {
      await inHost(page, HOSTS.dialog, 2000 - 844);
      await games["three hands"](page);
      const seen: Places[] = [];
      await stepThrough(
        page,
        async () => {
          seen.push(await placesOf(page));
          expect(await spareRoom(page)).toBe(0);
        },
        tap,
      );
      for (const [index, now] of seen.entries()) {
        expect(now.scrolled).toBe(2000 - 844);
        expect(now.buttons.top).toBeGreaterThan(0);
        expect(now.buttons.bottom).toBeLessThanOrEqual(844);
        // The middle of the dialog stays where it is: the board goes up by half of what the panel grows.
        const before = seen[index - 1] ?? now;
        const grown = now.panel - before.panel;
        expect(now.board.top - before.board.top).toBeCloseTo(-grown / 2, 0);
      }
      expect(Math.max(...seen.map(({ panel }) => panel))).toBeGreaterThan(
        (seen[0]?.panel ?? NaN) + 100,
      );
      // A finger closes the hint, and the dialog is as it was before one.
      await tap(hintPanel(page).getByRole("button", { name: "Close" }));
      await expect(hintPanel(page)).toBeHidden();
      const closed = await page.locator(".guchopa-board").boundingBox();
      await askForHint(page, tap);
      // What a hint takes when it opens is the panel and the gap above it, half of it upwards.
      const { board, panel } = await placesOf(page);
      expect(board.top - (closed?.y ?? NaN)).toBeCloseTo(-(panel + 12) / 2, 0);
      expect(board.top).toBeGreaterThan(0);
      expect(await spareRoom(page)).toBe(0);
    });
  });

  test.describe("in such a dialog in a window that is too low for the board and a hint", () => {
    test.use({ viewport: { width: 360, height: 440 } });

    test("lets the finger that opened it close it with every text", async ({ page }) => {
      await inHost(page, HOSTS.dialog, 600);
      await games["three hands"](page);
      const panel = hintPanel(page);
      const frames = await stepThrough(
        page,
        async () => {
          await expect(panel.getByRole("button", { name: "Close" })).toBeInViewport({ ratio: 1 });
        },
        tap,
      );
      expect(frames.length).toBeGreaterThan(5);
      await tap(panel.getByRole("button", { name: "Close" }));
      await expect(panel).toBeHidden();
      await askForHint(page, tap);
    });
  });

  for (const height of [664, 844]) {
    test.describe(`in a dialog that hangs from the top of a window of 390 by ${height}`, () => {
      test.use({ viewport: { width: 390, height } });

      test("keeps the board and its buttons in the window with every text", async ({ page }) => {
        await inHost(page, HOSTS.hanging, 600);
        await games["three hands"](page);
        const seen: Places[] = [];
        await stepThrough(
          page,
          async () => {
            seen.push(await placesOf(page));
          },
          tap,
        );
        const [opened] = seen;
        for (const now of seen) {
          expect(now.board).toEqual(opened?.board);
          expect(now.board.top).toBeGreaterThanOrEqual(0);
          expect(now.buttons.bottom).toBeLessThanOrEqual(height);
        }
        // Nothing scrolls there, so a longer text does so in the panel.
        expect(Math.max(...seen.map(({ hidden }) => hidden))).toBeGreaterThan(100);
        expect(await spareRoom(page)).toBe(0);
        await tap(hintPanel(page).getByRole("button", { name: "Close" }));
        await expect(hintPanel(page)).toBeHidden();
      });
    });
  }

  test.describe("beside a longer column in a window that is too low for the board and a hint", () => {
    test.use({ viewport: { width: 844, height: 390 } });

    test("shows every text as a whole, and the page scrolls to its buttons", async ({ page }) => {
      await inHost(page, HOSTS.columns);
      await games["three hands"](page);
      const close = hintPanel(page).getByRole("button", { name: "Close" });
      const texts: number[] = [];
      await stepThrough(
        page,
        async () => {
          const { text, hidden } = await placesOf(page);
          texts.push(text);
          expect(hidden).toBe(0);
          await close.scrollIntoViewIfNeeded();
          await expect(close).toBeInViewport({ ratio: 1 });
        },
        tap,
      );
      // The least that a hint is held to elsewhere would hide most of this one.
      expect(Math.max(...texts)).toBeGreaterThan(300);
    });
  });

  // Both hosts are too low for the board and a hint, but in the first one the window has the room.
  // What scrolls lies between `top` and `bottom`.
  for (const { host, rules, viewport, top, bottom, roomy } of [
    {
      host: "in a low box on a page",
      rules: HOSTS.box,
      viewport: { width: 390, height: 844 },
      top: 0,
      bottom: 400,
      roomy: true,
    },
    {
      host: "in an app under a bar, on a phone that is turned",
      rules: HOSTS.app,
      viewport: { width: 740, height: 360 },
      top: HOSTS.bar,
      bottom: 360,
      roomy: false,
    },
  ]) {
    test.describe(host, () => {
      test.use({ viewport });

      test("shows a short text together with its buttons, also after a long one", async ({
        page,
      }) => {
        await inHost(page, rules);
        await games["three hands"](page);
        const seen: Places[] = [];
        await stepThrough(
          page,
          async () => {
            seen.push(await placesOf(page));
          },
          tap,
        );
        // The last frame is one sentence, in a panel that keeps the height of longer ones.
        const last = await placesOf(page);
        expect(last.panel).toBeGreaterThan((seen[0]?.panel ?? NaN) + 50);
        expect(last.panel).toBeLessThanOrEqual(bottom - top);
        const text = await page.locator(".guchopa-hint-frame").boundingBox();
        expect(text?.y).toBeGreaterThanOrEqual(top);
        expect(last.buttons.bottom).toBeLessThanOrEqual(bottom);
        // Where the window has the room, a long text scrolls in the panel instead.
        const highest = Math.max(...seen.map(({ panel }) => panel));
        if (roomy) expect(highest).toBeLessThanOrEqual(bottom - top);
        else expect(highest).toBeGreaterThan(bottom - top);
      });
    });
  }

  test.describe("in an app that has room for all of it", () => {
    test.use({ viewport: { width: 360, height: 1060 } });

    test("leaves the board whole when the app gets lower while a hint is open", async ({
      page,
    }) => {
      await inHost(page, HOSTS.appAlone);
      await games["three hands"](page);
      const scrolls = () =>
        page.locator("#root").evaluate((root) => root.scrollHeight > root.clientHeight);
      expect(await scrolls()).toBe(false);
      // The first text still fits, so nothing scrolls yet that would name the box. The longest will.
      await page.setViewportSize({ width: 360, height: 860 });
      expect(await scrolls()).toBe(false);
      await stepThrough(
        page,
        async () => {
          const { board, buttons } = await placesOf(page);
          expect(board.top).toBeGreaterThanOrEqual(HOSTS.bar);
          expect(buttons.bottom).toBeLessThanOrEqual(860);
        },
        tap,
      );
      expect(await scrolls()).toBe(true);
    });
  });

  test("opens a panel on its own as high as its first text needs, too", async ({ page }) => {
    await games["two hands"](page);
    // A panel outside the player is an element of both classes. The frames that a new hint is
    // measured by are gone before anything is drawn, so they are put back here.
    const seen = await hintPanel(page).evaluate((panel) => {
      const alone = panel.cloneNode(true) as HTMLElement;
      alone.removeAttribute("style");
      alone.classList.add("guchopa-player");
      document.body.append(alone);
      const text = alone.querySelector(".guchopa-hint-text");
      if (text === null) throw new Error("the hint has no text");
      const height = () => alone.getBoundingClientRect().height;
      const without = height();
      const copies = document.createElement("div");
      copies.className = "guchopa-hint-copies";
      copies.append(...text.cloneNode(true).childNodes, ...text.cloneNode(true).childNodes);
      text.after(copies);
      const measured = height();
      // With less height than it needs, the text scrolls and stays out of the buttons.
      alone.style.maxHeight = "110px";
      return {
        copies: copies.childElementCount,
        without,
        measured,
        hidden: text.scrollHeight - text.clientHeight,
        overflow: getComputedStyle(text).overflowY,
      };
    });
    expect(seen.copies).toBe(2);
    expect(seen.measured).toBe(seen.without);
    expect(seen.hidden).toBeGreaterThan(0);
    expect(seen.overflow).toBe("auto");
  });

  test.describe("on a phone", () => {
    test.use({ viewport: { width: 360, height: 740 } });

    test("scrolls the text down to its last line, under a board that stays whole", async ({
      page,
    }) => {
      await games["three hands"](page);
      const panel = hintPanel(page);
      const text = panel.locator(".guchopa-hint-text");
      // The longest frame is the last deduction of the what-if.
      while ((await placesOf(page)).hidden < 100) {
        await panel.getByRole("button", { name: "Next" }).tap();
      }
      await expect(text).toHaveAttribute("tabindex", "0");
      const before = await placesOf(page);
      await text.evaluate((element) => {
        element.scrollTop = element.scrollHeight;
      });
      const end = await text.evaluate((element) => {
        const line = element.querySelector(".guchopa-hint-frame > :last-child");
        if (line === null) throw new Error("the hint has no text");
        return element.getBoundingClientRect().bottom - line.getBoundingClientRect().bottom;
      });
      expect(end).toBeGreaterThanOrEqual(-1);
      expect(await placesOf(page)).toEqual(before);
      expect(before.board.top).toBeGreaterThanOrEqual(0);
      expect(before.buttons.bottom).toBeLessThanOrEqual(740);
    });

    test("keeps its height while the bar of the browser comes and goes, and fits a phone that is turned", async ({
      page,
    }) => {
      await games["three hands"](page);
      const panel = hintPanel(page);
      await stepThrough(page, undefined, tap);
      // The last frame is one sentence under the height of the longest one.
      const { panel: high, text } = await placesOf(page);
      expect(high).toBeGreaterThan(text + 150);
      // The board gets a little smaller with the window, and the panel lower.
      await page.setViewportSize({ width: 360, height: 660 });
      await expect.poll(async () => (await placesOf(page)).panel).toBeLessThan(high - 30);
      await page.setViewportSize({ width: 360, height: 740 });
      await expect.poll(async () => (await placesOf(page)).panel).toBeCloseTo(high, 1);

      // A window that is too low for the board and the panel shows the panel whole.
      await page.setViewportSize({ width: 740, height: 360 });
      await expect.poll(async () => (await placesOf(page)).panel).toBeLessThanOrEqual(360);
      await panel.getByRole("button", { name: "Back" }).tap();
      await panel.getByRole("button", { name: "Next" }).tap();
      await expect(panel.locator(".guchopa-hint-frame")).toBeInViewport({ ratio: 1 });
      await expect(panel.getByRole("button", { name: "Apply" })).toBeInViewport({ ratio: 1 });
    });
  });
});
