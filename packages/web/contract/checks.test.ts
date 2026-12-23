// @vitest-environment node
/*
 * The checks that the games of `certificates.test.ts` apply to every step,
 * tried on their own: each has to accept the steps of the contract file
 * and to object to a copy that is wrong in the one way it looks for. A
 * check that never objects would let every game pass.
 */
import type { Step } from "guchopa-player";
import { describe, expect, it } from "vitest";
import { answered } from "./fixture.js";
import { loadEngine } from "./module.js";
import { orderFlaws } from "./order.js";
import { strays } from "./places.js";

const ladder = loadEngine()
  .info()
  .techniques.map(({ technique }) => technique);

/** The two-hand steps of the contract file with the size of their boards. */
const steps = answered("hint").flatMap(([name, { params, result }]) =>
  result.kind === "step" && params.puzzle.rules.hands === 2
    ? [{ name, size: params.puzzle.size, step: result.step }]
    : [],
);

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

/** Whether a chain has an order that shows: two of its moves differ in their round. */
function hasRounds(step: Step): boolean {
  return (
    step.reason.kind === "what-if" && new Set(step.reason.chain.map(({ round }) => round)).size > 1
  );
}

describe("the check of the order inside a step", () => {
  it("has steps of every technique to work on", () => {
    expect(new Set(steps.map(({ step }) => step.technique))).toEqual(new Set(ladder));
  });

  it.each(steps)("accepts $name", ({ step, size }) => {
    expect(orderFlaws(step, ladder, size)).toEqual([]);
  });

  it("objects to every list that is turned around", () => {
    const turned = steps.flatMap(({ name, step, size }) =>
      reversals(step)
        // The moves of one round keep an order that only shows between some of them.
        .filter((reversal) => reversal.name !== "chain" || hasRounds(step))
        .map((reversal) => ({ name: `${name}: ${reversal.name}`, step: reversal.step, size })),
    );
    expect(turned.length).toBeGreaterThan(0);
    const missed = turned.filter(({ step, size }) => orderFlaws(step, ladder, size).length === 0);
    expect(missed.map(({ name }) => name)).toEqual([]);
  });

  it("objects to pairs and blocks that do not ascend along the line", () => {
    // Made by hand: the check reads the order of a step and not the board.
    const line = { row: 0 };
    const edge = (col: number) => ({ row: 0, col, dir: "right" as const });
    const pairs: Step = {
      technique: "cross-pair-count",
      actions: [{ kind: "place", cell: { row: 0, col: 4 }, hand: 1 }],
      reason: { kind: "cross-pair-count", line, pairs: [edge(2), edge(0)], hand: 0, cells: [] },
    };
    expect(orderFlaws(pairs, ladder, 6)).toEqual([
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
    expect(orderFlaws(blocks, ladder, 10)).toEqual([
      "the blocks of a balanced-block do not ascend along the line",
    ]);
  });

  it("objects to a what-if with two actions", () => {
    const found = steps.find(({ step }) => step.reason.kind === "what-if");
    if (found === undefined) throw new Error("the contract file has no what-if");
    const [action] = found.step.actions;
    if (action === undefined) throw new Error("the what-if has no action");
    const doubled = { ...found.step, actions: [action, action] };
    expect(orderFlaws(doubled, ladder, found.size)).toEqual(["a what-if does not have one action"]);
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
