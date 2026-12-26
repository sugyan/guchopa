import type { Hand } from "../engine/types.js";
import type { Messages } from "../messages.js";
import { type EntryRefusal } from "../state/reducer.js";
import type { GameState } from "../state/types.js";
import type { SymbolSet } from "../symbols/types.js";
/** The properties of `Palette`. */
export interface PaletteProps {
    /** The game, whose selected cell the buttons are about. */
    state: GameState;
    /** Whether the buttons of the hands write notes. */
    noting: boolean;
    symbols: SymbolSet;
    messages: Messages;
    /** A hand was pressed that `entryRefusal` has nothing against. */
    onHand: (hand: Hand) => void;
    onErase: () => void;
    /** A button was pressed that does nothing at the moment: that of a hand, or for `null` to erase. */
    onRefused: (reason: EntryRefusal, hand: Hand | null) => void;
    onNotingChange: (noting: boolean) => void;
    onAutoCandidatesChange: (on: boolean) => void;
}
/**
 * The buttons with which the three-hand game is entered: one for every hand
 * and one to erase, for the selected cell, and under them two switches. One
 * turns the hands into parts of the note of an empty cell, the other one
 * turns automatic candidates on.
 *
 * A button of a hand is pressed in while the cell holds the hand or, for
 * notes, while the cell shows it. A button that would do nothing is disabled
 * and says why, to assistive technology in its description and to everybody
 * when it is pressed.
 */
export declare function Palette({ state, noting, symbols, messages, onHand, onErase, onRefused, onNotingChange, onAutoCandidatesChange, }: PaletteProps): import("react").JSX.Element;
