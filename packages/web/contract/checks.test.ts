// @vitest-environment node
/*
 * The checks that the games of `certificates.test.ts` apply to every step,
 * tried on their own: each has to accept the steps of the contract file
 * and to object to a copy that is wrong in the one way it looks for. A
 * check that never objects would let every game pass.
 */
import type {
  Cell,
  Edge,
  Excluded,
  Exclusion,
  Hand,
  Line,
  Puzzle,
  Reason,
  Step,
} from "guchopa-player";
import { describe, expect, it } from "vitest";
import { answered } from "./fixture.js";
import { techniquesOf } from "./ladder.js";
import { loadEngine } from "./module.js";
import { orderFlaws } from "./order.js";
import { strays } from "./places.js";

const info = loadEngine().info();

/** What the check of the order asks about the board of a step. */
type Setting = Pick<Puzzle, "rules" | "size">;

/** The steps of the contract file with the game and the size of their boards. */
const steps = answered("hint").flatMap(([name, { params, result }]) =>
  result.kind === "step"
    ? [{ name, size: params.puzzle.size, rules: params.puzzle.rules, step: result.step }]
    : [],
);

/** What is out of order in a step of either game. */
function flawsOf(step: Step, setting: Setting): string[] {
  return orderFlaws(step, setting, techniquesOf(info, setting.rules));
}

type Json = null | boolean | number | string | Json[] | { [key: string]: Json };

/** Every list inside a value that has an order to keep, with the name of its field. */
function lists(value: Json, name = ""): { name: string; list: Json[] }[] {
  if (Array.isArray(value)) {
    const own = value.length > 1 && value.some((item) => typeof item !== "number");
    return [...(own ? [{ name, list: value }] : []), ...value.flatMap((item) => lists(item, name))];
  }
  if (typeof value !== "object" || value === null) return [];
  return Object.entries(value).flatMap(([key, item]) => lists(item, key));
}

/** Copies of a step with one of its lists turned around each, with the name of the list. */
function reversals(step: Step): { name: string; step: Step }[] {
  const count = lists(step as unknown as Json).length;
  return Array.from({ length: count }, (_, index) => {
    const copy = structuredClone(step);
    const target = lists(copy as unknown as Json)[index];
    target?.list.reverse();
    return { name: target?.name ?? "", step: copy };
  });
}

/**
 * Whether the order of a chain shows wherever two of its moves change places.
 * That of the three-hand game does. With two hands the contract leaves a part
 * of the order inside a round to the solver, so two moves have to differ in
 * their round.
 */
function hasOrder({ reason }: Step, { rules }: Setting): boolean {
  if (reason.kind !== "what-if") return false;
  return rules.hands === 3 || new Set(reason.chain.map(({ round }) => round)).size > 1;
}

