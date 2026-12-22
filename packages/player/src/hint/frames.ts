import type { Cell, Rules, Step } from "../engine/types.js";
import type { Messages } from "../messages.js";
import { unsupported, withoutRepeats, type HintContext, type HintFrame } from "./frame.js";
import { twoHandFrames } from "./two-hands.js";

/** Whether `hintFrames` can explain the steps of a game. So far it covers the two-hand game. */
export function hasHints(rules: Rules): boolean {
  return rules.hands === 2;
}

/**
 * Turns a hint step into the frames that the hint panel walks through, so
 * that the answer is disclosed in stages:
 *
 * - every hint starts with a nudge, the name of the technique and where to
 *   look, without the answer;
 * - a simple step goes on with its explanation, in one frame or in several
 *   where the argument has stages. The premise is highlighted, and the last
 *   frame has the conclusion, with what the step does as ghost hands on the
 *   board;
 * - a what-if shows its assumption, the forced moves in the order of the
 *   chain, the contradiction and the conclusion. Moves of one round that
 *   have the same reason are told together. The ghost hands accumulate along
 *   the chain, with one exception: the moves of a round all follow from
 *   the board before that round, so the frame of a move leaves out a hand
 *   that an earlier move of its round put where its reason sees an empty
 *   cell or counts the hands, and says so. What a frame says is then true of
 *   the board that is shown with it. Where a move fills a cell that an
 *   earlier move of its round has filled, the frame shows the hand of this
 *   move and says that the cell is empty on the board that the move follows
 *   from; the contradiction comes next. The assumed cell wears a mark of its
 *   own in every one of these frames.
 *
 * The module of the game describes how each kind of reason is told. The texts
 * name cells in the order of their line, whatever the order of the lists in the
 * step.
 *
 * The last frame is the one to offer the step for applying. The function is
 * pure.
 *
 * Hints exist for the two-hand game only: a puzzle with three hands, an
 * elimination or a win sign makes the function throw. `hasHints` tells
 * beforehand whether a game is covered.
 */
export function hintFrames(step: Step, context: HintContext): HintFrame[] {
  if (!hasHints(context.puzzle.rules)) unsupported("the three-hand game");
  const frames = twoHandFrames(step, context);
  return frames.map((frame) => ({ ...frame, highlight: withoutRepeats(frame.highlight) }));
}

/**
 * The single frame for a board on which no technique finds a step: it
 * offers to reveal `target`, the cell that `revealTarget` chooses.
 */
export function stuckFrame(target: Cell, messages: Messages): HintFrame {
  return {
    kind: "stuck",
    title: messages.hints.stuckTitle,
    pieces: [{ kind: "text", text: messages.hints.stuck }],
    highlight: { targets: [target] },
  };
}
