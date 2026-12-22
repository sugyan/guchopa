import { tapHandlers } from "./tap.js";
import { jsx } from "react/jsx-runtime";
// src/components/Button.tsx
/** A button of the player. */
function Button({ children, onPress, disabled = false, busy = false, variant, label, ref }) {
	const inert = disabled || busy;
	const taps = tapHandlers((event) => event.currentTarget, () => {
		if (!inert) onPress();
	});
	return /* @__PURE__ */ jsx("button", {
		ref,
		type: "button",
		className: "guchopa-button",
		"data-variant": variant,
		"data-icon": label === void 0 ? void 0 : true,
		"aria-disabled": inert || void 0,
		"aria-busy": busy || void 0,
		"aria-label": label,
		title: label,
		...taps,
		children
	});
}
export { Button };
