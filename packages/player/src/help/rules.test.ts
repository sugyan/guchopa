import { describe, expect, it } from "vitest";
import { defaultMessages as messages } from "../messages.js";
import { violations } from "../state/rules.js";
import { handSymbols } from "../symbols/hands.js";
import { letterSymbols } from "../symbols/letters.js";
import { helpRules, type HelpRule } from "./rules.js";

const rules = helpRules({ hands: 2 }, handSymbols, messages);
const threeHands = helpRules({ hands: 3 }, handSymbols, messages);

function rule(id: string, among = rules): HelpRule {
  const found = among.find((item) => item.id === id);
  if (found === undefined) throw new Error(`no rule "${id}"`);
  return found;
}

describe("the rules of the two-hand game", () => {
  it("are three, each with a text and a picture of a square board", () => {
    expect(rules.map((item) => item.id)).toEqual(["no-three", "balance", "signs"]);
    for (const { text, picture } of rules) {
      expect(text).not.toBe("");
      expect(picture.caption).not.toBe("");
      expect(picture.puzzle.rules).toEqual({ hands: 2 });
      expect(picture.cells).toHaveLength(picture.puzzle.size);
      for (const row of picture.cells) expect(row).toHaveLength(picture.puzzle.size);
    }
  });

  it("shows three equal hands in a row next to a row that is fine", () => {
    const { text, picture } = rule("no-three");
    expect(text).toBe(
      "No more than two equal hands lie next to each other in a row or in a column.",
    );
    expect(picture.caption).toBe("Row 1 is fine. Row 3 holds paper three times in a row.");
    // The caption says what the rule checker finds on the board.
    expect(violations(picture.puzzle, picture.cells)).toContainEqual({
      kind: "triple",
      line: { row: 2 },
      start: 0,
      hand: 1,
    });
    expect(picture.marks).toEqual({
      cells: [
        { row: 2, col: 0 },
        { row: 2, col: 1 },
        { row: 2, col: 2 },
      ],
      edges: [],
    });
    expect(picture.cells[0]).toEqual([0, 0, 1, 1]);
  });

  it("shows a row with too many of one hand next to a row that is fine", () => {
    const { text, picture } = rule("balance");
    expect(text).toBe("Every row and every column holds rock and paper equally often.");
    expect(picture.caption).toBe(
      "Row 1 is fine. Row 3 holds rock in 3 cells, but it may hold it in 2 only.",
    );
    // Nothing but the count is wrong, so the picture shows this rule alone.
    expect(violations(picture.puzzle, picture.cells)).toEqual([
      { kind: "quota", line: { row: 2 }, hand: 0, count: 3 },
    ]);
    expect(picture.marks.cells).toEqual([
      { row: 2, col: 0 },
      { row: 2, col: 2 },
      { row: 2, col: 3 },
    ]);
    expect(picture.cells[0]).toEqual([0, 1, 0, 1]);
  });

  it("shows both signs in both directions, all of them kept", () => {
    const { picture } = rule("signs");
    const { right, down } = picture.puzzle.signs;
    expect(right.flat().filter((sign) => sign !== null)).toEqual(["same", "differ"]);
    expect(down.flat().filter((sign) => sign !== null)).toEqual(["differ", "same"]);
    expect(violations(picture.puzzle, picture.cells)).toEqual([]);
    expect(picture.marks).toEqual({ cells: [], edges: [] });
    // Both ends of every sign are filled.
    expect(picture.cells).toEqual([
      [0, 0, null, null],
      [null, null, 1, 0],
      [0, null, 0, null],
      [1, null, 0, null],
    ]);
  });

  it("draws entries, not givens", () => {
    for (const { picture } of rules) {
      expect(picture.puzzle.givens.flat().every((hand) => hand === null)).toBe(true);
    }
  });

  it("names the hands as the symbol set does", () => {
    const lettered = helpRules({ hands: 2 }, letterSymbols, messages);
    const [rock, paper] = letterSymbols.hands;
    expect(lettered[0]?.picture.caption).toContain(`holds ${paper.label} three times`);
    expect(lettered[1]?.text).toContain(`${rock.label} and ${paper.label}`);
  });
});

describe("the rules of the three-hand game", () => {
  it("are three, each with a picture of a board of the game", () => {
    expect(threeHands.map((item) => item.id)).toEqual(["no-three", "balance", "signs"]);
    for (const { picture } of threeHands) {
      expect(picture.puzzle.rules).toEqual({ hands: 3 });
      expect(picture.puzzle.size).toBe(6);
      expect(picture.puzzle.givens.flat().every((hand) => hand === null)).toBe(true);
    }
  });

  it("shows three equal hands in a row next to a row that is fine", () => {
    const { text, picture } = rule("no-three", threeHands);
    expect(text).toBe(rule("no-three").text);
    expect(picture.caption).toBe("Row 1 is fine. Row 3 holds paper three times in a row.");
    expect(violations(picture.puzzle, picture.cells)[0]).toEqual({
      kind: "triple",
      line: { row: 2 },
      start: 1,
      hand: 1,
    });
    // The first row is full: two of each hand, and equal ones side by side.
    expect(picture.cells[0]).toEqual([0, 0, 1, 2, 2, 1]);
  });

  it("shows a row with too many of one hand next to a row that is fine", () => {
    const { text, picture } = rule("balance", threeHands);
    expect(text).toBe("Every row and every column holds rock, paper and scissors equally often.");
    expect(picture.caption).toBe(
      "Row 1 is fine. Row 3 holds rock in 3 cells, but it may hold it in 2 only.",
    );
    expect(violations(picture.puzzle, picture.cells)).toEqual([
      { kind: "quota", line: { row: 2 }, hand: 0, count: 3 },
    ]);
  });

  it("shows which hand beats which, and that the signs are open towards the winner", () => {
    const { text, picture } = rule("signs", threeHands);
    expect(text).toBe(
      "An =\u00a0sign joins two equal hands. Every other sign is open towards the hand that wins: " +
        "paper beats rock, scissors beats paper and rock beats scissors.",
    );
    expect(picture.caption).toBe(
      "The open side is at the winner: paper in row 1, scissors in row 3 and rock in row 5.",
    );
    // Every sign is kept, and the rows of the caption hold the pairs of the text.
    expect(violations(picture.puzzle, picture.cells)).toEqual([]);
    const { right, down } = picture.puzzle.signs;
    const pairs = [0, 2, 4].map((row) => [
      right[row]?.[0],
      picture.cells[row]?.[0],
      picture.cells[row]?.[1],
    ]);
    expect(pairs).toEqual([
      ["first-wins", 1, 0],
      ["first-wins", 2, 1],
      ["first-wins", 0, 2],
    ]);
    expect(right.flat()).toContain("same");
    expect(down.flat()).toContain("second-wins");
  });
});
