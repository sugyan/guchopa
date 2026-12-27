// The contract file, replayed on the built module. `tests/contract.rs` makes
// every call of the file natively and pins the answers; here the same calls go
// to the module, which has to give the same answers. So the puzzle of a seed
// and the hint for a board are the same natively and in a browser.

import assert from "node:assert/strict";
import { describe, it } from "node:test";

import * as exported from "../../pkg/guchopa_wasm.js";
import { calls, engine } from "./module.mjs";

/** Makes a call and tells what came back or what was thrown. */
function make({ method, params }) {
  try {
    return { result: engine[method](params) };
  } catch (thrown) {
    return { thrown };
  }
}

describe("the contract file on the built module", () => {
  it("has calls of everything that the module exports, with results and with errors", () => {
    // Two exports are there to start the module.
    const functions = Object.keys(exported).filter(
      (name) => name !== "default" && name !== "initSync",
    );
    assert.deepEqual(functions.sort(), Object.keys(engine).sort());

    const kinds = new Set(calls.map(([, call]) => `${call.method} ${"result" in call}`));
    assert.deepEqual([...kinds].sort(), [
      "generate false",
      "generate true",
      "hint false",
      "hint true",
      "info true",
      "solve false",
      "solve true",
    ]);
  });

  for (const [name, call] of calls) {
    it(name, () => {
      const { result, thrown } = make(call);
      if ("result" in call) {
        assert.equal(thrown, undefined);
        assert.deepEqual(result, call.result);
        return;
      }
      // An error is a plain object with a code and a message and nothing else.
      assert.equal(result, undefined);
      assert.equal(Object.getPrototypeOf(thrown), Object.prototype);
      assert.deepEqual(Object.keys(thrown).sort(), ["code", "message"]);
      assert.equal(thrown.code, call.error.code);
      if (thrown.code === "invalid-request") {
        // The words for a request that could not be read come from the reader
        // of the data, which is another one for JSON than for JavaScript values.
        assert.equal(typeof thrown.message, "string");
        assert.notEqual(thrown.message, "");
      } else {
        assert.equal(thrown.message, call.error.message);
      }
    });
  }

  it("gives the same answer to the same call every time", () => {
    for (const [name, call] of calls) {
      if ("result" in call) assert.deepEqual(make(call), make(call), name);
    }
  });

  it("leaves the values of a request as they were", () => {
    for (const [name, call] of calls) {
      const before = JSON.stringify(call.params);
      make(call);
      assert.equal(JSON.stringify(call.params), before, name);
    }
  });
});
