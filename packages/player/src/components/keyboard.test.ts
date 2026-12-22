import { describe, expect, it } from "vitest";
import type { Rules } from "../engine/types.js";
import { keyCommand, type KeyStroke } from "./keyboard.js";

const TWO: Rules = { hands: 2 };
const THREE: Rules = { hands: 3 };

function stroke(key: string, modifiers: Partial<KeyStroke> = {}): KeyStroke {
  return { key, ctrlKey: false, metaKey: false, shiftKey: false, altKey: false, ...modifiers };
}

function action(key: string, modifiers: Partial<KeyStroke> = {}, rules = TWO) {
  return keyCommand(stroke(key, modifiers), rules, 123)?.action ?? null;
}

/** What a key does with three hands while the notes are on. */
function noted(key: string) {
  return keyCommand(stroke(key), THREE, 123, true)?.action ?? null;
}

describe("keyCommand", () => {
  it("moves the selection with the arrow keys", () => {
    expect(action("ArrowUp")).toEqual({ type: "move", direction: "up" });
    expect(action("ArrowDown")).toEqual({ type: "move", direction: "down" });
    expect(action("ArrowLeft")).toEqual({ type: "move", direction: "left" });
    expect(action("ArrowRight")).toEqual({ type: "move", direction: "right" });
  });

  it("places hands with digits and letters, in either case", () => {
    for (const key of ["1", "r", "R"]) expect(action(key)).toEqual({ type: "place", hand: 0 });
    for (const key of ["2", "p", "P"]) expect(action(key)).toEqual({ type: "place", hand: 1 });
  });

  it("knows scissors only when three hands are in play", () => {
    for (const key of ["3", "s", "S"]) {
      expect(action(key)).toBeNull();
      expect(action(key, {}, THREE)).toEqual({ type: "toggleHand", hand: 2 });
    }
  });

  it("does with three hands what the buttons of the palette do", () => {
    for (const [hand, keys] of [
      [0, ["1", "r", "R"]],
      [1, ["2", "p", "P"]],
      [2, ["3", "s", "S"]],
    ] as const) {
      for (const key of keys) {
        expect(action(key, {}, THREE)).toEqual({ type: "toggleHand", hand });
        expect(noted(key)).toEqual({ type: "toggleNote", hand });
      }
    }
    // Whatever the notes say, these keys fill and empty the cell.
    expect(noted(" ")).toEqual({ type: "cycle", at: 123 });
    expect(noted("0")).toEqual({ type: "clear" });
  });

  it("turns the notes on and off with N, with three hands only", () => {
    for (const key of ["n", "N"]) {
      expect(action(key, {}, THREE)).toEqual({ type: "notes" });
      expect(noted(key)).toEqual({ type: "notes" });
      expect(action(key)).toBeNull();
    }
    expect(action("n", { ctrlKey: true }, THREE)).toBeNull();
    expect(keyCommand(stroke("n"), THREE, 0)?.onBoard).toBe(false);
  });

  it("empties the cell", () => {
    for (const key of ["0", "Backspace", "Delete"]) expect(action(key)).toEqual({ type: "clear" });
  });

  it("cycles the cell with the time of the key press", () => {
    expect(action(" ")).toEqual({ type: "cycle", at: 123 });
    expect(action("Enter")).toEqual({ type: "cycle", at: 123 });
  });

  it("undoes and redoes", () => {
    expect(action("z", { ctrlKey: true })).toEqual({ type: "undo" });
    expect(action("z", { metaKey: true })).toEqual({ type: "undo" });
    expect(action("Z", { ctrlKey: true, shiftKey: true })).toEqual({ type: "redo" });
    expect(action("Z", { metaKey: true, shiftKey: true })).toEqual({ type: "redo" });
    expect(action("y", { ctrlKey: true })).toEqual({ type: "redo" });
    expect(action("y", { metaKey: true })).toBeNull();
  });

  it("removes the selection with Escape", () => {
    expect(action("Escape")).toEqual({ type: "select", cell: null });
  });

  it("asks for a hint with H, in either case and with either rule set", () => {
    expect(action("h")).toEqual({ type: "hint" });
    expect(action("H", { shiftKey: true })).toEqual({ type: "hint" });
    expect(action("h", {}, THREE)).toEqual({ type: "hint" });
    // Ctrl+H and Cmd+H belong to the browser and the system.
    expect(action("h", { ctrlKey: true })).toBeNull();
    expect(action("h", { metaKey: true })).toBeNull();
  });

  it("says which keys belong to the board", () => {
    const onBoard = (key: string, modifiers: Partial<KeyStroke> = {}) =>
      keyCommand(stroke(key, modifiers), TWO, 0)?.onBoard;
    for (const key of ["ArrowUp", "1", "p", "0", "Backspace", " ", "Enter"]) {
      expect(onBoard(key)).toBe(true);
    }
    expect(onBoard("Escape")).toBe(false);
    expect(onBoard("h")).toBe(false);
    expect(onBoard("z", { ctrlKey: true })).toBe(false);
  });

  it("leaves every other key alone", () => {
    for (const key of ["a", "4", "9", "Tab", "Home", "F5", "Shift", "!"]) {
      expect(action(key)).toBeNull();
    }
    expect(action("r", { ctrlKey: true })).toBeNull();
    expect(action("p", { metaKey: true })).toBeNull();
    expect(action("1", { altKey: true })).toBeNull();
    expect(action("ArrowLeft", { altKey: true })).toBeNull();
    expect(action("z", { ctrlKey: true, altKey: true })).toBeNull();
  });
});
