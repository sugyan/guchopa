/*
 * The length of a what-if chain as the engine counts it, for the tests of
 * this directory: the number of its deductions. A deduction that fills
 * several cells counts once, so the length is not `chain.length`, which
 * counts the filled cells.
 */
import type { Step } from "guchopa-player";
import { deductionsOf } from "guchopa-player/testing";

/**
 * The longest chain that the solver follows when it rates a puzzle. The
 * chain of a hint can be longer: `info` does not tell the limit, so it is
 * written down here.
 */
export const RATED = 12;

/** The number of deductions in the chain of a step; none for a step that is no what-if. */
export function chainLength({ reason }: Step): number {
  return reason.kind === "what-if" ? deductionsOf(reason.chain).length : 0;
}
