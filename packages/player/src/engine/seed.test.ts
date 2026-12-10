import { describe, expect, test } from "vitest";
import { isSeed, MAX_SEED, parseSeed, randomSeed } from "./seed.js";

describe("isSeed", () => {
  test("accepts every u64 in canonical decimal form", () => {
    for (const seed of ["0", "7", "42", "9999999999999999999", "18446744073709551614", MAX_SEED]) {
      expect(isSeed(seed), seed).toBe(true);
    }
  });

  test("rejects everything else", () => {
    const rejected = [
      "",
      " 1",
      "1 ",
      "01",
      "00",
      "-1",
      "+1",
      "1.0",
      "1e3",
      "0x10",
      "１２",
      "abc",
      "18446744073709551616",
      "99999999999999999999",
      "100000000000000000000",
    ];
    for (const seed of rejected) {
      expect(isSeed(seed), JSON.stringify(seed)).toBe(false);
    }
  });
});

describe("parseSeed", () => {
  test("normalises what a person types", () => {
    expect(parseSeed("42")).toBe("42");
    expect(parseSeed("  42\n")).toBe("42");
    expect(parseSeed("0042")).toBe("42");
    expect(parseSeed("000")).toBe("0");
    expect(parseSeed(`00${MAX_SEED}`)).toBe(MAX_SEED);
  });

  test("returns null for text that is not a u64", () => {
    for (const text of ["", "   ", "-3", "4 2", "seed", "1.5", "18446744073709551616"]) {
      expect(parseSeed(text), JSON.stringify(text)).toBeNull();
    }
  });
});

describe("randomSeed", () => {
  test("returns valid seeds that differ from call to call", () => {
    const seeds = Array.from({ length: 20 }, () => randomSeed());
    for (const seed of seeds) {
      expect(isSeed(seed), seed).toBe(true);
    }
    expect(new Set(seeds).size).toBe(seeds.length);
  });
});
