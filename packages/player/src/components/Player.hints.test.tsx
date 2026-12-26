import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent, { type UserEvent } from "@testing-library/user-event";
import { StrictMode } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { deductionsOf } from "../engine/deductions.js";
import { createEngineError } from "../engine/errors.js";
import type { Board, Engine, Hint, Puzzle, Step } from "../engine/types.js";
import { defaultMessages, type Messages } from "../messages.js";
import { createGame, gameReducer } from "../state/reducer.js";
import { createFixtureEngine } from "../testing/fixture-engine.js";
import { fixtures, type Fixture } from "../testing/fixtures.js";
import { samplePuzzle, sampleSteps, type SampleStep } from "../testing/steps.js";
import { Player, type PlayerProps, type SolveResult } from "./Player.js";

const { easy4, easy6, threeHands6 } = fixtures;

type HintEngine = Pick<Engine, "hint">;

/** An engine that gives the same answer to every request. */
function answering(answer: Hint): HintEngine {
  return { hint: () => Promise.resolve(structuredClone(answer)) };
}

/** An engine whose answers the test gives by hand, in the order of the requests. */
function manual() {
  const requests: {
    board: Board;
    resolve: (hint: Hint) => void;
    reject: (error: unknown) => void;
  }[] = [];
  const hint = vi.fn<Engine["hint"]>(
    (_puzzle: Puzzle, board: Board) =>
      new Promise<Hint>((resolve, reject) => {
        requests.push({ board, resolve, reject });
      }),
  );
  const request = (index: number) => {
    const found = requests[index];
    if (found === undefined) throw new Error(`no request ${index}`);
    return found;
  };
  return {
    engine: { hint } satisfies HintEngine,
    hint,
    resolve: async (index: number, answer: Hint) => {
      await act(async () => {
        request(index).resolve(answer);
        await Promise.resolve();
      });
    },
    reject: async (index: number, error: unknown) => {
      await act(async () => {
        request(index).reject(error);
        await Promise.resolve();
      });
    },
  };
}

/** The puzzle of a fixture with every cell given except the listed ones. */
function almostSolved(fixture: Fixture, open: readonly (readonly [number, number])[]): Fixture {
  const givens = fixture.solution.map((row, r) =>
    row.map((hand, c) => (open.some(([row, col]) => row === r && col === c) ? null : hand)),
  );
  return { ...fixture, puzzle: { ...fixture.puzzle, givens } };
}

/** The 4x4 puzzle with only the last cell of the first row open, and the step that fills it. */
const lastCell = almostSolved(easy4, [[0, 3]]);
const lastStep: Step = {
  technique: "quota-full",
  actions: [{ kind: "place", cell: { row: 0, col: 3 }, hand: 1 }],
  reason: {
    kind: "quota-full",
    line: { row: 0 },
    hand: 0,
    cells: [
      { row: 0, col: 0 },
      { row: 0, col: 1 },
    ],
  },
};

function setup(fixture: Fixture, props: Partial<PlayerProps> = {}) {
  const user = userEvent.setup();
  const view = render(<Player puzzle={fixture.puzzle} solution={fixture.solution} {...props} />);
  return { user, ...view };
}

/** A player on the board of a sample step, with the engine that knows the samples. */
function setupSample(sample: SampleStep, props: Partial<PlayerProps> = {}) {
  const puzzle = samplePuzzle(sample);
  return setup(
    { ...sample.fixture, puzzle },
    { engine: createFixtureEngine({ steps: [sample] }), ...props },
  );
}

function cellAt(row: number, col: number): HTMLElement {
  const name = new RegExp(`^Row ${row + 1}, column ${col + 1},`);
  return screen.getByRole("gridcell", { name });
}

/** What the label of a cell says after its position: its content and state. */
function content(row: number, col: number): string {
  const label = cellAt(row, col).getAttribute("aria-label") ?? "";
  const [state = ""] = label.split(";");
  return state.split(", ").slice(2).join(", ");
}

/** Moves the focus into the grid with the Tab key, past the buttons above the board. */
async function tabToBoard(user: UserEvent) {
  for (let presses = 0; presses < 3; presses++) {
    await user.tab();
    if (document.activeElement?.getAttribute("role") === "gridcell") return;
  }
  throw new Error("the Tab key does not reach the board");
}

function button(name: string): HTMLElement {
  return screen.getByRole("button", { name });
}

function panel(): Promise<HTMLElement> {
  return screen.findByRole("region", { name: "Hint" });
}

function closed(): boolean {
  return screen.queryByRole("region", { name: "Hint" }) === null;
}

/** The cells the board marks in one way, as "row,column" from zero. */
function marked(attribute: string, value?: string): string[] {
  return screen
    .getAllByRole("gridcell")
    .filter((cell) =>
      value === undefined ? cell.hasAttribute(attribute) : cell.getAttribute(attribute) === value,
    )
    .map((cell) => `${cell.dataset.row ?? ""},${cell.dataset.col ?? ""}`);
}

function ghosts(): string[] {
  return screen
    .getAllByRole("gridcell")
    .filter((cell) => cell.querySelector("[data-ghost]") !== null)
    .map((cell) => `${cell.dataset.row ?? ""},${cell.dataset.col ?? ""}`);
}

/** The outlines that the board draws around groups of cells of one line, in the words of a hint. */
function outlined(): string[] {
  return [...document.querySelectorAll<HTMLElement>(".guchopa-group")].map((outline) => {
    const read = (name: string) => Number(outline.style.getPropertyValue(`--guchopa-${name}`));
    const [col, row, cols, rows] = [read("x"), read("y"), read("w"), read("h")];
    return rows === 1
      ? `row ${row + 1}, columns ${col + 1} to ${col + cols}`
      : `column ${col + 1}, rows ${row + 1} to ${row + rows}`;
  });
}

function status(): HTMLElement {
  return screen.getByRole("status");
}

afterEach(() => {
  vi.useRealTimers();
  vi.restoreAllMocks();
});

