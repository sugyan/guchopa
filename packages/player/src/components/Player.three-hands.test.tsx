/* The player with three hands: the palette, notes and automatic candidates. */
import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { letterSymbols } from "../symbols/letters.js";
import { fixtures } from "../testing/fixtures.js";
import { Player, type PlayerProps } from "./Player.js";

const { easy4, threeHands6 } = fixtures;
// The three-hand fixture, with the solution on the right:
//   . . .=. . .     R P S S R P
//   . . . . . .     P S R P S R
//   . . . S . .     P P S S R R
//   . . . .=. S     S R R P P S
//   . R . . . .     S R P R P S
//   R>. . . S .     R S P R S P

function setup(props: Partial<PlayerProps> = {}, fixture = threeHands6) {
  const user = userEvent.setup();
  const view = render(<Player puzzle={fixture.puzzle} solution={fixture.solution} {...props} />);
  return { user, ...view };
}

function cellAt(row: number, col: number): HTMLElement {
  return screen.getByRole("gridcell", { name: new RegExp(`^Row ${row + 1}, column ${col + 1},`) });
}

/** What the label of a cell says after its position. */
function content(row: number, col: number): string {
  const [state = ""] = (cellAt(row, col).getAttribute("aria-label") ?? "").split(";");
  return state.split(", ").slice(2).join(", ");
}

function button(name: string): HTMLElement {
  return screen.getByRole("button", { name });
}

function toggle(name: string): HTMLElement {
  return screen.getByRole("switch", { name });
}

function status(): HTMLElement {
  return screen.getByRole("status");
}

/** The palette as assistive technology finds it: each button with its state. */
function palette(): string[] {
  const group = screen.getByRole("group", { name: "Fill the selected cell" });
  return within(group)
    .getAllByRole("button")
    .map((item) => {
      const pressed = item.getAttribute("aria-pressed") === "true" ? " pressed" : "";
      const disabled = item.getAttribute("aria-disabled") === "true" ? " disabled" : "";
      return `${item.getAttribute("aria-label") ?? ""}${pressed}${disabled}`;
    });
}

describe("a tap on a cell", () => {
  it("selects the cell and changes nothing", async () => {
    const { user } = setup();
    for (let taps = 0; taps < 3; taps++) {
      await user.click(cellAt(0, 1));
      expect(content(0, 1)).toBe("empty");
    }
    expect(cellAt(0, 1)).toHaveAttribute("data-selected");
    expect(cellAt(0, 1)).toHaveFocus();
    expect(button("Undo")).toHaveAttribute("aria-disabled", "true");
  });
});

