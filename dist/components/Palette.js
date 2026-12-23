import { handAt } from "../state/geometry.js";
import { maskOf, shownNote } from "../state/notes.js";
import { entryRefusal } from "../state/reducer.js";
import { handsInPlay } from "../state/rules.js";
import { Button } from "./Button.js";
import { NoteView } from "./NoteView.js";
import { jsx, jsxs } from "react/jsx-runtime";
// src/components/Palette.tsx
function Eraser() {
	return /* @__PURE__ */ jsx("svg", {
		className: "guchopa-icon",
		viewBox: "0 0 24 24",
		"aria-hidden": "true",
		children: /* @__PURE__ */ jsx("path", {
			d: "M8.5 5.5H20a1.5 1.5 0 0 1 1.5 1.5v10a1.5 1.5 0 0 1-1.5 1.5H8.5L2.5 12ZM11 9.2l5.6 5.6M16.6 9.2 11 14.8",
			fill: "none",
			stroke: "currentColor",
			strokeWidth: "2.2",
			strokeLinecap: "round",
			strokeLinejoin: "round"
		})
	});
}
/** What a switch looks like: a track with a knob, which lies at its end while the switch is on. */
function Switch({ children }) {
	return /* @__PURE__ */ jsxs("span", {
		className: "guchopa-switch",
		children: [/* @__PURE__ */ jsx("span", {
			className: "guchopa-switch-track",
			"aria-hidden": "true"
		}), children]
	});
}
/**
* The buttons with which the three-hand game is entered: one for every hand
* and one to erase, for the selected cell, and under them two switches. One
* turns the hands into parts of the note of an empty cell, the other one
* turns automatic candidates on.
*
* A button of a hand is pressed in while the cell holds the hand or, for
* notes, while the cell shows it. A button that would do nothing is disabled
* and says why, to assistive technology in its description and to everybody
* when it is pressed.
*/
function Palette({ state, noting, symbols, messages, onHand, onErase, onRefused, onNotingChange, onAutoCandidatesChange }) {
	const { palette } = messages;
	const { selected } = state;
	const content = selected === null ? null : handAt(state.cells, selected);
	const shown = selected === null ? 0 : shownNote(state, selected);
	/** What is common to the buttons of the first row: whether they work, and what they say if not. */
	const access = (hand) => {
		const reason = entryRefusal(state, hand, noting);
		if (reason === null) return {};
		const text = palette.refused({
			reason,
			hand: hand === null ? null : symbols.hands[hand].label
		});
		return {
			disabled: true,
			description: text,
			onRefused: () => {
				onRefused(text);
			}
		};
	};
	return /* @__PURE__ */ jsxs("div", {
		className: "guchopa-palette",
		role: "group",
		"aria-label": palette.label,
		children: [/* @__PURE__ */ jsxs("div", {
			className: "guchopa-palette-hands",
			children: [handsInPlay(state.puzzle.rules).map((hand) => {
				const { label, render } = symbols.hands[hand];
				return /* @__PURE__ */ jsx(Button, {
					label: noting ? palette.noteHand(label) : palette.hand(label),
					pressed: noting ? (shown & maskOf(hand)) !== 0 : content === hand,
					...access(hand),
					onPress: () => {
						onHand(hand);
					},
					children: /* @__PURE__ */ jsx("span", {
						className: "guchopa-palette-cell",
						children: noting ? /* @__PURE__ */ jsx(NoteView, {
							note: maskOf(hand),
							symbols
						}) : /* @__PURE__ */ jsx("span", {
							className: "guchopa-hand",
							"data-hand": hand,
							children: render()
						})
					})
				}, hand);
			}), /* @__PURE__ */ jsx(Button, {
				label: palette.erase,
				...access(null),
				onPress: onErase,
				children: /* @__PURE__ */ jsx(Eraser, {})
			})]
		}), /* @__PURE__ */ jsxs("div", {
			className: "guchopa-palette-switches",
			children: [/* @__PURE__ */ jsx(Button, {
				checked: noting,
				onPress: () => {
					onNotingChange(!noting);
				},
				children: /* @__PURE__ */ jsx(Switch, { children: palette.notes })
			}), /* @__PURE__ */ jsx(Button, {
				checked: state.autoCandidates,
				onPress: () => {
					onAutoCandidatesChange(!state.autoCandidates);
				},
				children: /* @__PURE__ */ jsx(Switch, { children: palette.autoCandidates })
			})]
		})]
	});
}
export { Palette };
