import { fireEvent, render, screen, within } from "@testing-library/react";
import { useRef } from "react";
import { describe, expect, it, vi } from "vitest";
import type { Cell } from "../engine/types.js";
import { defaultMessages } from "../messages.js";
import { violationMarks, violations } from "../state/rules.js";
import { letterSymbols } from "../symbols/letters.js";
import { fixtures } from "../testing/fixtures.js";
import { parseGrid } from "../testing/text.js";
import { Board, type BoardHandle, type BoardHighlight } from "./Board.js";
import { Root } from "./root.js";

const { easy4, easy6, threeHands6 } = fixtures;

function cellAt(row: number, col: number): HTMLElement {
  const name = new RegExp(`^Row ${row + 1}, column ${col + 1},`);
  return screen.getByRole("gridcell", { name });
}

describe("structure", () => {
  it("is a grid of rows and cells", () => {
    render(<Board puzzle={easy6.puzzle} />);
    const grid = screen.getByRole("grid", { name: "Puzzle board, 6 by 6 cells" });
    const rows = within(grid).getAllByRole("row");
    expect(rows).toHaveLength(6);
    for (const row of rows) {
      expect(within(row).getAllByRole("gridcell")).toHaveLength(6);
      expect(row.parentElement).toBe(grid);
    }
  });

  it("tells the style sheet the size of the board", () => {
    const { container } = render(<Board puzzle={easy6.puzzle} />);
    const board = container.querySelector<HTMLElement>(".guchopa-board");
    expect(board?.style.getPropertyValue("--guchopa-n")).toBe("6");
  });

  it("labels every cell with its position, content and signs", () => {
    render(<Board puzzle={easy4.puzzle} />);
    expect(cellAt(0, 0)).toHaveAccessibleName(
      "Row 1, column 1, empty; same as the cell on its right",
    );
    expect(cellAt(0, 1)).toHaveAccessibleName(
      "Row 1, column 2, empty; same as the cell on its left",
    );
    expect(cellAt(1, 1)).toHaveAccessibleName(
      "Row 2, column 2, rock, given; different from the cell on its left",
    );
    expect(cellAt(2, 3)).toHaveAccessibleName(
      "Row 3, column 4, empty; different from the cell below",
    );
    expect(cellAt(3, 3)).toHaveAccessibleName(
      "Row 4, column 4, empty; different from the cell above",
    );
    expect(cellAt(3, 0)).toHaveAccessibleName("Row 4, column 1, paper, given");
    expect(cellAt(2, 2)).toHaveAccessibleName("Row 3, column 3, empty");
  });

  it("shows the hands of the board it is given", () => {
    render(<Board puzzle={easy4.puzzle} cells={easy4.solution} />);
    expect(cellAt(0, 0)).toHaveAccessibleName(/, rock;/);
    expect(cellAt(0, 2)).toHaveAccessibleName(/, paper$/);
    expect(cellAt(1, 1)).toHaveAccessibleName(/, rock, given;/);
    expect(cellAt(0, 0).querySelector(".guchopa-hand")).toHaveAttribute("data-hand", "0");
    expect(cellAt(0, 2).querySelector(".guchopa-hand")).toHaveAttribute("data-hand", "1");
    expect(cellAt(0, 2).querySelector(".guchopa-hand")).not.toHaveAttribute("data-ghost");
  });

  it("marks givens for the style sheet and as read-only", () => {
    render(<Board puzzle={easy4.puzzle} />);
    expect(cellAt(1, 1)).toHaveAttribute("data-given");
    expect(cellAt(1, 1)).toHaveAttribute("aria-readonly", "true");
    expect(cellAt(0, 0)).not.toHaveAttribute("data-given");
    expect(cellAt(0, 0)).not.toHaveAttribute("aria-readonly");
  });

  it("draws with the symbols it is given and uses their names", () => {
    const symbols = {
      hands: [
        { ...letterSymbols.hands[0], label: "stone" },
        letterSymbols.hands[1],
        letterSymbols.hands[2],
      ],
    } as const;
    render(<Board puzzle={easy4.puzzle} symbols={symbols} />);
    expect(cellAt(1, 1)).toHaveAccessibleName(/, stone, given;/);
    expect(cellAt(1, 1)).toHaveTextContent("R");
    expect(cellAt(3, 0)).toHaveTextContent("P");
  });

  it("uses the messages it is given", () => {
    const messages = { ...defaultMessages, boardLabel: (size: number) => `Brett ${size}` };
    render(<Board puzzle={easy4.puzzle} messages={messages} />);
    expect(screen.getByRole("grid")).toHaveAccessibleName("Brett 4");
  });

  it("points to a description of the grid", () => {
    render(
      <>
        <Board puzzle={easy4.puzzle} describedBy="help" />
        <p id="help">Arrow keys move.</p>
      </>,
    );
    expect(screen.getByRole("grid")).toHaveAccessibleDescription("Arrow keys move.");
  });
});

