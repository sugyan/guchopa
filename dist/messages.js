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
/** "2 more cells". */
function moreCells(count) {
	return `${count} more ${count === 1 ? "cell" : "cells"}`;
}
/** Cells anywhere on the board: "row 1, column 2 and row 3, column 4". */
function cellsAnywhere(cells) {
	const places = listedApart(cells.map(place));
	return `the ${cells.length === 1 ? "cell" : "cells"} in ${places}`;
}
/** A cell by its row and column alone, for a sentence that names several. */
function place({ row, col }) {
	return `row ${row + 1}, column ${col + 1}`;
}
/** What a neighbour across a sign would have to be, without the end of the sentence. */
function across({ side, relation, hand }) {
	const neighbour = NEIGHBOURS[side];
	switch (relation) {
		case "same": return `${neighbour} would be ${hand} as well (=\u00a0sign)`;
		case "beats": return `${neighbour} would have to beat it and be ${hand}`;
		case "loses": return `${neighbour} would have to lose to it and be ${hand}`;
	}
}
/** The same as a clause in a list of them, which names the cell by its row and column. */
function followed({ cell, relation, before, hand }) {
	switch (relation) {
		case "same": return `${place(cell)} would be ${hand} as well (=\u00a0sign),`;
		case "beats": return `${place(cell)} would be ${hand}, to beat ${before},`;
		case "loses": return `${place(cell)} would be ${hand}, to lose to ${before},`;
	}
}
/**
* Why a cell cannot hold a hand, as a clause that begins in lower case. The
* cell is the one that the sentence is about, or, `along` the signs, the one
* that they have led to: then the names have to do without it. `it` tells
* whether the word can only mean the hand, and not a cell.
*/
function barred(bar, along, it = !along) {
	const beside = ({ cell, side }) => along ? place(cell) : NEIGHBOURS[side];
	switch (bar.kind) {
		case "noted": return `${it ? "it" : bar.hand} has been struck out there before`;
		case "quota": return `${lineName(bar.line)} already holds ${bar.hand} in ${counted(bar.count, "cell", "cells")}, as many as a ${lineNoun(bar.line)} may hold`;
		case "triple": return `with ${cellsIn(bar.line, bar.cells)} of ${lineName(bar.line)} that would be ${bar.hand} three times in a row`;
		case "differ": return `${beside(bar.neighbour)} holds ${bar.hand}, and the ${SIGNS.differ}\u00a0sign between them wants different hands`;
		case "pair-quota": return `${beside(bar.neighbour)} would be ${bar.hand} as well (=\u00a0sign), and ${lineName(bar.line)} has room for only one more ${bar.hand}`;
		case "pair-capped": return `${beside(bar.neighbour)} would be ${bar.hand} as well (=\u00a0sign), and with ${cellsIn(bar.line, [bar.cap])} of ${lineName(bar.line)} that would be three in a row`;
	}
}
/**
* What a frame rules out: "Not rock", "Not in column 3" or "The cell in
* column 3 cannot be rock". The last one names the cell and not the column,
* which can hold the hand all the same, and often does: that is why it is out.
*/
function ruledOutTitle({ about, cells, hand }) {
	switch (about.kind) {
		case "cell": return `Not ${hand}`;
		case "place": return `Not in ${placesIn(about.line, cells)}`;
		case "both": return `${capitalised(cellsIn(about.line, cells))} cannot be ${hand}`;
	}
}
/** Leads from what is ruled out to what would follow without that: the hand is tried in the cell. */
function supposed({ about, hand }) {
	return about.kind === "place" ? `if that cell were ${hand}` : "if it were";
}
/** Neighbouring cells of a line: "row 2", "rows 2 and 3" or "rows 2 to 5". */
function groupPlaces(line, cells) {
	return cells.length < 3 ? placesIn(line, cells) : spanIn(line, cells);
}
/**
* The hands of each way in the order of its cells: "rock-paper-scissors in
* rows 3 to 5" or "paper or scissors in row 2".
*/
function wayNames({ line, cells, ways }) {
	return `${alternatives(ways.map((hands) => hands.join("-")))} in ${groupPlaces(line, cells)}`;
}
function wayName({ hands, ...group }) {
	return wayNames({
		...group,
		ways: [hands]
	});
}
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
		"last-hand": {
			name: "Last hand",
			description: "When two hands are ruled out in a cell, it takes the third one."
		},
		"last-place": {
			name: "Last places",
			description: "When a line has only as many cells left for a hand as it needs, they all take it."
		},
		"linked-last-hand": {
			name: "Last hand through a sign",
			description: "A hand can be ruled out in a cell because its neighbour behind a sign could not answer it."
		},
		"linked-last-place": {
			name: "Last places through a sign",
			description: "A cell is no place for a hand when its neighbour behind a sign could not answer it."
		},
		"chained-last-hand": {
			name: "Last hand along a chain of signs",
			description: "A hand can be ruled out in a cell by what it forces along several signs."
		},
		"chained-last-place": {
			name: "Last places along a chain of signs",
			description: "A cell is no place for a hand when that goes wrong further along the signs."
		},
		"line-count": {
			name: "Counting ways",
			description: "Signs join empty cells into groups. Count what every group brings of one hand, and see which ways to fill it do not add up."
		},
		"hand-fit": {
			name: "Fitting one hand",
			description: "When one hand fits into a line in a few ways only, look for what they share."
		},
		"line-fit": {
			name: "Fitting a whole line",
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
	threeHands: {
		lookForHands: (cell) => `Look at ${cellName(cell)}. Which hands can it still take?`,
		lookForPlaces: ({ line, hand, need }) => `${capitalised(lineName(line))} needs ${hand} in ${moreCells(need)}. Where can ${need === 1 ? "it" : "they"} go?`,
		lookAndCount: ({ line, hand }) => `Look at ${lineName(line)} and count its ${hand}.`,
		winSign: ({ line, cells, from, hand, other, wins }) => {
			const [first, second] = cells;
			const to = first.row === from.row && first.col === from.col ? second : first;
			const winner = placesIn(line, [wins ? from : to]);
			const beats = wins ? `${hand} beats ${other}` : `${other} beats ${hand}`;
			return `In ${lineName(line)}, the sign between ${placesIn(line, cells)} is open towards ${winner}: that cell wins. ${capitalised(cellsIn(line, [from]))} holds ${hand}, and ${beats}.`;
		},
		excluded: (parts) => {
			const { about, bar } = parts;
			const [link] = parts.links;
			const title = ruledOutTitle(parts);
			if (link !== void 0) return `${title}: ${supposed(parts)}, ${across(link)}. But ${barred(bar, true)}.`;
			return `${title}: ${bar.kind === "pair-quota" || bar.kind === "pair-capped" ? `${supposed(parts)}, ` : ""}${barred(bar, false, about.kind !== "both")}.`;
		},
		excludedAlong: (parts) => {
			const supposition = parts.about.kind === "both" ? "Suppose it were" : `Suppose it were ${parts.hand} there`;
			return [
				`${ruledOutTitle(parts)}. ${supposition}, and follow the signs:`,
				parts.links.map(followed),
				`but ${barred(parts.bar, true)}.`
			];
		},
		excludedToo: ({ line, items }) => {
			return `That also rules out ${listedApart(items.map(({ cell, hand }) => `${hand} for ${cellsIn(line, [cell])}`))}.`;
		},
		handsOf: (cell) => `What is left for ${cellName(cell)}?`,
		handLeft: ({ out }) => `${capitalised(listed(out))} are out, and one hand is left.`,
		mustBe: ({ cell, hand }) => `So ${cellName(cell)} must be ${hand}.`,
		cannotBe: ({ cell, hand }) => `So ${cellName(cell)} cannot be ${hand}.`,
		needs: ({ line, hand, count, need }) => count === 0 ? `${capitalised(lineName(line))} holds no ${hand} yet and needs it in ${counted(need, "cell", "cells")}.` : `${capitalised(lineName(line))} holds ${hand} in ${counted(count, "cell", "cells")} and needs it in ${need} more.`,
		placesLeft: ({ line, cells, hand }) => cells.length === 1 ? `Only ${cellsIn(line, cells)} is left for ${hand}.` : `Only ${cellsIn(line, cells)} are left for ${hand}, as many as the ${lineNoun(line)} needs.`,
		placesRest: ({ line, cells, hand }) => `${capitalised(cellsIn(line, cells))} ${cells.length === 1 ? "takes" : "take"} ${hand} as well, but the chain does not need ${cells.length === 1 ? "it" : "them"}.`,
		groups: ({ line, hand, groups, singles }) => {
			return [
				`Signs join the empty cells ${listedApart(groups.map((cells) => `in ${groupPlaces(line, cells)}`))}: there, one hand decides the others${groups.length === 1 ? "" : " of its group"}.`,
				...singles ? ["An empty cell without such a sign is a group of its own."] : [],
				"Every group can be filled in three ways, one for each hand of its first cell.",
				`The number behind a way counts its ${hand}.`
			].join(" ");
		},
		waysOut: "Some of these ways are out from the start:",
		wayOut: (way) => `So it is not ${wayName(way)}.`,
		handsOut: (line) => `Some hands are out in ${lineName(line)} already:`,
		countLead: ({ line, hand, need }) => `${capitalised(lineName(line))} needs ${hand} in exactly ${moreCells(need)}. The framed ways do not add up to that:`,
		miscounted: ({ count, rest, excess, alone, hand, ...group }) => {
			const brings = `${capitalised(wayNames(group))} brings ${count === 0 ? "no" : count} ${hand}`;
			if (excess && rest === 0) return `${brings}. That alone is too many.`;
			if (alone) return `${brings}, and no other cell is empty. That is too few.`;
			if (rest === 0) return `${brings}, and the other empty cells cannot bring any. That is too few.`;
			return `${brings}, and the other empty cells ${excess ? "at least" : "at most"} ${rest}. That makes ${count + rest}, ${excess ? "too many" : "too few"}.`;
		},
		fits: ({ line, hand, need, total, grouped, out }) => {
			const alone = out ? `Without the cells where ${hand} is out already and without three in a row` : "Without three in a row";
			const limits = grouped ? "Without three in a row, and with the ways that are left to its groups" : alone;
			return `${capitalised(lineName(line))} needs ${hand} in ${moreCells(need)}. ${limits}, ` + (total === 1 ? "there is only one way to place them:" : `there are only ${total} ways:`);
		},
		fit: ({ line, cells, hand }) => `${hand} in ${placesIn(line, cells)}`,
		neverThere: ({ line, cells, hand, total }) => {
			const places = alternatives(cells.map((cell) => placesIn(line, [cell])));
			return total === 1 ? `It has no ${hand} in ${places}.` : `None of them has ${hand} in ${places}.`;
		},
		alwaysThere: ({ line, cells, hand, total }) => `${total === 1 ? "It has" : "All of them have"} ${hand} in ${placesIn(line, cells)}.`,
		unfitting: ({ total, ...group }) => `${total === 1 ? "It does not go" : "None of them goes"} with ${wayNames(group)}.`,
		wayLeft: (way) => way.cells.length === 1 ? `Only ${way.hands.join("")} is left for ${cellsIn(way.line, way.cells)}.` : `Only one way is left in ${groupPlaces(way.line, way.cells)}: ${way.hands.join("-")}.`,
		groupName: ({ line, cells }) => {
			const [first = 0, last = first] = [numbersIn(line, cells)[0], numbersIn(line, cells).at(-1)];
			const noun = capitalised("row" in line ? "column" : "row");
			return first === last ? `${noun} ${first}` : `${noun}s ${first}–${last}`;
		},
		way: ({ hands, hand, count, status }) => {
			const state = {
				possible: "possible",
				out: "out from the start",
				refuted: "ruled out"
			}[status];
			return `${hands.join(", ")}: ${count} ${hand}, ${state}`;
		},
		lineFit: ({ line, total, needs, signs, out, agreeing, losing }) => {
			const missing = listed(needs.map(({ hand, count }) => `${count} more ${hand}`));
			const limits = [
				...signs ? ["with the marked signs"] : [],
				...out ? ["without the hands that are crossed out"] : [],
				"without three equal hands in a row"
			];
			const remarks = [...agreeing.length > 0 ? [`They agree on ${cellsIn(line, agreeing)}.`] : [], ...losing > 0 ? ["A hand that none of them has in a cell is out there."] : []];
			return [
				`${capitalised(lineName(line))} needs ${missing}.`,
				`${capitalised(listed(limits))}, it can be completed in ${total === 1 ? "one way" : `${total} ways`} only.`,
				...total === 1 ? [] : remarks
			].join(" ");
		},
		conclusion: ({ line, placements, eliminations }) => {
			return `So ${listedApart([...placements.map(({ hand, cells }) => `${cellsIn(line, cells)} must be ${hand}`), ...eliminations.map(({ hand, cells }) => `${cellsIn(line, cells)} cannot be ${hand}`)])}.`;
		},
		shownEmpty: ({ cells, steps }) => `${capitalised(cellsAnywhere(cells))} ${cells.length === 1 ? "is" : "are"} shown empty again: this step follows from ${boardBefore(cells, steps)}.`,
		stillEmpty: ({ cells, steps }) => `${capitalised(cellsAnywhere(cells))} ${cells.length === 1 ? "is" : "are"} still empty for this step, which follows from ${boardBefore(cells, steps)}.`,
		brokenWinSign: ({ line, pair, winner, hands: [first, second] }) => `Now the sign between ${placesIn(line, pair)} of ${lineName(line)} is broken: it is open towards ${placesIn(line, [winner])}, but ${first} does not beat ${second}.`,
		noHandLead: (cell) => `Now look at ${cellName(cell)}: no hand is left for it.`,
		noHand: () => "That rules out all three hands, so the cell cannot be filled at all.",
		noPlace: ({ line, hand, need, free }) => free === 0 ? `That leaves no cell for ${hand}, so the ${lineNoun(line)} cannot be completed at all.` : `That leaves only ${counted(free, "cell", "cells")} for ${hand}, but the ${lineNoun(line)} needs it in ${need}. It cannot be completed at all.`
	},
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
	mark: "?",
	close: "Got it",
	goal: (hands) => `Fill every cell with ${alternatives(hands)}. Every puzzle has exactly one solution, and it can be found by logic alone.`,
	rulesTitle: "Rules",
	noThree: "No more than two equal hands lie next to each other in a row or in a column.",
	noThreeExample: ({ fine, broken, hand }) => `${capitalised(lineName(fine))} is fine. ${capitalised(lineName(broken))} holds ${hand} three times in a row.`,
	balance: (hands) => `Every row and every column holds ${listed(hands)} equally often.`,
	balanceExample: ({ fine, line, hand, count, quota }) => `${capitalised(lineName(fine))} is fine. ${capitalised(lineName(line))} holds ${hand} in ${count} cells, but it may hold it in ${quota} only.`,
	signs: "An =\xA0sign joins two equal hands, a ×\xA0sign joins two different hands.",
	winSigns: (wins) => `An =\u00a0sign joins two equal hands. Every other sign is open towards the hand that wins: ${listed(wins.map(({ winner, loser }) => `${winner} beats ${loser}`))}.`,
	winSignsExample: (signs) => `The open side is at the winner: ${listed(signs.map(({ line, winner }) => `${winner} in ${lineName(line)}`))}.`,
	signsExample: "Equal hands around every =\xA0sign, different hands around every ×\xA0sign.",
	playTitle: "Playing",
	tap: (hands) => `Tap or click a cell to change it: empty, ${hands.join(", ")}, and empty again.`,
	select: "Tap or click a cell to select it, then press a hand under the board to put it there. Press the same hand again to take it back.",
	notes: (hands) => {
		const places = [
			"on the left",
			"in the middle",
			"on the right"
		];
		return `Turn Notes on to write down which hands an empty cell can still take. They are drawn small, each in its own place: ${listed(hands.map((hand, index) => `${hand} ${places[index] ?? ""}`))}.`;
	},
	autoCandidates: "Turn Auto candidates on to see in every empty cell the hands that it can still take. A hand is left out when the row or the column cannot hold any more of it, or when it would be the third one in a row. What follows from a sign is for you to find: with Notes on, you can strike out more.",
	givens: "The hands that a puzzle starts with are fixed.",
	keyboard: (hands) => {
		return `With a keyboard, move between the cells with the arrow keys and press ${hands.map((hand, index) => `${index + 1} or ${HAND_KEYS[index] ?? ""} for ${hand}`).join(", ")}, and 0 or Backspace to empty the cell. Ctrl+Z takes a move back.`;
	},
	notesKeyboard: "N turns Notes on and off, and while they are on the same keys write notes.",
	assistTitle: "When you are stuck",
	liveFeedback: "Hands that break a rule are marked while you play.",
	check: "Check marks every entry that differs from the solution.",
	hint: "Hint explains the next step: first where to look, then why. You can apply the step, or close the hint and make the move yourself.",
	hintNotes: "A step can also rule a hand out of a cell. Applying it writes the hands that are left as a note into the cell."
};
var STYLES = {
	mixed: "Mixed",
	"sign-heavy": "Mostly signs",
	classic: "Hands only"
};
function sizeName(size) {
	return `${size}\u00a0×\u00a0${size}`;
}
/** What a puzzle was asked for. Only the three-hand game is named, as in a link to a puzzle. */
var settingNames = ({ hands, size, style, difficulty }) => [
	...hands === 3 ? ["Three hands"] : [],
	sizeName(size),
	STYLES[style],
	difficulty ?? "Any difficulty"
];
/** The English user interface. */
var defaultMessages = {
	boardLabel: (size) => `Puzzle board, ${size} by ${size} cells`,
	cellLabel: (cell) => {
		const parts = [
			`Row ${cell.row + 1}`,
			`column ${cell.col + 1}`,
			cell.hand ?? "empty"
		];
		if (cell.candidates.length > 0) {
			const noun = cell.candidates.length === 1 ? "candidate" : "candidates";
			parts.push(`${noun} ${listed(cell.candidates)}`);
		}
		if (cell.given) parts.push("given");
		if (cell.flagged) parts.push("incorrect");
		if (cell.conflict) parts.push("breaks a rule");
		const signs = cell.signs.map((sign) => `${RELATIONS[sign.relation]} ${NEIGHBOURS[sign.neighbour]}`);
		return signs.length === 0 ? parts.join(", ") : `${parts.join(", ")}; ${signs.join(", ")}`;
	},
	keyboardHelp: (hands) => {
		return `Use the arrow keys to move between cells. Press ${hands.map((hand, index) => `${index + 1} for ${hand}`).join(", ")}, or 0 to empty the cell.`;
	},
	sentenceGap: " ",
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
	resetMessageWithNotes: "All your entries and notes will be removed. This cannot be undone.",
	resetConfirm: "Reset",
	leaveTitle: "Leave this puzzle?",
	leaveMessage: "Your entries will be lost.",
	leaveMessageWithNotes: "Your entries and notes will be lost.",
	leaveConfirm: "New puzzle",
	cancel: "Cancel",
	checkResult: (mistakes) => mistakes === 0 ? "No mistakes so far." : `${counted(mistakes, "entry is", "entries are")} incorrect.`,
	solvedTitle: "Solved!",
	solvedDetail: ({ checks, hints }) => {
		const used = [...checks > 0 ? [counted(checks, "check", "checks")] : [], ...hints > 0 ? [counted(hints, "hint", "hints")] : []];
		return used.length === 0 ? "Without any checks or hints." : `With ${used.join(" and ")}.`;
	},
	solvedAnnouncement: "Puzzle solved.",
	palette: {
		label: "Fill the selected cell",
		hand: (hand) => capitalised(hand),
		noteHand: (hand) => `Note ${hand}`,
		erase: "Erase",
		notes: "Notes",
		autoCandidates: "Auto candidates",
		notesSwitched: (on) => on ? "Notes are on: hands are written small." : "Notes are off: a hand fills the cell.",
		refused: ({ reason, hand }) => {
			switch (reason) {
				case "solved": return "The puzzle is solved.";
				case "nothing-selected": return "Select a cell first.";
				case "given": return "This hand is given and cannot be changed.";
				case "filled": return "Only an empty cell can have a note.";
				case "nothing-to-erase": return "There is nothing to erase in this cell.";
				case "ruled-out": return `The filled cells rule out ${hand ?? "this hand"} here.`;
				case "last-candidate": return `${capitalised(hand ?? "this hand")} is the only candidate left here.`;
			}
		},
		keyboardHelp: "Press N to turn notes on or off. While they are on, the same keys write notes."
	},
	hints,
	help,
	app: {
		label: "Puzzles",
		shownLabel: ({ seed, ...settings }) => `Puzzle: ${[...settingNames(settings), `seed ${seed}`].join(", ")}`,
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
		summary: settingNames,
		summarySeed: (seed) => `Seed ${seed}`,
		summarySeparator: "·"
	}
};
export { defaultMessages };
