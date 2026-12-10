import type { Hand, Puzzle, Rules, Sign } from "../engine/types.js";
import type { Messages } from "../messages.js";
import { quota, violationMarks, violations, type ViolationMarks } from "../state/rules.js";
import type { SymbolSet } from "../symbols/types.js";

/** A small board that shows a rule at work. */
export interface HelpPicture {
  puzzle: Puzzle;
  /** The hands on the board. */
  cells: (Hand | null)[][];
  /** The rule violations on the board, marked as the player marks them. */
  marks: ViolationMarks;
  /** Says in words what the picture shows. */
  caption: string;
}

/** One rule of a game: its text and a picture of it. */
export interface HelpRule {
  /** A stable name for the rule, for keys and tests. */
  id: string;
  text: string;
  picture: HelpPicture;
}

/** The sign on an edge of a drawing: the row and the column of its first cell, and the sign. */
type Placed = readonly [row: number, col: number, sign: Sign];

const HANDS: Record<string, Hand | null> = { ".": null, R: 0, P: 1, S: 2 };

/** A square board from rows of the letters `.`, `R`, `P` and `S`, with signs on some edges. */
function draw(
  rules: Rules,
  rows: readonly string[],
  signs: { right?: readonly Placed[]; down?: readonly Placed[] } = {},
): Pick<HelpPicture, "puzzle" | "cells" | "marks"> {
  const size = rows.length;
  const cells = rows.map((row) => Array.from(row, (letter) => HANDS[letter] ?? null));
  const empty = <T>(height: number, width: number): (T | null)[][] =>
    Array.from({ length: height }, () => Array.from({ length: width }, () => null));
  const right = empty<Sign>(size, size - 1);
  const down = empty<Sign>(size - 1, size);
  for (const [row, col, sign] of signs.right ?? []) (right[row] ?? [])[col] = sign;
  for (const [row, col, sign] of signs.down ?? []) (down[row] ?? [])[col] = sign;
  // The hands are entries, not givens: a picture shows a board in play.
  const puzzle: Puzzle = { rules, size, givens: empty(size, size), signs: { right, down } };
  return { puzzle, cells, marks: violationMarks(violations(puzzle, cells), cells) };
}

/**
 * The rules of the two-hand game. In the first two pictures the first row
 * keeps the rule and the third one breaks it. On a board this small, three
 * equal hands in a row are also one too many for the row.
 */
function twoHandRules(rules: Rules, symbols: SymbolSet, messages: Messages): HelpRule[] {
  const { help } = messages;
  const name = (hand: Hand) => symbols.hands[hand].label;
  const fine = { row: 0 };
  const broken = { row: 2 };

  const noThree = draw(rules, ["RRPP", "....", "PPPR", "...."]);
  const balance = draw(rules, ["RPRP", "....", "RPRR", "...."]);
  const signs = draw(rules, ["RR..", "..PR", "R.R.", "P.R."], {
    right: [
      [0, 0, "same"],
      [1, 2, "differ"],
    ],
    down: [
      [2, 0, "differ"],
      [2, 2, "same"],
    ],
  });

  return [
    {
      id: "no-three",
      text: help.noThree,
      picture: {
        ...noThree,
        caption: help.noThreeExample({ fine, broken, hand: name(1) }),
      },
    },
    {
      id: "balance",
      text: help.balance([name(0), name(1)]),
      picture: {
        ...balance,
        caption: help.balanceExample({
          fine,
          line: broken,
          hand: name(0),
          count: 3,
          quota: quota(rules, balance.puzzle.size),
        }),
      },
    },
    { id: "signs", text: help.signs, picture: { ...signs, caption: help.signsExample } },
  ];
}

/**
 * The rules of a game as texts with pictures, or `null` for a game that has
 * no description yet: only the two-hand game has one.
 */
export function helpRules(rules: Rules, symbols: SymbolSet, messages: Messages): HelpRule[] | null {
  switch (rules.hands) {
    case 2:
      return twoHandRules(rules, symbols, messages);
    case 3:
      return null;
  }
}
