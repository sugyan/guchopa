// The built module for the tests in this directory, started in Node from its
// bytes, and the calls of the contract file, which it has to answer.
//
//     wasm-pack build crates/guchopa-wasm --target web --release
//     node --test "crates/guchopa-wasm/tests/node/*.test.mjs"

import { readFileSync } from "node:fs";

import { generate, hint, info, initSync, solve } from "../../pkg/guchopa_wasm.js";

const read = (path) => readFileSync(new URL(path, import.meta.url));

initSync({ module: read("../../pkg/guchopa_wasm_bg.wasm") });

/** The functions of the module by their names: values in, values out. */
export const engine = { generate, hint, info, solve };

/** The calls of the contract file with their names, in the order of the file. */
export const calls = Object.entries(JSON.parse(read("../fixtures/contract.json")));
