import { useEffect, useImperativeHandle, useLayoutEffect, useRef, useState } from "react";
import { defaultMessages } from "../messages.js";
import { handSymbols } from "../symbols/hands.js";
import { Button } from "./Button.js";
import { Root, classNames, customProperties } from "./root.js";
import { jsx, jsxs } from "react/jsx-runtime";
// src/components/HintPanel.tsx
function Piece({ piece, symbols }) {
	switch (piece.kind) {
		case "text": return /* @__PURE__ */ jsx("p", {
			className: "guchopa-hint-paragraph",
			children: piece.text
		});
		case "conclusion": return /* @__PURE__ */ jsx("p", {
			className: "guchopa-hint-conclusion",
			children: piece.text
		});
		case "list": return /* @__PURE__ */ jsx("ul", {
			className: "guchopa-hint-list",
			children: piece.items.map((item, index) => /* @__PURE__ */ jsx("li", { children: item }, index))
		});
		case "completions": {
			const size = Math.max(0, ...piece.rows.map((row) => row.hands.length));
			return /* @__PURE__ */ jsx("div", {
				className: "guchopa-hint-completions",
				style: customProperties({ "--guchopa-n": size }),
				children: piece.rows.map((row, index) => /* @__PURE__ */ jsx("div", {
					className: "guchopa-hint-completion",
					role: "img",
					"aria-label": row.label,
					children: row.hands.map((hand, position) => /* @__PURE__ */ jsx("span", {
						className: "guchopa-hint-slot",
						"data-placed": piece.placed.includes(position) || void 0,
						"data-agreeing": piece.agreeing.includes(position) || void 0,
						children: /* @__PURE__ */ jsx("span", {
							className: "guchopa-hand",
							"data-hand": hand,
							children: symbols.hands[hand].render()
						})
					}, position))
				}, index))
			});
		}
	}
}
/**
* Shows a hint one frame at a time, with buttons to step back and forth, to
* apply the hint from its last frame and to close it. The panel is part of
* the page, not a dialog: it belongs under the board or beside it, so the
* board stays usable while the hint is read. When a frame does not fit into
* the window, the page scrolls just far enough to show the panel. When the
* panel is given less height than a frame needs, the text of the frame
* scrolls inside it and the buttons stay in view.
*
* Assistive technology hears every frame, because the text sits in a live
* region that exists before the first frame arrives. Render the panel for
* as long as hints can be asked for, and pass `frames` while one is open.
*/
function HintPanel({ frames, index, onIndexChange, onApply, onClose, applyLabel, symbols = handSymbols, messages = defaultMessages, theme, className, ref }) {
	const { hints } = messages;
	const root = useRef(null);
	const text = useRef(null);
	const leading = useRef(null);
	const [scrolls, setScrolls] = useState(false);
	useImperativeHandle(ref, () => ({
		focus() {
			leading.current?.focus();
		},
		hasFocus() {
			return root.current?.contains(document.activeElement) ?? false;
		}
	}), []);
	const total = frames?.length ?? 0;
	const position = Math.min(Math.max(index, 0), total - 1);
	const frame = frames?.[position];
	const last = position === total - 1;
	const open = frame !== void 0;
	useLayoutEffect(() => {
		const region = text.current;
		if (region === null || !open) return;
		region.scrollTop = 0;
		const measure = () => {
			setScrolls(region.scrollHeight > region.clientHeight + 1);
		};
		measure();
		if (typeof ResizeObserver === "undefined") return;
		const observer = new ResizeObserver(measure);
		observer.observe(region);
		return () => {
			observer.disconnect();
		};
	}, [open, position]);
	useEffect(() => {
		if (open) root.current?.scrollIntoView({
			block: "nearest",
			inline: "nearest"
		});
	}, [open, position]);
	return /* @__PURE__ */ jsxs(Root, {
		ref: root,
		theme,
		className: classNames("guchopa-hint", className),
		role: frame === void 0 ? void 0 : "region",
		"aria-label": frame === void 0 ? void 0 : hints.panel,
		"data-open": frame !== void 0 || void 0,
		children: [/* @__PURE__ */ jsx("div", {
			ref: text,
			className: "guchopa-hint-text",
			"aria-live": "polite",
			"aria-atomic": "true",
			tabIndex: open && scrolls ? 0 : void 0,
			"data-scrolls": open && scrolls || void 0,
			children: frame !== void 0 && /* @__PURE__ */ jsxs("div", {
				className: "guchopa-hint-frame",
				"data-kind": frame.kind,
				children: [/* @__PURE__ */ jsxs("p", {
					className: "guchopa-hint-head",
					children: [/* @__PURE__ */ jsx("span", {
						className: "guchopa-hint-title",
						children: frame.title
					}), total > 1 && /* @__PURE__ */ jsx("span", {
						className: "guchopa-hint-progress",
						children: hints.progress(position + 1, total)
					})]
				}), frame.pieces.map((piece, at) => /* @__PURE__ */ jsx(Piece, {
					piece,
					symbols
				}, at))]
			}, position)
		}), frame !== void 0 && /* @__PURE__ */ jsxs("div", {
			className: "guchopa-hint-actions",
			children: [
				total > 1 && /* @__PURE__ */ jsx(Button, {
					disabled: position === 0,
					onPress: () => {
						onIndexChange(position - 1);
					},
					children: hints.back
				}),
				/* @__PURE__ */ jsx(Button, {
					ref: leading,
					variant: "primary",
					onPress: () => {
						if (last) onApply();
						else onIndexChange(position + 1);
					},
					children: last ? applyLabel ?? hints.apply : hints.next
				}),
				/* @__PURE__ */ jsx("span", { className: "guchopa-hint-spacer" }),
				/* @__PURE__ */ jsx(Button, {
					variant: "quiet",
					onPress: onClose,
					children: hints.close
				})
			]
		})]
	});
}
export { HintPanel };
