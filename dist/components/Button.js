import { useId } from "react";
import { tapHandlers } from "./tap.js";
import { jsx, jsxs } from "react/jsx-runtime";
// src/components/Button.tsx
/** A button of the player. */
function Button({ children, onPress, disabled = false, busy = false, description, onRefused, pressed, checked, variant, label, ref }) {
	const descriptionId = useId();
	const inert = disabled || busy;
	const taps = tapHandlers((event) => event.currentTarget, () => {
		if (!inert) onPress();
		else if (disabled) onRefused?.();
	});
	return /* @__PURE__ */ jsxs("button", {
		ref,
		type: "button",
		className: "guchopa-button",
		"data-variant": variant,
		"data-icon": label === void 0 ? void 0 : true,
		"aria-disabled": inert || void 0,
		"aria-busy": busy || void 0,
		"aria-label": label,
		"aria-describedby": description === void 0 ? void 0 : descriptionId,
		"aria-pressed": pressed,
		role: checked === void 0 ? void 0 : "switch",
		"aria-checked": checked,
		title: label,
		...taps,
		children: [children, description !== void 0 && /* @__PURE__ */ jsx("span", {
			id: descriptionId,
			hidden: true,
			children: description
		})]
	});
}
export { Button };
