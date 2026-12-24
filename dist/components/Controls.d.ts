import type { Messages } from "../messages.js";
/** The properties of `Controls`. */
export interface ControlsProps {
    messages: Messages;
    canUndo: boolean;
    canRedo: boolean;
    canReset: boolean;
    canCheck: boolean;
    onUndo: () => void;
    onRedo: () => void;
    onReset: () => void;
    /** The Check button exists only when a handler is given. */
    onCheck?: (() => void) | undefined;
    /** The Hint button exists only when a handler is given. */
    onHint?: (() => void) | undefined;
    canHint?: boolean | undefined;
    /** A hint is being worked out: the Hint button is busy. */
    hintBusy?: boolean | undefined;
}
/** The buttons under the board: undo, redo, reset and, if wanted, check and hint. */
export declare function Controls({ messages, canUndo, canRedo, canReset, canCheck, onUndo, onRedo, onReset, onCheck, onHint, canHint, hintBusy, }: ControlsProps): import("react").JSX.Element;
