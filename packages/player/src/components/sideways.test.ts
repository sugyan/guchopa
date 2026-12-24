import { afterEach, describe, expect, it, vi } from "vitest";
import { markedColumns, showAtHeight, showCells, showColumns } from "./sideways.js";

afterEach(() => {
  vi.restoreAllMocks();
});

describe("the columns that a highlight is about", () => {
  it("are those of everything that it marks, and then those of its targets", () => {
    expect(
      markedColumns({
        lines: [{ row: 3 }],
        cells: [
          { row: 3, col: 4 },
          { row: 3, col: 6 },
        ],
        targets: [{ row: 3, col: 5 }],
      }),
    ).toEqual([
      { first: 4, last: 6 },
      { first: 5, last: 5 },
    ]);
  });

  it("count a column that it tints, both ends of a sign and the cells of a group", () => {
    expect(markedColumns({ lines: [{ row: 0 }, { col: 7 }] })).toEqual([{ first: 7, last: 7 }]);
    expect(
      markedColumns({
        edges: [
          { row: 1, col: 4, dir: "right" },
          { row: 1, col: 3, dir: "down" },
        ],
      }),
    ).toEqual([{ first: 3, last: 5 }]);
    expect(
      markedColumns({
        groups: [
          [
            { row: 2, col: 8 },
            { row: 2, col: 9 },
          ],
          [{ row: 5, col: 1 }],
        ],
      }),
    ).toEqual([{ first: 1, last: 9 }]);
  });

  it("are none for a row alone and for hands that are only drawn", () => {
    expect(markedColumns({ lines: [{ row: 2 }] })).toEqual([]);
    expect(
      markedColumns({ ghosts: [{ kind: "place", cell: { row: 0, col: 5 }, hand: 1 }] }),
    ).toEqual([]);
  });
});

/**
 * A frame of 328 pixels, 16 pixels from the edge of the window, with a row of
 * twelve cells of 32 pixels, 4 pixels apart. Nothing is laid out here, so the
 * places are given by hand and follow the scrolling.
 */
function scene({ room = 328, scrolled = 0 } = {}): HTMLElement {
  const frame = document.createElement("div");
  Object.defineProperties(frame, {
    clientWidth: { value: room },
    scrollWidth: { value: Math.max(room, 428) },
  });
  frame.scrollLeft = scrolled;
  frame.getBoundingClientRect = () => new DOMRect(16, 0, room, 428);
  for (let col = 0; col < 12; col += 1) {
    const cell = document.createElement("div");
    cell.className = "guchopa-cell";
    cell.dataset.row = "0";
    cell.dataset.col = String(col);
    cell.getBoundingClientRect = () => new DOMRect(16 + col * 36 - frame.scrollLeft, 0, 32, 32);
    frame.append(cell);
  }
  return frame;
}

describe("the frame of a board that is wider than it", () => {
  /** How far a frame is scrolled after it has shown some columns. */
  const after = (frame: HTMLElement, ...choices: [first: number, last: number][]) => {
    showColumns(
      frame,
      choices.map(([first, last]) => ({ first, last })),
    );
    return frame.scrollLeft;
  };

  it("scrolls as little as it takes, and shows a little of what lies beside the columns", () => {
    // The last cell ends 428 pixels from the start of the board, where the board ends as well.
    expect(after(scene(), [11, 11])).toBe(428 - 328);
    expect(after(scene(), [9, 10])).toBe(392 + 8 - 328);
    expect(after(scene({ scrolled: 100 }), [2, 4])).toBe(72 - 8);
    expect(after(scene({ scrolled: 100 }), [0, 4])).toBe(0);
  });

  it("stays where it is when they are in view", () => {
    expect(after(scene(), [0, 8])).toBe(0);
    expect(after(scene({ scrolled: 50 }), [3, 8])).toBe(50);
  });

  it("takes the next choice where one does not fit, and none where none does", () => {
    expect(after(scene(), [0, 11], [10, 10])).toBe(392 + 8 - 328);
    expect(after(scene(), [0, 11], [1, 11])).toBe(0);
    expect(after(scene())).toBe(0);
  });

  it("does nothing on a board that is in view as a whole", () => {
    expect(after(scene({ room: 428 }), [11, 11])).toBe(0);
  });

  /** How far a frame is scrolled after it has shown the cells of some columns, in different rows. */
  const afterCells = (frame: HTMLElement, ...columns: number[]) => {
    showCells(
      frame,
      columns.map((col, row) => ({ row, col })),
    );
    return frame.scrollLeft;
  };

  it("scrolls to all of some cells where they fit", () => {
    expect(afterCells(scene(), 11)).toBe(428 - 328);
    // The one is in view already, and the other one comes into view beside it.
    expect(afterCells(scene(), 9, 4)).toBe(356 + 8 - 328);
    expect(afterCells(scene({ scrolled: 100 }), 0, 0)).toBe(0);
    expect(afterCells(scene({ scrolled: 50 }), 3, 8)).toBe(50);
  });

  it("stays at the cell in view, or goes to the nearest one, where they do not fit", () => {
    expect(afterCells(scene(), 11, 0)).toBe(0);
    expect(afterCells(scene({ scrolled: 100 }), 0, 11)).toBe(100);
    // Neither is in view as a whole: the first column is 40 pixels away and the last one 60.
    expect(afterCells(scene({ scrolled: 40 }), 11, 0)).toBe(0);
    // Now they are 70 and 30 pixels away.
    expect(afterCells(scene({ scrolled: 70 }), 0, 11)).toBe(100);
  });

  it("stays where it is when the page scrolls to the height of a cell", () => {
    // The browser scrolls the frame as well, here to its first column.
    const scroll = vi.spyOn(Element.prototype, "scrollIntoView").mockImplementation(function (
      this: Element,
    ) {
      const frame = this.closest(".guchopa-board-frame");
      if (frame !== null) frame.scrollLeft = 0;
    });
    const frame = scene({ scrolled: 100 });
    frame.className = "guchopa-board-frame";
    const [cell] = frame.children;
    if (cell === undefined) throw new Error("the frame has no cells");
    showAtHeight(cell);
    expect(scroll.mock.contexts).toEqual([cell]);
    expect(frame.scrollLeft).toBe(100);

    const button = document.createElement("button");
    showAtHeight(button);
    expect(scroll.mock.contexts).toEqual([cell, button]);
  });

  it("does nothing for no cell, and on a board that is in view as a whole", () => {
    expect(afterCells(scene({ scrolled: 50 }))).toBe(50);
    expect(afterCells(scene({ room: 428 }), 11)).toBe(0);
  });
});
