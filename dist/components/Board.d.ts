import { type Ref } from "react";
import type { Action, Cell, Edge, Hand, Line, Puzzle } from "../engine/types.js";
import { type Messages } from "../messages.js";
import { type Grid } from "../state/geometry.js";
import { type ViolationMarks } from "../state/rules.js";
import type { SymbolSet } from "../symbols/types.js";
import { type Theme } from "./root.js";
/** The hands that a cell is said to be able to take, drawn small in the cell. */
export interface CellCandidates {
    cell: Cell;
    /** The hands that are still possible. */
    hands: readonly Hand[];
    /** Hands to draw crossed out: the cell cannot take them. */
    struck?: readonly Hand[] | undefined;
}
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
     * What a step would do, as a preview in cells that are empty. A placement
     * draws its hand small, in place of the note of the cell. An elimination
     * draws its hand crossed out in the note; a cell without a note shows all
     * hands for it, since the two others are what the elimination leaves.
     */
    ghosts?: readonly Action[] | undefined;
    /**
     * Hands to draw in empty cells for as long as the highlight lasts, whatever
     * note the cell has. They take the place of a ghost hand as well; the
     * elimination of a ghost still crosses its hand out.
     */
    candidates?: readonly CellCandidates[] | undefined;
    /**
     * The cell whose hand is only assumed, as in a what-if. It wears a mark of
     * its own, which tells it from the cells that the assumption leads to.
     */
    assumed?: Cell | undefined;
}
/** What a host can ask of a rendered board. */
export interface BoardHandle {
    /**
     * Moves the keyboard focus to a cell. The browser scrolls to a cell that is
     * out of view unless the options say `preventScroll`.
     */
    focusCell(cell: Cell, options?: FocusOptions): void;
}
/** The properties of `Board`. */
export interface BoardProps {
    puzzle: Puzzle;
    /** The hands on the board, givens included. Defaults to the givens of the puzzle. */
    cells?: Grid | undefined;
    /**
     * The hands that every empty cell is seen to be able to take, as bit masks
     * in the shape of the board: bit `h` stands for hand `h`. `shownNotes` gives
     * them for a game. They are drawn small, each hand in a place of its own,
     * and named in the label of the cell. Default: no cell shows any.
     */
    notes?: readonly (readonly number[])[] | undefined;
    /** The cell that shows the selection ring and is the tab stop of the grid. */
    selected?: Cell | null | undefined;
    /**
     * The entries to mark as wrong. Where the board is wider than its frame and
     * scrolls in it, a new list on the same `cells` scrolls it to them, as after
     * a check, so keep it stable. A list that comes with new `cells`, as after
     * an edit, does not.
     */
    flagged?: readonly Cell[] | undefined;
    /** The cells and signs to mark as breaking a rule; see `violationMarks`. */
    marks?: ViolationMarks | undefined;
    /**
     * What to emphasise. Where the board is wider than its frame and scrolls in
     * it, a new object scrolls it to what is marked, so keep it stable.
     */
    highlight?: BoardHighlight | undefined;
    /** Shows the board in its completed state. */
    solved?: boolean | undefined;
    /**
     * Whether the hands hop, one after the other, when the board becomes
     * solved. Default: `true`.
     */
    celebrate?: boolean | undefined;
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
 * `--guchopa-cell-max`. Where not even cells of `--guchopa-cell-min` fit, the
 * board scrolls sideways in its frame.
 */
export declare function Board({ puzzle, cells, notes, selected, flagged, marks, highlight, solved, celebrate, interactive, label, symbols, messages, theme, className, describedBy, onCellTap, onCellFocus, ref, }: BoardProps): import("react").JSX.Element;
