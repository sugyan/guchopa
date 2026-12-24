import type { Step } from "../engine/types.js";
import { type HintContext, type HintFrame } from "./frame.js";
/** The frames of a step of the two-hand game; see `hintFrames`. */
export declare function twoHandFrames(step: Step, context: HintContext): HintFrame[];
