import { describe, expect, test } from "vitest";
import type { Hand, Puzzle, Sign } from "../engine/types.js";
import { edgeEnds, handAt, lineCells, allEdges, allLines } from "../state/geometry.js";
import { signAt, violations } from "../state/rules.js";
import { bruteForceSolutions } from "./brute-force.js";
import { allFixtures, fixtures } from "./fixtures.js";

/**
 * Fills a two-hand board with the four easy techniques alone: a pair or a
 * sandwich of equal hands forces the other hand next to or between them, a
 * sign with one known end fixes the other end, and a line that holds its
 * quota of one hand takes the other hand everywhere else.
 */
function solveWithEasyTechniques(puzzle: Puzzle): (Hand | null)[][] {
  const { size } = puzzle;
  const cells = puzzle.givens.map((row) => [...row]);
  const other = (hand: Hand): Hand => (hand === 0 ? 1 : 0);
  let progress = true;
  const place = (row: number, col: number, hand: Hand) => {
    const line = cells[row];
    if (line?.[col] !== null) return;
    line[col] = hand;
    progress = true;
  };
  while (progress) {
    progress = false;
    for (const line of allLines(size)) {
      const at = lineCells(line, size);
      const hands = at.map((cell) => handAt(cells, cell));
      at.forEach((cell, pos) => {
        const [prev, next, afterNext] = [hands[pos - 1], hands[pos + 1], hands[pos + 2]];
        // Next to a pair, or between two equal hands.
        if (next != null && next === afterNext) place(cell.row, cell.col, other(next));
        if (prev != null && prev === hands[pos - 2]) place(cell.row, cell.col, other(prev));
        if (prev != null && prev === next) place(cell.row, cell.col, other(prev));
      });
      for (const hand of [0, 1] as const) {
        if (hands.filter((item) => item === hand).length === size / 2) {
          at.forEach((cell) => {
            place(cell.row, cell.col, other(hand));
          });
        }
      }
    }
    for (const edge of allEdges(size)) {
      const sign: Sign | null = signAt(puzzle, edge);
      if (sign === null) continue;
      const [first, second] = edgeEnds(edge);
      const [a, b] = [handAt(cells, first), handAt(cells, second)];
      if (a !== null) place(second.row, second.col, sign === "same" ? a : other(a));
      if (b !== null) place(first.row, first.col, sign === "same" ? b : other(b));
    }
  }
  return cells;
}

describe("fixtures", () => {
  test("cover the boards the player is built for", () => {
    const twoHands = allFixtures.filter((fixture) => fixture.puzzle.rules.hands === 2);
    expect(twoHands.map((fixture) => fixture.puzzle.size)).toEqual([4, 6, 6, 6, 6, 8, 8, 10]);
    expect(fixtures.threeHands6.puzzle.rules).toEqual({ hands: 3 });
    expect(fixtures.threeHands6.puzzle.size).toBe(6);
  });

  test.each(allFixtures)("$name has exactly one solution, the stored one", (fixture) => {
    expect(bruteForceSolutions(fixture.puzzle, 2)).toEqual([fixture.solution]);
  });

  test.each(allFixtures)("$name: the solution keeps the givens and every rule", (fixture) => {
    const { puzzle, solution } = fixture;
    expect(violations(puzzle, solution)).toEqual([]);
    puzzle.givens.forEach((row, r) => {
      row.forEach((given, c) => {
        if (given !== null) expect(solution[r]?.[c]).toBe(given);
      });
    });
  });

  test.each(allFixtures.filter((fixture) => fixture.puzzle.rules.hands === 2))(
    "$name carries signs of both kinds",
    ({ puzzle }) => {
      const signs = [...puzzle.signs.right, ...puzzle.signs.down].flat();
      expect(signs).toContain("same");
      expect(signs).toContain("differ");
    },
  );

  test("the three-hand fixture carries ties and win signs in both directions", () => {
    const { right, down } = fixtures.threeHands6.puzzle.signs;
    expect(right.flat()).toEqual(expect.arrayContaining(["same", "first-wins"]));
    expect(down.flat()).toEqual(expect.arrayContaining(["same", "first-wins", "second-wins"]));
    expect(fixtures.threeHands6.solution.flat()).toContain(2);
  });

  test.each(allFixtures.filter((fixture) => fixture.difficulty === "easy"))(
    "$name is solved by the easy techniques alone",
    (fixture) => {
      expect(solveWithEasyTechniques(fixture.puzzle)).toEqual(fixture.solution);
    },
  );

  test("the medium fixture needs more than the easy techniques", () => {
    const reached = solveWithEasyTechniques(fixtures.medium6.puzzle);
    expect(reached.flat()).toContain(null);
    // Whatever the easy techniques place is still right.
    reached.forEach((row, r) => {
      row.forEach((hand, c) => {
        if (hand !== null) expect(hand).toBe(fixtures.medium6.solution[r]?.[c]);
      });
    });
  });
});
