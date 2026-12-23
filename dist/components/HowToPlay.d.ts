import type { Rules } from "../engine/types.js";
import { type Messages } from "../messages.js";
import type { SymbolSet } from "../symbols/types.js";
import { type Theme } from "./root.js";
/** The properties of `HowToPlay`. */
export interface HowToPlayProps {
    /** The game to explain. */
    rules: Rules;
    /** Whether the Check button is explained. Default: `true`. */
    checks?: boolean | undefined;
    /** Whether the Hint button is explained. Default: `true`. */
    hints?: boolean | undefined;
    /**
     * Whether the text says that rule violations are marked while the board is
     * filled, as a player with `ruleFeedback="live"` does. Default: `true`.
     */
    liveFeedback?: boolean | undefined;
    symbols?: SymbolSet | undefined;
    messages?: Messages | undefined;
    /** Used when the dialog is not rendered inside another component of the player. */
    theme?: Theme | undefined;
    /** The dialog was closed: by its button, the Escape key or a press outside. */
    onClose: () => void;
}
/** Whether `HowToPlay` can explain a game. So far it explains the two-hand game. */
export declare function hasHowToPlay(rules: Rules): boolean;
/**
 * A modal dialog that explains a game: its rules, each with a small picture
 * of a board, how hands are entered, and what the buttons for help do.
 * Render it while it is open and remove it in `onClose`.
 *
 * Throws while rendering for a game without a description; `hasHowToPlay`
 * tells beforehand.
 */
export declare function HowToPlay({ rules, checks, hints, liveFeedback, symbols, messages, theme, onClose, }: HowToPlayProps): import("react").JSX.Element;
