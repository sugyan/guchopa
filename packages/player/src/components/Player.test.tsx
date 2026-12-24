import { fireEvent, render, screen, within } from "@testing-library/react";
import userEvent, { type UserEvent } from "@testing-library/user-event";
import { StrictMode } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { Hand } from "../engine/types.js";
import { letterSymbols } from "../symbols/letters.js";
import { fixtures, type Fixture } from "../testing/fixtures.js";
import { Player, type PlayerProps, type SolveResult } from "./Player.js";

const { easy4, easy6, threeHands6 } = fixtures;

function setup(fixture: Fixture = easy4, props: Partial<PlayerProps> = {}) {
  const user = userEvent.setup();
  const view = render(<Player puzzle={fixture.puzzle} solution={fixture.solution} {...props} />);
  return { user, ...view };
}

function cellAt(row: number, col: number, container: HTMLElement = document.body): HTMLElement {
  const name = new RegExp(`^Row ${row + 1}, column ${col + 1},`);
  return within(container).getByRole("gridcell", { name });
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

/**
 * Records what the page scrolls to from now on, and returns a function that
 * tells it since the last call: each element by its class.
 */
function scrolls(): () => string[] {
  const scroll = vi.spyOn(Element.prototype, "scrollIntoView").mockImplementation(() => undefined);
  return () => {
    for (const [options] of scroll.mock.calls) {
      expect(options).toEqual({ block: "nearest", inline: "nearest", behavior: "instant" });
    }
    const targets = scroll.mock.instances.map((element) =>
      element instanceof Element ? element.className : "",
    );
    scroll.mockClear();
    return targets;
  };
}

const KEYS: Record<Hand, string[]> = { 0: ["1", "r", "R"], 1: ["2", "p", "P"], 2: ["3", "s", "S"] };

/**
 * Solves a puzzle with the keyboard alone: walks the board in a snake, row by
 * row, and types the hand of every cell that is not given. Leaves out the
 * cells for which `skip` is true.
 */
async function solveByKeyboard(
  user: UserEvent,
  { puzzle, solution }: Fixture,
  skip: (row: number, col: number) => boolean = () => false,
) {
  const last = puzzle.size - 1;
  let typed = 0;
  for (let row = 0; row <= last; row++) {
    for (let step = 0; step <= last; step++) {
      const col = row % 2 === 0 ? step : last - step;
      const hand = solution[row]?.[col];
      if (hand !== undefined && puzzle.givens[row]?.[col] === null && !skip(row, col)) {
        // Alternate between the digit and the letters of the hand.
        await user.keyboard(KEYS[hand][typed++ % 3] ?? "");
      }
      if (step < last) await user.keyboard(row % 2 === 0 ? "{ArrowRight}" : "{ArrowLeft}");
    }
    if (row < last) await user.keyboard("{ArrowDown}");
  }
}

afterEach(() => {
  vi.restoreAllMocks();
});

describe("pointer input", () => {
  it("cycles an empty cell through the hands and back to empty", async () => {
    const { user } = setup();
    expect(content(0, 2)).toBe("empty");
    await user.click(cellAt(0, 2));
    expect(content(0, 2)).toBe("rock");
    await user.click(cellAt(0, 2));
    expect(content(0, 2)).toBe("paper");
    await user.click(cellAt(0, 2));
    expect(content(0, 2)).toBe("empty");
  });

  it("selects the tapped cell and gives it the focus", async () => {
    const { user } = setup();
    await user.click(cellAt(2, 1));
    expect(cellAt(2, 1)).toHaveAttribute("data-selected");
    expect(cellAt(2, 1)).toHaveAttribute("tabindex", "0");
    expect(cellAt(2, 1)).toHaveFocus();
    await user.click(cellAt(0, 3));
    expect(cellAt(2, 1)).not.toHaveAttribute("data-selected");
    expect(cellAt(0, 3)).toHaveAttribute("data-selected");
  });

  it("selects a given without changing it", async () => {
    const { user } = setup();
    await user.click(cellAt(1, 1));
    await user.click(cellAt(1, 1));
    expect(content(1, 1)).toBe("rock, given");
    expect(cellAt(1, 1)).toHaveAttribute("data-selected");
    expect(button("Undo")).toHaveAttribute("aria-disabled", "true");
  });
});

describe("keyboard input", () => {
  it("enters the grid at its first cell and moves with the arrow keys", async () => {
    const { user } = setup();
    await tabToBoard(user);
    expect(cellAt(0, 0)).toHaveFocus();
    expect(cellAt(0, 0)).toHaveAttribute("data-selected");
    await user.keyboard("{ArrowRight}{ArrowRight}{ArrowDown}");
    expect(cellAt(1, 2)).toHaveFocus();
    expect(cellAt(1, 2)).toHaveAttribute("data-selected");
    await user.keyboard("{ArrowLeft}{ArrowUp}{ArrowUp}{ArrowUp}");
    expect(cellAt(0, 1)).toHaveFocus();
    // The grid stays a single stop in the tab order.
    const stops = screen
      .getAllByRole("gridcell")
      .filter((cell) => cell.getAttribute("tabindex") === "0");
    expect(stops).toEqual([cellAt(0, 1)]);
  });

  it("places hands with digits and letters and empties with 0, Backspace and Delete", async () => {
    const { user } = setup();
    await tabToBoard(user);
    await user.keyboard("1");
    expect(content(0, 0)).toBe("rock");
    await user.keyboard("2");
    expect(content(0, 0)).toBe("paper");
    await user.keyboard("0");
    expect(content(0, 0)).toBe("empty");
    await user.keyboard("r");
    expect(content(0, 0)).toBe("rock");
    await user.keyboard("{Backspace}");
    expect(content(0, 0)).toBe("empty");
    await user.keyboard("P");
    expect(content(0, 0)).toBe("paper");
    await user.keyboard("{Delete}");
    expect(content(0, 0)).toBe("empty");
  });

  it("cycles with Space and Enter", async () => {
    const { user } = setup();
    await tabToBoard(user);
    await user.keyboard(" ");
    expect(content(0, 0)).toBe("rock");
    await user.keyboard("{Enter}");
    expect(content(0, 0)).toBe("paper");
    await user.keyboard(" ");
    expect(content(0, 0)).toBe("empty");
  });

  it("knows scissors only in the three-hand game", async () => {
    const two = setup();
    await tabToBoard(two.user);
    await two.user.keyboard("3s");
    expect(content(0, 0)).toBe("empty");
    two.unmount();

    const three = setup(threeHands6);
    await tabToBoard(three.user);
    await three.user.keyboard("3");
    expect(content(0, 0)).toBe("scissors");
    await three.user.keyboard("{ArrowRight}s");
    expect(content(0, 1)).toBe("scissors");
  });

  it("never changes a given", async () => {
    const { user } = setup();
    await user.click(cellAt(1, 1));
    await user.keyboard("2");
    await user.keyboard("0");
    await user.keyboard(" ");
    expect(content(1, 1)).toBe("rock, given");
  });

  it("undoes and redoes with the usual shortcuts", async () => {
    const { user } = setup();
    const entries = () => [content(0, 2), content(0, 3)];
    await tabToBoard(user);
    await user.keyboard("{ArrowRight}{ArrowRight}1{ArrowRight}2");
    expect(entries()).toEqual(["rock", "paper"]);
    await user.keyboard("{Control>}z{/Control}");
    expect(entries()).toEqual(["rock", "empty"]);
    await user.keyboard("{Meta>}z{/Meta}");
    expect(entries()).toEqual(["empty", "empty"]);
    await user.keyboard("{Control>}{Shift>}z{/Shift}{/Control}");
    expect(entries()).toEqual(["rock", "empty"]);
    await user.keyboard("{Control>}y{/Control}");
    expect(entries()).toEqual(["rock", "paper"]);
    await user.keyboard("{Control>}z{/Control}");
    await user.keyboard("{Meta>}{Shift>}Z{/Shift}{/Meta}");
    expect(entries()).toEqual(["rock", "paper"]);
  });

  it("removes the selection with Escape and continues from the focused cell", async () => {
    const { user } = setup();
    await tabToBoard(user);
    await user.keyboard("{ArrowDown}{ArrowDown}");
    await user.keyboard("{Escape}");
    expect(cellAt(2, 0)).not.toHaveAttribute("data-selected");
    expect(cellAt(2, 0)).toHaveFocus();
    await user.keyboard("{ArrowRight}");
    expect(cellAt(2, 1)).toHaveAttribute("data-selected");
    expect(cellAt(2, 1)).toHaveFocus();
    await user.keyboard("{Escape}");
    await user.keyboard("1");
    expect(content(2, 1)).toBe("rock");
    expect(cellAt(2, 1)).toHaveAttribute("data-selected");
  });

  it("leaves Escape alone when nothing is selected", async () => {
    const onKeyDown = vi.fn<(event: React.KeyboardEvent) => void>();
    const user = userEvent.setup();
    render(
      <div onKeyDown={onKeyDown}>
        <Player puzzle={easy4.puzzle} solution={easy4.solution} />
      </div>,
    );
    await tabToBoard(user);
    await user.keyboard("{Escape}");
    expect(onKeyDown.mock.lastCall?.[0].defaultPrevented).toBe(true);
    await user.keyboard("{Escape}");
    expect(onKeyDown.mock.lastCall?.[0].defaultPrevented).toBe(false);
  });

  it("works on the selected cell while a button has the focus", async () => {
    const { user } = setup();
    await user.click(cellAt(0, 2));
    expect(content(0, 2)).toBe("rock");
    button("Check").focus();
    await user.keyboard("2");
    expect(content(0, 2)).toBe("paper");
    expect(cellAt(0, 2)).toHaveFocus();
  });

  it("leaves Space and Enter to a focused button", async () => {
    const { user } = setup();
    await user.click(cellAt(0, 2));
    button("Check").focus();
    await user.keyboard(" ");
    await user.keyboard("{Enter}");
    expect(content(0, 2)).toBe("rock, incorrect");
    expect(button("Check")).toHaveFocus();
  });

  it("only listens inside the player that has the focus", async () => {
    const user = userEvent.setup();
    render(
      <>
        <div data-testid="first">
          <Player puzzle={easy4.puzzle} solution={easy4.solution} />
        </div>
        <div data-testid="second">
          <Player puzzle={easy4.puzzle} solution={easy4.solution} />
        </div>
      </>,
    );
    const first = screen.getByTestId("first");
    const second = screen.getByTestId("second");
    await user.click(cellAt(2, 2, second));
    await user.keyboard("{ArrowRight}2");
    expect(cellAt(2, 3, second)).toHaveAccessibleName(/, paper;/);
    expect(cellAt(2, 2, second)).toHaveAccessibleName(/, rock$/);
    expect(within(first).queryAllByRole("gridcell", { name: /, (rock|paper)($|;)/ })).toEqual([]);
    expect(within(first).queryAllByRole("gridcell", { name: /, given/ })).toHaveLength(2);
  });

  it("answers the keys in a dialog of the host, and leaves its own dialogs alone there", async () => {
    const user = userEvent.setup();
    render(
      <dialog open aria-label="Host">
        <Player puzzle={easy4.puzzle} solution={easy4.solution} />
      </dialog>,
    );
    await user.click(cellAt(0, 2));
    await user.keyboard("2");
    expect(content(0, 2)).toBe("paper");
    await user.keyboard("{Control>}z{/Control}");
    expect(content(0, 2)).toBe("rock");
    await user.keyboard("{ArrowDown}");
    expect(cellAt(1, 2)).toHaveFocus();
    // The question before a reset lies in a dialog of the player.
    await user.click(button("Reset"));
    await user.keyboard("2{ArrowDown}");
    await user.click(button("Cancel"));
    expect(content(1, 2)).toBe("empty");
    expect(cellAt(1, 2)).toHaveAttribute("data-selected");
  });

  it("ignores keys outside the player", async () => {
    const user = userEvent.setup();
    render(
      <>
        <Player puzzle={easy4.puzzle} solution={easy4.solution} />
        <button>outside</button>
      </>,
    );
    await user.click(cellAt(0, 0));
    button("outside").focus();
    await user.keyboard("2");
    expect(content(0, 0)).toBe("rock");
  });
});

describe("solving", () => {
  it("plays a whole puzzle with the keyboard", async () => {
    const onSolved = vi.fn<(result: SolveResult) => void>();
    const { user, container } = setup(easy4, { onSolved });
    const board = container.querySelector(".guchopa-board");
    await tabToBoard(user);
    // Everything but the last cell first: the puzzle is not solved yet.
    await solveByKeyboard(user, easy4, (row, col) => row === 3 && col === 1);
    expect(screen.queryByText("Solved!")).toBeNull();
    expect(board).not.toHaveAttribute("data-solved");
    expect(onSolved).not.toHaveBeenCalled();

    await user.click(cellAt(3, 1));
    await user.keyboard("p");
    expect(screen.getByText("Solved!")).toBeInTheDocument();
    expect(screen.getByText("Without any checks or hints.")).toBeInTheDocument();
    expect(board).toHaveAttribute("data-solved");
    expect(screen.getByRole("status")).toHaveTextContent("Puzzle solved.");
    // The banner stands under the controls, so that it moves none of them.
    const banner = screen.getByText("Solved!");
    for (const name of ["Undo", "Reset", "Check"]) {
      const control = screen.getByRole("button", { name });
      expect(control.compareDocumentPosition(banner) & Node.DOCUMENT_POSITION_FOLLOWING).not.toBe(
        0,
      );
    }
    expect(onSolved.mock.calls).toEqual([[{ assists: { checks: 0, hints: 0 } }]]);
    for (let row = 0; row < 4; row++) {
      for (let col = 0; col < 4; col++) {
        const hand = easy4.solution[row]?.[col] === 0 ? "rock" : "paper";
        expect(content(row, col).split(", ")[0]).toBe(hand);
      }
    }
  });

  it("scrolls to the banner when the board becomes solved, and not when it was solved before", async () => {
    const scrolled = scrolls();
    const { user } = setup();
    await user.click(cellAt(0, 0));
    await solveByKeyboard(user, easy4);
    expect(scrolled()).toEqual(["guchopa-outcome"]);
    expect(screen.getByText("Solved!").closest(".guchopa-outcome")).not.toBeNull();
    await user.click(button("Undo"));
    expect(scrolled()).toEqual([]);
    await user.click(button("Redo"));
    expect(scrolled()).toEqual(["guchopa-outcome"]);

    // A puzzle that leaves nothing to do is no end of a game.
    const { puzzle, solution } = easy4;
    render(<Player puzzle={{ ...puzzle, givens: solution }} solution={solution} />);
    expect(screen.getAllByText("Solved!")).toHaveLength(2);
    expect(scrolled()).toEqual([]);
  });

  it("solves a 6x6 puzzle from the keyboard in strict mode", async () => {
    const onSolved = vi.fn<(result: SolveResult) => void>();
    const user = userEvent.setup();
    render(
      <StrictMode>
        <Player puzzle={easy6.puzzle} solution={easy6.solution} onSolved={onSolved} />
      </StrictMode>,
    );
    await tabToBoard(user);
    await solveByKeyboard(user, easy6);
    expect(screen.getByText("Solved!")).toBeInTheDocument();
    expect(onSolved).toHaveBeenCalledTimes(1);
  });

  it("solves the three-hand puzzle from the keyboard", async () => {
    const { user } = setup(threeHands6);
    await tabToBoard(user);
    await solveByKeyboard(user, threeHands6);
    expect(screen.getByText("Solved!")).toBeInTheDocument();
  });

  it("ignores edits on a solved board until a move is undone", async () => {
    const onSolved = vi.fn<(result: SolveResult) => void>();
    const { user } = setup(easy4, { onSolved });
    await tabToBoard(user);
    await solveByKeyboard(user, easy4);
    expect(onSolved).toHaveBeenCalledTimes(1);

    await user.click(cellAt(0, 0));
    await user.keyboard("2");
    await user.keyboard("0");
    expect(content(0, 0)).toBe("rock");
    expect(button("Check")).toHaveAttribute("aria-disabled", "true");
    expect(button("Redo")).toHaveAttribute("aria-disabled", "true");

    await user.click(button("Undo"));
    expect(screen.queryByText("Solved!")).toBeNull();
    expect(screen.getByRole("status")).toBeEmptyDOMElement();
    await user.click(button("Redo"));
    expect(screen.getByText("Solved!")).toBeInTheDocument();
    expect(onSolved).toHaveBeenCalledTimes(2);
  });

  it("counts the checks that were used", async () => {
    const onSolved = vi.fn<(result: SolveResult) => void>();
    const { user } = setup(easy4, { onSolved });
    await user.click(button("Check"));
    await user.click(button("Check"));
    await user.click(cellAt(0, 0));
    await solveByKeyboard(user, easy4);
    expect(screen.getByText("With 2 checks.")).toBeInTheDocument();
    expect(onSolved.mock.calls).toEqual([[{ assists: { checks: 2, hints: 0 } }]]);
  });

  it("offers a new puzzle above the board and in the banner", async () => {
    const onNewPuzzle = vi.fn<() => void>();
    const { user } = setup(easy4, { onNewPuzzle });
    await user.click(button("New puzzle"));
    expect(onNewPuzzle).toHaveBeenCalledTimes(1);

    await user.click(cellAt(0, 0));
    await solveByKeyboard(user, easy4);
    const offers = screen.getAllByRole("button", { name: "New puzzle" });
    expect(offers).toHaveLength(2);
    expect(offers[1]?.closest(".guchopa-banner")).not.toBeNull();
    await user.click(offers[1] ?? document.body);
    expect(onNewPuzzle).toHaveBeenCalledTimes(2);
  });

  it("asks before it leaves a game in progress for a new puzzle", async () => {
    const onNewPuzzle = vi.fn<() => void>();
    const { user } = setup(easy4, { onNewPuzzle });
    await user.click(cellAt(0, 2));
    await user.click(button("New puzzle"));
    const dialog = screen.getByRole("dialog", { name: "Leave this puzzle?" });
    expect(dialog).toHaveAccessibleDescription("Your entries will be lost.");
    expect(within(dialog).getByRole("button", { name: "Cancel" })).toHaveFocus();
    expect(onNewPuzzle).not.toHaveBeenCalled();

    await user.click(within(dialog).getByRole("button", { name: "Cancel" }));
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(onNewPuzzle).not.toHaveBeenCalled();
    expect(content(0, 2)).toBe("rock");

    await user.click(button("New puzzle"));
    await user.click(
      within(screen.getByRole("dialog")).getByRole("button", { name: "New puzzle" }),
    );
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(onNewPuzzle).toHaveBeenCalledTimes(1);
  });

  it("leaves without a question once the entries are gone or the board is solved", async () => {
    const onNewPuzzle = vi.fn<() => void>();
    const { user } = setup(easy4, { onNewPuzzle });
    await user.click(cellAt(0, 2));
    await user.click(button("Undo"));
    await user.click(button("New puzzle"));
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(onNewPuzzle).toHaveBeenCalledTimes(1);

    await user.click(cellAt(0, 0));
    await solveByKeyboard(user, easy4);
    const [above] = screen.getAllByRole("button", { name: "New puzzle" });
    await user.click(above ?? document.body);
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(onNewPuzzle).toHaveBeenCalledTimes(2);
  });

  it("starts a new game when it is given another puzzle", async () => {
    const { user, rerender } = setup(easy4);
    await user.click(cellAt(0, 0));
    expect(content(0, 0)).toBe("rock");

    rerender(<Player puzzle={easy6.puzzle} solution={easy6.solution} />);
    expect(screen.getAllByRole("gridcell")).toHaveLength(36);
    expect(button("Undo")).toHaveAttribute("aria-disabled", "true");

    await user.click(cellAt(0, 0));
    rerender(<Player puzzle={easy6.puzzle} solution={easy6.solution} className="again" />);
    expect(content(0, 0)).toBe("rock");
  });

  it("refuses a solution that does not belong to the puzzle", () => {
    const logged = vi.spyOn(console, "error").mockImplementation(() => undefined);
    expect(() => render(<Player puzzle={easy4.puzzle} solution={easy6.solution} />)).toThrow(
      /guchopa: /,
    );
    logged.mockRestore();
  });
});

describe("the completion banner", () => {
  /** What the player does for each value when the board becomes solved. */
  const endings = [
    { name: "left out", value: undefined, banner: true, scrolls: true },
    { name: "scroll", value: "scroll", banner: true, scrolls: true },
    { name: "show", value: "show", banner: true, scrolls: false },
    { name: "none", value: "none", banner: false, scrolls: false },
  ] as const;

  /** The property as a host passes it: one without a wish does not name it. */
  function wish(value: PlayerProps["completionBanner"]): Partial<PlayerProps> {
    return value === undefined ? {} : { completionBanner: value };
  }

  function banners(): number {
    return document.querySelectorAll(".guchopa-banner").length;
  }

  /** A puzzle with every cell given but the last one. */
  function lastCellOf(fixture: Fixture): Fixture {
    const last = fixture.puzzle.size - 1;
    const givens = fixture.solution.map((hands, row) =>
      hands.map((hand, col) => (row === last && col === last ? null : hand)),
    );
    return { ...fixture, puzzle: { ...fixture.puzzle, givens } };
  }

  /**
   * Solves a puzzle but for the last open cell of its last row, moves the
   * selection there and returns the key that is left to press.
   */
  async function solveUpToLastEntry(user: UserEvent, fixture: Fixture): Promise<string> {
    const { puzzle, solution } = fixture;
    const row = puzzle.size - 1;
    const col = puzzle.givens[row]?.lastIndexOf(null) ?? -1;
    const hand = solution[row]?.[col];
    if (hand === undefined) throw new Error("the last row has no open cell");
    await user.click(cellAt(0, 0));
    await solveByKeyboard(user, fixture, (r, c) => r === row && c === col);
    // The walk through the rows, of which there is an even number, ends in the first column.
    await user.keyboard("{ArrowRight}".repeat(col));
    return KEYS[hand][0] ?? "";
  }

  describe.each([
    { game: "two hands", fixture: easy4 },
    { game: "three hands", fixture: threeHands6 },
  ])("with $game", ({ fixture }) => {
    it.each(endings)(
      "does as much as the host asks for, and the rest of the end stays: $name",
      async ({ value, banner, scrolls: moves }) => {
        const scrolled = scrolls();
        const onSolved = vi.fn<(result: SolveResult) => void>();
        const { user, container } = setup(fixture, { onSolved, ...wish(value) });
        const board = container.querySelector(".guchopa-board");
        const outcome = container.querySelector(".guchopa-outcome");
        await user.click(button("Check"));
        const lastKey = await solveUpToLastEntry(user, fixture);
        expect(outcome?.textContent).toBe("");
        expect(board).not.toHaveAttribute("data-solved");
        expect(onSolved).not.toHaveBeenCalled();
        scrolled();

        await user.keyboard(lastKey);
        expect(scrolled()).toEqual(moves ? ["guchopa-outcome"] : []);
        expect(banners()).toBe(banner ? 1 : 0);
        expect(outcome?.textContent).toBe(
          banner ? "Solved!With 1 check.Puzzle solved." : "Puzzle solved.",
        );
        // The rest is the same for every value.
        expect(board).toHaveAttribute("data-solved");
        expect(screen.getByRole("status")).toHaveTextContent(/^Puzzle solved\.$/);
        expect(button("Check")).toHaveAttribute("aria-disabled", "true");
        expect(onSolved.mock.calls).toEqual([[{ assists: { checks: 1, hints: 0 } }]]);
      },
    );
  });

  it.each(endings)(
    "is announced to assistive technology alone, by a line that keeps its room without it: $name",
    async ({ value, banner }) => {
      const { user } = setup(lastCellOf(easy4), wish(value));
      const status = screen.getByRole("status");
      expect(status).toHaveClass("guchopa-status", { exact: true });
      await user.click(cellAt(3, 3));
      expect(screen.getByRole("status")).toBe(status);
      if (banner) {
        // The banner has the room, and the line is hidden as a whole.
        expect(status).toHaveClass("guchopa-status guchopa-visually-hidden", { exact: true });
        expect(status.innerHTML).toBe("Puzzle solved.");
      } else {
        expect(status).toHaveClass("guchopa-status", { exact: true });
        expect(status.innerHTML).toBe(
          '<span class="guchopa-visually-hidden">Puzzle solved.</span>',
        );
      }
      await user.click(button("Undo"));
      expect(status).toHaveClass("guchopa-status", { exact: true });
      expect(status).toBeEmptyDOMElement();
    },
  );

  describe.each(endings)("has nothing to do with the hop of the hands: $name", (ending) => {
    it.each([
      { name: "left out", props: {}, hops: true },
      { name: "true", props: { celebrate: true }, hops: true },
      { name: "false", props: { celebrate: false }, hops: false },
    ])("celebrate $name", async ({ props, hops }) => {
      const scrolled = scrolls();
      const { user, container } = setup(lastCellOf(easy4), { ...wish(ending.value), ...props });
      await user.click(cellAt(3, 3));
      const board = container.querySelector(".guchopa-board");
      expect(board).toHaveAttribute("data-solved");
      expect(board?.hasAttribute("data-celebrating")).toBe(hops);
      expect(banners()).toBe(ending.banner ? 1 : 0);
      expect(scrolled()).toEqual(ending.scrolls ? ["guchopa-outcome"] : []);
    });
  });

  it.each(endings)(
    "lets the browser scroll to the cell of the last entry only where the page may move: $name",
    async ({ value, scrolls: follows }) => {
      const { user } = setup(easy4, value === undefined ? {} : { completionBanner: value });
      await tabToBoard(user);
      // Everything but the cell in row 4, column 2, which is then selected.
      await solveByKeyboard(user, easy4, (row, col) => row === 3 && col === 1);
      await user.keyboard("{ArrowRight}");
      const last = cellAt(3, 1);
      expect(last).toHaveFocus();
      const focus = vi.spyOn(HTMLElement.prototype, "focus");
      /** How the cell got the focus the last time: with a scroll to it or without. */
      const broughtIntoView = () => {
        const [options] = focus.mock.calls[focus.mock.instances.lastIndexOf(last)] ?? [];
        return options?.preventScroll !== true;
      };

      // A press of a button takes the focus from the board, and a key still fills the cell. In
      // the middle of a game the page follows the focus to it for every value.
      await user.click(button("Check"));
      expect(button("Check")).toHaveFocus();
      await user.keyboard("r");
      expect(content(3, 1)).toContain("rock");
      expect(screen.queryByText("Solved!")).toBeNull();
      expect(last).toHaveFocus();
      expect(broughtIntoView()).toBe(true);

      // The entry that solves the board moves the page only where the banner does.
      await user.click(button("Check"));
      expect(button("Check")).toHaveFocus();
      await user.keyboard("p");
      expect(screen.getByRole("status")).toHaveTextContent("Puzzle solved.");
      expect(last).toHaveFocus();
      expect(broughtIntoView()).toBe(follows);
    },
  );

  it("keeps its own button for a new puzzle where it is only not scrolled to", async () => {
    const onNewPuzzle = vi.fn<() => void>();
    const { user } = setup(easy4, { onNewPuzzle, completionBanner: "show" });
    await user.click(cellAt(0, 0));
    await solveByKeyboard(user, easy4);
    const offers = screen.getAllByRole("button", { name: "New puzzle" });
    expect(offers.map((offer) => offer.closest(".guchopa-banner") !== null)).toEqual([false, true]);
    await user.click(offers[1] ?? document.body);
    expect(onNewPuzzle).toHaveBeenCalledTimes(1);
  });

  it("takes only its own button for a new puzzle along when it is left out", async () => {
    const onNewPuzzle = vi.fn<() => void>();
    const { user } = setup(easy4, { onNewPuzzle, completionBanner: "none" });
    await user.click(cellAt(0, 0));
    await solveByKeyboard(user, easy4);
    // There is exactly one, and it leaves a solved board without a question.
    const offer = button("New puzzle");
    expect(offer.closest(".guchopa-header")).not.toBeNull();
    await user.click(offer);
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(onNewPuzzle).toHaveBeenCalledTimes(1);
  });

  it.each([
    { value: "show", banner: 1 },
    { value: "none", banner: 0 },
  ] as const)(
    "does the same when the board becomes solved again after an undo: $value",
    async ({ value, banner }) => {
      const scrolled = scrolls();
      const onSolved = vi.fn<(result: SolveResult) => void>();
      const { user, container } = setup(easy4, { onSolved, completionBanner: value });
      const board = container.querySelector(".guchopa-board");
      await user.click(cellAt(0, 0));
      await solveByKeyboard(user, easy4);
      // A solved board takes no entries, whatever the page shows of the end.
      await user.click(cellAt(0, 0));
      await user.keyboard("2");
      await user.keyboard("0");
      expect(content(0, 0)).toBe("rock");

      await user.click(button("Undo"));
      expect(board).not.toHaveAttribute("data-solved");
      expect(banners()).toBe(0);
      expect(screen.getByRole("status")).toBeEmptyDOMElement();
      expect(onSolved).toHaveBeenCalledTimes(1);
      await user.click(button("Redo"));
      expect(board).toHaveAttribute("data-solved");
      expect(banners()).toBe(banner);
      expect(screen.getByRole("status")).toHaveTextContent("Puzzle solved.");
      expect(onSolved).toHaveBeenCalledTimes(2);
      expect(scrolled()).toEqual([]);
    },
  );

  it.each(["show", "none"] as const)(
    "leaves the scroll to the answer of a check as it is: %s",
    async (completionBanner) => {
      const scrolled = scrolls();
      const { user } = setup(easy4, { completionBanner });
      const check = async () => {
        await user.click(button("Check"));
        const status = screen.getByRole("status");
        expect(status).toHaveTextContent("No mistakes so far.");
        expect(status).not.toHaveClass("guchopa-visually-hidden");
        expect(scrolled()).toEqual(["guchopa-outcome", "guchopa-button"]);
      };
      await check();
      await user.click(cellAt(0, 0));
      await solveByKeyboard(user, easy4);
      await user.click(button("Undo"));
      expect(scrolled()).toEqual([]);
      // The board was solved in between, and is not any more.
      await check();
    },
  );

  it.each(endings)(
    "is scrolled to for the last cell that was revealed only where the host leaves it: $name",
    async ({ value, banner, scrolls: moves }) => {
      const scrolled = scrolls();
      const { user, container } = setup(lastCellOf(easy4), {
        engine: { hint: () => Promise.resolve({ kind: "stuck" }) },
        ...wish(value),
      });
      await user.click(button("Hint"));
      const reveal = await screen.findByRole("button", { name: "Reveal the cell" });
      scrolled();
      await user.click(reveal);
      expect(container.querySelector(".guchopa-board")).toHaveAttribute("data-solved");
      expect(banners()).toBe(banner ? 1 : 0);
      // The focus goes back to the button that asked for the hint. Then the end of the game and the
      // line about the cell, which the solved board does not show, both ask for the place of the
      // banner, the line no further than the focus stays in view.
      expect(button("Hint")).toHaveFocus();
      expect(scrolled()).toEqual(
        moves ? ["guchopa-button", "guchopa-outcome", "guchopa-outcome", "guchopa-button"] : [],
      );
    },
  );

  it.each(endings)(
    "is scrolled to for a key that still says something only where the host leaves it: $name",
    async ({ value, scrolls: moves }) => {
      const { user, container } = setup(lastCellOf(threeHands6), wish(value));
      await user.click(cellAt(5, 5));
      await user.keyboard(KEYS[threeHands6.solution[5]?.[5] ?? 0][0] ?? "");
      expect(container.querySelector(".guchopa-board")).toHaveAttribute("data-solved");
      const scrolled = scrolls();
      // The notes can be switched on a solved board, and the line that says so is not on show.
      await user.keyboard("n");
      expect(screen.getByRole("switch", { name: "Notes" })).toBeChecked();
      expect(scrolled()).toEqual(moves ? ["guchopa-outcome", "guchopa-cell"] : []);
    },
  );
});

describe("undo, redo and reset", () => {
  it("enables its buttons only when there is something to do", async () => {
    const { user } = setup();
    for (const name of ["Undo", "Redo", "Reset"]) {
      expect(button(name)).toHaveAttribute("aria-disabled", "true");
    }
    await user.click(cellAt(0, 0));
    expect(button("Undo")).not.toHaveAttribute("aria-disabled");
    expect(button("Reset")).not.toHaveAttribute("aria-disabled");
    expect(button("Redo")).toHaveAttribute("aria-disabled", "true");
    await user.click(button("Undo"));
    expect(content(0, 0)).toBe("empty");
    expect(button("Undo")).toHaveAttribute("aria-disabled", "true");
    expect(button("Redo")).not.toHaveAttribute("aria-disabled");
    // The button that ran out keeps the focus.
    expect(button("Undo")).toHaveFocus();
    await user.click(button("Redo"));
    expect(content(0, 0)).toBe("rock");
  });

  it("takes back quick taps on one cell in a single step", async () => {
    const { user } = setup();
    await user.click(cellAt(0, 0));
    await user.click(cellAt(0, 0));
    expect(content(0, 0)).toBe("paper");
    await user.click(cellAt(0, 3));
    await user.click(button("Undo"));
    expect([content(0, 0), content(0, 3)]).toEqual(["paper", "empty"]);
    await user.click(button("Undo"));
    expect(content(0, 0)).toBe("empty");
    expect(button("Undo")).toHaveAttribute("aria-disabled", "true");
  });

  it("asks before it resets, and keeps the board when the answer is no", async () => {
    const { user } = setup();
    await user.click(cellAt(0, 0));
    await user.click(button("Reset"));
    const dialog = screen.getByRole("dialog", { name: "Reset the puzzle?" });
    expect(dialog).toHaveAccessibleDescription(
      "All your entries will be removed. This cannot be undone.",
    );
    await user.click(within(dialog).getByRole("button", { name: "Cancel" }));
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(content(0, 0)).toBe("rock");
  });

  it("removes every entry and the history when the reset is confirmed", async () => {
    const { user } = setup();
    await user.click(cellAt(0, 0));
    await user.click(cellAt(2, 2));
    await user.click(button("Undo"));
    await user.click(button("Reset"));
    const dialog = screen.getByRole("dialog");
    await user.click(within(dialog).getByRole("button", { name: "Reset" }));
    expect(screen.queryByRole("dialog")).toBeNull();
    expect([content(0, 0), content(2, 2)]).toEqual(["empty", "empty"]);
    expect(content(1, 1)).toBe("rock, given");
    for (const name of ["Undo", "Redo", "Reset"]) {
      expect(button(name)).toHaveAttribute("aria-disabled", "true");
    }
  });

  it("keeps keys typed in the dialog away from the board", async () => {
    const { user } = setup();
    await user.click(cellAt(0, 0));
    await user.click(button("Reset"));
    await user.keyboard("2");
    await user.keyboard("{ArrowRight}");
    await user.keyboard("{Control>}z{/Control}");
    await user.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Cancel" }));
    expect(content(0, 0)).toBe("rock");
    expect(cellAt(0, 0)).toHaveAttribute("data-selected");
  });
});

describe("feedback", () => {
  it("marks rule violations while the board is filled", async () => {
    const { user, container } = setup();
    // Three rocks in the second column, around the given.
    await user.click(cellAt(0, 1));
    expect(container.querySelectorAll("[data-conflict]")).toHaveLength(0);
    await user.click(cellAt(2, 1));
    const marked = screen
      .getAllByRole("gridcell")
      .filter((cell) => cell.hasAttribute("data-conflict"));
    expect(marked).toEqual([cellAt(0, 1), cellAt(1, 1), cellAt(2, 1)]);
    expect(content(0, 1)).toBe("rock, breaks a rule");
    expect(content(1, 1)).toBe("rock, given, breaks a rule");
    expect(cellAt(0, 1)).toHaveAttribute("aria-invalid", "true");

    // Paper instead of the third rock: the triple is gone.
    await user.click(cellAt(2, 1));
    expect(container.querySelectorAll("[data-conflict]")).toHaveLength(0);
    expect(cellAt(0, 1)).not.toHaveAttribute("aria-invalid");
  });

  it("marks a broken sign together with its two cells", async () => {
    const { user, container } = setup();
    // The first two cells are joined by "=".
    await user.click(cellAt(0, 0));
    await user.click(cellAt(0, 1));
    expect(container.querySelectorAll(".guchopa-sign[data-broken]")).toHaveLength(0);
    await user.click(cellAt(0, 1));
    const broken = container.querySelectorAll(".guchopa-sign[data-broken]");
    expect(broken).toHaveLength(1);
    expect(broken[0]).toHaveAttribute("data-sign", "same");
    expect(cellAt(0, 0)).toHaveAttribute("data-conflict");
    expect(cellAt(0, 1)).toHaveAttribute("data-conflict");
  });

  it("marks every cell of a hand that exceeds its quota", async () => {
    const { user } = setup();
    // Rock, rock, paper, rock, rock is impossible in four cells: use the first row R R . R.
    await user.click(cellAt(0, 0));
    await user.click(cellAt(0, 1));
    await user.click(cellAt(0, 3));
    const marked = [0, 1, 2, 3].filter((col) => cellAt(0, col).hasAttribute("data-conflict"));
    expect(marked).toEqual([0, 1, 3]);
  });

  it("flags wrong entries on a check until they are edited", async () => {
    const { user } = setup();
    await user.click(cellAt(0, 0)); // rock: right
    await user.click(cellAt(0, 2)); // rock: wrong
    await user.click(cellAt(3, 3)); // rock: right
    await user.click(cellAt(2, 0)); // rock ...
    await user.click(cellAt(2, 0)); // ... then paper: wrong
    await user.click(button("Check"));

    expect(screen.getByRole("status")).toHaveTextContent("2 entries are incorrect.");
    expect(content(0, 2)).toBe("rock, incorrect");
    expect(content(2, 0)).toBe("paper, incorrect");
    expect(cellAt(0, 2)).toHaveAttribute("aria-invalid", "true");
    expect(cellAt(0, 2).querySelector(".guchopa-cell-flag")).not.toBeNull();
    expect(content(0, 0)).toBe("rock");
    expect(cellAt(0, 0)).not.toHaveAttribute("aria-invalid");

    // Editing one of them removes its flag and the stale result.
    await user.click(cellAt(0, 2));
    expect(content(0, 2)).toBe("paper");
    expect(cellAt(0, 2)).not.toHaveAttribute("aria-invalid");
    expect(content(2, 0)).toBe("paper, incorrect");
    expect(screen.getByRole("status")).toBeEmptyDOMElement();

    await user.click(button("Check"));
    expect(screen.getByRole("status")).toHaveTextContent("1 entry is incorrect.");
  });

  it("says so when a check finds nothing, each time", async () => {
    const { user } = setup();
    await user.click(cellAt(0, 0));
    await user.click(button("Check"));
    const status = screen.getByRole("status");
    expect(status).toHaveTextContent("No mistakes so far.");
    const first = status.firstElementChild;
    await user.click(button("Check"));
    expect(status).toHaveTextContent("No mistakes so far.");
    // A new element, so that assistive technology announces the result again.
    expect(status.firstElementChild).not.toBe(first);
  });

  it("scrolls to what it says each time, and no further than what has the focus", async () => {
    const scrolled = scrolls();
    const { user } = setup();
    await user.click(cellAt(0, 0));
    expect(scrolled()).toEqual([]);
    for (let press = 0; press < 2; press += 1) {
      await user.click(button("Check"));
      expect(button("Check")).toHaveFocus();
      expect(scrolled()).toEqual(["guchopa-outcome", "guchopa-button"]);
    }
    expect(screen.getByRole("status").closest(".guchopa-outcome")).not.toBeNull();
    // Nothing is said any more, and nothing scrolls.
    await user.click(cellAt(2, 2));
    expect(scrolled()).toEqual([]);

    // Something else on the page has the focus, or nothing at all.
    cellAt(2, 2).blur();
    fireEvent.click(button("Check"));
    expect(screen.getByRole("status")).not.toBeEmptyDOMElement();
    expect(scrolled()).toEqual(["guchopa-outcome"]);
  });

  it("drops the result of a check when the board changes", async () => {
    const { user } = setup();
    await user.click(cellAt(0, 0));
    await user.click(button("Check"));
    expect(screen.getByRole("status")).toHaveTextContent("No mistakes so far.");
    await user.click(cellAt(2, 2));
    expect(screen.getByRole("status")).toBeEmptyDOMElement();
    await user.click(button("Check"));
    await user.click(button("Undo"));
    expect(screen.getByRole("status")).toBeEmptyDOMElement();
  });

  it("holds violations back until a check when asked to", async () => {
    const { user, container } = setup(easy4, { ruleFeedback: "check" });
    await user.click(cellAt(0, 1));
    await user.click(cellAt(2, 1));
    expect(container.querySelectorAll("[data-conflict]")).toHaveLength(0);
    expect(content(0, 1)).toBe("rock");

    await user.click(button("Check"));
    // The rock in row 3 is the wrong entry; the triple it completes is shown.
    expect(content(2, 1)).toBe("rock, incorrect, breaks a rule");
    expect(content(0, 1)).toBe("rock, breaks a rule");
    expect(container.querySelectorAll("[data-conflict]")).toHaveLength(3);

    // A violation without a flagged entry stays hidden: break the "=" sign of row 1.
    await user.click(cellAt(2, 1));
    expect(container.querySelectorAll("[data-conflict]")).toHaveLength(0);
    await user.click(cellAt(0, 0));
    await user.click(cellAt(0, 0));
    expect(content(0, 0)).toBe("paper");
    expect(container.querySelectorAll("[data-conflict]")).toHaveLength(0);
    expect(container.querySelectorAll(".guchopa-sign[data-broken]")).toHaveLength(0);
  });
});

describe("the rules of the game", () => {
  it("open from the button with the question mark and close again", async () => {
    const { user } = setup();
    expect(screen.queryByRole("dialog")).toBeNull();
    await user.click(button("How to play"));
    const dialog = screen.getByRole<HTMLDialogElement>("dialog", { name: "How to play" });
    expect(dialog.open).toBe(true);
    expect(dialog).toHaveTextContent("Fill every cell with rock or paper.");

    await user.click(within(dialog).getByRole("button", { name: "Got it" }));
    expect(screen.queryByRole("dialog")).toBeNull();
    // The game is as it was.
    expect(screen.getAllByRole("gridcell")).toHaveLength(16);
  });

  it("leave the board alone while they are open", async () => {
    const { user } = setup();
    await user.click(cellAt(0, 2));
    expect(content(0, 2)).toBe("rock");
    await user.click(button("How to play"));
    // Keys inside the dialog are not moves.
    await user.keyboard("2");
    await user.keyboard("{Backspace}");
    screen.getByRole<HTMLDialogElement>("dialog").close();
    expect(content(0, 2)).toBe("rock");
  });

  it("mention hints and live marks only when the player has them", async () => {
    const { user, unmount } = setup(easy4, { ruleFeedback: "check" });
    await user.click(button("How to play"));
    let text = screen.getByRole("dialog").textContent;
    expect(text).toContain("Check marks every entry");
    expect(text).not.toContain("Hint explains");
    expect(text).not.toContain("are marked while you play");
    unmount();

    const engine = { hint: () => Promise.resolve({ kind: "stuck" } as const) };
    const second = setup(easy4, { engine });
    await second.user.click(button("How to play"));
    text = screen.getByRole("dialog").textContent;
    expect(text).toContain("Hint explains");
    expect(text).toContain("are marked while you play");
  });

  it("can be left out", () => {
    setup(easy4, { howToPlay: false, difficulty: "easy" });
    expect(screen.queryByRole("button", { name: "How to play" })).toBeNull();
  });

  it("are those of the game that is played", async () => {
    const { user } = setup(threeHands6);
    await user.click(button("How to play"));
    expect(screen.getByRole("dialog")).toHaveTextContent(
      "Fill every cell with rock, paper or scissors.",
    );
  });

  it("use the symbols and the messages of the player", async () => {
    const { user } = setup(easy4, { symbols: letterSymbols });
    await user.click(button("How to play"));
    const [rock, paper] = letterSymbols.hands;
    expect(screen.getByRole("dialog")).toHaveTextContent(
      `Fill every cell with ${rock.label} or ${paper.label}.`,
    );
  });
});

describe("presentation", () => {
  it("shows the difficulty when it is given one", () => {
    const { container, unmount } = setup(easy4, { difficulty: "hard" });
    const badge = container.querySelector(".guchopa-badge");
    expect(badge).toHaveTextContent("Hard");
    expect(badge).toHaveTextContent("Difficulty: Hard");
    unmount();
    const plain = setup();
    expect(plain.container.querySelector(".guchopa-badge")).toBeNull();
  });

  it("has no header when there is nothing to put into it", () => {
    const { container } = setup(easy4, { howToPlay: false });
    expect(container.querySelector(".guchopa-header")).toBeNull();
  });

  it("explains the keyboard to assistive technology", () => {
    setup();
    expect(screen.getByRole("grid")).toHaveAccessibleDescription(
      "Use the arrow keys to move between cells. Press 1 for rock, 2 for paper, or 0 to empty the cell.",
    );
  });

  it("shows no hint button without an engine to ask", () => {
    setup();
    expect(screen.queryByRole("button", { name: "Hint" })).toBeNull();
  });

  it("is the themed root and passes on class and theme", () => {
    const { container } = setup(easy4, { className: "mine", theme: "dark" });
    const root = container.firstElementChild;
    expect(root).toHaveClass("guchopa-player", "guchopa-game", "mine");
    expect(root).toHaveAttribute("data-theme", "dark");
    expect(container.querySelectorAll(".guchopa-player")).toHaveLength(1);
  });

  it("uses the symbols and messages it is given", () => {
    const symbols = {
      hands: [
        { label: "stone", render: () => "S" },
        { label: "sheet", render: () => "H" },
        { label: "blade", render: () => "B" },
      ],
    } as const;
    setup(easy4, { symbols });
    expect(content(1, 1)).toBe("stone, given");
    expect(cellAt(3, 0)).toHaveTextContent("H");
    expect(screen.getByRole("grid")).toHaveAccessibleDescription(/1 for stone, 2 for sheet,/);
  });
});