describe("the palette", () => {
  it("is there with three hands only", () => {
    const { container } = setup({}, easy4);
    expect(screen.queryByRole("group", { name: "Fill the selected cell" })).toBeNull();
    expect(screen.queryByRole("switch")).toBeNull();
    // A host that keeps room for it can tell the games and the sizes apart.
    expect(container.firstElementChild).toHaveAttribute("data-hands", "2");
    expect(container.firstElementChild).toHaveAttribute("data-size", "4");
    const other = setup().container.firstElementChild;
    expect(other).toHaveAttribute("data-hands", "3");
    expect(other).toHaveAttribute("data-size", "6");
  });

  it("puts a hand into the selected cell, replaces it and takes it back", async () => {
    const { user } = setup();
    await user.click(cellAt(0, 1));
    expect(palette()).toEqual(["Rock", "Paper", "Scissors", "Erase disabled"]);
    await user.click(button("Paper"));
    expect(content(0, 1)).toBe("paper");
    expect(palette()).toEqual(["Rock", "Paper pressed", "Scissors", "Erase"]);
    await user.click(button("Scissors"));
    expect(content(0, 1)).toBe("scissors");
    await user.click(button("Scissors"));
    expect(content(0, 1)).toBe("empty");
    await user.click(button("Rock"));
    await user.click(button("Erase"));
    expect(content(0, 1)).toBe("empty");
    // Every press was a move of its own.
    for (const before of ["rock", "empty", "scissors", "paper", "empty"]) {
      await user.click(button("Undo"));
      expect(content(0, 1)).toBe(before);
    }
  });

  it("takes back why it refused a hand when that no longer holds, and nothing else", async () => {
    const { user } = setup();
    await user.click(button("Rock"));
    expect(status()).toHaveTextContent("Select a cell first.");
    await user.click(cellAt(0, 1));
    expect(palette()).toEqual(["Rock", "Paper", "Scissors", "Erase disabled"]);
    expect(status()).toBeEmptyDOMElement();

    // The keys refuse a given in the same way, and the arrows leave it.
    await user.click(cellAt(4, 1));
    await user.keyboard("2");
    expect(status()).toHaveTextContent("This hand is given and cannot be changed.");
    await user.click(cellAt(4, 1));
    expect(status()).toHaveTextContent("This hand is given and cannot be changed.");
    await user.keyboard("{ArrowRight}");
    expect(status()).toBeEmptyDOMElement();

    // A filled cell takes no note, but it takes a hand once the notes are off.
    await user.keyboard("1");
    await user.click(toggle("Notes"));
    await user.click(button("Note paper"));
    expect(status()).not.toBeEmptyDOMElement();
    await user.click(toggle("Notes"));
    expect(status()).toBeEmptyDOMElement();

    // The result of a check is about the board and not about a cell.
    await user.click(button("Check"));
    expect(status()).not.toBeEmptyDOMElement();
    await user.click(cellAt(0, 1));
    expect(status()).not.toBeEmptyDOMElement();
  });

  it("is disabled without an entry cell and says why, also when it is pressed", async () => {
    const { user } = setup();
    const all = ["Rock disabled", "Paper disabled", "Scissors disabled", "Erase disabled"];
    expect(palette()).toEqual(all);
    for (const name of ["Rock", "Erase"]) {
      expect(button(name)).toHaveAccessibleDescription("Select a cell first.");
    }
    expect(status()).toBeEmptyDOMElement();
    await user.click(button("Paper"));
    expect(status()).toHaveTextContent("Select a cell first.");

    await user.click(cellAt(4, 1));
    // The hand of the given is pressed in, but it cannot be taken back.
    expect(palette()).toEqual(["Rock pressed disabled", ...all.slice(1)]);
    expect(button("Paper")).toHaveAccessibleDescription(
      "This hand is given and cannot be changed.",
    );
    await user.click(button("Erase"));
    expect(status()).toHaveTextContent("This hand is given and cannot be changed.");
    expect(content(4, 1)).toBe("rock, given");

    // A button that works has no more to say than its name.
    await user.click(cellAt(0, 1));
    expect(button("Paper")).not.toHaveAttribute("aria-describedby");
  });

  it("comes after the board and before the other buttons in the order of the Tab key", async () => {
    const { user } = setup();
    await user.click(cellAt(0, 1));
    const reached: (string | null)[] = [];
    for (let presses = 0; presses < 7; presses++) {
      await user.tab();
      const active = document.activeElement;
      reached.push(active?.getAttribute("aria-label") ?? active?.textContent ?? null);
    }
    expect(reached).toEqual([
      "Rock",
      "Paper",
      "Scissors",
      "Erase",
      "Notes",
      "Auto candidates",
      "Undo",
    ]);
  });

  it("names and draws the hands as the symbol set does", async () => {
    const { user } = setup({ symbols: letterSymbols });
    await user.click(cellAt(0, 1));
    expect(button("Paper")).toHaveTextContent("P");
  });
});

