import type { Cell, Step } from "../engine/types.js";
import type { Messages } from "../messages.js";
import { withoutRepeats, type HintContext, type HintFrame } from "./frame.js";
import { threeHandFrames } from "./three-hands.js";
import { twoHandFrames } from "./two-hands.js";

/**
 * Turns a hint step into the frames that the hint panel walks through, so
 * that the answer is disclosed in stages:
 *
 * - every hint starts with a nudge, the name of the technique and where to
 *   look, without the answer;
 * - a simple step goes on with its explanation, in one frame or in several
 *   where the argument has stages. The premise is highlighted, and the last
 *   frame has the conclusion, with what the step does as a preview on the
 *   board: ghost hands for placements, crossed out hands for eliminations;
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
 * In the three-hand game most reasons are about the hands that a cell can
 * still take. A frame that speaks of them draws them in the cell, those that
 * are out crossed out, so that a hint can be read without a note on the
 * board. A hand that is out because of what it would force behind a sign has
 * a frame of its own, which follows the signs from the cell to where that
 * goes wrong.
 *
 * The modules of the two games describe how each kind of reason is told. The
 * texts name cells in the order of their line, whatever the order of the lists
 * in the step.
 *
 * The last frame is the one to offer the step for applying. The function is
 * pure. It throws for a step that it does not understand, such as a reason of
 * the other game, and never explains one halfway.
 */
export function hintFrames(step: Step, context: HintContext): HintFrame[] {
  const frames =
    context.puzzle.rules.hands === 3
      ? threeHandFrames(step, context)
      : twoHandFrames(step, context);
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
