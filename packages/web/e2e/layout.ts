/*
 * What the tests of the layout measure on the page. They carry the tag
 * `LAYOUT`, by which the project `chromium-wide-font` finds them: it runs
 * them once more in a font with wide letters.
 */
import { expect, type Locator, type Page } from "@playwright/test";

/** The tag of the tests that measure where things are, how large they are and whether they fit. */
export const LAYOUT = "@layout";

const APP = `
    html, body { height: 100%; overflow: hidden; }
    body { display: grid; grid-template-rows: 56px minmax(0, 1fr); }
    body::before { content: ""; background: gray; }
    #root { overflow: auto; }`;

/** Leaves nothing of the page of the app but the player. */
const PLAYER_ALONE = `
    .app { width: 100%; min-height: 0; padding-block: 0; }
    .app-header, .guchopa-app-summary { display: none; }`;

/**
 * What another site can do to the page around the player, as the rules of a
 * style sheet: put it into a box that scrolls by itself under a bar, let a bar
 * lie over the page and say so with a `scroll-padding`, scroll smoothly, have
 * a transition on everything, keep the page from being scrolled by hand, or
 * let something stick out of what hides it, so that two things scroll there.
 * A list that starts at its end moves when it gets longer and shorter again.
 * In four of them the page gets no longer by what the player leaves free
 * under its controls: two dialogs that lie in the middle of the window or hang
 * from its top, over a page of its own that is scrolled, a wrapper of a fixed
 * height that cuts off the rest, and a column beside the player that is longer.
 */
export const HOSTS = {
  /** The height of the bars, in pixels. */
  bar: 56,
  alone: PLAYER_ALONE,
  app: APP,
  /** The same with nothing but the player in the part that scrolls. */
  appAlone: APP + PLAYER_ALONE,
  /** A box on a longer page, lower than the board and a hint. */
  box: `
    #root { height: 400px; overflow: auto; }
    body::after { content: ""; display: block; height: 1200px; }`,
  sticky: `
    html { scroll-padding-top: 56px; }
    body::before {
      content: ""; display: block; position: sticky; top: 0; z-index: 9; height: 56px;
      background: gray;
    }`,
  smooth: "html { scroll-behavior: smooth; }",
  /** Nothing on the page gets another look or size at once. */
  gradual: `* { transition: all 0.2s !important; }${PLAYER_ALONE}`,
  /** Only a script scrolls here, as the player does. */
  still: `html, body { height: 100%; overflow: hidden; }${PLAYER_ALONE}`,
  /** On a page without a doctype, no element stands for the window with this. */
  sideways: `html, body { overflow-x: hidden; }${PLAYER_ALONE}`,
  /** A section that hides what sticks out of it has a few pixels to scroll, for a script alone. */
  section: `
    #root { position: relative; overflow: hidden; }
    #root::after {
      content: ""; position: absolute; right: -20px; bottom: -20px; width: 60px; height: 60px;
      background: gray;
    }${PLAYER_ALONE}`,
  /** So has the body of a page that hides only what sticks out at its sides. */
  decorated: `
    html, body { overflow-x: hidden; }
    body { position: relative; }
    body::after {
      content: ""; position: absolute; left: 0; bottom: -12px; width: 40px; height: 20px;
      background: gray;
    }${PLAYER_ALONE}`,
  /** The player under a good deal of other content, and nothing below it. */
  below: `body::before { content: ""; display: block; height: 900px; }${PLAYER_ALONE}`,
  /** A list that starts at its end, such as the messages of a chat, with more above and below. */
  reversed: `
    #root { display: flex; flex-direction: column-reverse; height: 100vh; overflow: auto; }
    #root > * { flex: none; }
    #root::before, #root::after { content: ""; flex: none; height: 300px; background: gray; }
    ${PLAYER_ALONE}`,
  dialog: `
    body::before { content: ""; display: block; height: 2000px; }
    #root {
      position: fixed; inset: 0; display: grid; place-items: center;
      background: rgb(0 0 0 / 40%);
    }${PLAYER_ALONE}`,
  /** A dialog that hangs from the top of the window and does not scroll by itself. */
  hanging: `
    body::before { content: ""; display: block; height: 2000px; }
    #root {
      position: fixed; inset: 0; padding-top: 40px; background: rgb(0 0 0 / 40%);
    }${PLAYER_ALONE}`,
  wrapper: `
    #root { height: 1100px; overflow: clip; }
    body::after { content: ""; display: block; height: 1200px; }`,
  columns: `
    body { display: grid; grid-template-columns: minmax(0, 1fr) 200px; }
    body::after { content: ""; height: 3600px; background: gray; }${PLAYER_ALONE}`,
};

