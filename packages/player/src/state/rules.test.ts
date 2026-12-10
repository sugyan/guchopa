import { describe, expect, test } from "vitest";
import type { Edge, Hand, Puzzle, Sign } from "../engine/types.js";
import { parseGrid } from "../testing/text.js";
import { handsInPlay, quota, signAllows, signAt, violationMarks, violations } from "./rules.js";

const R: Hand = 0;
const P: Hand = 1;
const S: Hand = 2;

/** A puzzle without givens that carries the listed signs. */
function puzzle(hands: 2 | 3, size: number, signs: [Edge, Sign][] = []): Puzzle {
  const grid = <T>(rows: number, cols: number): (T | null)[][] =>
    Array.from({ length: rows }, () => Array.from({ length: cols }, () => null));
  const result: Puzzle = {
    rules: { hands },
    size,
    givens: grid(size, size),
    signs: { right: grid(size, size - 1), down: grid(size - 1, size) },
  };
  for (const [edge, sign] of signs) {
    const row = (edge.dir === "right" ? result.signs.right : result.signs.down)[edge.row];
    if (row) row[edge.col] = sign;
  }
  return result;
}

const right = (row: number, col: number): Edge => ({ row, col, dir: "right" });
const down = (row: number, col: number): Edge => ({ row, col, dir: "down" });

/** The violations of a board without signs. */
function check(hands: 2 | 3, rows: string) {
  const cells = parseGrid(rows);
  return violations(puzzle(hands, cells.length), cells);
}

describe("quota and hands in play", () => {
  test("two hands share a line in halves, three hands in thirds", () => {
    expect(handsInPlay({ hands: 2 })).toEqual([R, P]);
    expect(handsInPlay({ hands: 3 })).toEqual([R, P, S]);
    expect(quota({ hands: 2 }, 6)).toBe(3);
    expect(quota({ hands: 3 }, 6)).toBe(2);
  });
});

describe("signAllows", () => {
  const allowed = (sign: Sign, hands: 2 | 3) => {
    const pairs: [Hand, Hand][] = [];
    for (const first of handsInPlay({ hands })) {
      for (const second of handsInPlay({ hands })) {
        if (signAllows(sign, first, second, { hands })) pairs.push([first, second]);
      }
    }
    return pairs;
  };

  test("truth table with two hands", () => {
    expect(allowed("same", 2)).toEqual([
      [R, R],
      [P, P],
    ]);
    expect(allowed("differ", 2)).toEqual([
      [R, P],
      [P, R],
    ]);
    expect(allowed("first-wins", 2)).toEqual([]);
    expect(allowed("second-wins", 2)).toEqual([]);
  });

  test("truth table with three hands", () => {
    expect(allowed("same", 3)).toEqual([
      [R, R],
      [P, P],
      [S, S],
    ]);
    expect(allowed("differ", 3)).toEqual([
      [R, P],
      [R, S],
      [P, R],
      [P, S],
      [S, R],
      [S, P],
    ]);
    // Rock beats scissors, paper beats rock, scissors beat paper.
    expect(allowed("first-wins", 3)).toEqual([
      [R, S],
      [P, R],
      [S, P],
    ]);
    expect(allowed("second-wins", 3)).toEqual([
      [R, P],
      [P, S],
      [S, R],
    ]);
  });
});

describe("signAt", () => {
  test("finds the sign of an edge and nothing outside the board", () => {
    const signed = puzzle(2, 4, [
      [right(1, 2), "same"],
      [down(2, 3), "differ"],
    ]);
    expect(signAt(signed, right(1, 2))).toBe("same");
    expect(signAt(signed, down(2, 3))).toBe("differ");
    expect(signAt(signed, down(1, 2))).toBeNull();
    expect(signAt(signed, right(1, 3))).toBeNull();
    expect(signAt(signed, down(3, 0))).toBeNull();
  });
});

