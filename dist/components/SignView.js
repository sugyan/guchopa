import { memo } from "react";
import { customProperties } from "./root.js";
import { jsx } from "react/jsx-runtime";
// src/components/SignView.tsx
/**
* The strokes of every sign in a 16 by 16 box. The win signs open towards the
* winning cell, so they are drawn differently on the two kinds of edges.
*/
var STROKES = {
	right: {
		same: "M4.1 5.9h7.8M4.1 10.1h7.8",
		differ: "M4.7 4.7l6.6 6.6M11.3 4.7l-6.6 6.6",
		"first-wins": "M5.9 3.9 10.6 8l-4.7 4.1",
		"second-wins": "M10.1 3.9 5.4 8l4.7 4.1"
	},
	down: {
		same: "M4.1 5.9h7.8M4.1 10.1h7.8",
		differ: "M4.7 4.7l6.6 6.6M11.3 4.7l-6.6 6.6",
		"first-wins": "M3.9 5.9 8 10.6l4.1-4.7",
		"second-wins": "M3.9 10.1 8 5.4l4.1 4.7"
	}
};
/**
* A sign, drawn as a small badge that is centred on the border between the
* two cells it joins. It is decoration for assistive technology: the labels
* of the two cells describe it.
*/
var SignView = memo(function SignView({ row, col, dir, sign, broken, highlighted }) {
	const position = dir === "right" ? {
		"--guchopa-x": col + 1,
		"--guchopa-y": row + .5
	} : {
		"--guchopa-x": col + .5,
		"--guchopa-y": row + 1
	};
	return /* @__PURE__ */ jsx("span", {
		className: "guchopa-sign",
		"data-row": row,
		"data-col": col,
		"data-dir": dir,
		"data-sign": sign,
		"data-broken": broken || void 0,
		"data-highlight": highlighted || void 0,
		style: customProperties(position),
		children: /* @__PURE__ */ jsx("svg", {
			viewBox: "0 0 16 16",
			children: /* @__PURE__ */ jsx("path", {
				d: STROKES[dir][sign],
				fill: "none",
				stroke: "currentColor",
				strokeWidth: "2.3",
				strokeLinecap: "round",
				strokeLinejoin: "round"
			})
		})
	});
});
export { SignView };
