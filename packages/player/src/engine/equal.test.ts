import { describe, expect, test } from "vitest";
import { sameValue } from "./equal.js";

describe("sameValue", () => {
  test("compares plain values", () => {
    expect(sameValue(1, 1)).toBe(true);
    expect(sameValue("a", "a")).toBe(true);
    expect(sameValue(null, null)).toBe(true);
    expect(sameValue(1, "1")).toBe(false);
    expect(sameValue(0, null)).toBe(false);
    expect(sameValue(null, {})).toBe(false);
    expect(sameValue(undefined, null)).toBe(false);
  });

  test("ignores the order of the keys of an object", () => {
    expect(sameValue({ row: 1, col: 2 }, { col: 2, row: 1 })).toBe(true);
    expect(
      sameValue(
        { kind: "place", cell: { row: 1, col: 2 }, hand: 0 },
        { hand: 0, cell: { col: 2, row: 1 }, kind: "place" },
      ),
    ).toBe(true);
  });

  test("tells objects with other keys or values apart", () => {
    expect(sameValue({ row: 1 }, { row: 2 })).toBe(false);
    expect(sameValue({ row: 1 }, { col: 1 })).toBe(false);
    expect(sameValue({ row: 1 }, { row: 1, col: 0 })).toBe(false);
    expect(sameValue({ row: 1, col: undefined }, { row: 1 })).toBe(false);
  });

  test("keeps the order of a list", () => {
    expect(sameValue([1, 2], [1, 2])).toBe(true);
    expect(sameValue([1, 2], [2, 1])).toBe(false);
    expect(sameValue([1], [1, 1])).toBe(false);
    expect(sameValue([], {})).toBe(false);
    expect(sameValue({ 0: 1 }, [1])).toBe(false);
  });
});
