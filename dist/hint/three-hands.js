import { deductionsOf } from "../engine/deductions.js";
import { sameValue } from "../engine/equal.js";
import { cellKey, edgeEnds, handAt, lineCells, sameCell } from "../state/geometry.js";
import { handsInPlay, quota, signAt, violationMarks } from "../state/rules.js";
import { tellMoves } from "./chain.js";
import { described, inOrder, liesIn, lineOfEdge, positionIn, unsupported, withHands } from "./frame.js";
// src/hint/three-hands.ts
var HANDS = handsInPlay({ hands: 3 });
function chainReason(reason) {
	switch (reason.kind) {
		case "sign":
		case "last-hand":
		case "last-place": return reason;
		default: return unsupported(`a ${reason.kind} inside a what-if of the three-hand game`);
	}
}
function simpleReason(reason) {
	switch (reason.kind) {
		case "line-count":
		case "hand-fit":
		case "line-fit": return reason;
		default: return chainReason(reason);
	}
}
/** Whether an exclusion is told on the way of another one: a hand that the other one forces and rules out. */
function liesOnWay(item, other) {
	let { why } = other;
	while (why.kind === "linked") {
		if (sameCell(why.via, item.cell) && why.hand === item.hand && sameValue(why.why, item.why)) return true;
		({why} = why);
	}
	return false;
}
/** Whether a reason reads wrongly on a board that holds `action` although it was found without it. */
function disturbs(reason, { cell, hand }) {
	/** Whether an exclusion calls the cell empty or counts the hand in a line of the cell. */
	const touches = (item) => {
		const { why } = item;
		switch (why.kind) {
			case "noted":
			case "triple":
			case "differ": return false;
			case "quota": return hand === item.hand && liesIn(why.line, cell);
			case "pair-quota": return hand === item.hand && liesIn(why.line, cell) || edgeEnds(why.edge).some((end) => sameCell(end, cell));
			case "pair-capped": return edgeEnds(why.edge).some((end) => sameCell(end, cell));
			case "linked": return sameCell(why.via, cell) || touches({
				cell: why.via,
				hand: why.hand,
				why: why.why
			});
		}
	};
	switch (reason.kind) {
		case "sign": return false;
		case "last-hand": return reason.excluded.some(touches);
		case "last-place": return liesIn(reason.line, cell) || reason.blocked.some(touches);
	}
}
/**
* The hands to draw in cells: `base` as possible ones, and those of `out`
* crossed out, also in cells that are not in `base`.
*/
function draw(base, out) {
	const cells = new Map(base.map(({ cell, hands }) => [cellKey(cell), {
		cell,
		hands,
		struck: []
	}]));
	for (const { cell, hand } of out) {
		const known = cells.get(cellKey(cell)) ?? {
			cell,
			hands: [],
			struck: []
		};
		cells.set(cellKey(cell), {
			cell,
			hands: known.hands.filter((item) => item !== hand),
			struck: [...known.struck.filter((item) => item !== hand), hand].sort((a, b) => a - b)
		});
	}
	return [...cells.values()];
}
/** The builders of the frames of one hint. */
function frameBuilders({ puzzle, cells: boardCells, symbols, messages }) {
	const { hints } = messages;
	const { threeHands } = hints;
	const each = quota(puzzle.rules, puzzle.size);
	function name(hand) {
		return symbols.hands[hand].label;
	}
	const text = (item) => ({
		kind: "text",
		text: item
	});
	const concluded = (item) => ({
		kind: "conclusion",
		text: item
	});
	/** One text as a paragraph, several as a list, none as nothing. */
	const texts = (items) => {
		const [only] = items;
		if (only === void 0) return [];
		return items.length === 1 ? [text(only)] : [{
			kind: "list",
			items: [...items]
		}];
	};
	function handCount(line, hand, count) {
		return {
			line,
			hand: name(hand),
			count,
			quota: each
		};
	}
	function emptyCells(line, board) {
		return lineCells(line, puzzle.size).filter((cell) => handAt(board, cell) === null);
	}
	/** The other end of an edge and where it lies, seen from one of its ends. */
	function acrossFrom(edge, cell) {
		const [first, second] = edgeEnds(edge);
		const isFirst = sameCell(first, cell);
		if (edge.dir === "right") return isFirst ? {
			other: second,
			side: "right"
		} : {
			other: first,
			side: "left"
		};
		return isFirst ? {
			other: second,
			side: "below"
		} : {
			other: first,
			side: "above"
		};
	}
	/** What the cell behind a sign has to do with the hand of a cell. */
	function relationFrom(edge, cell) {
		const sign = signAt(puzzle, edge);
		switch (sign) {
			case "same": return "same";
			case "first-wins":
			case "second-wins": return sign === "first-wins" === sameCell(edgeEnds(edge)[0], cell) ? "loses" : "beats";
			default: return unsupported("a link without a sign that fixes a hand");
		}
	}
	function certificateOf(item) {
		const links = [];
		const out = [{
			cell: item.cell,
			hand: item.hand
		}];
		const cells = [];
		const edges = [];
		let { cell, hand, why } = item;
		while (why.kind === "linked") {
			links.push({
				cell: why.via,
				side: acrossFrom(why.edge, cell).side,
				relation: relationFrom(why.edge, cell),
				before: name(hand),
				hand: name(why.hand)
			});
			edges.push(why.edge);
			cells.push(why.via);
			out.push({
				cell: why.via,
				hand: why.hand
			});
			({via: cell, hand, why} = why);
		}
		const found = {
			item,
			links,
			out
		};
		switch (why.kind) {
			case "noted": return {
				...found,
				bar: {
					kind: "noted",
					hand: name(hand)
				},
				lines: [],
				cells: [...cells, cell],
				edges
			};
			case "quota": return {
				...found,
				bar: {
					kind: "quota",
					...handCount(why.line, hand, why.cells.length)
				},
				lines: [why.line],
				cells: [...cells, ...why.cells],
				edges
			};
			case "triple": {
				const [one, two] = why.cells;
				const line = one.row === two.row ? { row: one.row } : { col: one.col };
				const [first = one, second = two] = inOrder(line, why.cells);
				return {
					...found,
					bar: {
						kind: "triple",
						line,
						cells: [first, second],
						hand: name(hand)
					},
					lines: [line],
					cells: [
						...cells,
						first,
						second
					],
					edges
				};
			}
			case "differ": {
				const { other, side } = acrossFrom(why.edge, cell);
				return {
					...found,
					bar: {
						kind: "differ",
						neighbour: {
							cell: other,
							side
						},
						hand: name(hand)
					},
					lines: [],
					cells: [...cells, other],
					edges: [...edges, why.edge]
				};
			}
			case "pair-quota":
			case "pair-capped": {
				const { other, side } = acrossFrom(why.edge, cell);
				const line = lineOfEdge(why.edge);
				const placed = why.kind === "pair-quota" ? why.cells : [why.cap];
				const neighbour = {
					cell: other,
					side
				};
				return {
					...found,
					bar: why.kind === "pair-quota" ? {
						kind: "pair-quota",
						neighbour,
						...handCount(line, hand, why.cells.length)
					} : {
						kind: "pair-capped",
						neighbour,
						line,
						cap: why.cap,
						hand: name(hand)
					},
					out: [...out, {
						cell: other,
						hand
					}],
					lines: [line],
					cells: [
						...cells,
						other,
						...placed
					],
					edges: [...edges, why.edge]
				};
			}
		}
	}
	/** The text of an exclusion: one sentence or two, or for a longer way its links as a list. */
	function toldAs({ item, links, bar }, about, cells = [item.cell]) {
		const parts = {
			cells,
			hand: name(item.hand),
			about,
			links,
			bar
		};
		if (links.length < 2) return [text(threeHands.excluded(parts))];
		return [
			text(threeHands.excludedLead(parts)),
			{
				kind: "list",
				items: links.map((link) => threeHands.excludedLink(link))
			},
			text(threeHands.excludedEnd(bar))
		];
	}
	/** Whether an exclusion looks at the cell alone and through no sign. */
	function isNear({ links, bar }) {
		return links.length === 0 && bar.kind !== "pair-quota" && bar.kind !== "pair-capped";
	}
	/**
	* Sorts exclusions into frames: those that look at their cell alone
	* together, each of the others by itself. With `joined`, the first of
	* the others comes into the frame of the near ones, for a move of a what-if.
	*/
	function framed(certificates, joined) {
		const near = certificates.filter(isNear);
		const far = certificates.filter((item) => !isNear(item)).map((item) => [item]);
		if (near.length === 0) return far;
		const [first, ...others] = far;
		return joined && first !== void 0 ? [[...near, ...first], ...others] : [near, ...far];
	}
	/** Exclusions that say the same of several cells, together. */
	function alike(certificates) {
		const groups = [];
		for (const item of certificates) {
			const known = groups.find(([first]) => first !== void 0 && isNear(item) && sameValue(first.bar, item.bar));
			if (known === void 0) groups.push([item]);
			else known.push(item);
		}
		return groups;
	}
	/** The texts of the exclusions of one frame: the near ones as one list, then the far one. */
	function toldTogether(group, about) {
		const near = alike(group.filter(isNear)).flatMap((items) => {
			const [first] = items;
			return first === void 0 ? [] : toldAs(first, about, items.map(({ item }) => item.cell));
		});
		return [...texts(near.flatMap((piece) => piece.kind === "text" ? [piece.text] : [])), ...group.filter((item) => !isNear(item)).flatMap((item) => toldAs(item, about))];
	}
	/** What the frame of some exclusions marks besides the hands that it draws. */
	function marksOf(group) {
		const edges = group.flatMap((item) => item.edges);
		return {
			cells: group.flatMap(({ item, cells }) => [item.cell, ...cells]),
			...edges.length > 0 ? { edges } : {}
		};
	}
	/**
	* Goes through the hands of one cell that are out: a frame for each group
	* of exclusions, with the hands of the cell and more of them crossed out
	* from frame to frame.
	*/
	function handStages(cell, excluded, joined) {
		const sorted = [...excluded].sort((a, b) => a.hand - b.hand);
		const told = [];
		return framed(sorted.map(certificateOf), joined).map((group) => {
			told.push(...group.map(({ item }) => ({
				cell: item.cell,
				hand: item.hand
			})));
			return {
				pieces: toldTogether(group, { kind: "cell" }),
				highlight: {
					lines: group.flatMap((item) => item.lines),
					...marksOf(group),
					targets: [cell],
					candidates: draw([{
						cell,
						hands: HANDS
					}], [...told, ...group.flatMap((item) => item.out)])
				}
			};
		});
	}
	/**
	* Goes through the empty cells of a line that cannot take a hand, in the
	* same way: the hand is drawn in every empty cell of `board`. With
	* `joined` there is a stage also where no cell is blocked, for what else
	* the only frame of a move has to say.
	*/
	function placeStages({ line, hand, blocked }, board, joined) {
		const sorted = [...blocked].sort((a, b) => positionIn(line, a.cell) - positionIn(line, b.cell));
		const told = [];
		const groups = framed(sorted.map(certificateOf), joined);
		return (groups.length === 0 && joined ? [[]] : groups).map((group) => {
			told.push(...group.map(({ item }) => ({
				cell: item.cell,
				hand
			})));
			return {
				pieces: toldTogether(group, {
					kind: "place",
					line
				}),
				highlight: {
					lines: [line],
					...marksOf(group),
					candidates: draw(emptyCells(line, board).map((cell) => ({
						cell,
						hands: [hand]
					})), [...told, ...group.flatMap((item) => item.out)])
				}
			};
		});
	}
	/** The empty cells of a line that a list of blocked ones leaves. */
	function freeCells(line, blocked, board) {
		const out = new Set(blocked.map(({ cell }) => cellKey(cell)));
		return emptyCells(line, board).filter((cell) => !out.has(cellKey(cell)));
	}
	/** Puts texts before the pieces of the first stage and marks further cells with it. */
	function ledBy(stages, leads, cells) {
		return stages.map((stage, index) => index > 0 ? stage : {
			...stage,
			pieces: [...leads.map(text), ...stage.pieces],
			highlight: {
				...stage.highlight,
				cells: [...cells, ...stage.highlight.cells ?? []]
			}
		});
	}
	/** Actions of one kind grouped by hand, the cells of a group and the groups in the order of the line. */
	function byHand(line, actions, kind) {
		const sorted = actions.filter((action) => action.kind === kind).sort((a, b) => positionIn(line, a.cell) - positionIn(line, b.cell));
		return [...new Set(sorted.map(({ hand }) => hand))].map((hand) => ({
			hand: name(hand),
			cells: sorted.filter((action) => action.hand === hand).map(({ cell }) => cell)
		}));
	}
	function conclusionOf(line, actions) {
		return concluded(threeHands.conclusion({
			line,
			placements: byHand(line, actions, "place"),
			eliminations: byHand(line, actions, "eliminate")
		}));
	}
	/** The last stage of a step: the texts, and what the step does as a preview. */
	function ending(pieces, actions, highlight = {}) {
		return {
			pieces,
			highlight: {
				...highlight,
				targets: actions.map(({ cell }) => cell),
				ghosts: actions
			}
		};
	}
	/** The text of a sign with one filled end. */
	function signText({ edge, sign, from, hand }, to) {
		const line = lineOfEdge(edge);
		const cells = edgeEnds(edge);
		switch (sign) {
			case "same": return hints.sign({
				line,
				sign,
				cells,
				from,
				hand: name(hand)
			});
			case "first-wins":
			case "second-wins": return threeHands.winSign({
				line,
				cells,
				from,
				hand: name(hand),
				other: name(to),
				wins: sign === "first-wins" === sameCell(edgeEnds(edge)[0], from)
			});
			case "differ": return unsupported("a × sign that fixes a hand");
		}
	}
	function signStage(reason, actions) {
		const [action] = actions;
		if (action === void 0) return unsupported("a sign that fills no cell");
		const line = lineOfEdge(reason.edge);
		return ending([text(signText(reason, action.hand)), conclusionOf(line, actions)], actions, {
			lines: [line],
			cells: [reason.from],
			edges: [reason.edge]
		});
	}
	function lastHandStages(reason, actions) {
		const { cell, hand, excluded } = reason;
		const [first, second] = HANDS.filter((item) => item !== hand).map(name);
		if (first === void 0 || second === void 0) return unsupported("a cell of one hand");
		return [...ledBy(handStages(cell, excluded, false), [threeHands.handsOf(cell)], []), ending([text(threeHands.handLeft({ out: [first, second] })), concluded(threeHands.mustBe({
			cell,
			hand: name(hand)
		}))], actions)];
	}
	/** How many of a hand a line holds and needs. */
	function needsText(line, hand, count) {
		return threeHands.needs({
			...handCount(line, hand, count),
			need: each - count
		});
	}
	function lastPlaceStages(reason, actions) {
		const { line, hand, cells, blocked } = reason;
		const lead = needsText(line, hand, cells.length);
		const stages = placeStages(reason, boardCells, false);
		const free = freeCells(line, blocked, boardCells);
		return [...ledBy(stages, [lead], inOrder(line, cells)), ending([
			...stages.length === 0 ? [text(lead)] : [],
			text(threeHands.placesLeft({
				line,
				cells: free,
				hand: name(hand)
			})),
			conclusionOf(line, actions)
		], actions, {
			lines: [line],
			candidates: draw([], blocked.map(({ cell }) => ({
				cell,
				hand
			})))
		})];
	}
	/** The hands of a way by their names. */
	function named(state) {
		return state.hands.map(name);
	}
	/** A hand in every cell of a unit, as one of its states has it. */
	function entriesOf({ cells }, { hands }) {
		return cells.flatMap((cell, index) => {
			const hand = hands[index];
			return hand === void 0 ? [] : [{
				cell,
				hand
			}];
		});
	}
	/** The units of a line with their ways, as the panel lists them. */
	function unitsPiece({ line, hand }, units, rated) {
		return {
			kind: "units",
			hand,
			units: units.map(({ cells, states }) => ({
				name: threeHands.groupName({
					line,
					cells
				}),
				ways: states.map((state) => {
					const status = rated(state);
					const { hands, count } = state;
					return {
						hands,
						count,
						status,
						label: threeHands.way({
							line,
							cells,
							hands: named(state),
							hand: name(hand),
							count,
							status
						})
					};
				})
			}))
		};
	}
	/** Whether a state is possible after the step, was out before it, or is ruled out by it. */
	function statusOf({ status }) {
		return status === "kept" ? "possible" : status === "dead" ? "out" : "refuted";
	}
	/**
	* The refuted states of every unit, those together that say the same: the
	* key tells them apart.
	*/
	function refutedStates(units, keyOf) {
		return units.flatMap((unit) => {
			const groups = /* @__PURE__ */ new Map();
			for (const state of unit.states) {
				if (state.status !== "refuted") continue;
				const key = keyOf(state, unit);
				groups.set(key, [...groups.get(key) ?? [], state]);
			}
			return [...groups.values()].map((states) => ({
				unit,
				states
			}));
		});
	}
	/** The ways that a count rules out, each with its numbers. */
	function miscountedTexts({ line, hand, need, units }) {
		const counts = units.map(({ states }) => states.filter(({ status }) => status !== "dead").map(({ count }) => count));
		const others = (unit, pick) => counts.reduce((sum, items, at) => units[at] === unit ? sum : sum + pick(...items), 0);
		return refutedStates(units, ({ count }) => `${count}`).map(({ unit, states }) => {
			const count = states[0]?.count ?? 0;
			const least = others(unit, Math.min);
			const excess = count + least > need;
			return threeHands.miscounted({
				line,
				cells: unit.cells,
				ways: states.map(named),
				hand: name(hand),
				count,
				rest: excess ? least : others(unit, Math.max),
				need,
				excess,
				alone: units.length === 1
			});
		});
	}
	/** The ways that go with none of the fits. */
	function unfittingTexts({ line, hand, units, fits }) {
		const total = fits.length;
		const holds = ({ hands }) => hands.map((item) => item === hand).join();
		const refuted = refutedStates(units, holds);
		/** The cells that stand alone and always or never hold the hand. */
		const alone = (count) => refuted.flatMap(({ unit: { cells }, states }) => cells.length === 1 && states[0]?.count === count ? cells : []);
		const [always, never] = [alone(0), alone(1)];
		const parts = {
			line,
			hand: name(hand),
			total
		};
		return [
			...refuted.flatMap(({ unit: { cells }, states }) => cells.length > 1 ? [threeHands.unfitting({
				line,
				cells,
				ways: states.map(named),
				total
			})] : []),
			...always.length > 0 ? [threeHands.alwaysThere({
				...parts,
				cells: always
			})] : [],
			...never.length > 0 ? [threeHands.neverThere({
				...parts,
				cells: never
			})] : []
		];
	}
	function fitsPiece({ line, hand, fits }) {
		const along = lineCells(line, puzzle.size);
		const placed = along.map((cell) => handAt(boardCells, cell));
		return {
			kind: "fits",
			rows: fits.map((cells) => inOrder(line, cells)).sort((a, b) => {
				const at = a.findIndex((cell, index) => !sameValue(cell, b[index]));
				const [one, two] = [a[at], b[at]];
				return one === void 0 || two === void 0 ? 0 : positionIn(line, one) - positionIn(line, two);
			}).map((cells) => ({
				hands: along.map((cell, at) => placed[at] ?? (cells.some((item) => sameCell(item, cell)) ? hand : null)),
				label: threeHands.fit({
					line,
					cells,
					hand: name(hand)
				})
			})),
			placed: placed.flatMap((item, at) => item === null ? [] : [at])
		};
	}
	function unitStages(reason, actions) {
		const { line, hand, need } = reason;
		const units = [...reason.units].sort((a, b) => Math.min(...a.cells.map((cell) => positionIn(line, cell))) - Math.min(...b.cells.map((cell) => positionIn(line, cell))));
		const sorted = {
			...reason,
			units
		};
		const base = units.flatMap(({ cells }) => cells.map((cell) => ({
			cell,
			hands: HANDS
		})));
		const ties = units.flatMap(({ cells }) => cells.slice(1).map((cell, index) => {
			return {
				...cells[index] ?? cell,
				dir: "row" in line ? "right" : "down"
			};
		}));
		const shared = {
			lines: [line],
			groups: units.map(({ cells }) => cells)
		};
		const dead = units.flatMap((unit) => unit.states.flatMap((state) => state.status === "dead" ? [{
			unit,
			state
		}] : []));
		const out = [];
		const deadStages = framed(dead.map(({ state }) => certificateOf(state.dead)), false).map((group) => {
			const ways = group.flatMap(({ item }) => dead.filter(({ state }) => state.dead === item));
			out.push(...ways.flatMap(({ unit, state }) => entriesOf(unit, state)));
			const about = {
				kind: "both",
				line
			};
			const falls = ways.flatMap(({ unit, state }) => unit.cells.length > 1 ? [threeHands.wayOut({
				line,
				cells: unit.cells,
				hands: named(state)
			})] : []);
			return {
				pieces: [...toldTogether(group, about), ...falls.map(text)],
				highlight: {
					...shared,
					...marksOf(group),
					candidates: draw(base, [...out, ...group.flatMap((item) => item.out)])
				}
			};
		});
		const refuted = units.flatMap((unit) => unit.states.flatMap((state) => state.status === "refuted" ? entriesOf(unit, state) : []));
		const ruling = sorted.kind === "line-count" ? [
			text(threeHands.countLead({
				line,
				hand: name(hand),
				need
			})),
			unitsPiece(sorted, units, statusOf),
			...texts(miscountedTexts(sorted))
		] : [
			text(threeHands.fits({
				line,
				hand: name(hand),
				need,
				total: sorted.fits.length,
				grouped: units.some(({ cells }) => cells.length > 1),
				out: dead.some(({ state }) => state.count > 0)
			})),
			fitsPiece(sorted),
			...texts(unfittingTexts(sorted))
		];
		const filled = units.flatMap(({ cells, states }) => {
			const kept = states.filter(({ status }) => status === "kept");
			const [rest] = kept;
			return kept.length === 1 && rest !== void 0 && (cells.length > 1 || rest.count === 0) && states.some(({ status }) => status === "refuted") ? [threeHands.wayLeft({
				line,
				cells,
				hands: named(rest)
			})] : [];
		});
		const needed = needsText(line, hand, reason.cells.length);
		const counted = inOrder(line, reason.cells);
		const grouped = ties.length > 0;
		const joined = units.map(({ cells }) => cells).filter((cells) => cells.length > 1);
		const intro = {
			pieces: [
				text(needed),
				text(threeHands.groups({
					line,
					hand: name(hand),
					groups: joined,
					singles: joined.length < units.length
				})),
				unitsPiece(sorted, units, () => "possible")
			],
			highlight: {
				...shared,
				cells: counted,
				edges: ties,
				candidates: draw(base, [])
			}
		};
		return [
			...grouped ? [intro, ...ledBy(deadStages, [threeHands.waysOut], [])] : ledBy(deadStages, [needed, threeHands.handsOut(line)], counted),
			{
				pieces: ruling,
				highlight: {
					...shared,
					cells: counted,
					targets: refuted.map(({ cell }) => cell),
					candidates: draw(base, [...out, ...refuted])
				}
			},
			ending([...texts(filled), conclusionOf(line, actions)], actions, shared)
		];
	}
	function lineFitStages(reason, actions) {
		const { line, total, completions } = reason;
		const excluded = [...reason.excluded].sort((a, b) => positionIn(line, a.cell) - positionIn(line, b.cell) || a.hand - b.hand);
		const along = lineCells(line, puzzle.size);
		const base = emptyCells(line, boardCells).map((cell) => ({
			cell,
			hands: HANDS
		}));
		const main = excluded.filter((item) => !excluded.some((other) => liesOnWay(item, other)));
		const out = [];
		const stages = framed(main.map(certificateOf), false).map((group) => {
			const too = excluded.filter((item) => group.some((other) => other.item !== item && liesOnWay(item, other.item)));
			out.push(...group.map(({ item }) => item), ...too);
			return {
				pieces: [...toldTogether(group, {
					kind: "both",
					line
				}), ...too.length > 0 ? [text(threeHands.excludedToo({
					line,
					items: too.map(({ cell, hand }) => ({
						cell,
						hand: name(hand)
					}))
				}))] : []],
				highlight: {
					lines: [line],
					...marksOf(group),
					candidates: draw(base, [...out, ...group.flatMap((item) => item.out)])
				}
			};
		});
		const signs = along.slice(1).flatMap((cell, index) => {
			const before = along[index] ?? cell;
			const edge = {
				...before,
				dir: "row" in line ? "right" : "down"
			};
			return [before, cell].some((end) => handAt(boardCells, end) === null) && signAt(puzzle, edge) !== null ? [edge] : [];
		});
		const placed = new Set(actions.filter(({ kind }) => kind === "place").map(({ cell }) => cellKey(cell)));
		const losing = new Set(actions.filter(({ kind }) => kind === "eliminate").map(({ cell }) => cellKey(cell)));
		const positions = (wanted) => along.flatMap((cell, position) => wanted(cell) ? [position] : []);
		return [...ledBy(stages, [threeHands.handsOut(line)], []), ending([
			text(threeHands.lineFit({
				line,
				total,
				needs: HANDS.map((hand) => ({
					hand: name(hand),
					count: each - along.filter((cell) => handAt(boardCells, cell) === hand).length
				})).filter(({ count }) => count > 0),
				signs: signs.length > 0,
				out: excluded.length > 0,
				agreeing: along.filter((cell) => placed.has(cellKey(cell))),
				losing: losing.size
			})),
			{
				kind: "completions",
				rows: [...completions].sort((a, b) => a.join("").localeCompare(b.join(""))).map((hands) => ({
					hands,
					label: hints.completion(hands.map(name))
				})),
				placed: positions((cell) => handAt(boardCells, cell) !== null),
				agreeing: positions((cell) => placed.has(cellKey(cell)))
			},
			conclusionOf(line, actions)
		], actions, {
			lines: [line],
			...signs.length > 0 ? { edges: signs } : {},
			candidates: draw(base, excluded).filter(({ cell }) => !placed.has(cellKey(cell)))
		})];
	}
	function stagesOf(reason, actions) {
		switch (reason.kind) {
			case "sign": return [signStage(reason, actions)];
			case "last-hand": return lastHandStages(reason, actions);
			case "last-place": return lastPlaceStages(reason, actions);
			case "line-count":
			case "hand-fit": return unitStages(reason, actions);
			case "line-fit": return lineFitStages(reason, actions);
		}
	}
	/** Where to look for a simple step: the text, and what the board marks with it. */
	function nudgeOf(reason) {
		switch (reason.kind) {
			case "sign": {
				const line = lineOfEdge(reason.edge);
				return {
					text: hints.lookAtLine(line),
					highlight: { lines: [line] }
				};
			}
			case "last-hand": return {
				text: threeHands.lookForHands(reason.cell),
				highlight: { cells: [reason.cell] }
			};
			case "last-place": {
				const { line, hand, cells } = reason;
				return {
					text: threeHands.lookForPlaces({
						line,
						hand: name(hand),
						need: each - cells.length
					}),
					highlight: { lines: [line] }
				};
			}
			case "line-count":
			case "hand-fit": {
				const { line, hand } = reason;
				return {
					text: threeHands.lookAndCount({
						line,
						hand: name(hand)
					}),
					highlight: { lines: [line] }
				};
			}
			case "line-fit": return {
				text: hints.lookAtLine(reason.line),
				highlight: { lines: [reason.line] }
			};
		}
	}
	/** The nudge and the explanation of a step that is not a what-if. */
	function simple(step, reason) {
		const technique = described(step.technique, messages);
		const nudge = nudgeOf(reason);
		return [{
			kind: "nudge",
			title: technique.name,
			pieces: [text(technique.description), text(nudge.text)],
			highlight: nudge.highlight
		}, ...stagesOf(reason, step.actions).map((stage) => ({
			kind: "explanation",
			title: technique.name,
			...stage
		}))];
	}
	/**
	* The stages of one move of a what-if on the board that it follows from.
	* The hand that it places is not on the board of a stage before the last.
	*/
	function moveStages({ reason, actions }, board, chained) {
		switch (reason.kind) {
			case "sign": return [signStage(reason, actions)];
			case "last-hand": {
				const { cell, hand } = reason;
				return endedBy(ledBy(handStages(cell, reason.excluded, true), [threeHands.handsOf(cell)], []), [concluded(threeHands.mustBe({
					cell,
					hand: name(hand)
				}))], actions);
			}
			case "last-place": {
				const { line, hand, cells, blocked } = reason;
				const lead = needsText(line, hand, cells.length);
				const free = freeCells(line, blocked, board);
				const taken = new Set(actions.map(({ cell }) => cellKey(cell)));
				const rest = free.filter((cell) => !taken.has(cellKey(cell)) && !chained.has(cellKey(cell)));
				const led = ledBy(placeStages(reason, board, true), [lead], inOrder(line, cells));
				const pieces = [
					text(threeHands.placesLeft({
						line,
						cells: free,
						hand: name(hand)
					})),
					conclusionOf(line, actions),
					...rest.length > 0 ? [text(threeHands.placesRest({
						line,
						cells: rest,
						hand: name(hand)
					}))] : []
				];
				return endedBy(led.map((stage, index) => index < led.length - 1 ? stage : {
					...stage,
					highlight: {
						...stage.highlight,
						candidates: (stage.highlight.candidates ?? []).filter(({ cell }) => !taken.has(cellKey(cell)))
					}
				}), pieces, actions);
			}
		}
	}
	/** The stages with the conclusion in the last one, which fills in what the move places. */
	function endedBy(stages, pieces, actions) {
		return stages.map((stage, index) => index < stages.length - 1 ? stage : {
			pieces: [...stage.pieces, ...pieces],
			highlight: {
				...stage.highlight,
				targets: [...stage.highlight.targets ?? [], ...actions.map(({ cell }) => cell)],
				ghosts: actions
			}
		});
	}
	/** The stages of what goes wrong at the end of a what-if, on the board that its chain has led to. */
	function contradictionStages(contradiction, chain, board) {
		switch (contradiction.kind) {
			case "conflict": {
				const { cell } = contradiction;
				const [first, second] = chain.filter((action) => sameCell(action.cell, cell)).map((action) => action.hand);
				if (first === void 0 || second === void 0) return unsupported("a conflict without two implications");
				return [{
					pieces: [text(hints.conflict({
						cell,
						hands: [name(first), name(second)]
					}))],
					highlight: { candidates: [{
						cell,
						hands: [first, second]
					}] },
					marks: {
						cells: [cell],
						edges: []
					}
				}];
			}
			case "no-hand": {
				const { cell, excluded } = contradiction;
				return endedBy(ledBy(handStages(cell, excluded, true), [threeHands.noHandLead(cell)], []), [text(threeHands.noHand(cell))], []).map((stage) => ({
					...stage,
					marks: {
						cells: [cell],
						edges: []
					}
				}));
			}
			case "no-place": {
				const { line, hand, cells, blocked } = contradiction;
				const free = freeCells(line, blocked, board);
				const lead = needsText(line, hand, cells.length);
				const stages = ledBy(placeStages(contradiction, board, true), [lead], inOrder(line, cells));
				const last = threeHands.noPlace({
					line,
					hand: name(hand),
					need: each - cells.length,
					free: free.length
				});
				return endedBy(stages, [text(last)], []);
			}
			case "rule": return [brokenRule(contradiction.violation, board)];
		}
	}
	function brokenRule(violation, board) {
		const marks = violationMarks([violation], board);
		switch (violation.kind) {
			case "triple": {
				const { line, hand } = violation;
				return {
					pieces: [text(hints.brokenTriple({
						line,
						cells: marks.cells,
						hand: name(hand)
					}))],
					highlight: {},
					marks
				};
			}
			case "quota": {
				const { line, hand, count } = violation;
				return {
					pieces: [text(hints.brokenQuota(handCount(line, hand, count)))],
					highlight: { lines: [line] },
					marks
				};
			}
			case "sign": {
				const { edge } = violation;
				const line = lineOfEdge(edge);
				const pair = edgeEnds(edge);
				const sign = signAt(puzzle, edge);
				const broken = () => {
					if (sign === null) return unsupported("a broken sign that is not there");
					if (sign === "same" || sign === "differ") return hints.brokenSign({
						line,
						sign,
						pair
					});
					const [winner, loser] = sign === "first-wins" ? pair : [pair[1], pair[0]];
					const [first, second] = [handAt(board, winner), handAt(board, loser)];
					if (first === null || second === null) return unsupported("a broken sign with an open end");
					return threeHands.brokenWinSign({
						line,
						pair,
						winner,
						hands: [name(first), name(second)]
					});
				};
				return {
					pieces: [text(broken())],
					highlight: {},
					marks
				};
			}
		}
	}
	/** The frames of a what-if: the assumption, its chain, the contradiction and the conclusion. */
	function whatIf(step, reason) {
		const technique = described(step.technique, messages);
		const { cell, assumed, chain, contradiction } = reason;
		const assumption = {
			kind: "place",
			cell,
			hand: assumed
		};
		const moves = deductionsOf(chain).map((implications) => {
			const [{ round, reason: why }] = implications;
			return {
				round,
				reason: chainReason(why),
				actions: implications.map(({ action }) => action)
			};
		});
		const chained = new Set(chain.map(({ action }) => cellKey(action.cell)));
		const told = tellMoves(boardCells, assumption, moves, disturbs).flatMap(({ hidden, refilled, shown, ghosts, ...move }, index) => {
			const own = new Set(move.actions.map((action) => cellKey(action.cell)));
			const leadIns = [...hidden.steps > 0 ? [threeHands.shownEmpty(hidden)] : [], ...refilled.steps > 0 ? [threeHands.stillEmpty(refilled)] : []].map(text);
			const stages = moveStages(move, shown, chained);
			return stages.map((stage, at) => ({
				kind: "implication",
				title: hints.implicationTitle(index + 1, moves.length),
				pieces: [...at === 0 ? leadIns : [], ...stage.pieces],
				highlight: {
					...stage.highlight,
					ghosts: at === stages.length - 1 ? ghosts : ghosts.filter((ghost) => !own.has(cellKey(ghost.cell))),
					assumed: cell
				}
			}));
		});
		const settled = [assumption, ...chain.map(({ action }) => action)].filter((ghost) => contradiction.kind !== "conflict" || !sameCell(ghost.cell, contradiction.cell));
		return [
			{
				kind: "nudge",
				title: technique.name,
				pieces: [text(technique.description), text(hints.lookAtCell(cell))],
				highlight: {
					cells: [cell],
					assumed: cell
				}
			},
			{
				kind: "assumption",
				title: hints.assumptionTitle,
				pieces: [text(hints.assume({
					cell,
					hand: name(assumed)
				}))],
				highlight: {
					targets: [cell],
					ghosts: [assumption],
					assumed: cell
				}
			},
			...told,
			...contradictionStages(contradiction, chain.map(({ action }) => action), withHands(boardCells, settled)).map((stage) => ({
				kind: "contradiction",
				title: hints.contradictionTitle,
				...stage,
				highlight: {
					...stage.highlight,
					ghosts: settled,
					assumed: cell
				}
			})),
			{
				kind: "conclusion",
				title: hints.conclusionTitle,
				pieces: [concluded(threeHands.cannotBe({
					cell,
					hand: name(assumed)
				}))],
				highlight: {
					targets: [cell],
					ghosts: step.actions,
					assumed: cell
				}
			}
		];
	}
	return {
		simple,
		whatIf
	};
}
/** The frames of a step of the three-hand game; see `hintFrames`. */
function threeHandFrames(step, context) {
	const { simple, whatIf } = frameBuilders(context);
	const { reason } = step;
	return reason.kind === "what-if" ? whatIf(step, reason) : simple(step, simpleReason(reason));
}
export { threeHandFrames };
