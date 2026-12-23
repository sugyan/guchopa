import type { BoardHighlight } from "../components/Board.js";
import type { Cell, Hand, Puzzle, Rules, Step } from "../engine/types.js";
import type { Messages } from "../messages.js";
import { type Grid } from "../state/geometry.js";
import { type ViolationMarks } from "../state/rules.js";
import type { SymbolSet } from "../symbols/types.js";
/**
 * What a frame is for. Every hint starts with a `nudge`. A simple step then
 * has one `explanation`, or several where its argument has stages, as that
 * of a `last-pair` and of a `group-count` has; a what-if goes on with its
 * `assumption`, an `implication` for every deduction of its chain, the
 * `contradiction` and the `conclusion`.
 * `stuck` is the single frame of a board without a hint.
 */
export type HintFrameKind = "nudge" | "explanation" | "assumption" | "implication" | "contradiction" | "conclusion" | "stuck";
/** One way to fill a line, for a frame that lists them. */
export interface HintCompletion {
    /** The hands of the line, from the left or from the top. */
    hands: Hand[];
    /** The accessible name of the row of hands. */
    label: string;
}
/** A piece of the text of a frame, in reading order. */
export type HintPiece = 
/** A paragraph. */
{
    kind: "text";
    text: string;
}
/** What the frame arrives at; shown with emphasis. */
 | {
    kind: "conclusion";
    text: string;
}
/** Short items that belong together, such as the cells that are ruled out. */
 | {
    kind: "list";
    items: string[];
}
/**
 * Every way to fill a line, as rows of hands. `placed` are the positions
 * that the board fills already and `agreeing` the empty positions that
 * hold the same hand in every row.
 */
 | {
    kind: "completions";
    rows: HintCompletion[];
    placed: number[];
    agreeing: number[];
};
/** One stage of a hint: what the panel says and what the board shows with it. */
export interface HintFrame {
    kind: HintFrameKind;
    /** The caption of the frame. */
    title: string;
    pieces: HintPiece[];
    highlight: BoardHighlight;
    /**
     * Cells and signs to show as breaking a rule: the contradiction of a
     * what-if, or what a filling breaks that a frame tries out.
     */
    marks?: ViolationMarks;
}
/** What `hintFrames` needs besides the step. */
export interface HintContext {
    puzzle: Puzzle;
    /** The board the hint was computed on. */
    cells: Grid;
    /** Names the hands. */
    symbols: SymbolSet;
    messages: Messages;
}
/** Whether `hintFrames` can explain the steps of a game. So far it covers the two-hand game. */
export declare function hasHints(rules: Rules): boolean;
/**
 * Turns a hint step into the frames that the hint panel walks through, so
 * that the answer is disclosed in stages:
 *
 * - every hint starts with a nudge, the name of the technique and where to
 *   look, without the answer;
 * - a simple step then has one explanation: the reason, with the premise
 *   highlighted and the placements shown as ghost hands. A
 *   `line-enumeration` names and marks the signs that limit the completions
 *   it lists;
 * - a `last-pair` is explained in three frames: what the line needs and
 *   its = pair; the trial, which shows the hand in both cells of the pair
 *   and the other hand in every other empty cell of the line as ghost
 *   hands, and marks what that breaks; and the conclusion;
 * - a `group-count` has a frame for every kind of group that its line has,
 *   which marks the cells of those groups and the sign or the filled cell
 *   that makes them one, and then a frame with the count and the
 *   conclusion, which marks all groups and the cells that hold the hand.
 *   The highlight of each of these frames lists its groups, so that the
 *   board outlines every one of them: two groups without a sign can lie
 *   side by side, and the marks of their cells are the same. The pairs of a
 *   `cross-pair-count` and the blocks of a `balanced-block` are groups of
 *   the highlight as well;
 * - a what-if shows its assumption, the forced moves in the order of the
 *   chain, the contradiction and the conclusion. Moves of one round that
 *   have the same reason share a frame. The ghost hands accumulate along
 *   the chain, with one exception: the moves of a round all follow from
 *   the board before that round, so the frame of a move leaves out a hand
 *   that an earlier move of its round put where its reason sees an empty
 *   cell or counts the hands, and says so. What a frame says about its
 *   line is then true of the board that is shown with it. Where a move
 *   fills a cell that an earlier move of its round has filled, the frame
 *   shows the hand of this move and says that the cell is empty on the
 *   board that the move follows from; the contradiction comes next.
 *   A `last-pair` in a chain is told in one frame, which names what its
 *   trial breaks and marks those cells or that sign.
 *   Where a chain needs only one cell of an = pair, the frame marks the pair
 *   as a group, because its argument is about both cells, and says that the
 *   other cell takes the same hand, unless a move of the chain fills it.
 *   A move that follows from the last missing hand of a line is told with
 *   what stops that hand in the cells that the move fills; when the hand
 *   fits no cell at all, the frame shows that for every empty cell of the
 *   line and says that the line cannot be completed.
 *
 * The texts name cells in the order of their line, whatever the order of
 * the lists in the step.
 *
 * The last frame is the one to offer the step for applying. The function is
 * pure.
 *
 * Hints exist for the two-hand game only: a puzzle with three hands, an
 * elimination or a win sign makes the function throw. `hasHints` tells
 * beforehand whether a game is covered.
 */
export declare function hintFrames(step: Step, context: HintContext): HintFrame[];
/**
 * The single frame for a board on which no technique finds a step: it
 * offers to reveal `target`, the cell that `revealTarget` chooses.
 */
export declare function stuckFrame(target: Cell, messages: Messages): HintFrame;
