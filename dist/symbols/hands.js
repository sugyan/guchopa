import { Fragment, jsx, jsxs } from "react/jsx-runtime";
// src/symbols/hands.tsx
function glyph(shapes) {
	return /* @__PURE__ */ jsx("svg", {
		className: "guchopa-glyph",
		viewBox: "0 0 48 48",
		"aria-hidden": "true",
		children: shapes
	});
}
/**
* The default symbols: bold silhouettes of a fist, an open hand and a
* two-finger V. The three differ in shape, so they can be told apart without
* colour and at small sizes.
*/
var handSymbols = { hands: [
	{
		label: "rock",
		render: () => glyph(/* @__PURE__ */ jsxs("g", {
			fill: "currentColor",
			children: [
				/* @__PURE__ */ jsx("path", { d: "M6.9 23.5v-10a4 4 0 0 1 8 0v6h1.4V11a4 4 0 0 1 8 0v8.5h1.4v-8a4 4 0 0 1 8 0v8h1.4v-5a3.8 3.8 0 0 1 7.6 0v9Z" }),
				/* @__PURE__ */ jsx("rect", {
					x: "5.4",
					y: "26.2",
					width: "28.5",
					height: "9.6",
					rx: "4.8"
				}),
				/* @__PURE__ */ jsx("path", { d: "M36.6 26.2h6.1V32a9.8 9.8 0 0 1-9.8 9.8H17.4a6 6 0 0 1-4.6-3.3h16.3a7.5 7.5 0 0 0 7.5-7.5Z" })
			]
		}))
	},
	{
		label: "paper",
		render: () => glyph(/* @__PURE__ */ jsxs(Fragment, { children: [/* @__PURE__ */ jsxs("g", {
			fill: "none",
			stroke: "currentColor",
			strokeLinecap: "round",
			strokeWidth: "5.4",
			children: [
				/* @__PURE__ */ jsx("path", { d: "M18.1 27 15.9 9.5" }),
				/* @__PURE__ */ jsx("path", { d: "M24.5 26 23.9 6" }),
				/* @__PURE__ */ jsx("path", { d: "M30.9 26 32.1 7.5" }),
				/* @__PURE__ */ jsx("path", { d: "M37.1 28 39.9 12.5" }),
				/* @__PURE__ */ jsx("path", {
					d: "M16.5 36 8 26",
					strokeWidth: "5.8"
				})
			]
		}), /* @__PURE__ */ jsx("path", {
			fill: "currentColor",
			d: "M14.5 25H40v9.5a8.5 8.5 0 0 1-8.5 8.5H24a9.5 9.5 0 0 1-9.5-9.5Z"
		})] }))
	},
	{
		label: "scissors",
		render: () => glyph(/* @__PURE__ */ jsxs(Fragment, { children: [/* @__PURE__ */ jsxs("g", {
			fill: "none",
			stroke: "currentColor",
			strokeLinecap: "round",
			strokeWidth: "6.8",
			children: [/* @__PURE__ */ jsx("path", { d: "M19.5 29 12.6 8" }), /* @__PURE__ */ jsx("path", { d: "M28.5 29 35.4 8" })]
		}), /* @__PURE__ */ jsx("rect", {
			fill: "currentColor",
			x: "11",
			y: "25.5",
			width: "26",
			height: "17.5",
			rx: "8"
		})] }))
	}
] };
export { handSymbols };
