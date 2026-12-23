import { quota, violationMarks, violations } from "../state/rules.js";
// src/help/rules.ts
var HANDS = {
	".": null,
	R: 0,
	P: 1,
	S: 2
};
/** A square board from rows of the letters `.`, `R`, `P` and `S`, with signs on some edges. */
function draw(rules, rows, signs = {}) {
	const size = rows.length;
	const cells = rows.map((row) => Array.from(row, (letter) => HANDS[letter] ?? null));
	const empty = (height, width) => Array.from({ length: height }, () => Array.from({ length: width }, () => null));
	const right = empty(size, size - 1);
	const down = empty(size - 1, size);
	for (const [row, col, sign] of signs.right ?? []) (right[row] ?? [])[col] = sign;
	for (const [row, col, sign] of signs.down ?? []) (down[row] ?? [])[col] = sign;
	const puzzle = {
		rules,
		size,
		givens: empty(size, size),
		signs: {
			right,
			down
		}
	};
	return {
		puzzle,
		cells,
		marks: violationMarks(violations(puzzle, cells), cells)
	};
}
/**
* The rules of the two-hand game. In the first two pictures the first row
* keeps the rule and the third one breaks it. On a board this small, three
* equal hands in a row are also one too many for the row.
*/
function twoHandRules(rules, symbols, messages) {
	const { help } = messages;
	const name = (hand) => symbols.hands[hand].label;
	const fine = { row: 0 };
	const broken = { row: 2 };
	const noThree = draw(rules, [
		"RRPP",
		"....",
		"PPPR",
		"...."
	]);
	const balance = draw(rules, [
		"RPRP",
		"....",
		"RPRR",
		"...."
	]);
	const signs = draw(rules, [
		"RR..",
		"..PR",
		"R.R.",
		"P.R."
	], {
		right: [[
			0,
			0,
			"same"
		], [
			1,
			2,
			"differ"
		]],
		down: [[
			2,
			0,
			"differ"
		], [
			2,
			2,
			"same"
		]]
	});
	return [
		{
			id: "no-three",
			text: help.noThree,
			picture: {
				...noThree,
				caption: help.noThreeExample({
					fine,
					broken,
					hand: name(1)
				})
			}
		},
		{
			id: "balance",
			text: help.balance([name(0), name(1)]),
			picture: {
				...balance,
				caption: help.balanceExample({
					fine,
					line: broken,
					hand: name(0),
					count: 3,
					quota: quota(rules, balance.puzzle.size)
				})
			}
		},
		{
			id: "signs",
			text: help.signs,
			picture: {
				...signs,
				caption: help.signsExample
			}
		}
	];
}
/**
* The rules of a game as texts with pictures, or `null` for a game that has
* no description yet: only the two-hand game has one.
*/
function helpRules(rules, symbols, messages) {
	switch (rules.hands) {
		case 2: return twoHandRules(rules, symbols, messages);
		case 3: return null;
	}
}
export { helpRules };