describe("the hint button", () => {
  const { innerHeight } = window;
  const { documentElement } = document;

  afterEach(() => {
    window.innerHeight = innerHeight;
    documentElement.removeAttribute("style");
  });

  it("exists with an engine and is named by the messages", () => {
    setup(easy6, { engine: createFixtureEngine() });
    expect(button("Hint")).toBeInTheDocument();
    expect(button("Hint")).not.toHaveAttribute("aria-disabled");
    expect(closed()).toBe(true);
  });

  it("puts the panel under the board unless the host asks for it beside the board", () => {
    const { container, rerender } = setup(easy6, { engine: createFixtureEngine() });
    const stage = container.querySelector(".guchopa-stage");
    expect(stage).toHaveAttribute("data-hint", "below");
    expect(stage?.firstElementChild).toHaveClass("guchopa-board-frame");
    expect(stage?.lastElementChild).toHaveClass("guchopa-hint");
    rerender(
      <Player
        puzzle={easy6.puzzle}
        solution={easy6.solution}
        engine={createFixtureEngine()}
        hintPlacement="beside"
      />,
    );
    expect(container.querySelector(".guchopa-stage")).toHaveAttribute("data-hint", "beside");
  });

  /** Nothing is laid out here: the panel is put 340 pixels down the stage by hand. */
  function stageWithPanel(container: HTMLElement): HTMLElement {
    const stage = container.querySelector<HTMLElement>(".guchopa-stage");
    const below = stage?.querySelector<HTMLElement>(".guchopa-hint");
    if (stage == null || below == null) throw new Error("no stage with a panel");
    Object.defineProperty(below, "offsetParent", { value: stage });
    Object.defineProperty(below, "offsetTop", { value: 340 });
    return stage;
  }

  it("gives an open panel the height that the window leaves under the board", async () => {
    const scroll = vi
      .spyOn(Element.prototype, "scrollIntoView")
      .mockImplementation(() => undefined);
    const { user, container } = setup(easy6, { engine: createFixtureEngine() });
    const stage = stageWithPanel(container);
    expect(stage.style.getPropertyValue("--guchopa-hint-room")).toBe("");

    await user.click(button("Hint"));
    await panel();
    const room = () => stage.style.getPropertyValue("--guchopa-hint-room");
    expect(room()).toBe(`${window.innerHeight - 340 - 16}px`);
    // The page shows the panel and then, as both fit, the board together with it.
    const scrolled = scroll.mock.instances.map((element) =>
      element instanceof Element ? element.className : "",
    );
    expect(scrolled).toEqual([expect.stringContaining("guchopa-hint"), "guchopa-stage"]);

    // The room follows the window.
    const height = window.innerHeight;
    window.innerHeight = 600;
    fireEvent(window, new Event("resize"));
    expect(room()).toBe("244px");
    // The panel keeps a least height while that fits under the board ...
    window.innerHeight = 500;
    fireEvent(window, new Event("resize"));
    expect(room()).toBe("160px");
    // ... and a window that cannot show even that holds it to nothing.
    window.innerHeight = 499;
    fireEvent(window, new Event("resize"));
    expect(room()).toBe("");
    window.innerHeight = height;
    fireEvent(window, new Event("resize"));
    expect(room()).not.toBe("");

    await user.click(button("Close"));
    expect(room()).toBe("");
  });

  it("measures with all of the window where the host leaves less than the least of a hint", async () => {
    vi.spyOn(Element.prototype, "scrollIntoView").mockImplementation(() => undefined);
    const { user, container } = setup(easy6, { engine: createFixtureEngine() });
    const stage = stageWithPanel(container);
    window.innerHeight = 740;
    await user.click(button("Hint"));
    await panel();
    /** The room of the panel under the board, and the most that it may have wherever it is. */
    const given = () => {
      fireEvent(window, new Event("resize"));
      return ["room", "view"].map((name) => stage.style.getPropertyValue(`--guchopa-hint-${name}`));
    };
    // A bar over the page stays free as long as the board and the least of a hint fit under it.
    documentElement.style.setProperty("scroll-padding-top", "240px");
    expect(given()).toEqual(["160px", "484px"]);
    // One that takes this room as well does not count.
    documentElement.style.setProperty("scroll-padding-top", "241px");
    expect(given()).toEqual(["384px", "724px"]);
    documentElement.removeAttribute("style");

    // A box that scrolls is too low for both. The panel is not higher than the box, but never
    // lower than the least of a hint.
    container.style.overflowY = "auto";
    let shown = 499;
    Object.defineProperty(container, "clientHeight", { get: () => shown });
    Object.defineProperty(container, "scrollHeight", { value: 2000 });
    expect(given()).toEqual(["384px", "483px"]);
    shown = 390;
    expect(given()).toEqual(["374px", "374px"]);
    shown = 150;
    expect(given()).toEqual(["160px", "134px"]);
    // One that has the room for both, but not beside what the host says is covered, counts whole.
    shown = 600;
    container.style.setProperty("scroll-padding-top", "241px");
    expect(given()).toEqual(["244px", "584px"]);
    container.style.removeProperty("scroll-padding-top");
    shown = 390;
    // Nor does the window have the room: a long text is scrolled to, in the box ...
    window.innerHeight = 499;
    expect(given()).toEqual(["", "374px"]);
    // ... or on the page, which need not get longer with it.
    container.removeAttribute("style");
    expect(given()).toEqual(["", "483px"]);
    // Nothing scrolls to its buttons in a dialog with a fixed place. The panel keeps to the least.
    container.style.position = "fixed";
    Object.defineProperty(container, "offsetParent", { value: null });
    expect(given()).toEqual(["160px", "483px"]);
  });

  describe("on a page that scrolls", () => {
    /** Where the stage begins on the page, and the panel in the stage. */
    const [STAGE, PANEL] = [132, 336];
    const WINDOW = 740;
    /** Gives back what a page laid out by hand has taken from its scroller. */
    let restore: () => void = () => undefined;

    /**
     * A page laid out by hand: the panel is as high as the frame on show asks
     * for, at least as high as it is told to be and at most as high as it has
     * room, and `rest` pixels follow the stage. The window scrolls, or with
     * `box` an element around the player that shows so many pixels of it,
     * beginning `from` pixels down the window. With `behind` the player stands
     * in the middle of a dialog with a fixed place, over a page of that
     * height, or `hangs` from the top of the window there, where it is drawn
     * at a `scale` from its upper edge. Returns what the page does.
     */
    function layOut(
      container: HTMLElement,
      heights: Record<string, number>,
      rest: number,
      {
        box,
        from = 0,
        behind,
        hangs = false,
        scale = 1,
      }: {
        box?: number | undefined;
        from?: number;
        behind?: number;
        hangs?: boolean;
        scale?: number;
      } = {},
    ) {
      const scroller = box === undefined ? document.documentElement : container;
      const shown = box ?? WINDOW;
      const find = (selector: string) => {
        const element = container.querySelector<HTMLElement>(selector);
        if (element === null) throw new Error(`no ${selector}`);
        return element;
      };
      const [stage, hint, end] = [
        find(".guchopa-stage"),
        find(".guchopa-hint"),
        find(".guchopa-outcome"),
      ];
      let scrolled = 0;
      const heightOf = (frame: Element) =>
        heights[frame.querySelector(".guchopa-hint-title")?.textContent ?? ""] ?? NaN;
      const pixels = (length: string) => Number.parseFloat(length) || 0;
      const panelHeight = () => {
        if (!hint.hasAttribute("data-open")) return 0;
        const kept = pixels(hint.style.getPropertyValue("--guchopa-hint-kept"));
        const room = pixels(stage.style.getPropertyValue("--guchopa-hint-room")) || Infinity;
        return Math.min(Math.max(heightOf(hint), kept), room);
      };
      const playerHeight = () =>
        STAGE + PANEL + panelHeight() + rest + pixels(end.style.marginBlockEnd);
      const pageHeight = () => behind ?? playerHeight();
      /** A page scrolls to its end and no further, and falls back when it gets shorter. */
      const scrollTo = (place: number) => {
        scrolled = Math.min(place, Math.max(0, pageHeight() - shown));
      };
      const place = () => {
        scrollTo(scrolled);
        return scrolled;
      };
      const stageTop = () => {
        if (behind === undefined) return from + STAGE - place();
        return scale * STAGE + (hangs ? 0 : (WINDOW - playerHeight()) / 2);
      };

      window.innerHeight = WINDOW;
      Object.defineProperty(hint, "offsetParent", { value: stage });
      Object.defineProperty(hint, "offsetTop", { value: PANEL });
      const original = window.getComputedStyle.bind(window);
      vi.spyOn(window, "getComputedStyle").mockImplementation((element, pseudo) => {
        const style = original(element, pseudo);
        if (!element.matches(".guchopa-hint, .guchopa-hint-text, .guchopa-hint-frame"))
          return style;
        // Nothing lies around the text here: it is as high as the panel.
        const height = element.classList.contains("guchopa-hint-frame")
          ? heightOf(element)
          : panelHeight();
        return new Proxy(style, {
          get: (target, name) =>
            name === "height" ? `${height}px` : (Reflect.get(target, name) as unknown),
        });
      });
      vi.spyOn(stage, "getBoundingClientRect").mockImplementation(
        () => new DOMRect(0, stageTop(), scale * 328, scale * (PANEL + panelHeight())),
      );
      Object.defineProperty(stage, "offsetHeight", {
        get: () => Math.round(PANEL + panelHeight()),
      });
      // The panel ends with the stage. Its buttons are 44 pixels high, above its lower edge.
      vi.spyOn(hint, "getBoundingClientRect").mockImplementation(
        () => new DOMRect(0, stageTop() + scale * PANEL, scale * 328, scale * panelHeight()),
      );
      vi.spyOn(Element.prototype, "getBoundingClientRect").mockImplementation(function (
        this: Element,
      ) {
        if (this === container && box !== undefined) return new DOMRect(0, from, 328, box);
        if (this.parentElement?.matches(".guchopa-hint-actions") !== true) return new DOMRect();
        const lower =
          hint.getBoundingClientRect().bottom - scale * pixels(hint.style.paddingBottom);
        return new DOMRect(0, lower - scale * 44, scale * 60, scale * 44);
      });
      if (box !== undefined) container.style.overflowY = "auto";
      Object.defineProperties(scroller, {
        clientHeight: { configurable: true, get: () => shown },
        scrollHeight: { configurable: true, get: () => Math.max(shown, pageHeight()) },
        scrollTop: { configurable: true, get: place },
        scrollTo: {
          configurable: true,
          value: ({ top = 0 }: ScrollToOptions) => {
            scrollTo(top);
          },
        },
      });
      restore = () => {
        for (const name of ["clientHeight", "scrollHeight", "scrollTop", "scrollTo"]) {
          Reflect.deleteProperty(scroller, name);
        }
      };
      vi.spyOn(Element.prototype, "scrollIntoView").mockImplementation(function (this: Element) {
        // Nothing scrolls what has a fixed place.
        const shownPart = [stage, hint].find((part) => part === this);
        if (shownPart === undefined || behind !== undefined) return;
        // The style sheet gives the stage a margin and the panel none.
        const own = shownPart === stage ? 8 : 0;
        const margin = pixels(shownPart.style.scrollMarginBlockEnd) || own;
        const area = shownPart.getBoundingClientRect();
        const [above, under] = [from - area.top + own, area.bottom + margin - from - shown];
        // What fits into the view comes to the edge that it is beyond. What is higher than the view
        // comes to its other edge, unless it is beyond both.
        const fits = area.height + own + margin <= shown;
        if (above > 0 && under <= 0) scrollTo(place() - (fits ? above : -under));
        if (above <= 0 && under > 0) scrollTo(place() + (fits ? under : -above));
      });
      return { scrolled: place, scrollTo, stage, end };
    }

    afterEach(() => {
      restore();
    });

    const HEIGHTS = {
      "What if?": 176,
      "Suppose…": 170,
      "Then… (1 of 2)": 300,
      "Then… (2 of 2)": 220,
      Contradiction: 360,
      Conclusion: 150,
    };

    // A page that is long enough from the start, one that ends right under the panel, and one that
    // is a good deal lower than the window before the panel grows. In the window, and in the part of
    // an app that scrolls by itself under a bar of 60 pixels.
    for (const [where, rest, margin, box, first] of [
      ["window", 220, "", undefined, 176],
      ["window", 100, "92px", undefined, 176],
      ["window", 40, "268px", undefined, 60],
      ["box", 220, "", WINDOW - 60, 176],
      ["box", 100, "60px", WINDOW - 60, 176],
      ["box", 40, "236px", WINDOW - 60, 60],
    ] as const) {
      it(`moves once for the longest frame of a hint in a ${where}, with ${rest} pixels under it`, async () => {
        const { user, container } = setupSample(sampleSteps.whatIfTriple);
        const page = layOut(container, { ...HEIGHTS, "What if?": first }, rest, { box });
        await user.click(button("Hint"));
        await panel();
        // The panel gets what the board leaves of the view, and the longest frame at most that.
        const view = box ?? WINDOW;
        const room = view - PANEL - 16;
        expect(page.stage.style.getPropertyValue("--guchopa-hint-room")).toBe(`${room}px`);
        // The longest frame ends eight pixels above the edge of the view.
        const place = STAGE + PANEL + Math.min(360, room) + 8 - view;
        expect(page.scrolled()).toBe(place);
        expect(page.stage.style.scrollMarginBlockEnd).toBe("");
        expect(page.end.style.marginBlockEnd).toBe(margin);
        for (let frame = 2; frame <= 6; frame += 1) {
          await user.click(button("Next"));
          expect(page.scrolled()).toBe(place);
        }
        // The bar of a phone browser that comes and goes changes nothing about that.
        fireEvent(window, new Event("resize"));
        expect(page.end.style.marginBlockEnd).toBe(margin);
        expect(page.scrolled()).toBe(place);
        // Nothing of this stays in the way of the host once the hint is closed.
        await user.click(button("Close"));
        const parts = container.querySelectorAll(".guchopa-stage, .guchopa-hint, .guchopa-outcome");
        expect([...parts].map((part) => part.getAttribute("style") ?? "")).toEqual(["", "", ""]);
      });
    }

    it("scrolls once before the page gets longer and once after that", async () => {
      const { user, container } = setupSample(sampleSteps.whatIfTriple);
      const page = layOut(container, HEIGHTS, 220);
      // A column with `position: sticky` goes along with the page, so every step brings the page
      // only a little nearer to the place where the column ends and its buttons come into view.
      const scroll = vi.spyOn(Element.prototype, "scrollIntoView");
      const steps: string[][] = [];
      scroll.mockImplementation(function (this: Element) {
        const { scrollMarginBlockEnd } = page.stage.style;
        if (this !== page.stage || scrollMarginBlockEnd === "") return;
        steps.push([scrollMarginBlockEnd, page.end.style.marginBlockEnd]);
      });
      await user.click(button("Hint"));
      await panel();
      // The longest frame needs 184 pixels more than the first one.
      expect(steps).toEqual([
        ["192px", ""],
        ["192px", "184px"],
      ]);
      expect(page.stage.style.scrollMarginBlockEnd).toBe("");
      expect(page.end.style.marginBlockEnd).toBe("");
    });

    it("leaves nothing under the controls where that would not make the page longer", async () => {
      const { user, container } = setupSample(sampleSteps.whatIfTriple);
      // The page behind the dialog is scrolled to its end.
      const page = layOut(container, HEIGHTS, 160, { behind: 2000 });
      page.scrollTo(2000 - WINDOW);
      await user.click(button("Hint"));
      await panel();
      for (let frame = 1; frame <= 6; frame += 1) {
        if (frame > 1) await user.click(button("Next"));
        expect(page.end.style.marginBlockEnd).toBe("");
        expect(page.scrolled()).toBe(2000 - WINDOW);
        // The panel ends in the window, with its buttons.
        const { bottom } = page.stage.getBoundingClientRect();
        expect(bottom).toBeLessThanOrEqual(WINDOW);
      }
    });

    // The first frame can also be the longest one, so that nothing is left to grow.
    for (const first of [176, 360]) {
      it(`keeps the buttons in the window in a dialog that hangs from its top, from a first frame of ${first} pixels on`, async () => {
        const { user, container } = setupSample(sampleSteps.whatIfTriple);
        const heights = { ...HEIGHTS, "What if?": first };
        const page = layOut(container, heights, 160, { behind: 2000, hangs: true });
        container.style.position = "fixed";
        Object.defineProperty(container, "offsetParent", { value: null });
        await user.click(button("Hint"));
        await panel();
        const room = () => page.stage.style.getPropertyValue("--guchopa-hint-room");
        expect(room()).toBe(`${WINDOW - 8 - STAGE - PANEL}px`);
        for (let frame = 1; frame <= 6; frame += 1) {
          if (frame > 1) await user.click(button("Next"));
          expect(page.stage.getBoundingClientRect().bottom).toBeLessThanOrEqual(WINDOW - 8);
        }
        expect(page.end.style.marginBlockEnd).toBe("");
        // A window that gets lower takes it from the panel, down to the least of a hint, as long as
        // that leaves 4 pixels of the buttons in the window. A lower one leaves the panel as it is.
        for (const [height, left] of [
          [700, 700 - 8 - STAGE - PANEL],
          [588, 160],
          [587, 587 - 16 - PANEL],
          [588, 160],
        ] as const) {
          window.innerHeight = height;
          fireEvent(window, new Event("resize"));
          expect(room()).toBe(`${left}px`);
        }
      });
    }

    it("takes no text from a hint in such a dialog where that would not bring its buttons into the window", async () => {
      const { user, container } = setupSample(sampleSteps.whatIfTriple);
      const page = layOut(container, HEIGHTS, 160, { behind: 2000, hangs: true });
      container.style.position = "fixed";
      Object.defineProperty(container, "offsetParent", { value: null });
      window.innerHeight = 560;
      await user.click(button("Hint"));
      await panel();
      for (let frame = 2; frame <= 5; frame += 1) await user.click(button("Next"));
      // The least of a hint would end at 628 pixels, with the buttons above it.
      expect(page.stage.style.getPropertyValue("--guchopa-hint-room")).toBe(
        `${560 - 16 - PANEL}px`,
      );
      expect(page.end.style.marginBlockEnd).toBe("");
    });

    it("lowers the panel until its buttons are in the window where the dialog comes down with it", async () => {
      // The dialog stands in the middle of the window, with 232 pixels more above the board than
      // under it, all of which are counted above it here.
      const { user, container } = setupSample(sampleSteps.whatIfTriple);
      const heights = { ...HEIGHTS, Contradiction: 420 };
      const page = layOut(container, heights, -100, { behind: 2000 });
      container.style.position = "fixed";
      Object.defineProperty(container, "offsetParent", { value: null });
      await user.click(button("Hint"));
      await panel();
      for (let frame = 2; frame <= 5; frame += 1) await user.click(button("Next"));
      expect(button("Close").getBoundingClientRect().top).toBeLessThanOrEqual(WINDOW - 12);
      // The panel gives up what is out of the window twice, and not all that it could.
      expect(page.stage.style.getPropertyValue("--guchopa-hint-room")).toBe("214px");
    });

    // After one step 12 pixels of the buttons are in the window of the first dialog, where the panel
    // stays, and 11 in that of the second, where it gets lower once more, although a finger would
    // reach them: what a lower panel is kept for is not what it is lowered for.
    for (const [rest, left] of [
      [-28, 308],
      [-32, 265],
    ] as const) {
      it(`gives up text there until 12 pixels of its buttons are in the window, with ${STAGE - rest} pixels more above the board`, async () => {
        const { user, container } = setupSample(sampleSteps.whatIfTriple);
        const heights = { ...HEIGHTS, Contradiction: 420 };
        const page = layOut(container, heights, rest, { behind: 2000 });
        container.style.position = "fixed";
        Object.defineProperty(container, "offsetParent", { value: null });
        await user.click(button("Hint"));
        await panel();
        for (let frame = 2; frame <= 5; frame += 1) await user.click(button("Next"));
        expect(button("Close").getBoundingClientRect().top).toBeLessThanOrEqual(WINDOW - 12);
        expect(page.stage.style.getPropertyValue("--guchopa-hint-room")).toBe(`${left}px`);
      });
    }

    it("leaves a dialog that hides what is too much where it was when it takes no text", async () => {
      const { user, container } = setupSample(sampleSteps.whatIfTriple);
      // The dialog is 650 pixels high and ends below a window that gets lower.
      const page = layOut(container, { ...HEIGHTS, "What if?": 360 }, 8, { box: 650 });
      container.style.position = "fixed";
      container.style.overflowY = "hidden";
      Object.defineProperty(container, "offsetParent", { value: null });
      await user.click(button("Hint"));
      await panel();
      window.innerHeight = 582;
      fireEvent(window, new Event("resize"));
      const room = 582 - 16 - PANEL;
      expect(page.stage.style.getPropertyValue("--guchopa-hint-room")).toBe(`${room}px`);
      expect(page.scrolled()).toBe(STAGE + PANEL + room + 8 - 650);
    });

    // A host can draw such a dialog smaller or larger than it is laid out. In the window the longest
    // frame ends at 736 and at 735 pixels then, and the one between them would end at 911.
    for (const [scale, longest, room] of [
      [0.9, 350, WINDOW - 16 - PANEL],
      [1.1, 360, Math.floor(WINDOW / 1.1) - 8 - STAGE - PANEL],
      [1.1, 200, WINDOW - 16 - PANEL],
    ] as const) {
      it(`takes from the panel only what is out of the window in a dialog that is drawn at ${scale} of its size, for a text of ${longest} pixels`, async () => {
        const { user, container } = setupSample(sampleSteps.whatIfTriple);
        const heights = Object.fromEntries(
          Object.entries(HEIGHTS).map(([title, height]) => [title, Math.min(height, longest)]),
        );
        const page = layOut(container, heights, 160, { behind: 2000, hangs: true, scale });
        container.style.position = "fixed";
        Object.defineProperty(container, "offsetParent", { value: null });
        await user.click(button("Hint"));
        await panel();
        for (let frame = 1; frame <= 6; frame += 1) {
          if (frame > 1) await user.click(button("Next"));
          else fireEvent(window, new Event("resize"));
          expect(page.stage.getBoundingClientRect().bottom).toBeLessThanOrEqual(WINDOW);
        }
        expect(page.stage.style.getPropertyValue("--guchopa-hint-room")).toBe(`${room}px`);
      });
    }

    it("asks for the least of a hint in the pixels of the layout as well", async () => {
      // The least of a hint ends 628 pixels down such a dialog, and its buttons begin 44 above that.
      for (const [scale, low] of [
        [0.9, 530],
        [1.1, 647],
      ] as const) {
        const { user, container, unmount } = setupSample(sampleSteps.whatIfTriple);
        const page = layOut(container, HEIGHTS, 160, { behind: 2000, hangs: true, scale });
        container.style.position = "fixed";
        Object.defineProperty(container, "offsetParent", { value: null });
        await user.click(button("Hint"));
        await panel();
        for (const [height, room] of [
          [low, 160],
          [low - 1, low - 1 - 16 - PANEL],
        ] as const) {
          window.innerHeight = height;
          fireEvent(window, new Event("resize"));
          expect(page.stage.style.getPropertyValue("--guchopa-hint-room")).toBe(`${room}px`);
        }
        unmount();
        restore();
        vi.restoreAllMocks();
      }
    });

    it("scrolls a dialog that hides what is too much instead, which no hand can do", async () => {
      const { user, container } = setupSample(sampleSteps.whatIfTriple);
      const page = layOut(container, { ...HEIGHTS, "What if?": 360 }, 220, { box: WINDOW });
      container.style.position = "fixed";
      container.style.overflowY = "hidden";
      Object.defineProperty(container, "offsetParent", { value: null });
      await user.click(button("Hint"));
      await panel();
      expect(page.stage.getBoundingClientRect().bottom).toBe(WINDOW - 8);
      expect(page.stage.style.getPropertyValue("--guchopa-hint-room")).toBe(
        `${WINDOW - 16 - PANEL}px`,
      );
    });

    it("keeps the room that it leaves in such a dialog, and the board where that puts it", async () => {
      const { user, container } = setupSample(sampleSteps.whatIfTriple);
      const page = layOut(container, HEIGHTS, 100, { box: WINDOW });
      container.style.position = "fixed";
      container.style.overflowY = "hidden";
      Object.defineProperty(container, "offsetParent", { value: null });
      await user.click(button("Hint"));
      await panel();
      const place = page.scrolled();
      expect(place).toBe(STAGE + PANEL + 360 + 8 - WINDOW);
      for (let frame = 1; frame <= 6; frame += 1) {
        if (frame > 1) await user.click(button("Next"));
        else fireEvent(window, new Event("resize"));
        expect(page.end.style.marginBlockEnd).toBe("92px");
        expect(page.scrolled()).toBe(place);
      }
    });

    it("leaves the panel of such a dialog as it is where its buttons stay in the window", async () => {
      // A dialog in the middle of the window goes up by half of what the panel grows. In one that
      // hangs from its top, the longest frame puts the edge of the panel out, and no more than that.
      for (const [hangs, longest, bottom] of [
        [false, 360, 704],
        [true, 282, 750],
      ] as const) {
        const { user, container, unmount } = setupSample(sampleSteps.whatIfTriple);
        const heights = { ...HEIGHTS, "Then… (1 of 2)": longest, Contradiction: longest };
        const page = layOut(container, heights, 160, { behind: 2000, hangs });
        container.style.position = "fixed";
        Object.defineProperty(container, "offsetParent", { value: null });
        const hint = container.querySelector<HTMLElement>(".guchopa-hint");
        hint?.style.setProperty("padding-bottom", "12px");
        await user.click(button("Hint"));
        await panel();
        for (let frame = 2; frame <= 5; frame += 1) await user.click(button("Next"));
        expect(page.stage.getBoundingClientRect().bottom).toBe(bottom);
        expect(page.stage.style.getPropertyValue("--guchopa-hint-room")).toBe(
          `${WINDOW - 16 - PANEL}px`,
        );
        unmount();
        restore();
        vi.restoreAllMocks();
      }
    });

    describe("when the host changes its words", () => {
      const { hints } = defaultMessages;
      /** The words of a host whose language takes more room for the same hint. */
      const longer: Messages = {
        ...defaultMessages,
        hints: {
          ...hints,
          technique: {
            ...hints.technique,
            "what-if-short": { name: "What if? At length", description: "" },
          },
          contradictionTitle: "Contradiction, at length",
        },
      };
      const heights = {
        ...HEIGHTS,
        "Then… (1 of 2)": 210,
        Contradiction: 230,
        "What if? At length": 200,
        "Contradiction, at length": 360,
      };

      /** Opens the hint in the default words. `tell` renders the player again in others. */
      function open(
        rest: number,
        layout: {
          box?: number;
          from?: number;
          behind?: number;
          hangs?: boolean;
          scale?: number;
        } = {},
      ) {
        const sample = sampleSteps.whatIfTriple;
        const posed = { ...sample.fixture, puzzle: samplePuzzle(sample) };
        const engine = createFixtureEngine({ steps: [sample] });
        const { user, container, rerender } = setup(posed, { engine });
        const page = layOut(container, heights, rest, layout);
        const next = () => user.click(within(container).getByRole("button", { name: "Next" }));
        const room = () => page.stage.style.getPropertyValue("--guchopa-hint-room");
        const tell = (messages: Messages) => {
          const { puzzle, solution } = posed;
          rerender(<Player {...{ puzzle, solution, engine, messages }} />);
        };
        return { user, container, page, next, room, tell };
      }

      /** Where the page has to be for a frame of such a height to be in view. */
      const placeFor = (height: number) => STAGE + PANEL + height + 8 - WINDOW;

      for (const frame of [1, 6]) {
        it(`makes room once more for its longest frame, at frame ${frame}`, async () => {
          const { user, page, next, tell } = open(220);
          await user.click(button("Hint"));
          await panel();
          expect(page.scrolled()).toBe(Math.max(0, placeFor(230)));
          for (let read = 1; read < frame; read += 1) await next();
          tell(longer);
          // As if the hint had been opened in these words: the board stays while they are read.
          expect(page.scrolled()).toBe(placeFor(360));
          for (let read = frame; read < 6; read += 1) {
            await next();
            expect(page.scrolled()).toBe(placeFor(360));
          }
          await user.click(button("Back"));
          await user.click(button("Back"));
          expect(page.scrolled()).toBe(placeFor(360));
          await user.click(button("Close"));
          expect(page.end.style.marginBlockEnd).toBe("");
          expect(page.stage.getAttribute("style") ?? "").toBe("");
        });
      }

      it("keeps the buttons of the longer hint in a dialog that does not scroll", async () => {
        const { user, container, page, room, tell } = open(160, {
          behind: 2000,
          hangs: true,
        });
        container.style.position = "fixed";
        Object.defineProperty(container, "offsetParent", { value: null });
        await user.click(button("Hint"));
        await panel();
        expect(page.stage.getBoundingClientRect().bottom).toBeLessThanOrEqual(WINDOW);
        // The longest frame of the first words ends in the window: the panel has all of its room.
        expect(room()).toBe(`${WINDOW - 16 - PANEL}px`);
        tell(longer);
        expect(room()).toBe(`${WINDOW - 8 - STAGE - PANEL}px`);
      });

      // A host can draw such a dialog smaller or larger than it is laid out. The longest frame of
      // the first words ends in the window at 0.9 and 28 pixels below it at 1.1; that of the longer
      // words ends below it at both, by 5 and by 155 pixels of the layout.
      for (const [scale, first, then] of [
        [0.9, WINDOW - 16 - PANEL, 346],
        [1.1, 196, 196],
      ] as const) {
        it(`keeps them in such a dialog that is drawn at a scale of ${scale}`, async () => {
          const { user, container, room, tell } = open(160, { behind: 2000, hangs: true, scale });
          container.style.position = "fixed";
          Object.defineProperty(container, "offsetParent", { value: null });
          await user.click(button("Hint"));
          await panel();
          expect(room()).toBe(`${first}px`);
          tell(longer);
          expect(room()).toBe(`${then}px`);
        });
      }

      it("measures and moves nothing while they say the same", async () => {
        const { user, page, tell } = open(1500);
        await user.click(button("Hint"));
        await panel();
        page.scrollTo(500);
        page.stage.style.setProperty("--guchopa-hint-room", "123px");
        const scroll = vi.spyOn(Element.prototype, "scrollIntoView");
        scroll.mockClear();
        const before = page.stage.getAttribute("style");
        tell({ ...defaultMessages, hints: { ...hints, technique: { ...hints.technique } } });
        tell({ ...defaultMessages, newPuzzle: "Another one" });
        expect(page.stage.getAttribute("style")).toBe(before);
        expect(page.end.style.marginBlockEnd).toBe("");
        expect(page.scrolled()).toBe(500);
        expect(scroll).not.toHaveBeenCalled();
      });

      it("leaves the page to a reader who has scrolled away from the hint or from the board", async () => {
        const { user, page, room, tell } = open(1500);
        await user.click(button("Hint"));
        await panel();
        // The panel is in view and the board is not.
        page.scrollTo(400);
        tell(longer);
        expect(page.scrolled()).toBe(400);
        // Nothing of the stage is in view. The panel still learns what room it has.
        page.scrollTo(900);
        page.stage.style.setProperty("--guchopa-hint-room", "123px");
        tell(defaultMessages);
        expect(page.scrolled()).toBe(900);
        expect(room()).toBe(`${WINDOW - 16 - PANEL}px`);
      });

      it("does so where the hint grows back into view", async () => {
        const { user, page, tell } = open(1500);
        await user.click(button("Hint"));
        await panel();
        // The panel ends 10 pixels above the window, and its frame gets 24 pixels longer.
        const away = STAGE + PANEL + 176 + 10;
        page.scrollTo(away);
        tell(longer);
        expect(page.stage.getBoundingClientRect().bottom).toBe(14);
        expect(page.scrolled()).toBe(away);
      });

      it("leaves a box that scrolls to such a reader, although the window has room for more", async () => {
        const { user, page, room, tell } = open(1500, { box: 440, from: 120 });
        await user.click(button("Hint"));
        await panel();
        // The panel lies in the window, but below the edge of the box.
        page.scrollTo(0);
        expect(120 + STAGE + PANEL).toBeLessThan(WINDOW);
        page.stage.style.setProperty("--guchopa-hint-room", "123px");
        tell(longer);
        expect(page.scrolled()).toBe(0);
        expect(room()).toBe(`${WINDOW - 16 - PANEL}px`);
        // Or above its other edge.
        page.scrollTo(900);
        tell(defaultMessages);
        expect(page.scrolled()).toBe(900);
      });

      it("does not take a board for whole whose upper edge such a box has scrolled out of view", async () => {
        const { user, page, tell } = open(1500, { box: 600, from: 120 });
        await user.click(button("Hint"));
        await panel();
        // The stage begins in the window, 40 pixels above the box, which has room for all of it.
        page.scrollTo(STAGE + 40);
        const { top, height } = page.stage.getBoundingClientRect();
        expect(top).toBe(80);
        expect(height).toBeLessThan(600);
        tell(longer);
        // The panel has room for its longest frame here, and the board has not come back.
        expect(page.scrolled()).toBe(STAGE + 40);
      });
    });

    it("stays where it is for a hint that fits, whole", async () => {
      const { user, container } = setupSample(sampleSteps.whatIfTriple);
      const page = layOut(container, { ...HEIGHTS, "Then… (1 of 2)": 264, Contradiction: 264 }, 0);
      await user.click(button("Hint"));
      await panel();
      expect(page.scrolled()).toBe(0);
      expect(page.end.style.marginBlockEnd).toBe("");
    });
  });

  it("is busy while the engine works and asks only once", async () => {
    const { engine, hint, resolve } = manual();
    const { user } = setup(easy6, { engine });
    await user.click(button("Hint"));
    expect(button("Hint")).toHaveAttribute("aria-busy", "true");
    expect(button("Hint")).toHaveAttribute("aria-disabled", "true");
    await user.click(button("Hint"));
    await user.keyboard("h");
    expect(hint).toHaveBeenCalledTimes(1);
    expect(hint).toHaveBeenCalledWith(easy6.puzzle, { cells: easy6.puzzle.givens });

    await resolve(0, { kind: "step", step: sampleSteps.pair.step });
    expect(button("Hint")).not.toHaveAttribute("aria-busy");
    // An open hint is the answer; there is nothing more to ask.
    expect(button("Hint")).toHaveAttribute("aria-disabled", "true");
    await user.click(button("Close"));
    expect(button("Hint")).not.toHaveAttribute("aria-disabled");
  });

  it("says that it is still looking when the answer takes long", async () => {
    const { engine, resolve } = manual();
    const { user } = setup(easy6, { engine });
    await user.click(button("Hint"));
    expect(status()).toBeEmptyDOMElement();
    expect(await screen.findByText("Looking for a hint…", {}, { timeout: 3000 })).toBe(
      status().firstElementChild,
    );
    await resolve(0, { kind: "step", step: sampleSteps.pair.step });
    expect(status()).toBeEmptyDOMElement();
    expect(closed()).toBe(false);
  });

  it("says nothing about looking when the answer is quick", async () => {
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    const { engine, resolve } = manual();
    render(<Player puzzle={easy6.puzzle} solution={easy6.solution} engine={engine} />);
    fireEvent.click(button("Hint"));
    await resolve(0, { kind: "stuck" });
    fireEvent.click(button("Close"));
    act(() => {
      vi.advanceTimersByTime(5000);
    });
    expect(status()).toBeEmptyDOMElement();
  });

  it("is switched off on a solved board", async () => {
    const { engine, hint } = manual();
    const { user } = setup(lastCell, { engine });
    await user.click(cellAt(0, 3));
    await user.keyboard("p");
    expect(screen.getByText("Solved!")).toBeInTheDocument();
    expect(button("Hint")).toHaveAttribute("aria-disabled", "true");
    await user.click(button("Hint"));
    await user.keyboard("h");
    expect(hint).not.toHaveBeenCalled();
  });
});

