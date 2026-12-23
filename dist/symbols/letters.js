import { jsx } from "react/jsx-runtime";
// src/symbols/letters.tsx
function letter(character) {
	return /* @__PURE__ */ jsx("svg", {
		className: "guchopa-glyph",
		viewBox: "0 0 48 48",
		"aria-hidden": "true",
		children: /* @__PURE__ */ jsx("text", {
			x: "24",
			y: "25",
			fill: "currentColor",
			fontSize: "36",
			fontWeight: "700",
			textAnchor: "middle",
			dominantBaseline: "central",
			children: character
		})
	});
}
/** Plain letters: R, P and S. */
var letterSymbols = { hands: [
	{
		label: "rock",
		render: () => letter("R")
	},
	{
		label: "paper",
		render: () => letter("P")
	},
	{
		label: "scissors",
		render: () => letter("S")
	}
] };
export { letterSymbols };
