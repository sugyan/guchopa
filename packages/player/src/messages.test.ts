import { describe, expect, it } from "vitest";
import { defaultMessages as messages, type CellDescription } from "./messages.js";

const cell: CellDescription = {
  row: 1,
  col: 2,
  hand: null,
  given: false,
  flagged: false,
  conflict: false,
  signs: [],
};

describe("cell labels", () => {
  it("counts rows and columns from one", () => {
    expect(messages.cellLabel({ ...cell, row: 0, col: 0 })).toBe("Row 1, column 1, empty");
  });

  it("names the hand and marks givens", () => {
    expect(messages.cellLabel({ ...cell, hand: "rock" })).toBe("Row 2, column 3, rock");
    expect(messages.cellLabel({ ...cell, hand: "rock", given: true })).toBe(
      "Row 2, column 3, rock, given",
    );
  });

  it("mentions the signs of the cell after the cell itself", () => {
    expect(
      messages.cellLabel({
        ...cell,
        hand: "rock",
        given: true,
        signs: [{ relation: "same", neighbour: "right" }],
      }),
    ).toBe("Row 2, column 3, rock, given; same as the cell on its right");
    expect(
      messages.cellLabel({
        ...cell,
        signs: [
          { relation: "differ", neighbour: "left" },
          { relation: "wins", neighbour: "above" },
          { relation: "loses", neighbour: "below" },
        ],
      }),
    ).toBe(
      "Row 2, column 3, empty; different from the cell on its left, beats the cell above, loses to the cell below",
    );
  });

  it("says when an entry is wrong or breaks a rule", () => {
    expect(messages.cellLabel({ ...cell, hand: "paper", flagged: true, conflict: true })).toBe(
      "Row 2, column 3, paper, incorrect, breaks a rule",
    );
  });
});

describe("announcements", () => {
  it("reports the result of a check", () => {
    expect(messages.checkResult(0)).toBe("No mistakes so far.");
    expect(messages.checkResult(1)).toBe("1 entry is incorrect.");
    expect(messages.checkResult(3)).toBe("3 entries are incorrect.");
  });

  it("sums up the help that was used", () => {
    expect(messages.solvedDetail({ checks: 0, hints: 0 })).toBe("Without any checks or hints.");
    expect(messages.solvedDetail({ checks: 1, hints: 0 })).toBe("With 1 check.");
    expect(messages.solvedDetail({ checks: 0, hints: 2 })).toBe("With 2 hints.");
    expect(messages.solvedDetail({ checks: 3, hints: 1 })).toBe("With 3 checks and 1 hint.");
  });

  it("explains the keys for the hands in play", () => {
    expect(messages.keyboardHelp(["rock", "paper"])).toBe(
      "Use the arrow keys to move between cells. Press 1 for rock, 2 for paper, or 0 to empty the cell.",
    );
    expect(messages.keyboardHelp(["rock", "paper", "scissors"])).toContain("3 for scissors");
  });

  it("names every difficulty tier", () => {
    expect(Object.values(messages.difficulty)).toEqual([
      "Easy",
      "Medium",
      "Hard",
      "Expert",
      "Master",
    ]);
    expect(messages.difficultyLabel(messages.difficulty.hard)).toBe("Difficulty: Hard");
  });
});
