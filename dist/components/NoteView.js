import { memo } from "react";
import { handsOf, maskOf } from "../state/notes.js";
import { jsx } from "react/jsx-runtime";
// src/components/NoteView.tsx
/**
* The hands that a cell can still take, drawn small. Every hand has a place
* of its own, from the left rock, paper and scissors, so that the place alone
* tells the hand where the drawing is too small to be sure of. A hand that is
* ruled out can be drawn as well, with a line through it. It is decoration for
* assistive technology: the label of the cell names the hands.
*/
var NoteView = memo(function NoteView({ note, struck = 0, symbols }) {
	return /* @__PURE__ */ jsx("span", {
		className: "guchopa-note",
		"aria-hidden": "true",
		children: handsOf(note | struck).map((hand) => /* @__PURE__ */ jsx("span", {
			className: "guchopa-hand",
			"data-hand": hand,
			"data-struck": (struck & maskOf(hand)) !== 0 || void 0,
			children: symbols.hands[hand].render()
		}, hand))
	});
});
export { NoteView };
