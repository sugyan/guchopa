/*
 * The length of a what-if as the engine counts it, for the tests of this
 * directory: the number of the deductions of its chain. A deduction that
 * fills several cells counts once, so the length is not `chain.length`, which
 * counts the filled cells. With three hands, a cell that is left without a
 * hand and a line that is left without a place for one count as one more.
 */
import type { Step } from "guchopa-player";
import { chainLength as lengthOf } from "guchopa-player/testing";

/**
 * The longest what-if that the solver follows when it rates a puzzle. That of
 * a hint can be longer: `info` does not tell the limit, so it is written down
 * here.
 */
export const RATED = 12;

/** The length of a step that is a what-if; none for a step that is none. */
export function chainLength({ reason }: Step): number {
  return reason.kind === "what-if" ? lengthOf(reason) : 0;
}
