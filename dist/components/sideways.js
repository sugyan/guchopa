import { elementOfCell } from "./CellView.js";
import { show } from "./view.js";
// src/components/sideways.ts
/** What is shown of the board beside the columns that the frame scrolls to, in CSS pixels. */
var MARGIN = 8;
function columnsOf(cells) {
	if (cells.length === 0) return [];
	const columns = cells.map(({ col }) => col);
	return [{
		first: Math.min(...columns),
		last: Math.max(...columns)
	}];
}
/**
* The columns that a highlight is about, best choice first: those of
* everything that it marks, and those of the cells that are about to change.
* A row that it tints goes through all columns and asks for none of them.
*/
function markedColumns({ lines = [], cells = [], edges = [], groups = [], targets = [] }) {
	const tinted = lines.flatMap((line) => "col" in line ? [{
		row: 0,
		col: line.col
	}] : []);
	const joined = edges.flatMap(({ row, col, dir }) => dir === "right" ? [{
		row,
		col
	}, {
		row,
		col: col + 1
	}] : [{
		row,
		col
	}]);
	return [...columnsOf([
		...tinted,
		...cells,
		...joined,
		...groups.flat(),
		...targets
	]), ...columnsOf(targets)];
}
/**
* How far the frame has to scroll to show some columns as a whole: to the
* right, or to the left when the way is negative. `Infinity` when it is too
* narrow for them.
*/
function wayTo(frame, { first, last }) {
	const { left: edge } = frame.getBoundingClientRect();
	const cellIn = (col) => elementOfCell(frame, {
		row: 0,
		col
	});
	const [start, end] = [cellIn(first), cellIn(last)];
	if (start === null || end === null) return 0;
	const before = cellIn(first - 1) === null ? 0 : MARGIN;
	const behind = cellIn(last + 1) === null ? 0 : MARGIN;
	const from = start.getBoundingClientRect().left - edge - before;
	const to = end.getBoundingClientRect().right - edge + behind;
	const room = frame.clientWidth;
	if (to - from > room) return 1e400;
	if (from < 0) return from;
	return Math.max(to - room, 0);
}
/** Whether the board is wider than what its frame shows of it. */
function isWider(frame) {
	return frame.scrollWidth > frame.clientWidth;
}
/**
* Scrolls the frame of a board sideways, as little as it takes, to the first
* of the choices that it can show as a whole. It leaves the page around it
* where it is, and does nothing where the whole board is in view.
*/
function showColumns(frame, choices) {
	if (!isWider(frame)) return;
	const way = choices.map((columns) => wayTo(frame, columns)).find(Number.isFinite);
	if (way !== void 0 && way !== 0) frame.scrollLeft += way;
}
/**
* Scrolls the frame of a board sideways to some cells, as `showColumns` does:
* to all of them, or else to the one that is nearest to what is in view, so
* that the frame stays where it is when it shows one of them already.
*/
function showCells(frame, cells) {
	if (!isWider(frame)) return;
	const nearest = [...new Set(cells.map(({ col }) => col))].map((col) => ({
		first: col,
		last: col
	})).sort((a, b) => Math.abs(wayTo(frame, a)) - Math.abs(wayTo(frame, b)));
	showColumns(frame, [...columnsOf(cells), ...nearest]);
}
/**
* Scrolls the page to an element as `show` does. When it is a cell, the page
* scrolls to the height of the cell, and the frame of its board does not
* scroll sideways to it.
*/
function showAtHeight(element) {
	const frame = element.closest(".guchopa-board-frame");
	const place = frame?.scrollLeft ?? 0;
	show(element);
	if (frame !== null) frame.scrollLeft = place;
}
export { markedColumns, showAtHeight, showCells, showColumns };