describe("the check of the order inside a step", () => {
  it.each(info.games)("has steps of every technique with $rules.hands hands", ({ rules }) => {
    const own = steps.filter((item) => item.rules.hands === rules.hands);
    expect(new Set(own.map(({ step }) => step.technique))).toEqual(
      new Set(techniquesOf(info, rules)),
    );
  });

  it.each(steps)("accepts $name", ({ step, ...setting }) => {
    expect(flawsOf(step, setting)).toEqual([]);
  });

  it("objects to every list that is turned around", () => {
    const turned = steps.flatMap(({ name, step, ...setting }) =>
      reversals(step)
        .filter((reversal) => reversal.name !== "chain" || hasOrder(step, setting))
        .map((reversal) => ({ name: `${name}: ${reversal.name}`, step: reversal.step, setting })),
    );
    expect(turned.length).toBeGreaterThan(0);
    const missed = turned.filter(({ step, setting }) => flawsOf(step, setting).length === 0);
    expect(missed.map(({ name }) => name)).toEqual([]);
  });

  it("objects to pairs and blocks that do not ascend along the line", () => {
    // Made by hand: the check reads the order of a step and not the board.
    const line = { row: 0 };
    const rules = { hands: 2 } as const;
    const edge = (col: number) => ({ row: 0, col, dir: "right" as const });
    const pairs: Step = {
      technique: "cross-pair-count",
      actions: [{ kind: "place", cell: { row: 0, col: 4 }, hand: 1 }],
      reason: { kind: "cross-pair-count", line, pairs: [edge(2), edge(0)], hand: 0, cells: [] },
    };
    expect(flawsOf(pairs, { rules, size: 6 })).toEqual([
      "the pairs of a cross-pair-count do not ascend along the line",
    ]);
    const blocks: Step = {
      technique: "balanced-block",
      actions: [{ kind: "place", cell: { row: 0, col: 4 }, hand: 1 }],
      reason: {
        kind: "balanced-block",
        line,
        blocks: [edge(6), edge(1)],
        pairs: [],
        hand: 0,
        cells: [],
      },
    };
    expect(flawsOf(blocks, { rules, size: 10 })).toEqual([
      "the blocks of a balanced-block do not ascend along the line",
    ]);
  });

  it("objects to a what-if with two actions", () => {
    const found = steps.find(({ step }) => step.reason.kind === "what-if");
    if (found === undefined) throw new Error("the contract file has no what-if");
    const [action] = found.step.actions;
    if (action === undefined) throw new Error("the what-if has no action");
    const doubled = { ...found.step, actions: [action, action] };
    expect(flawsOf(doubled, found)).toEqual(["a what-if does not have one action"]);
  });
});

describe("the check of the order inside a round of a chain with three hands", () => {
  // Made by hand as well: these deductions belong to no board.
  const edge = (row: number, col: number, dir: Edge["dir"]): Edge => ({ row, col, dir });
  const cell = (row: number, col: number) => ({ row, col });
  const sign = (at: Edge): Reason => ({
    kind: "sign",
    edge: at,
    sign: "same",
    from: cell(at.row, at.col),
    hand: 0,
  });
  const full: Exclusion = { kind: "quota", line: { row: 1 }, cells: [cell(1, 0), cell(1, 1)] };
  const linked: Exclusion = {
    kind: "linked",
    edge: edge(4, 0, "right"),
    via: cell(4, 1),
    hand: 0,
    why: full,
  };
  const out = (at: Cell, hand: Hand, why: Exclusion): Excluded => ({ cell: at, hand, why });
  const lastHand = (row: number, col: number, why: Exclusion = full): Reason => ({
    kind: "last-hand",
    cell: cell(row, col),
    hand: 2,
    excluded: [out(cell(row, col), 0, full), out(cell(row, col), 1, why)],
  });
  const lastPlace = (line: Line, hand: Hand, why: Exclusion = full): Reason => ({
    kind: "last-place",
    line,
    hand,
    cells: [],
    blocked: [out(cell(4, 4), hand, why)],
  });
  /** Deductions of one round in the order that the contract gives them. */
  const ordered: Reason[] = [
    // By line, the rows first, and by the place in the line.
    sign(edge(2, 3, "right")),
    sign(edge(4, 0, "right")),
    sign(edge(4, 2, "right")),
    sign(edge(0, 1, "down")),
    // By cell, row by row.
    lastHand(0, 5),
    lastHand(3, 1),
    // By line, the rows first, and then by hand.
    lastPlace({ row: 0 }, 1),
    lastPlace({ row: 0 }, 2),
    lastPlace({ row: 5 }, 0),
    lastPlace({ col: 0 }, 0),
    // The same two techniques with a look through a sign.
    lastHand(0, 0, linked),
    lastHand(0, 1, { kind: "pair-quota", edge: edge(0, 1, "down"), line: { col: 1 }, cells: [] }),
    lastPlace({ row: 0 }, 0, linked),
    lastPlace({ col: 3 }, 0, { kind: "pair-capped", edge: edge(4, 3, "right"), cap: cell(4, 5) }),
  ];
  const chainOf = (reasons: readonly Reason[]): Step => ({
    technique: "what-if-long",
    actions: [{ kind: "eliminate", cell: cell(5, 5), hand: 0 }],
    reason: {
      kind: "what-if",
      cell: cell(5, 5),
      assumed: 0,
      chain: reasons.map((reason) => ({
        round: 1,
        action: { kind: "place", cell: cell(0, 0), hand: 0 },
        reason,
      })),
      contradiction: { kind: "conflict", cell: cell(0, 0) },
    },
  });
  const board = { rules: { hands: 3 }, size: 6 } as const;

  it("accepts the order of the contract", () => {
    expect(flawsOf(chainOf(ordered), board)).toEqual([]);
  });

  it("objects to any two neighbours that change places", () => {
    ordered.slice(1).forEach((later, index) => {
      const earlier = ordered[index];
      if (earlier === undefined) throw new Error("there is no earlier deduction");
      const swapped = [...ordered.slice(0, index), later, earlier, ...ordered.slice(index + 2)];
      expect(flawsOf(chainOf(swapped), board), `${index}`).not.toEqual([]);
    });
  });

  it("objects to a deduction that comes back after another one", () => {
    const [first, second] = ordered;
    if (first === undefined || second === undefined) throw new Error("there are no deductions");
    expect(flawsOf(chainOf([first, first, second]), board)).not.toEqual([]);
    expect(flawsOf(chainOf([first, second, first]), board)).not.toEqual([]);
  });
});

