/*
 * A board that is wider than its frame scrolls sideways in it. A hint would
 * then speak of cells that are out of sight, so the frame scrolls to what a
 * highlight marks.
 */
import type { Cell } from "../engine/types.js";
import type { BoardHighlight } from "./Board.js";
import { elementOfCell } from "./CellView.js";

/** Some columns of a board, from the first to the last. */
export interface Columns {
  first: number;
  last: number;
}

/** What is shown of the board beside the columns that the frame scrolls to, in CSS pixels. */
const MARGIN = 8;

function columnsOf(cells: readonly Cell[]): Columns[] {
  if (cells.length === 0) return [];
  const columns = cells.map(({ col }) => col);
  return [{ first: Math.min(...columns), last: Math.max(...columns) }];
}

/**
 * The columns that a highlight is about, best choice first: those of
 * everything that it marks, and those of the cells that are about to change.
 * A row that it tints goes through all columns and asks for none of them.
 */
export function markedColumns({
  lines = [],
  cells = [],
  edges = [],
  groups = [],
  targets = [],
}: BoardHighlight): Columns[] {
  const tinted = lines.flatMap((line) => ("col" in line ? [{ row: 0, col: line.col }] : []));
  const joined = edges.flatMap(({ row, col, dir }) =>
    dir === "right"
      ? [
          { row, col },
          { row, col: col + 1 },
        ]
      : [{ row, col }],
  );
  return [
    ...columnsOf([...tinted, ...cells, ...joined, ...groups.flat(), ...targets]),
    ...columnsOf(targets),
  ];
}

/**
 * Scrolls the frame of a board sideways, as little as it takes, to the first
 * of the choices that it can show as a whole. It leaves the page around it
 * where it is, and does nothing where the whole board is in view.
 */
export function showColumns(frame: Element, choices: readonly Columns[]) {
  const room = frame.clientWidth;
  if (frame.scrollWidth <= room) return;
  const { left: edge } = frame.getBoundingClientRect();
  const cellIn = (col: number) => elementOfCell(frame, { row: 0, col });
  for (const { first, last } of choices) {
    const [start, end] = [cellIn(first), cellIn(last)];
    if (start === null || end === null) return;
    // Beyond the first and the last column there is nothing more to show.
    const before = cellIn(first - 1) === null ? 0 : MARGIN;
    const behind = cellIn(last + 1) === null ? 0 : MARGIN;
    const from = start.getBoundingClientRect().left - edge - before;
    const to = end.getBoundingClientRect().right - edge + behind;
    if (to - from > room) continue;
    if (from < 0) frame.scrollLeft += from;
    else if (to > room) frame.scrollLeft += to - room;
    return;
  }
}
