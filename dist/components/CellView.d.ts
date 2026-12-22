import type { Cell, Hand } from "../engine/types.js";
import type { SymbolSet } from "../symbols/types.js";
/** How a hint emphasises a cell, strongest first. */
export type CellHighlight = "target" | "cell" | "line";
/** The properties of `CellView`. */
export interface CellViewProps {
    row: number;
    col: number;
    /** The hand in the cell, or `null` when it is empty. */
    hand: Hand | null;
    /** A hand to draw small, as a preview, while the cell is empty. */
    ghost: Hand | null;
    given: boolean;
    selected: boolean;
    /** Whether the cell is the one stop of the grid in the tab order. */
    tabbable: boolean;
    /** The last check found the entry to be wrong. */
    flagged: boolean;
    /** The cell takes part in a rule violation. */
    conflict: boolean;
    highlight: CellHighlight | null;
    /**
     * The number of an empty cell along a line that a hint marks, counted from
     * one, drawn small in its corner. The name of the cell says where it is,
     * so the number is for the eye only.
     */
    ordinal?: number | null | undefined;
    /** The accessible name of the cell. */
    label: string;
    /**
     * A cell of a board that is only a picture: it takes no focus and has no
     * role or name of its own.
     */
    inert?: boolean | undefined;
    symbols: SymbolSet;
}
/** One cell of the board. */
export declare const CellView: import("react").MemoExoticComponent<({ row, col, hand, ghost, given, selected, tabbable, flagged, conflict, highlight, ordinal, label, inert, symbols, }: CellViewProps) => import("react").JSX.Element>;
/** The cell that an element of the board belongs to, or `null` for any other element. */
export declare function cellOfElement(element: Element | null): Cell | null;
