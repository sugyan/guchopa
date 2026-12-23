/*
 * The app on the real engine, from the link to the solved board: the
 * puzzles that the contract file pins come out of the WebAssembly module in
 * the worker of the page, the hints of the engine lead through whole games,
 * a page whose engine cannot be loaded says so and recovers, and a solved
 * board moves nothing on the page.
 */
import { expect, test, type Locator, type Page, type Route } from "@playwright/test";
import type { Difficulty, Style } from "../../player/src/engine/types.js";
import { defaultMessages } from "../../player/src/messages.js";
import {
  allGenerated,
  boardNames,
  cellAt,
  consoleProblems,
  first,
  foundPuzzles,
  generated,
  HAND_NAMES,
  offeredSizes,
  queryOf,
  shownNames,
  shownSigns,
  signMarks,
  solvedNames,
  startSettings,
  typeFromCorner,
  typeSolution,
  whatIfDifficulties,
  type Generated,
} from "./contract.js";
import { expectOneRow, LAYOUT, overflow, shownButtons } from "./layout.js";

const puzzles = allGenerated();
/** The puzzles of the two-hand game, in which every hint fills a cell. */
const twoHandPuzzles = puzzles.filter(({ puzzle }) => puzzle.rules.hands === 2);
const small = generated("generate-with-defaults");

const TIER_NAMES: Record<Difficulty, string> = {
  easy: "Easy",
  medium: "Medium",
  hard: "Hard",
  expert: "Expert",
  master: "Master",
};

const STYLE_NAMES: Record<Style, string> = {
  mixed: "Mixed",
  "sign-heavy": "Mostly signs",
  classic: "Hands only",
};

/** The first two-hand puzzle of the contract file with one of the given ratings. */
function rated(difficulties: readonly Difficulty[], what: string): Generated {
  const found = twoHandPuzzles.find(({ result }) => difficulties.includes(result.difficulty));
  if (found === undefined) throw new Error(`the contract file has no ${what} puzzle`);
  return found;
}

test.describe("a puzzle of the contract file", () => {
  for (const { name, puzzle, request, result, link } of puzzles) {
    test(`${name} is the puzzle of its link`, async ({ page }) => {
      const problems = consoleProblems(page);
      await page.goto(link);
      await expect(page.getByRole("grid")).toHaveAccessibleName(
        `Puzzle board, ${puzzle.size} by ${puzzle.size} cells`,
      );
      // Every given and every sign that the engine made natively, and nothing else.
      expect(await shownNames(page)).toEqual(boardNames(puzzle));
      expect(await shownSigns(page)).toEqual(signMarks(puzzle));
      await expect(page.getByText(`Difficulty: ${TIER_NAMES[result.difficulty]}`)).toBeAttached();
      await expect(page.getByRole("list", { name: "This puzzle" })).toContainText(
        `Seed ${request.seed}`,
      );
      expect(problems).toEqual([]);
    });
  }
});

/** A frame of a hint as the panel shows it. */
interface ShownFrame {
  kind: string;
  title: string;
}

/** The panel with the hint on show. */
function hintPanel(page: Page): Locator {
  return page.getByRole("region", { name: "Hint" });
}

/** What the board marks while a frame of a hint is on show, in numbers. */
async function boardMarks(page: Page) {
  const count = (selector: string) => page.locator(selector).count();
  return {
    /** The hands of the frame that are not on the board yet. */
    ghosts: await count(".guchopa-hand[data-ghost]"),
    /** The cells that the frame is about to fill. */
    targets: await count(".guchopa-cell[data-highlight='target']"),
    /** The cells that break a rule. */
    broken: await count(".guchopa-cell[data-conflict]"),
    /** The outlines around groups of cells. */
    groups: await count(".guchopa-group"),
  };
}

/**
 * The frames of the hint on show, stepping through all of them to the last.
 * `look` sees the page with every frame.
 */
