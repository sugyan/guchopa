import { describe, expect, it } from "vitest";
import { errorOf, isEngineReady, isEngineResponse } from "./protocol.js";

describe("the messages of the worker", () => {
  it("are told apart by their fields", () => {
    const ready = { ready: true };
    const failed = { ready: false, error: { code: "internal", message: "no module" } };
    const answer = { id: 1, ok: true, result: null };
    const refusal = { id: 2, ok: false, error: { code: "unsupported", message: "no" } };
    expect([ready, failed, answer, refusal].map(isEngineReady)).toEqual([true, true, false, false]);
    expect([ready, failed, answer, refusal].map(isEngineResponse)).toEqual([
      false,
      false,
      true,
      true,
    ]);
  });

  it.each([
    null,
    undefined,
    "ready",
    1,
    [],
    {},
    { ready: "yes" },
    { id: "1", ok: true },
    { id: 1 },
  ])("are not found in %j", (message) => {
    expect(isEngineReady(message)).toBe(false);
    expect(isEngineResponse(message)).toBe(false);
  });
});

describe("the error of a call", () => {
  it("is the plain object that the engine threw, without anything else it carries", () => {
    const thrown = { code: "unsupported", message: "not offered", extra: () => undefined };
    expect(errorOf(thrown)).toEqual({ code: "unsupported", message: "not offered" });
  });

  it.each([
    ["an Error", new Error("unreachable"), "unreachable"],
    ["an Error with a code", Object.assign(new Error("trap"), { code: "unsupported" }), "trap"],
    ["a text", "it broke", "it broke"],
    ["an object without a message", { code: "unsupported" }, "[object Object]"],
    ["an object with a code that is no text", { code: 7, message: "seven" }, "[object Object]"],
    ["nothing", undefined, "undefined"],
  ])("is an internal failure for %s", (_, thrown, message) => {
    expect(errorOf(thrown)).toEqual({ code: "internal", message });
  });
});
