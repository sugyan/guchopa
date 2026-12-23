import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { Activity, createRef, useRef, useState } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { HintFrame } from "../hint/frame.js";
import { hintFrames, stuckFrame } from "../hint/frames.js";
import { defaultMessages } from "../messages.js";
import { handSymbols } from "../symbols/hands.js";
import { letterSymbols } from "../symbols/letters.js";
import { sampleSteps, type SampleStep } from "../testing/steps.js";
import { threeHandSampleSteps } from "../testing/three-hand-samples.js";
import { HintPanel, type HintPanelHandle, type HintPanelProps } from "./HintPanel.js";

function framesOf({ fixture, cells, step }: SampleStep): HintFrame[] {
  return hintFrames(step, {
    puzzle: fixture.puzzle,
    cells,
    symbols: handSymbols,
    messages: defaultMessages,
  });
}

/** A panel that steps through its frames by itself, as a host makes it. */
function Stepping(props: Partial<HintPanelProps> & Pick<HintPanelProps, "frames">) {
  const [index, setIndex] = useState(props.index ?? 0);
  return (
    <HintPanel
      onApply={() => undefined}
      onClose={() => undefined}
      {...props}
      index={index}
      onIndexChange={setIndex}
    />
  );
}

function setup(sample: SampleStep, props: Partial<HintPanelProps> = {}) {
  const user = userEvent.setup();
  const onApply = vi.fn<() => void>();
  const onClose = vi.fn<() => void>();
  const view = render(
    <Stepping frames={framesOf(sample)} onApply={onApply} onClose={onClose} {...props} />,
  );
  return { user, onApply, onClose, ...view };
}

function button(name: string): HTMLElement {
  return screen.getByRole("button", { name });
}

function names(): (string | null)[] {
  return screen.getAllByRole("button").map((element) => element.textContent);
}

/** The region that assistive technology reads out. */
function live(container: HTMLElement): HTMLElement {
  const region = container.querySelector<HTMLElement>("[aria-live]");
  if (region === null) throw new Error("no live region");
  return region;
}

afterEach(() => {
  vi.restoreAllMocks();
});

