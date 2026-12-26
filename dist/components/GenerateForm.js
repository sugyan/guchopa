import { useId } from "react";
import { handsInPlay } from "../state/rules.js";
import { Button } from "./Button.js";
import { Fragment as Fragment$1, jsx, jsxs } from "react/jsx-runtime";
// src/components/GenerateForm.tsx
/** One choice among a few options, as a row of radio buttons that look like chips. */
function Choice({ legend, name, options, value, onChange, inline = false, dense = false }) {
	return /* @__PURE__ */ jsxs("fieldset", {
		className: "guchopa-choice",
		"data-inline": inline || void 0,
		"data-dense": dense || void 0,
		children: [/* @__PURE__ */ jsx("legend", {
			className: "guchopa-label",
			children: legend
		}), /* @__PURE__ */ jsx("div", {
			className: "guchopa-choice-options",
			children: options.map((option) => /* @__PURE__ */ jsxs("label", {
				className: "guchopa-chip",
				title: option.picture === void 0 ? void 0 : option.label,
				children: [/* @__PURE__ */ jsx("input", {
					type: "radio",
					name,
					checked: option.value === value,
					onChange: () => {
						onChange(option.value);
					}
				}), /* @__PURE__ */ jsx("span", { children: option.picture === void 0 ? option.label : /* @__PURE__ */ jsxs(Fragment$1, { children: [/* @__PURE__ */ jsx("span", {
					className: "guchopa-visually-hidden",
					children: option.label
				}), option.picture] }) })]
			}, option.value))
		})]
	});
}
/** The hands of a game side by side, in the colour of the text around them. */
function HandRow({ hands, symbols }) {
	return /* @__PURE__ */ jsx("span", {
		className: "guchopa-chip-hands",
		"aria-hidden": "true",
		children: hands.map((hand) => /* @__PURE__ */ jsx("span", {
			className: "guchopa-chip-hand",
			children: symbols.hands[hand].render()
		}, hand))
	});
}
/** So many sizes have room in one row of the form on a phone with chips of the usual width. */
var ROOMY_SIZES = 3;
/** Stands for "any difficulty" among the values of the difficulty choice. */
var ANY = "any";
/**
* The form that asks for a puzzle: the game when there is more than one, the
* size, the clue style, the difficulty and an optional seed. The games are
* told apart by pictures of their hands, which need less room than the names
* and are what the board will show. It shows the
* choices it is given and reports every change; `PuzzleApp` owns the state.
* The form stays usable while a puzzle is being generated: nothing in it is
* locked, and its height does not change with the Cancel button, which
* shares a row with the button that sends the form. What went wrong with a
* request takes the place of the help text under the seed field, so that
* the button stays where it is and in view on a small screen.
*/
function GenerateForm({ settings, options, onSettingsChange, seed, seedInvalid, onSeedChange, busy, status = null, error, onGenerate, onCancel, onHelp, symbols, messages, seedRef, generateRef }) {
	const id = useId();
	const { app } = messages;
	const note = seedInvalid ? "invalid" : error === null ? "help" : "failure";
	const games = options.games.map((game) => {
		const hands = handsInPlay({ hands: game });
		return {
			value: game,
			label: app.gameName(hands.map((hand) => symbols.hands[hand].label)),
			picture: /* @__PURE__ */ jsx(HandRow, {
				hands,
				symbols
			})
		};
	});
	return /* @__PURE__ */ jsxs("form", {
		className: "guchopa-form",
		"aria-labelledby": `${id}-title`,
		noValidate: true,
		onSubmit: (event) => {
			event.preventDefault();
		},
		children: [
			/* @__PURE__ */ jsxs("div", {
				className: "guchopa-form-head",
				children: [/* @__PURE__ */ jsx("h2", {
					id: `${id}-title`,
					className: "guchopa-form-title",
					children: app.formTitle
				}), /* @__PURE__ */ jsx(Button, {
					variant: "quiet",
					onPress: onHelp,
					children: messages.help.title
				})]
			}),
			options.games.length > 1 && /* @__PURE__ */ jsx(Choice, {
				legend: app.game,
				name: `${id}-game`,
				options: games,
				value: settings.hands,
				inline: true,
				onChange: (hands) => {
					onSettingsChange({ hands });
				}
			}),
			/* @__PURE__ */ jsx(Choice, {
				legend: app.size,
				name: `${id}-size`,
				options: options.sizes.map((size) => ({
					value: size,
					label: app.sizeName(size)
				})),
				value: settings.size,
				dense: options.sizes.length > ROOMY_SIZES,
				onChange: (size) => {
					onSettingsChange({ size });
				}
			}),
			/* @__PURE__ */ jsx(Choice, {
				legend: app.style,
				name: `${id}-style`,
				options: options.styles.map((style) => ({
					value: style,
					label: app.styleName[style]
				})),
				value: settings.style,
				onChange: (style) => {
					onSettingsChange({ style });
				}
			}),
			/* @__PURE__ */ jsx(Choice, {
				legend: app.difficulty,
				name: `${id}-difficulty`,
				options: [{
					value: ANY,
					label: app.anyDifficulty
				}, ...options.difficulties.map((difficulty) => ({
					value: difficulty,
					label: messages.difficulty[difficulty]
				}))],
				value: settings.difficulty ?? ANY,
				onChange: (difficulty) => {
					onSettingsChange({ difficulty: difficulty === ANY ? null : difficulty });
				}
			}),
			/* @__PURE__ */ jsxs("div", {
				className: "guchopa-field",
				children: [
					/* @__PURE__ */ jsx("label", {
						className: "guchopa-label",
						htmlFor: `${id}-seed`,
						children: app.seed
					}),
					/* @__PURE__ */ jsx("input", {
						ref: seedRef,
						id: `${id}-seed`,
						className: "guchopa-input",
						type: "text",
						inputMode: "numeric",
						autoComplete: "off",
						spellCheck: false,
						placeholder: app.seedPlaceholder,
						value: seed,
						"aria-invalid": seedInvalid || void 0,
						"aria-describedby": `${id}-seed-${note}`,
						onChange: (event) => {
							onSeedChange(event.target.value);
						},
						onKeyDown: (event) => {
							if (event.key !== "Enter" || event.nativeEvent.isComposing) return;
							event.preventDefault();
							if (!busy) onGenerate();
						}
					}),
					note === "help" ? /* @__PURE__ */ jsx("p", {
						id: `${id}-seed-help`,
						className: "guchopa-field-help",
						children: app.seedHelp
					}, "help") : /* @__PURE__ */ jsx("p", {
						id: `${id}-seed-${note}`,
						className: "guchopa-field-help",
						role: "alert",
						"data-invalid": true,
						children: note === "invalid" ? app.seedInvalid : error
					}, note)
				]
			}),
			/* @__PURE__ */ jsxs("div", {
				className: "guchopa-form-actions",
				children: [
					/* @__PURE__ */ jsx(Button, {
						ref: generateRef,
						variant: "primary",
						busy,
						onPress: onGenerate,
						children: busy ? app.generating : app.generate
					}),
					busy && /* @__PURE__ */ jsx(Button, {
						onPress: onCancel,
						children: messages.cancel
					}),
					/* @__PURE__ */ jsx("p", {
						className: "guchopa-visually-hidden",
						role: "status",
						children: status
					})
				]
			})
		]
	});
}
export { GenerateForm };
