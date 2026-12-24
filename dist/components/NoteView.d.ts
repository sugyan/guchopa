import type { SymbolSet } from "../symbols/types.js";
/** The properties of `NoteView`. */
export interface NoteViewProps {
    /** The hands to draw, as a mask. */
    note: number;
    /** The hands to draw crossed out, as a mask, whether `note` holds them or not. */
    struck?: number | undefined;
    symbols: SymbolSet;
}
/**
 * The hands that a cell can still take, drawn small. Every hand has a place
 * of its own, from the left rock, paper and scissors, so that the place alone
 * tells the hand where the drawing is too small to be sure of. A hand that is
 * ruled out can be drawn as well, with a line through it. It is decoration for
 * assistive technology: the label of the cell names the hands.
 */
export declare const NoteView: import("react").MemoExoticComponent<({ note, struck, symbols }: NoteViewProps) => import("react").JSX.Element>;