/**
 * Puts every page that is opened from now on into a host, which is one of
 * `HOSTS`, and scrolls it down by so many pixels.
 */
export async function inHost(page: Page, rules: string, scrolled = 0) {
  await page.addInitScript(
    ([text, top]) => {
      document.addEventListener("DOMContentLoaded", () => {
        const style = document.createElement("style");
        style.textContent = text;
        document.head.append(style);
        window.scrollTo(0, top);
      });
    },
    [rules, scrolled] as const,
  );
}

/** Takes the doctype from every page that is opened from now on, as an old site has none. */
export async function withoutDoctype(page: Page) {
  await page.route(
    (url) => url.pathname.endsWith("/"),
    async (route) => {
      const response = await route.fetch();
      const body = (await response.text()).replace(/^<!doctype html>/i, "");
      await route.fulfill({ response, body });
    },
  );
}

/** Gives the window another height, and waits until the page has heard of it. */
export async function changeHeight(page: Page, height: number) {
  const { width } = page.viewportSize() ?? { width: 0 };
  const heard = page.evaluate(
    () =>
      new Promise<void>((resolve) => {
        const drawn = () => {
          requestAnimationFrame(() => {
            resolve();
          });
        };
        window.addEventListener("resize", drawn, { once: true });
      }),
  );
  await page.setViewportSize({ width, height });
  await heard;
}

/** Waits until a page that scrolls smoothly has come to rest. */
export async function atRest(page: Page) {
  await page.evaluate(
    () =>
      new Promise<void>((resolve) => {
        let [place, since] = [window.scrollY, performance.now()];
        const look = (now: number) => {
          if (window.scrollY !== place) [place, since] = [window.scrollY, now];
          if (now - since > 300) resolve();
          else requestAnimationFrame(look);
        };
        requestAnimationFrame(look);
      }),
  );
}

/** How far the page is wider than the window, in pixels. */
export function overflow(page: Page): Promise<number> {
  return page.evaluate(
    () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
  );
}

/** The number of lines that the text of an element takes. */
export function lines(element: Locator): Promise<number> {
  return element.evaluate((node) => {
    const content = document.createRange();
    content.selectNodeContents(node);
    // One box for every line of the text.
    return new Set([...content.getClientRects()].map(({ top }) => Math.round(top))).size;
  });
}

/** A button of the page as it is drawn, in pixels. */
export interface ShownButton {
  name: string;
  top: number;
  /** The shorter side of the button. */
  side: number;
  /** The space between the label and the nearer edge of the button; negative where the label sticks out. */
  space: number;
  /** How far the content is wider than the button, as the browser would scroll it. */
  hidden: number;
}

/**
 * The buttons of the page that match a selector. The space is measured as
 * well as the overflow: a centred label that is too wide sticks out on both
 * sides, and the browser counts only the end of the line as overflow.
 */
export function shownButtons(page: Page, selector = ".guchopa-button"): Promise<ShownButton[]> {
  return page.locator(selector).evaluateAll((buttons) =>
    buttons.map((button) => {
      const box = button.getBoundingClientRect();
      const content = document.createRange();
      content.selectNodeContents(button);
      const label = content.getBoundingClientRect();
      return {
        name: button.getAttribute("aria-label") ?? button.textContent,
        top: Math.round(box.top),
        side: Math.min(box.width, box.height),
        space: Math.min(label.left - box.left, box.right - label.right),
        hidden: button.scrollWidth - button.clientWidth,
      };
    }),
  );
}

/**
 * Expects the buttons that match a selector in one row, each of them large
 * enough for a finger and with its whole label inside, a little away from its
 * edge.
 */