describe("a board that is only a picture", () => {
  it("is one image with a name and without cells for assistive technology", () => {
    const { container } = render(
      <Board puzzle={easy4.puzzle} interactive={false} label="An example" describedBy="caption" />,
    );
    const image = screen.getByRole("img", { name: "An example" });
    expect(image).toHaveAttribute("aria-describedby", "caption");
    expect(screen.queryByRole("grid")).toBeNull();
    expect(screen.queryByRole("row")).toBeNull();
    expect(screen.queryByRole("gridcell")).toBeNull();
    expect(container.querySelector(".guchopa-grid")).toHaveAttribute("aria-hidden", "true");
    // It still draws the cells, the hands and the signs.
    expect(container.querySelectorAll(".guchopa-cell")).toHaveLength(16);
    expect(container.querySelectorAll(".guchopa-hand")).toHaveLength(2);
    expect(container.querySelectorAll(".guchopa-sign")).toHaveLength(3);
  });

  it("is named like a board by default", () => {
    render(<Board puzzle={easy4.puzzle} interactive={false} />);
    expect(screen.getByRole("img", { name: "Puzzle board, 4 by 4 cells" })).toBeInTheDocument();
  });

  it("takes no focus and reports nothing", () => {
    const onCellTap = vi.fn<(cell: Cell) => void>();
    const onCellFocus = vi.fn<(cell: Cell) => void>();
    const { container } = render(
      <Board
        puzzle={easy4.puzzle}
        interactive={false}
        onCellTap={onCellTap}
        onCellFocus={onCellFocus}
      />,
    );
    expect(container.querySelectorAll("[tabindex]")).toHaveLength(0);
    const cell = container.querySelector(".guchopa-cell");
    if (cell === null) throw new Error("the board has no cells");
    fireEvent.click(cell);
    fireEvent.focus(cell);
    expect(onCellTap).not.toHaveBeenCalled();
    expect(onCellFocus).not.toHaveBeenCalled();
  });

  it("names a board that is played with the label it is given", () => {
    render(<Board puzzle={easy4.puzzle} label="Today's puzzle" />);
    expect(screen.getByRole("grid", { name: "Today's puzzle" })).toBeInTheDocument();
  });
});