describe("notes", () => {
  it("are written by the hands while the switch is on", async () => {
    const { user } = setup();
    expect(toggle("Notes")).toHaveAttribute("aria-checked", "false");
    await user.click(toggle("Notes"));
    expect(toggle("Notes")).toHaveAttribute("aria-checked", "true");
    await user.click(cellAt(0, 1));
    expect(palette()).toEqual(["Note rock", "Note paper", "Note scissors", "Erase disabled"]);

    await user.click(button("Note scissors"));
    expect(content(0, 1)).toBe("empty, candidate scissors");
    await user.click(button("Note rock"));
    expect(content(0, 1)).toBe("empty, candidates rock and scissors");
    expect(palette()).toEqual([
      "Note rock pressed",
      "Note paper",
      "Note scissors pressed",
      "Erase",
    ]);
    await user.click(button("Note scissors"));
    expect(content(0, 1)).toBe("empty, candidate rock");
    await user.click(button("Erase"));
    expect(content(0, 1)).toBe("empty");
    await user.click(button("Undo"));
    expect(content(0, 1)).toBe("empty, candidate rock");

    // Back to filling the cell, which clears the note; undo brings it back.
    await user.click(toggle("Notes"));
    await user.click(button("Paper"));
    expect(content(0, 1)).toBe("paper");
    await user.click(button("Undo"));
    expect(content(0, 1)).toBe("empty, candidate rock");
  });

  it("belong to empty cells", async () => {
    const { user } = setup();
    await user.click(cellAt(0, 1));
    await user.click(button("Paper"));
    await user.click(toggle("Notes"));
    // The cell can still be emptied.
    expect(palette()).toEqual([
      "Note rock disabled",
      "Note paper disabled",
      "Note scissors disabled",
      "Erase",
    ]);
    await user.click(button("Note rock"));
    expect(status()).toHaveTextContent("Only an empty cell can have a note.");
    expect(content(0, 1)).toBe("paper");
  });

  it("are drawn in the cell, each hand in the slot of its own", async () => {
    const { user } = setup();
    await user.click(toggle("Notes"));
    await user.click(cellAt(0, 1));
    await user.click(button("Note scissors"));
    await user.click(button("Note rock"));
    const drawn = cellAt(0, 1).querySelectorAll(".guchopa-note .guchopa-hand");
    expect(Array.from(drawn, (hand) => hand.getAttribute("data-hand"))).toEqual(["0", "2"]);
    expect(cellAt(0, 1).querySelector(".guchopa-note")).toHaveAttribute("aria-hidden", "true");
    // A hand takes their place.
    await user.click(toggle("Notes"));
    await user.click(button("Paper"));
    expect(cellAt(0, 1).querySelector(".guchopa-note")).toBeNull();
  });

  it("are no entries to a check, and what a check has said goes with the next note", async () => {
    const { user } = setup();
    await user.click(toggle("Notes"));
    await user.click(cellAt(0, 1));
    // The cell is paper, so this note is wrong.
    await user.click(button("Note rock"));
    await user.click(button("Check"));
    expect(status()).toHaveTextContent("No mistakes so far.");
    expect(content(0, 1)).toBe("empty, candidate rock");
    await user.click(button("Note paper"));
    expect(status()).toBeEmptyDOMElement();
  });

  it("are asked about before they are thrown away", async () => {
    const onNewPuzzle = vi.fn<() => void>();
    const { user } = setup({ onNewPuzzle });
    await user.click(toggle("Notes"));
    await user.click(cellAt(0, 1));
    await user.click(button("Note rock"));
    await user.click(button("New puzzle"));
    expect(screen.getByRole("dialog")).toHaveTextContent("Your entries and notes will be lost.");
    await user.click(button("Cancel"));
    expect(onNewPuzzle).not.toHaveBeenCalled();

    await user.click(button("Reset"));
    const dialog = screen.getByRole("dialog");
    expect(dialog).toHaveTextContent("All your entries and notes will be removed.");
    await user.click(within(dialog).getByRole("button", { name: "Reset" }));
    expect(content(0, 1)).toBe("empty");
    await user.click(button("New puzzle"));
    expect(onNewPuzzle).toHaveBeenCalledTimes(1);
  });
});

