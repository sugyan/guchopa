import type { Hand, Rules } from "../engine/types.js";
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
  action: GameAction | { type: "hint" };
  /**
   * Whether the key works on the selected cell or moves the selection. After
   * such a key the keyboard focus belongs on the selected cell.
   */
  onBoard: boolean;
}

const HAND_KEYS: Partial<Record<string, Hand>> = { 1: 0, r: 0, 2: 1, p: 1, 3: 2, s: 2 };

function onBoard(action: GameAction): KeyCommand {
  return { action, onBoard: true };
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
export function keyCommand(stroke: KeyStroke, rules: Rules, at: number): KeyCommand | null {
  if (stroke.altKey) return null;
  const key = stroke.key.length === 1 ? stroke.key.toLowerCase() : stroke.key;

  if (stroke.ctrlKey || stroke.metaKey) {
    if (key === "z") {
      return { action: { type: stroke.shiftKey ? "redo" : "undo" }, onBoard: false };
    }
    if (key === "y" && !stroke.metaKey && !stroke.shiftKey) {
      return { action: { type: "redo" }, onBoard: false };
    }
    return null;
  }

  switch (key) {
    case "ArrowUp":
      return onBoard({ type: "move", direction: "up" });
    case "ArrowDown":
      return onBoard({ type: "move", direction: "down" });
    case "ArrowLeft":
      return onBoard({ type: "move", direction: "left" });
    case "ArrowRight":
      return onBoard({ type: "move", direction: "right" });
    case " ":
    case "Enter":
      return onBoard({ type: "cycle", at });
    case "0":
    case "Backspace":
    case "Delete":
      return onBoard({ type: "clear" });
    case "h":
      return { action: { type: "hint" }, onBoard: false };
    case "Escape":
      return { action: { type: "select", cell: null }, onBoard: false };
  }

  const hand = HAND_KEYS[key];
  return hand !== undefined && hand < rules.hands ? onBoard({ type: "place", hand }) : null;
}