describe("a step", () => {
  it("opens the panel on a nudge that points at the line", async () => {
    const { user } = setup(easy6, { engine: createFixtureEngine() });
    await user.click(button("Hint"));
    const region = await panel();
    expect(within(region).getByText("Pair")).toBeInTheDocument();
    expect(within(region).getByText("Look at row 3.")).toBeInTheDocument();
    expect(marked("data-highlight", "line")).toEqual(["2,0", "2,1", "2,2", "2,3", "2,4", "2,5"]);
    expect(marked("data-highlight", "target")).toEqual([]);
    expect(ghosts()).toEqual([]);
    expect(status()).toBeEmptyDOMElement();
  });

  it("explains with the premise, the targets and ghost hands on the board", async () => {
    const { user } = setup(easy6, { engine: createFixtureEngine() });
    await user.click(button("Hint"));
    await panel();
    await user.click(button("Next"));
    expect(marked("data-highlight", "cell")).toEqual(["2,3", "2,4"]);
    expect(marked("data-highlight", "target")).toEqual(["2,2", "2,5"]);
    expect(ghosts()).toEqual(["2,2", "2,5"]);
    // A ghost is a preview: the cells are still empty.
    expect(content(2, 2)).toBe("empty");
  });

  it("applies the step as one move and closes", async () => {
    const { user } = setup(easy6, { engine: createFixtureEngine() });
    await user.click(button("Hint"));
    await panel();
    await user.click(button("Next"));
    await user.click(button("Apply"));
    expect(closed()).toBe(true);
    expect([content(2, 2), content(2, 5)]).toEqual(["rock", "rock"]);
    expect(marked("data-highlight", "line")).toEqual([]);
    expect(ghosts()).toEqual([]);

    await user.click(button("Undo"));
    expect([content(2, 2), content(2, 5)]).toEqual(["empty", "empty"]);
  });

  it("counts a hint that was shown, once however often it is opened", async () => {
    const onSolved = vi.fn<(result: SolveResult) => void>();
    const engine = answering({ kind: "step", step: lastStep });
    const { user } = setup(lastCell, { engine, onSolved });
    await user.click(button("Hint"));
    await panel();
    await user.click(button("Close"));
    expect(closed()).toBe(true);
    await user.click(button("Hint"));
    await panel();
    await user.click(button("Next"));
    await user.click(button("Apply"));
    expect(onSolved).toHaveBeenCalledWith({ assists: { checks: 0, hints: 1 } });
    expect(screen.getByText("With 1 hint.")).toBeInTheDocument();
  });

  it("counts a hint that was only read", async () => {
    const onSolved = vi.fn<(result: SolveResult) => void>();
    const engine = answering({ kind: "step", step: lastStep });
    const { user } = setup(lastCell, { engine, onSolved });
    await user.click(button("Hint"));
    await panel();
    await user.click(cellAt(0, 3));
    await user.keyboard("p");
    expect(onSolved).toHaveBeenCalledWith({ assists: { checks: 0, hints: 1 } });
  });

  it("marks the assumed cell in every frame of a what-if, and no other cell", async () => {
    const { user } = setupSample(sampleSteps.whatIfTriple);
    const { reason } = sampleSteps.whatIfTriple.step;
    if (reason.kind !== "what-if") throw new Error("not a what-if");
    expect(marked("data-assumed")).toEqual([]);
    await user.click(button("Hint"));
    await panel();
    for (;;) {
      expect(marked("data-assumed")).toEqual([`${reason.cell.row},${reason.cell.col}`]);
      if (screen.queryByRole("button", { name: "Next" }) === null) break;
      await user.click(button("Next"));
    }
    await user.click(button("Close"));
    expect(marked("data-assumed")).toEqual([]);
  });

  it("shows the contradiction of a what-if on the board", async () => {
    const { user } = setupSample(sampleSteps.whatIfTriple);
    await user.click(button("Hint"));
    await panel();
    expect(marked("data-highlight", "cell")).toEqual(["3,0"]);
    for (let frame = 0; frame < 4; frame++) await user.click(button("Next"));
    expect(screen.getByText("Contradiction")).toBeInTheDocument();
    expect(marked("data-conflict")).toEqual(["3,2", "3,3", "3,4"]);
    expect(ghosts()).toHaveLength(4);
    await user.click(button("Next"));
    expect(marked("data-conflict")).toEqual([]);
    expect(ghosts()).toEqual(["3,0"]);
    await user.click(button("Apply"));
    expect(content(3, 0)).toBe("paper");
  });

  it("walks through a chain of more than twelve deductions and applies its end", async () => {
    const sample = sampleSteps.whatIfBeyond;
    if (sample.step.reason.kind !== "what-if") throw new Error("not a what-if");
    const { chain } = sample.step.reason;
    const deductions = deductionsOf(chain);
    const length = deductions.length;
    expect(length).toBeGreaterThan(12);
    const { user } = setupSample(sample);
    await user.click(button("Hint"));
    const region = await panel();
    expect(within(region).getByText("What if? Long chain")).toBeInTheDocument();
    expect(within(region).getByText(`Step 1 of ${length + 4}`)).toBeInTheDocument();
    await user.click(button("Next"));
    expect(ghosts()).toEqual(["0,0"]);
    for (const [index, implications] of deductions.entries()) {
      await user.click(button("Next"));
      expect(within(region).getByText(`Then… (${index + 1} of ${length})`)).toBeInTheDocument();
      expect(marked("data-highlight", "target")).toEqual(
        implications.map(({ action: { cell } }) => `${cell.row},${cell.col}`),
      );
      // The board collects the hands; a frame can leave out those of its own round.
      const settled = chain.filter(({ round }) => round < implications[0].round);
      expect(ghosts()).toEqual(
        expect.arrayContaining([
          "0,0",
          ...settled.map(({ action: { cell } }) => `${cell.row},${cell.col}`),
        ]),
      );
    }
    expect(within(region).getByText(/is still empty for this step/)).toBeInTheDocument();
    await user.click(button("Next"));
    expect(within(region).getByText("Contradiction")).toBeInTheDocument();
    expect(marked("data-conflict")).toEqual(["3,0"]);
    // The assumed hand and every cell of the chain but the one with two demands.
    expect(ghosts()).toHaveLength(1 + chain.length - 2);
    await user.click(button("Next"));
    expect(within(region).getByText(`Step ${length + 4} of ${length + 4}`)).toBeInTheDocument();
    await user.click(button("Apply"));
    expect(closed()).toBe(true);
    expect(content(0, 0)).toBe("paper");
  });

  it("shows what a last-pair tries out, and what that breaks, before its conclusion", async () => {
    const { user } = setupSample(sampleSteps.lastPair);
    await user.click(button("Hint"));
    const region = await panel();
    expect(within(region).getByText("Last two")).toBeInTheDocument();
    expect(within(region).getByText("Step 1 of 4")).toBeInTheDocument();

    await user.click(button("Next"));
    expect(marked("data-highlight", "cell")).toEqual(["4,5"]);
    expect(marked("data-highlight", "target")).toEqual(["4,0", "4,1"]);
    expect(ghosts()).toEqual([]);
    expect(marked("data-conflict")).toEqual([]);

    // The trial: rock in the pair, paper in the other empty cells, and three papers in a row.
    await user.click(button("Next"));
    expect(within(region).getByText(/^If both were rock/)).toBeInTheDocument();
    expect(ghosts()).toEqual(["4,0", "4,1", "4,2", "4,3"]);
    expect(marked("data-conflict")).toEqual(["4,2", "4,3", "4,4"]);
    expect([content(4, 0), content(4, 2)]).toEqual(["empty", "empty, breaks a rule"]);

    await user.click(button("Next"));
    expect(within(region).getByText("Step 4 of 4")).toBeInTheDocument();
    expect(marked("data-conflict")).toEqual([]);
    expect(ghosts()).toEqual(["4,0", "4,1"]);
    await user.click(button("Apply"));
    expect(closed()).toBe(true);
    expect([content(4, 0), content(4, 1), content(4, 2)]).toEqual(["paper", "paper", "empty"]);
  });

  it("shows the groups of a group-count one kind at a time, and then the count", async () => {
    const { user } = setupSample(sampleSteps.groupCount);
    await user.click(button("Hint"));
    const region = await panel();
    expect(within(region).getByText("Counting groups")).toBeInTheDocument();

    // No group is outlined while the hint only says where to look.
    expect(outlined()).toEqual([]);
    // The x pair with its sign.
    await user.click(button("Next"));
    expect(marked("data-highlight", "cell")).toEqual(["0,3", "1,3"]);
    expect(document.querySelectorAll(".guchopa-sign[data-highlight]")).toHaveLength(1);
    expect(outlined()).toEqual(["column 4, rows 1 to 2"]);
    // The two empty cells under the rock, and the rock, which is outside the outline.
    await user.click(button("Next"));
    expect(marked("data-highlight", "cell")).toEqual(["4,3", "5,3", "6,3"]);
    expect(document.querySelectorAll(".guchopa-sign[data-highlight]")).toHaveLength(0);
    expect(outlined()).toEqual(["column 4, rows 6 to 7"]);
    expect(ghosts()).toEqual([]);
    // The count: both groups and the two papers, and the cell that is left.
    await user.click(button("Next"));
    expect(marked("data-highlight", "cell")).toEqual(["0,3", "1,3", "3,3", "5,3", "6,3", "7,3"]);
    expect(marked("data-highlight", "target")).toEqual(["2,3"]);
    expect(outlined()).toEqual(["column 4, rows 1 to 2", "column 4, rows 6 to 7"]);
    expect(ghosts()).toEqual(["2,3"]);
    await user.click(button("Apply"));
    expect(closed()).toBe(true);
    expect(content(2, 3)).toBe("rock");
    expect(outlined()).toEqual([]);
  });

  it("outlines two groups that lie side by side one by one", async () => {
    // Columns 3 to 6 of the first row are empty and marked alike; they are two pairs.
    const { user } = setupSample(sampleSteps.groupCountAdjacent);
    await user.click(button("Hint"));
    await panel();
    await user.click(button("Next"));
    expect(marked("data-highlight", "cell")).toEqual(["0,1", "0,2", "0,3", "0,4", "0,5", "0,6"]);
    expect(outlined()).toEqual(["row 1, columns 3 to 4", "row 1, columns 5 to 6"]);
    await user.click(button("Next"));
    expect(outlined()).toEqual(["row 1, columns 3 to 4", "row 1, columns 5 to 6"]);
    expect(marked("data-highlight", "target")).toEqual(["0,9"]);
  });

  it.each([
    sampleSteps.lastPair,
    sampleSteps.lastPairColumn,
    sampleSteps.lastPairSign,
    sampleSteps.groupCount,
    sampleSteps.groupCountTriple,
    sampleSteps.groupCountSharedCap,
    sampleSteps.groupCountAdjacent,
    sampleSteps.whatIfLastPair,
  ])("walks through $name frame by frame and applies it", async (sample) => {
    const { user } = setupSample(sample);
    await user.click(button("Hint"));
    const region = await panel();
    const said: string[] = [];
    for (let frames = 1; screen.queryByRole("button", { name: "Apply" }) === null; frames++) {
      expect(frames).toBeLessThan(10);
      said.push(region.textContent);
      await user.click(button("Next"));
    }
    said.push(region.textContent);
    // Every frame says something of its own, and the last one shows the hands of the step.
    expect(new Set(said).size).toBe(said.length);
    expect(said.length).toBeGreaterThan(2);
    const cells = sample.step.actions.map(({ cell }) => `${cell.row},${cell.col}`);
    expect(ghosts()).toEqual(cells);
    expect(marked("data-highlight", "target")).toEqual(cells);
    expect(marked("data-conflict")).toEqual([]);

    await user.click(button("Apply"));
    expect(closed()).toBe(true);
    for (const { cell, hand } of sample.step.actions) {
      expect(content(cell.row, cell.col)).toBe(["rock", "paper"][hand]);
    }
    await user.click(button("Undo"));
    for (const { cell } of sample.step.actions) expect(content(cell.row, cell.col)).toBe("empty");
  });

  it("closes a step that changes nothing when it is applied", async () => {
    // The step fills a given cell, which the game never changes.
    const step: Step = {
      ...lastStep,
      actions: [{ kind: "place", cell: { row: 0, col: 0 }, hand: 1 }],
    };
    const { user } = setup(lastCell, { engine: answering({ kind: "step", step }) });
    await user.click(button("Hint"));
    await panel();
    await user.click(button("Next"));
    await user.click(button("Apply"));
    expect(closed()).toBe(true);
    expect(content(0, 0)).toBe("rock, given");
    expect(button("Hint")).not.toHaveAttribute("aria-disabled");
  });

  it("works in strict mode", async () => {
    const user = userEvent.setup();
    render(
      <StrictMode>
        <Player puzzle={easy6.puzzle} solution={easy6.solution} engine={createFixtureEngine()} />
      </StrictMode>,
    );
    await user.click(button("Hint"));
    await panel();
    await user.click(button("Next"));
    await user.click(button("Apply"));
    expect(closed()).toBe(true);
    expect(content(2, 2)).toBe("rock");
  });

  it("uses the symbols and the messages of the player", async () => {
    const labelled = (label: string) => ({ label, render: () => label });
    const messages = {
      ...defaultMessages,
      hint: "Tipp",
      hints: { ...defaultMessages.hints, panel: "Tipp", next: "Weiter" },
    };
    const { user } = setup(easy6, {
      engine: createFixtureEngine(),
      symbols: { hands: [labelled("stone"), labelled("sheet"), labelled("blade")] },
      messages,
    });
    await user.click(button("Tipp"));
    await screen.findByRole("region", { name: "Tipp" });
    await user.click(button("Weiter"));
    expect(screen.getByText("So the cells in columns 3 and 6 must be stone.")).toBeInTheDocument();
  });
});