describe("violations with two hands", () => {
  test("an empty board and a solved board break nothing", () => {
    expect(check(2, ".... / .... / .... / ....")).toEqual([]);
    expect(check(2, "RRPP / PRPR / RPRP / PPRR")).toEqual([]);
  });

  test("three equal hands in a row are a triple", () => {
    expect(check(2, "RRR... / ...... / ...... / ...... / ...... / ......")).toEqual([
      { kind: "triple", line: { row: 0 }, start: 0, hand: R },
    ]);
    expect(check(2, "...... / ...... / ..PPP. / ...... / ...... / ......")).toEqual([
      { kind: "triple", line: { row: 2 }, start: 2, hand: P },
    ]);
  });

  test("three equal hands in a column are a triple", () => {
    expect(check(2, "...... / ....P. / ....P. / ....P. / ...... / ......")).toEqual([
      { kind: "triple", line: { col: 4 }, start: 1, hand: P },
    ]);
  });

  test("a run of four holds two triples and exceeds the quota", () => {
    expect(check(2, "...... / .RRRR. / ...... / ...... / ...... / ......")).toEqual([
      { kind: "triple", line: { row: 1 }, start: 1, hand: R },
      { kind: "triple", line: { row: 1 }, start: 2, hand: R },
      { kind: "quota", line: { row: 1 }, hand: R, count: 4 },
    ]);
  });

  test("hands separated by an empty cell or another hand are no triple", () => {
    expect(check(2, "RR.R.. / RPRPRP / ...... / ...... / ...... / ......")).toEqual([]);
  });

  test("a hand that occurs more often than half the line exceeds the quota", () => {
    expect(check(2, "R.RR.R / ...... / ...... / ...... / ...... / ......")).toEqual([
      { kind: "quota", line: { row: 0 }, hand: R, count: 4 },
    ]);
    expect(check(2, "P... / .... / P... / P...")).toEqual([
      { kind: "quota", line: { col: 0 }, hand: P, count: 3 },
    ]);
    // Exactly the quota is fine.
    expect(check(2, "R.RR.. / ...... / ...... / ...... / ...... / ......")).toEqual([]);
  });

  test("scissors are not in play and have a quota of zero", () => {
    expect(check(2, ".... / ..S. / .... / ....")).toEqual([
      { kind: "quota", line: { row: 1 }, hand: S, count: 1 },
      { kind: "quota", line: { col: 2 }, hand: S, count: 1 },
    ]);
  });

  test("a sign is broken only when both of its ends are filled", () => {
    const signed = puzzle(2, 4, [
      [right(0, 0), "same"],
      [right(1, 1), "differ"],
      [down(2, 3), "same"],
      [down(0, 2), "differ"],
    ]);
    expect(violations(signed, parseGrid("R... / .P.. / ...R / ...."))).toEqual([]);
    expect(violations(signed, parseGrid("RR.. / .PR. / ..PR / ..RR"))).toEqual([]);
    expect(violations(signed, parseGrid("RP.. / .PP. / ...R / ...P"))).toEqual([
      { kind: "sign", edge: right(0, 0) },
      { kind: "sign", edge: right(1, 1) },
      { kind: "sign", edge: down(2, 3) },
    ]);
    expect(violations(signed, parseGrid("..P. / ..P. / .... / ...."))).toEqual([
      { kind: "sign", edge: down(0, 2) },
    ]);
  });

  test("nothing satisfies a win sign", () => {
    const signed = puzzle(2, 4, [[right(0, 0), "first-wins"]]);
    expect(violations(signed, parseGrid("PR.. / .... / .... / ...."))).toEqual([
      { kind: "sign", edge: right(0, 0) },
    ]);
  });
});

describe("violations with three hands", () => {
  test("an empty board and a solved board break nothing", () => {
    expect(check(3, "...... / ...... / ...... / ...... / ...... / ......")).toEqual([]);
    expect(check(3, "RPSRPS / PSRPSR / SRPSRP / RPSRPS / PSRPSR / SRPSRP")).toEqual([]);
  });

  test("a triple always exceeds the quota of a third", () => {
    expect(check(3, "...... / ...SSS / ...... / ...... / ...... / ......")).toEqual([
      { kind: "triple", line: { row: 1 }, start: 3, hand: S },
      { kind: "quota", line: { row: 1 }, hand: S, count: 3 },
    ]);
  });

  test("a hand that occurs more often than a third of the line exceeds the quota", () => {
    expect(check(3, "P.P..P / ...... / ...... / ...... / ...... / ......")).toEqual([
      { kind: "quota", line: { row: 0 }, hand: P, count: 3 },
    ]);
    expect(check(3, "..S... / ..S... / ...... / ..S... / ...... / ......")).toEqual([
      { kind: "quota", line: { col: 2 }, hand: S, count: 3 },
    ]);
    expect(check(3, "RRPPSS / ...... / ...... / ...... / ...... / ......")).toEqual([]);
  });

  test("on a larger board a triple can stay within the quota", () => {
    const rows = ["RRR......", ...Array.from({ length: 8 }, () => ".........")].join("/");
    expect(check(3, rows)).toEqual([{ kind: "triple", line: { row: 0 }, start: 0, hand: R }]);
  });

  test("win signs name the end that beats the other", () => {
    const signed = puzzle(3, 6, [
      [right(0, 0), "first-wins"],
      [right(0, 3), "second-wins"],
      [down(1, 0), "first-wins"],
      [down(1, 5), "second-wins"],
    ]);
    // Rock beats scissors and paper beats rock from the first end; paper
    // beats rock and scissors beat paper from the second end.
    expect(
      violations(signed, parseGrid("RS.RP. / P....P / R....S / ...... / ...... / ......")),
    ).toEqual([]);
    // The wrong end wins twice, one pair ties, and the last one is won by
    // the first end although the second end should win.
    expect(
      violations(signed, parseGrid("SR.PR. / P....S / P....P / ...... / ...... / ......")),
    ).toEqual([
      { kind: "sign", edge: right(0, 0) },
      { kind: "sign", edge: right(0, 3) },
      { kind: "sign", edge: down(1, 0) },
      { kind: "sign", edge: down(1, 5) },
    ]);
  });

  test("ties satisfy = and break x", () => {
    const signed = puzzle(3, 6, [
      [right(0, 0), "same"],
      [right(0, 3), "differ"],
    ]);
    expect(
      violations(signed, parseGrid("SS.RP. / ...... / ...... / ...... / ...... / ......")),
    ).toEqual([]);
    expect(
      violations(signed, parseGrid("SR.PP. / ...... / ...... / ...... / ...... / ......")),
    ).toEqual([
      { kind: "sign", edge: right(0, 0) },
      { kind: "sign", edge: right(0, 3) },
    ]);
  });
});

