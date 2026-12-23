// @vitest-environment node
/*
 * The contract file, replayed on the built WebAssembly module. The Rust side
 * makes every call of the file natively and pins the answers; here the same
 * calls go to the module, which has to give the same answers. So a puzzle of
 * a seed and a hint for a board are the same natively and in a browser.
 */
import { describe, expect, it } from "vitest";
import { serve } from "../src/engine/serve.js";
import { readContract } from "./fixture.js";
import { loadModule } from "./module.js";

const module = loadModule();
const calls = Object.entries(readContract());
/** The calls that the app makes through its worker. */
const passedOn = calls.flatMap(([name, call]) =>
  call.method === "solve" ? [] : [[name, call] as const],
);

/** Makes a call and tells what came back and what was thrown. */
function make(method: string, params: unknown): { result?: unknown; thrown?: unknown } {
  try {
    switch (method) {
      case "info":
        return { result: module.info() };
      case "generate":
        return { result: module.generate(params) };
      case "hint":
        return { result: module.hint(params) };
      case "solve":
        return { result: module.solve(params) };
      default:
        throw new Error(`the module has no function ${method}`);
    }
  } catch (thrown) {
    return { thrown };
  }
}

describe("the contract file on the WebAssembly module", () => {
  it("has calls of every method, with results and with errors", () => {
    const kinds = new Set(calls.map(([, call]) => `${call.method} ${"result" in call}`));
    expect([...kinds].sort()).toEqual([
      "generate false",
      "generate true",
      "hint false",
      "hint true",
      "info true",
      "solve false",
      "solve true",
    ]);
  });

  it.each(calls)("%s", (_name, call) => {
    const { result, thrown } = make(call.method, call.params);
    if ("result" in call) {
      expect(thrown).toBeUndefined();
      expect(result).toStrictEqual(call.result);
      return;
    }
    // An error is a plain object with a code and a message and nothing else.
    expect(result).toBeUndefined();
    expect(thrown).not.toBeInstanceOf(Error);
    expect(Object.getPrototypeOf(thrown)).toBe(Object.prototype);
    expect(Object.keys(thrown as object).sort()).toEqual(["code", "message"]);
    const { code, message } = thrown as { code: unknown; message: unknown };
    expect(code).toBe(call.error.code);
    if (call.error.code === "invalid-request") {
      // The words for a request that could not be read come from the reader
      // of the data, which is another one for JSON than for JavaScript values.
      expect(typeof message).toBe("string");
      expect(message).not.toBe("");
    } else {
      expect(message).toBe(call.error.message);
    }
  });

  it.each(passedOn)("%s, as the worker answers it", (_name, call) => {
    const response = serve(module, { id: 7, method: call.method, params: call.params });
    if ("result" in call) {
      expect(response).toStrictEqual({ id: 7, ok: true, result: call.result });
    } else {
      expect(response).toMatchObject({ id: 7, ok: false, error: { code: call.error.code } });
      // A request that the engine refuses leaves the module in use.
      expect(response).not.toHaveProperty("fatal");
    }
  });

  it("gives the same answer to the same call every time", () => {
    for (const [, call] of calls) {
      if (!("result" in call)) continue;
      expect(make(call.method, call.params)).toStrictEqual(make(call.method, call.params));
    }
  });

  it("leaves the values of a request as they were", () => {
    for (const [, call] of calls) {
      const before = JSON.stringify(call.params);
      make(call.method, call.params);
      expect(JSON.stringify(call.params)).toBe(before);
    }
  });
});