describe("the keyboard and the focus", () => {
  it("asks with H, steps with Enter and gives the focus back to the board", async () => {
    const { user } = setup(easy6, { engine: createFixtureEngine() });
    await tabToBoard(user);
    expect(cellAt(0, 0)).toHaveFocus();
    await user.keyboard("h");
    await panel();
    expect(button("Next")).toHaveFocus();
    await user.keyboard("{Enter}");
    expect(button("Apply")).toHaveFocus();
    await user.keyboard("{Enter}");
    expect(closed()).toBe(true);
    expect(content(2, 2)).toBe("rock");
    expect(cellAt(0, 0)).toHaveFocus();
  });

  it("closes with Escape before it gives up the selection", async () => {
    const { user } = setup(easy6, { engine: createFixtureEngine() });
    await tabToBoard(user);
    await user.keyboard("H");
    await panel();
    await user.keyboard("{Escape}");
    expect(closed()).toBe(true);
    expect(cellAt(0, 0)).toHaveFocus();
    expect(cellAt(0, 0)).toHaveAttribute("data-selected");
    await user.keyboard("{Escape}");
    expect(cellAt(0, 0)).not.toHaveAttribute("data-selected");
  });

  it("keeps the Escape that closes a hint from a dialog of the host around the player", async () => {
    const user = userEvent.setup();
    const { puzzle, solution } = easy6;
    const onKeyDown = vi.fn<(event: React.KeyboardEvent) => void>();
    render(
      <dialog open onKeyDown={onKeyDown}>
        <Player puzzle={puzzle} solution={solution} engine={createFixtureEngine()} />
      </dialog>,
    );
    await user.click(cellAt(0, 0));
    await user.keyboard("h");
    await panel();
    /** Escape, and whether the player took it: a dialog closes on one that it did not take. */
    const escape = async () => {
      await user.keyboard("{Escape}");
      return onKeyDown.mock.lastCall?.[0].defaultPrevented;
    };
    expect(await escape()).toBe(true);
    expect(closed()).toBe(true);
    // The next one gives up the selection, and then the key belongs to the dialog.
    expect(await escape()).toBe(true);
    expect(await escape()).toBe(false);
  });

  it("leaves the keys of the board to a long hint whose text has the focus", async () => {
    // Nothing is laid out here: the text is made longer than its room by hand.
    vi.spyOn(Element.prototype, "scrollHeight", "get").mockReturnValue(300);
    const { user, container } = setup(easy6, { engine: createFixtureEngine() });
    await tabToBoard(user);
    await user.keyboard("h");
    await panel();
    const text = container.querySelector<HTMLElement>(".guchopa-hint-text");
    expect(text).toHaveAttribute("tabindex", "0");
    text?.focus();
    await user.keyboard("{ArrowDown}{ArrowRight}1");
    expect(text).toHaveFocus();
    expect(marked("data-selected")).toEqual(["0,0"]);
    expect(content(0, 0)).toBe("empty");
    // The keys of the game still work from there.
    await user.keyboard("{Escape}");
    expect(closed()).toBe(true);
  });

  it("returns the focus to the hint button that opened the hint", async () => {
    const { user } = setup(easy6, { engine: createFixtureEngine() });
    button("Hint").focus();
    await user.keyboard("{Enter}");
    await panel();
    expect(button("Next")).toHaveFocus();
    await user.click(button("Close"));
    expect(button("Hint")).toHaveFocus();
  });

  it("gives the focus back without the scrolling of the browser, which can be slow", async () => {
    const { user } = setupSample(sampleSteps.pair);
    const focus = vi.spyOn(HTMLElement.prototype, "focus");
    for (const from of [cellAt(0, 0), null]) {
      if (from === null) (document.activeElement as HTMLElement).blur();
      else await user.click(from);
      // The key only reaches a player that has the focus.
      if (from === null) fireEvent.click(button("Hint"));
      else await user.keyboard("h");
      await panel();
      focus.mockClear();
      await user.keyboard("{Escape}");
      expect(closed()).toBe(true);
      expect(cellAt(0, 0)).toHaveFocus();
      expect(focus.mock.calls).toEqual([[{ preventScroll: true }]]);
    }
  });

  describe("after a hint that was applied", () => {
    /**
     * Asks for the hint, from a cell or while nothing has the focus, and applies
     * it. Returns what was scrolled to then, each element by its class.
     */
    async function takeHint(user: UserEvent, from: HTMLElement | null): Promise<string[]> {
      if (from === null) {
        (document.activeElement as HTMLElement).blur();
        fireEvent.click(button("Hint"));
      } else {
        await user.click(from);
        await user.keyboard("h");
      }
      await panel();
      while (document.activeElement?.textContent !== "Apply") await user.keyboard("{Enter}");
      const focus = vi.spyOn(HTMLElement.prototype, "focus");
      const scroll = vi.spyOn(Element.prototype, "scrollIntoView");
      await user.keyboard("{Enter}");
      expect(closed()).toBe(true);
      // The browser never scrolls by itself here.
      expect(focus.mock.calls).toEqual([[{ preventScroll: true }]]);
      const targets = scroll.mock.instances.map((element) => (element as Element).className);
      focus.mockRestore();
      scroll.mockRestore();
      return targets;
    }

    it.each([
      { name: "left out", props: {}, scrolled: ["guchopa-cell", "guchopa-outcome"] },
      {
        name: "scroll",
        props: { completionBanner: "scroll" },
        scrolled: ["guchopa-cell", "guchopa-outcome"],
      },
      { name: "show", props: { completionBanner: "show" }, scrolled: [] },
      { name: "none", props: { completionBanner: "none" }, scrolled: [] },
    ] as const)(
      "leaves the page where it is on a solved board if the host asks for that: $name",
      async ({ props, scrolled }) => {
        const engine = answering({ kind: "step", step: lastStep });
        const { user, container } = setup(lastCell, { engine, ...props });
        for (const from of [cellAt(2, 1), null]) {
          expect(await takeHint(user, from)).toEqual(scrolled);
          expect(container.querySelector(".guchopa-board")).toHaveAttribute("data-solved");
          // Where nothing had the focus, the cell that is selected gets it.
          expect(cellAt(2, 1)).toHaveFocus();
          await user.click(button("Undo"));
        }
      },
    );

    it.each(["show", "none"] as const)(
      "scrolls back to the focus in the middle of a game as ever: %s",
      async (completionBanner) => {
        const open = almostSolved(easy4, [
          [0, 3],
          [3, 0],
        ]);
        const engine = answering({ kind: "step", step: lastStep });
        const { user, container } = setup(open, { engine, completionBanner });
        for (const from of [cellAt(2, 1), null]) {
          expect(await takeHint(user, from)).toEqual(["guchopa-cell"]);
          expect(content(0, 3)).toBe("paper");
          expect(container.querySelector(".guchopa-board")).not.toHaveAttribute("data-solved");
          expect(cellAt(2, 1)).toHaveFocus();
          await user.click(button("Undo"));
        }
      },
    );
  });

  it("leaves the focus alone when it is outside the player", async () => {
    const { engine, resolve } = manual();
    const user = userEvent.setup();
    render(
      <>
        <input aria-label="elsewhere" />
        <Player puzzle={easy6.puzzle} solution={easy6.solution} engine={engine} />
      </>,
    );
    await user.click(button("Hint"));
    const input = screen.getByRole("textbox", { name: "elsewhere" });
    await user.click(input);
    await resolve(0, { kind: "step", step: sampleSteps.pair.step });
    expect(closed()).toBe(false);
    expect(input).toHaveFocus();
  });

  it("does not know H without an engine", async () => {
    const { user } = setup(easy6);
    await user.click(cellAt(0, 0));
    await user.keyboard("h");
    expect(closed()).toBe(true);
    expect(screen.queryByRole("button", { name: "Hint" })).not.toBeInTheDocument();
  });
});