async function stepThrough(
  page: Page,
  look?: (frame: ShownFrame, at: number) => Promise<void>,
): Promise<ShownFrame[]> {
  const panel = hintPanel(page);
  const shown = panel.locator(".guchopa-hint-frame");
  const progress = await panel.getByText(/^Step 1 of \d+$/).innerText();
  const count = Number(progress.replace("Step 1 of ", ""));
  const frames: ShownFrame[] = [];
  for (let at = 1; at <= count; at += 1) {
    await expect(panel).toContainText(`Step ${at} of ${count}`);
    await expect(shown.locator(".guchopa-hint-title")).not.toBeEmpty();
    const frame = {
      kind: (await shown.getAttribute("data-kind")) ?? "",
      title: await shown.locator(".guchopa-hint-title").innerText(),
    };
    frames.push(frame);
    await look?.(frame, at);
    // Only the last frame offers the step.
    await expect(panel.getByRole("button", { name: "Apply" })).toHaveCount(at === count ? 1 : 0);
    if (at < count) await panel.getByRole("button", { name: "Next" }).click();
  }
  return frames;
}

function kindsOf(frames: readonly ShownFrame[]): string[] {
  return frames.map(({ kind }) => kind);
}

/**
 * Solves the puzzle on show with nothing but its hints: Hint, through all
 * frames, Apply, until the board is solved. Returns the frames of every
 * hint.
 */
async function followHints(
  page: Page,
  look?: (frame: ShownFrame, at: number) => Promise<void>,
): Promise<ShownFrame[][]> {
  const panel = hintPanel(page);
  const hints: ShownFrame[][] = [];
  // Every hint fills a cell, so there are no more hints than empty cells.
  const most = await page.getByRole("gridcell", { name: /, empty/ }).count();
  while (!(await page.getByText("Solved!").isVisible())) {
    expect(hints.length).toBeLessThan(most);
    const before = await page.getByRole("gridcell", { name: /, empty/ }).count();
    await page.getByRole("button", { name: "Hint" }).click();
    await expect(panel).toBeVisible();
    hints.push(await stepThrough(page, look));
    // The last frame shows what the step places; applying it fills those cells.
    const { ghosts } = await boardMarks(page);
    expect(ghosts).toBeGreaterThan(0);
    await panel.getByRole("button", { name: "Apply" }).click();
    await expect(panel).toBeHidden();
    await expect(page.getByRole("gridcell", { name: /, empty/ })).toHaveCount(before - ghosts);
  }
  return hints;
}

