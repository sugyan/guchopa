import { describe, expect, test } from "vitest";
import type { Hand, Puzzle } from "../engine/types.js";
import { bruteForceSolutions } from "../testing/brute-force.js";
import { fixtures } from "../testing/fixtures.js";
import { violations } from "./rules.js";

/** A small seeded generator (mulberry32) so that the random boards are the same on every run. */
function random(seed: number): () => number {
  let state = seed;
  return () => {
    state = (state + 0x6d2b79f5) | 0;
    let t = Math.imul(state ^ (state >>> 15), 1 | state);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

const text = (board: Hand[][]) => board.map((row) => row.join("")).join("/");

/** The puzzle with its givens removed: only the rules and the signs constrain it. */
function withoutGivens(puzzle: Puzzle): Puzzle {
  return { ...puzzle, givens: puzzle.givens.map((row) => row.map(() => null)) };
}

/** Whether the brute-force solver accepts a full board as a solution of the puzzle. */
function isSolution(puzzle: Puzzle, board: Hand[][]): boolean {
  return bruteForceSolutions({ ...puzzle, givens: board }, 1).length === 1;
}

describe("the rule checker agrees with the brute-force solver", () => {
  test("on every 4x4 board, no violation means a solution and a solution means no violation", () => {
    const puzzle = withoutGivens(fixtures.easy4.puzzle);
    const solutions = new Set(bruteForceSolutions(puzzle).map(text));
    expect(solutions.size).toBeGreaterThan(1);

    const clean = new Set<string>();
    for (let code = 0; code < 1 << 16; code++) {
      const board = Array.from({ length: 4 }, (_, row) =>
        Array.from({ length: 4 }, (_, col): Hand => ((code >> (row * 4 + col)) & 1) as Hand),
      );
      if (violations(puzzle, board).length === 0) clean.add(text(board));
    }
    expect(clean).toEqual(solutions);
    // 65536 boards take a second or two, and several times that on a busy machine.
  }, 30_000);

  test("the 90 solutions of the empty 4x4 board break nothing", () => {
    const empty = withoutGivens({
      ...fixtures.easy4.puzzle,
      signs: {
        right: fixtures.easy4.puzzle.signs.right.map((row) => row.map(() => null)),
        down: fixtures.easy4.puzzle.signs.down.map((row) => row.map(() => null)),
      },
    });
    const solutions = bruteForceSolutions(empty);
    expect(solutions).toHaveLength(90);
    for (const solution of solutions) {
      expect(violations(empty, solution)).toEqual([]);
    }
  });

  test.each([
    ["two hands", fixtures.medium6],
    ["three hands", fixtures.threeHands6],
  ])("on random full 6x6 boards with %s", (_, fixture) => {
    const puzzle = withoutGivens(fixture.puzzle);
    const hands = puzzle.rules.hands;
    const next = random(20240607 + hands);
    const pick = (): Hand => Math.floor(next() * hands) as Hand;
    // Uniformly random boards almost never satisfy the rules, so most boards
    // are solutions with a few cells changed.
    const solutions = bruteForceSolutions(puzzle, 300);
    expect(solutions.length).toBeGreaterThan(1);
    let clean = 0;
    for (let round = 0; round < 3000; round++) {
      const base = solutions[round % solutions.length] ?? fixture.solution;
      const changes = round % 4;
      const board =
        round % 10 === 9 ? base.map((row) => row.map(pick)) : base.map((row) => [...row]);
      for (let change = 0; change < changes; change++) {
        const row = board[Math.floor(next() * puzzle.size)];
        if (row) row[Math.floor(next() * puzzle.size)] = pick();
      }
      const withoutViolation = violations(puzzle, board).length === 0;
      expect(withoutViolation, text(board)).toBe(isSolution(puzzle, board));
      if (withoutViolation) clean++;
    }
    // Both outcomes occur often enough to make the comparison meaningful.
    expect(clean).toBeGreaterThan(500);
    expect(clean).toBeLessThan(2500);
  });
});