describe("a change of the board", () => {
  async function openOn(
    engine: HintEngine = answering({ kind: "step", step: sampleSteps.pair.step }),
  ) {
    const view = setup(easy6, { engine });
    await view.user.click(cellAt(0, 0));
    await view.user.keyboard("r");
    await view.user.click(button("Hint"));
    await panel();
    return view;
  }

  it("closes the hint on an edit", async () => {
    const { user } = await openOn();
    await user.click(cellAt(0, 1));
    expect(closed()).toBe(true);
    expect(marked("data-highlight", "line")).toEqual([]);
    expect(button("Hint")).not.toHaveAttribute("aria-disabled");
  });

  it("closes the hint on a key that fills the selected cell", async () => {
    const { user } = await openOn();
    await user.keyboard("{Backspace}");
    expect(closed()).toBe(true);
    expect(content(0, 0)).toBe("empty");
  });

  it("closes the hint on undo and on redo", async () => {
    const { user } = await openOn();
    await user.click(button("Undo"));
    expect(closed()).toBe(true);
    await user.click(button("Hint"));
    await panel();
    await user.click(button("Redo"));
    expect(closed()).toBe(true);
    expect(content(0, 0)).toBe("rock");
  });

  it("closes the hint on a reset, and not when the reset is called off", async () => {
    const { user } = await openOn();
    await user.click(button("Reset"));
    await user.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Cancel" }));
    expect(closed()).toBe(false);
    await user.click(button("Reset"));
    await user.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Reset" }));
    expect(closed()).toBe(true);
  });

  it("keeps the hint open while the selection moves", async () => {
    const { user } = await openOn();
    cellAt(0, 0).focus();
    await user.keyboard("{ArrowRight}{ArrowDown}");
    expect(closed()).toBe(false);
  });

  it("drops an answer that arrives for an earlier board", async () => {
    const { engine, hint, resolve } = manual();
    const { user } = setup(easy6, { engine });
    await user.click(button("Hint"));
    expect(button("Hint")).toHaveAttribute("aria-busy", "true");
    await user.click(cellAt(0, 0));
    // The request is forgotten at once, and the button is free again.
    expect(button("Hint")).not.toHaveAttribute("aria-busy");
    await resolve(0, { kind: "step", step: sampleSteps.pair.step });
    expect(closed()).toBe(true);
    expect(marked("data-highlight", "line")).toEqual([]);

    // A later request is answered, also when the earlier answer comes after it.
    await user.click(button("Hint"));
    expect(hint).toHaveBeenCalledTimes(2);
    await resolve(1, { kind: "stuck" });
    expect(screen.getByText("No hint available")).toBeInTheDocument();
  });

  it("drops an earlier answer that arrives during a later request", async () => {
    const { engine, resolve, reject } = manual();
    const { user } = setup(easy6, { engine });
    await user.click(button("Hint"));
    await user.click(cellAt(0, 0));
    await user.click(button("Hint"));
    await resolve(0, { kind: "stuck" });
    expect(closed()).toBe(true);
    expect(button("Hint")).toHaveAttribute("aria-busy", "true");
    await reject(0, new Error("late"));
    expect(status()).toBeEmptyDOMElement();
    await resolve(1, { kind: "step", step: sampleSteps.pair.step });
    expect(screen.getByText("Look at row 3.")).toBeInTheDocument();
  });

  it("drops the answer for a puzzle that has been replaced", async () => {
    const { engine, resolve } = manual();
    const { user, rerender } = setup(easy6, { engine });
    await user.click(button("Hint"));
    rerender(<Player puzzle={easy4.puzzle} solution={easy4.solution} engine={engine} />);
    expect(button("Hint")).not.toHaveAttribute("aria-busy");
    await resolve(0, { kind: "step", step: sampleSteps.pair.step });
    expect(closed()).toBe(true);
  });
});