describe("signs", () => {
  it("draws one badge per sign, hidden from assistive technology", () => {
    const { container } = render(<Board puzzle={easy6.puzzle} />);
    const signs = container.querySelectorAll(".guchopa-sign");
    expect(signs).toHaveLength(8);
    expect(container.querySelectorAll('.guchopa-sign[data-sign="same"]')).toHaveLength(5);
    expect(container.querySelectorAll('.guchopa-sign[data-sign="differ"]')).toHaveLength(3);
    expect(container.querySelector(".guchopa-signs")).toHaveAttribute("aria-hidden", "true");
  });

  it("centres a badge on the border between its two cells", () => {
    const { container } = render(<Board puzzle={easy4.puzzle} />);
    // The first cell of the edge, then the centre of the badge in cells from the top left corner.
    const positions = [...container.querySelectorAll<HTMLElement>(".guchopa-sign")].map((sign) => [
      sign.dataset.row,
      sign.dataset.col,
      sign.dataset.dir,
      sign.dataset.sign,
      sign.style.getPropertyValue("--guchopa-x"),
      sign.style.getPropertyValue("--guchopa-y"),
    ]);
    expect(positions).toEqual([
      ["0", "0", "right", "same", "1", "0.5"],
      ["1", "0", "right", "differ", "1", "1.5"],
      ["2", "3", "down", "differ", "3.5", "3"],
    ]);
  });

  it("describes win signs from both sides", () => {
    render(<Board puzzle={threeHands6.puzzle} />);
    // ">" between the first two cells of the last row: the left cell wins.
    expect(cellAt(5, 0)).toHaveAccessibleName(
      "Row 6, column 1, rock, given; beats the cell on its right",
    );
    expect(cellAt(5, 1)).toHaveAccessibleName(
      "Row 6, column 2, empty; loses to the cell on its left",
    );
    // "^" under the third cell of the first row: the lower cell wins.
    expect(cellAt(0, 2)).toHaveAccessibleName(
      "Row 1, column 3, empty; same as the cell on its right, loses to the cell below",
    );
    expect(cellAt(1, 2)).toHaveAccessibleName("Row 2, column 3, empty; beats the cell above");
    // "^" above and "v" below the given scissors: it wins on both sides.
    expect(cellAt(2, 3)).toHaveAccessibleName(
      "Row 3, column 4, scissors, given; beats the cell above, beats the cell below",
    );
    expect(cellAt(3, 3)).toHaveAccessibleName(
      "Row 4, column 4, empty; same as the cell on its right, loses to the cell above",
    );
  });

  it("draws the win signs open towards the winner", () => {
    const { container } = render(<Board puzzle={threeHands6.puzzle} />);
    const drawing = (selector: string) =>
      container.querySelector(`${selector} path`)?.getAttribute("d");
    const firstRight = drawing('[data-sign="first-wins"][data-dir="right"]');
    const firstDown = drawing('[data-sign="first-wins"][data-dir="down"]');
    const secondDown = drawing('[data-sign="second-wins"][data-dir="down"]');
    expect(new Set([firstRight, firstDown, secondDown]).size).toBe(3);
    expect(firstRight).toBeDefined();
    expect(firstDown).toBeDefined();
    expect(secondDown).toBeDefined();
  });
});

describe("notes", () => {
  const { puzzle } = threeHands6;
  /** Masks for a board of six by six cells: `value` in one cell and none elsewhere. */
  const noted = (row: number, col: number, value: number) =>
    puzzle.givens.map((hands, r) => hands.map((_, c) => (r === row && c === col ? value : 0)));
  const drawn = (row: number, col: number) =>
    Array.from(cellAt(row, col).querySelectorAll(".guchopa-note .guchopa-hand"), (hand) =>
      hand.getAttribute("data-hand"),
    );

  it("are drawn small in an empty cell and named in its label", () => {
    const { container } = render(<Board puzzle={puzzle} notes={noted(0, 1, 0b101)} />);
    expect(drawn(0, 1)).toEqual(["0", "2"]);
    expect(cellAt(0, 1)).toHaveAccessibleName(
      "Row 1, column 2, empty, candidates rock and scissors",
    );
    expect(container.querySelectorAll(".guchopa-note")).toHaveLength(1);
  });

  it("are not shown in a filled cell or without the property", () => {
    const { container, rerender } = render(<Board puzzle={puzzle} notes={noted(2, 3, 0b111)} />);
    expect(container.querySelector(".guchopa-note")).toBeNull();
    expect(cellAt(2, 3)).toHaveAccessibleName(/^Row 3, column 4, scissors, given;/);
    rerender(<Board puzzle={puzzle} />);
    expect(container.querySelector(".guchopa-note")).toBeNull();
  });

  it("give way to the hand that a hint previews in the cell", () => {
    const highlight: BoardHighlight = {
      ghosts: [{ kind: "place", cell: { row: 0, col: 1 }, hand: 1 }],
    };
    render(<Board puzzle={puzzle} notes={noted(0, 1, 0b011)} highlight={highlight} />);
    expect(drawn(0, 1)).toEqual([]);
    expect(cellAt(0, 1).querySelector("[data-ghost]")).toHaveAttribute("data-hand", "1");
    // The preview is for the eye; the cell is as it was.
    expect(cellAt(0, 1)).toHaveAccessibleName("Row 1, column 2, empty, candidates rock and paper");
  });
});

