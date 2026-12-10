/**
 * Test support: canned puzzles, an engine that serves them, and readers for
 * the text format of puzzles. Nothing in here is needed to play a puzzle.
 */
export { createFixtureEngine, type FixtureEngineOptions } from "./fixture-engine.js";
export { allFixtures, fixtures, type Fixture } from "./fixtures.js";
export { parseGrid, parsePuzzle, parseSolution } from "./text.js";