test.describe("the hints of the engine", () => {
  // A whole game through the hint panel is hundreds of clicks, each of which
  // waits for the page; a slow machine needs more than the usual time.
  test.describe.configure({ timeout: 90_000 });

  test("solve an easy puzzle, one row or column at a time", async ({ page }) => {
    const easy = rated(["easy"], "easy");
    const problems = consoleProblems(page);
    await page.goto(easy.link);
    await expect(page.getByRole("grid")).toBeVisible();

    const hints = await followHints(page);
    // An easy step points at its line and then explains it.
    expect(new Set(hints.map((frames) => kindsOf(frames).join(" ")))).toEqual(
      new Set(["nudge explanation"]),
    );

    expect(await shownNames(page)).toEqual(solvedNames(easy.puzzle, easy.solution));
    await expect(page.getByText(new RegExp(`^With ${hints.length} hints?\\.$`))).toBeVisible();
    await expect(page.getByRole("status")).toHaveText("Puzzle solved.");
    expect(problems).toEqual([]);
  });

  test("solve a puzzle that needs a what-if", async ({ page }) => {
    const hard = rated(whatIfDifficulties(), "what-if");
    const problems = consoleProblems(page);
    await page.goto(hard.link);
    await expect(page.getByRole("grid")).toBeVisible();

    const hints = await followHints(page);
    // A what-if assumes a hand, follows what it forces and ends in a contradiction.
    const whatIfs = hints.map(kindsOf).filter((kinds) => kinds.includes("assumption"));
    expect(whatIfs.length).toBeGreaterThan(0);
    for (const kinds of whatIfs) {
      expect(kinds.slice(0, 2)).toEqual(["nudge", "assumption"]);
      expect(kinds.slice(-2)).toEqual(["contradiction", "conclusion"]);
      expect(kinds.slice(2, -2).length).toBeGreaterThan(0);
      expect(new Set(kinds.slice(2, -2))).toEqual(new Set(["implication"]));
    }

    expect(await shownNames(page)).toEqual(solvedNames(hard.puzzle, hard.solution));
    await expect(page.getByText(new RegExp(`^With ${hints.length} hints?\\.$`))).toBeVisible();
    expect(problems).toEqual([]);
  });

  test("solve every two-hand puzzle of the contract file with a what-if rating on a phone", async ({
    page,
  }) => {
    await page.setViewportSize({ width: 360, height: 740 });
    const problems = consoleProblems(page);
    const tiers = whatIfDifficulties();
    for (const puzzle of twoHandPuzzles.filter(({ result }) => tiers.includes(result.difficulty))) {
      await page.goto(puzzle.link);
      await expect(page.getByRole("grid")).toBeVisible();
      const hints = await followHints(page);
      expect(hints.some((frames) => kindsOf(frames).includes("contradiction"))).toBe(true);
      expect(await shownNames(page)).toEqual(solvedNames(puzzle.puzzle, puzzle.solution));
    }
    expect(problems).toEqual([]);
  });

  for (const technique of ["last-pair", "group-count"] as const) {
    test(`explain a ${technique} in stages, in a game that they solve`, async ({ page }) => {
      const request = foundPuzzles().staged[technique];
      const problems = consoleProblems(page);
      await page.goto(`./${queryOf(request)}`);
      await expect(page.getByRole("grid")).toBeVisible();

      const { name } = defaultMessages.hints.technique[technique];
      const seen: Awaited<ReturnType<typeof boardMarks>>[][] = [];
      const hints = await followHints(page, async ({ title }, at) => {
        if (title !== name) return;
        if (at === 1) seen.push([]);
        seen.at(-1)?.push(await boardMarks(page));
      });

      const staged = hints.filter(([nudge]) => nudge?.title === name);
      expect(staged.length).toBeGreaterThan(0);
      expect(seen).toHaveLength(staged.length);
      for (const [index, frames] of staged.entries()) {
        // The nudge, and then explanations that share its title: three for a
        // last-pair, and one per kind of group and the count for a group-count.
        const [first, ...stages] = kindsOf(frames);
        expect(first).toBe("nudge");
        expect(new Set(stages)).toEqual(new Set(["explanation"]));
        expect(new Set(frames.map(({ title }) => title))).toEqual(new Set([name]));
        const [nudge, ...boards] = seen[index] ?? [];
        expect(nudge).toEqual({ ghosts: 0, targets: 0, broken: 0, groups: 0 });
        const last = boards.at(-1);
        expect(last?.ghosts).toBe(last?.targets);
        expect(last?.broken).toBe(0);
        if (technique === "last-pair") {
          expect(stages).toHaveLength(3);
          const [need, trial, end] = boards;
          expect(need).toEqual({ ghosts: 0, targets: 2, broken: 0, groups: 0 });
          // The trial fills the whole line and marks the three in a row or the sign that it breaks.
          expect(trial?.targets).toBe(2);
          expect(trial?.ghosts).toBeGreaterThanOrEqual(2);
          expect(trial?.broken).toBeGreaterThanOrEqual(2);
          expect(end).toEqual({ ghosts: 2, targets: 2, broken: 0, groups: 0 });
        } else {
          expect(stages.length).toBeGreaterThanOrEqual(2);
          // Every kind of group has a frame with its groups; the count has all of them.
          const kinds = boards.slice(0, -1);
          for (const board of kinds) {
            expect(board.groups).toBeGreaterThan(0);
            expect(board.ghosts).toBe(0);
          }
          expect(last?.groups).toBe(kinds.reduce((sum, { groups }) => sum + groups, 0));
        }
      }

      await expect(page.getByText(new RegExp(`^With ${hints.length} hints\\.$`))).toBeVisible();
      expect(problems).toEqual([]);
    });
  }

  test("tell a chain that no rating follows deduction by deduction, and lead on to the end", async ({
    page,
  }) => {
    // One right entry of a player can leave a board on which every what-if
    // is longer than the chains that the engine rates a puzzle with. The
    // hint is then the shortest of them, however long.
    const { request, entry, deductions, placed } = foundPuzzles().beyond;
    const problems = consoleProblems(page);
    await page.goto(`./${queryOf(request)}`);
    await expect(page.getByRole("grid")).toBeVisible();
    await cellAt(page, entry.cell).click();
    await page.keyboard.press(String(entry.hand + 1));
    await expect(cellAt(page, entry.cell)).toHaveAccessibleName(
      new RegExp(`, ${HAND_NAMES[entry.hand]}`),
    );

    await page.getByRole("button", { name: "Hint" }).click();
    const panel = hintPanel(page);
    const title = panel.locator(".guchopa-hint-title");
    await expect(title).toHaveText("What if? Long chain");
    expect(deductions).toBeGreaterThan(12);
    // The technique, the assumption, every deduction, the contradiction and the conclusion.
    await expect(panel).toContainText(`Step 1 of ${deductions + 4}`);
    await panel.getByRole("button", { name: "Next" }).click();
    await expect(title).toHaveText("Suppose…");
    for (let told = 1; told <= deductions; told += 1) {
      await panel.getByRole("button", { name: "Next" }).click();
      await expect(title).toHaveText(`Then… (${told} of ${deductions})`);
      await expect(panel.locator(".guchopa-hint-frame")).toHaveAttribute(
        "data-kind",
        "implication",
      );
      // Every deduction shows the cells that it fills, one at least, and the
      // hands before it stay on the board.
      await expect(page.locator(".guchopa-cell[data-highlight='target']").first()).toBeVisible();
      expect((await boardMarks(page)).ghosts).toBeGreaterThan(told / 2);
    }
    await panel.getByRole("button", { name: "Next" }).click();
    await expect(title).toHaveText("Contradiction");
    await panel.getByRole("button", { name: "Next" }).click();
    await expect(title).toHaveText("Conclusion");
    await expect(panel).toContainText(`Step ${deductions + 4} of ${deductions + 4}`);
    await panel.getByRole("button", { name: "Apply" }).click();
    await expect(panel).toBeHidden();
    await expect(cellAt(page, placed.cell)).toHaveAccessibleName(
      new RegExp(`, ${HAND_NAMES[placed.hand]}`),
    );

    // The entry was a right one: the hints lead on to the solved board.
    const hints = await followHints(page);
    expect(hints.length).toBeGreaterThan(0);
    await expect(page.getByText("Solved!")).toBeVisible();
    await expect(page.getByText(new RegExp(`^With ${hints.length + 1} hints\\.$`))).toBeVisible();
    expect(problems).toEqual([]);
  });
});

