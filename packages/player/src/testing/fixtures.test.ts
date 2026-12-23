import { describe, expect, test } from "vitest";
import type { Difficulty, Hand, Puzzle, Sign, Technique } from "../engine/types.js";
import { edgeEnds, handAt, lineCells, allEdges, allLines } from "../state/geometry.js";
import { signAt, violations } from "../state/rules.js";
import { bruteForceSolutions } from "./brute-force.js";
import { createFixtureEngine } from "./fixture-engine.js";
import { allFixtures, fixtures } from "./fixtures.js";

const twoHands = allFixtures.filter(({ puzzle }) => puzzle.rules.hands === 2);
const threeHands = allFixtures.filter(({ puzzle }) => puzzle.rules.hands === 3);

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

/**
 * How long the plain search may take for one puzzle, in milliseconds. A
 * 9x9 board with few clues needs a few seconds, and more on a busy machine.
 */
const SEARCH_TIME = 60_000;

describe("fixtures", () => {
  test("cover the boards the player is built for", () => {
    expect(twoHands.map((fixture) => fixture.puzzle.size)).toEqual([4, 6, 6, 6, 6, 8, 8, 10]);
    expect(new Set(threeHands.map((fixture) => fixture.puzzle.size))).toEqual(new Set([6, 9]));
  });

  test.each(allFixtures)(
    "$name has exactly one solution, the stored one",
    (fixture) => {
      expect(bruteForceSolutions(fixture.puzzle, 2)).toEqual([fixture.solution]);
    },
    SEARCH_TIME,
  );

  test.each(allFixtures)("$name: the solution keeps the givens and every rule", (fixture) => {
    const { puzzle, solution } = fixture;
    expect(violations(puzzle, solution)).toEqual([]);
    puzzle.givens.forEach((row, r) => {
      row.forEach((given, c) => {
        if (given !== null) expect(solution[r]?.[c]).toBe(given);
      });
    });
  });

  test.each(twoHands)("$name carries signs of both kinds", ({ puzzle }) => {
    const signs = [...puzzle.signs.right, ...puzzle.signs.down].flat();
    expect(signs).toContain("same");
    expect(signs).toContain("differ");
  });

  test("the three-hand fixture carries ties and win signs in both directions", () => {
    const { right, down } = fixtures.threeHands6.puzzle.signs;
    expect(right.flat()).toEqual(expect.arrayContaining(["same", "first-wins"]));
    expect(down.flat()).toEqual(expect.arrayContaining(["same", "first-wins", "second-wins"]));
    expect(fixtures.threeHands6.solution.flat()).toContain(2);
  });

  test.each(twoHands.filter((fixture) => fixture.difficulty === "easy"))(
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

describe("the fixtures of the three-hand game", () => {
  test("have one puzzle for every size, style and difficulty that is offered", () => {
    const offered = (size: number) =>
      threeHands
        .filter(({ puzzle }) => puzzle.size === size)
        .map(({ style = "mixed", difficulty }) => `${style} ${difficulty ?? "unrated"}`);
    expect(offered(6)).toEqual([
      "mixed easy",
      "mixed medium",
      "mixed hard",
      "mixed expert",
      "sign-heavy easy",
      "sign-heavy medium",
      "sign-heavy hard",
      "sign-heavy expert",
      "classic easy",
    ]);
    expect(offered(9)).toEqual([
      "mixed easy",
      "mixed medium",
      "mixed hard",
      "mixed expert",
      "sign-heavy easy",
      "sign-heavy medium",
      "sign-heavy hard",
      "sign-heavy expert",
      "classic easy",
      "classic hard",
      "classic expert",
    ]);
  });

  test.each(threeHands)("$name carries the signs of its style", ({ puzzle, style = "mixed" }) => {
    const signs = [...puzzle.signs.right, ...puzzle.signs.down].flat().filter((sign) => sign);
    const givens = puzzle.givens.flat().filter((hand) => hand !== null);
    expect(signs).not.toContain("differ");
    if (style === "classic") expect(signs).toEqual([]);
    else expect(new Set(signs)).toEqual(new Set(["same", "first-wins", "second-wins"]));
    if (style === "sign-heavy") expect(givens).toHaveLength(1);
  });

  test.each(threeHands)("$name: its steps lead from the givens to the solution", (fixture) => {
    const { puzzle, solution, steps = [] } = fixture;
    const cells = puzzle.givens.map((row) => [...row]);
    for (const { actions } of steps) {
      expect(actions.length).toBeGreaterThan(0);
      for (const { kind, cell, hand } of actions) {
        // Every action is about a cell that is still empty, and true of the solution.
        expect(handAt(cells, cell)).toBeNull();
        if (kind === "eliminate") expect(handAt(solution, cell)).not.toBe(hand);
        else (cells[cell.row] ?? [])[cell.col] = hand;
      }
    }
    expect(cells).toEqual(solution);
  });

  test("have the difficulty of the hardest technique among their steps", async () => {
    const { games } = await createFixtureEngine().info();
    const ladder = games.find(({ rules }) => rules.hands === 3)?.techniques ?? [];
    const tiers: Difficulty[] = ["easy", "medium", "hard", "expert", "master"];
    for (const { name, difficulty, steps = [] } of threeHands) {
      const used = steps.map(({ technique }) => {
        const rung = ladder.find((item) => item.technique === technique);
        if (rung === undefined) throw new Error(`${technique} is no technique of the game`);
        return tiers.indexOf(rung.difficulty);
      });
      expect(tiers[Math.max(...used)], name).toBe(difficulty);
    }
    // Every technique of the ladder but the one that no style offers.
    const seen = new Set(threeHands.flatMap(({ steps = [] }) => steps.map((s) => s.technique)));
    const expected = new Set<Technique>(ladder.map(({ technique }) => technique));
    expected.delete("what-if-long");
    expect(seen).toEqual(expected);
  });
});
