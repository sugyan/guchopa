// src/state/geometry.ts
/** The hand in `cell`, or `null` when the cell is empty or outside the grid. */
function handAt(grid, cell) {
	return grid[cell.row]?.[cell.col] ?? null;
}
/** Whether two cells are the same cell. */
function sameCell(a, b) {
	return a.row === b.row && a.col === b.col;
}
/** A string that identifies a cell, for sets and maps. */
function cellKey(cell) {
	return `${cell.row},${cell.col}`;
}
/** A string that identifies an edge, for sets and maps. */
function edgeKey(edge) {
	return `${edge.row},${edge.col},${edge.dir}`;
}
/** The two cells an edge joins: its first end, then its right or lower neighbour. */
function edgeEnds(edge) {
	return [{
		row: edge.row,
		col: edge.col
	}, edge.dir === "right" ? {
		row: edge.row,
		col: edge.col + 1
	} : {
		row: edge.row + 1,
		col: edge.col
	}];
}
/** The lines of a board of the given size: its rows from top to bottom, then its columns from left to right. */
function allLines(size) {
	const lines = [];
	for (let row = 0; row < size; row++) lines.push({ row });
	for (let col = 0; col < size; col++) lines.push({ col });
	return lines;
}
/** The cell at position `pos` of a line, counted from the left or from the top. */
function lineCell(line, pos) {
	return "row" in line ? {
		row: line.row,
		col: pos
	} : {
		row: pos,
		col: line.col
	};
}
/** The cells of a line of a board of the given size, from left to right or from top to bottom. */
function lineCells(line, size) {
	return Array.from({ length: size }, (_, pos) => lineCell(line, pos));
}
/**
* The edges of a board of the given size: the edges that point right in
* row-major order, then the edges that point down in row-major order.
*/
function allEdges(size) {
	const edges = [];
	for (let row = 0; row < size; row++) for (let col = 0; col + 1 < size; col++) edges.push({
		row,
		col,
		dir: "right"
	});
	for (let row = 0; row + 1 < size; row++) for (let col = 0; col < size; col++) edges.push({
		row,
		col,
		dir: "down"
	});
	return edges;
}
export { allEdges, allLines, cellKey, edgeEnds, edgeKey, handAt, lineCell, lineCells, sameCell };
