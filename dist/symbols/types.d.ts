import type { ReactNode } from "react";
/** How one hand looks and what it is called. */
export interface HandSymbol {
    /** The name of the hand in labels and announcements, for example "rock". */
    label: string;
    /**
     * Draws the hand. The drawing fills the square it is put into and takes its
     * colour from `currentColor`; the board sets a colour per hand.
     */
    render: () => ReactNode;
}
/**
 * The symbols of the three hands. Index `hands` with a `Hand`: 0 is rock, 1
 * is paper and 2 is scissors. A set always describes all three, also when a
 * puzzle uses only the first two.
 */
export interface SymbolSet {
    hands: readonly [rock: HandSymbol, paper: HandSymbol, scissors: HandSymbol];
}
