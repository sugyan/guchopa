import type { Cell, Edge, Hand, Line } from "../engine/types.js";
/** A grid of hands as the engine exchanges it: rows of cells, `null` where a cell is empty. */
export type Grid = readonly (readonly (Hand | null)[])[];
/** The hand in `cell`, or `null` when the cell is empty or outside the grid. */
export declare function handAt(grid: Grid, cell: Cell): Hand | null;
/** Whether two cells are the same cell. */
export declare function sameCell(a: Cell, b: Cell): boolean;
/** A string that identifies a cell, for sets and maps. */
export declare function cellKey(cell: Cell): string;
/** A string that identifies an edge, for sets and maps. */
export declare function edgeKey(edge: Edge): string;
/** The two cells an edge joins: its first end, then its right or lower neighbour. */
export declare function edgeEnds(edge: Edge): [Cell, Cell];
/** The lines of a board of the given size: its rows from top to bottom, then its columns from left to right. */
export declare function allLines(size: number): Line[];
/** The cell at position `pos` of a line, counted from the left or from the top. */
export declare function lineCell(line: Line, pos: number): Cell;
/** The cells of a line of a board of the given size, from left to right or from top to bottom. */
export declare function lineCells(line: Line, size: number): Cell[];
/**
 * The edges of a board of the given size: the edges that point right in
 * row-major order, then the edges that point down in row-major order.
 */
export declare function allEdges(size: number): Edge[];
