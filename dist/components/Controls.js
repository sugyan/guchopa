import { Button } from "./Button.js";
import { jsx, jsxs } from "react/jsx-runtime";
// src/components/Controls.tsx
function Arrow({ mirrored = false }) {
	return /* @__PURE__ */ jsx("svg", {
		className: "guchopa-icon",
		viewBox: "0 0 24 24",
		"aria-hidden": "true",
		children: /* @__PURE__ */ jsx("path", {
			d: "M8.5 4.5 3.5 9.5l5 5M3.5 9.5H14a5.25 5.25 0 0 1 0 10.5h-3.5",
			transform: mirrored ? "matrix(-1 0 0 1 24 0)" : void 0,
			fill: "none",
			stroke: "currentColor",
			strokeWidth: "2.2",
			strokeLinecap: "round",
			strokeLinejoin: "round"
		})
	});
}
/** The buttons under the board: undo, redo, reset and, if wanted, check and hint. */
function Controls({ messages, canUndo, canRedo, canReset, canCheck, onUndo, onRedo, onReset, onCheck, onHint, canHint = true, hintBusy = false }) {
	return /* @__PURE__ */ jsxs("div", {
		className: "guchopa-controls",
		role: "group",
		"aria-label": messages.controls,
		children: [
			/* @__PURE__ */ jsx(Button, {
				label: messages.undo,
				disabled: !canUndo,
				onPress: onUndo,
				children: /* @__PURE__ */ jsx(Arrow, {})
			}),
			/* @__PURE__ */ jsx(Button, {
				label: messages.redo,
				disabled: !canRedo,
				onPress: onRedo,
				children: /* @__PURE__ */ jsx(Arrow, { mirrored: true })
			}),
			/* @__PURE__ */ jsx(Button, {
				disabled: !canReset,
				onPress: onReset,
				children: messages.reset
			}),
			onCheck !== void 0 && /* @__PURE__ */ jsx(Button, {
				disabled: !canCheck,
				onPress: onCheck,
				children: messages.check
			}),
			onHint !== void 0 && /* @__PURE__ */ jsx(Button, {
				disabled: !canHint,
				busy: hintBusy,
				onPress: onHint,
				children: messages.hint
			})
		]
	});
}
export { Controls };
