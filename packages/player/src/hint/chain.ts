import type { Action, Cell, Hand } from "../engine/types.js";
import { cellKey, type Grid } from "../state/geometry.js";
import { withHands } from "./frame.js";

/** A deduction of a what-if: one reason of one round with all the cells that the chain takes from it. */
export interface Move<Why> {
  round: number;
  reason: Why;
  actions: Action[];
}

/** Cells that earlier moves of the round have filled, and the number of these moves. */
export interface Filled {
  cells: Cell[];
  steps: number;
}

/** A move with what the board shows while it is told. */
export interface ToldMove<Why> extends Move<Why> {
  /** The hands of earlier moves of the round that the reason would read wrongly with: they are left out. */
  hidden: Filled;
  /** The cells that this move fills although an earlier move of its round has filled them. */
  refilled: Filled;
  /** The board of the frame without the cells that the move fills. */
  shown: Grid;
  /** The tentative hands of the frame: the assumed one, those of earlier moves, and those of this move. */
  ghosts: Action[];
}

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
export function tellMoves<Why>(
  cells: Grid,
  assumption: Action,
  moves: readonly Move<Why>[],
  disturbs: (reason: Why, action: Action) => boolean,
): ToldMove<Why>[] {
  const ghosts: Action[] = [assumption];
  /** The hands of the round that is being told, each with the number of its move. */
  let found: { action: Action; move: number }[] = [];
  /** The board that the moves of the round follow from: the assumption and the rounds before. */
  let before: (Hand | null)[][] = withHands(cells, ghosts);
  return moves.map((move, index): ToldMove<Why> => {
    const { round, reason, actions } = move;
    if (moves[index - 1]?.round !== round) {
      found = [];
      before = withHands(cells, ghosts);
    }
    const own = new Set(actions.map(({ cell }) => cellKey(cell)));
    // One move can fill several cells, so cells and moves are counted apart.
    const filled = (wanted: (action: Action) => boolean): Filled => {
      const fills = found.filter(({ action }) => wanted(action));
      const distinct = new Map(fills.map(({ action: { cell } }) => [cellKey(cell), cell]));
      return {
        // From the top left, which is the order of the line for cells of one line.
        cells: [...distinct.values()].sort((a, b) => a.row - b.row || a.col - b.col),
        steps: new Set(fills.map((fill) => fill.move)).size,
      };
    };
    const refilled = filled(({ cell }) => own.has(cellKey(cell)));
    const hidden = filled((action) => !own.has(cellKey(action.cell)) && disturbs(reason, action));
    const away = new Set([...hidden.cells, ...refilled.cells].map(cellKey));
    const told: ToldMove<Why> = {
      ...move,
      hidden,
      refilled,
      shown: withHands(
        before,
        found.flatMap(({ action }) => (away.has(cellKey(action.cell)) ? [] : [action])),
      ),
      ghosts: [...ghosts.filter(({ cell }) => !away.has(cellKey(cell))), ...actions],
    };
    ghosts.push(...actions);
    found.push(...actions.map((action) => ({ action, move: index })));
    return told;
  });
}
