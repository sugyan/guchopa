import { Fragment, useEffect, useMemo, useRef, useState } from "react";
import { nearestRequest, requestFor, settingsOf, settle } from "../app/options.js";
import { engineErrorCode } from "../engine/errors.js";
import { parseSeed } from "../engine/seed.js";
import { defaultMessages } from "../messages.js";
import { handSymbols } from "../symbols/hands.js";
import { Button } from "./Button.js";
import { GenerateForm } from "./GenerateForm.js";
import { HowToPlay } from "./HowToPlay.js";
import { Player } from "./Player.js";
import { Root, classNames } from "./root.js";
import { Fragment as Fragment$1, jsx, jsxs } from "react/jsx-runtime";
// src/components/PuzzleApp.tsx
/**
* How long the app waits before it shows a way out of a wait, in
* milliseconds. Most waits are over sooner, and a button that takes the
* place of the one that was just pressed must not catch the second press
* of a double click.
*/
var MOMENT_MS = 500;
/**
* How long the engine may take to say what it offers before the app
* offers another try, in milliseconds.
*/
var LONG_MS = 6e3;
/**
* How long a wait has lasted: 0 at first, 1 after a moment and 2 after a
* long time. `wait` names what the app waits for, `null` when it waits for
* nothing; another name is another wait, which starts at 0.
*/
function useWaited(wait) {
	const [reached, setReached] = useState(null);
	useEffect(() => {
		if (wait === null) return;
		const timers = [setTimeout(() => {
			setReached({
				wait,
				stage: 1
			});
		}, MOMENT_MS), setTimeout(() => {
			setReached({
				wait,
				stage: 2
			});
		}, LONG_MS)];
		return () => {
			timers.forEach(clearTimeout);
		};
	}, [wait]);
	return reached?.wait === wait ? reached.stage : 0;
}
function failureText({ code, request, fixedSeed }, messages) {
	const { app } = messages;
	switch (code) {
		case "target-not-reached": return request.difficulty === void 0 ? app.failed : app.targetNotReached({
			difficulty: messages.difficulty[request.difficulty],
			seed: request.seed,
			fixed: fixedSeed
		});
		case "unsupported": return app.unsupported;
		case "invalid-request": return app.invalidRequest;
		case "no-solution":
		case "not-unique":
		case "internal": return app.failed;
	}
}
/** The text about the seed of a puzzle, with the seed in it as an element that is selected as a whole. */
function SeedText({ text, seed }) {
	const at = text.indexOf(seed);
	if (at === -1) return text;
	return /* @__PURE__ */ jsxs(Fragment$1, { children: [
		text.slice(0, at),
		/* @__PURE__ */ jsx("span", {
			className: "guchopa-app-seed",
			children: seed
		}),
		text.slice(at + seed.length)
	] });
}
/**
* A whole puzzle app around an engine: a form that asks for a puzzle, the
* player for the puzzle that the engine generates, and under it the settings
* and the seed that give this puzzle again.
*
* The form is built from `engine.info()`: it offers the sizes, clue styles
* and difficulties that the engine lists, and the choice between games when
* there is more than one. An empty seed field asks `engine.randomSeed()` for
* a seed. A request that fails leaves the form in place and says why. The
* form stays usable while the engine works: a change to it withdraws the
* request, whose answer is dropped when it arrives. An
* initial request is held to the same list: what the engine does not offer
* gives way to the nearest thing that it offers.
*
* The player of a three-hand puzzle starts with automatic candidates when they
* were on at the end of the one before.
*
* The app never touches the address bar or any storage. A host that wants
* links to puzzles passes `initialRequest` and listens to `onGenerated` and
* `onCleared`.
*/
function PuzzleApp({ engine, initialRequest, onGenerated, onCleared, onRetry, onSolved, celebrate, completionBanner, hintPlacement, symbols = handSymbols, messages = defaultMessages, theme, className }) {
	const [firstJob] = useState(() => initialRequest == null ? null : {
		id: 0,
		request: initialRequest,
		fixedSeed: true,
		origin: "initial"
	});
	const [offer, setOffer] = useState({ status: "loading" });
	/** Counts how often the engine was asked what it offers. */
	const [asked, setAsked] = useState(0);
	const [wanted, setWanted] = useState(() => firstJob === null ? {} : settingsOf(firstJob.request));
	const [seedText, setSeedText] = useState("");
	const [seedInvalid, setSeedInvalid] = useState(false);
	const [job, setJob] = useState(firstJob);
	const [failure, setFailure] = useState(null);
	const [shown, setShown] = useState(null);
	const [helping, setHelping] = useState(false);
	/** Whether the next puzzle with three hands starts with automatic candidates: as the last one ended. */
	const [autoCandidates, setAutoCandidates] = useState(false);
	const root = useRef(null);
	const seedField = useRef(null);
	const generateButton = useRef(null);
	/** The number of the latest question about what the engine offers. */
	const asking = useRef(0);
	/** The number of the latest request. */
	const latest = useRef(0);
	/** Whether the app is mounted: answers that arrive later are dropped. */
	const mounted = useRef(false);
	/** The view changed under the focus, which is to move to the app itself. */
	const refocus = useRef(false);
	/** The initial request waits for the engine to say what it offers. */
	const initialWaits = useRef(firstJob !== null);
	const generatedHandler = useRef(onGenerated);
	useEffect(() => {
		generatedHandler.current = onGenerated;
	});
	const run = (started) => {
		const current = () => mounted.current && latest.current === started.id;
		new Promise((resolve) => {
			resolve(engine.generate(started.request));
		}).then((result) => {
			if (!current()) return;
			refocus.current = root.current?.contains(document.activeElement) ?? false;
			setJob(null);
			setFailure(null);
			setShown({
				request: started.request,
				result
			});
			setWanted(settingsOf(started.request));
			setSeedText("");
			setSeedInvalid(false);
			generatedHandler.current?.(started.request, result);
		}, (error) => {
			if (!current()) return;
			setJob(null);
			setFailure({
				code: engineErrorCode(error),
				request: started.request,
				fixedSeed: started.fixedSeed
			});
		});
	};
	const loadOffer = () => {
		const question = asking.current;
		const current = () => mounted.current && asking.current === question;
		new Promise((resolve) => {
			resolve(engine.info());
		}).then((info) => {
			if (!current()) return;
			setOffer({
				status: "ready",
				info
			});
			if (firstJob === null || !initialWaits.current) return;
			initialWaits.current = false;
			const request = nearestRequest(info, firstJob.request);
			if (request === null) {
				setJob(null);
				return;
			}
			const first = {
				...firstJob,
				request
			};
			setJob(first);
			setWanted(settingsOf(request));
			run(first);
		}, () => {
			if (current()) setOffer({ status: "failed" });
		});
	};
	/**
	* Asks the engine again what it offers, after the host had its chance to
	* start the engine anew. The button that was pressed goes away, so the
	* focus moves to the app, where the next view appears.
	*/
	const retry = () => {
		onRetry?.();
		asking.current += 1;
		setAsked(asking.current);
		setOffer({ status: "loading" });
		root.current?.focus({ preventScroll: true });
		loadOffer();
	};
	const actions = useRef({ loadOffer });
	useEffect(() => {
		actions.current = { loadOffer };
	});
	const started = useRef(false);
	useEffect(() => {
		mounted.current = true;
		if (!started.current) {
			started.current = true;
			actions.current.loadOffer();
		}
		return () => {
			mounted.current = false;
		};
	}, []);
	useEffect(() => {
		if (!refocus.current) return;
		refocus.current = false;
		root.current?.focus({ preventScroll: true });
	}, [shown]);
	const settled = useMemo(() => offer.status === "ready" ? settle(offer.info, wanted) : null, [offer, wanted]);
	const generate = () => {
		if (job !== null || settled === null) return;
		const typed = seedText.trim();
		const seed = typed === "" ? engine.randomSeed() : parseSeed(typed);
		if (seed === null) {
			setSeedInvalid(true);
			seedField.current?.focus();
			return;
		}
		const next = {
			id: latest.current += 1,
			request: requestFor(settled.settings, seed),
			fixedSeed: typed !== "",
			origin: "form"
		};
		setJob(next);
		setFailure(null);
		run(next);
	};
	const cancel = () => {
		if (job === null) return;
		latest.current += 1;
		initialWaits.current = false;
		setJob(null);
		if (job.origin === "initial") {
			root.current?.focus({ preventScroll: true });
			onCleared?.();
		} else generateButton.current?.focus({ preventScroll: true });
	};
	/**
	* The form changed while the engine works on a request. That request is
	* for a puzzle that the form no longer asks for, so its answer is dropped
	* like that of a cancelled one.
	*/
	const supersede = () => {
		if (job === null) return;
		latest.current += 1;
		setJob(null);
	};
	const newPuzzle = () => {
		refocus.current = true;
		setShown(null);
		setFailure(null);
		onCleared?.();
	};
	const offerWaited = useWaited(offer.status === "loading" ? `offer ${asked}` : null);
	const jobWaited = useWaited(job === null ? null : `job ${job.id} ${asked}`);
	const { app } = messages;
	/** Offered when the engine has not said for a long time what it offers. */
	const stalled = offerWaited === 2;
	let view;
	if (shown !== null) {
		const { request, result } = shown;
		view = /* @__PURE__ */ jsxs(Fragment, { children: [/* @__PURE__ */ jsx(Player, {
			puzzle: result.puzzle,
			solution: result.solution,
			difficulty: result.difficulty,
			engine,
			hintPlacement,
			onNewPuzzle: newPuzzle,
			onSolved,
			celebrate,
			completionBanner,
			autoCandidates,
			onAutoCandidatesChange: setAutoCandidates,
			symbols,
			messages
		}), /* @__PURE__ */ jsxs("ul", {
			className: "guchopa-app-summary",
			"aria-label": app.summaryLabel,
			children: [app.summary({
				hands: request.rules.hands,
				size: request.size,
				style: result.style,
				difficulty: request.difficulty === void 0 ? null : messages.difficulty[request.difficulty]
			}).map((item, index) => /* @__PURE__ */ jsx("li", {
				"data-separator": index > 0 ? app.summarySeparator : void 0,
				children: item
			}, index)), /* @__PURE__ */ jsx("li", {
				"data-separator": app.summarySeparator,
				children: /* @__PURE__ */ jsx(SeedText, {
					text: app.summarySeed(result.seed),
					seed: result.seed
				})
			})]
		})] }, "puzzle");
	} else if (offer.status === "failed") view = /* @__PURE__ */ jsxs("div", {
		className: "guchopa-app-note",
		children: [/* @__PURE__ */ jsx("p", {
			role: "alert",
			children: app.infoFailed
		}), /* @__PURE__ */ jsx("div", {
			className: "guchopa-app-note-actions",
			children: /* @__PURE__ */ jsx(Button, {
				onPress: retry,
				children: app.retry
			})
		})]
	}, "failed");
	else if (job?.origin === "initial") view = /* @__PURE__ */ jsxs("div", {
		className: "guchopa-app-note",
		children: [/* @__PURE__ */ jsxs("p", {
			role: "status",
			children: [/* @__PURE__ */ jsx("span", { children: app.preparing }), stalled && /* @__PURE__ */ jsx("span", { children: app.slow })]
		}), /* @__PURE__ */ jsxs("div", {
			className: "guchopa-app-note-actions",
			children: [stalled && /* @__PURE__ */ jsx(Button, {
				onPress: retry,
				children: app.retry
			}), jobWaited > 0 && /* @__PURE__ */ jsx(Button, {
				onPress: cancel,
				children: messages.cancel
			})]
		})]
	}, "preparing");
	else if (offer.status === "loading") view = /* @__PURE__ */ jsxs("div", {
		className: "guchopa-app-note",
		children: [/* @__PURE__ */ jsxs("p", {
			role: "status",
			children: [/* @__PURE__ */ jsx("span", { children: app.loading }), stalled && /* @__PURE__ */ jsx("span", { children: app.slow })]
		}), /* @__PURE__ */ jsx("div", {
			className: "guchopa-app-note-actions",
			children: stalled && /* @__PURE__ */ jsx(Button, {
				onPress: retry,
				children: app.retry
			})
		})]
	}, "loading");
	else if (settled === null) view = /* @__PURE__ */ jsx("div", {
		className: "guchopa-app-note",
		children: /* @__PURE__ */ jsx("p", {
			role: "alert",
			children: app.nothingOffered
		})
	}, "nothing");
	else {
		const { settings, options } = settled;
		view = /* @__PURE__ */ jsx(GenerateForm, {
			settings,
			options,
			onSettingsChange: (change) => {
				supersede();
				setWanted({
					...settings,
					...change
				});
				setFailure(null);
			},
			seed: seedText,
			seedInvalid,
			onSeedChange: (text) => {
				supersede();
				setSeedText(text);
				setSeedInvalid(false);
				setFailure(null);
			},
			busy: job !== null,
			status: jobWaited > 0 ? app.generating : null,
			error: failure === null ? null : failureText(failure, messages),
			onGenerate: generate,
			onCancel: cancel,
			onHelp: () => {
				setHelping(true);
			},
			symbols,
			messages,
			seedRef: seedField,
			generateRef: generateButton
		}, "form");
	}
	const label = shown === null ? app.label : app.shownLabel({
		hands: shown.request.rules.hands,
		size: shown.request.size,
		style: shown.result.style,
		difficulty: shown.request.difficulty === void 0 ? null : messages.difficulty[shown.request.difficulty],
		seed: shown.result.seed
	});
	return /* @__PURE__ */ jsxs(Root, {
		ref: root,
		theme,
		className: classNames("guchopa-app", className),
		tabIndex: -1,
		role: "group",
		"aria-label": label,
		children: [view, helping && settled !== null && /* @__PURE__ */ jsx(HowToPlay, {
			rules: { hands: settled.settings.hands },
			symbols,
			messages,
			onClose: () => {
				setHelping(false);
			}
		})]
	});
}
export { PuzzleApp };
