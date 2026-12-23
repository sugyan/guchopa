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
  Hand,
  Hint,
  Puzzle,
} from "guchopa-player";
import { readFileSync } from "node:fs";
import { generate, hint, info, initSync, solve } from "../src/engine/pkg/guchopa_wasm.js";
import type { EngineModule } from "../src/engine/serve.js";

const BYTES = new URL("../src/engine/pkg/guchopa_wasm_bg.wasm", import.meta.url);

let started = false;

/** Every function of the module: those that the worker of the app calls, and `solve`. */
export interface WholeModule extends EngineModule {
  solve(request: unknown): unknown;
}

/** The functions of the module as it exports them: values in, values out. */
export function loadModule(): WholeModule {
  if (!started) {
    initSync({ module: readFileSync(BYTES) });
    started = true;
  }
  return { info, generate, hint, solve };
}

/** The calls of the module with the types that the engine contract gives them. */
export interface DirectEngine {
  info(): EngineInfo;
  generate(request: GenerateRequest): GenerateResult;
  hint(puzzle: Puzzle, board: BoardState): Hint;
  solve(puzzle: Puzzle): Hand[][];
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
    solve: (puzzle) => module.solve({ puzzle }) as Hand[][],
  };
}