test.describe("the game with three hands", () => {
  test("is offered by the form, and its puzzle has a hint that can be applied", async ({
    page,
  }) => {
    const problems = consoleProblems(page);
    await page.goto("./");
    const form = page.getByRole("form", { name: "New puzzle" });
    await expect(form.getByRole("radio", { name: "Rock and paper" })).toBeChecked();
    await form.getByRole("radio", { name: "Rock, paper and scissors" }).check();
    await form.getByRole("button", { name: "Generate" }).click();
    await expect(page.getByRole("grid")).toBeVisible();
    expect(new URL(page.url()).searchParams.get("hands")).toBe("3");

    // The form starts with an easy puzzle, all of whose steps fill cells.
    const empty = page.getByRole("gridcell", { name: /, empty/ });
    const before = await empty.count();
    await page.getByRole("button", { name: "Hint" }).click();
    const frames = await stepThrough(page);
    expect(frames[0]?.kind).toBe("nudge");
    expect(frames.length).toBeGreaterThan(1);
    const { ghosts } = await boardMarks(page);
    expect(ghosts).toBeGreaterThan(0);
    await hintPanel(page).getByRole("button", { name: "Apply" }).click();
    await expect(empty).toHaveCount(before - ghosts);
    expect(problems).toEqual([]);
  });
});