describe("mistakes", () => {
  it("flags the wrong entries as a check does and says so, without a hint", async () => {
    const { user } = setup(easy4, { engine: createFixtureEngine() });
    await user.click(cellAt(0, 0));
    await user.keyboard("p{ArrowRight}p");
    await user.click(button("Hint"));
    await waitFor(() => {
      expect(status()).toHaveTextContent("2 entries are incorrect. Correct them to get a hint.");
    });
    expect(closed()).toBe(true);
    expect(marked("data-flagged")).toEqual(["0,0", "0,1"]);
    expect(content(0, 0)).toBe("paper, incorrect");
    expect(button("Hint")).not.toHaveAttribute("aria-disabled");

    // Correcting an entry takes the notice away, as after a check.
    await user.keyboard("r");
    expect(status()).toBeEmptyDOMElement();
    expect(marked("data-flagged")).toEqual(["0,0"]);
  });

  it("says it for a single entry", async () => {
    const { user } = setup(easy4, { engine: createFixtureEngine() });
    await user.click(cellAt(0, 0));
    await user.keyboard("p");
    await user.click(button("Hint"));
    await waitFor(() => {
      expect(status()).toHaveTextContent("1 entry is incorrect. Correct it to get a hint.");
    });
  });

  it("does not take the word of an engine that sees mistakes where there are none", async () => {
    const engine = answering({ kind: "mistakes", cells: [{ row: 0, col: 0 }] });
    const { user } = setup(easy4, { engine });
    await user.click(button("Hint"));
    await waitFor(() => {
      expect(status()).toHaveTextContent("The hint could not be worked out.");
    });
    expect(marked("data-flagged")).toEqual([]);
  });
});

