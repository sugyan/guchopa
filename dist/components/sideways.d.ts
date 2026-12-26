import type { Cell } from "../engine/types.js";
import type { BoardHighlight } from "./Board.js";
/** Some columns of a board, from the first to the last. */
export interface Columns {
    first: number;
    last: number;
}
/**
 * The columns that a highlight is about, best choice first: those of
 * everything that it marks, and those of the cells that are about to change.
 * A row that it tints goes through all columns and asks for none of them.
 */
export declare function markedColumns({ lines, cells, edges, groups, targets, }: BoardHighlight): Columns[];
/**
 * Scrolls the frame of a board sideways, as little as it takes, to the first
 * of the choices that it can show as a whole. It leaves the page around it
 * where it is, and does nothing where the whole board is in view.
 */
export declare function showColumns(frame: Element, choices: readonly Columns[]): void;
/**
 * Scrolls the frame of a board sideways to some cells, as `showColumns` does:
 * to all of them, or else to the one that is nearest to what is in view, so
 * that the frame stays where it is when it shows one of them already.
 */
export declare function showCells(frame: Element, cells: readonly Cell[]): void;
/**
 * Scrolls the page to an element as `show` does. When it is a cell, the page
 * scrolls to the height of the cell, and the frame of its board does not
 * scroll sideways to it.
 */
export declare function showAtHeight(element: Element): void;
