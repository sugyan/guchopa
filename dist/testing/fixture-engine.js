import { createEngineError } from "../engine/errors.js";
import { isSeed, randomSeed } from "../engine/seed.js";
import { allFixtures } from "./fixtures.js";
import { allSampleSteps } from "./steps.js";
// src/testing/fixture-engine.ts
var DIFFICULTIES = [
	"easy",
	"medium",
	"hard",
	"expert",
	"master"
];
/** The techniques of the ladder with their tiers, cheapest first. */
var LADDER = [
	["pair", "easy"],
	["sandwich", "easy"],
	["sign", "easy"],
	["quota-full", "easy"],
	["equal-pair-capped", "medium"],
	["equal-pair-quota", "medium"],
	["cross-pair-count", "medium"],
	["last-one", "medium"],
	["last-pair", "medium"],
	["group-count", "hard"],
	["balanced-block", "hard"],
	["line-enumeration", "hard"],
	["what-if-short", "expert"],
	["what-if-long", "master"]
];
function count(grid) {
	return grid.flat().filter((item) => item !== null).length;
}
function sameJson(a, b) {
	return JSON.stringify(a) === JSON.stringify(b);
}
/**
* Whether a puzzle is the fixture, or the fixture with further cells of its
* solution given. Such a puzzle has the solution of the fixture and no other.
*/
function poses(fixture, puzzle) {
	const { rules, size, signs, givens } = fixture.puzzle;
	return sameJson({
		rules,
		size,
		signs
	}, {
		rules: puzzle.rules,
		size: puzzle.size,
		signs: puzzle.signs
	}) && givens.every((row, r) => row.every((given, c) => {
		const posed = puzzle.givens[r]?.[c] ?? null;
		return given === null ? posed === null || posed === fixture.solution[r]?.[c] : posed === given;
	}));
}
/**
* An engine that serves canned puzzles instead of generating them. It
* implements the whole `Engine` interface, validates requests and rejects
* what it cannot serve with the error codes of the engine contract, so
* components and hosts can be developed and tested without WebAssembly.
*
* - `generate` picks among the fixtures of the requested rules, size and
*   difficulty by seed, so the same request always gives the same puzzle.
*   Every fixture counts as style `mixed`.
* - `hint` serves the two-hand game and rejects a three-hand puzzle as
*   unsupported. It knows the solutions of its fixtures, also when further
*   cells of a solution are given: it reports mistakes and a solved board.
*   It has no solver that could find a step. On the board of a sample step
*   it answers with that step, the first one when several samples share a
*   board, and with `stuck` on every other board. Pass `steps` or `hint` in
*   the options to script other answers.
*/
function createFixtureEngine(options = {}) {
	const served = (options.fixtures ?? allFixtures).filter((fixture) => fixture.difficulty !== void 0);
	const delay = options.delay ?? 0;
	const later = (answer) => new Promise((resolve) => setTimeout(resolve, delay)).then(answer);
	const info = () => {
		const games = [];
		for (const fixture of served) {
			const { rules, size } = fixture.puzzle;
			let game = games.find((item) => item.rules.hands === rules.hands);
			if (!game) games.push(game = {
				rules: { ...rules },
				sizes: []
			});
			let sizeInfo = game.sizes.find((item) => item.size === size);
			if (!sizeInfo) game.sizes.push(sizeInfo = {
				size,
				styles: [{
					style: "mixed",
					difficulties: []
				}]
			});
			const difficulties = sizeInfo.styles[0]?.difficulties ?? [];
			if (!difficulties.includes(fixture.difficulty)) difficulties.push(fixture.difficulty);
		}
		for (const game of games) {
			game.sizes.sort((a, b) => a.size - b.size);
			for (const { styles } of game.sizes) for (const { difficulties } of styles) difficulties.sort((a, b) => DIFFICULTIES.indexOf(a) - DIFFICULTIES.indexOf(b));
		}
		games.sort((a, b) => a.rules.hands - b.rules.hands);
		return {
			engineVersion: "0.0.0-fixtures",
			generatorVersion: 0,
			techniques: LADDER.map(([technique, difficulty]) => ({
				technique,
				difficulty
			})),
			games
		};
	};
	const generate = (request) => {
		if (!isSeed(request.seed)) throw createEngineError("invalid-request", `"${request.seed}" is not a seed`);
		const style = request.style ?? "mixed";
		const candidates = served.filter(({ puzzle, difficulty }) => puzzle.rules.hands === request.rules.hands && puzzle.size === request.size && style === "mixed" && (request.difficulty === void 0 || difficulty === request.difficulty));
		const fixture = candidates[Number(BigInt(request.seed) % BigInt(candidates.length || 1))];
		if (!fixture) throw createEngineError("unsupported", `no fixture for ${request.rules.hands} hands, size ${request.size}, style ${style}, difficulty ${request.difficulty ?? "any"}`);
		return structuredClone({
			puzzle: fixture.puzzle,
			solution: fixture.solution,
			difficulty: fixture.difficulty,
			seed: request.seed,
			style,
			stats: {
				givens: count(fixture.puzzle.givens),
				signs: count(fixture.puzzle.signs.right) + count(fixture.puzzle.signs.down),
				attempts: 1
			},
			generatorVersion: 0
		});
	};
	const hint = (puzzle, board) => {
		if (options.hint) return options.hint(puzzle, board);
		if (puzzle.rules.hands !== 2) throw createEngineError("unsupported", "hints cover the two-hand game only");
		const fixture = (options.fixtures ?? allFixtures).find((item) => poses(item, puzzle));
		if (!fixture) throw createEngineError("unsupported", "the puzzle is not one of the fixtures");
		const entries = fixture.solution.flatMap((row, r) => row.map((hand, c) => ({
			cell: {
				row: r,
				col: c
			},
			hand,
			entry: board.cells[r]?.[c] ?? null
		})));
		const mistakes = entries.filter(({ hand, entry }) => entry !== null && entry !== hand).map(({ cell }) => cell);
		if (mistakes.length > 0) return {
			kind: "mistakes",
			cells: mistakes
		};
		if (entries.every(({ entry }) => entry !== null)) return { kind: "solved" };
		const sample = (options.steps ?? allSampleSteps).find((item) => sameJson(item.fixture.puzzle, fixture.puzzle) && sameJson(item.cells, board.cells));
		return sample ? {
			kind: "step",
			step: structuredClone(sample.step)
		} : { kind: "stuck" };
	};
	return {
		info: () => later(info),
		generate: (request) => later(() => generate(request)),
		hint: (puzzle, board) => later(() => hint(puzzle, board)),
		randomSeed: options.randomSeed ?? randomSeed
	};
}
export { createFixtureEngine };