test.describe("the keyboard alone", () => {
  test("solves a small puzzle", async ({ page }) => {
    const { puzzle, solution, link } = small;
    const problems = consoleProblems(page);
    await page.goto(link);
    await expect(page.getByRole("grid")).toBeVisible();

    // Tab leads to the board, which is one stop: a cell of it has the focus.
    const focused = page.locator(".guchopa-cell:focus");
    for (let presses = 0; presses < 10 && (await focused.count()) === 0; presses += 1) {
      await page.keyboard.press("Tab");
    }
    await expect(focused).toHaveCount(1);
    // The selection stops at the edges, so this ends in the top left cell.
    for (let step = 1; step < puzzle.size; step += 1) {
      await page.keyboard.press("ArrowUp");
      await page.keyboard.press("ArrowLeft");
    }
    await expect(page.getByRole("gridcell", { name: /^Row 1, column 1,/ })).toBeFocused();

    await typeFromCorner(page, solution);
    await expect(page.getByText("Solved!")).toBeVisible();
    await expect(page.getByText("Without any checks or hints.")).toBeVisible();
    expect(await shownNames(page)).toEqual(solvedNames(puzzle, solution));
    expect(problems).toEqual([]);
  });
});

test.describe("the address", () => {
  test("follows the form, survives a reload and keeps the way back", async ({ page }) => {
    // Settings that differ from those the form starts with, as far as the engine has them.
    const choices = offeredSizes().flatMap(({ size, styles }) =>
      styles.flatMap(({ style, difficulties }) =>
        difficulties.map((difficulty) => ({ size, style, difficulty })),
      ),
    );
    const start = startSettings();
    const apart = (choice: (typeof choices)[number]) =>
      Number(choice.size !== start.size) + Number(choice.style !== start.style);
    const [choice] = [...choices].sort((a, b) => apart(b) - apart(a));
    if (choice === undefined) throw new Error("the engine offers no puzzle with a difficulty");
    const { size, style, difficulty } = choice;
    const settings = `?size=${size}&difficulty=${difficulty}&style=${style}&seed=`;
    const problems = consoleProblems(page);

    await page.goto("./");
    const form = page.getByRole("form", { name: "New puzzle" });
    await form.getByRole("radio", { name: `${size} × ${size}` }).check();
    await form.getByRole("radio", { name: STYLE_NAMES[style] }).check();
    await form.getByRole("radio", { name: TIER_NAMES[difficulty] }).check();
    await form.getByRole("button", { name: "Generate" }).click();

    // The address says what was chosen, with the seed that was drawn.
    const grid = page.getByRole("grid");
    await expect(grid).toHaveAccessibleName(`Puzzle board, ${size} by ${size} cells`);
    const first = new URL(page.url());
    expect(first.search.startsWith(settings)).toBe(true);
    const seed = first.searchParams.get("seed") ?? "";
    expect(seed).toMatch(/^(0|[1-9][0-9]{0,19})$/);
    await expect(page.getByRole("list", { name: "This puzzle" }).getByRole("listitem")).toHaveText([
      `${size} × ${size}`,
      STYLE_NAMES[style],
      TIER_NAMES[difficulty],
      `Seed ${seed}`,
    ]);
    const board = { names: await shownNames(page), signs: await shownSigns(page) };

    // A reload generates the puzzle of the address again: the same one.
    await page.reload();
    await expect(grid).toBeVisible();
    expect(page.url()).toBe(first.href);
    expect({ names: await shownNames(page), signs: await shownSigns(page) }).toEqual(board);

    // A new puzzle keeps the settings and draws another seed.
    await page.getByRole("button", { name: "New puzzle" }).click();
    await expect(form).toBeVisible();
    await expect(form.getByRole("radio", { name: `${size} × ${size}` })).toBeChecked();
    await expect(form.getByRole("radio", { name: STYLE_NAMES[style] })).toBeChecked();
    await expect(form.getByRole("radio", { name: TIER_NAMES[difficulty] })).toBeChecked();
    await form.getByRole("button", { name: "Generate" }).click();
    await expect(grid).toBeVisible();
    const second = new URL(page.url());
    expect(second.search.startsWith(settings)).toBe(true);
    expect(second.searchParams.get("seed")).not.toBe(seed);

    // Back leads over the form to the puzzle before.
    await page.goBack();
    await expect(form).toBeVisible();
    await page.goBack();
    await expect(grid).toBeVisible();
    expect(page.url()).toBe(first.href);
    expect({ names: await shownNames(page), signs: await shownSigns(page) }).toEqual(board);
    await page.goForward();
    await page.goForward();
    await expect(grid).toBeVisible();
    expect(page.url()).toBe(second.href);
    expect(problems).toEqual([]);
  });
});

