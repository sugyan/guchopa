import type { Board, Engine, Hint, Puzzle } from "../engine/types.js";
import { type Fixture } from "./fixtures.js";
import { type SampleStep } from "./steps.js";
/** How a fixture engine can be adjusted for a test. */
export interface FixtureEngineOptions {
    /** The puzzles to serve. Default: every fixture that has a difficulty. */
    fixtures?: readonly Fixture[];
    /** The steps `hint` can answer with, each on its own board. Default: every sample step. */
    steps?: readonly SampleStep[];
    /** Answers `hint` instead of the built-in answer, for tests that need a particular hint. */
    hint?: (puzzle: Puzzle, board: Board) => Hint | Promise<Hint>;
    /** Supplies the seeds instead of the random number generator, for reproducible tests. */
    randomSeed?: () => string;
    /** How many milliseconds every call takes. Default: 0, the answer arrives in the next task. */
    delay?: number;
}
/**
 * An engine that serves canned puzzles instead of generating them. It
 * implements the whole `Engine` interface, validates requests and rejects
 * what it cannot serve with the error codes of the engine contract, so
 * components and hosts can be developed and tested without WebAssembly.
 *
 * - `generate` picks among the fixtures of the requested rules, size, style
 *   and difficulty by seed, so the same request always gives the same puzzle.
 * - `hint` knows the solutions of its fixtures, also when further cells of a
 *   solution are given: it reports mistakes and a solved board. It has no
 *   solver that could find a step, but it knows some. On the board of a
 *   sample step it answers with that step, the first one when several
 *   samples share a board. A fixture that comes with its `steps`, as every
 *   one of the three-hand game does, can be played by hints from the givens
 *   to the end: on each board of that game, with the notes that the player
 *   sends, the answer is the next step. An entry that the steps have not made
 *   yet leads off that path. On every other board the answer is `stuck`. Pass
 *   `steps` or `hint` in the options to script other answers.
 */
export declare function createFixtureEngine(options?: FixtureEngineOptions): Engine;
