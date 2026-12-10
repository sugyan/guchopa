import { describe, expect, test } from "vitest";
import { createEngineError, engineErrorCode, toEngineError } from "./errors.js";

describe("engineErrorCode", () => {
  test("reads the code of an engine failure", () => {
    expect(engineErrorCode(createEngineError("unsupported", "no such size"))).toBe("unsupported");
    expect(engineErrorCode({ code: "not-unique", message: "two solutions" })).toBe("not-unique");
  });

  test("counts everything else as internal", () => {
    expect(engineErrorCode(new Error("boom"))).toBe("internal");
    expect(engineErrorCode({ code: "ENOENT" })).toBe("internal");
    expect(engineErrorCode({ code: 404 })).toBe("internal");
    expect(engineErrorCode("unsupported")).toBe("internal");
    expect(engineErrorCode(null)).toBe("internal");
    expect(engineErrorCode(undefined)).toBe("internal");
  });
});

describe("createEngineError", () => {
  test("builds an Error with a code and a message", () => {
    const error = createEngineError("target-not-reached", "no hard puzzle in 200 attempts");
    expect(error).toBeInstanceOf(Error);
    expect(error.code).toBe("target-not-reached");
    expect(error.message).toBe("no hard puzzle in 200 attempts");
  });
});

describe("toEngineError", () => {
  test("passes an engine failure through", () => {
    const failure = createEngineError("no-solution", "contradictory signs");
    expect(toEngineError(failure)).toBe(failure);
  });

  test("wraps the plain object a WebAssembly function throws", () => {
    const error = toEngineError({ code: "invalid-request", message: "bad seed" });
    expect(error).toBeInstanceOf(Error);
    expect(error.code).toBe("invalid-request");
    expect(error.message).toBe("bad seed");
  });

  test("turns unknown failures into internal ones and keeps their message", () => {
    const fromError = toEngineError(new RangeError("out of memory"));
    expect(fromError.code).toBe("internal");
    expect(fromError.message).toBe("out of memory");

    const foreign = Object.assign(new Error("not ours"), { code: "ERR_FOREIGN" });
    expect(toEngineError(foreign).code).toBe("internal");
    expect(toEngineError(foreign).message).toBe("not ours");

    expect(toEngineError("worker crashed").message).toBe("worker crashed");
    expect(toEngineError({ message: "only a message" }).message).toBe("only a message");
    expect(toEngineError(undefined).code).toBe("internal");
    expect(toEngineError(42).message).toBe("unknown engine failure");
  });
});