describe("a board without a hint", () => {
  it("offers to reveal the first empty cell", async () => {
    const { user } = setup(easy4, { engine: answering({ kind: "stuck" }) });
    await user.click(button("Hint"));
    const region = await panel();
    expect(within(region).getByText("No hint available")).toBeInTheDocument();
    expect(
      within(region).getByText(
        "No technique finds the next step on this board. You can reveal the marked cell instead.",
      ),
    ).toBeInTheDocument();
    expect(marked("data-highlight", "target")).toEqual(["0,0"]);
    expect(button("Reveal the cell")).toHaveFocus();

    await user.click(button("Reveal the cell"));
    expect(closed()).toBe(true);
    expect(content(0, 0)).toBe("rock");
    expect(status()).toHaveTextContent("Revealed: the cell in row 1, column 1 is rock.");
    await user.click(button("Undo"));
    expect(content(0, 0)).toBe("empty");
  });

  it("scrolls to the line about the revealed cell, also where another line was on show", async () => {
    const scroll = vi
      .spyOn(Element.prototype, "scrollIntoView")
      .mockImplementation(() => undefined);
    const { user } = setup(easy4, { engine: answering({ kind: "stuck" }) });
    await user.click(button("Hint"));
    await panel();
    await user.click(button("Check"));
    expect(status()).toHaveTextContent("No mistakes so far.");
    const first = status().firstElementChild;
    scroll.mockClear();
    await user.click(button("Reveal the cell"));
    expect(status()).toHaveTextContent("Revealed: the cell in row 1, column 1 is rock.");
    // It is a line of its own, which is announced as well.
    expect(status().firstElementChild).not.toBe(first);
    const targets = scroll.mock.instances.map((element) =>
      element instanceof Element ? element.className : "",
    );
    expect(targets).toContain("guchopa-outcome");
  });

  it("reveals the selected cell when it is empty", async () => {
    const { user } = setup(easy4, { engine: answering({ kind: "stuck" }) });
    await user.click(cellAt(2, 1));
    await user.keyboard("{Backspace}h");
    await panel();
    expect(marked("data-highlight", "target")).toEqual(["2,1"]);
    await user.keyboard("{Enter}");
    expect(content(2, 1)).toBe("paper");
    expect(status()).toHaveTextContent("Revealed: the cell in row 3, column 2 is paper.");
    expect(cellAt(2, 1)).toHaveFocus();
  });

  it("reveals the cell that is selected when the answer arrives", async () => {
    const { engine, resolve } = manual();
    const { user } = setup(easy4, { engine });
    await user.click(button("Hint"));
    // A selection is no change of the board, so the request stays good.
    act(() => {
      cellAt(2, 2).focus();
    });
    expect(cellAt(2, 2)).toHaveAttribute("data-selected");
    await resolve(0, { kind: "stuck" });
    await panel();
    expect(marked("data-highlight", "target")).toEqual(["2,2"]);
    await user.click(button("Reveal the cell"));
    expect(content(2, 2)).toBe("rock");
  });

  it("passes over a selected cell that is filled", async () => {
    const { user } = setup(easy4, { engine: answering({ kind: "stuck" }) });
    await user.click(cellAt(1, 1));
    await user.click(button("Hint"));
    await panel();
    expect(marked("data-highlight", "target")).toEqual(["0,0"]);
  });

  it("counts a revealed cell as a hint, and a declined offer as nothing", async () => {
    const onSolved = vi.fn<(result: SolveResult) => void>();
    const { user } = setup(
      almostSolved(easy4, [
        [0, 3],
        [1, 3],
      ]),
      {
        engine: answering({ kind: "stuck" }),
        onSolved,
      },
    );
    await user.click(button("Hint"));
    await panel();
    await user.click(button("Close"));
    await user.click(cellAt(0, 3));
    await user.keyboard("p");
    await user.click(button("Hint"));
    await panel();
    expect(marked("data-highlight", "target")).toEqual(["1,3"]);
    await user.click(button("Reveal the cell"));
    expect(onSolved).toHaveBeenCalledWith({ assists: { checks: 0, hints: 1 } });
  });

  it("does nothing when the engine calls the board solved", async () => {
    const { engine, resolve } = manual();
    const { user } = setup(easy4, { engine });
    await user.click(button("Hint"));
    await resolve(0, { kind: "solved" });
    expect(closed()).toBe(true);
    expect(status()).toBeEmptyDOMElement();
    expect(button("Hint")).not.toHaveAttribute("aria-disabled");
  });
});

