import { type Ref } from "react";
import type { Action, Cell, Edge, Line, Puzzle } from "../engine/types.js";
import { type Messages } from "../messages.js";
import { type Grid } from "../state/geometry.js";
import { type ViolationMarks } from "../state/rules.js";
import type { SymbolSet } from "../symbols/types.js";
import { type Theme } from "./root.js";
/**
 * What a board emphasises on top of the game itself, for example to
 * illustrate a hint. Everything is optional.
 */
export interface BoardHighlight {
    /**
     * Rows and columns to tint. Their empty cells carry their number along the
     * line in a corner, except where two of the lines cross.
     */
    lines?: readonly Line[] | undefined;
    /** Cells to emphasise, such as the cells a deduction starts from. */
    cells?: readonly Cell[] | undefined;
    /** Signs to emphasise. An edge without a sign shows nothing. */
    edges?: readonly Edge[] | undefined;
    /**
     * Sets of cells to show as belonging together, such as the cells of which
     * a deduction says that one of them holds a hand. Each set gets one
     * outline, around the smallest rectangle of cells that holds it, so two
     * sets that lie side by side can be told apart. A set without a cell
     * shows nothing.
     */
    groups?: readonly (readonly Cell[])[] | undefined;
    /** Cells to mark as the ones that are about to change. */
    targets?: readonly Cell[] | undefined;
    /**
     * Placements to preview: the hand is drawn small while its cell is empty. Eliminations concern the notes of the three-hand game, which the
     * board does not draw; they are accepted and show nothing.
     */
    ghosts?: readonly Action[] | undefined;
}
/** What a host can ask of a rendered board. */
export interface BoardHandle {
    /** Moves the keyboard focus to a cell. */
    focusCell(cell: Cell): void;
}
/** The properties of `Board`. */
export interface BoardProps {
    puzzle: Puzzle;
    /** The hands on the board, givens included. Defaults to the givens of the puzzle. */
    cells?: Grid | undefined;
    /** The cell that shows the selection ring and is the tab stop of the grid. */
    selected?: Cell | null | undefined;
    /** The entries to mark as wrong. */
    flagged?: readonly Cell[] | undefined;
    /** The cells and signs to mark as breaking a rule; see `violationMarks`. */
    marks?: ViolationMarks | undefined;
    highlight?: BoardHighlight | undefined;
    /** Shows the board in its completed state. */
    solved?: boolean | undefined;
    /**
     * `false` makes the board a picture, for example to illustrate a rule: it
     * takes no focus and no input, and assistive technology sees one image
     * that is named by `label`. Default: `true`.
     */
    interactive?: boolean | undefined;
    /** The accessible name of the board. Default: `messages.boardLabel`. */
    label?: string | undefined;
    symbols?: SymbolSet | undefined;
    messages?: Messages | undefined;
    /** Used when the board is not rendered inside another component of the player. */
    theme?: Theme | undefined;
    className?: string | undefined;
    /** The `id` of an element that describes the grid, such as keyboard instructions. */
    describedBy?: string | undefined;
    /** A cell was tapped, clicked or activated by assistive technology. */
    onCellTap?: ((cell: Cell) => void) | undefined;
    /** The keyboard focus moved to a cell. */
    onCellFocus?: ((cell: Cell) => void) | undefined;
    ref?: Ref<BoardHandle> | undefined;
}
/**
 * The board of a puzzle: an accessible grid of cells with the signs drawn on
 * the borders between them. The board only displays what it is given and
 * reports taps and focus; `Player` adds the game around it. With
 * `interactive={false}` it is a picture of a board and reports nothing.
 *
 * The cells grow with the width the board is given, up to
 * `--guchopa-cell-max`.
 */
export declare function Board({ puzzle, cells, selected, flagged, marks, highlight, solved, interactive, label, symbols, messages, theme, className, describedBy, onCellTap, onCellFocus, ref, }: BoardProps): import("react").JSX.Element;
