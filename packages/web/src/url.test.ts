import type { GenerateRequest } from "guchopa-player";
import { describe, expect, it } from "vitest";
import { formatRequest, namesRequest, parseRequest, sameRequest } from "./url.js";

const plain: GenerateRequest = { rules: { hands: 2 }, size: 6, seed: "123" };

describe("parseRequest", () => {
  it("reads a request with everything in it", () => {
    expect(parseRequest("?size=6&difficulty=hard&style=mixed&seed=123")).toEqual({
      ...plain,
      difficulty: "hard",
      style: "mixed",
    });
  });

  it("needs only a size and a seed", () => {
    expect(parseRequest("?size=6&seed=123")).toEqual(plain);
    expect(parseRequest("size=6&seed=123")).toEqual(plain);
    expect(parseRequest("?seed=123&size=6")).toEqual(plain);
  });

  it("finds no request in a query without one", () => {
    expect(parseRequest("")).toBeNull();
    expect(parseRequest("?")).toBeNull();
    expect(parseRequest("?size=6")).toBeNull();
    expect(parseRequest("?seed=123")).toBeNull();
    expect(parseRequest("?difficulty=hard&style=mixed")).toBeNull();
    expect(parseRequest("?utm_source=somewhere")).toBeNull();
  });

  it("ignores parameters that it does not know", () => {
    expect(parseRequest("?size=6&seed=123&utm_source=somewhere&unique=1")).toEqual(plain);
  });

  it("reads every difficulty and every style", () => {
    for (const difficulty of ["easy", "medium", "hard", "expert", "master"] as const) {
      expect(parseRequest(`?size=8&seed=1&difficulty=${difficulty}`)?.difficulty).toBe(difficulty);
    }
    for (const style of ["mixed", "sign-heavy", "classic"] as const) {
      expect(parseRequest(`?size=8&seed=1&style=${style}`)?.style).toBe(style);
    }
  });

  it("reads the game, which is the two-hand game unless stated", () => {
    expect(parseRequest("?size=6&seed=1")?.rules).toEqual({ hands: 2 });
    expect(parseRequest("?hands=2&size=6&seed=1")?.rules).toEqual({ hands: 2 });
    expect(parseRequest("?hands=3&size=9&seed=1")?.rules).toEqual({ hands: 3 });
  });

  it("takes the whole range of seeds and tidies them", () => {
    expect(parseRequest("?size=6&seed=0")?.seed).toBe("0");
    expect(parseRequest("?size=6&seed=18446744073709551615")?.seed).toBe("18446744073709551615");
    expect(parseRequest("?size=6&seed=007")?.seed).toBe("7");
    expect(parseRequest("?size=6&seed=%2042%20")?.seed).toBe("42");
  });

  it.each([
    "?size=6&seed=18446744073709551616",
    "?size=6&seed=-1",
    "?size=6&seed=1e3",
    "?size=6&seed=abc",
    "?size=6&seed=",
    "?size=&seed=1",
    "?size=0&seed=1",
    "?size=-6&seed=1",
    "?size=6.5&seed=1",
    "?size=six&seed=1",
    "?size=100&seed=1",
    "?size=06&seed=1",
    "?size=6&seed=1&difficulty=impossible",
    "?size=6&seed=1&difficulty=",
    "?size=6&seed=1&difficulty=Hard",
    "?size=6&seed=1&style=signs",
    "?size=6&seed=1&hands=4",
    "?size=6&seed=1&hands=two",
    "?size=6&size=8&seed=1",
    "?size=6&seed=1&seed=2",
    "?size=6&seed=1&style=mixed&style=classic",
  ])("reads no request from %s", (search) => {
    expect(parseRequest(search)).toBeNull();
  });
});

describe("namesRequest", () => {
  it("finds the parameters of a request, whatever their values", () => {
    expect(namesRequest("?size=6&seed=1")).toBe(true);
    expect(namesRequest("?size=six")).toBe(true);
    expect(namesRequest("?seed=")).toBe(true);
    expect(namesRequest("?utm_source=somewhere&style=Mixed")).toBe(true);
    expect(namesRequest("?difficulty")).toBe(true);
    expect(namesRequest("?hands=3")).toBe(true);
  });

  it("finds none in a query that is about something else", () => {
    expect(namesRequest("")).toBe(false);
    expect(namesRequest("?")).toBe(false);
    expect(namesRequest("?utm_source=somewhere")).toBe(false);
    expect(namesRequest("?sizes=6&Seed=1")).toBe(false);
  });
});

describe("formatRequest", () => {
  it("writes the parameters in a fixed order", () => {
    expect(formatRequest({ ...plain, difficulty: "hard", style: "mixed" })).toBe(
      "?size=6&difficulty=hard&style=mixed&seed=123",
    );
  });

  it("leaves out what the request leaves out", () => {
    expect(formatRequest(plain)).toBe("?size=6&seed=123");
    expect(formatRequest({ ...plain, style: "sign-heavy" })).toBe(
      "?size=6&style=sign-heavy&seed=123",
    );
  });

  it("names the game only when it is not the two-hand game", () => {
    expect(formatRequest({ ...plain, rules: { hands: 3 }, size: 9 })).toBe(
      "?hands=3&size=9&seed=123",
    );
  });

  it("is read back as the same request", () => {
    const requests: GenerateRequest[] = [
      plain,
      { ...plain, difficulty: "master" },
      { ...plain, style: "classic" },
      { rules: { hands: 3 }, size: 12, seed: "18446744073709551615", difficulty: "easy" },
      { rules: { hands: 2 }, size: 16, seed: "0", difficulty: "expert", style: "sign-heavy" },
    ];
    for (const request of requests) {
      expect(parseRequest(formatRequest(request))).toEqual(request);
    }
  });
});

describe("sameRequest", () => {
  it("compares every part of two requests", () => {
    expect(sameRequest(plain, { ...plain })).toBe(true);
    expect(sameRequest(plain, { ...plain, seed: "124" })).toBe(false);
    expect(sameRequest(plain, { ...plain, size: 8 })).toBe(false);
    expect(sameRequest(plain, { ...plain, rules: { hands: 3 } })).toBe(false);
    expect(sameRequest(plain, { ...plain, difficulty: "easy" })).toBe(false);
    expect(sameRequest({ ...plain, difficulty: "easy" }, { ...plain, difficulty: "easy" })).toBe(
      true,
    );
    expect(sameRequest(plain, { ...plain, style: "classic" })).toBe(false);
  });

  it("takes a missing style for the mixed one", () => {
    expect(sameRequest(plain, { ...plain, style: "mixed" })).toBe(true);
  });

  it("tells a request from none", () => {
    expect(sameRequest(null, null)).toBe(true);
    expect(sameRequest(plain, null)).toBe(false);
    expect(sameRequest(null, plain)).toBe(false);
  });
});
