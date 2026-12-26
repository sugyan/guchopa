import { useId, useRef } from "react";
import { helpRules } from "../help/rules.js";
import { defaultMessages } from "../messages.js";
import { handsInPlay } from "../state/rules.js";
import { handSymbols } from "../symbols/hands.js";
import { Board } from "./Board.js";
import { Button } from "./Button.js";
import { Modal } from "./Modal.js";
import { Root, classNames } from "./root.js";
import { Fragment as Fragment$1, jsx, jsxs } from "react/jsx-runtime";
// src/components/HowToPlay.tsx
/**
* A modal dialog that explains a game: its rules, each with a small picture
* of a board, how hands are entered, with three hands also how notes are
* written, and what the buttons for help do. Render it while it is open and
* remove it in `onClose`.
*/
function HowToPlay({ rules, checks = true, hints = true, liveFeedback = true, symbols = handSymbols, messages = defaultMessages, theme, onClose }) {
	const modal = useRef(null);
	const body = useRef(null);
	const titleId = useId();
	const { help } = messages;
	const hands = handsInPlay(rules).map((hand) => symbols.hands[hand].label);
	const threeHands = rules.hands === 3;
	return /* @__PURE__ */ jsx(Root, {
		theme,
		className: "guchopa-help-root",
		children: /* @__PURE__ */ jsxs(Modal, {
			ref: modal,
			className: classNames("guchopa-help", threeHands && "guchopa-help-three"),
			labelledBy: titleId,
			initialFocus: body,
			onClose,
			children: [
				/* @__PURE__ */ jsx("h2", {
					id: titleId,
					className: "guchopa-dialog-title guchopa-help-title",
					children: help.title
				}),
				/* @__PURE__ */ jsxs("div", {
					ref: body,
					className: "guchopa-help-body",
					tabIndex: 0,
					children: [
						/* @__PURE__ */ jsx("p", { children: help.goal(hands) }),
						/* @__PURE__ */ jsx("h3", {
							className: "guchopa-help-heading",
							children: help.rulesTitle
						}),
						/* @__PURE__ */ jsx("ol", {
							className: "guchopa-help-rules",
							children: helpRules(rules, symbols, messages).map(({ id, text, picture }) => /* @__PURE__ */ jsxs("li", {
								className: "guchopa-help-rule",
								children: [/* @__PURE__ */ jsx("p", { children: text }), /* @__PURE__ */ jsxs("figure", {
									className: "guchopa-help-picture",
									children: [/* @__PURE__ */ jsx(Board, {
										className: "guchopa-help-board",
										puzzle: picture.puzzle,
										cells: picture.cells,
										marks: picture.marks,
										interactive: false,
										label: picture.caption,
										symbols,
										messages
									}), /* @__PURE__ */ jsx("figcaption", {
										"aria-hidden": "true",
										children: picture.caption
									})]
								})]
							}, id))
						}),
						/* @__PURE__ */ jsx("h3", {
							className: "guchopa-help-heading",
							children: help.playTitle
						}),
						/* @__PURE__ */ jsx("p", { children: threeHands ? help.select : help.tap(hands) }),
						/* @__PURE__ */ jsx("p", { children: help.givens }),
						threeHands && /* @__PURE__ */ jsxs(Fragment$1, { children: [/* @__PURE__ */ jsx("p", { children: help.notes(hands) }), /* @__PURE__ */ jsx("p", { children: help.autoCandidates })] }),
						/* @__PURE__ */ jsxs("p", { children: [help.keyboard(hands), threeHands && /* @__PURE__ */ jsxs(Fragment$1, { children: [messages.sentenceGap, help.notesKeyboard] })] }),
						(liveFeedback || checks || hints) && /* @__PURE__ */ jsx("h3", {
							className: "guchopa-help-heading",
							children: help.assistTitle
						}),
						liveFeedback && /* @__PURE__ */ jsx("p", { children: help.liveFeedback }),
						checks && /* @__PURE__ */ jsx("p", { children: help.check }),
						hints && /* @__PURE__ */ jsxs("p", { children: [help.hint, threeHands && /* @__PURE__ */ jsxs(Fragment$1, { children: [messages.sentenceGap, help.hintNotes] })] })
					]
				}),
				/* @__PURE__ */ jsx("div", {
					className: "guchopa-dialog-actions guchopa-help-actions",
					children: /* @__PURE__ */ jsx(Button, {
						variant: "primary",
						onPress: () => {
							modal.current?.close();
						},
						children: help.close
					})
				})
			]
		})
	});
}
export { HowToPlay };