describe("selection and focus", () => {
  it("has exactly one tab stop: the first cell, or the selected one", () => {
    const { rerender } = render(<Board puzzle={easy4.puzzle} />);
    const stops = () =>
      screen.getAllByRole("gridcell").filter((cell) => cell.getAttribute("tabindex") === "0");
    expect(stops()).toEqual([cellAt(0, 0)]);
    expect(cellAt(2, 1)).toHaveAttribute("tabindex", "-1");

    rerender(<Board puzzle={easy4.puzzle} selected={{ row: 2, col: 1 }} />);
    expect(stops()).toEqual([cellAt(2, 1)]);
    expect(cellAt(2, 1)).toHaveAttribute("data-selected");
    expect(cellAt(0, 0)).not.toHaveAttribute("data-selected");
  });

  it("reports the cell that receives the focus", () => {
    const onCellFocus = vi.fn<(cell: Cell) => void>();
    render(<Board puzzle={easy4.puzzle} onCellFocus={onCellFocus} />);
    cellAt(1, 2).focus();
    expect(onCellFocus.mock.calls).toEqual([[{ row: 1, col: 2 }]]);
  });

  it("reports taps, on givens as well", () => {
    const onCellTap = vi.fn<(cell: Cell) => void>();
    render(<Board puzzle={easy4.puzzle} onCellTap={onCellTap} />);
    fireEvent.click(cellAt(0, 3));
    fireEvent.click(cellAt(1, 1));
    expect(onCellTap.mock.calls).toEqual([[{ row: 0, col: 3 }], [{ row: 1, col: 1 }]]);
  });

  it("reports a tap on the drawing of a hand as a tap on its cell", () => {
    const onCellTap = vi.fn<(cell: Cell) => void>();
    render(<Board puzzle={easy4.puzzle} onCellTap={onCellTap} />);
    const drawing = cellAt(1, 1).querySelector("svg");
    expect(drawing).not.toBeNull();
    fireEvent.click(drawing as Element);
    expect(onCellTap.mock.calls).toEqual([[{ row: 1, col: 1 }]]);
  });

  it("moves the focus to a cell on request", () => {
    function Harness() {
      const board = useRef<BoardHandle>(null);
      return (
        <>
          <Board puzzle={easy4.puzzle} ref={board} />
          <button onClick={() => board.current?.focusCell({ row: 3, col: 2 })}>go</button>
        </>
      );
    }
    render(<Harness />);
    fireEvent.click(screen.getByRole("button", { name: "go" }));
    expect(cellAt(3, 2)).toHaveFocus();
  });
});

