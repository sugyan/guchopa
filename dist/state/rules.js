import { allEdges, allLines, cellKey, edgeEnds, edgeKey, handAt, lineCells } from "./geometry.js";
// src/state/rules.ts
var HANDS = [
	0,
	1,
	2
];
/** The hands in play under the given rules, in ascending order. */
function handsInPlay(rules) {
	return HANDS.filter((hand) => hand < rules.hands);
}
/** How often every hand in play occurs in each row and column of a board of the given size. */
function quota(rules, size) {
	return size / rules.hands;
}
/** Whether `winner` beats `loser`: paper beats rock, scissors beat paper, rock beats scissors. */
function beats(winner, loser) {
	return (winner - loser + 3) % 3 === 1;
}
/**
* Whether a sign is satisfied when its first cell holds `first` and its
* second cell holds `second`. The win signs exist only in the three-hand
* game; with two hands in play nothing satisfies them.
*/
function signAllows(sign, first, second, rules) {
	switch (sign) {
		case "same": return first === second;
		case "differ": return first !== second;
		case "first-wins": return rules.hands === 3 && beats(first, second);
		case "second-wins": return rules.hands === 3 && beats(second, first);
	}
}
/** The sign on an edge of the puzzle, or `null` when the edge carries none. */
function signAt(puzzle, edge) {
	return (edge.dir === "right" ? puzzle.signs.right : puzzle.signs.down)[edge.row]?.[edge.col] ?? null;
}
/**
* Lists the definite rule breaks among the filled cells of a board. Empty
* cells never break a rule, so an empty list means that nothing is wrong so
* far; on a full board it means that every rule holds.
*
* The list has the same fixed order as the engine's rule checker:
*
* 1. every triple, by line (rows from the top, then columns from the left)
*    and then by start position; a run of four equal hands holds two triples;
* 2. every exceeded quota, by line in the same order and then by hand; a hand
*    that is not in play has a quota of zero;
* 3. every broken sign: edges that point right in row-major order, then edges
*    that point down in row-major order.
*/
function violations(puzzle, cells) {
	const { rules, size } = puzzle;
	const lines = allLines(size);
	const found = [];
	for (const line of lines) {
		const hands = lineCells(line, size).map((cell) => handAt(cells, cell));
		for (let start = 0; start + 2 < size; start++) {
			const hand = hands[start] ?? null;
			if (hand !== null && hands[start + 1] === hand && hands[start + 2] === hand) found.push({
				kind: "triple",
				line,
				start,
				hand
			});
		}
	}
	for (const line of lines) {
		const hands = lineCells(line, size).map((cell) => handAt(cells, cell));
		for (const hand of HANDS) {
			const count = hands.filter((other) => other === hand).length;
			if (count > (hand < rules.hands ? quota(rules, size) : 0)) found.push({
				kind: "quota",
				line,
				hand,
				count
			});
		}
	}
	for (const edge of allEdges(size)) {
		const sign = signAt(puzzle, edge);
		if (sign === null) continue;
		const [first, second] = edgeEnds(edge).map((cell) => handAt(cells, cell));
		if (first == null || second == null) continue;
		if (!signAllows(sign, first, second, rules)) found.push({
			kind: "sign",
			edge
		});
	}
	return found;
}
/**
* Maps violations to the cells and edges to mark: the three cells of a
* triple, every cell of a line that holds the hand exceeding its quota, and a
* broken sign together with its two cells. `cells` is the board the
* violations were found on.
*/
function violationMarks(found, cells) {
	const size = cells.length;
	const markedCells = /* @__PURE__ */ new Map();
	const markedEdges = /* @__PURE__ */ new Map();
	const mark = (cell) => markedCells.set(cellKey(cell), cell);
	for (const violation of found) switch (violation.kind) {
		case "triple":
			lineCells(violation.line, size).slice(violation.start, violation.start + 3).forEach(mark);
			break;
		case "quota":
			lineCells(violation.line, size).filter((cell) => handAt(cells, cell) === violation.hand).forEach(mark);
			break;
		case "sign":
			markedEdges.set(edgeKey(violation.edge), violation.edge);
			edgeEnds(violation.edge).forEach(mark);
	}
	return {
		cells: [...markedCells.values()].sort((a, b) => a.row - b.row || a.col - b.col),
		edges: allEdges(size).filter((edge) => markedEdges.has(edgeKey(edge)))
	};
}
export { handsInPlay, quota, signAllows, signAt, violationMarks, violations };
