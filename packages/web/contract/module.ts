/*
 * The built WebAssembly engine in Node, for the tests of this directory:
 * the module that `npm run build:wasm` writes, started from its bytes. A
 * browser fetches the module and starts it the same way.
 */
import type {
  BoardState,
  EngineInfo,
  GenerateRequest,
  GenerateResult,
  Hint,
  Puzzle,
} from "guchopa-player";
import { readFileSync } from "node:fs";
import { generate, hint, info, initSync } from "../src/engine/pkg/guchopa_wasm.js";
import type { EngineModule } from "../src/engine/serve.js";

const BYTES = new URL("../src/engine/pkg/guchopa_wasm_bg.wasm", import.meta.url);

let started = false;

/** The functions of the module as it exports them: values in, values out. */
export function loadModule(): EngineModule {
  if (!started) {
    initSync({ module: readFileSync(BYTES) });
    started = true;
  }
  return { info, generate, hint };
}

/** The calls of the module with the types that the engine contract gives them. */
export interface DirectEngine {
  info(): EngineInfo;
  generate(request: GenerateRequest): GenerateResult;
  hint(puzzle: Puzzle, board: BoardState): Hint;
}

/**
 * The module behind the types of the contract. The types are a claim that
 * the tests of this directory examine: the compiler for the calls of the
 * contract file, and the walks through whole games for what the module
 * answers there.
 */
export function loadEngine(): DirectEngine {
  const module = loadModule();
  return {
    info: () => module.info() as EngineInfo,
    generate: (request) => module.generate(request) as GenerateResult,
    hint: (puzzle, board) => module.hint({ puzzle, board }) as Hint,
  };
}