describe("marks", () => {
  it("flags wrong entries with more than colour", () => {
    render(
      <Board
        puzzle={easy4.puzzle}
        cells={parseGrid("P... / .R.. / .... / P...")}
        flagged={[{ row: 0, col: 0 }]}
      />,
    );
    const wrong = cellAt(0, 0);
    expect(wrong).toHaveAccessibleName(
      "Row 1, column 1, paper, incorrect; same as the cell on its right",
    );
    expect(wrong).toHaveAttribute("aria-invalid", "true");
    expect(wrong).toHaveAttribute("data-flagged");
    expect(wrong.querySelector(".guchopa-cell-flag")).toHaveAttribute("aria-hidden", "true");
    expect(cellAt(1, 1)).not.toHaveAttribute("aria-invalid");
    expect(cellAt(1, 1).querySelector(".guchopa-cell-flag")).toBeNull();
  });

  it("marks the cells and signs of rule violations", () => {
    // Row 1 breaks its "=" sign; column 2 holds three rocks in a row.
    const cells = parseGrid("PR.. / .R.. / .R.. / P...");
    const marks = violationMarks(violations(easy4.puzzle, cells), cells);
    const { container } = render(<Board puzzle={easy4.puzzle} cells={cells} marks={marks} />);
    const marked = screen
      .getAllByRole("gridcell")
      .filter((cell) => cell.hasAttribute("data-conflict"))
      .map((cell) => cell.getAttribute("aria-label"));
    expect(marked).toEqual([
      "Row 1, column 1, paper, breaks a rule; same as the cell on its right",
      "Row 1, column 2, rock, breaks a rule; same as the cell on its left",
      "Row 2, column 2, rock, given, breaks a rule; different from the cell on its left",
      "Row 3, column 2, rock, breaks a rule",
    ]);
    expect(cellAt(0, 1)).toHaveAttribute("aria-invalid", "true");
    // A given cannot be invalid: it is part of the puzzle.
    expect(cellAt(1, 1)).not.toHaveAttribute("aria-invalid");
    const broken = container.querySelectorAll(".guchopa-sign[data-broken]");
    expect(broken).toHaveLength(1);
    expect(broken[0]).toHaveAttribute("data-sign", "same");
  });

  it("shows the completed state", () => {
    const { container, rerender } = render(<Board puzzle={easy4.puzzle} cells={easy4.solution} />);
    const board = container.querySelector(".guchopa-board");
    expect(board).not.toHaveAttribute("data-solved");
    rerender(<Board puzzle={easy4.puzzle} cells={easy4.solution} solved />);
    expect(board).toHaveAttribute("data-solved");
  });

  it("celebrates in the completed state alone, unless it is told not to", () => {
    const { puzzle, solution } = easy4;
    const { container, rerender } = render(<Board puzzle={puzzle} cells={solution} />);
    const board = container.querySelector(".guchopa-board");
    expect(board).not.toHaveAttribute("data-celebrating");
    rerender(<Board puzzle={puzzle} cells={solution} solved />);
    expect(board).toHaveAttribute("data-celebrating");
    rerender(<Board puzzle={puzzle} cells={solution} solved celebrate={false} />);
    expect(board).toHaveAttribute("data-solved");
    expect(board).not.toHaveAttribute("data-celebrating");
  });
});

