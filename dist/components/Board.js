import { useImperativeHandle, useLayoutEffect, useMemo, useRef } from "react";
import { defaultMessages } from "../messages.js";
import { allEdges, cellKey, edgeKey, handAt, lineCells } from "../state/geometry.js";
import { allHands, handsOf, maskOf } from "../state/notes.js";
import { signAt } from "../state/rules.js";
import { handSymbols } from "../symbols/hands.js";
import { CellView, cellOfElement, elementOfCell } from "./CellView.js";
import { Root, classNames, customProperties } from "./root.js";
import { markedColumns, showCells, showColumns } from "./sideways.js";
import { SignView } from "./SignView.js";
import { tapHandlers } from "./tap.js";
import { jsx, jsxs } from "react/jsx-runtime";
// src/components/Board.tsx
function relation(sign, isFirst) {
	if (sign === "same" || sign === "differ") return sign;
	return sign === "first-wins" === isFirst ? "wins" : "loses";
}
/** The signs around a cell, from its own point of view: left, right, above, below. */
function signsOf(puzzle, { row, col }) {
	return [
		[
			"left",
			{
				row,
				col: col - 1,
				dir: "right"
			},
			false
		],
		[
			"right",
			{
				row,
				col,
				dir: "right"
			},
			true
		],
		[
			"above",
			{
				row: row - 1,
				col,
				dir: "down"
			},
			false
		],
		[
			"below",
			{
				row,
				col,
				dir: "down"
			},
			true
		]
	].flatMap(([neighbour, edge, isFirst]) => {
		const sign = signAt(puzzle, edge);
		return sign === null ? [] : [{
			relation: relation(sign, isFirst),
			neighbour
		}];
	});
}
/** The mask that holds some hands. */
function masksOf(hands) {
	return hands.reduce((mask, hand) => mask | maskOf(hand), 0);
}
function keysOf(cells) {
	return new Set(cells?.map(cellKey));
}
/**
* The smallest rectangle of cells that holds each group. A group without a
* cell has none, and groups with the same rectangle share one.
*/
function outlinesOf(groups) {
	const outlines = /* @__PURE__ */ new Map();
	for (const cells of groups ?? []) {
		if (cells.length === 0) continue;
		const row = Math.min(...cells.map((cell) => cell.row));
		const col = Math.min(...cells.map((cell) => cell.col));
		const rows = Math.max(...cells.map((cell) => cell.row)) - row + 1;
		const cols = Math.max(...cells.map((cell) => cell.col)) - col + 1;
		const key = `${row} ${col} ${rows} ${cols}`;
		outlines.set(key, {
			key,
			row,
			col,
			rows,
			cols
		});
	}
	return [...outlines.values()];
}
/**
* The board of a puzzle: an accessible grid of cells with the signs drawn on
* the borders between them. The board only displays what it is given and
* reports taps and focus; `Player` adds the game around it. With
* `interactive={false}` it is a picture of a board and reports nothing.
*
* The cells grow with the width the board is given, up to
* `--guchopa-cell-max`. Where not even cells of `--guchopa-cell-min` fit, the
* board scrolls sideways in its frame.
*/
function Board({ puzzle, cells = puzzle.givens, notes, selected = null, flagged, marks, highlight, solved = false, celebrate = true, interactive = true, label, symbols = handSymbols, messages = defaultMessages, theme, className, describedBy, onCellTap, onCellFocus, ref }) {
	const { size } = puzzle;
	const frame = useRef(null);
	const grid = useRef(null);
	useImperativeHandle(ref, () => ({ focusCell(cell, options) {
		if (grid.current !== null) elementOfCell(grid.current, cell)?.focus(options);
	} }), []);
	useLayoutEffect(() => {
		if (highlight === void 0 || frame.current === null) return;
		showColumns(frame.current, markedColumns(highlight));
	}, [highlight]);
	const seen = useRef(null);
	useLayoutEffect(() => {
		const edited = seen.current !== null && seen.current !== cells;
		seen.current = cells;
		if (edited || flagged === void 0 || frame.current === null) return;
		showCells(frame.current, flagged);
	}, [cells, flagged]);
	const signs = useMemo(() => allEdges(size).flatMap((edge) => {
		const sign = signAt(puzzle, edge);
		return sign === null ? [] : [{
			edge,
			sign,
			key: edgeKey(edge)
		}];
	}), [puzzle, size]);
	const signsByCell = useMemo(() => Array.from({ length: size }, (_, row) => Array.from({ length: size }, (_, col) => signsOf(puzzle, {
		row,
		col
	}))), [puzzle, size]);
	const flaggedCells = keysOf(flagged);
	const conflictCells = keysOf(marks?.cells);
	const brokenEdges = new Set(marks?.edges.map(edgeKey));
	const lineCellKeys = keysOf(highlight?.lines?.flatMap((line) => lineCells(line, size)));
	const ordinals = /* @__PURE__ */ new Map();
	for (const line of highlight?.lines ?? []) lineCells(line, size).forEach((cell, position) => {
		const key = cellKey(cell);
		const counted = handAt(cells, cell) === null && !ordinals.has(key);
		ordinals.set(key, counted ? position + 1 : null);
	});
	const emphasised = keysOf(highlight?.cells);
	const targets = keysOf(highlight?.targets);
	const highlightedEdges = new Set(highlight?.edges?.map(edgeKey));
	const outlines = outlinesOf(highlight?.groups);
	const ghosts = /* @__PURE__ */ new Map();
	/** The hands to cross out in every cell, as masks. */
	const struck = /* @__PURE__ */ new Map();
	const strike = (cell, mask) => {
		struck.set(cellKey(cell), (struck.get(cellKey(cell)) ?? 0) | mask);
	};
	for (const { kind, cell, hand } of highlight?.ghosts ?? []) if (kind === "place") ghosts.set(cellKey(cell), hand);
	else strike(cell, maskOf(hand));
	const candidates = /* @__PURE__ */ new Map();
	for (const { cell, hands, struck: out = [] } of highlight?.candidates ?? []) {
		candidates.set(cellKey(cell), masksOf(hands));
		strike(cell, masksOf(out));
	}
	const assumedKey = highlight?.assumed && cellKey(highlight.assumed);
	/** What an empty cell with the given note draws small: the hands, those crossed out, and a ghost. */
	const contentOf = (key, note) => {
		const out = struck.get(key) ?? 0;
		const shown = candidates.get(key);
		if (shown !== void 0) return {
			note: shown,
			struck: out,
			ghost: null
		};
		return {
			note: note === 0 && out !== 0 ? allHands(puzzle.rules) : note,
			struck: out,
			ghost: ghosts.get(key) ?? null
		};
	};
	const highlightOf = (key) => {
		if (targets.has(key)) return "target";
		if (emphasised.has(key)) return "cell";
		return lineCellKeys.has(key) ? "line" : null;
	};
	const taps = tapHandlers((event) => event.target.closest(".guchopa-cell"), (element) => {
		const cell = cellOfElement(element);
		if (cell !== null) onCellTap?.(cell);
	});
	const handleFocus = (event) => {
		const cell = cellOfElement(event.target);
		if (cell !== null) onCellFocus?.(cell);
	};
	const tabStop = selected ?? {
		row: 0,
		col: 0
	};
	const indices = Array.from({ length: size }, (_, index) => index);
	const name = label ?? messages.boardLabel(size);
	return /* @__PURE__ */ jsx(Root, {
		ref: frame,
		theme,
		className: classNames("guchopa-board-frame", className),
		children: /* @__PURE__ */ jsxs("div", {
			className: "guchopa-board",
			role: interactive ? void 0 : "img",
			"aria-label": interactive ? void 0 : name,
			"aria-describedby": interactive ? void 0 : describedBy,
			"data-solved": solved || void 0,
			"data-celebrating": solved && celebrate || void 0,
			"data-static": !interactive || void 0,
			style: customProperties({ "--guchopa-n": size }),
			children: [
				/* @__PURE__ */ jsx("div", {
					ref: grid,
					className: "guchopa-grid",
					role: interactive ? "grid" : void 0,
					"aria-label": interactive ? name : void 0,
					"aria-describedby": interactive ? describedBy : void 0,
					"aria-hidden": !interactive || void 0,
					onFocus: interactive ? handleFocus : void 0,
					...interactive ? taps : {},
					children: indices.map((row) => /* @__PURE__ */ jsx("div", {
						className: "guchopa-row",
						role: interactive ? "row" : void 0,
						children: indices.map((col) => {
							const cell = {
								row,
								col
							};
							const key = cellKey(cell);
							const hand = handAt(cells, cell);
							const note = hand === null ? notes?.[row]?.[col] ?? 0 : 0;
							const content = contentOf(key, note);
							const given = handAt(puzzle.givens, cell) !== null;
							const description = {
								row,
								col,
								hand: hand === null ? null : symbols.hands[hand].label,
								candidates: handsOf(note).map((item) => symbols.hands[item].label),
								given,
								flagged: flaggedCells.has(key),
								conflict: conflictCells.has(key),
								signs: signsByCell[row]?.[col] ?? []
							};
							return /* @__PURE__ */ jsx(CellView, {
								row,
								col,
								hand,
								ghost: content.ghost,
								note: content.note,
								struck: content.struck,
								given,
								selected: selected?.row === row && selected.col === col,
								tabbable: tabStop.row === row && tabStop.col === col,
								flagged: description.flagged,
								conflict: description.conflict,
								highlight: highlightOf(key),
								assumed: key === assumedKey,
								ordinal: ordinals.get(key) ?? null,
								label: messages.cellLabel(description),
								inert: !interactive,
								symbols
							}, col);
						})
					}, row))
				}),
				outlines.length > 0 && /* @__PURE__ */ jsx("div", {
					className: "guchopa-groups",
					"aria-hidden": "true",
					children: outlines.map(({ key, row, col, rows, cols }) => /* @__PURE__ */ jsx("span", {
						className: "guchopa-group",
						style: customProperties({
							"--guchopa-x": col,
							"--guchopa-y": row,
							"--guchopa-w": cols,
							"--guchopa-h": rows
						})
					}, key))
				}),
				/* @__PURE__ */ jsx("div", {
					className: "guchopa-signs",
					"aria-hidden": "true",
					children: signs.map(({ edge, sign, key }) => /* @__PURE__ */ jsx(SignView, {
						row: edge.row,
						col: edge.col,
						dir: edge.dir,
						sign,
						broken: brokenEdges.has(key),
						highlighted: highlightedEdges.has(key)
					}, key))
				})
			]
		})
	});
}
export { Board };
