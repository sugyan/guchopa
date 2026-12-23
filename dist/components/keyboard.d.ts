import type { Rules } from "../engine/types.js";
import type { GameAction } from "../state/types.js";
/** The parts of a keyboard event that decide what a key does. */
export interface KeyStroke {
    key: string;
    ctrlKey: boolean;
    metaKey: boolean;
    shiftKey: boolean;
    altKey: boolean;
}
/** What a key does to a game. */
export interface KeyCommand {
    /** `hint` asks for a hint, which is not a change of the game state. */
    action: GameAction | {
        type: "hint";
    };
    /**
     * Whether the key works on the selected cell or moves the selection. After
     * such a key the keyboard focus belongs on the selected cell.
     */
    onBoard: boolean;
}
/**
 * The keyboard of the player:
 *
 * - the arrow keys move the selection;
 * - `1` or `R` places rock, `2` or `P` paper and, with three hands in play,
 *   `3` or `S` scissors;
 * - `0`, Backspace and Delete empty the cell;
 * - Space and Enter cycle the cell like a tap;
 * - Ctrl+Z or Cmd+Z undoes; with Shift, and as Ctrl+Y, it redoes;
 * - `H` asks for a hint;
 * - Escape removes the selection.
 *
 * Returns `null` for every other key, which the player then leaves alone.
 * `at` is the time of the key press in milliseconds, for cycling.
 */
export declare function keyCommand(stroke: KeyStroke, rules: Rules, at: number): KeyCommand | null;