describe("automatic candidates", () => {
  it("show what the filled cells leave to every empty cell", async () => {
    const { user } = setup();
    expect(content(4, 0)).toBe("empty");
    await user.click(toggle("Auto candidates"));
    expect(toggle("Auto candidates")).toHaveAttribute("aria-checked", "true");
    // One rock in row 5 leaves room for another one. No sign is looked at: the cell right of
    // the given rock in row 6 loses to it, and still shows all three.
    expect(content(4, 0)).toBe("empty, candidates rock, paper and scissors");
    expect(content(5, 1)).toBe("empty, candidates rock, paper and scissors");
    expect(content(4, 1)).toBe("rock, given");

    // A second rock uses the row up, and the candidates follow.
    await user.click(cellAt(4, 3));
    await user.click(button("Rock"));
    expect(content(4, 0)).toBe("empty, candidates paper and scissors");
    expect(content(4, 5)).toBe("empty, candidates paper and scissors");
    await user.click(button("Undo"));
    expect(content(4, 0)).toBe("empty, candidates rock, paper and scissors");
    // The switch is no move.
    expect(toggle("Auto candidates")).toHaveAttribute("aria-checked", "true");
    expect(button("Undo")).toHaveAttribute("aria-disabled", "true");
    await user.click(toggle("Auto candidates"));
    expect(content(4, 0)).toBe("empty");
  });

  it("can be struck out, down to the last one", async () => {
    const { user } = setup({ autoCandidates: true });
    await user.click(toggle("Notes"));
    await user.click(cellAt(0, 1));
    expect(palette()).toEqual([
      "Note rock pressed",
      "Note paper pressed",
      "Note scissors pressed",
      "Erase disabled",
    ]);
    await user.click(button("Note rock"));
    await user.click(button("Note scissors"));
    expect(content(0, 1)).toBe("empty, candidate paper");
    expect(button("Note paper")).toHaveAttribute("aria-disabled", "true");
    expect(button("Note paper")).toHaveAccessibleDescription(
      "Paper is the only candidate left here.",
    );
    await user.click(button("Note paper"));
    expect(status()).toHaveTextContent("Paper is the only candidate left here.");
    expect(content(0, 1)).toBe("empty, candidate paper");
    // The eraser takes the strikes back.
    await user.click(button("Erase"));
    expect(content(0, 1)).toBe("empty, candidates rock, paper and scissors");
  });

  it("do not come back where the filled cells rule them out, and the button says so", async () => {
    const { user } = setup({ autoCandidates: true });
    await user.click(cellAt(4, 3));
    await user.click(button("Rock"));
    await user.click(toggle("Notes"));
    await user.click(cellAt(4, 0));
    expect(palette()).toEqual([
      "Note rock disabled",
      "Note paper pressed",
      "Note scissors pressed",
      "Erase disabled",
    ]);
    expect(button("Note rock")).toHaveAccessibleDescription("The filled cells rule out rock here.");
    await user.click(button("Note rock"));
    expect(status()).toHaveTextContent("The filled cells rule out rock here.");
    expect(content(4, 0)).toBe("empty, candidates paper and scissors");
  });

  it("start as the host asks and tell the host when the switch is used", async () => {
    const onAutoCandidatesChange = vi.fn<(on: boolean) => void>();
    const { user, rerender } = setup({ autoCandidates: true, onAutoCandidatesChange });
    expect(toggle("Auto candidates")).toHaveAttribute("aria-checked", "true");
    expect(onAutoCandidatesChange).not.toHaveBeenCalled();
    await user.click(toggle("Auto candidates"));
    expect(onAutoCandidatesChange.mock.calls).toEqual([[false]]);

    // The property counts when a game starts and not while it goes on.
    const { puzzle, solution } = threeHands6;
    rerender(<Player puzzle={puzzle} solution={solution} autoCandidates={true} />);
    expect(toggle("Auto candidates")).toHaveAttribute("aria-checked", "false");
    rerender(<Player puzzle={{ ...puzzle }} solution={solution} autoCandidates={true} />);
    expect(toggle("Auto candidates")).toHaveAttribute("aria-checked", "true");
  });

  it("are nothing that the two-hand game has", () => {
    setup({ autoCandidates: true }, easy4);
    expect(content(0, 0)).toBe("empty");
  });
});

