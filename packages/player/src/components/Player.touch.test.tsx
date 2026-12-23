// Touch input lives in its own file: a tap silences clicks for a moment, which
// must not leak into tests that click.
import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { fixtures } from "../testing/fixtures.js";
import { Player } from "./Player.js";

const { easy4, threeHands6 } = fixtures;

function cellAt(row: number, col: number): HTMLElement {
  return screen.getByRole("gridcell", { name: new RegExp(`^Row ${row + 1}, column ${col + 1},`) });
}

function content(row: number, col: number): string {
  const label = cellAt(row, col).getAttribute("aria-label") ?? "";
  const [state = ""] = label.split(";");
  return state.split(", ").slice(2).join(", ");
}

let nextPointer = 1;

/** A finger that touches an element and lifts again, followed by the click browsers add. */
function tap(element: Element) {
  const pointer = { pointerId: nextPointer++, pointerType: "touch", clientX: 20, clientY: 20 };
  fireEvent.pointerDown(element, pointer);
  fireEvent.pointerUp(element, pointer);
  fireEvent.click(element);
}

describe("touch input", () => {
  it("counts a tap once, although a click follows it", () => {
    render(<Player puzzle={easy4.puzzle} solution={easy4.solution} />);
    tap(cellAt(0, 2));
    expect(content(0, 2)).toBe("rock");
    expect(cellAt(0, 2)).toHaveAttribute("data-selected");
    tap(cellAt(0, 2));
    expect(content(0, 2)).toBe("paper");
    tap(cellAt(0, 2));
    expect(content(0, 2)).toBe("empty");
  });

  it("selects a cell with three hands, and fills it from the palette", () => {
    render(<Player puzzle={threeHands6.puzzle} solution={threeHands6.solution} />);
    tap(cellAt(0, 1));
    expect(content(0, 1)).toBe("empty");
    expect(cellAt(0, 1)).toHaveAttribute("data-selected");
    // Also without a pause between the taps.
    tap(screen.getByRole("button", { name: "Scissors" }));
    tap(screen.getByRole("button", { name: "Paper" }));
    expect(content(0, 1)).toBe("paper");
    tap(cellAt(0, 0));
    tap(screen.getByRole("switch", { name: "Notes" }));
    tap(screen.getByRole("button", { name: "Note rock" }));
    tap(screen.getByRole("button", { name: "Note paper" }));
    expect(content(0, 0)).toBe("empty, candidates rock and paper");
  });

  it("says why a button of the palette does nothing when it is tapped", () => {
    render(<Player puzzle={threeHands6.puzzle} solution={threeHands6.solution} />);
    tap(screen.getByRole("button", { name: "Rock" }));
    expect(screen.getByRole("status")).toHaveTextContent("Select a cell first.");
  });

  it("does not lose taps that follow each other on different cells", () => {
    render(<Player puzzle={easy4.puzzle} solution={easy4.solution} />);
    const first = { pointerId: nextPointer++, pointerType: "touch", clientX: 10, clientY: 10 };
    const second = { pointerId: nextPointer++, pointerType: "touch", clientX: 90, clientY: 10 };
    // The second finger goes down before the click of the first tap arrives,
    // and that click is delivered to the wrong cell.
    fireEvent.pointerDown(cellAt(0, 2), first);
    fireEvent.pointerUp(cellAt(0, 2), first);
    fireEvent.pointerDown(cellAt(0, 3), second);
    fireEvent.click(cellAt(0, 2));
    fireEvent.pointerUp(cellAt(0, 3), second);
    fireEvent.click(cellAt(0, 2));
    expect([content(0, 2), content(0, 3)]).toEqual(["rock", "rock"]);
  });

  it("leaves the board alone when a touch turns into scrolling", () => {
    render(<Player puzzle={easy4.puzzle} solution={easy4.solution} />);
    const pointer = { pointerId: nextPointer++, pointerType: "touch", clientX: 20, clientY: 20 };
    fireEvent.pointerDown(cellAt(2, 2), pointer);
    fireEvent.pointerCancel(cellAt(2, 2), pointer);
    expect(content(2, 2)).toBe("empty");

    fireEvent.pointerDown(cellAt(2, 2), pointer);
    fireEvent.pointerUp(cellAt(2, 2), { ...pointer, clientY: 60 });
    expect(content(2, 2)).toBe("empty");
  });

  it("selects a given without changing it", () => {
    render(<Player puzzle={easy4.puzzle} solution={easy4.solution} />);
    tap(cellAt(1, 1));
    expect(content(1, 1)).toBe("rock, given");
    expect(cellAt(1, 1)).toHaveAttribute("data-selected");
  });

  it("works on the buttons, also in quick succession", () => {
    render(<Player puzzle={easy4.puzzle} solution={easy4.solution} />);
    // The solution has paper in the first two of these cells.
    tap(cellAt(0, 2));
    tap(cellAt(2, 1));
    tap(cellAt(3, 3));
    const undo = screen.getByRole("button", { name: "Undo" });
    tap(undo);
    tap(undo);
    expect([content(0, 2), content(2, 1), content(3, 3)]).toEqual(["rock", "empty", "empty"]);
    tap(screen.getByRole("button", { name: "Redo" }));
    expect(content(2, 1)).toBe("rock");
    tap(screen.getByRole("button", { name: "Check" }));
    expect(screen.getByRole("status")).toHaveTextContent("2 entries are incorrect.");
  });

  it("keeps the reset dialog open when the click of the tap lands beside it", () => {
    render(<Player puzzle={easy4.puzzle} solution={easy4.solution} />);
    tap(cellAt(0, 2));
    const pointer = { pointerId: nextPointer++, pointerType: "touch", clientX: 20, clientY: 20 };
    const reset = screen.getByRole("button", { name: "Reset" });
    fireEvent.pointerDown(reset, pointer);
    fireEvent.pointerUp(reset, pointer);
    // The dialog is open by now, and the button lies under its backdrop.
    const dialog = screen.getByRole<HTMLDialogElement>("dialog");
    fireEvent.mouseDown(dialog);
    fireEvent.mouseUp(dialog);
    fireEvent.click(dialog);
    expect(dialog.open).toBe(true);
    expect(content(0, 2)).toBe("rock");
  });

  it("leaves the board alone when the click of an answer falls through the dialog", () => {
    render(<Player puzzle={easy4.puzzle} solution={easy4.solution} />);
    tap(cellAt(0, 2));
    tap(screen.getByRole("button", { name: "Reset" }));
    const pointer = { pointerId: nextPointer++, pointerType: "touch", clientX: 20, clientY: 20 };
    const cancel = screen.getByRole("button", { name: "Cancel" });
    fireEvent.pointerDown(cancel, pointer);
    fireEvent.pointerUp(cancel, pointer);
    expect(screen.queryByRole("dialog")).toBeNull();
    // The dialog is gone, and a cell lies where the button was.
    expect(fireEvent.mouseDown(cellAt(2, 2))).toBe(false);
    expect(fireEvent.click(cellAt(2, 2))).toBe(false);
    expect(content(2, 2)).toBe("empty");
    expect(cellAt(0, 2)).toHaveAttribute("data-selected");
    expect(cellAt(2, 2)).not.toHaveAttribute("data-selected");
  });

  it("answers the reset dialog", () => {
    render(<Player puzzle={easy4.puzzle} solution={easy4.solution} />);
    tap(cellAt(0, 2));
    tap(screen.getByRole("button", { name: "Reset" }));
    expect(screen.getByRole("dialog")).toBeInTheDocument();
    const [, confirm] = screen.getAllByRole("button", { name: "Reset" });
    expect(confirm).toBeDefined();
    tap(confirm ?? document.body);
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(content(0, 2)).toBe("empty");
  });
});
