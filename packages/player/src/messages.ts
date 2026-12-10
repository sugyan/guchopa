import type { Difficulty } from "./engine/types.js";
import type { Assists } from "./state/types.js";

/** How a cell relates to one of its neighbours through a sign, seen from the cell. */
export interface SignRelation {
  /** `wins`: the cell beats the neighbour; `loses`: the neighbour beats the cell. */
  relation: "same" | "differ" | "wins" | "loses";
  neighbour: "left" | "right" | "above" | "below";
}

/** Everything the label of a cell can mention. */
export interface CellDescription {
  /** Zero-based. */
  row: number;
  /** Zero-based. */
  col: number;
  /** The name of the hand in the cell, or `null` when the cell is empty. */
  hand: string | null;
  given: boolean;
  /** The last check found the entry to be wrong. */
  flagged: boolean;
  /** The cell takes part in a rule violation that the board shows. */
  conflict: boolean;
  signs: readonly SignRelation[];
}

/**
 * Every string the player shows or announces. The module is the single place
 * to translate or reword the user interface: pass a replacement to the
 * `messages` prop of a component.
 */
export interface Messages {
  /** The accessible name of the board. */
  boardLabel(size: number): string;
  /** The accessible name of a cell. */
  cellLabel(cell: CellDescription): string;
  /** How to play with the keyboard; `hands` are the names of the hands in play. */
  keyboardHelp(hands: readonly string[]): string;
  /** The names of the difficulty tiers. */
  difficulty: Record<Difficulty, string>;
  /** The accessible name of the difficulty badge. */
  difficultyLabel(name: string): string;
  newPuzzle: string;
  /** The accessible name of the group of buttons under the board. */
  controls: string;
  undo: string;
  redo: string;
  reset: string;
  check: string;
  hint: string;
  resetTitle: string;
  resetMessage: string;
  resetConfirm: string;
  cancel: string;
  /** What a check found: the number of entries that differ from the solution. */
  checkResult(mistakes: number): string;
  solvedTitle: string;
  /** The line under the title of the completion banner. */
  solvedDetail(assists: Assists): string;
  /** What assistive technology announces when the board is solved. */
  solvedAnnouncement: string;
}

const NEIGHBOURS: Record<SignRelation["neighbour"], string> = {
  left: "the cell on its left",
  right: "the cell on its right",
  above: "the cell above",
  below: "the cell below",
};

const RELATIONS: Record<SignRelation["relation"], string> = {
  same: "same as",
  differ: "different from",
  wins: "beats",
  loses: "loses to",
};

function counted(count: number, one: string, many: string): string {
  return `${count} ${count === 1 ? one : many}`;
}

/** The English user interface. */
export const defaultMessages: Messages = {
  boardLabel: (size) => `Puzzle board, ${size} by ${size} cells`,
  cellLabel: (cell) => {
    const parts = [`Row ${cell.row + 1}`, `column ${cell.col + 1}`, cell.hand ?? "empty"];
    if (cell.given) parts.push("given");
    if (cell.flagged) parts.push("incorrect");
    if (cell.conflict) parts.push("breaks a rule");
    const signs = cell.signs.map(
      (sign) => `${RELATIONS[sign.relation]} ${NEIGHBOURS[sign.neighbour]}`,
    );
    return signs.length === 0 ? parts.join(", ") : `${parts.join(", ")}; ${signs.join(", ")}`;
  },
  keyboardHelp: (hands) => {
    const keys = hands.map((hand, index) => `${index + 1} for ${hand}`).join(", ");
    return `Use the arrow keys to move between cells. Press ${keys}, or 0 to empty the cell.`;
  },
  difficulty: {
    easy: "Easy",
    medium: "Medium",
    hard: "Hard",
    expert: "Expert",
    master: "Master",
  },
  difficultyLabel: (name) => `Difficulty: ${name}`,
  newPuzzle: "New puzzle",
  controls: "Game controls",
  undo: "Undo",
  redo: "Redo",
  reset: "Reset",
  check: "Check",
  hint: "Hint",
  resetTitle: "Reset the puzzle?",
  resetMessage: "All your entries will be removed. This cannot be undone.",
  resetConfirm: "Reset",
  cancel: "Cancel",
  checkResult: (mistakes) =>
    mistakes === 0
      ? "No mistakes so far."
      : `${counted(mistakes, "entry is", "entries are")} incorrect.`,
  solvedTitle: "Solved!",
  solvedDetail: ({ checks, hints }) => {
    const used = [
      ...(checks > 0 ? [counted(checks, "check", "checks")] : []),
      ...(hints > 0 ? [counted(hints, "hint", "hints")] : []),
    ];
    return used.length === 0 ? "Without any checks or hints." : `With ${used.join(" and ")}.`;
  },
  solvedAnnouncement: "Puzzle solved.",
};
