import { memo } from "react";
import { NoteView } from "./NoteView.js";
import { customProperties } from "./root.js";
import { jsx, jsxs } from "react/jsx-runtime";
// src/components/CellView.tsx
/** One cell of the board. */
var CellView = memo(function CellView({ row, col, hand, ghost, note, struck = 0, given, selected, tabbable, flagged, conflict, highlight, assumed = false, ordinal = null, label, inert = false, symbols }) {
	const shown = hand ?? ghost;
	return /* @__PURE__ */ jsxs("div", {
		role: inert ? void 0 : "gridcell",
		className: "guchopa-cell",
		tabIndex: inert ? void 0 : tabbable ? 0 : -1,
		"aria-label": inert ? void 0 : label,
		"aria-readonly": !inert && given || void 0,
		"aria-invalid": !inert && (flagged || conflict && !given) || void 0,
		"data-row": row,
		"data-col": col,
		"data-given": given || void 0,
		"data-selected": selected || void 0,
		"data-flagged": flagged || void 0,
		"data-conflict": conflict || void 0,
		"data-highlight": highlight ?? void 0,
		"data-assumed": assumed || void 0,
		style: customProperties({ "--guchopa-wave": row + col }),
		children: [
			shown !== null && /* @__PURE__ */ jsx("span", {
				className: "guchopa-hand",
				"data-hand": shown,
				"data-ghost": hand === null || void 0,
				children: symbols.hands[shown].render()
			}, shown),
			shown === null && (note | struck) !== 0 && /* @__PURE__ */ jsx(NoteView, {
				note,
				struck,
				symbols
			}),
			ordinal !== null && /* @__PURE__ */ jsx("span", {
				className: "guchopa-cell-number",
				"aria-hidden": "true",
				children: ordinal
			}),
			assumed && /* @__PURE__ */ jsx("span", {
				className: "guchopa-cell-assumed",
				"aria-hidden": "true",
				children: /* @__PURE__ */ jsx("svg", {
					viewBox: "0 0 16 16",
					children: /* @__PURE__ */ jsx("path", {
						d: "M5.4 6.2a2.6 2.6 0 1 1 4 2.2c-.9.6-1.4 1-1.4 1.7M8 12.4v.1",
						fill: "none",
						stroke: "currentColor",
						strokeWidth: "2",
						strokeLinecap: "round",
						strokeLinejoin: "round"
					})
				})
			}),
			flagged && /* @__PURE__ */ jsx("span", {
				className: "guchopa-cell-flag",
				"aria-hidden": "true",
				children: /* @__PURE__ */ jsx("svg", {
					viewBox: "0 0 16 16",
					children: /* @__PURE__ */ jsx("path", {
						d: "M8 3.6v5.2M8 11.9v.1",
						fill: "none",
						stroke: "currentColor",
						strokeWidth: "2.2",
						strokeLinecap: "round"
					})
				})
			})
		]
	});
});
/** The cell that an element of the board belongs to, or `null` for any other element. */
function cellOfElement(element) {
	const cell = element?.closest(".guchopa-cell");
	if (cell == null) return null;
	return {
		row: Number(cell.dataset.row),
		col: Number(cell.dataset.col)
	};
}
/** The element of a cell of the board that lies in a container. */
function elementOfCell(container, { row, col }) {
	return container.querySelector(`.guchopa-cell[data-row="${row}"][data-col="${col}"]`);
}
export { CellView, cellOfElement, elementOfCell };