describe("the check of the places that a step names", () => {
  it.each(steps)("accepts $name", ({ step, size }) => {
    expect(strays(size, step)).toEqual([]);
  });

  it("objects to every cell, edge and line of a step on a board that is too small for it", () => {
    for (const { step } of steps) {
      // No step fits a board of one cell, so every place of it is off the board.
      const places = JSON.stringify(step).match(/"(row|col)":\d+/g) ?? [];
      expect(places.length).toBeGreaterThan(0);
      expect(strays(1, step).length).toBeGreaterThan(0);
    }
  });

  it("names the place that is off the board", () => {
    const cell = { row: 1, col: 4 };
    expect(strays(4, { actions: [{ cell: { row: 0, col: 0 } }, { cell }] })).toEqual([
      "step.actions[1].cell",
    ]);
    expect(strays(4, { cell: { row: 1.5, col: 0 } })).toEqual(["step.cell"]);
    expect(strays(4, { cell: { row: -1, col: 0 } })).toEqual(["step.cell"]);
    expect(strays(4, { cell: { row: "1", col: 0 } })).toEqual(["step.cell"]);
  });

  it("holds an edge to both of its ends", () => {
    expect(strays(4, { edge: { row: 0, col: 2, dir: "right" } })).toEqual([]);
    expect(strays(4, { edge: { row: 0, col: 3, dir: "right" } })).toEqual(["step.edge"]);
    expect(strays(4, { edge: { row: 2, col: 3, dir: "down" } })).toEqual([]);
    expect(strays(4, { edge: { row: 3, col: 3, dir: "down" } })).toEqual(["step.edge"]);
  });

  it("holds a line to one row or one column of the board", () => {
    expect(strays(4, { line: { row: 3 } })).toEqual([]);
    expect(strays(4, { line: { col: 0 } })).toEqual([]);
    expect(strays(4, { line: { row: 4 } })).toEqual(["step.line"]);
    expect(strays(4, { line: { row: 0, col: 0 } })).toEqual(["step.line"]);
    expect(strays(4, { line: {} })).toEqual(["step.line"]);
    expect(strays(4, { line: { column: 1 } })).toEqual(["step.line"]);
    expect(strays(4, { reason: { violation: { line: { col: 9 } } } })).toEqual([
      "step.reason.violation.line",
    ]);
  });
});
