import { cellKey } from "../state/geometry.js";
import { withHands } from "./frame.js";
// src/hint/chain.ts
/**
* Goes through the moves of a what-if on the board that the hint was computed
* on and works out what the board of every frame shows.
*
* The moves of one round all start from the board at the end of the round
* before, and the reason of a move is true of that board: a cell that it
* calls empty may be filled by an earlier move of its round. So the frame of
* a move leaves out the hands that its own round has filled in so far, as far
* as the reason would read wrongly with them, which `disturbs` tells, and
* says so. They are back with the next frame that they do not disturb. A cell
* that the move fills itself after an earlier move of its round, which is a
* conflict in the making, shows the hand of this move, and the frame says that
* the cell is empty on the board that the move follows from.
*/
function tellMoves(cells, assumption, moves, disturbs) {
	const ghosts = [assumption];
	/** The hands of the round that is being told, each with the number of its move. */
	let found = [];
	/** The board that the moves of the round follow from: the assumption and the rounds before. */
	let before = withHands(cells, ghosts);
	return moves.map((move, index) => {
		const { round, reason, actions } = move;
		if (moves[index - 1]?.round !== round) {
			found = [];
			before = withHands(cells, ghosts);
		}
		const own = new Set(actions.map(({ cell }) => cellKey(cell)));
		const filled = (wanted) => {
			const fills = found.filter(({ action }) => wanted(action));
			return {
				cells: [...new Map(fills.map(({ action: { cell } }) => [cellKey(cell), cell])).values()].sort((a, b) => a.row - b.row || a.col - b.col),
				steps: new Set(fills.map((fill) => fill.move)).size
			};
		};
		const refilled = filled(({ cell }) => own.has(cellKey(cell)));
		const hidden = filled((action) => !own.has(cellKey(action.cell)) && disturbs(reason, action));
		const away = new Set([...hidden.cells, ...refilled.cells].map(cellKey));
		const told = {
			...move,
			hidden,
			refilled,
			shown: withHands(before, found.flatMap(({ action }) => away.has(cellKey(action.cell)) ? [] : [action])),
			ghosts: [...ghosts.filter(({ cell }) => !away.has(cellKey(cell))), ...actions]
		};
		ghosts.push(...actions);
		found.push(...actions.map((action) => ({
			action,
			move: index
		})));
		return told;
	});
}
export { tellMoves };
