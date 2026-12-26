import { deductionsOf } from "../engine/deductions.js";
import { cellKey, edgeEnds, edgeKey, handAt, lineCells } from "../state/geometry.js";
import { quota, violationMarks } from "../state/rules.js";
import { tellMoves } from "./chain.js";
import { described, distinct, inOrder, liesIn, lineOfEdge, positionIn, unsupported, withHands } from "./frame.js";
// src/hint/two-hands.ts
/**
* The reason as one of the two-hand game. A kind of the other game is refused,
* and so is one that this version does not know, which an engine of a later
* version can send: nothing below has a text for it.
*/
function covered(reason) {
	switch (reason.kind) {
		case "pair":
		case "sandwich":
		case "sign":
		case "quota-full":
		case "equal-pair-capped":
		case "equal-pair-quota":
		case "cross-pair-count":
		case "balanced-block":
		case "last-one":
		case "last-pair":
		case "group-count":
		case "line-enumeration": return reason;
		default: return unsupported(`the reason ${reason.kind}`);
	}
}
function other(hand) {
	return hand === 0 ? 1 : 0;
}
function pairOf(edge) {
	return edgeEnds(edge);
}
/** Where the first of some cells of a line lies in it. */
function startIn(line, cells) {
	return Math.min(...cells.map((cell) => positionIn(line, cell)));
}
/**
* The groups of a `group-count` by their kind, each as its two or three
* empty cells in the order of the line, and the groups of a kind in that
* order as well.
*/
function groupsOf(reason) {
	const { line } = reason;
	const sorted = (groups) => groups.map((cells) => inOrder(line, cells)).sort((a, b) => startIn(line, a) - startIn(line, b));
	return {
		pairs: sorted(reason.pairs.map(edgeEnds)),
		capped: sorted(reason.capped.map(({ cells }) => cells)),
		triples: sorted(reason.triples)
	};
}
/** All groups of a `group-count`, whatever their kind, in the order of the line. */
function allGroups(reason) {
	const { pairs, capped, triples } = groupsOf(reason);
	return [
		...pairs,
		...capped,
		...triples
	].sort((a, b) => startIn(reason.line, a) - startIn(reason.line, b));
}
/** The four cells of a block, in line order: an empty = pair with the cell on either side of it. */
function blockOf({ row, col, dir }) {
	return [
		-1,
		0,
		1,
		2
	].map((step) => dir === "right" ? {
		row,
		col: col + step
	} : {
		row: row + step,
		col
	});
}
/** What a frame marks of groups of cells: the outline of each, its cells and those that count besides. */
function withGroups(line, counted, groups) {
	const sorted = [...groups].sort((a, b) => startIn(line, a) - startIn(line, b));
	return {
		cells: [...counted, ...sorted.flat()],
		groups: sorted.map((cells) => [...cells])
	};
}
/** The line a reason is about. A sign lies in the row or column of its edge. */
function lineOf(reason) {
	return reason.kind === "sign" ? lineOfEdge(reason.edge) : reason.line;
}
/**
* The blocked cells of a `last-one` that the frame of `actions` lists with
* what stops the hand there. A step that places the hand itself rests on
* every blocked cell, and so does a line in which the hand fits nowhere;
* a step that only fills blocked cells rests on those cells alone.
*/
function shownBlocked(reason, actions) {
	const targets = new Set(actions.map((action) => cellKey(action.cell)));
	const all = reason.free.length === 0 || reason.free.some((cell) => targets.has(cellKey(cell)));
	return [...reason.blocked].sort((a, b) => positionIn(reason.line, a.cell) - positionIn(reason.line, b.cell)).filter(({ cell }) => all || targets.has(cellKey(cell)));
}
/**
* The placement in an = pair that follows from a reason but is not among
* `actions`, which fill the other cell of the pair. The argument is about
* both cells, while a move of a what-if fills only those that its chain
* needs. `null` where both are filled and for a reason that is not about an
* empty = pair.
*/
function leftOut(reason, actions) {
	switch (reason.kind) {
		case "equal-pair-capped":
		case "equal-pair-quota":
		case "last-pair": {
			const filled = new Set(actions.map((action) => cellKey(action.cell)));
			const cell = edgeEnds(reason.edge).find((end) => !filled.has(cellKey(end)));
			return cell === void 0 ? null : {
				kind: "place",
				cell,
				hand: other(reason.hand)
			};
		}
		default: return null;
	}
}
/**
* What the explanation of a reason speaks of, for the step that fills the
* cells of `actions`: the filled cells, the signs and the groups of empty
* cells. An = pair of which the step fills only one cell is such a group,
* so that the other cell is seen to belong to the argument.
*/
function premise(reason, actions) {
	const named = namedBy(reason, actions);
	if (leftOut(reason, actions) === null || !("edge" in reason)) return named;
	return {
		...named,
		groups: [[...edgeEnds(reason.edge)]]
	};
}
/** The part of `premise` that the fields of a reason name. */
function namedBy(reason, actions) {
	switch (reason.kind) {
		case "pair":
		case "sandwich":
		case "quota-full": return { cells: reason.cells };
		case "sign": return {
			cells: [reason.from],
			edges: [reason.edge]
		};
		case "equal-pair-capped": return {
			cells: [reason.cap],
			edges: [reason.edge]
		};
		case "equal-pair-quota": return {
			cells: reason.cells,
			edges: [reason.edge]
		};
		case "cross-pair-count": return {
			...withGroups(reason.line, reason.cells, reason.pairs.map(edgeEnds)),
			edges: reason.pairs
		};
		case "balanced-block": return {
			...withGroups(reason.line, reason.cells, [...reason.blocks.map(blockOf), ...reason.pairs.map(edgeEnds)]),
			edges: [...reason.blocks, ...reason.pairs]
		};
		case "last-one": return {
			cells: reason.cells,
			edges: shownBlocked(reason, actions).flatMap(({ witness }) => witness.kind === "sign" ? [witness.edge] : [])
		};
		case "last-pair": {
			const { witness } = reason;
			return {
				cells: distinct([...reason.cells, ...witness.kind === "triple" ? witness.cells : []], cellKey),
				edges: distinct([reason.edge, ...witness.kind === "sign" ? [witness.edge] : []], edgeKey)
			};
		}
		case "group-count": {
			const groups = allGroups(reason);
			return {
				cells: distinct([
					...reason.cells,
					...groups.flat(),
					...reason.capped.map(({ cap }) => cap)
				], cellKey),
				edges: distinct(reason.pairs, edgeKey),
				groups
			};
		}
		case "line-enumeration": return {};
	}
}
/**
* Whether a reason reads wrongly on a board that holds `action` in its
* line although the reason was found without it. That is so when the hand
* lies in a cell that the reason calls empty, or when it is one more of the
* hand that the reason counts. A reason about filled cells and the cells
* that it fills itself reads the same with any other hand in the line, and
* so does a `last-pair` with the other hand in a cell outside its pair:
* its trial puts that hand there as well.
*/
function disturbs(reason, action) {
	const key = cellKey(action.cell);
	const onEdge = (edge) => edgeEnds(edge).some((cell) => cellKey(cell) === key);
	switch (reason.kind) {
		case "pair":
		case "sandwich":
		case "sign": return false;
		case "quota-full": return action.hand === reason.hand;
		case "equal-pair-capped": return onEdge(reason.edge);
		case "equal-pair-quota":
		case "last-pair": return action.hand === reason.hand || onEdge(reason.edge);
		case "cross-pair-count": return action.hand === reason.hand || reason.pairs.some(onEdge);
		case "last-one":
		case "group-count":
		case "balanced-block":
		case "line-enumeration": return true;
	}
}
/** The builders of the frames of one hint. */
function frameBuilders({ puzzle, cells: boardCells, symbols, messages }) {
	const { hints } = messages;
	function name(hand) {
		return symbols.hands[hand].label;
	}
	/** The sign on an edge, which a two-hand hint can only meet as `same` or `differ`. */
	function signOn(edge) {
		const sign = (edge.dir === "right" ? puzzle.signs.right : puzzle.signs.down)[edge.row]?.[edge.col];
		return sign === "same" || sign === "differ" ? sign : unsupported("an edge without = or x");
	}
	/** The signs of a line that still say something about an empty cell of `board`, in line order. */
	function openSigns(line, board) {
		const dir = "row" in line ? "right" : "down";
		const signs = puzzle.signs[dir];
		return lineCells(line, puzzle.size).map((cell) => ({
			...cell,
			dir
		})).filter((edge) => signs[edge.row]?.[edge.col] != null && edgeEnds(edge).some((cell) => handAt(board, cell) === null));
	}
	function handCount(line, hand, count) {
		return {
			line,
			hand: name(hand),
			count,
			quota: quota(puzzle.rules, puzzle.size)
		};
	}
	/**
	* The placements among the actions, grouped by hand. The cells of a group
	* and the groups themselves come in the order of the line.
	*/
	function placements(line, actions) {
		const groups = /* @__PURE__ */ new Map();
		for (const action of actions) {
			if (action.kind !== "place") unsupported("eliminations");
			groups.set(action.hand, [...groups.get(action.hand) ?? [], action.cell]);
		}
		const first = ({ cells }) => Math.min(...cells.map((cell) => positionIn(line, cell)));
		return [...groups].map(([hand, cells]) => ({
			hand: name(hand),
			cells: inOrder(line, cells)
		})).sort((a, b) => first(a) - first(b));
	}
	/** What the completion that a `last-pair` tries out breaks, for the text and for the board. */
	function flawOf({ line, witness }) {
		if (witness.kind === "triple") {
			const cells = inOrder(line, witness.cells);
			return {
				flaw: {
					kind: "triple",
					cells,
					hand: name(witness.hand)
				},
				marks: {
					cells,
					edges: []
				}
			};
		}
		const pair = pairOf(witness.edge);
		return {
			flaw: {
				kind: "sign",
				sign: signOn(witness.edge),
				pair
			},
			marks: {
				cells: [...pair],
				edges: [witness.edge]
			}
		};
	}
	/**
	* The filling that a `last-pair` tries out on `board`: the hand in both
	* cells of its = pair and the other hand in every other empty cell of the
	* line. `rest` counts those other cells.
	*/
	function trialOf(reason, board) {
		const pair = new Set(edgeEnds(reason.edge).map(cellKey));
		const fill = lineCells(reason.line, puzzle.size).filter((cell) => handAt(board, cell) === null).map((cell) => ({
			kind: "place",
			cell,
			hand: pair.has(cellKey(cell)) ? reason.hand : other(reason.hand)
		}));
		return {
			fill,
			rest: fill.filter(({ cell }) => !pair.has(cellKey(cell))).length
		};
	}
	/** The three sentences of a `last-pair` on `board`: what the line needs, the trial and what it leaves. */
	function lastPairTexts(reason, board) {
		const { line } = reason;
		const hand = name(reason.hand);
		const pair = pairOf(reason.edge);
		return {
			need: hints.lastPair({
				...handCount(line, reason.hand, reason.cells.length),
				pair
			}),
			trial: hints.lastPairTrial({
				line,
				hand,
				other: name(other(reason.hand)),
				rest: trialOf(reason, board).rest,
				flaw: flawOf(reason).flaw
			}),
			refuted: hints.lastPairRefuted({
				line,
				pair,
				hand
			})
		};
	}
	/**
	* The sentences of a `group-count`: one for every kind of group that the
	* line has, the x pairs first, then the pairs next to a cell with the
	* other hand, then the triples; and the count.
	*/
	function groupCountTexts(reason) {
		const { line } = reason;
		const parts = {
			line,
			hand: name(reason.hand),
			other: name(other(reason.hand))
		};
		const capped = reason.capped.map(({ cells, cap }) => {
			const [first, second] = inOrder(line, cells);
			if (first === void 0 || second === void 0) return unsupported("a pair of one cell");
			return {
				cells: [first, second],
				cap
			};
		}).sort((a, b) => startIn(line, a.cells) - startIn(line, b.cells));
		const { triples } = groupsOf(reason);
		return {
			pairs: reason.pairs.length > 0 ? hints.crossPairs({
				...parts,
				pairs: inOrder(line, reason.pairs).map(pairOf)
			}) : null,
			capped: capped.length > 0 ? hints.cappedPairs({
				...parts,
				pairs: capped
			}) : null,
			triples: triples.length > 0 ? hints.emptyTriples({
				...parts,
				triples
			}) : null,
			count: hints.groupCount({
				...handCount(line, reason.hand, reason.cells.length),
				groups: allGroups(reason)
			})
		};
	}
	/**
	* The text of a reason, as far as it explains the given actions. `board`
	* is the board that the reason is read on.
	*/
	function explain(reason, actions, board) {
		const line = lineOf(reason);
		const conclusion = {
			kind: "conclusion",
			text: hints.conclusion({
				line,
				placements: placements(line, actions)
			})
		};
		const text = (...texts) => [...texts.map((item) => ({
			kind: "text",
			text: item
		})), conclusion];
		switch (reason.kind) {
			case "pair": {
				const [first, second] = inOrder(line, reason.cells);
				if (first === void 0 || second === void 0) return unsupported("a pair of one cell");
				return text(hints.pair({
					line,
					cells: [first, second],
					hand: name(reason.hand)
				}));
			}
			case "sandwich": {
				const [first, second] = reason.cells;
				const middle = {
					row: (first.row + second.row) / 2,
					col: (first.col + second.col) / 2
				};
				return text(hints.sandwich({
					line,
					middle,
					hand: name(reason.hand)
				}));
			}
			case "sign":
				if (reason.sign !== "same" && reason.sign !== "differ") unsupported("win signs");
				return text(hints.sign({
					line,
					sign: reason.sign,
					cells: pairOf(reason.edge),
					from: reason.from,
					hand: name(reason.hand)
				}));
			case "quota-full": return text(hints.quotaFull(handCount(line, reason.hand, reason.cells.length)));
			case "equal-pair-capped": return text(hints.equalPairCapped({
				line,
				pair: pairOf(reason.edge),
				cap: reason.cap,
				hand: name(reason.hand)
			}));
			case "equal-pair-quota": return text(hints.equalPairQuota({
				...handCount(line, reason.hand, reason.cells.length),
				pair: pairOf(reason.edge)
			}));
			case "cross-pair-count": return text(hints.crossPairs({
				line,
				pairs: inOrder(line, reason.pairs).map(pairOf),
				hand: name(reason.hand)
			}), hints.usedUp(handCount(line, reason.hand, reason.cells.length)));
			case "balanced-block": {
				const hand = name(reason.hand);
				const blocks = inOrder(line, reason.blocks).map(blockOf);
				return text(hints.blocks({
					line,
					blocks,
					hand
				}), ...reason.pairs.length > 0 ? [hints.crossPairs({
					line,
					pairs: inOrder(line, reason.pairs).map(pairOf),
					hand
				})] : [], hints.usedUp(handCount(line, reason.hand, reason.cells.length)));
			}
			case "last-one": return explainLastOne(reason, actions, conclusion);
			case "last-pair": {
				const { need, trial } = lastPairTexts(reason, board);
				return text(need, trial);
			}
			case "group-count": {
				const { pairs, capped, triples, count } = groupCountTexts(reason);
				return text(...[
					pairs,
					capped,
					triples
				].flatMap((item) => item === null ? [] : [item]), count);
			}
			case "line-enumeration": {
				const targets = new Set(actions.map((action) => cellKey(action.cell)));
				const at = lineCells(line, puzzle.size);
				const positions = (wanted) => at.flatMap((cell, position) => wanted(cell) ? [position] : []);
				const needs = [0, 1].map((hand) => ({
					hand: name(hand),
					count: quota(puzzle.rules, puzzle.size) - at.filter((cell) => handAt(board, cell) === hand).length
				})).filter(({ count }) => count > 0);
				const signs = openSigns(line, board).map((edge) => ({
					sign: signOn(edge),
					pair: pairOf(edge)
				}));
				return [
					{
						kind: "text",
						text: hints.lineEnumeration({
							line,
							total: reason.total,
							needs,
							signs,
							agreeing: targets.size
						})
					},
					{
						kind: "completions",
						rows: [...reason.completions].sort((a, b) => a.join("").localeCompare(b.join(""))).map((hands) => ({
							hands,
							label: hints.completion(hands.map((hand) => name(hand)))
						})),
						placed: positions((cell) => handAt(board, cell) !== null),
						agreeing: positions((cell) => targets.has(cellKey(cell)))
					},
					conclusion
				];
			}
		}
	}
	/**
	* The last missing hand of a line: every blocked cell with what would
	* break there. Actions that only fill blocked cells need only the
	* witnesses of those cells; placing the hand itself needs all of them.
	*
	* Inside a what-if the hand can be blocked in every empty cell. Each
	* blocked cell still takes the other hand for its own witness alone, so
	* the conclusion stands; but a reader who looks for the cell that is left
	* for the hand finds none, and the text says that the line is beyond
	* help instead of leaving that open. That is a claim about every empty
	* cell of the line, so the frame then lists all of them with what stops
	* the hand there, as it does when the hand is placed.
	*/
	function explainLastOne(reason, actions, conclusion) {
		const { line } = reason;
		const beyondHelp = reason.free.length === 0;
		const items = shownBlocked(reason, actions).map(({ cell, witness }) => witness.kind === "triple" ? hints.blockedByTriple({
			line,
			cell,
			cells: inOrder(line, witness.cells),
			triple: name(witness.hand)
		}) : hints.blockedBySign({
			line,
			cell,
			sign: signOn(witness.edge),
			pair: pairOf(witness.edge)
		}));
		const pieces = [
			{
				kind: "text",
				text: hints.lastOne({
					line,
					hand: name(reason.hand),
					other: name(other(reason.hand))
				})
			},
			{
				kind: "list",
				items
			},
			conclusion
		];
		if (beyondHelp) pieces.push({
			kind: "text",
			text: hints.lastOneNowhere({
				line,
				hand: name(reason.hand)
			})
		});
		return pieces;
	}
	/**
	* The stages of a `last-pair` as a step of its own: what the line needs
	* and its = pair; the trial, with the tried filling on the board and what
	* it breaks marked; and what is left for the pair.
	*/
	function lastPairStages(step, reason) {
		const { line, edge } = reason;
		const { need, trial, refuted } = lastPairTexts(reason, boardCells);
		const pair = [...pairOf(edge)];
		const conclusion = {
			kind: "conclusion",
			text: hints.conclusion({
				line,
				placements: placements(line, step.actions)
			})
		};
		return [
			{
				pieces: [{
					kind: "text",
					text: need
				}],
				highlight: {
					cells: reason.cells,
					edges: [edge],
					targets: pair
				}
			},
			{
				pieces: [{
					kind: "text",
					text: trial
				}],
				highlight: {
					cells: reason.cells,
					edges: [edge],
					targets: pair,
					ghosts: trialOf(reason, boardCells).fill
				},
				marks: flawOf(reason).marks
			},
			{
				pieces: [{
					kind: "text",
					text: refuted
				}, conclusion],
				highlight: {
					edges: [edge],
					targets: step.actions.map((action) => action.cell),
					ghosts: step.actions
				}
			}
		];
	}
	/**
	* The stages of a `group-count`: every kind of group that the line has
	* on its own, with its cells and what makes them a group marked, and then
	* the count with all of them and the cells that hold the hand. Every
	* group is listed as a group of the highlight in all of these stages, so
	* that the board outlines it: two groups without a sign between them can
	* lie side by side.
	*/
	function groupCountStages(step, reason) {
		const { line } = reason;
		const { pairs, capped, triples, count } = groupCountTexts(reason);
		const groups = groupsOf(reason);
		const withCaps = [...reason.capped].sort((a, b) => startIn(line, a.cells) - startIn(line, b.cells)).flatMap(({ cells, cap }) => [...inOrder(line, cells), cap]);
		return [...[
			[pairs, {
				cells: groups.pairs.flat(),
				edges: reason.pairs,
				groups: groups.pairs
			}],
			[capped, {
				cells: withCaps,
				groups: groups.capped
			}],
			[triples, {
				cells: groups.triples.flat(),
				groups: groups.triples
			}]
		].flatMap(([text, highlight]) => text === null ? [] : [{
			pieces: [{
				kind: "text",
				text
			}],
			highlight
		}]), {
			pieces: [{
				kind: "text",
				text: count
			}, {
				kind: "conclusion",
				text: hints.conclusion({
					line,
					placements: placements(line, step.actions)
				})
			}],
			highlight: {
				cells: [
					...reason.cells,
					...groups.pairs.flat(),
					...groups.capped.flat(),
					...groups.triples.flat()
				],
				...reason.pairs.length > 0 ? { edges: reason.pairs } : {},
				groups: allGroups(reason),
				targets: step.actions.map((action) => action.cell),
				ghosts: step.actions
			}
		}];
	}
	/**
	* The nudge and the explanation of a step that is not a what-if. A
	* `last-pair` and a `group-count` are explained in stages, each a frame
	* of its own; every other reason has one frame.
	*/
	function simple(step, reason) {
		const technique = described(step.technique, messages);
		const line = lineOf(reason);
		const stages = reason.kind === "last-pair" ? lastPairStages(step, reason) : reason.kind === "group-count" ? groupCountStages(step, reason) : [{
			pieces: explain(reason, step.actions, boardCells),
			highlight: {
				...premise(reason, step.actions),
				...reason.kind === "line-enumeration" ? { edges: openSigns(line, boardCells) } : {},
				targets: step.actions.map((action) => action.cell),
				ghosts: step.actions
			}
		}];
		return [{
			kind: "nudge",
			title: technique.name,
			pieces: [{
				kind: "text",
				text: technique.description
			}, {
				kind: "text",
				text: hints.lookAtLine(line)
			}],
			highlight: { lines: [line] }
		}, ...stages.map(({ pieces, highlight, marks }) => ({
			kind: "explanation",
			title: technique.name,
			pieces,
			highlight: {
				lines: [line],
				...highlight
			},
			...marks ? { marks } : {}
		}))];
	}
	/** What breaks at the end of a what-if chain, and the cells and signs that show it. */
	function describeContradiction(contradiction, chain, board) {
		if (contradiction.kind === "conflict") {
			const { cell } = contradiction;
			const [first, second] = chain.filter((action) => cellKey(action.cell) === cellKey(cell)).map((action) => name(action.hand));
			if (first === void 0 || second === void 0) return unsupported("a conflict without two implications");
			return {
				text: hints.conflict({
					cell,
					hands: [first, second]
				}),
				marks: {
					cells: [cell],
					edges: []
				}
			};
		}
		if (contradiction.kind !== "rule") return unsupported(`the contradiction ${contradiction.kind}`);
		const { violation } = contradiction;
		const marks = violationMarks([violation], board);
		switch (violation.kind) {
			case "triple": return {
				text: hints.brokenTriple({
					line: violation.line,
					cells: marks.cells,
					hand: name(violation.hand)
				}),
				marks
			};
			case "quota": return {
				text: hints.brokenQuota(handCount(violation.line, violation.hand, violation.count)),
				marks,
				lines: [violation.line]
			};
			case "sign": return {
				text: hints.brokenSign({
					line: lineOfEdge(violation.edge),
					sign: signOn(violation.edge),
					pair: pairOf(violation.edge)
				}),
				marks
			};
		}
	}
	/** The frames of a what-if: the assumption, its chain, the contradiction and the conclusion. */
	function whatIf(step, reason) {
		const technique = described(step.technique, messages);
		const { cell, assumed, chain } = reason;
		const assumption = {
			kind: "place",
			cell,
			hand: assumed
		};
		const frames = [{
			kind: "nudge",
			title: technique.name,
			pieces: [{
				kind: "text",
				text: technique.description
			}, {
				kind: "text",
				text: hints.lookAtCell(cell)
			}],
			highlight: {
				cells: [cell],
				assumed: cell
			}
		}, {
			kind: "assumption",
			title: hints.assumptionTitle,
			pieces: [{
				kind: "text",
				text: hints.assume({
					cell,
					hand: name(assumed)
				})
			}],
			highlight: {
				targets: [cell],
				ghosts: [assumption],
				assumed: cell
			}
		}];
		const moves = deductionsOf(chain).map((implications) => {
			const [{ round, reason: why }] = implications;
			if (why.kind === "what-if") unsupported("a what-if inside a what-if");
			return {
				round,
				reason: covered(why),
				actions: implications.map(({ action }) => action)
			};
		});
		/** The cells that the chain fills. */
		const chained = new Set(chain.map(({ action }) => cellKey(action.cell)));
		tellMoves(boardCells, assumption, moves, (why, action) => liesIn(lineOf(why), action.cell) && disturbs(why, action)).forEach(({ reason: why, actions, hidden, refilled, shown, ghosts }, index) => {
			const line = lineOf(why);
			const leadIns = [...hidden.steps > 0 ? [hints.sameBoard({
				line,
				...hidden
			})] : [], ...refilled.steps > 0 ? [hints.sameCell({
				line,
				...refilled
			})] : []];
			const rest = leftOut(why, actions);
			const remarks = rest === null || chained.has(cellKey(rest.cell)) ? [] : [{
				kind: "text",
				text: hints.pairRest({
					line,
					cell: rest.cell,
					hand: name(rest.hand)
				})
			}];
			frames.push({
				kind: "implication",
				title: hints.implicationTitle(index + 1, moves.length),
				pieces: [
					...leadIns.map((text) => ({
						kind: "text",
						text
					})),
					...explain(why, actions, shown),
					...remarks
				],
				highlight: {
					lines: [line],
					...premise(why, actions),
					targets: actions.map((action) => action.cell),
					ghosts,
					assumed: cell
				}
			});
		});
		const conflict = reason.contradiction.kind === "conflict" ? reason.contradiction.cell : null;
		const settled = [assumption, ...chain.map((implication) => implication.action)].filter((ghost) => conflict === null || cellKey(ghost.cell) !== cellKey(conflict));
		const board = withHands(boardCells, settled);
		const broken = describeContradiction(reason.contradiction, chain.map((implication) => implication.action), board);
		frames.push({
			kind: "contradiction",
			title: hints.contradictionTitle,
			pieces: [{
				kind: "text",
				text: broken.text
			}],
			highlight: {
				...broken.lines ? { lines: broken.lines } : {},
				ghosts: settled,
				assumed: cell
			},
			marks: broken.marks
		});
		frames.push({
			kind: "conclusion",
			title: hints.conclusionTitle,
			pieces: [{
				kind: "conclusion",
				text: hints.refuted({
					cell,
					assumed: name(assumed),
					hand: name(other(assumed))
				})
			}],
			highlight: {
				targets: [cell],
				ghosts: step.actions,
				assumed: cell
			}
		});
		return frames;
	}
	return {
		simple,
		whatIf
	};
}
/** The frames of a step of the two-hand game; see `hintFrames`. */
function twoHandFrames(step, context) {
	const { simple, whatIf } = frameBuilders(context);
	const { reason } = step;
	return reason.kind === "what-if" ? whatIf(step, reason) : simple(step, covered(reason));
}
export { twoHandFrames };
