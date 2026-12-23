import type { Hand, Puzzle, Rules } from "../engine/types.js";
import type { Messages } from "../messages.js";
import { type ViolationMarks } from "../state/rules.js";
import type { SymbolSet } from "../symbols/types.js";
/** A small board that shows a rule at work. */
export interface HelpPicture {
    puzzle: Puzzle;
    /** The hands on the board. */
    cells: (Hand | null)[][];
    /** The rule violations on the board, marked as the player marks them. */
    marks: ViolationMarks;
    /** Says in words what the picture shows. */
    caption: string;
}
/** One rule of a game: its text and a picture of it. */
export interface HelpRule {
    /** A stable name for the rule, for keys and tests. */
    id: string;
    text: string;
    picture: HelpPicture;
}
/**
 * The rules of a game as texts with pictures, or `null` for a game that has
 * no description yet: only the two-hand game has one.
 */
export declare function helpRules(rules: Rules, symbols: SymbolSet, messages: Messages): HelpRule[] | null;