describe("highlight", () => {
  it("emphasises lines, cells and targets, the strongest winning", () => {
    render(
      <Board
        puzzle={easy4.puzzle}
        highlight={{
          lines: [{ row: 1 }, { col: 3 }],
          cells: [
            { row: 1, col: 1 },
            { row: 0, col: 0 },
          ],
          targets: [
            { row: 1, col: 2 },
            { row: 0, col: 0 },
          ],
        }}
      />,
    );
    const highlight = (row: number, col: number) => cellAt(row, col).getAttribute("data-highlight");
    expect(highlight(1, 0)).toBe("line");
    expect(highlight(3, 3)).toBe("line");
    expect(highlight(1, 3)).toBe("line");
    expect(highlight(1, 1)).toBe("cell");
    expect(highlight(1, 2)).toBe("target");
    expect(highlight(0, 0)).toBe("target");
    expect(highlight(2, 2)).toBeNull();
  });

  it("numbers the empty cells of a marked line, for the eye only", () => {
    render(<Board puzzle={easy4.puzzle} highlight={{ lines: [{ row: 1 }] }} />);
    const number = (row: number, col: number) =>
      cellAt(row, col).querySelector(".guchopa-cell-number");
    // The second cell of the row holds a given.
    expect([0, 1, 2, 3].map((col) => number(1, col)?.textContent ?? null)).toEqual([
      "1",
      null,
      "3",
      "4",
    ]);
    expect(number(1, 0)).toHaveAttribute("aria-hidden", "true");
    expect(cellAt(1, 0)).toHaveAccessibleName(/^Row 2, column 1, empty/);
    expect(number(0, 0)).toBeNull();
  });

  it("counts along a column from the top, and not where two marked lines cross", () => {
    render(<Board puzzle={easy4.puzzle} highlight={{ lines: [{ col: 2 }, { row: 0 }] }} />);
    const number = (row: number, col: number) =>
      cellAt(row, col).querySelector(".guchopa-cell-number")?.textContent ?? null;
    expect([0, 1, 2, 3].map((row) => number(row, 2))).toEqual([null, "2", "3", "4"]);
    expect([0, 1, 2, 3].map((col) => number(0, col))).toEqual(["1", "2", null, "4"]);
  });

  it("emphasises signs", () => {
    const { container } = render(
      <Board
        puzzle={easy4.puzzle}
        highlight={{
          edges: [
            { row: 1, col: 0, dir: "right" },
            { row: 0, col: 2, dir: "right" },
          ],
        }}
      />,
    );
    const highlighted = container.querySelectorAll(".guchopa-sign[data-highlight]");
    expect(highlighted).toHaveLength(1);
    expect(highlighted[0]).toHaveAttribute("data-sign", "differ");
  });

  it("outlines every group of cells on its own, under the signs", () => {
    const { container } = render(
      <Board
        puzzle={easy6.puzzle}
        highlight={{
          groups: [
            // Two pairs side by side in a row, and three cells of a column in any order.
            [
              { row: 2, col: 0 },
              { row: 2, col: 1 },
            ],
            [
              { row: 2, col: 2 },
              { row: 2, col: 3 },
            ],
            [
              { row: 5, col: 4 },
              { row: 3, col: 4 },
              { row: 4, col: 4 },
            ],
          ],
        }}
      />,
    );
    // The top left corner of an outline and its size, in cells.
    const outlines = [...container.querySelectorAll<HTMLElement>(".guchopa-group")].map((outline) =>
      ["--guchopa-x", "--guchopa-y", "--guchopa-w", "--guchopa-h"].map((name) =>
        outline.style.getPropertyValue(name),
      ),
    );
    expect(outlines).toEqual([
      ["0", "2", "2", "1"],
      ["2", "2", "2", "1"],
      ["4", "3", "1", "3"],
    ]);
    const layer = container.querySelector(".guchopa-groups");
    expect(layer).toHaveAttribute("aria-hidden", "true");
    // A sign on the border of a group is drawn after the outline, and so over it.
    const signs = container.querySelector(".guchopa-signs");
    expect(layer?.compareDocumentPosition(signs as Node)).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
    // An outline changes nothing about the cells: they are named and marked as before.
    expect(cellAt(2, 0)).toHaveAccessibleName(/^Row 3, column 1, empty/);
    expect(cellAt(2, 0)).not.toHaveAttribute("data-highlight");
  });

  /** The frame of the board on show, as if it showed three of six columns of 40 pixels. */
  function narrowFrame(container: Element): Element {
    const frame = container.querySelector(".guchopa-board-frame");
    if (frame === null) throw new Error("the board has no frame");
    // Nothing is laid out here, so the places are given by hand and follow the scrolling.
    Object.defineProperties(frame, { clientWidth: { value: 120 }, scrollWidth: { value: 240 } });
    for (const cell of container.querySelectorAll<HTMLElement>(".guchopa-cell")) {
      const left = 40 * Number(cell.dataset.col);
      cell.getBoundingClientRect = () => new DOMRect(left - frame.scrollLeft, 0, 40, 40);
    }
    return frame;
  }

  it("scrolls a board that is wider than its frame to what it marks", () => {
    const { container, rerender } = render(<Board puzzle={easy6.puzzle} />);
    const frame = narrowFrame(container);
    const last = { targets: [{ row: 2, col: 5 }] };
    rerender(<Board puzzle={easy6.puzzle} highlight={last} />);
    expect(frame.scrollLeft).toBe(120);
    // It does so once for a highlight: what the person scrolls to after that stays.
    frame.scrollLeft = 0;
    rerender(<Board puzzle={easy6.puzzle} highlight={last} label="Again" />);
    expect(frame.scrollLeft).toBe(0);
    rerender(<Board puzzle={easy6.puzzle} highlight={{ ...last }} />);
    expect(frame.scrollLeft).toBe(120);
  });

  it("scrolls such a board to the entries that a check flags, and not after an edit", () => {
    const { puzzle } = easy6;
    const cells = puzzle.givens.map((row) => [...row]);
    const wrong = { row: 2, col: 5 };
    const { container, rerender } = render(<Board puzzle={puzzle} cells={cells} flagged={[]} />);
    const frame = narrowFrame(container);
    const flagged = [wrong];
    rerender(<Board puzzle={puzzle} cells={cells} flagged={flagged} />);
    expect(frame.scrollLeft).toBe(120);
    // It does so once for a check, and again for the next one.
    frame.scrollLeft = 0;
    rerender(<Board puzzle={puzzle} cells={cells} flagged={flagged} selected={wrong} />);
    expect(frame.scrollLeft).toBe(0);
    rerender(<Board puzzle={puzzle} cells={cells} flagged={[wrong]} />);
    expect(frame.scrollLeft).toBe(120);
    // After an edit elsewhere the flags that are left come as a new list as well.
    frame.scrollLeft = 0;
    const edited = cells.map((row) => [...row]);
    const left = [wrong];
    rerender(<Board puzzle={puzzle} cells={edited} flagged={left} />);
    expect(frame.scrollLeft).toBe(0);
    rerender(<Board puzzle={puzzle} cells={edited} flagged={[...left]} />);
    expect(frame.scrollLeft).toBe(120);
  });

  it("draws one outline for groups of the same cells and none for a group without a cell", () => {
    const pair = [
      { row: 0, col: 0 },
      { row: 0, col: 1 },
    ];
    const { container } = render(
      <Board puzzle={easy4.puzzle} highlight={{ groups: [pair, [...pair].reverse(), []] }} />,
    );
    expect(container.querySelectorAll(".guchopa-group")).toHaveLength(1);
  });

  it("has no layer of outlines without a group", () => {
    const { container } = render(
      <Board puzzle={easy4.puzzle} highlight={{ lines: [{ row: 0 }], groups: [] }} />,
    );
    expect(container.querySelector(".guchopa-groups")).toBeNull();
  });

  it("previews placements as ghosts in empty cells only", () => {
    render(
      <Board
        puzzle={easy4.puzzle}
        highlight={{
          ghosts: [
            { kind: "place", cell: { row: 0, col: 0 }, hand: 1 },
            { kind: "place", cell: { row: 1, col: 1 }, hand: 1 },
          ],
        }}
      />,
    );
    const ghost = cellAt(0, 0).querySelector(".guchopa-hand");
    expect(ghost).toHaveAttribute("data-ghost");
    expect(ghost).toHaveAttribute("data-hand", "1");
    // The label still describes the real content.
    expect(cellAt(0, 0)).toHaveAccessibleName(/, empty;/);
    // The given keeps its own hand.
    const given = cellAt(1, 1).querySelector(".guchopa-hand");
    expect(given).toHaveAttribute("data-hand", "0");
    expect(given).not.toHaveAttribute("data-ghost");
  });

  describe("on the board of the three-hand game", () => {
    const { puzzle } = threeHands6;
    const cell = { row: 0, col: 1 };
    const notes = (value: number) =>
      puzzle.givens.map((hands, r) => hands.map((_, c) => (r === 0 && c === 1 ? value : 0)));
    /** The small hands in a cell, those crossed out with an x: "0 1x". */
    const small = (row: number, col: number) =>
      Array.from(
        cellAt(row, col).querySelectorAll(".guchopa-note .guchopa-hand"),
        (hand) =>
          (hand.getAttribute("data-hand") ?? "") + (hand.hasAttribute("data-struck") ? "x" : ""),
      ).join(" ");

    it("previews an elimination as the crossed out hand in the note of the cell", () => {
      const ghosts = [{ kind: "eliminate", cell, hand: 1 }] as const;
      const { rerender } = render(
        <Board puzzle={puzzle} notes={notes(0b110)} highlight={{ ghosts }} />,
      );
      expect(small(0, 1)).toBe("1x 2");
      // Without a note, the two other hands are what is left.
      rerender(<Board puzzle={puzzle} highlight={{ ghosts }} />);
      expect(small(0, 1)).toBe("0 1x 2");
      // A hand that the note has lost already is crossed out all the same.
      rerender(<Board puzzle={puzzle} notes={notes(0b100)} highlight={{ ghosts }} />);
      expect(small(0, 1)).toBe("1x 2");
      // The preview is for the eye; the cell is as it was.
      expect(cellAt(0, 1)).toHaveAccessibleName("Row 1, column 2, empty, candidate scissors");
    });

    it("draws the candidates of a highlight in place of the note and of a ghost", () => {
      const highlight: BoardHighlight = {
        candidates: [
          { cell, hands: [2], struck: [0] },
          { cell: { row: 0, col: 2 }, hands: [0, 1] },
        ],
        ghosts: [
          { kind: "place", cell, hand: 2 },
          { kind: "eliminate", cell: { row: 0, col: 2 }, hand: 1 },
        ],
      };
      render(<Board puzzle={puzzle} notes={notes(0b011)} highlight={highlight} />);
      expect(small(0, 1)).toBe("0x 2");
      expect(cellAt(0, 1).querySelector("[data-ghost]")).toBeNull();
      expect(small(0, 2)).toBe("0 1x");
      expect(cellAt(0, 1)).toHaveAccessibleName(
        "Row 1, column 2, empty, candidates rock and paper",
      );
    });

    it("draws no candidates in a filled cell", () => {
      const filled = { row: 2, col: 3 };
      const highlight: BoardHighlight = {
        candidates: [{ cell: filled, hands: [0], struck: [1] }],
        ghosts: [{ kind: "eliminate", cell: filled, hand: 0 }],
      };
      render(<Board puzzle={puzzle} highlight={highlight} />);
      expect(small(2, 3)).toBe("");
      expect(cellAt(2, 3).querySelectorAll(".guchopa-hand")).toHaveLength(1);
    });
  });

  it("marks the assumed cell on top of everything else that is said about it", () => {
    const assumed = { row: 0, col: 0 };
    const { container, rerender } = render(
      <Board
        puzzle={easy4.puzzle}
        highlight={{
          assumed,
          targets: [assumed],
          ghosts: [{ kind: "place", cell: assumed, hand: 1 }],
        }}
      />,
    );
    expect(cellAt(0, 0)).toHaveAttribute("data-assumed");
    expect(cellAt(0, 0)).toHaveAttribute("data-highlight", "target");
    expect(cellAt(0, 0).querySelector("[data-ghost]")).toHaveAttribute("data-hand", "1");
    // The mark is a shape and not a colour alone, and it is there once.
    expect(cellAt(0, 0).querySelector(".guchopa-cell-assumed svg")).not.toBeNull();
    expect(container.querySelectorAll("[data-assumed]")).toHaveLength(1);
    rerender(<Board puzzle={easy4.puzzle} highlight={{ targets: [assumed] }} />);
    expect(container.querySelector("[data-assumed], .guchopa-cell-assumed")).toBeNull();
  });
});

describe("theme root", () => {
  it("is the themed root when it stands alone", () => {
    const { container } = render(<Board puzzle={easy4.puzzle} className="mine" theme="dark" />);
    const root = container.firstElementChild;
    expect(root).toHaveClass("guchopa-player", "guchopa-board-frame", "mine");
    expect(root).toHaveAttribute("data-theme", "dark");
    expect(container.querySelectorAll(".guchopa-player")).toHaveLength(1);
  });

  it("follows the system by default", () => {
    const { container } = render(<Board puzzle={easy4.puzzle} />);
    expect(container.firstElementChild).not.toHaveAttribute("data-theme");
  });

  it("joins the root it is rendered in", () => {
    const { container } = render(
      <Root theme="light">
        <Board puzzle={easy4.puzzle} theme="dark" />
      </Root>,
    );
    expect(container.querySelectorAll(".guchopa-player")).toHaveLength(1);
    const frame = container.querySelector(".guchopa-board-frame");
    expect(frame).not.toHaveClass("guchopa-player");
    expect(frame).not.toHaveAttribute("data-theme");
    expect(container.firstElementChild).toHaveAttribute("data-theme", "light");
  });
});