describe("the order of violations", () => {
  test("triples come first, then quotas, then signs, each in board order", () => {
    const signed = puzzle(2, 4, [
      [down(0, 3), "same"],
      [right(3, 0), "differ"],
      [right(0, 0), "differ"],
    ]);
    const cells = parseGrid("RRRP / R..R / R... / PP.P");
    expect(violations(signed, cells)).toEqual([
      { kind: "triple", line: { row: 0 }, start: 0, hand: R },
      { kind: "triple", line: { col: 0 }, start: 0, hand: R },
      { kind: "quota", line: { row: 0 }, hand: R, count: 3 },
      { kind: "quota", line: { row: 3 }, hand: P, count: 3 },
      { kind: "quota", line: { col: 0 }, hand: R, count: 3 },
      { kind: "sign", edge: right(0, 0) },
      { kind: "sign", edge: right(3, 0) },
      { kind: "sign", edge: down(0, 3) },
    ]);
  });
});

describe("violationMarks", () => {
  test("marks the three cells of a triple", () => {
    const cells = parseGrid("...... / ...... / ..PPP. / ...... / ...... / ......");
    expect(violationMarks(violations(puzzle(2, 6), cells), cells)).toEqual({
      cells: [
        { row: 2, col: 2 },
        { row: 2, col: 3 },
        { row: 2, col: 4 },
      ],
      edges: [],
    });
  });

  test("marks every cell of the line that holds the hand exceeding its quota", () => {
    const cells = parseGrid("...R.. / ...P.. / ...R.. / ...R.. / ...P.. / ...R..");
    expect(violationMarks(violations(puzzle(2, 6), cells), cells)).toEqual({
      cells: [
        { row: 0, col: 3 },
        { row: 2, col: 3 },
        { row: 3, col: 3 },
        { row: 5, col: 3 },
      ],
      edges: [],
    });
  });

  test("marks a broken sign and its two cells", () => {
    const signed = puzzle(2, 4, [
      [down(1, 2), "same"],
      [right(3, 0), "differ"],
    ]);
    const cells = parseGrid(".... / ..R. / ..P. / PP..");
    expect(violationMarks(violations(signed, cells), cells)).toEqual({
      cells: [
        { row: 1, col: 2 },
        { row: 2, col: 2 },
        { row: 3, col: 0 },
        { row: 3, col: 1 },
      ],
      edges: [right(3, 0), down(1, 2)],
    });
  });

  test("lists a cell once however many violations it takes part in", () => {
    const signed = puzzle(2, 4, [[right(0, 0), "differ"]]);
    const cells = parseGrid("RRR. / R... / R... / ....");
    const marks = violationMarks(violations(signed, cells), cells);
    expect(marks.cells).toEqual([
      { row: 0, col: 0 },
      { row: 0, col: 1 },
      { row: 0, col: 2 },
      { row: 1, col: 0 },
      { row: 2, col: 0 },
    ]);
    expect(marks.edges).toEqual([right(0, 0)]);
  });

  test("marks nothing when nothing is broken", () => {
    expect(violationMarks([], parseGrid("RP / PR"))).toEqual({ cells: [], edges: [] });
  });
});
