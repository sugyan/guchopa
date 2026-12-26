import { useEffect, useId, useLayoutEffect, useMemo, useReducer, useRef, useState } from "react";
import { engineErrorCode } from "../engine/errors.js";
import { sameValue } from "../engine/equal.js";
import { hintFrames, stuckFrame } from "../hint/frames.js";
import { defaultMessages } from "../messages.js";
import { cellKey, handAt } from "../state/geometry.js";
import { shownNotes } from "../state/notes.js";
import { createGame, entryRefusal, findMistakes, gameReducer, hasEntries, hasNotes, revealTarget, sameBoard, toBoard } from "../state/reducer.js";
import { handsInPlay, violationMarks, violations } from "../state/rules.js";
import { handSymbols } from "../symbols/hands.js";
import { Board } from "./Board.js";
import { Button } from "./Button.js";
import { cellOfElement, elementOfCell } from "./CellView.js";
import { CompletionBanner } from "./CompletionBanner.js";
import { ConfirmDialog } from "./ConfirmDialog.js";
import { Controls } from "./Controls.js";
import { HintPanel } from "./HintPanel.js";
import { callHost } from "./host.js";
import { HowToPlay } from "./HowToPlay.js";
import { keyCommand } from "./keyboard.js";
import { Palette } from "./Palette.js";
import { Root, classNames } from "./root.js";
import { showAtHeight } from "./sideways.js";
import { focusInView, inReach, keepPlace, scaleOf, show, showWithRoom, viewOf } from "./view.js";
import { Fragment as Fragment$1, jsx, jsxs } from "react/jsx-runtime";
// src/components/Player.tsx
/** A hint request that takes longer than this says that it is still running. */
var SEARCH_NOTICE_MS = 600;
var tellSearching = ({ hints }) => hints.searching;
/**
* What was told at an earlier render, for as long as what is told now says the
* same. A host may write its messages or its symbols in place, anew at each of
* its renders; what goes by the object, as the panel and the board go by the
* frames of a hint, would take every one of them for a new hint.
*/
function useSame(told) {
	const [kept, setKept] = useState(told);
	if (kept === told || sameValue(kept, told)) return kept;
	setKept(told);
	return told;
}
/** The room that stays free above the board and under an open hint, in CSS pixels. */
var STAGE_MARGIN = 8;
/** The least height that an open hint is held to, in CSS pixels: a few lines above the buttons. */
var HINT_MIN_ROOM = 160;
/**
* How much of a button the panel of a hint gives way for where the window cuts
* off the rest, in CSS pixels.
*/
var BUTTON_STRIP = 12;
/**
* How little of a button is still worth a lower panel, in CSS pixels: a finger
* reaches a strip of that height.
*/
var BUTTON_LEAST = 4;
function start({ puzzle, solution, autoCandidates }) {
	return createGame(puzzle, solution, { autoCandidates });
}
/**
* A playable puzzle: the board with pointer and keyboard input, undo and
* redo, reset, a check against the solution, hints from an engine and a
* banner on completion.
*
* With two hands, a tap or click on a cell selects it and advances it to its
* next hand: empty, rock, paper and empty again. With three hands it only
* selects the cell. A palette under the board then has a button for every
* hand and one to erase, and two switches: one makes the buttons write the
* note of an empty cell, the other one shows automatic candidates.
*
* The keyboard works while the focus is anywhere inside the player, so
* several players can share a page: the arrow keys move the selection; `1`
* or `R` places rock, `2` or `P` paper and, with three hands, `3` or `S`
* scissors; `0`, Backspace and Delete empty the cell; Space and Enter cycle
* it; Ctrl+Z or Cmd+Z undoes and, with Shift or as Ctrl+Y, redoes; `H` asks
* for a hint; Escape closes an open hint and otherwise removes the selection.
* With three hands, `N` turns the notes on and off, and the keys of the hands
* and of erasing do what the buttons of the palette do.
*
* The button with the question mark opens the rules of the game.
*
* A hint opens in a panel under the board and explains the next step in
* stages: first where to look, then why, and at the end it offers to apply
* the step. Every hint that is shown counts in the `assists`, once per board.
* When entries are wrong, the player marks them instead, as a check does;
* when the engine finds no step, the player offers to reveal one cell. Any
* change of the board closes the hint.
*
* Throws while rendering when the puzzle and the solution do not belong
* together, as `createGame` does.
*/
function Player(props) {
	const [loaded, setLoaded] = useState({
		puzzle: props.puzzle,
		solution: props.solution,
		game: 0
	});
	let current = loaded;
	if (loaded.puzzle !== props.puzzle || loaded.solution !== props.solution) {
		current = {
			puzzle: props.puzzle,
			solution: props.solution,
			game: loaded.game + 1
		};
		setLoaded(current);
	}
	return /* @__PURE__ */ jsx(Game, { ...props }, current.game);
}
function Game({ puzzle, solution, difficulty, engine: hintEngine, assist = "hint", hintPlacement = "below", howToPlay = true, onNewPuzzle, autoCandidates, onAutoCandidatesChange, onSolved, celebrate, completionBanner = "scroll", onAction, onHintRequest, symbols = handSymbols, messages = defaultMessages, ruleFeedback = "live", theme, className }) {
	const [state, dispatch] = useReducer(gameReducer, {
		puzzle,
		solution,
		autoCandidates
	}, start);
	/** Whether the palette and the keys of the hands write notes; always `false` with two hands. */
	const [noting, setNoting] = useState(false);
	const [notice, setNotice] = useState(null);
	const [hint, setHint] = useState(null);
	const [searching, setSearching] = useState(false);
	const [resetting, setResetting] = useState(false);
	const [leaving, setLeaving] = useState(false);
	const [helping, setHelping] = useState(false);
	const root = useRef(null);
	const stage = useRef(null);
	const board = useRef(null);
	const panel = useRef(null);
	const outcome = useRef(null);
	const helpId = useId();
	const solved = state.status === "solved";
	/** The board is solved, and its host wants the page to stay where it is. */
	const keepsPlace = solved && completionBanner !== "scroll";
	const showsBanner = solved && completionBanner !== "none";
	const offersCheck = assist !== "none";
	const engine = assist === "hint" ? hintEngine : void 0;
	const offersHint = engine !== void 0;
	if (!offersHint && hint !== null) setHint(null);
	/** Numbers the notices. A new one never has the number of one that is gone. */
	const lastNotice = useRef(0);
	/** Numbers the hint requests; an answer counts only while its number is the latest. */
	const request = useRef(0);
	/** The hint that is already counted in the assists: its step, and the hands of its board. */
	const hinted = useRef(null);
	/** What had the focus before the hint took it, and whether to give it back. */
	const focusBeforeHint = useRef(null);
	const returnFocus = useRef(false);
	const solvedHandler = useRef(onSolved);
	const actionHandler = useRef(onAction);
	useEffect(() => {
		solvedHandler.current = onSolved;
		actionHandler.current = onAction;
	});
	const marks = useMemo(() => {
		const found = violations(state.puzzle, state.cells);
		if (ruleFeedback === "live") return violationMarks(found, state.cells);
		const flagged = new Set(state.flagged.map(cellKey));
		const explained = found.filter((violation) => violationMarks([violation], state.cells).cells.some((cell) => flagged.has(cellKey(cell))));
		return violationMarks(explained, state.cells);
	}, [
		state.puzzle,
		state.cells,
		state.flagged,
		ruleFeedback
	]);
	const notes = useMemo(() => shownNotes({
		puzzle: state.puzzle,
		cells: state.cells,
		notes: state.notes,
		autoCandidates: state.autoCandidates
	}), [
		state.puzzle,
		state.cells,
		state.notes,
		state.autoCandidates
	]);
	const selected = useRef(state.selected);
	useEffect(() => {
		selected.current = state.selected;
	});
	const hintOpen = hint !== null;
	const tellHint = hint?.tell;
	/** The open hint in the words of the host: the same list for as long as it says the same. */
	const frames = useSame(useMemo(() => tellHint?.(messages, symbols) ?? null, [
		tellHint,
		messages,
		symbols
	]));
	useEffect(() => {
		if (hintOpen) {
			const active = document.activeElement;
			const inPlayer = root.current?.contains(active) ?? false;
			if (inPlayer || active === null || active === document.body) {
				focusBeforeHint.current = inPlayer && active instanceof HTMLElement ? active : null;
				panel.current?.focus();
			}
		} else if (returnFocus.current) {
			returnFocus.current = false;
			const before = focusBeforeHint.current;
			focusBeforeHint.current = null;
			const place = before?.isConnected === true ? before : stage.current && elementOfCell(stage.current, selected.current ?? {
				row: 0,
				col: 0
			});
			if (keepsPlace) place?.focus({ preventScroll: true });
			else focusInView(place);
		}
	}, [hintOpen, keepsPlace]);
	const viewHeight = useRef(NaN);
	/** Makes room for the open hint once more, when its words are others; `null` while none is open. */
	const makeRoomAnew = useRef(null);
	/** How high the open panel was before the words of the host changed. */
	const panelHeight = useRef(0);
	useLayoutEffect(() => {
		const element = stage.current;
		const end = outcome.current;
		const below = element?.querySelector(":scope > .guchopa-hint");
		if (!hintOpen || element == null || below == null || end === null) return;
		/** Leaves so many pixels free under the controls. */
		const leave = (room) => {
			end.style.setProperty("margin-block-end", room > 0 ? `${room}px` : "");
		};
		const placeInStage = () => below.offsetParent === element ? below.offsetTop : 0;
		/**
		* Gives the panel its room in the view of the long page, and returns how
		* far down the stage it can reach.
		*/
		const measure = (view) => {
			const above = placeInStage();
			const least = above + HINT_MIN_ROOM;
			const height = [
				view.free,
				view.height,
				window.innerHeight
			].find((all) => all >= least);
			viewHeight.current = Math.min(height ?? view.free, view.height);
			const most = viewHeight.current - 16;
			element.style.setProperty("--guchopa-hint-view", `${most}px`);
			const longest = panel.current?.fullHeight() ?? NaN;
			if (height === void 0 && inReach(below, longest)) {
				element.style.removeProperty("--guchopa-hint-room");
				return 0;
			}
			const under = Math.floor((height ?? least) - above - 16);
			const room = Math.max(Math.min(under, most), HINT_MIN_ROOM);
			element.style.setProperty("--guchopa-hint-room", `${room}px`);
			return above + Math.min(room, longest);
		};
		/**
		* Measures on the page with much more room under the controls than a hint
		* can take, two heights of the window. What scrolls then is what will
		* scroll when the panel has grown. In some hosts the room changes nothing
		* about what scrolls, or moves the player instead, so nothing may be
		* concluded from where the page lies meanwhile. Nothing of this is drawn.
		*/
		const measureLong = () => {
			const before = end.style.getPropertyValue("margin-block-end");
			leave(2 * window.innerHeight);
			const reached = measure(viewOf(element));
			end.style.setProperty("margin-block-end", before);
			return reached;
		};
		/**
		* Nobody scrolls a box with a fixed place that does not scroll by itself,
		* such as a dialog that hangs from the top. Where the longest frame, which
		* reaches so far down the stage, would push the buttons out of the window
		* there, the panel gets lower, but not lower than the least of a hint.
		* Where even that leaves the buttons out, the panel stays as it was: the
		* reader would lose a part of the text and gain nothing. All of this is
		* measured in the pixels of the layout.
		*/
		const keepInWindow = (reached) => {
			if (inReach(below, 0) || end.style.marginBlockEnd !== "") return;
			show(element);
			const scale = scaleOf(element);
			const above = placeInStage();
			const heightNow = () => element.getBoundingClientRect().height / scale;
			/** How far down the stage would end below the window if it were so high. */
			const outWith = (height) => {
				leave(height - heightNow());
				const { top } = element.getBoundingClientRect();
				leave(0);
				return height - (window.innerHeight - top) / scale;
			};
			const longest = Math.max(heightNow(), reached);
			let out = outWith(longest);
			const edge = Number.parseFloat(getComputedStyle(below).paddingBottom) || 0;
			if (!(out > edge)) return;
			const button = below.querySelector(".guchopa-hint-actions > :last-child") ?? below;
			const rise = (below.getBoundingClientRect().bottom - button.getBoundingClientRect().top) / scale;
			const most = rise - BUTTON_STRIP;
			const before = element.style.getPropertyValue("--guchopa-hint-room");
			let room = longest - above;
			do {
				room = Math.max(Math.floor(room - out - STAGE_MARGIN), HINT_MIN_ROOM);
				element.style.setProperty("--guchopa-hint-room", `${room}px`);
				out = outWith(above + room);
			} while (out > most && room > HINT_MIN_ROOM);
			if (!(out > rise - BUTTON_LEAST)) return;
			element.style.setProperty("--guchopa-hint-room", before);
			show(element);
		};
		/** Makes room for the longest frame, and shows a part of the stage together with it. */
		const makeRoom = (shown) => {
			const parts = [
				element,
				below,
				end
			];
			for (const { style } of parts) style.setProperty("transition-property", "opacity, transform", "important");
			const reached = measureLong();
			const growth = reached - element.getBoundingClientRect().height;
			if (growth > 0) {
				shown.style.setProperty("scroll-margin-block-end", `${growth + STAGE_MARGIN}px`);
				showWithRoom(shown, growth, leave);
				shown.style.removeProperty("scroll-margin-block-end");
			}
			keepInWindow(reached);
			for (const { style } of parts) style.removeProperty("transition-property");
		};
		makeRoom(element);
		const measureAgain = () => {
			keepPlace(element, () => {
				keepInWindow(measureLong());
			});
		};
		window.addEventListener("resize", measureAgain);
		makeRoomAnew.current = () => {
			const view = viewOf(element);
			const { top, bottom } = below.getBoundingClientRect();
			if (Math.min(bottom, top + panelHeight.current) <= view.top || top >= view.bottom) {
				measureAgain();
				return;
			}
			const whole = element.getBoundingClientRect().top >= view.top;
			makeRoom(whole ? element : below);
			show(below);
			if (whole && element.getBoundingClientRect().height <= viewHeight.current) show(element);
		};
		return () => {
			makeRoomAnew.current = null;
			window.removeEventListener("resize", measureAgain);
			element.style.removeProperty("--guchopa-hint-view");
			element.style.removeProperty("--guchopa-hint-room");
			end.style.removeProperty("margin-block-end");
		};
	}, [hintOpen]);
	const roomIsFor = useRef(frames);
	useLayoutEffect(() => {
		const before = roomIsFor.current;
		roomIsFor.current = frames;
		if (before !== null && frames !== null && before !== frames) makeRoomAnew.current?.();
	}, [frames]);
	const hintIndex = hint?.index;
	useLayoutEffect(() => {
		const open = stage.current?.querySelector(":scope > .guchopa-hint");
		if (frames !== null) panelHeight.current = open?.getBoundingClientRect().height ?? 0;
	}, [frames, hintIndex]);
	useEffect(() => {
		const element = stage.current;
		if (!hintOpen || element === null) return;
		if (element.getBoundingClientRect().height <= viewHeight.current) show(element);
	}, [hintOpen, hintIndex]);
	const reported = useRef(solved);
	useEffect(() => {
		if (solved && !reported.current) {
			if (!keepsPlace) show(outcome.current);
			callHost(solvedHandler.current, { assists: state.assists });
		}
		reported.current = solved;
	}, [
		solved,
		keepsPlace,
		state.assists
	]);
	const noticeId = notice?.id;
	/** The notice that the page has scrolled to: one that is shown again does not scroll it again. */
	const answered = useRef(0);
	useEffect(() => {
		if (noticeId === void 0 || noticeId === answered.current) return;
		answered.current = noticeId;
		if (keepsPlace) return;
		show(outcome.current);
		const active = document.activeElement;
		if (active !== null && root.current?.contains(active) === true) showAtHeight(active);
	}, [noticeId, keepsPlace]);
	useEffect(() => {
		if (!searching) return;
		const timer = setTimeout(() => {
			setNotice({
				id: lastNotice.current += 1,
				tell: tellSearching,
				refusal: false
			});
		}, SEARCH_NOTICE_MS);
		return () => {
			clearTimeout(timer);
			setNotice((shown) => shown?.tell === tellSearching ? null : shown);
		};
	}, [searching]);
	useLayoutEffect(() => () => {
		request.current += 1;
		setSearching(false);
	}, [offersHint]);
	const announce = (tell, refusal = false) => {
		setNotice({
			id: lastNotice.current += 1,
			tell,
			refusal
		});
	};
	/** Says why `hand` was not entered, or for `null` why nothing was erased. */
	const refuse = (reason, hand) => {
		announce(({ palette }, { hands }) => palette.refused({
			reason,
			hand: hand === null ? null : hands[hand].label
		}), true);
	};
	/** Takes back why a hand was refused, once that may no longer be so. */
	const withdrawRefusal = () => {
		setNotice((shown) => shown?.refusal === true ? null : shown);
	};
	const closeHint = () => {
		if (panel.current?.hasFocus() === true) returnFocus.current = true;
		setHint(null);
	};
	/**
	* Sends an action to the game and tells the host. Every action goes
	* through here: a host replays the game from what it was told.
	*/
	const send = (action) => {
		dispatch(action);
		callHost(actionHandler.current, action);
	};
	/**
	* Sends actions to the game and returns the state they lead to from the
	* state of this render.
	*/
	const run = (...actions) => {
		let next = state;
		for (const action of actions) {
			next = gameReducer(next, action);
			send(action);
		}
		if (!sameBoard(next, state)) {
			setNotice(null);
			if (hint !== null) closeHint();
			request.current += 1;
			setSearching(false);
		} else if (!sameValue(next.selected, state.selected)) withdrawRefusal();
		return next;
	};
	/** Acts on the answer of the engine for the board `asked`, which is still the current one. */
	const receive = (answer, asked) => {
		switch (answer.kind) {
			case "mistakes": {
				const mistakes = findMistakes(asked).length;
				if (mistakes === 0) {
					announce(({ hints }) => hints.failed);
					return;
				}
				send({ type: "check" });
				announce(({ hints }) => hints.mistakes(mistakes));
				return;
			}
			case "step": {
				const { step } = answer;
				const tell = (words, drawings) => hintFrames(step, {
					puzzle: asked.puzzle,
					cells: asked.cells,
					symbols: drawings,
					messages: words
				});
				try {
					tell(messages, symbols);
				} catch {
					announce(({ hints }) => hints.unsupported);
					return;
				}
				const known = hinted.current;
				if (known?.cells !== asked.cells || !sameValue(known.step, step)) {
					hinted.current = {
						cells: asked.cells,
						step
					};
					send({ type: "countHint" });
				}
				setNotice(null);
				setHint({
					tell,
					index: 0,
					ending: {
						kind: "apply",
						actions: step.actions
					}
				});
				return;
			}
			case "stuck": {
				const cell = revealTarget({
					cells: asked.cells,
					selected: selected.current
				});
				if (cell === null) return;
				setNotice(null);
				setHint({
					tell: (words) => [stuckFrame(cell, words)],
					index: 0,
					ending: {
						kind: "reveal",
						cell
					}
				});
				return;
			}
			case "solved": return;
		}
	};
	const canHint = offersHint && !solved && !searching && hint === null;
	const requestHint = () => {
		if (engine === void 0 || !canHint) return;
		callHost(onHintRequest);
		const asked = state;
		const id = request.current += 1;
		setSearching(true);
		setNotice(null);
		new Promise((resolve) => {
			resolve(engine.hint(asked.puzzle, toBoard(asked)));
		}).then((answer) => {
			if (request.current !== id) return;
			setSearching(false);
			receive(answer, asked);
		}, (error) => {
			if (request.current !== id) return;
			setSearching(false);
			const unsupported = engineErrorCode(error) === "unsupported";
			announce(({ hints }) => unsupported ? hints.unsupported : hints.failed);
		});
	};
	const finishHint = () => {
		if (hint === null) return;
		if (hint.ending.kind === "apply") {
			const next = run({
				type: "applyHint",
				actions: hint.ending.actions
			});
			if (sameBoard(next, state)) closeHint();
			return;
		}
		const { cell } = hint.ending;
		const next = run({
			type: "reveal",
			cell
		});
		if (sameBoard(next, state)) {
			closeHint();
			return;
		}
		const hand = handAt(next.cells, cell);
		if (hand !== null) announce(({ hints }, { hands }) => hints.revealed({
			cell,
			hand: hands[hand].label
		}));
	};
	const handleKeyDown = (event) => {
		if (event.defaultPrevented || event.nativeEvent.isComposing) return;
		const target = event.target;
		if (target.closest("input, select, textarea, [contenteditable]") !== null) return;
		const dialog = target.closest("dialog");
		if (dialog !== null && root.current?.contains(dialog) === true) return;
		const { rules } = state.puzzle;
		const command = keyCommand(event, rules, performance.now(), noting);
		if (command === null) return;
		if (command.onBoard && target.closest(".guchopa-hint-text") !== null) return;
		if ((event.key === " " || event.key === "Enter") && target.closest("button, a[href], summary") !== null) return;
		if (command.action.type === "hint") {
			if (!offersHint) return;
			event.preventDefault();
			requestHint();
			return;
		}
		if (command.action.type === "notes") {
			event.preventDefault();
			if (event.repeat) return;
			setNoting(!noting);
			announce(({ palette }) => palette.notesSwitched(!noting));
			return;
		}
		if (event.key === "Escape" && hint !== null) {
			event.preventDefault();
			closeHint();
			return;
		}
		if (event.key === "Escape" && state.selected === null) return;
		event.preventDefault();
		const { action } = command;
		const toggles = action.type === "toggleHand" || action.type === "toggleNote";
		if (toggles && event.repeat) return;
		const focused = cellOfElement(target);
		const next = command.onBoard && state.selected === null && focused !== null ? run({
			type: "select",
			cell: focused
		}, action) : run(action);
		if (command.onBoard && next.selected !== null) {
			const preventScroll = next.status === "solved" && !solved && completionBanner !== "scroll";
			board.current?.focusCell(next.selected, { preventScroll });
		}
		if (toggles && sameBoard(next, state)) {
			const reason = entryRefusal(next, action.hand, noting);
			if (reason !== null) refuse(reason, action.hand);
		}
	};
	const threeHands = state.puzzle.rules.hands === 3;
	const handleTap = (cell) => {
		run(threeHands ? {
			type: "select",
			cell
		} : {
			type: "cycle",
			cell,
			at: performance.now()
		});
	};
	const handleCheck = () => {
		const mistakes = run({ type: "check" }).flagged.length;
		announce((words) => words.checkResult(mistakes));
	};
	const hands = handsInPlay(state.puzzle.rules).map((hand) => symbols.hands[hand].label);
	const frame = frames?.[hint?.index ?? 0];
	return /* @__PURE__ */ jsxs(Root, {
		ref: root,
		theme,
		className: classNames("guchopa-game", className),
		"data-hands": state.puzzle.rules.hands,
		"data-size": state.puzzle.size,
		onKeyDown: handleKeyDown,
		children: [
			(difficulty !== void 0 || onNewPuzzle !== void 0 || howToPlay) && /* @__PURE__ */ jsxs("div", {
				className: "guchopa-header",
				children: [difficulty === void 0 ? /* @__PURE__ */ jsx("span", {}) : /* @__PURE__ */ jsxs("span", {
					className: "guchopa-badge",
					"data-difficulty": difficulty,
					children: [/* @__PURE__ */ jsx("span", {
						"aria-hidden": "true",
						children: messages.difficulty[difficulty]
					}), /* @__PURE__ */ jsx("span", {
						className: "guchopa-visually-hidden",
						children: messages.difficultyLabel(messages.difficulty[difficulty])
					})]
				}), /* @__PURE__ */ jsxs("div", {
					className: "guchopa-header-actions",
					children: [onNewPuzzle !== void 0 && /* @__PURE__ */ jsx(Button, {
						variant: "quiet",
						onPress: () => {
							if ((hasEntries(state) || hasNotes(state)) && !solved) setLeaving(true);
							else onNewPuzzle();
						},
						children: messages.newPuzzle
					}), howToPlay && /* @__PURE__ */ jsx(Button, {
						variant: "quiet",
						label: messages.help.title,
						onPress: () => {
							setHelping(true);
						},
						children: /* @__PURE__ */ jsx("span", {
							className: "guchopa-help-mark",
							"aria-hidden": "true",
							children: messages.help.mark
						})
					})]
				})]
			}),
			/* @__PURE__ */ jsxs("div", {
				ref: stage,
				className: "guchopa-stage",
				"data-hint": hintPlacement,
				children: [
					/* @__PURE__ */ jsx(Board, {
						ref: board,
						puzzle: state.puzzle,
						cells: state.cells,
						notes,
						selected: state.selected,
						flagged: state.flagged,
						marks: frame?.marks ?? marks,
						highlight: frame?.highlight,
						solved,
						celebrate,
						symbols,
						messages,
						describedBy: helpId,
						onCellTap: handleTap,
						onCellFocus: (cell) => {
							run({
								type: "select",
								cell
							});
						}
					}),
					/* @__PURE__ */ jsxs("p", {
						id: helpId,
						className: "guchopa-visually-hidden",
						children: [messages.keyboardHelp(hands), threeHands && /* @__PURE__ */ jsxs(Fragment$1, { children: [messages.sentenceGap, messages.palette.keyboardHelp] })]
					}),
					offersHint && /* @__PURE__ */ jsx(HintPanel, {
						ref: panel,
						frames,
						index: hint?.index ?? 0,
						applyLabel: hint?.ending.kind === "reveal" ? messages.hints.reveal : void 0,
						symbols,
						messages,
						onIndexChange: (index) => {
							setHint((open) => open && {
								...open,
								index
							});
						},
						onApply: finishHint,
						onClose: closeHint
					})
				]
			}),
			threeHands && /* @__PURE__ */ jsx(Palette, {
				state,
				noting,
				symbols,
				messages,
				onHand: (hand) => {
					run({
						type: noting ? "toggleNote" : "toggleHand",
						hand
					});
				},
				onErase: () => {
					run({ type: "clear" });
				},
				onRefused: refuse,
				onNotingChange: (on) => {
					setNoting(on);
					withdrawRefusal();
				},
				onAutoCandidatesChange: (on) => {
					run({
						type: "setAutoCandidates",
						on
					});
					onAutoCandidatesChange?.(on);
				}
			}),
			/* @__PURE__ */ jsx(Controls, {
				messages,
				canUndo: state.past.length > 0,
				canRedo: state.future.length > 0,
				canReset: state.past.length > 0 || state.future.length > 0 || hasEntries(state) || hasNotes(state),
				canCheck: !solved,
				onUndo: () => {
					run({ type: "undo" });
				},
				onRedo: () => {
					run({ type: "redo" });
				},
				onReset: () => {
					setResetting(true);
				},
				onCheck: offersCheck ? handleCheck : void 0,
				onHint: offersHint ? requestHint : void 0,
				canHint,
				hintBusy: searching
			}),
			/* @__PURE__ */ jsxs("div", {
				ref: outcome,
				className: "guchopa-outcome",
				children: [showsBanner && /* @__PURE__ */ jsx(CompletionBanner, {
					messages,
					assists: offersCheck ? state.assists : void 0,
					onNewPuzzle
				}), /* @__PURE__ */ jsxs("p", {
					className: classNames("guchopa-status", showsBanner && "guchopa-visually-hidden"),
					role: "status",
					children: [
						showsBanner && messages.solvedAnnouncement,
						solved && !showsBanner && /* @__PURE__ */ jsx("span", {
							className: "guchopa-visually-hidden",
							children: messages.solvedAnnouncement
						}),
						!solved && notice !== null && /* @__PURE__ */ jsx("span", { children: notice.tell(messages, symbols) }, notice.id)
					]
				})]
			}),
			resetting && /* @__PURE__ */ jsx(ConfirmDialog, {
				title: messages.resetTitle,
				message: hasNotes(state) ? messages.resetMessageWithNotes : messages.resetMessage,
				confirmLabel: messages.resetConfirm,
				cancelLabel: messages.cancel,
				destructive: true,
				onConfirm: () => {
					setResetting(false);
					run({ type: "reset" });
				},
				onCancel: () => {
					setResetting(false);
				}
			}),
			leaving && onNewPuzzle !== void 0 && /* @__PURE__ */ jsx(ConfirmDialog, {
				title: messages.leaveTitle,
				message: hasNotes(state) ? messages.leaveMessageWithNotes : messages.leaveMessage,
				confirmLabel: messages.leaveConfirm,
				cancelLabel: messages.cancel,
				destructive: true,
				onConfirm: () => {
					setLeaving(false);
					onNewPuzzle();
				},
				onCancel: () => {
					setLeaving(false);
				}
			}),
			helping && /* @__PURE__ */ jsx(HowToPlay, {
				rules: state.puzzle.rules,
				checks: offersCheck,
				hints: offersHint,
				liveFeedback: ruleFeedback === "live",
				symbols,
				messages,
				onClose: () => {
					setHelping(false);
				}
			})
		]
	});
}
export { Player };
