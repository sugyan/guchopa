import { cellKey, edgeKey } from "../state/geometry.js";
// src/hint/frame.ts
function unsupported(what) {
	throw new Error(`guchopa: hints do not cover ${what}`);
}
/** What the messages call a technique, and what they say about it. */
function described(technique, { hints }) {
	return Object.hasOwn(hints.technique, technique) ? hints.technique[technique] : unsupported(`the technique ${technique}`);
}
function lineOfEdge(edge) {
	return edge.dir === "right" ? { row: edge.row } : { col: edge.col };
}
/** Whether a cell belongs to a line. */
function liesIn(line, cell) {
	return "row" in line ? line.row === cell.row : line.col === cell.col;
}
/** The position of a cell in its line. */
function positionIn(line, cell) {
	return "row" in line ? cell.col : cell.row;
}
/**
* Cells or edges of a line in the order of the line. An engine gives them
* in this order already; the texts name cells from the left or from the
* top and do not rely on it.
*/
function inOrder(line, items) {
	return [...items].sort((a, b) => positionIn(line, a) - positionIn(line, b));
}
/** A list without the entries that repeat an earlier one. */
function distinct(items, key) {
	const seen = /* @__PURE__ */ new Set();
	return items.filter((item) => {
		const known = seen.has(key(item));
		seen.add(key(item));
		return !known;
	});
}
/**
* A highlight in which no list names a cell, a sign, a line, a group or a
* hand in a cell twice: two witnesses of a reason can share a sign, and
* each of them brings it along.
*/
function withoutRepeats(highlight) {
	const { lines, cells, edges, groups, targets, ghosts, ...rest } = highlight;
	return {
		...lines ? { lines: distinct(lines, (line) => JSON.stringify(line)) } : {},
		...cells ? { cells: distinct(cells, cellKey) } : {},
		...edges ? { edges: distinct(edges, edgeKey) } : {},
		...groups ? { groups: distinct(groups, (group) => group.map(cellKey).join(" ")) } : {},
		...targets ? { targets: distinct(targets, cellKey) } : {},
		...ghosts ? { ghosts: distinct(ghosts, (ghost) => JSON.stringify(ghost)) } : {},
		...rest
	};
}
/** A copy of a board with the hands of some placements on it. */
function withHands(board, actions) {
	const copy = board.map((row) => [...row]);
	for (const { cell, hand } of actions) {
		const row = copy[cell.row];
		if (row !== void 0 && cell.col in row) row[cell.col] = hand;
	}
	return copy;
}
export { described, distinct, inOrder, liesIn, lineOfEdge, positionIn, unsupported, withHands, withoutRepeats };