describe("a failing engine", () => {
  it("says so in plain words and lets the game go on", async () => {
    const { engine, hint, reject, resolve } = manual();
    const { user } = setup(easy6, { engine });
    await user.click(button("Hint"));
    await reject(0, new Error("worker crashed"));
    expect(status()).toHaveTextContent(
      "The hint could not be worked out. You can keep playing and try again.",
    );
    expect(closed()).toBe(true);
    expect(button("Hint")).not.toHaveAttribute("aria-busy");

    await user.click(cellAt(0, 0));
    expect(content(0, 0)).toBe("rock");
    expect(status()).toBeEmptyDOMElement();
    await user.click(button("Hint"));
    expect(hint).toHaveBeenCalledTimes(2);
    await resolve(1, { kind: "stuck" });
    expect(closed()).toBe(false);
  });

  it("survives an engine that throws instead of rejecting", async () => {
    const engine: HintEngine = {
      hint: () => {
        throw new Error("no engine");
      },
    };
    const { user } = setup(easy6, { engine });
    await user.click(button("Hint"));
    await waitFor(() => {
      expect(status()).toHaveTextContent("The hint could not be worked out.");
    });
  });

  it("tells a puzzle without hints from a failure", async () => {
    const { engine, reject } = manual();
    const { user } = setup(easy6, { engine });
    await user.click(button("Hint"));
    await reject(0, createEngineError("unsupported", "not a puzzle of this engine"));
    expect(status()).toHaveTextContent("Hints are not available for this puzzle.");
  });

  it("never explains a step it does not understand", async () => {
    const { pair } = sampleSteps;
    const [first] = pair.step.actions;
    if (first === undefined) throw new Error("the sample has no action");
    // Eliminations belong to the three-hand game.
    const step: Step = { ...pair.step, actions: [{ ...first, kind: "eliminate" }] };
    const onSolved = vi.fn<(result: SolveResult) => void>();
    const { user } = setupSample(pair, { engine: answering({ kind: "step", step }), onSolved });
    await user.click(button("Hint"));
    await waitFor(() => {
      expect(status()).toHaveTextContent("Hints are not available for this puzzle.");
    });
    expect(closed()).toBe(true);
    expect(marked("data-highlight", "line")).toEqual([]);
  });
});

describe("a three-hand puzzle", () => {
  const { threeSignsHard6, threeMixedMedium6 } = fixtures;

  /** The hands that a cell draws small, those crossed out with an x. */
  function small(row: number, col: number): string {
    return Array.from(
      cellAt(row, col).querySelectorAll(".guchopa-note .guchopa-hand"),
      (hand) =>
        `${hand.getAttribute("data-hand") ?? ""}${hand.hasAttribute("data-struck") ? "x" : ""}`,
    ).join(" ");
  }

  /** Asks for a hint and goes through its frames up to the last one. */
  async function openToTheEnd() {
    fireEvent.click(button("Hint"));
    await panel();
    while (screen.queryByRole("button", { name: "Next" }) !== null) {
      fireEvent.click(button("Next"));
    }
  }

  it("draws the candidates that a frame speaks of, and crosses out what it rules out", async () => {
    // Two cells of a line take the last places of a hand.
    const { steps = [] } = threeMixedMedium6;
    const at = steps.findIndex(({ technique }) => technique === "last-place");
    const before = steps
      .slice(0, at)
      .reduce(
        (state, { actions }) => gameReducer(state, { type: "applyHint", actions }),
        createGame(threeMixedMedium6.puzzle, threeMixedMedium6.solution),
      );
    const puzzle = { ...threeMixedMedium6.puzzle, givens: before.cells.map((row) => [...row]) };
    const step = steps[at];
    if (step?.reason.kind !== "last-place") throw new Error("the step is no last-place");
    const { user } = setup(
      { ...threeMixedMedium6, puzzle },
      { engine: answering({ kind: "step", step }) },
    );
    await user.click(button("Hint"));
    expect(await panel()).toHaveTextContent("Where can they go?");
    await user.click(button("Next"));
    const { hand, blocked } = step.reason;
    for (const { cell } of blocked) expect(small(cell.row, cell.col)).toBe(`${hand}x`);
    for (const { cell } of step.actions) expect(small(cell.row, cell.col)).toBe(`${hand}`);
    await user.click(button("Next"));
    expect(ghosts()).toEqual(step.actions.map(({ cell }) => `${cell.row},${cell.col}`));
  });

  it("previews an elimination, notes it in the cell and takes it back with one undo", async () => {
    const [step] = threeSignsHard6.steps ?? [];
    const cells = (step?.actions ?? []).map(({ cell, hand }) => ({ ...cell, hand }));
    expect(cells.length).toBeGreaterThan(1);
    setup(threeSignsHard6, { engine: createFixtureEngine() });
    await openToTheEnd();
    for (const { row, col, hand } of cells) {
      // A cell without a note shows all hands for its preview.
      expect(small(row, col)).toBe([0, 1, 2].map((h) => (h === hand ? `${h}x` : h)).join(" "));
      expect(content(row, col)).toBe("empty");
    }
    fireEvent.click(button("Apply"));
    expect(closed()).toBe(true);
    const names = ["rock", "paper", "scissors"];
    for (const { row, col, hand } of cells) {
      const left = names.filter((_, h) => h !== hand).join(" and ");
      expect(content(row, col)).toBe(`empty, candidates ${left}`);
    }
    fireEvent.click(button("Undo"));
    for (const { row, col } of cells) expect(content(row, col)).toBe("empty");
  });

  it("counts a hint that follows an elimination, which fills no cell", async () => {
    // The first two hints of this puzzle strike hands out and leave the hands as they are.
    const { steps = [], solution } = threeSignsHard6;
    const kinds = steps.slice(0, 2).flatMap(({ actions }) => actions.map(({ kind }) => kind));
    expect(new Set(kinds)).toEqual(new Set(["eliminate"]));
    const onSolved = vi.fn<(result: SolveResult) => void>();
    setup(threeSignsHard6, { engine: createFixtureEngine(), onSolved });
    await openToTheEnd();
    // The same hint once more is no new one.
    fireEvent.click(button("Close"));
    await openToTheEnd();
    fireEvent.click(button("Apply"));
    await openToTheEnd();
    fireEvent.click(button("Apply"));
    solution.forEach((row, r) => {
      row.forEach((hand, c) => {
        if (threeSignsHard6.puzzle.givens[r]?.[c] !== null) return;
        fireEvent.focus(cellAt(r, c));
        fireEvent.keyDown(cellAt(r, c), { key: `${hand + 1}` });
      });
    });
    expect(onSolved).toHaveBeenCalledWith({ assists: { checks: 0, hints: 2 } });
    // Two hints and a whole board of entries take a second or two, and several
    // times that on a busy machine.
  }, 30_000);

  it.each([false, true])(
    "is played by hints from the givens to the end, with automatic candidates: %s",
    async (autoCandidates) => {
      const onSolved = vi.fn<(result: SolveResult) => void>();
      const engine = createFixtureEngine();
      setup(threeSignsHard6, { engine, autoCandidates, onSolved });
      const { steps = [] } = threeSignsHard6;
      for (const { technique } of steps) {
        fireEvent.click(button("Hint"));
        const { name } = defaultMessages.hints.technique[technique];
        expect(await panel()).toHaveTextContent(name);
        while (screen.queryByRole("button", { name: "Next" }) !== null) {
          fireEvent.click(button("Next"));
        }
        fireEvent.click(button("Apply"));
      }
      expect(onSolved).toHaveBeenCalledWith({ assists: { checks: 0, hints: steps.length } });
      expect(marked("data-conflict")).toEqual([]);
    },
    60_000,
  );

  it("asks the engine and says so when that has no hints for the game", async () => {
    const hint = vi.fn<Engine["hint"]>(() =>
      Promise.reject(createEngineError("unsupported", "two hands only")),
    );
    const { user } = setup(threeHands6, { engine: { hint } });
    await user.click(button("Hint"));
    await waitFor(() => {
      expect(status()).toHaveTextContent("Hints are not available for this puzzle.");
    });
    expect(hint).toHaveBeenCalledTimes(1);
    expect(closed()).toBe(true);
  });

  it("never explains a step of the other game", async () => {
    const { user } = setup(threeHands6, {
      engine: answering({ kind: "step", step: sampleSteps.pair.step }),
    });
    await user.click(button("Hint"));
    await waitFor(() => {
      expect(status()).toHaveTextContent("Hints are not available for this puzzle.");
    });
    expect(closed()).toBe(true);
  });
});
