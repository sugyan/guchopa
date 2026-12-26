import { describe, expect, it } from "vitest";
import techniques from "../../../docs/techniques.md?raw";
import {
  defaultMessages as messages,
  type CellDescription,
  type HintExclusion,
} from "./messages.js";
import { allSampleSteps } from "./testing/steps.js";
import { threeHandSampleSteps } from "./testing/three-hand-samples.js";

const cell: CellDescription = {
  row: 1,
  col: 2,
  hand: null,
  candidates: [],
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

  it("names the hands that an empty cell shows as candidates", () => {
    expect(messages.cellLabel({ ...cell, candidates: ["rock", "scissors"] })).toBe(
      "Row 2, column 3, empty, candidates rock and scissors",
    );
    expect(
      messages.cellLabel({
        ...cell,
        candidates: ["paper"],
        signs: [{ relation: "same", neighbour: "right" }],
      }),
    ).toBe("Row 2, column 3, empty, candidate paper; same as the cell on its right");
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

describe("hint texts", () => {
  const { hints } = messages;
  const row = { row: 0 };
  const col = { col: 5 };
  const at = (r: number, c: number) => ({ row: r, col: c });

  it("names a technique for every kind of step", () => {
    for (const { name, description } of Object.values(hints.technique)) {
      expect(name).toMatch(/\S/);
      expect(description).toMatch(/\.$/);
      expect(description).not.toMatch(/rock|paper|scissors/);
    }
    // Fourteen for two hands and nine more that only the game with three hands has.
    expect(Object.keys(hints.technique)).toHaveLength(23);
  });

  it("points at rows, columns and cells counted from one", () => {
    expect(hints.lookAtLine(row)).toBe("Look at row 1.");
    expect(hints.lookAtLine(col)).toBe("Look at column 6.");
    expect(hints.lookAtCell(at(0, 5))).toBe("Look at the cell in row 1, column 6.");
    expect(hints.progress(2, 5)).toBe("Step 2 of 5");
    expect(hints.implicationTitle(1, 3)).toBe("Then… (1 of 3)");
  });

  it("names the cells of a row by column and those of a column by row", () => {
    const placements = [{ hand: "rock", cells: [at(0, 1), at(0, 3), at(0, 4)] }];
    expect(hints.conclusion({ line: row, placements })).toBe(
      "So the cells in columns 2, 4 and 5 must be rock.",
    );
    expect(
      hints.conclusion({
        line: col,
        placements: [
          { hand: "paper", cells: [at(2, 5)] },
          { hand: "rock", cells: [at(0, 5), at(1, 5)] },
        ],
      }),
    ).toBe("So the cell in row 3 must be paper, and the cells in rows 1 and 2 must be rock.");
  });

  it("explains the consecutive rule for either hand", () => {
    expect(hints.pair({ line: col, cells: [at(1, 5), at(2, 5)], hand: "rock" })).toBe(
      "In column 6, the cells in rows 2 and 3 both hold rock. " +
        "A third rock next to them would make three in a row.",
    );
    expect(hints.sandwich({ line: row, middle: at(0, 2), hand: "rock" })).toBe(
      "In row 1, the empty cell in column 3 lies between two cells that hold rock. " +
        "A third rock there would make three in a row.",
    );
  });

  it("says what a sign means", () => {
    const cells = [at(0, 2), at(0, 3)] as const;
    expect(hints.sign({ line: row, sign: "same", cells, from: cells[0], hand: "rock" })).toBe(
      "In row 1, an =\u00a0sign joins the cells in columns 3 and 4: they hold the same hand. " +
        "The cell in column 3 holds rock.",
    );
    expect(hints.sign({ line: row, sign: "differ", cells, from: cells[1], hand: "paper" })).toBe(
      "In row 1, a ×\u00a0sign joins the cells in columns 3 and 4: they hold different hands. " +
        "The cell in column 4 holds paper.",
    );
  });

  it("counts against the quota of a row or a column", () => {
    const count = { line: col, hand: "paper", count: 3, quota: 3 };
    expect(hints.quotaFull(count)).toBe(
      "Column 6 already holds paper in 3 cells, as many as a column may hold.",
    );
    expect(hints.usedUp({ ...count, count: 1 })).toBe(
      "With the cell that already holds paper, that makes 3, as many as the column may hold.",
    );
    expect(hints.usedUp({ ...count, line: row, count: 0 })).toBe(
      "That makes 3, as many as the row may hold.",
    );
    expect(hints.equalPairQuota({ ...count, count: 2, pair: [at(3, 5), at(4, 5)] })).toBe(
      "In column 6, an =\u00a0sign joins the empty cells in rows 4 and 5: they hold the same hand. " +
        "The column may hold paper in 3 cells and already does in 2, " +
        "so there is no room for two more.",
    );
    expect(hints.brokenQuota({ line: row, hand: "rock", count: 4, quota: 3 })).toBe(
      "Now row 1 holds rock in 4 cells, but it may hold it in 3 only.",
    );
  });

  it("tells one pair from several", () => {
    const first = [at(0, 0), at(0, 1)] as const;
    const second = [at(0, 3), at(0, 4)] as const;
    expect(hints.crossPairs({ line: row, pairs: [first], hand: "rock" })).toBe(
      "In row 1, a ×\u00a0sign joins the empty cells in columns 1 and 2: exactly one of them is rock.",
    );
    expect(hints.crossPairs({ line: row, pairs: [first, second], hand: "rock" })).toBe(
      "In row 1, ×\u00a0signs join the empty cells in columns 1 and 2, and in columns 4 and 5: " +
        "each pair holds rock exactly once.",
    );
    const block = (start: number) => [0, 1, 2, 3].map((offset) => at(start + offset, 5));
    expect(hints.blocks({ line: col, blocks: [block(0), block(4)], hand: "rock" })).toBe(
      "In column 6, rows 1 to 4 and rows 5 to 8 are empty and an =\u00a0sign joins the middle two " +
        "of each group. Whatever those two hold, the cells beside them hold the other hand, " +
        "so each group holds rock exactly twice.",
    );
  });

  it("explains a capped = pair", () => {
    expect(
      hints.equalPairCapped({
        line: row,
        pair: [at(0, 1), at(0, 2)],
        cap: at(0, 0),
        hand: "paper",
      }),
    ).toBe(
      "In row 1, an =\u00a0sign joins the empty cells in columns 2 and 3: they hold the same hand. " +
        "Next to them, the cell in column 1 holds paper, so paper in both would make three " +
        "in a row.",
    );
  });

  it("says why the last hand cannot go into a cell", () => {
    expect(hints.lastOne({ line: row, hand: "rock", other: "paper" })).toBe(
      "Row 1 needs exactly one more rock; its other empty cells will be paper.",
    );
    expect(
      hints.blockedByTriple({
        line: col,
        cell: at(0, 5),
        cells: [at(1, 5), at(2, 5), at(3, 5)],
        triple: "rock",
      }),
    ).toBe("Not in row 1: rows 2 to 4 would then be rock three times in a row.");
    expect(
      hints.blockedBySign({
        line: row,
        cell: at(0, 0),
        sign: "differ",
        pair: [at(0, 2), at(0, 3)],
      }),
    ).toBe("Not in column 1: that would break the ×\u00a0sign between columns 3 and 4.");
  });

  it("says what a line with a last pair needs, with and without a hand of its own", () => {
    const pair = [at(0, 0), at(0, 1)] as const;
    expect(hints.lastPair({ line: row, hand: "rock", count: 1, quota: 3, pair })).toBe(
      "Row 1 may hold rock in 3 cells and holds it in 1, so it needs exactly two more. " +
        "An =\u00a0sign joins the empty cells in columns 1 and 2: they hold the same hand.",
    );
    expect(
      hints.lastPair({ line: col, hand: "paper", count: 0, quota: 2, pair: [at(2, 5), at(3, 5)] }),
    ).toBe(
      "Column 6 may hold paper in 2 cells and holds none yet, so it needs exactly two more. " +
        "An =\u00a0sign joins the empty cells in rows 3 and 4: they hold the same hand.",
    );
    expect(hints.lastPairRefuted({ line: row, pair, hand: "rock" })).toBe(
      "The two cells hold the same hand, and it cannot be rock.",
    );
  });

  it("says what the hand in both cells of a last pair would break", () => {
    const parts = { line: row, hand: "rock", other: "paper" };
    const triple = {
      kind: "triple",
      cells: [at(0, 2), at(0, 3), at(0, 4)],
      hand: "paper",
    } as const;
    expect(hints.lastPairTrial({ ...parts, rest: 3, flaw: triple })).toBe(
      "If both were rock, the row would have all its rock: every other empty cell would be " +
        "paper, and columns 3 to 5 would hold paper three times in a row.",
    );
    expect(hints.lastPairTrial({ ...parts, rest: 1, flaw: triple })).toBe(
      "If both were rock, the row would have all its rock: the other empty cell would be " +
        "paper, and columns 3 to 5 would hold paper three times in a row.",
    );
    // Without another empty cell the three equal hands are those of the pair and a neighbour.
    expect(hints.lastPairTrial({ ...parts, rest: 0, flaw: { ...triple, hand: "rock" } })).toBe(
      "If both were rock, columns 3 to 5 would hold rock three times in a row.",
    );
    const pair = [at(3, 5), at(4, 5)] as const;
    expect(
      hints.lastPairTrial({
        line: col,
        hand: "paper",
        other: "rock",
        rest: 2,
        flaw: { kind: "sign", sign: "differ", pair },
      }),
    ).toBe(
      "If both were paper, the column would have all its paper: every other empty cell would " +
        "be rock, and the ×\u00a0sign between rows 4 and 5 would join two equal hands.",
    );
    const inRow = [at(0, 3), at(0, 4)] as const;
    expect(
      hints.lastPairTrial({ ...parts, rest: 2, flaw: { kind: "sign", sign: "same", pair: inRow } }),
    ).toMatch(/and the =\u00a0sign between columns 4 and 5 would join two different hands\.$/);
  });

  it("tells one group that needs a hand from several, and at least once from exactly once", () => {
    const parts = { line: row, hand: "paper", other: "rock" };
    const first = { cells: [at(0, 1), at(0, 2)], cap: at(0, 3) } as const;
    const second = { cells: [at(0, 5), at(0, 6)], cap: at(0, 7) } as const;
    expect(hints.cappedPairs({ ...parts, pairs: [first] })).toBe(
      "In row 1, the empty cells in columns 2 and 3 lie next to the cell in column 4, which " +
        "holds rock. Rock in both would make three in a row, so at least one of them is paper.",
    );
    expect(hints.cappedPairs({ ...parts, pairs: [first, second] })).toBe(
      "In row 1, each of these pairs of empty cells lies next to a cell that holds rock: " +
        "columns 2 and 3 (next to column 4), columns 6 and 7 (next to column 8). Rock in both " +
        "cells of a pair would make three in a row, so each pair holds paper at least once.",
    );
    const triple = (start: number) => [0, 1, 2].map((offset) => at(start + offset, 5));
    expect(hints.emptyTriples({ ...parts, line: col, triples: [triple(1)] })).toBe(
      "In column 6, the cells in rows 2 to 4 are empty. Rock in all three would make three " +
        "in a row, so at least one of them is paper.",
    );
    expect(hints.emptyTriples({ ...parts, line: col, triples: [triple(0), triple(4)] })).toBe(
      "In column 6, rows 1 to 3 and rows 5 to 7 are three empty cells in a row each. Rock in " +
        "all three cells of a group would make three in a row, so each group holds paper at " +
        "least once.",
    );
  });

  it("counts the groups of a line against its quota", () => {
    const count = { line: row, hand: "paper", count: 2, quota: 4 };
    const pair = [at(0, 1), at(0, 2)];
    const triple = [at(0, 4), at(0, 5), at(0, 6)];
    expect(hints.groupCount({ ...count, groups: [pair, triple] })).toBe(
      "Row 1 already holds paper in 2 cells, and each of these groups holds at least one more: " +
        "columns 2 and 3, columns 5 to 7. That is 4 already, as many as a row may hold. " +
        "Each group therefore holds paper exactly once, and no other cell of the row can be paper.",
    );
    expect(hints.groupCount({ ...count, count: 3, groups: [triple] })).toBe(
      "Row 1 already holds paper in 3 cells, and the empty cells in columns 5 to 7 hold at " +
        "least one more. That is 4 already, as many as a row may hold. Those cells therefore " +
        "hold paper exactly once, and no other cell of the row can be paper.",
    );
    expect(hints.groupCount({ ...count, count: 1, quota: 2, groups: [pair] })).toMatch(
      /^Row 1 already holds paper in 1 cell, and the empty cells in columns 2 and 3 hold/,
    );
    const inColumn = [
      [at(0, 5), at(1, 5)],
      [at(3, 5), at(4, 5), at(5, 5)],
    ];
    expect(
      hints.groupCount({ line: col, hand: "rock", count: 0, quota: 2, groups: inColumn }),
    ).toMatch(/^Column 6 holds no rock yet, and each of these groups holds at least one: rows 1 /);
  });

  it("says what becomes of the cell of an = pair that a chain leaves empty", () => {
    expect(hints.pairRest({ line: row, cell: at(0, 3), hand: "rock" })).toBe(
      "The cell in column 4 takes rock as well, but the chain does not need it.",
    );
    expect(hints.pairRest({ line: col, cell: at(3, 5), hand: "paper" })).toBe(
      "The cell in row 4 takes paper as well, but the chain does not need it.",
    );
  });

  it("counts the completions of a line", () => {
    const needs = [
      { hand: "rock", count: 2 },
      { hand: "paper", count: 1 },
    ];
    expect(hints.lineEnumeration({ line: col, total: 1, needs, signs: [], agreeing: 3 })).toBe(
      "Column 6 needs 2 more rock and 1 more paper. Without three equal hands in a row, " +
        "it can be completed in one way only.",
    );
    const equal = { sign: "same", pair: [at(0, 0), at(0, 1)] } as const;
    const different = { sign: "differ", pair: [at(0, 3), at(0, 4)] } as const;
    expect(hints.lineEnumeration({ line: row, total: 3, needs, signs: [equal], agreeing: 2 })).toBe(
      "Row 1 needs 2 more rock and 1 more paper. With the =\u00a0sign between columns 1 and 2, " +
        "and without three equal hands in a row, it can be completed in 3 ways only. " +
        "They agree in the marked cells.",
    );
    // One cell in which they agree is the most common case.
    const both = [equal, different];
    expect(hints.lineEnumeration({ line: row, total: 2, needs, signs: both, agreeing: 1 })).toBe(
      "Row 1 needs 2 more rock and 1 more paper. With the =\u00a0sign between columns 1 and 2, " +
        "the ×\u00a0sign between columns 4 and 5, and without three equal hands in a row, " +
        "it can be completed in 2 ways only. They agree in the marked cell.",
    );
    expect(hints.completion(["rock", "paper", "paper", "rock"])).toBe("rock, paper, paper, rock");
  });

  it("tells a what-if from the assumption to its end", () => {
    const cell = at(2, 0);
    expect(hints.assume({ cell, hand: "paper" })).toBe(
      "Suppose the cell in row 3, column 1 holds paper, and follow what that forces.",
    );
    expect(hints.conflict({ cell, hands: ["rock", "paper"] })).toBe(
      "Now the cell in row 3, column 1 would have to be rock and paper at once.",
    );
    expect(
      hints.brokenTriple({ line: col, cells: [at(0, 5), at(1, 5), at(2, 5)], hand: "rock" }),
    ).toBe("Now column 6 holds rock three times in a row, in rows 1 to 3.");
    const pair = [at(0, 5), at(1, 5)] as const;
    expect(hints.brokenSign({ line: col, sign: "same", pair })).toBe(
      "Now the =\u00a0sign in column 6 joins two different hands, in rows 1 and 2.",
    );
    expect(hints.brokenSign({ line: col, sign: "differ", pair })).toBe(
      "Now the ×\u00a0sign in column 6 joins two equal hands, in rows 1 and 2.",
    );
    expect(hints.refuted({ cell, assumed: "paper", hand: "rock" })).toBe(
      "The cell in row 3, column 1 cannot hold paper, so it must be rock.",
    );
  });

  it("says which cells a move of a what-if is shown without", () => {
    expect(hints.sameBoard({ line: col, cells: [at(3, 5)], steps: 1 })).toBe(
      "The cell in row 4 is shown empty again: this step follows from the same board as " +
        "the step that filled it.",
    );
    expect(hints.sameBoard({ line: row, cells: [at(0, 1), at(0, 4)], steps: 2 })).toBe(
      "The cells in columns 2 and 5 are shown empty again: this step follows from the same " +
        "board as the steps that filled them.",
    );
  });

  it("says which cells a move of a what-if fills after another move of its round", () => {
    expect(hints.sameCell({ line: col, cells: [at(3, 5)], steps: 1 })).toBe(
      "The cell in row 4 is still empty for this step, which follows from the same board as " +
        "the step that filled it.",
    );
    expect(hints.sameCell({ line: row, cells: [at(0, 1), at(0, 4)], steps: 2 })).toBe(
      "The cells in columns 2 and 5 are still empty for this step, which follows from the same " +
        "board as the steps that filled them.",
    );
  });

  it("counts the moves that filled such cells apart from the cells", () => {
    // One move can fill two cells, and two moves can fill one.
    expect(hints.sameBoard({ line: row, cells: [at(0, 1), at(0, 2)], steps: 1 })).toBe(
      "The cells in columns 2 and 3 are shown empty again: this step follows from the same " +
        "board as the step that filled them.",
    );
    expect(hints.sameBoard({ line: col, cells: [at(3, 5)], steps: 2 })).toBe(
      "The cell in row 4 is shown empty again: this step follows from the same board as " +
        "the steps that filled it.",
    );
    expect(hints.sameCell({ line: row, cells: [at(0, 1), at(0, 2)], steps: 1 })).toBe(
      "The cells in columns 2 and 3 are still empty for this step, which follows from the same " +
        "board as the step that filled them.",
    );
    expect(hints.sameCell({ line: col, cells: [at(3, 5)], steps: 2 })).toBe(
      "The cell in row 4 is still empty for this step, which follows from the same board as " +
        "the steps that filled it.",
    );
  });

  it("says that a line cannot be completed when its last hand fits no cell", () => {
    expect(hints.lastOneNowhere({ line: row, hand: "paper" })).toBe(
      "That leaves no cell for the last paper, so the row cannot be completed at all.",
    );
    expect(hints.lastOneNowhere({ line: col, hand: "rock" })).toBe(
      "That leaves no cell for the last rock, so the column cannot be completed at all.",
    );
  });

  it("reports what happened to a request", () => {
    expect(hints.mistakes(1)).toBe("1 entry is incorrect. Correct it to get a hint.");
    expect(hints.mistakes(2)).toBe("2 entries are incorrect. Correct them to get a hint.");
    expect(hints.revealed({ cell: at(0, 0), hand: "rock" })).toBe(
      "Revealed: the cell in row 1, column 1 is rock.",
    );
  });
});

describe("the rules of the game", () => {
  const { help } = messages;

  it("names the hands of the game in the goal", () => {
    expect(help.goal(["rock", "paper"])).toBe(
      "Fill every cell with rock or paper. Every puzzle has exactly one solution, " +
        "and it can be found by logic alone.",
    );
    expect(help.goal(["rock", "paper", "scissors"])).toMatch(
      /^Fill every cell with rock, paper or scissors\. /,
    );
  });

  it("describes the pictures for rows and for columns", () => {
    expect(help.noThreeExample({ fine: { col: 0 }, broken: { col: 3 }, hand: "rock" })).toBe(
      "Column 1 is fine. Column 4 holds rock three times in a row.",
    );
    expect(
      help.balanceExample({
        fine: { row: 0 },
        line: { col: 1 },
        hand: "paper",
        count: 4,
        quota: 3,
      }),
    ).toBe("Row 1 is fine. Column 2 holds paper in 4 cells, but it may hold it in 3 only.");
  });

  it("explains the input for the hands in play", () => {
    expect(help.tap(["rock", "paper"])).toBe(
      "Tap or click a cell to change it: empty, rock, paper, and empty again.",
    );
    expect(help.keyboard(["rock", "paper"])).toBe(
      "With a keyboard, move between the cells with the arrow keys and press " +
        "1 or R for rock, 2 or P for paper, and 0 or Backspace to empty the cell. " +
        "Ctrl+Z takes a move back.",
    );
    expect(help.keyboard(["rock", "paper", "scissors"])).toContain(
      "1 or R for rock, 2 or P for paper, 3 or S for scissors, and 0 or Backspace",
    );
  });

  it("keeps a sign and the word after it together", () => {
    expect(help.signs).toBe("An = sign joins two equal hands, a × sign joins two different hands.");
  });
});

describe("the form and the notices of the app", () => {
  const { app } = messages;

  it("names games, sizes and clue styles", () => {
    expect(app.gameName(["rock", "paper"])).toBe("Rock and paper");
    expect(app.gameName(["rock", "paper", "scissors"])).toBe("Rock, paper and scissors");
    expect(app.sizeName(10)).toBe("10\u00a0×\u00a010");
    expect(app.styleName).toEqual({
      mixed: "Mixed",
      "sign-heavy": "Mostly signs",
      classic: "Hands only",
    });
  });

  it("gives advice that fits where the seed came from", () => {
    expect(app.targetNotReached({ difficulty: "Hard", seed: "123", fixed: true })).toBe(
      "No hard puzzle came up for seed 123. Try another seed or another difficulty.",
    );
    expect(app.targetNotReached({ difficulty: "Expert", seed: "123", fixed: false })).toBe(
      "No expert puzzle came up for this seed. " +
        "Generate again for another seed, or choose another difficulty.",
    );
  });

  it("sums up the settings of a puzzle", () => {
    expect(app.summary({ hands: 2, size: 6, style: "mixed", difficulty: null })).toEqual([
      "6\u00a0×\u00a06",
      "Mixed",
      "Any difficulty",
    ]);
    expect(app.summary({ hands: 2, size: 8, style: "classic", difficulty: "Hard" })).toEqual([
      "8\u00a0×\u00a08",
      "Hands only",
      "Hard",
    ]);
    // A board of six by six cells is one of either game.
    expect(app.summary({ hands: 3, size: 6, style: "sign-heavy", difficulty: "Easy" })).toEqual([
      "Three hands",
      "6\u00a0×\u00a06",
      "Mostly signs",
      "Easy",
    ]);
  });

  it("tells the seed after the settings, in the words of its label", () => {
    expect(app.summarySeed("7")).toBe(`${app.seed} 7`);
    expect(app.summarySeparator).toBe("·");
  });

  it("names the puzzle on show", () => {
    const settings = { size: 6, style: "mixed", difficulty: "Hard", seed: "7" } as const;
    expect(app.shownLabel({ hands: 2, ...settings })).toBe(
      "Puzzle: 6\u00a0×\u00a06, Mixed, Hard, seed 7",
    );
    expect(app.shownLabel({ hands: 3, ...settings, difficulty: null })).toBe(
      "Puzzle: Three hands, 6\u00a0×\u00a06, Mixed, Any difficulty, seed 7",
    );
  });
});

describe("hint texts of the three-hand game", () => {
  const { threeHands } = messages.hints;
  const row = { row: 0 };
  const col = { col: 5 };
  const at = (r: number, c: number) => ({ row: r, col: c });
  const near: Omit<HintExclusion, "bar"> = {
    cells: [at(0, 2)],
    hand: "rock",
    about: { kind: "place", line: row },
    links: [],
  };

  it("counts what a line holds and needs", () => {
    const parts = { line: row, hand: "rock", quota: 3 };
    expect(threeHands.needs({ ...parts, count: 0, need: 3 })).toBe(
      "Row 1 holds no rock yet and needs it in 3 cells.",
    );
    expect(threeHands.needs({ ...parts, count: 1, need: 2 })).toBe(
      "Row 1 holds rock in 1 cell and needs it in 2 more.",
    );
    expect(threeHands.lookForPlaces({ line: col, hand: "paper", need: 1 })).toBe(
      "Column 6 needs paper in 1 more cell. Where can it go?",
    );
    expect(threeHands.placesLeft({ line: col, cells: [at(3, 5)], hand: "paper" })).toBe(
      "Only the cell in row 4 is left for paper.",
    );
    expect(threeHands.placesRest({ line: row, cells: [at(0, 1), at(0, 4)], hand: "paper" })).toBe(
      "The cells in columns 2 and 5 take paper as well, but the chain does not need them.",
    );
  });

  it("names the cells of an exclusion by what the frame is about", () => {
    const bar = { kind: "noted", hand: "rock" } as const;
    expect(threeHands.excluded({ ...near, bar })).toBe(
      "Not in column 3: it has been struck out there before.",
    );
    expect(threeHands.excluded({ ...near, cells: [at(0, 2), at(0, 4)], bar })).toBe(
      "Not in columns 3 and 5: it has been struck out there before.",
    );
    expect(threeHands.excluded({ ...near, about: { kind: "cell" }, bar })).toBe(
      "Not rock: it has been struck out there before.",
    );
    expect(threeHands.excluded({ ...near, about: { kind: "both", line: row }, bar })).toBe(
      "The cell in column 3 cannot be rock: rock has been struck out there before.",
    );
  });

  it("names the cell where the line that crosses there holds the hand", () => {
    // Column 3 holds rock, so no sentence may say that there is none in it.
    const bar = { kind: "quota", line: { col: 2 }, hand: "rock", count: 2, quota: 2 } as const;
    const both = { kind: "both", line: row } as const;
    expect(threeHands.excluded({ ...near, about: both, bar })).toBe(
      "The cell in column 3 cannot be rock: column 3 already holds rock in 2 cells, " +
        "as many as a column may hold.",
    );
    const items = [
      { cell: at(0, 2), hand: "rock" },
      { cell: at(0, 3), hand: "paper" },
    ];
    expect(threeHands.excludedToo({ line: row, items })).toBe(
      "That also rules out rock for the cell in column 3, and paper for the cell in column 4.",
    );
    expect(threeHands.wayLeft({ line: row, cells: [at(0, 2)], hands: ["rock"] })).toBe(
      "Only rock is left for the cell in column 3.",
    );
  });

  it("follows one sign in a sentence and names the cell behind the next one in full", () => {
    const beside = { cell: at(1, 2), side: "below" } as const;
    const links = [{ ...beside, relation: "loses", before: "rock", hand: "scissors" }] as const;
    expect(
      threeHands.excluded({
        ...near,
        links,
        bar: {
          kind: "differ",
          neighbour: { cell: at(1, 3), side: "right" },
          hand: "scissors",
        },
      }),
    ).toBe(
      "Not in column 3: if that cell were rock, the cell below would have to lose to it and be " +
        "scissors. But row 2, column 4 holds scissors, and the ×\u00a0sign between them wants " +
        "different hands.",
    );
    expect(
      threeHands.excluded({
        ...near,
        links: [{ ...beside, relation: "same", before: "rock", hand: "rock" }],
        bar: {
          kind: "pair-capped",
          neighbour: { cell: at(1, 3), side: "right" },
          line: { row: 1 },
          cap: at(1, 4),
          hand: "rock",
        },
      }),
    ).toBe(
      "Not in column 3: if that cell were rock, the cell below would be rock as well " +
        "(=\u00a0sign). But row 2, column 4 would be rock as well (=\u00a0sign), and with the cell in column 5 of row 2 " +
        "that would be three in a row.",
    );
  });

  it("follows several signs in a list between two paragraphs", () => {
    const along = {
      ...near,
      links: [
        { cell: at(1, 2), side: "below", relation: "loses", before: "rock", hand: "scissors" },
        { cell: at(1, 3), side: "right", relation: "same", before: "scissors", hand: "scissors" },
        { cell: at(2, 3), side: "below", relation: "beats", before: "scissors", hand: "rock" },
      ],
      bar: { kind: "noted", hand: "rock" },
    } as const;
    const way = [
      "row 2, column 3 would be scissors, to lose to rock,",
      "row 2, column 4 would be scissors as well (=\u00a0sign),",
      "row 3, column 4 would be rock, to beat scissors,",
    ];
    expect(threeHands.excludedAlong(along)).toEqual([
      "Not in column 3. Suppose it were rock there, and follow the signs:",
      way,
      "but rock has been struck out there before.",
    ]);
    expect(threeHands.excludedAlong({ ...along, about: { kind: "both", line: row } })).toEqual([
      "The cell in column 3 cannot be rock. Suppose it were, and follow the signs:",
      way,
      "but rock has been struck out there before.",
    ]);
  });

  it("says what a way brings, too much or too little", () => {
    const parts = { line: row, cells: [at(0, 0)], hand: "rock", need: 2, alone: false };
    const none = { ...parts, ways: [["paper"], ["scissors"]], count: 0, excess: false };
    expect(threeHands.miscounted({ ...none, rest: 1 })).toBe(
      "Paper or scissors in column 1 brings no rock, and the other empty cells at most 1. " +
        "That makes 1, too few.",
    );
    expect(threeHands.miscounted({ ...none, rest: 0 })).toBe(
      "Paper or scissors in column 1 brings no rock, and the other empty cells cannot bring any. " +
        "That is too few.",
    );
    const three = { ...parts, cells: [at(0, 0), at(0, 1), at(0, 2)] };
    const one = { ...three, ways: [["rock", "paper", "scissors"]], count: 1 };
    expect(threeHands.miscounted({ ...one, rest: 0, excess: false, alone: true })).toBe(
      "Rock-paper-scissors in columns 1 to 3 brings 1 rock, and no other cell is empty. " +
        "That is too few.",
    );
    const two = { ...three, ways: [["rock", "scissors", "rock"]], count: 2, need: 1, excess: true };
    expect(threeHands.miscounted({ ...two, rest: 1 })).toBe(
      "Rock-scissors-rock in columns 1 to 3 brings 2 rock, and the other empty cells at least 1. " +
        "That makes 3, too many.",
    );
    for (const alone of [true, false]) {
      expect(threeHands.miscounted({ ...two, rest: 0, alone })).toBe(
        "Rock-scissors-rock in columns 1 to 3 brings 2 rock. That alone is too many.",
      );
    }
  });

  it("introduces the groups of a line, those of one cell only where there are any", () => {
    const parts = { line: row, hand: "rock", groups: [[at(0, 1), at(0, 2), at(0, 3)]] };
    expect(threeHands.groups({ ...parts, singles: false })).toBe(
      "Signs join the empty cells in columns 2 to 4: there, one hand decides the others. " +
        "Every group can be filled in three ways, one for each hand of its first cell. " +
        "The number behind a way counts its rock.",
    );
    expect(threeHands.groups({ ...parts, singles: true })).toContain(
      "decides the others. An empty cell without such a sign is a group of its own. Every group",
    );
  });

  it("speaks of the ways to place a hand, of one and of several", () => {
    const parts = { line: row, hand: "rock", need: 2, grouped: false, out: false };
    expect(threeHands.fits({ ...parts, total: 2 })).toBe(
      "Row 1 needs rock in 2 more cells. Without three in a row, there are only 2 ways:",
    );
    expect(threeHands.fits({ ...parts, total: 2, out: true })).toBe(
      "Row 1 needs rock in 2 more cells. Without the cells where rock is out already and without " +
        "three in a row, there are only 2 ways:",
    );
    // What is left to a group says as much.
    expect(threeHands.fits({ ...parts, total: 1, grouped: true, out: true })).toBe(
      "Row 1 needs rock in 2 more cells. Without three in a row, and with the ways that are left " +
        "to its groups, there is only one way to place them:",
    );
    const cells = [at(0, 2), at(0, 4)];
    expect(threeHands.neverThere({ line: row, cells, hand: "rock", total: 2 })).toBe(
      "None of them has rock in column 3 or column 5.",
    );
    expect(threeHands.alwaysThere({ line: row, cells, hand: "rock", total: 1 })).toBe(
      "It has rock in columns 3 and 5.",
    );
    const group = { line: row, cells: [at(0, 2), at(0, 3)], ways: [["rock", "paper"]] };
    expect(threeHands.unfitting({ ...group, total: 2 })).toBe(
      "None of them goes with rock-paper in columns 3 and 4.",
    );
  });

  it("names a group and a way for assistive technology", () => {
    expect(threeHands.groupName({ line: row, cells: [at(0, 2)] })).toBe("Column 3");
    expect(threeHands.groupName({ line: col, cells: [at(1, 5), at(2, 5), at(3, 5)] })).toBe(
      "Rows 2–4",
    );
    const way = { line: row, cells: [at(0, 2), at(0, 3)], hands: ["rock", "paper"], hand: "rock" };
    expect(threeHands.way({ ...way, count: 1, status: "possible" })).toBe(
      "rock, paper: 1 rock, possible",
    );
    expect(threeHands.way({ ...way, count: 1, status: "out" })).toBe(
      "rock, paper: 1 rock, out from the start",
    );
    expect(threeHands.way({ ...way, count: 1, status: "refuted" })).toBe(
      "rock, paper: 1 rock, ruled out",
    );
  });

  it("puts what cells take before what they cannot take", () => {
    expect(
      threeHands.conclusion({
        line: row,
        placements: [{ hand: "rock", cells: [at(0, 1)] }],
        eliminations: [{ hand: "paper", cells: [at(0, 3), at(0, 4)] }],
      }),
    ).toBe(
      "So the cell in column 2 must be rock, and the cells in columns 4 and 5 cannot be paper.",
    );
    expect(
      threeHands.conclusion({
        line: col,
        placements: [],
        eliminations: [{ hand: "paper", cells: [at(3, 5)] }],
      }),
    ).toBe("So the cell in row 4 cannot be paper.");
  });

  it("says how many completions a line has and where they agree", () => {
    const parts = { line: row, needs: [{ hand: "rock", count: 1 }], out: false, losing: 0 };
    expect(threeHands.lineFit({ ...parts, total: 1, signs: true, agreeing: [at(0, 3)] })).toBe(
      "Row 1 needs 1 more rock. With the marked signs and without three equal hands in a row, " +
        "it can be completed in one way only.",
    );
    expect(
      threeHands.lineFit({ ...parts, total: 2, signs: false, agreeing: [at(0, 3), at(0, 5)] }),
    ).toBe(
      "Row 1 needs 1 more rock. Without three equal hands in a row, it can be completed in 2 " +
        "ways only. They agree on the cells in columns 4 and 6.",
    );
  });

  it("names the cells of an earlier step anywhere on the board", () => {
    expect(threeHands.shownEmpty({ cells: [at(0, 1), at(2, 3)], steps: 2 })).toBe(
      "The cells in row 1, column 2, and row 3, column 4 are shown empty again: this step " +
        "follows from the same board as the steps that filled them.",
    );
  });
});

describe("the names of the techniques", () => {
  /** The techniques of each game: its sample steps cover all of them. */
  const GAMES = [allSampleSteps, Object.values(threeHandSampleSteps)].map(
    (samples): ReadonlySet<string> => new Set(samples.map(({ step }) => step.technique)),
  );

  it("are those of the document that explains them", () => {
    // A heading gives the name and the technique: "5. Blocked = pair (`equal-pair-capped`)". The
    // document writes the sign for different hands as the text format does.
    const titles = [...techniques.matchAll(/^###? .*$/gm)].flatMap(([heading]) =>
      [...heading.matchAll(/\d+\. (.+?) \(`([a-z-]+)`\)/g)].map(([, name, technique]) => [
        technique,
        name,
      ]),
    );
    // First all techniques of the two-hand game and then all of the other one.
    const names = GAMES.flatMap((game) =>
      Object.entries(messages.hints.technique)
        .filter(([technique]) => game.has(technique))
        .map(([technique, { name }]) => [
          technique,
          name.replaceAll("\u00a0", " ").replaceAll("×", "x"),
        ]),
    );
    expect(names).toHaveLength(14 + 12);
    expect(titles).toEqual(names);
  });
});
