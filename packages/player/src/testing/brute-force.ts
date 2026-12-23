import type { Hand, Puzzle, Sign } from "../engine/types.js";

/**
 * Whether a sign holds, straight from its definition: with
 * `d = (second - first) mod hands`, `same` is d = 0, `differ` is d != 0,
 * `second-wins` is d = 1 and `first-wins` is d = 2.
 */
function holds(sign: Sign, first: number, second: number, hands: number): boolean {
  const d = (((second - first) % hands) + hands) % hands;
  switch (sign) {
    case "same":
      return d === 0;
    case "differ":
      return d !== 0;
    case "second-wins":
      return hands === 3 && d === 1;
    case "first-wins":
      return hands === 3 && d === 2;
  }
}

/**
 * Lists the solutions of a puzzle, at most `limit` of them, by plain
 * backtracking: it goes on with the empty cell that the fewest hands fit,
 * the first one in row-major order when there are several.
 *
 * This solver exists for tests only. It is deliberately naive and shares no
 * code with the rule checker of the player, so that the two can be checked
 * against each other, and it is far too slow for anything but small boards
 * with enough clues.
 */
export function bruteForceSolutions(puzzle: Puzzle, limit = Infinity): Hand[][][] {
  const { size } = puzzle;
  const count = puzzle.rules.hands;
  const quota = size / count;
  const EMPTY = -1;
  const cells: number[] = Array.from({ length: size * size }, () => EMPTY);
  const rowCounts: number[] = Array.from({ length: size * count }, () => 0);
  const colCounts: number[] = Array.from({ length: size * count }, () => 0);
  const found: Hand[][][] = [];

  /** The content of a cell; cells outside the board count as empty. */
  const at = (row: number, col: number): number =>
    row >= 0 && row < size && col >= 0 && col < size ? (cells[row * size + col] ?? EMPTY) : EMPTY;

  /** Whether `hand` in the empty cell (row, col) agrees with every filled cell. */
  const fits = (row: number, col: number, hand: number): boolean => {
    if ((rowCounts[row * count + hand] ?? 0) >= quota) return false;
    if ((colCounts[col * count + hand] ?? 0) >= quota) return false;
    // Three in a row: the cell is the last, the middle or the first of them.
    for (const [dr, dc] of [
      [0, 1],
      [1, 0],
    ] as const) {
      const before2 = at(row - 2 * dr, col - 2 * dc);
      const before1 = at(row - dr, col - dc);
      const after1 = at(row + dr, col + dc);
      const after2 = at(row + 2 * dr, col + 2 * dc);
      if (before2 === hand && before1 === hand) return false;
      if (before1 === hand && after1 === hand) return false;
      if (after1 === hand && after2 === hand) return false;
    }
    // Signs towards the four neighbours.
    const left = puzzle.signs.right[row]?.[col - 1] ?? null;
    const right = puzzle.signs.right[row]?.[col] ?? null;
    const up = puzzle.signs.down[row - 1]?.[col] ?? null;
    const down = puzzle.signs.down[row]?.[col] ?? null;
    const [w, e, n, s] = [at(row, col - 1), at(row, col + 1), at(row - 1, col), at(row + 1, col)];
    if (left !== null && w !== EMPTY && !holds(left, w, hand, count)) return false;
    if (right !== null && e !== EMPTY && !holds(right, hand, e, count)) return false;
    if (up !== null && n !== EMPTY && !holds(up, n, hand, count)) return false;
    if (down !== null && s !== EMPTY && !holds(down, hand, s, count)) return false;
    return true;
  };

  const put = (row: number, col: number, hand: number, delta: 1 | -1) => {
    cells[row * size + col] = delta === 1 ? hand : EMPTY;
    rowCounts[row * count + hand] = (rowCounts[row * count + hand] ?? 0) + delta;
    colCounts[col * count + hand] = (colCounts[col * count + hand] ?? 0) + delta;
  };

  // The givens come first; a puzzle whose givens contradict each other has no solution.
  const empty: [number, number][] = [];
  for (let row = 0; row < size; row++) {
    for (let col = 0; col < size; col++) {
      const given = puzzle.givens[row]?.[col] ?? null;
      if (given === null) {
        empty.push([row, col]);
      } else if (given < count && fits(row, col, given)) {
        put(row, col, given, 1);
      } else {
        return [];
      }
    }
  }

  const hands = Array.from({ length: count }, (_, hand) => hand);
  const search = () => {
    let next: { row: number; col: number; choices: number[] } | null = null;
    for (const [row, col] of empty) {
      if (at(row, col) !== EMPTY) continue;
      const choices = hands.filter((hand) => fits(row, col, hand));
      if (next === null || choices.length < next.choices.length) next = { row, col, choices };
    }
    if (next === null) {
      found.push(
        Array.from({ length: size }, (_, row) =>
          Array.from({ length: size }, (_, col) => at(row, col) as Hand),
        ),
      );
      return;
    }
    const { row, col, choices } = next;
    for (const hand of choices) {
      if (found.length >= limit) return;
      put(row, col, hand, 1);
      search();
      put(row, col, hand, -1);
    }
  };
  search();
  return found;
}
