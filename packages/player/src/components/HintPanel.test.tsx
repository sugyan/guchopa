import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useRef, useState } from "react";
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
    expect(scroll).toHaveBeenLastCalledWith({ block: "nearest", inline: "nearest" });
    await user.click(button("Next"));
    expect(scroll).toHaveBeenCalledTimes(2);
    // A closed panel has nothing to show.
    rerender(<Stepping frames={null} />);
    expect(scroll).toHaveBeenCalledTimes(2);
    scroll.mockRestore();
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
