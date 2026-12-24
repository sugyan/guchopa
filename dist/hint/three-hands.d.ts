import type { Step } from "../engine/types.js";
import { type HintContext, type HintFrame } from "./frame.js";
/** The frames of a step of the three-hand game; see `hintFrames`. */
export declare function threeHandFrames(step: Step, context: HintContext): HintFrame[];
