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
var STYLES = [
	"mixed",
	"sign-heavy",
	"classic"
];
/** The techniques of the two-hand game with their tiers, cheapest first. */
var TWO_HAND_LADDER = [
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
/** The techniques of the three-hand game with their tiers, cheapest first. */
var THREE_HAND_LADDER = [
	["sign", "easy"],
	["last-hand", "easy"],
	["last-place", "easy"],
	["linked-last-hand", "medium"],
	["linked-last-place", "medium"],
	["chained-last-hand", "hard"],
	["chained-last-place", "hard"],
	["line-count", "hard"],
	["hand-fit", "hard"],
	["line-fit", "hard"],
	["what-if-short", "expert"],
	["what-if-long", "master"]
];
function ladder(rungs) {
	return rungs.map(([technique, difficulty]) => ({
		technique,
		difficulty
	}));
}
function count(grid) {
	return grid.flat().filter((item) => item !== null).length;
}
function sameJson(a, b) {
	return JSON.stringify(a) === JSON.stringify(b);
}
/** Whether the notes of a board show that a cell does not hold a hand. */
function shows({ notes }, { row, col }, hand) {
	const note = notes?.[row]?.[col] ?? [];
	return note.length > 0 && !note.includes(hand);
}
/**
* The next step of the game that is played by the hints of a fixture alone,
* or `null` when the board is no board of that game: it holds exactly the
* hands of the steps so far, and its notes show every elimination that they
* made in a cell that is still empty. As the engine does, it passes over a
* step all of whose eliminations the notes show already.
*/
function stepOnPath({ puzzle, steps = [] }, board) {
	const cells = puzzle.givens.map((row) => [...row]);
	const eliminated = [];
	for (const step of steps) {
		const known = eliminated.every(({ cell, hand }) => cells[cell.row]?.[cell.col] !== null || shows(board, cell, hand));
		const had = step.actions.every(({ kind, cell, hand }) => kind === "eliminate" && shows(board, cell, hand));
		if (known && !had && sameJson(cells, board.cells)) return step;
		for (const { kind, cell, hand } of step.actions) {
			const row = cells[cell.row];
			if (kind === "eliminate") eliminated.push({
				cell,
				hand
			});
			else if (row !== void 0) row[cell.col] = hand;
		}
	}
	return null;
}
/** Whether the notes of a board are a list of hands in play for every cell of the puzzle. */
function validNotes({ size, rules }, notes) {
	return notes.length === size && notes.every((row) => row.length === size && row.every((note) => note.every((hand) => Number.isInteger(hand) && hand >= 0 && hand < rules.hands)));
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
function createFixtureEngine(options = {}) {
	const served = (options.fixtures ?? allFixtures).filter((fixture) => fixture.difficulty !== void 0);
	const delay = options.delay ?? 0;
	const later = (answer) => new Promise((resolve) => setTimeout(resolve, delay)).then(answer);
	const info = () => {
		const games = [];
		for (const fixture of served) {
			const { rules, size } = fixture.puzzle;
			const style = fixture.style ?? "mixed";
			let game = games.find((item) => item.rules.hands === rules.hands);
			if (!game) games.push(game = {
				rules: { ...rules },
				sizes: []
			});
			let sizeInfo = game.sizes.find((item) => item.size === size);
			if (!sizeInfo) game.sizes.push(sizeInfo = {
				size,
				styles: []
			});
			let styleInfo = sizeInfo.styles.find((item) => item.style === style);
			if (!styleInfo) sizeInfo.styles.push(styleInfo = {
				style,
				difficulties: []
			});
			const { difficulties } = styleInfo;
			if (!difficulties.includes(fixture.difficulty)) difficulties.push(fixture.difficulty);
		}
		for (const game of games) {
			if (game.rules.hands === 3) game.techniques = ladder(THREE_HAND_LADDER);
			game.sizes.sort((a, b) => a.size - b.size);
			for (const { styles } of game.sizes) {
				styles.sort((a, b) => STYLES.indexOf(a.style) - STYLES.indexOf(b.style));
				for (const { difficulties } of styles) difficulties.sort((a, b) => DIFFICULTIES.indexOf(a) - DIFFICULTIES.indexOf(b));
			}
		}
		games.sort((a, b) => a.rules.hands - b.rules.hands);
		return {
			engineVersion: "0.0.0-fixtures",
			generatorVersion: 0,
			techniques: ladder(TWO_HAND_LADDER),
			games
		};
	};
	const generate = (request) => {
		if (!isSeed(request.seed)) throw createEngineError("invalid-request", `"${request.seed}" is not a seed`);
		const style = request.style ?? "mixed";
		const candidates = served.filter(({ puzzle, difficulty, style: own = "mixed" }) => puzzle.rules.hands === request.rules.hands && puzzle.size === request.size && own === style && (request.difficulty === void 0 || difficulty === request.difficulty));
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
		if (board.notes !== void 0 && !validNotes(puzzle, board.notes)) throw createEngineError("invalid-request", "the notes do not fit the board");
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
		const step = (options.steps ?? allSampleSteps).find((item) => sameJson(item.fixture.puzzle, fixture.puzzle) && sameJson(item.cells, board.cells))?.step ?? stepOnPath(fixture, board);
		return step ? {
			kind: "step",
			step: structuredClone(step)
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
