// src/messages.ts
var NEIGHBOURS = {
	left: "the cell on its left",
	right: "the cell on its right",
	above: "the cell above",
	below: "the cell below"
};
var RELATIONS = {
	same: "same as",
	differ: "different from",
	wins: "beats",
	loses: "loses to"
};
function counted(count, one, many) {
	return `${count} ${count === 1 ? one : many}`;
}
/** "a", "a and b" or "a, b and c". */
function listed(items) {
	if (items.length <= 1) return items.join("");
	return `${items.slice(0, -1).join(", ")} and ${String(items.at(-1))}`;
}
/**
* The same with a comma before the last item, for items that have an "and"
* in them already: "in rows 1 and 2, and in rows 4 and 5".
*/
function listedApart(items) {
	if (items.length <= 1) return items.join("");
	return `${items.slice(0, -1).join(", ")}, and ${String(items.at(-1))}`;
}
/** "a", "a or b" or "a, b or c". */
function alternatives(items) {
	if (items.length <= 1) return items.join("");
	return `${items.slice(0, -1).join(", ")} or ${String(items.at(-1))}`;
}
function capitalised(text) {
	return text.charAt(0).toUpperCase() + text.slice(1);
}
function lineNoun(line) {
	return "row" in line ? "row" : "column";
}
function lineName(line) {
	return "row" in line ? `row ${line.row + 1}` : `column ${line.col + 1}`;
}
function cellName(cell) {
	return `the cell in row ${cell.row + 1}, column ${cell.col + 1}`;
}
/** The numbers that tell the cells of a line apart, counted from one. */
function numbersIn(line, cells) {
	return cells.map((cell) => ("row" in line ? cell.col : cell.row) + 1);
}
/** Cells of a line by what tells them apart: "column 4", "columns 4 and 5" or "rows 1, 2 and 6". */
function placesIn(line, cells) {
	return `${"row" in line ? "column" : "row"}${cells.length === 1 ? "" : "s"} ${listed(numbersIn(line, cells))}`;
}
/** Neighbouring cells of a line from the first to the last: "columns 3 to 5". */
function spanIn(line, cells) {
	const numbers = numbersIn(line, cells);
	return `${"row" in line ? "columns" : "rows"} ${numbers[0] ?? 0} to ${numbers.at(-1) ?? 0}`;
}
/** "the cell in column 4" or "the cells in columns 4 and 5". */
function cellsIn(line, cells) {
	return `the cell${cells.length === 1 ? "" : "s"} in ${placesIn(line, cells)}`;
}
/** The board before the `steps` moves of a what-if that filled `cells`, as a move after them calls it. */
function boardBefore(cells, steps) {
	return `the same board as the ${steps === 1 ? "step" : "steps"} that filled ` + (cells.length === 1 ? "it" : "them");
}
/** A sign and the word after it stay on one line, hence the no-break spaces around here. */
var SIGNS = {
	same: "=",
	differ: "×"
};
/** A sign with the article that its name takes: "an equals sign", "a cross". */
var A_SIGN = {
	same: `an ${SIGNS.same}\u00a0sign`,
	differ: `a ${SIGNS.differ}\u00a0sign`
};
var SIGN_MEANINGS = {
	same: "they hold the same hand",
	differ: "they hold different hands"
};
var hints = {
	panel: "Hint",
	back: "Back",
	next: "Next",
	apply: "Apply",
	close: "Close",
	progress: (current, total) => `Step ${current} of ${total}`,
	technique: {
		pair: {
			name: "Pair",
			description: "Two equal hands side by side cannot get a third one next to them."
		},
		sandwich: {
			name: "Sandwich",
			description: "An empty cell between two equal hands cannot hold a third one."
		},
		sign: {
			name: "Sign",
			description: "A sign next to a filled cell decides its neighbour."
		},
		"quota-full": {
			name: "Full count",
			description: "A line that holds all it may of one hand takes the other hand everywhere else."
		},
		"equal-pair-capped": {
			name: "Blocked =\xA0pair",
			description: "An empty =\xA0pair next to a hand cannot hold that hand twice."
		},
		"equal-pair-quota": {
			name: "No room for an =\xA0pair",
			description: "An empty =\xA0pair needs room for the same hand twice."
		},
		"cross-pair-count": {
			name: "Counting ×\xA0pairs",
			description: "An empty ×\xA0pair holds each hand exactly once."
		},
		"last-one": {
			name: "Last one",
			description: "When a line needs one more of a hand, try every empty cell for it."
		},
		"last-pair": {
			name: "Last two",
			description: "When a line needs two more of a hand, try both in an empty =\xA0pair."
		},
		"group-count": {
			name: "Counting groups",
			description: "Some groups of empty cells need a hand at least once each. When they use up all that the line may still take, its other cells get none."
		},
		"balanced-block": {
			name: "Balanced block",
			description: "An empty =\xA0pair with an empty cell on each side holds each hand exactly twice."
		},
		"line-enumeration": {
			name: "All completions",
			description: "When a line can be completed in a few ways only, look for what they share."
		},
		"what-if-short": {
			name: "What if?",
			description: "Assume a hand in a cell and follow what it forces."
		},
		"what-if-long": {
			name: "What if? Long chain",
			description: "Assume a hand in a cell and follow what it forces, step by step."
		}
	},
	lookAtLine: (line) => `Look at ${lineName(line)}.`,
	lookAtCell: (cell) => `Look at ${cellName(cell)}.`,
	conclusion: ({ line, placements }) => {
		return `So ${placements.map(({ hand, cells }) => `${cellsIn(line, cells)} must be ${hand}`).join(", and ")}.`;
	},
	pair: ({ line, cells, hand }) => `In ${lineName(line)}, ${cellsIn(line, cells)} both hold ${hand}. A third ${hand} next to them would make three in a row.`,
	sandwich: ({ line, middle, hand }) => `In ${lineName(line)}, the empty cell in ${placesIn(line, [middle])} lies between two cells that hold ${hand}. A third ${hand} there would make three in a row.`,
	sign: ({ line, sign, cells, from, hand }) => `In ${lineName(line)}, ${A_SIGN[sign]} joins ${cellsIn(line, cells)}: ${SIGN_MEANINGS[sign]}. ${capitalised(cellsIn(line, [from]))} holds ${hand}.`,
	quotaFull: ({ line, hand, count }) => `${capitalised(lineName(line))} already holds ${hand} in ${count} cells, as many as a ${lineNoun(line)} may hold.`,
	equalPairCapped: ({ line, pair, cap, hand }) => `In ${lineName(line)}, an =\u00a0sign joins the empty cells in ${placesIn(line, pair)}: ${SIGN_MEANINGS.same}. Next to them, ${cellsIn(line, [cap])} holds ${hand}, so ${hand} in both would make three in a row.`,
	equalPairQuota: ({ line, pair, hand, count, quota }) => `In ${lineName(line)}, an =\u00a0sign joins the empty cells in ${placesIn(line, pair)}: ${SIGN_MEANINGS.same}. The ${lineNoun(line)} may hold ${hand} in ${quota} cells and already does in ${count}, so there is no room for two more.`,
	pairRest: ({ line, cell, hand }) => `${capitalised(cellsIn(line, [cell]))} takes ${hand} as well, but the chain does not need it.`,
	crossPairs: ({ line, pairs, hand }) => pairs.length === 1 ? `In ${lineName(line)}, a ×\u00a0sign joins the empty cells in ${placesIn(line, pairs[0] ?? [])}: exactly one of them is ${hand}.` : `In ${lineName(line)}, ×\u00a0signs join the empty cells ${listedApart(pairs.map((pair) => `in ${placesIn(line, pair)}`))}: each pair holds ${hand} exactly once.`,
	blocks: ({ line, blocks: groups, hand }) => {
		const spans = listed(groups.map((cells) => spanIn(line, cells)));
		return groups.length === 1 ? `In ${lineName(line)}, ${spans} are empty and an =\u00a0sign joins the middle two. Whatever those two hold, the cells beside them hold the other hand, so the four cells hold ${hand} exactly twice.` : `In ${lineName(line)}, ${spans} are empty and an =\u00a0sign joins the middle two of each group. Whatever those two hold, the cells beside them hold the other hand, so each group holds ${hand} exactly twice.`;
	},
	usedUp: ({ line, hand, count, quota }) => {
		return capitalised(`${count === 0 ? "" : count === 1 ? `With the cell that already holds ${hand}, ` : `With the ${count} cells that already hold ${hand}, `}that makes ${quota}, as many as the ${lineNoun(line)} may hold.`);
	},
	lastOne: ({ line, hand, other }) => `${capitalised(lineName(line))} needs exactly one more ${hand}; its other empty cells will be ${other}.`,
	blockedByTriple: ({ line, cell, cells, triple }) => `Not in ${placesIn(line, [cell])}: ${spanIn(line, cells)} would then be ${triple} three times in a row.`,
	blockedBySign: ({ line, cell, sign, pair }) => `Not in ${placesIn(line, [cell])}: that would break the ${SIGNS[sign]}\u00a0sign between ${placesIn(line, pair)}.`,
	lastOneNowhere: ({ line, hand }) => `That leaves no cell for the last ${hand}, so the ${lineNoun(line)} cannot be completed at all.`,
	lastPair: ({ line, pair, hand, count, quota }) => `${capitalised(lineName(line))} may hold ${hand} in ${quota} cells and ${count === 0 ? "holds none yet" : `holds it in ${count}`}, so it needs exactly two more. An =\u00a0sign joins the empty cells in ${placesIn(line, pair)}: ${SIGN_MEANINGS.same}.`,
	lastPairTrial: ({ line, hand, other, rest, flaw }) => {
		const broken = flaw.kind === "triple" ? `${spanIn(line, flaw.cells)} would hold ${flaw.hand} three times in a row` : `the ${SIGNS[flaw.sign]}\u00a0sign between ${placesIn(line, flaw.pair)} would join two ${flaw.sign === "same" ? "different" : "equal"} hands`;
		if (rest === 0) return `If both were ${hand}, ${broken}.`;
		const others = rest === 1 ? "the other empty cell" : "every other empty cell";
		return `If both were ${hand}, the ${lineNoun(line)} would have all its ${hand}: ${others} would be ${other}, and ${broken}.`;
	},
	lastPairRefuted: ({ hand }) => `The two cells hold the same hand, and it cannot be ${hand}.`,
	cappedPairs: ({ line, pairs, hand, other }) => {
		const [only] = pairs;
		if (pairs.length === 1 && only !== void 0) return `In ${lineName(line)}, the empty cells in ${placesIn(line, only.cells)} lie next to ${cellsIn(line, [only.cap])}, which holds ${other}. ${capitalised(other)} in both would make three in a row, so at least one of them is ${hand}.`;
		const places = pairs.map(({ cells, cap }) => `${placesIn(line, cells)} (next to ${placesIn(line, [cap])})`);
		return `In ${lineName(line)}, each of these pairs of empty cells lies next to a cell that holds ${other}: ${places.join(", ")}. ${capitalised(other)} in both cells of a pair would make three in a row, so each pair holds ${hand} at least once.`;
	},
	emptyTriples: ({ line, triples, hand, other }) => triples.length === 1 ? `In ${lineName(line)}, the cells in ${spanIn(line, triples[0] ?? [])} are empty. ${capitalised(other)} in all three would make three in a row, so at least one of them is ${hand}.` : `In ${lineName(line)}, ${listed(triples.map((cells) => spanIn(line, cells)))} are three empty cells in a row each. ${capitalised(other)} in all three cells of a group would make three in a row, so each group holds ${hand} at least once.`,
	groupCount: ({ line, hand, count, quota, groups }) => {
		const placed = count === 0 ? `holds no ${hand} yet` : `already holds ${hand} in ${counted(count, "cell", "cells")}`;
		const more = count === 0 ? "at least one" : "at least one more";
		const places = groups.map((cells) => cells.length === 2 ? placesIn(line, cells) : spanIn(line, cells));
		const [needed, exact] = groups.length === 1 ? [`the empty cells in ${places.join("")} hold ${more}`, "Those cells therefore hold"] : [`each of these groups holds ${more}: ${places.join(", ")}`, "Each group therefore holds"];
		return `${capitalised(lineName(line))} ${placed}, and ${needed}. That is ${quota} already, as many as a ${lineNoun(line)} may hold. ${exact} ${hand} exactly once, and no other cell of the ${lineNoun(line)} can be ${hand}.`;
	},
	lineEnumeration: ({ line, total, needs, signs, agreeing }) => {
		const missing = listed(needs.map(({ hand, count }) => `${count} more ${hand}`));
		const joined = signs.map(({ sign, pair }) => `the ${SIGNS[sign]}\u00a0sign between ${placesIn(line, pair)}`);
		const limits = joined.length === 0 ? "Without three equal hands in a row" : `With ${listedApart([...joined, "without three equal hands in a row"])}`;
		const ways = total === 1 ? "it can be completed in one way only." : `it can be completed in ${total} ways only. They agree in the marked ${agreeing === 1 ? "cell" : "cells"}.`;
		return `${capitalised(lineName(line))} needs ${missing}. ${limits}, ${ways}`;
	},
	completion: (hands) => hands.join(", "),
	assumptionTitle: "Suppose…",
	implicationTitle: (current, total) => `Then… (${current} of ${total})`,
	sameBoard: ({ line, cells, steps }) => `${capitalised(cellsIn(line, cells))} ${cells.length === 1 ? "is" : "are"} shown empty again: this step follows from ${boardBefore(cells, steps)}.`,
	sameCell: ({ line, cells, steps }) => `${capitalised(cellsIn(line, cells))} ${cells.length === 1 ? "is" : "are"} still empty for this step, which follows from ${boardBefore(cells, steps)}.`,
	contradictionTitle: "Contradiction",
	conclusionTitle: "Conclusion",
	assume: ({ cell, hand }) => `Suppose ${cellName(cell)} holds ${hand}, and follow what that forces.`,
	conflict: ({ cell, hands: [first, second] }) => `Now ${cellName(cell)} would have to be ${first} and ${second} at once.`,
	brokenTriple: ({ line, cells, hand }) => `Now ${lineName(line)} holds ${hand} three times in a row, in ${spanIn(line, cells)}.`,
	brokenQuota: ({ line, hand, count, quota }) => `Now ${lineName(line)} holds ${hand} in ${count} cells, but it may hold it in ${quota} only.`,
	brokenSign: ({ line, sign, pair }) => `Now the ${SIGNS[sign]}\u00a0sign in ${lineName(line)} joins two ${sign === "same" ? "different" : "equal"} hands, in ${placesIn(line, pair)}.`,
	refuted: ({ cell, assumed, hand }) => `${capitalised(cellName(cell))} cannot hold ${assumed}, so it must be ${hand}.`,
	searching: "Looking for a hint…",
	mistakes: (count) => count === 1 ? "1 entry is incorrect. Correct it to get a hint." : `${count} entries are incorrect. Correct them to get a hint.`,
	stuckTitle: "No hint available",
	stuck: "No technique finds the next step on this board. You can reveal the marked cell instead.",
	reveal: "Reveal the cell",
	revealed: ({ cell, hand }) => `Revealed: ${cellName(cell)} is ${hand}.`,
	failed: "The hint could not be worked out. You can keep playing and try again.",
	unsupported: "Hints are not available for this puzzle."
};
/** The letters that place the hands, in the order of the hands. */
var HAND_KEYS = [
	"R",
	"P",
	"S"
];
var help = {
	title: "How to play",
	close: "Got it",
	goal: (hands) => `Fill every cell with ${alternatives(hands)}. Every puzzle has exactly one solution, and it can be found by logic alone.`,
	rulesTitle: "Rules",
	noThree: "No more than two equal hands lie next to each other in a row or in a column.",
	noThreeExample: ({ fine, broken, hand }) => `${capitalised(lineName(fine))} is fine. ${capitalised(lineName(broken))} holds ${hand} three times in a row.`,
	balance: (hands) => `Every row and every column holds ${listed(hands)} equally often.`,
	balanceExample: ({ fine, line, hand, count, quota }) => `${capitalised(lineName(fine))} is fine. ${capitalised(lineName(line))} holds ${hand} in ${count} cells, but it may hold it in ${quota} only.`,
	signs: "An =\xA0sign joins two equal hands, a ×\xA0sign joins two different hands.",
	signsExample: "Equal hands around every =\xA0sign, different hands around every ×\xA0sign.",
	playTitle: "Playing",
	tap: (hands) => `Tap or click a cell to change it: empty, ${hands.join(", ")}, and empty again.`,
	givens: "The hands that a puzzle starts with are fixed.",
	keyboard: (hands) => {
		return `With a keyboard, move between the cells with the arrow keys and press ${hands.map((hand, index) => `${index + 1} or ${HAND_KEYS[index] ?? ""} for ${hand}`).join(", ")}, and 0 or Backspace to empty the cell. Ctrl+Z takes a move back.`;
	},
	assistTitle: "When you are stuck",
	liveFeedback: "Hands that break a rule are marked while you play.",
	check: "Check marks every entry that differs from the solution.",
	hint: "Hint explains the next step: first where to look, then why. You can apply the step, or close the hint and make the move yourself."
};
var STYLES = {
	mixed: "Mixed",
	"sign-heavy": "Mostly signs",
	classic: "Hands only"
};
function sizeName(size) {
	return `${size}\u00a0×\u00a0${size}`;
}
/** The English user interface. */
var defaultMessages = {
	boardLabel: (size) => `Puzzle board, ${size} by ${size} cells`,
	cellLabel: (cell) => {
		const parts = [
			`Row ${cell.row + 1}`,
			`column ${cell.col + 1}`,
			cell.hand ?? "empty"
		];
		if (cell.given) parts.push("given");
		if (cell.flagged) parts.push("incorrect");
		if (cell.conflict) parts.push("breaks a rule");
		const signs = cell.signs.map((sign) => `${RELATIONS[sign.relation]} ${NEIGHBOURS[sign.neighbour]}`);
		return signs.length === 0 ? parts.join(", ") : `${parts.join(", ")}; ${signs.join(", ")}`;
	},
	keyboardHelp: (hands) => {
		return `Use the arrow keys to move between cells. Press ${hands.map((hand, index) => `${index + 1} for ${hand}`).join(", ")}, or 0 to empty the cell.`;
	},
	difficulty: {
		easy: "Easy",
		medium: "Medium",
		hard: "Hard",
		expert: "Expert",
		master: "Master"
	},
	difficultyLabel: (name) => `Difficulty: ${name}`,
	newPuzzle: "New puzzle",
	controls: "Game controls",
	undo: "Undo",
	redo: "Redo",
	reset: "Reset",
	check: "Check",
	hint: "Hint",
	resetTitle: "Reset the puzzle?",
	resetMessage: "All your entries will be removed. This cannot be undone.",
	resetConfirm: "Reset",
	leaveTitle: "Leave this puzzle?",
	leaveMessage: "Your entries will be lost.",
	leaveConfirm: "New puzzle",
	cancel: "Cancel",
	checkResult: (mistakes) => mistakes === 0 ? "No mistakes so far." : `${counted(mistakes, "entry is", "entries are")} incorrect.`,
	solvedTitle: "Solved!",
	solvedDetail: ({ checks, hints }) => {
		const used = [...checks > 0 ? [counted(checks, "check", "checks")] : [], ...hints > 0 ? [counted(hints, "hint", "hints")] : []];
		return used.length === 0 ? "Without any checks or hints." : `With ${used.join(" and ")}.`;
	},
	solvedAnnouncement: "Puzzle solved.",
	hints,
	help,
	app: {
		label: "Puzzles",
		shownLabel: ({ size, style, difficulty, seed }) => `Puzzle: ${sizeName(size)}, ${STYLES[style]}, ${difficulty ?? "Any difficulty"}, seed ${seed}`,
		formTitle: "New puzzle",
		game: "Game",
		gameName: (hands) => capitalised(listed(hands)),
		size: "Size",
		sizeName,
		style: "Clues",
		styleName: STYLES,
		difficulty: "Difficulty",
		anyDifficulty: "Any",
		seed: "Seed",
		seedPlaceholder: "random",
		seedHelp: "Optional. The same seed and settings always give the same puzzle.",
		seedInvalid: "A seed is a whole number from 0 to 18446744073709551615.",
		generate: "Generate",
		generating: "Generating…",
		loading: "Loading…",
		preparing: "Preparing the puzzle…",
		infoFailed: "The puzzle generator could not be started.",
		slow: "This is taking longer than usual.",
		retry: "Try again",
		nothingOffered: "The puzzle generator offers no puzzles.",
		targetNotReached: ({ difficulty, seed, fixed }) => fixed ? `No ${difficulty.toLowerCase()} puzzle came up for seed ${seed}. Try another seed or another difficulty.` : `No ${difficulty.toLowerCase()} puzzle came up for this seed. Generate again for another seed, or choose another difficulty.`,
		unsupported: "The generator does not offer puzzles with these settings. Choose other settings.",
		invalidRequest: "The generator did not accept these settings.",
		failed: "The puzzle could not be generated. Try again.",
		summaryLabel: "This puzzle",
		summary: ({ size, style, difficulty }) => [
			sizeName(size),
			STYLES[style],
			difficulty ?? "Any difficulty"
		]
	}
};
export { defaultMessages };
