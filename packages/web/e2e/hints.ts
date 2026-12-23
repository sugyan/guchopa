/*
 * The hint panel as the browser tests read it: the frames of a hint, what
 * the board marks with them, and whole games that are played by hints alone.
 */
import { expect, type Locator, type Page } from "@playwright/test";
import type { Cell, Hand } from "../../player/src/engine/types.js";
import { cellAt, HAND_NAMES } from "./contract.js";

/** A frame of a hint as the panel shows it. */
export interface ShownFrame {
  kind: string;
  title: string;
}

/** The panel with the hint on show. */
export function hintPanel(page: Page): Locator {
  return page.getByRole("region", { name: "Hint" });
}

/** What the board marks while a frame of a hint is on show, in numbers. */
export async function boardMarks(page: Page) {
  const count = (selector: string) => page.locator(selector).count();
  return {
    /** The hands of the frame that are not on the board yet. */
    ghosts: await count(".guchopa-hand[data-ghost]"),
    /** The cells that the frame is about to fill, or to take a hand from. */
    targets: await count(".guchopa-cell[data-highlight='target']"),
    /** The cells that break a rule. */
    broken: await count(".guchopa-cell[data-conflict]"),
    /** The outlines around groups of cells. */
    groups: await count(".guchopa-group"),
  };
}

/** What a step does to a cell: it fills it, or it rules hands out there. */
interface Change {
  cell: Cell;
  placed: Hand | null;
  out: Hand[];
}

/** What the step on show does, as the board shows it with the last frame. */
function changesOnShow(page: Page): Promise<Change[]> {
  return page.locator(".guchopa-cell[data-highlight='target']").evaluateAll((cells) =>
    cells.map((cell) => {
      const hands = (selector: string) =>
        [...cell.querySelectorAll(selector)].map(
          (hand) => Number(hand.getAttribute("data-hand")) as Hand,
        );
      return {
        cell: {
          row: Number(cell.getAttribute("data-row")),
          col: Number(cell.getAttribute("data-col")),
        },
        placed: hands("[data-ghost]")[0] ?? null,
        out: hands("[data-struck]"),
      };
    }),
  );
}

/** How the tests press a button: with the mouse, a finger or the keyboard. */
export type Press = (button: Locator) => Promise<void>;

const click: Press = (button) => button.click();

/** The number of frames of the hint on show, whose first frame is on show. */
async function frameCount(page: Page): Promise<number> {
  const progress = await hintPanel(page)
    .getByText(/^Step 1 of \d+$/)
    .innerText();
  return Number(progress.replace("Step 1 of ", ""));
}

/**
 * The frames of the hint on show, stepping through all of them to the last.
 * `look` sees the page with every frame.
 */
export async function stepThrough(
  page: Page,
  look?: (frame: ShownFrame, at: number) => Promise<void>,
  press: Press = click,
): Promise<ShownFrame[]> {
  const panel = hintPanel(page);
  const shown = panel.locator(".guchopa-hint-frame");
  const count = await frameCount(page);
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
    if (at < count) await press(panel.getByRole("button", { name: "Next" }));
  }
  return frames;
}

export function kindsOf(frames: readonly ShownFrame[]): string[] {
  return frames.map(({ kind }) => kind);
}

/** Asks for a hint and waits until it is on show. */
export async function askForHint(page: Page, press: Press = click) {
  await press(page.getByRole("button", { name: "Hint", exact: true }));
  await expect(hintPanel(page)).toBeVisible();
}

/**
 * Applies the hint whose last frame is on show, and expects the board to
 * have changed as that frame said: every cell that it fills holds its hand,
 * and every cell that it rules a hand out in is still empty and shows others.
 */
export async function applyHint(page: Page, press: Press = click) {
  const empty = page.getByRole("gridcell", { name: /, empty/ });
  const before = await empty.count();
  const changes = await changesOnShow(page);
  expect(changes.length, "cells that the step changes").toBeGreaterThan(0);
  await press(hintPanel(page).getByRole("button", { name: "Apply" }));
  await expect(hintPanel(page)).toBeHidden();
  const filled = changes.filter(({ placed }) => placed !== null);
  await expect(empty).toHaveCount(before - filled.length);
  for (const { cell, placed, out } of changes) {
    if (placed !== null) {
      await expect(cellAt(page, cell)).toHaveAccessibleName(new RegExp(`, ${HAND_NAMES[placed]}`));
      continue;
    }
    expect(out.length, "hands that the step rules out").toBeGreaterThan(0);
    const name = await cellAt(page, cell).getAttribute("aria-label");
    const [state = ""] = (name ?? "").split(";");
    expect(state).toMatch(/, empty, candidates? /);
    for (const hand of out) expect(state).not.toContain(HAND_NAMES[hand]);
  }
}

/** How a game is played by its hints. */
interface HintGame {
  /** Sees the page with every frame of every hint. */
  look?: (frame: ShownFrame, at: number) => Promise<void>;
  press?: Press;
  /** Stops after so many hints instead of at the solved board. */
  most?: number;
}

/**
 * Solves the puzzle on show with nothing but its hints: Hint, through all
 * frames, Apply, until the board is solved. Returns the frames of every
 * hint.
 */
export async function followHints(
  page: Page,
  { look, press, most = Infinity }: HintGame = {},
): Promise<ShownFrame[][]> {
  const hints: ShownFrame[][] = [];
  // A hint fills a cell or rules a hand out, and a cell can lose two hands at most.
  const limit = 3 * (await page.getByRole("gridcell", { name: /, empty/ }).count());
  while (hints.length < most && !(await page.getByText("Solved!").isVisible())) {
    expect(hints.length).toBeLessThan(limit);
    await askForHint(page, press);
    hints.push(await stepThrough(page, look, press));
    await applyHint(page, press);
  }
  return hints;
}