describe("the keyboard", () => {
  it("does what the palette does, on the cell that has the focus", async () => {
    const { user } = setup();
    await user.click(cellAt(0, 1));
    await user.keyboard("2");
    expect(content(0, 1)).toBe("paper");
    await user.keyboard("p");
    expect(content(0, 1)).toBe("empty");
    await user.keyboard("n");
    expect(toggle("Notes")).toHaveAttribute("aria-checked", "true");
    expect(status()).toHaveTextContent("Notes are on: hands are written small.");
    await user.keyboard("13");
    expect(content(0, 1)).toBe("empty, candidates rock and scissors");
    await user.keyboard("{ArrowRight}s");
    expect(content(0, 2)).toBe("empty, candidate scissors");
    expect(cellAt(0, 2)).toHaveFocus();
    await user.keyboard("{Backspace}");
    expect(content(0, 2)).toBe("empty");
    // Space fills the cell whatever the switch says.
    await user.keyboard("{ArrowLeft} ");
    expect(content(0, 1)).toBe("rock");
    await user.keyboard("{Delete}");
    expect(content(0, 1)).toBe("empty");
    await user.keyboard("N");
    expect(toggle("Notes")).toHaveAttribute("aria-checked", "false");
    expect(status()).toHaveTextContent("Notes are off: a hand fills the cell.");
  });

  it("says why a hand cannot be entered", async () => {
    const { user } = setup({ autoCandidates: true });
    await user.click(cellAt(4, 1));
    await user.keyboard("2");
    expect(status()).toHaveTextContent("This hand is given and cannot be changed.");
    await user.click(cellAt(4, 3));
    await user.keyboard("1n");
    await user.keyboard("{ArrowRight}1");
    expect(status()).toHaveTextContent("The filled cells rule out rock here.");
    await user.keyboard("{ArrowLeft}2");
    expect(status()).toHaveTextContent("Only an empty cell can have a note.");
  });

  it("does not undo a hand or a note while its key is held down", () => {
    setup();
    fireEvent.click(cellAt(0, 1));
    fireEvent.keyDown(cellAt(0, 1), { key: "1" });
    fireEvent.keyDown(cellAt(0, 1), { key: "1", repeat: true });
    expect(content(0, 1)).toBe("rock");
    fireEvent.keyDown(cellAt(0, 1), { key: "0" });
    fireEvent.keyDown(cellAt(0, 1), { key: "n" });
    fireEvent.keyDown(cellAt(0, 1), { key: "n", repeat: true });
    expect(toggle("Notes")).toHaveAttribute("aria-checked", "true");
    fireEvent.keyDown(cellAt(0, 1), { key: "2" });
    fireEvent.keyDown(cellAt(0, 1), { key: "2", repeat: true });
    expect(content(0, 1)).toBe("empty, candidate paper");
  });

  it("leaves N to the page in the two-hand game", () => {
    setup({}, easy4);
    expect(fireEvent.keyDown(cellAt(0, 0), { key: "n" })).toBe(true);
    expect(status()).toBeEmptyDOMElement();
  });

  it("is described with the keys for notes, with three hands only", () => {
    const three = setup();
    expect(screen.getByRole("grid")).toHaveAccessibleDescription(
      "Use the arrow keys to move between cells. Press 1 for rock, 2 for paper, 3 for scissors, " +
        "or 0 to empty the cell. Press N to turn notes on or off. While they are on, " +
        "the same keys write notes.",
    );
    three.unmount();
    setup({}, easy4);
    expect(screen.getByRole("grid")).toHaveAccessibleDescription(
      "Use the arrow keys to move between cells. Press 1 for rock, 2 for paper, " +
        "or 0 to empty the cell.",
    );
  });
});

describe("a whole game", () => {
  it("is played with the palette and ends solved, whatever was noted", async () => {
    const onSolved = vi.fn();
    const { user } = setup({ autoCandidates: true, onSolved });
    const { puzzle, solution } = threeHands6;
    await user.click(toggle("Notes"));
    await user.click(cellAt(0, 0));
    await user.click(button("Note scissors"));
    await user.click(toggle("Notes"));
    const names = ["Rock", "Paper", "Scissors"];
    for (const [row, hands] of solution.entries()) {
      for (const [col, hand] of hands.entries()) {
        if (puzzle.givens[row]?.[col] !== null) continue;
        fireEvent.click(cellAt(row, col));
        fireEvent.click(button(names[hand] ?? ""));
      }
    }
    await waitFor(() => {
      expect(screen.getByText("Solved!")).toBeInTheDocument();
    });
    expect(onSolved).toHaveBeenCalledTimes(1);
    // A solved board takes no more hands.
    for (const name of [...names, "Erase"]) {
      expect(button(name)).toHaveAttribute("aria-disabled", "true");
      expect(button(name)).toHaveAccessibleDescription("The puzzle is solved.");
    }
  });
});