describe("HintPanel", () => {
  it("shows the first frame in a named region", () => {
    setup(sampleSteps.pair);
    const region = screen.getByRole("region", { name: "Hint" });
    expect(within(region).getByText("Pair")).toBeInTheDocument();
    expect(within(region).getByText("Step 1 of 2")).toBeInTheDocument();
    expect(within(region).getByText("Look at row 3.")).toBeInTheDocument();
    expect(names()).toEqual(["Back", "Next", "Close"]);
    expect(button("Back")).toHaveAttribute("aria-disabled", "true");
  });

  it("steps forward to the last frame, which offers to apply, and back again", async () => {
    const { user, onApply } = setup(sampleSteps.pair);
    await user.click(button("Next"));
    expect(screen.getByText("Step 2 of 2")).toBeInTheDocument();
    expect(screen.getByText("So the cells in columns 3 and 6 must be rock.")).toBeInTheDocument();
    expect(screen.queryByText("Look at row 3.")).not.toBeInTheDocument();
    expect(names()).toEqual(["Back", "Apply", "Close"]);
    expect(onApply).not.toHaveBeenCalled();

    await user.click(button("Back"));
    expect(screen.getByText("Look at row 3.")).toBeInTheDocument();
    expect(names()).toEqual(["Back", "Next", "Close"]);
    await user.click(button("Back"));
    expect(screen.getByText("Step 1 of 2")).toBeInTheDocument();
  });

  it("reports Apply and Close", async () => {
    const { user, onApply, onClose } = setup(sampleSteps.pair, { index: 1 });
    await user.click(button("Apply"));
    expect(onApply).toHaveBeenCalledTimes(1);
    await user.click(button("Close"));
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  it("keeps the focus on the leading button from the first frame to Apply", async () => {
    const { user, onApply } = setup(sampleSteps.whatIfConflict);
    button("Next").focus();
    for (let frame = 1; frame < 6; frame++) await user.keyboard("{Enter}");
    expect(screen.getByText("Step 6 of 6")).toBeInTheDocument();
    expect(button("Apply")).toHaveFocus();
    await user.keyboard(" ");
    expect(onApply).toHaveBeenCalledTimes(1);
  });

  it("announces every frame through one live region that outlasts them", async () => {
    const { user, container, rerender } = setup(sampleSteps.pair);
    const region = live(container);
    expect(region).toHaveAttribute("aria-live", "polite");
    expect(region).toHaveAttribute("aria-atomic", "true");
    expect(region).toHaveTextContent(/^PairStep 1 of 2Two equal hands .*Look at row 3\.$/);
    // The buttons are not read out with the frame.
    expect(within(region).queryByRole("button")).not.toBeInTheDocument();

    await user.click(button("Next"));
    expect(live(container)).toBe(region);
    expect(region).toHaveTextContent(/^PairStep 2 of 2In row 3, .* must be rock\.$/);

    // A closed panel keeps the region, empty, for the next hint.
    rerender(<Stepping frames={null} />);
    expect(live(container)).toBe(region);
    expect(region).toBeEmptyDOMElement();
    expect(screen.queryByRole("region")).not.toBeInTheDocument();
    expect(screen.queryByRole("button")).not.toBeInTheDocument();
    expect(container.firstElementChild).not.toHaveAttribute("data-open");
  });

  it("keeps itself in view from frame to frame, with as little scrolling as possible", async () => {
    const scroll = vi
      .spyOn(Element.prototype, "scrollIntoView")
      .mockImplementation(() => undefined);
    const { user, container, rerender } = setup(sampleSteps.pair);
    expect(scroll).toHaveBeenCalledTimes(1);
    expect(scroll.mock.instances[0]).toBe(container.firstElementChild);
    // At once, whatever the page asks for: what is measured next has to find it where it stays.
    expect(scroll).toHaveBeenLastCalledWith({
      block: "nearest",
      inline: "nearest",
      behavior: "instant",
    });
    await user.click(button("Next"));
    expect(scroll).toHaveBeenCalledTimes(2);
    // A closed panel has nothing to show.
    rerender(<Stepping frames={null} />);
    expect(scroll).toHaveBeenCalledTimes(2);
    scroll.mockRestore();
  });

  describe("whose frames have different heights", () => {
    /** The window has changed, of which the panel hears through its observer. */
    let resized: () => void;

    /** What the panel has around its text, with the buttons. */
    const AROUND = 80;

    /**
     * Lays the panel out by hand: as high as its frame needs, `natural`, by
     * the title of the frame, at least as high as it is told to be and at
     * most as high as the window has room for.
     */
    function layOut(natural: Record<string, number>, room = { height: Infinity }) {
      const needed = (element: Element) =>
        natural[element.querySelector(".guchopa-hint-title")?.textContent ?? ""] ?? NaN;
      const height = (element: Element): number | null => {
        if (element.classList.contains("guchopa-hint")) {
          return Math.min(Math.max(needed(element), kept(element) ?? 0), room.height);
        }
        // A frame is as high as its text, whatever the panel shows of it.
        if (element.classList.contains("guchopa-hint-frame")) return needed(element) - AROUND;
        const panel = element.classList.contains("guchopa-hint-text") && element.parentElement;
        return panel ? (height(panel) ?? NaN) - AROUND : null;
      };
      const original = window.getComputedStyle.bind(window);
      vi.spyOn(window, "getComputedStyle").mockImplementation((element, pseudo) => {
        const style = original(element, pseudo);
        const given = height(element);
        if (given === null) return style;
        return new Proxy(style, {
          get: (target, name) =>
            name === "height" ? `${given}px` : (Reflect.get(target, name) as unknown),
        });
      });
      vi.stubGlobal(
        "ResizeObserver",
        class {
          constructor(callback: () => void) {
            resized = callback;
          }
          observe = () => undefined;
          disconnect = () => undefined;
        },
      );
    }

    /** The height that the panel is held to, in pixels. */
    function kept(panel: Element): number | null {
      const { style } = panel as HTMLElement;
      const text = style.getPropertyValue("--guchopa-hint-kept");
      return text === "" ? null : Number.parseFloat(text);
    }

    function panelOf(container: HTMLElement): Element {
      const [panel] = container.children;
      if (panel === undefined) throw new Error("no panel");
      return panel;
    }

    const HEIGHTS = {
      "What if?": 140,
      "Suppose…": 120.5,
      "Then… (2 of 2)": 160,
      Contradiction: 210.25,
      Conclusion: 90,
    };

    afterEach(() => {
      vi.unstubAllGlobals();
    });

    it("keeps the largest height of the hint so far, forth and back", async () => {
      layOut({ ...HEIGHTS, "Then… (1 of 2)": 180 });
      const { user, container } = setup(sampleSteps.whatIfConflict);
      const panel = panelOf(container);
      const heights = [kept(panel)];
      for (let frame = 2; frame <= 6; frame += 1) {
        await user.click(button("Next"));
        heights.push(kept(panel));
      }
      expect(heights).toEqual([140, 140, 180, 180, 210.25, 210.25]);
      for (let frame = 5; frame >= 1; frame -= 1) {
        await user.click(button("Back"));
        expect(kept(panel)).toBe(210.25);
      }
    });

    it("gives the height up when another hint takes its place, and when it closes", async () => {
      layOut({ ...HEIGHTS, Pair: 150 });
      const pair = framesOf(sampleSteps.pair);
      const { user, container, rerender } = setup(sampleSteps.pair, { frames: pair });
      const panel = panelOf(container);
      expect(kept(panel)).toBe(150);
      // The same hint, drawn once more.
      rerender(<Stepping frames={pair} />);
      expect(kept(panel)).toBe(150);
      rerender(<Stepping frames={framesOf(sampleSteps.whatIfConflict)} />);
      expect(kept(panel)).toBe(140);
      await user.click(button("Next"));
      expect(kept(panel)).toBe(140);
      rerender(<Stepping frames={null} />);
      expect(kept(panel)).toBeNull();
      // The next hint starts with the height of its own frame.
      rerender(<Stepping frames={framesOf(sampleSteps.whatIfConflict)} />);
      expect(within(live(container)).getByText("Suppose…")).toBeInTheDocument();
      expect(kept(panel)).toBe(120.5);
    });

    it("tells the height that its longest frame asks for, from the first frame on", async () => {
      // A closed panel is not without a height: it keeps its live region.
      const closed = { "": 1 };
      layOut({ ...HEIGHTS, ...closed, "Then… (1 of 2)": 180, Pair: 150 }, { height: 200 });
      const ref = createRef<HintPanelHandle>();
      const frames = framesOf(sampleSteps.whatIfConflict);
      const { user, container, rerender } = setup(sampleSteps.whatIfConflict, { frames, ref });
      const full = () => ref.current?.fullHeight();
      // The contradiction is the longest, and higher than the room of the panel.
      expect(full()).toBe(210.25);
      expect(kept(panelOf(container))).toBe(140);
      // The frames that were laid out for that are gone.
      expect(container.querySelectorAll(".guchopa-hint-frame")).toHaveLength(1);
      expect(live(container)).toHaveTextContent(/^What if\?/);
      for (let frame = 2; frame <= 5; frame += 1) await user.click(button("Next"));
      expect(full()).toBe(210.25);

      rerender(<Stepping ref={ref} frames={framesOf(sampleSteps.pair)} />);
      expect(full()).toBe(150);
      rerender(<Stepping ref={ref} frames={null} />);
      expect(full()).toBeNaN();
      // A hint that is closed and opened once more, with no other in between, in a page that
      // has become narrower meanwhile.
      for (const [longest, height] of [
        [frames, 210.25],
        [null, NaN],
        [frames, 260],
      ] as const) {
        rerender(<Stepping ref={ref} frames={longest} />);
        expect(full()).toBe(height);
        expect(container.querySelectorAll(".guchopa-hint-frame")).toHaveLength(longest ? 1 : 0);
        vi.restoreAllMocks();
        layOut({ ...HEIGHTS, ...closed, "Then… (1 of 2)": 260 });
      }
    });

    it("measures its frames once more when an Activity has hidden it", () => {
      layOut({ ...HEIGHTS, "Then… (1 of 2)": 180 });
      const ref = createRef<HintPanelHandle>();
      const frames = framesOf(sampleSteps.whatIfConflict);
      const { container, rerender } = render(<Stepping ref={ref} frames={frames} />);
      const show = (mode: "visible" | "hidden") => {
        rerender(
          <Activity mode={mode}>
            <Stepping ref={ref} frames={frames} />
          </Activity>,
        );
      };
      show("visible");
      show("hidden");
      show("visible");
      expect(ref.current?.fullHeight()).toBe(210.25);
      expect(container.querySelectorAll(".guchopa-hint-frame")).toHaveLength(1);
    });

    it("keeps the height while the window changes", async () => {
      const natural: Record<string, number> = { ...HEIGHTS, "Then… (1 of 2)": 240 };
      const room = { height: 300 };
      layOut(natural, room);
      const { user, container } = setup(sampleSteps.whatIfConflict, { index: 2 });
      const panel = panelOf(container);
      expect(kept(panel)).toBe(240);
      // The bar of the browser comes and takes some of the room, and goes again.
      room.height = 180;
      resized();
      await user.click(button("Next"));
      expect(kept(panel)).toBe(240);
      room.height = 300;
      resized();
      expect(kept(panel)).toBe(240);
      // A narrower page breaks the text on show into more lines.
      natural["Then… (2 of 2)"] = 270;
      resized();
      expect(kept(panel)).toBe(270);
      await user.click(button("Next"));
      expect(kept(panel)).toBe(270);
    });
  });

  it("lets the keyboard reach a text that is longer than its room", async () => {
    // Nothing is laid out here: the heights of the text are given by hand.
    const content = vi.spyOn(Element.prototype, "scrollHeight", "get").mockReturnValue(300);
    vi.spyOn(HTMLElement.prototype, "clientHeight", "get").mockReturnValue(120);
    const { user, container } = setup(sampleSteps.pair);
    const region = live(container);
    expect(region).toHaveAttribute("tabindex", "0");
    expect(region).toHaveAttribute("data-scrolls");

    // The next frame is shorter and starts at its top.
    region.scrollTop = 80;
    content.mockReturnValue(120);
    await user.click(button("Next"));
    expect(region.scrollTop).toBe(0);
    expect(region).not.toHaveAttribute("tabindex");
    expect(region).not.toHaveAttribute("data-scrolls");
  });

  it("adds no stop for the keyboard while the text fits, or while the panel is closed", () => {
    const { container, rerender } = setup(sampleSteps.pair);
    expect(live(container)).not.toHaveAttribute("tabindex");
    vi.spyOn(Element.prototype, "scrollHeight", "get").mockReturnValue(300);
    rerender(<Stepping frames={null} />);
    expect(live(container)).not.toHaveAttribute("tabindex");
  });

  it("lists what blocks the other cells", () => {
    setup(sampleSteps.lastOne, { index: 1 });
    const items = screen.getAllByRole("listitem").map((item) => item.textContent);
    expect(items).toEqual([
      "Not in row 1: that would break the =\u00a0sign between rows 2 and 3.",
      "Not in row 4: rows 3 to 5 would then be paper three times in a row.",
      "Not in row 6: that would break the =\u00a0sign between rows 2 and 3.",
    ]);
  });

  it("draws the completions of a line as rows of hands and marks where they agree", () => {
    const { container } = setup(sampleSteps.lineEnumeration, { index: 1, symbols: letterSymbols });
    const rows = screen.getAllByRole("img");
    expect(rows).toHaveLength(3);
    expect(rows[0]).toHaveAccessibleName("paper, rock, rock, paper, rock, rock, paper, paper");
    expect(rows[0]).toHaveTextContent("PRRPRRPP");
    for (const row of rows) {
      const slots = [...row.children];
      expect(slots).toHaveLength(8);
      const marked = (attribute: string) =>
        slots.flatMap((slot, position) => (slot.hasAttribute(attribute) ? [position] : []));
      expect(marked("data-placed")).toEqual([1, 4]);
      expect(marked("data-agreeing")).toEqual([0, 2, 3]);
    }
    expect(container.querySelector(".guchopa-hint-completions")).toHaveStyle({
      "--guchopa-n": "8",
    });
  });

  it("draws the ways to place a hand, with the cells that stay open", () => {
    setup(threeHandSampleSteps.threeHandFitThree, { index: 2, symbols: letterSymbols });
    const rows = screen.getAllByRole("img");
    expect(rows.map((item) => item.getAttribute("aria-label"))).toEqual([
      "rock in rows 3, 4 and 9",
      "rock in rows 3, 5 and 9",
      "rock in rows 4, 5 and 9",
    ]);
    const [first] = rows;
    expect(first).toHaveTextContent("SPRRSSPR");
    const slots = [...(first?.children ?? [])];
    expect(slots).toHaveLength(9);
    // The fifth cell of the column holds no rock this way.
    expect(slots[4]).toBeEmptyDOMElement();
    expect(slots.flatMap((slot, at) => (slot.hasAttribute("data-placed") ? [at] : []))).toEqual([
      0, 1, 5, 6, 7,
    ]);
  });

  it("draws the groups of a line with their ways, the counts and what became of each", () => {
    const { container } = setup(threeHandSampleSteps.threeLineCountPlaces, {
      index: 4,
      symbols: letterSymbols,
    });
    const groups = screen.getAllByRole("group");
    expect(groups.map((group) => group.getAttribute("aria-label"))).toEqual([
      "Column 1",
      "Columns 3–4",
      "Column 5",
      "Column 6",
    ]);
    const [, pair] = groups;
    if (pair === undefined) throw new Error("there is no second group");
    const ways = within(pair).getAllByRole("img");
    expect(ways.map((way) => [way.getAttribute("data-status"), way.textContent])).toEqual([
      ["refuted", "RR0"],
      ["out", "PP0"],
      ["possible", "SS2"],
    ]);
    // Whoever hears the panel is told the same.
    expect(ways.map((way) => way.getAttribute("aria-label"))).toEqual([
      "rock, rock: 0 scissors, ruled out",
      "paper, paper: 0 scissors, out from the start",
      "scissors, scissors: 2 scissors, possible",
    ]);
    // The hand that is counted stands out from the others.
    const slots = [...container.querySelectorAll(".guchopa-hint-way > .guchopa-hint-slot")];
    for (const slot of slots) {
      expect(slot.hasAttribute("data-placed")).toBe(slot.textContent !== "S");
    }
  });

  it("tells the kind of every frame of a what-if", async () => {
    const { user, container } = setup(sampleSteps.whatIfTriple);
    const kinds: (string | null)[] = [];
    const titles: (string | null)[] = [];
    for (;;) {
      const frame = container.querySelector(".guchopa-hint-frame");
      kinds.push(frame?.getAttribute("data-kind") ?? null);
      titles.push(container.querySelector(".guchopa-hint-title")?.textContent ?? null);
      if (screen.queryByRole("button", { name: "Next" }) === null) break;
      await user.click(button("Next"));
    }
    expect(kinds).toEqual([
      "nudge",
      "assumption",
      "implication",
      "implication",
      "contradiction",
      "conclusion",
    ]);
    expect(titles).toEqual([
      "What if?",
      "Suppose…",
      "Then… (1 of 2)",
      "Then… (2 of 2)",
      "Contradiction",
      "Conclusion",
    ]);
  });

  it("shows a single frame without a counter or a way back", async () => {
    const onApply = vi.fn<() => void>();
    const user = userEvent.setup();
    render(
      <Stepping
        frames={[stuckFrame({ row: 0, col: 0 }, defaultMessages)]}
        applyLabel="Reveal the cell"
        onApply={onApply}
      />,
    );
    expect(screen.getByText("No hint available")).toBeInTheDocument();
    expect(screen.queryByText(/^Step/)).not.toBeInTheDocument();
    expect(names()).toEqual(["Reveal the cell", "Close"]);
    await user.click(button("Reveal the cell"));
    expect(onApply).toHaveBeenCalledTimes(1);
  });

  it("stays within its frames when the index does not", () => {
    setup(sampleSteps.pair, { index: 7 });
    expect(screen.getByText("Step 2 of 2")).toBeInTheDocument();
    expect(names()).toEqual(["Back", "Apply", "Close"]);
  });

  it("uses the messages it is given", () => {
    const messages = {
      ...defaultMessages,
      hints: {
        ...defaultMessages.hints,
        panel: "Tipp",
        back: "Zurück",
        next: "Weiter",
        close: "Schließen",
        progress: (current: number, total: number) => `${current}/${total}`,
      },
    };
    setup(sampleSteps.pair, { messages });
    expect(screen.getByRole("region", { name: "Tipp" })).toBeInTheDocument();
    expect(screen.getByText("1/2")).toBeInTheDocument();
    expect(names()).toEqual(["Zurück", "Weiter", "Schließen"]);
  });

  it("is a themed root on its own and passes on its class", () => {
    const { container } = setup(sampleSteps.pair, { theme: "dark", className: "mine" });
    expect(container.firstElementChild).toHaveClass("guchopa-player", "guchopa-hint", "mine");
    expect(container.firstElementChild).toHaveAttribute("data-theme", "dark");
    expect(container.firstElementChild).toHaveAttribute("data-open");
  });

  it("lets a host move the focus to it and ask whether it has it", async () => {
    function Host() {
      const panel = useRef<HintPanelHandle>(null);
      const [answer, setAnswer] = useState("");
      return (
        <>
          <button
            type="button"
            onClick={() => {
              const before = panel.current?.hasFocus() ?? false;
              panel.current?.focus();
              setAnswer(`${String(before)} ${String(panel.current?.hasFocus() ?? false)}`);
            }}
          >
            ask
          </button>
          <output>{answer}</output>
          <Stepping ref={panel} frames={framesOf(sampleSteps.pair)} />
        </>
      );
    }
    render(<Host />);
    await userEvent.setup().click(button("ask"));
    expect(button("Next")).toHaveFocus();
    expect(screen.getByRole("status")).toHaveTextContent("false true");
  });
});
