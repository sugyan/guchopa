import type { Cell, Edge, Hand, Line } from "../engine/types.js";

/** A grid of hands as the engine exchanges it: rows of cells, `null` where a cell is empty. */
export type Grid = readonly (readonly (Hand | null)[])[];

/** The hand in `cell`, or `null` when the cell is empty or outside the grid. */
export function handAt(grid: Grid, cell: Cell): Hand | null {
  return grid[cell.row]?.[cell.col] ?? null;
}

/** Whether two cells are the same cell. */
export function sameCell(a: Cell, b: Cell): boolean {
  return a.row === b.row && a.col === b.col;
}

/** A string that identifies a cell, for sets and maps. */
export function cellKey(cell: Cell): string {
  return `${cell.row},${cell.col}`;
}

/** A string that identifies an edge, for sets and maps. */
export function edgeKey(edge: Edge): string {
  return `${edge.row},${edge.col},${edge.dir}`;
}

/** The two cells an edge joins: its first end, then its right or lower neighbour. */
export function edgeEnds(edge: Edge): [Cell, Cell] {
  const first = { row: edge.row, col: edge.col };
  const second =
    edge.dir === "right"
      ? { row: edge.row, col: edge.col + 1 }
      : { row: edge.row + 1, col: edge.col };
  return [first, second];
}

/** The lines of a board of the given size: its rows from top to bottom, then its columns from left to right. */
export function allLines(size: number): Line[] {
  const lines: Line[] = [];
  for (let row = 0; row < size; row++) lines.push({ row });
  for (let col = 0; col < size; col++) lines.push({ col });
  return lines;
}

/** The cell at position `pos` of a line, counted from the left or from the top. */
export function lineCell(line: Line, pos: number): Cell {
  return "row" in line ? { row: line.row, col: pos } : { row: pos, col: line.col };
}

/** The cells of a line of a board of the given size, from left to right or from top to bottom. */
export function lineCells(line: Line, size: number): Cell[] {
  return Array.from({ length: size }, (_, pos) => lineCell(line, pos));
}

/**
 * The edges of a board of the given size: the edges that point right in
 * row-major order, then the edges that point down in row-major order.
 */
export function allEdges(size: number): Edge[] {
  const edges: Edge[] = [];
  for (let row = 0; row < size; row++) {
    for (let col = 0; col + 1 < size; col++) edges.push({ row, col, dir: "right" });
  }
  for (let row = 0; row + 1 < size; row++) {
    for (let col = 0; col < size; col++) edges.push({ row, col, dir: "down" });
  }
  return edges;
}
