import { useEffect, useImperativeHandle, useLayoutEffect, useRef, useState } from "react";
import { defaultMessages } from "../messages.js";
import { handSymbols } from "../symbols/hands.js";
import { Button } from "./Button.js";
import { Root, classNames, customProperties } from "./root.js";
import { show } from "./view.js";
import { jsx, jsxs } from "react/jsx-runtime";
// src/components/HintPanel.tsx
/**
* The height of an element in pixels, as it is laid out, whatever a transition
* draws meanwhile. `NaN` where nothing is laid out, as in a test.
*/
function heightOf(element) {
	return Number.parseFloat(getComputedStyle(element).height);
}
/** One hand in a list of the panel, or the place of a cell that holds none. */
function Slot({ hand, symbols, placed = false, agreeing = false }) {
	return /* @__PURE__ */ jsx("span", {
		className: "guchopa-hint-slot",
		"data-placed": placed || void 0,
		"data-agreeing": agreeing || void 0,
		children: hand !== null && /* @__PURE__ */ jsx("span", {
			className: "guchopa-hand",
			"data-hand": hand,
			children: symbols.hands[hand].render()
		})
	});
}
/** Ways to fill a line, one row of hands for each. */
function Rows({ rows, symbols, isPlaced, isAgreeing = () => false }) {
	const size = Math.max(0, ...rows.map((row) => row.hands.length));
	return /* @__PURE__ */ jsx("div", {
		className: "guchopa-hint-completions",
		style: customProperties({ "--guchopa-n": size }),
		children: rows.map((row, index) => /* @__PURE__ */ jsx("div", {
			className: "guchopa-hint-completion",
			role: "img",
			"aria-label": row.label,
			children: row.hands.map((hand, position) => /* @__PURE__ */ jsx(Slot, {
				hand,
				symbols,
				placed: isPlaced(position),
				agreeing: isAgreeing(position)
			}, position))
		}, index))
	});
}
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
		case "completions": return /* @__PURE__ */ jsx(Rows, {
			rows: piece.rows,
			symbols,
			isPlaced: (position) => piece.placed.includes(position),
			isAgreeing: (position) => piece.agreeing.includes(position)
		});
		case "fits": return /* @__PURE__ */ jsx(Rows, {
			rows: piece.rows,
			symbols,
			isPlaced: (position) => piece.placed.includes(position)
		});
		case "units": return /* @__PURE__ */ jsx("div", {
			className: "guchopa-hint-units",
			children: piece.units.map((unit, index) => /* @__PURE__ */ jsxs("div", {
				className: "guchopa-hint-unit",
				role: "group",
				"aria-label": unit.name,
				children: [/* @__PURE__ */ jsx("span", {
					className: "guchopa-hint-unit-name",
					"aria-hidden": "true",
					children: unit.name
				}), unit.ways.map((way, at) => /* @__PURE__ */ jsxs("div", {
					className: "guchopa-hint-way",
					role: "img",
					"aria-label": way.label,
					"data-status": way.status,
					children: [way.hands.map((hand, position) => /* @__PURE__ */ jsx(Slot, {
						hand,
						symbols,
						placed: hand !== piece.hand
					}, position)), /* @__PURE__ */ jsx("span", {
						className: "guchopa-hint-count",
						children: way.count
					})]
				}, at))]
			}, index))
		});
	}
}
/** A frame of a hint: its title, its place among the others, and its pieces. */
function Frame({ frame, position, total, symbols, messages }) {
	return /* @__PURE__ */ jsxs("div", {
		className: "guchopa-hint-frame",
		"data-kind": frame.kind,
		children: [/* @__PURE__ */ jsxs("p", {
			className: "guchopa-hint-head",
			children: [/* @__PURE__ */ jsx("span", {
				className: "guchopa-hint-title",
				children: frame.title
			}), total > 1 && /* @__PURE__ */ jsx("span", {
				className: "guchopa-hint-progress",
				children: messages.hints.progress(position + 1, total)
			})]
		}), frame.pieces.map((piece, at) => /* @__PURE__ */ jsx(Piece, {
			piece,
			symbols
		}, at))]
	});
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
* The buttons lie under the text, and texts differ in length. So that the
* buttons do not wander while a hint is read, the panel never gets shorter as
* long as the hint is open: it keeps the largest height that one of its
* frames has had so far.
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
	const copies = useRef(null);
	/** The largest height that the panel has had for the hint on show, in pixels. */
	const kept = useRef(0);
	/** The height of the longest frame of the hint on show, in pixels. */
	const longest = useRef(NaN);
	/** The hint whose frames have been measured. */
	const [measured, setMeasured] = useState(null);
	const [scrolls, setScrolls] = useState(false);
	useImperativeHandle(ref, () => ({
		focus() {
			leading.current?.focus();
		},
		hasFocus() {
			return root.current?.contains(document.activeElement) ?? false;
		},
		fullHeight() {
			const [panel, region] = [root.current, text.current];
			if (panel === null || region === null) return NaN;
			return heightOf(panel) - heightOf(region) + longest.current;
		}
	}), []);
	const total = frames?.length ?? 0;
	const position = Math.min(Math.max(index, 0), total - 1);
	const frame = frames?.[position];
	const last = position === total - 1;
	const open = frame !== void 0;
	useLayoutEffect(() => {
		const panel = root.current;
		if (panel === null || !open) return;
		return () => {
			kept.current = 0;
			longest.current = NaN;
			setMeasured(null);
			panel.style.removeProperty("--guchopa-hint-kept");
		};
	}, [open, frames]);
	useLayoutEffect(() => {
		if (copies.current === null) return;
		longest.current = Math.max(...Array.from(copies.current.children, heightOf));
		setMeasured(frames);
	}, [frames]);
	useLayoutEffect(() => {
		const panel = root.current;
		const region = text.current;
		if (panel === null || region === null || !open) return;
		region.scrollTop = 0;
		const measure = () => {
			const height = heightOf(panel);
			if (height > kept.current) {
				kept.current = height;
				panel.style.setProperty("--guchopa-hint-kept", `${height}px`);
			}
			setScrolls(region.scrollHeight > region.clientHeight + 1);
		};
		measure();
		if (typeof ResizeObserver === "undefined") return;
		const observer = new ResizeObserver(measure);
		observer.observe(region);
		return () => {
			observer.disconnect();
		};
	}, [
		open,
		frames,
		position
	]);
	useEffect(() => {
		if (open) show(root.current);
	}, [open, position]);
	return /* @__PURE__ */ jsxs(Root, {
		ref: root,
		theme,
		className: classNames("guchopa-hint", className),
		role: frame === void 0 ? void 0 : "region",
		"aria-label": frame === void 0 ? void 0 : hints.panel,
		"data-open": frame !== void 0 || void 0,
		children: [
			/* @__PURE__ */ jsx("div", {
				ref: text,
				className: "guchopa-hint-text",
				"aria-live": "polite",
				"aria-atomic": "true",
				tabIndex: open && scrolls ? 0 : void 0,
				"data-scrolls": open && scrolls || void 0,
				children: frame !== void 0 && /* @__PURE__ */ jsx(Frame, {
					frame,
					position,
					total,
					symbols,
					messages
				}, position)
			}),
			open && frames !== measured && /* @__PURE__ */ jsx("div", {
				ref: copies,
				className: "guchopa-hint-copies",
				"aria-hidden": "true",
				children: frames?.map((copy, at) => /* @__PURE__ */ jsx(Frame, {
					frame: copy,
					position: at,
					total,
					symbols,
					messages
				}, at))
			}),
			frame !== void 0 && /* @__PURE__ */ jsxs("div", {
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
			})
		]
	});
}
export { HintPanel };
