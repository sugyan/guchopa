/*
 * Where the engine of the app is made. Everything else takes the engine
 * through the `Engine` interface, so this module is the one place to change
 * when another engine takes over.
 */
import type { Engine } from "guchopa-player";
import { createFixtureEngine } from "guchopa-player/testing";

/**
 * Creates the engine that generates the puzzles and the hints. For now it
 * serves a handful of canned puzzles; the WebAssembly engine will replace
 * it here.
 */
export function createEngine(): Engine {
  return createFixtureEngine();
}