export async function expectRow(page: Page, selector: string, count: number) {
  const buttons = await shownButtons(page, selector);
  expect(buttons).toHaveLength(count);
  expect(new Set(buttons.map(({ top }) => top)).size, `rows of ${selector}`).toBe(1);
  for (const { name, side, space, hidden } of buttons) {
    expect(side, `the shorter side of ${name}`).toBeGreaterThanOrEqual(44);
    expect(space, `the space beside the label of ${name}`).toBeGreaterThan(4);
    expect(hidden, `what ${name} does not show of its label`).toBe(0);
  }
}

/**
 * Expects every element to be large enough for a finger, and to be what a
 * finger hits at each of its edges: nothing else lies over it there.
 */
export async function expectTouchTargets(elements: Locator) {
  const targets = await elements.evaluateAll((all) =>
    all.map((element) => {
      const { left, right, top, bottom, width, height } = element.getBoundingClientRect();
      const [x, y] = [(left + right) / 2, (top + bottom) / 2];
      const edges: [number, number][] = [
        [left + 1, y],
        [right - 1, y],
        [x, top + 1],
        [x, bottom - 1],
      ];
      return {
        name: element.closest("label")?.textContent ?? "",
        side: Math.min(width, height),
        // What lies below the window cannot be hit before the page scrolls.
        hit: edges.filter(
          ([across, down]) =>
            down >= window.innerHeight || document.elementFromPoint(across, down) === element,
        ).length,
      };
    }),
  );
  expect(targets.length).toBeGreaterThan(0);
  for (const { name, side, hit } of targets) {
    expect(side, `the shorter side of ${name}`).toBeGreaterThanOrEqual(44);
    expect(hit, `the edges of ${name} that a finger hits`).toBe(4);
  }
}

/** Expects the buttons under the board in one row, as `expectRow` does. */
export async function expectOneRow(page: Page) {
  await expectRow(page, ".guchopa-controls .guchopa-button", 5);
}

/** Where the board is in the window and in its frame, which can scroll sideways, in pixels. */
export interface ShownBoard {
  /** The width of a cell. */
  cell: number;
  /** The frame in the window. */
  frame: { left: number; right: number };
  /** How far the board is wider than what the frame shows of it, and how far it is higher. */
  beyond: { across: number; down: number };
  /** How far the frame is scrolled. */
  scrolled: number;
  /** The cells that a hint is about to change: the edges of all of them together, in the window. */
  targets: { left: number; right: number } | null;
}

export function shownBoard(page: Page): Promise<ShownBoard> {
  return page.locator(".guchopa-board-frame").evaluate((frame) => {
    const edges = (selector: string) =>
      [...frame.querySelectorAll(selector)].map((element) => {
        const { left, right } = element.getBoundingClientRect();
        return { left, right };
      });
    const [cell] = edges(".guchopa-cell");
    if (cell === undefined) throw new Error("the board has no cells");
    const { left, right } = frame.getBoundingClientRect();
    const targets = edges(".guchopa-cell[data-highlight='target']");
    return {
      cell: cell.right - cell.left,
      frame: { left, right },
      beyond: {
        across: frame.scrollWidth - frame.clientWidth,
        down: frame.scrollHeight - frame.clientHeight,
      },
      scrolled: frame.scrollLeft,
      targets:
        targets.length === 0
          ? null
          : {
              left: Math.min(...targets.map((target) => target.left)),
              right: Math.max(...targets.map((target) => target.right)),
            },
    };
  });
}

/** Waits until every transition of the page has come to its end. */
export async function settled(page: Page) {
  await page.evaluate(async () => {
    // One can start others, such as that of a box that gets its size from another one.
    while (document.getAnimations().length > 0) {
      await Promise.allSettled(document.getAnimations().map((animation) => animation.finished));
    }
  });
}

/** The room that the player leaves under its controls while a hint is open, in pixels. */
export function spareRoom(page: Page): Promise<number> {
  return page.locator(".guchopa-outcome").evaluate((end) => {
    const { marginBlockEnd } = getComputedStyle(end);
    return Number.parseFloat(marginBlockEnd);
  });
}

/** How far the page is higher than the window, in pixels. */
export function excess(page: Page): Promise<number> {
  return page.evaluate(() => document.documentElement.scrollHeight - window.innerHeight);
}