test.describe("an engine that cannot be loaded", () => {
  /** Lets every request for the WebAssembly module fail, and counts them. */
  async function blockModule(page: Page): Promise<{ requests: number }> {
    const seen = { requests: 0 };
    await page.route(/\.wasm(\?.*)?$/, async (route) => {
      seen.requests += 1;
      await route.abort();
    });
    return seen;
  }

  test("is reported on the start screen, and a new try works", async ({ page }) => {
    const seen = await blockModule(page);
    await page.goto("./");
    await expect(page.getByRole("heading", { level: 1, name: "guchopa" })).toBeVisible();
    await expect(page.getByRole("alert")).toHaveText("The puzzle generator could not be started.");
    await expect(page.getByRole("form")).toHaveCount(0);
    expect(seen.requests).toBe(1);

    // A try that fails again says so again.
    const retry = page.getByRole("button", { name: "Try again" });
    await retry.click();
    await expect.poll(() => seen.requests).toBe(2);
    await expect(page.getByRole("alert")).toHaveText("The puzzle generator could not be started.");

    await page.unroute(/\.wasm(\?.*)?$/);
    await retry.click();
    const form = page.getByRole("form", { name: "New puzzle" });
    await expect(form).toBeVisible();
    await expect(page.getByRole("alert")).toHaveCount(0);
    await form.getByRole("button", { name: "Generate" }).click();
    await expect(page.getByRole("grid")).toBeVisible();
  });

  test("is reported for a link, and a new try shows the puzzle of the link", async ({ page }) => {
    await blockModule(page);
    await page.goto(small.link);
    await expect(page.getByRole("alert")).toHaveText("The puzzle generator could not be started.");
    await expect(page.getByRole("grid")).toHaveCount(0);
    expect(new URL(page.url()).search).toBe(queryOf(small.request));

    await page.unroute(/\.wasm(\?.*)?$/);
    await page.getByRole("button", { name: "Try again" }).click();
    await expect(page.getByRole("grid")).toBeVisible();
    expect(await shownNames(page)).toEqual(boardNames(small.puzzle));
    expect(await shownSigns(page)).toEqual(signMarks(small.puzzle));
    expect(new URL(page.url()).search).toBe(queryOf(small.request));
  });

  // The button that tries again gives way to a notice with a button that
  // cancels. A second press that was meant for the first must not reach it.
  for (const how of ["a double click", "two clicks", "Enter pressed twice"] as const) {
    test(`keeps the puzzle of a link when the new try is asked for with ${how}`, async ({
      page,
    }) => {
      let blocked = true;
      await page.route(/\.wasm(\?.*)?$/, async (route) => {
        if (blocked) {
          await route.abort();
          return;
        }
        // The module takes a while, so that the notice is there for the second press.
        await new Promise((resolve) => setTimeout(resolve, 1000));
        await route.continue();
      });
      await page.goto(small.link);
      const retry = page.getByRole("button", { name: "Try again" });
      await expect(retry).toBeVisible();
      blocked = false;

      const box = await retry.boundingBox();
      if (box === null) throw new Error("the button has no place on the page");
      const x = box.x + box.width / 2;
      const y = box.y + box.height / 2;
      if (how === "a double click") {
        await page.mouse.dblclick(x, y);
      } else if (how === "two clicks") {
        await page.mouse.click(x, y);
        await page.waitForTimeout(250);
        await page.mouse.click(x, y);
      } else {
        await retry.focus();
        await page.keyboard.press("Enter");
        await page.waitForTimeout(150);
        await page.keyboard.press("Enter");
      }

      await expect(page.getByRole("grid")).toBeVisible();
      expect(await shownNames(page)).toEqual(boardNames(small.puzzle));
      expect(new URL(page.url()).search).toBe(queryOf(small.request));
    });
  }

  test("offers another try when the module does not arrive, and takes it", async ({ page }) => {
    // The first request for the module is never answered; the later ones are.
    const held: Route[] = [];
    await page.route(/\.wasm(\?.*)?$/, async (route) => {
      if (held.length === 0) held.push(route);
      else await route.continue();
    });
    await page.goto(small.link);
    const notice = page.getByRole("status");
    await expect(notice).toHaveText("Preparing the puzzle…");
    await expect(page.getByRole("button", { name: "Try again" })).toHaveCount(0);
    await expect(notice).toContainText("This is taking longer than usual.", { timeout: 10_000 });

    await page.getByRole("button", { name: "Try again" }).click();
    await expect(page.getByRole("grid")).toBeVisible();
    expect(await shownNames(page)).toEqual(boardNames(small.puzzle));
    expect(new URL(page.url()).search).toBe(queryOf(small.request));
    for (const route of held) await route.abort();
  });

  test.describe("after it had worked, on a phone", { tag: LAYOUT }, () => {
    // High enough for the whole form with the choice between the games: the
    // test is about what stays in its place.
    test.use({ viewport: { width: 360, height: 844 } });

    test("fails one request above a button that stays in view, and serves the next", async ({
      page,
    }) => {
      // Keeps the workers of the page, so that the test can stop one as a crash would.
      await page.addInitScript(() => {
        const started: Worker[] = [];
        Object.assign(window, {
          started,
          Worker: class extends Worker {
            constructor(url: string | URL, options?: WorkerOptions) {
              super(url, options);
              started.push(this);
            }
          },
        });
      });
      const logged: string[] = [];
      page.on("console", (message) => {
        if (message.type() === "error") logged.push(message.text());
      });
      await page.goto("./");
      const generate = page.getByRole("button", { name: "Generate" });
      await expect(generate).toBeVisible();
      const place = await generate.boundingBox();

      await page.evaluate(() => {
        const { started } = window as unknown as { started: Worker[] };
        started.at(-1)?.dispatchEvent(new ErrorEvent("error", { message: "stopped by the test" }));
      });
      const seen = await blockModule(page);
      await generate.click();
      const alert = page.getByRole("alert");
      await expect(alert).toHaveText("The puzzle could not be generated. Try again.");
      expect(seen.requests).toBe(1);
      expect(logged.filter((text) => text.startsWith("guchopa: the engine stopped"))).toHaveLength(
        2,
      );
      // The message has the place of the help text: nothing moved, nothing is cut off.
      await expect(alert).toBeInViewport({ ratio: 1 });
      expect(await generate.boundingBox()).toEqual(place);
      expect(
        await page.evaluate(() => document.documentElement.scrollHeight - window.innerHeight),
      ).toBe(0);

      // The engine that could not take the place of the stopped one is replaced in its turn.
      await page.unroute(/\.wasm(\?.*)?$/);
      await generate.click();
      await expect(page.getByRole("grid")).toBeVisible();
      await expect(alert).toHaveCount(0);
    });
  });
});

