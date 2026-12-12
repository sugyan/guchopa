import { sameValue } from "./equal.js";
import type { Implication } from "./types.js";

/** The implications of one deduction of a what-if chain, in the order of the chain: at least one. */
export type Deduction = [Implication, ...Implication[]];

/**
 * Splits a what-if chain into its deductions: the runs of consecutive
 * implications with the same round and the same reason. A deduction is one
 * instance of a technique, which can give several cells; the number of the
 * deductions is the length of the chain as the solver counts it, and a hint
 * tells each of them once, for all of its cells.
 *
 * Two implications have the same reason when their reasons are the same
 * value, whatever the order of the keys.
 */
export function deductionsOf(chain: readonly Implication[]): Deduction[] {
  const deductions: Deduction[] = [];
  for (const implication of chain) {
    const run = deductions.at(-1);
    if (run?.[0].round === implication.round && sameValue(run[0].reason, implication.reason)) {
      run.push(implication);
    } else {
      deductions.push([implication]);
    }
  }
  return deductions;
}
