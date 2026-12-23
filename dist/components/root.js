import { createContext, useContext } from "react";
import { jsx } from "react/jsx-runtime";
// src/components/root.tsx
var InsideRoot = createContext(false);
/**
* The outer element of a component. It becomes the themed root of the player,
* the element that carries the class `guchopa-player` and the theme, unless
* it is rendered inside another root: then it inherits that theme and its
* own `theme` is ignored.
*/
function Root({ theme = "auto", className, children, ...rest }) {
	const nested = useContext(InsideRoot);
	return /* @__PURE__ */ jsx("div", {
		...rest,
		className: classNames(!nested && "guchopa-player", className),
		"data-theme": nested || theme === "auto" ? void 0 : theme,
		children: /* @__PURE__ */ jsx(InsideRoot, {
			value: true,
			children
		})
	});
}
/** Joins the class names that are set. */
function classNames(...names) {
	return names.filter(Boolean).join(" ");
}
/** An inline style that sets CSS custom properties. */
function customProperties(values) {
	return values;
}
export { Root, classNames, customProperties };
