/*
 * Where the engine of the app is made. Everything else takes the engine
 * through the `Engine` interface of the player, so this module is the one
 * place that knows about the worker and the WebAssembly module.
 */
import {
  createRestartableEngine,
  createWorkerEngine,
  type RestartableEngine,
} from "./wasm-engine.js";

export type { RestartableEngine } from "./wasm-engine.js";

/**
 * Starts the worker that runs the engine. The bundler reads this expression:
 * it builds the worker as a file of its own and puts the address of that
 * file here, also when the app is served under a sub-path.
 */
function spawn(): Worker {
  return new Worker(new URL("./worker.ts", import.meta.url), { type: "module" });
}

/**
 * Creates the engine that generates the puzzles and the hints: the
 * WebAssembly module of the Rust engine in a Web Worker, so that a puzzle
 * that takes long does not hold up the page. The worker starts at once and
 * loads the module in the background; calls made before it is ready wait.
 *
 * An engine that could not be loaded rejects every call until `restart`
 * starts a new worker.
 */
export function createEngine(): RestartableEngine {
  return createRestartableEngine(() => createWorkerEngine(spawn));
}