test.describe("an engine whose module breaks down", () => {
  /**
   * What the worker runs before its own code, in the first worker of the
   * page only: the module is instantiated as always, but the first call of
   * its `hint` ends like a trap of the WebAssembly code, with an error that
   * is no refusal of the engine.
   */
  const TRAP = `{
    const instantiate = WebAssembly.instantiateStreaming.bind(WebAssembly);
    WebAssembly.instantiateStreaming = async (source, imports) => {
      const { instance, module } = await instantiate(source, imports);
      let calls = 0;
      const hint = (...args) => {
        calls += 1;
        if (calls === 1) throw new WebAssembly.RuntimeError("unreachable");
        return instance.exports.hint(...args);
      };
      return { instance: { exports: { ...instance.exports, hint } }, module };
    };
  }
  `;

  test("fails that one hint, says so once, and answers the next with a new worker", async ({
    page,
  }) => {
    const scripts = { served: 0 };
    await page.route(/\/assets\/worker-[^/]*\.js$/, async (route) => {
      scripts.served += 1;
      if (scripts.served > 1) {
        await route.continue();
        return;
      }
      const response = await route.fetch();
      await route.fulfill({ response, body: TRAP + (await response.text()) });
    });
    const logged: string[] = [];
    page.on("console", (message) => {
      if (message.type() === "error") logged.push(message.text());
    });
    await page.goto(small.link);
    await expect(page.getByRole("grid")).toBeVisible();
    expect(scripts.served).toBe(1);

    const hint = page.getByRole("button", { name: "Hint" });
    const panel = hintPanel(page);
    const failure = "The hint could not be worked out. You can keep playing and try again.";
    await hint.click();
    await expect(page.getByRole("status")).toHaveText(failure);
    await expect(panel).toHaveCount(0);
    expect(logged).toEqual([
      "guchopa: the engine stopped (internal): the engine broke down: unreachable",
    ]);

    // The worker whose module threw is not asked again: the next hint starts another one.
    await hint.click();
    await expect(panel).toBeVisible();
    await expect(page.getByRole("status")).not.toHaveText(failure);
    expect(scripts.served).toBe(2);
    expect(logged).toHaveLength(1);

    // The game goes on with the new worker, to its end.
    await panel.getByRole("button", { name: "Close" }).click();
    await followHints(page);
    expect(await shownNames(page)).toEqual(solvedNames(small.puzzle, small.solution));
    expect(scripts.served).toBe(2);
    expect(logged).toHaveLength(1);
  });
});

