import { describe, expect, it } from "vitest";
import { markedColumns, showColumns } from "./sideways.js";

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
});