test.describe("a solved board", { tag: LAYOUT }, () => {
  const largest = first(
    [...twoHandPuzzles].sort((a, b) => b.puzzle.size - a.puzzle.size),
    "generated puzzle",
  );

  for (const [width, height] of [
    [1280, 800],
    [360, 740],
  ] as const) {
    test.describe(`in a window of ${width} by ${height}`, () => {
      test.use({ viewport: { width, height } });

      test("keeps its controls in place and the whole page in view", async ({ page }) => {
        await page.goto(largest.link);
        await expect(page.getByRole("grid")).toBeVisible();
        const places = () =>
          Promise.all(
            ["Undo", "Reset", "Check"].map((name) =>
              page.getByRole("button", { name, exact: true }).boundingBox(),
            ),
          );
        const before = await places();
        await expectOneRow(page);

        await typeSolution(page, largest.solution);
        await expect(page.getByText("Solved!")).toBeVisible();
        expect(await places()).toEqual(before);
        for (const { name, space, hidden } of await shownButtons(page)) {
          expect(space, `the space beside the label of ${name}`).toBeGreaterThan(4);
          expect(hidden, `what ${name} does not show of its label`).toBe(0);
        }
        // The banner offers the next puzzle, under the controls.
        const next = page.getByRole("button", { name: "New puzzle" }).last();
        await expect(next).toBeInViewport({ ratio: 1 });
        expect((await next.boundingBox())?.y).toBeGreaterThan(before[0]?.y ?? Infinity);
        expect(
          await page.evaluate(() => document.documentElement.scrollHeight - window.innerHeight),
        ).toBe(0);
        expect(await page.evaluate(() => window.scrollY)).toBe(0);
      });
    });
  }

  for (const [width, height] of [
    [360, 740],
    [390, 844],
  ] as const) {
    test.describe(`with larger text in a window of ${width} by ${height}`, () => {
      test.use({ hasTouch: true, viewport: { width, height } });

      test("keeps its controls in one row and within reach", async ({ page }) => {
        await page.goto(largest.link);
        await expect(page.getByRole("grid")).toBeVisible();
        // Everything one eighth larger, as for a visitor who sets a larger
        // font size: the row has that much room to spare in any font.
        await page.addStyleTag({ content: "html { font-size: 112.5%; }" });
        await expectOneRow(page);

        await typeSolution(page, largest.solution);
        await expect(page.getByText("Solved!")).toBeVisible();
        await expectOneRow(page);
        expect(await overflow(page)).toBe(0);
        // The page can be higher than the window now. Then it scrolls, and nothing covers a button.
        for (const button of await page.locator(".guchopa-button:not([aria-disabled])").all()) {
          await button.tap({ trial: true });
        }
      });
    });
  }
});
