import type { Difficulty, Engine, Hand, Puzzle } from "../engine/types.js";
import { type Messages } from "../messages.js";
import type { Assists, GameAction } from "../state/types.js";
import type { SymbolSet } from "../symbols/types.js";
import { type Theme } from "./root.js";
/**
 * When the board shows rule violations: `live` marks them while the player
 * fills the board, `check` only on the entries that a check has flagged.
 */
export type RuleFeedback = "live" | "check";
/** What `onSolved` reports. */
export interface SolveResult {
    /** How much help the player used. */
    assists: Assists;
}
/** The properties of `Player`. */
export interface PlayerProps {
    /**
     * The puzzle to play. A new `puzzle` or `solution` object starts a new
     * game, so keep both stable while a game is in progress.
     */
    puzzle: Puzzle;
    /** The unique solution of the puzzle, as the engine returns it. */
    solution: Hand[][];
    /** Shown as a badge above the board. */
    difficulty?: Difficulty | undefined;
    /**
     * Where hints come from. With an engine the player has a Hint button; the
     * engine has to know the puzzle it is asked about.
     */
    engine?: Pick<Engine, "hint"> | undefined;
    /**
     * How much of the help that uses the solution the player offers: `hint`
     * (default) has the Check button and, with an engine, the Hint button,
     * `check` has the Check button only, and `none` has neither. There are no
     * hints without checks, because a hint on a board with wrong entries is a
     * check. The notes and the automatic candidates of the three-hand game do
     * not use the solution and are there in every case.
     *
     * It may change during a game. Hints that are taken away leave nothing
     * behind: an open one closes, and one that the engine still works on is
     * given up.
     */
    assist?: "none" | "check" | "hint" | undefined;
    /**
     * Where the hint panel goes. `below` (default): under the board. `beside`:
     * next to the board where the viewport is at least 80rem wide, and under
     * it otherwise. Beside the board the panel lies outside the column of the
     * player, on the side where a line of text ends, so a host that asks for
     * it has to keep 21rem free there.
     */
    hintPlacement?: "below" | "beside" | undefined;
    /**
     * Whether the player has a button above the board that opens the rules of
     * the game. Default: `true`.
     */
    howToPlay?: boolean | undefined;
    /**
     * Adds a "New puzzle" button above the board and to the completion banner.
     * While the board holds entries and is not solved, the button above the
     * board asks before it calls this.
     */
    onNewPuzzle?: (() => void) | undefined;
    /**
     * Three-hand game only: whether empty cells show automatic candidates, the
     * hands that the filled cells leave to them, when a game starts. The player
     * has a switch to change that. Read when a game starts; later changes wait
     * for the next puzzle. Default: `false`.
     */
    autoCandidates?: boolean | undefined;
    /** The switch of the automatic candidates was used, for a host that keeps the choice. */
    onAutoCandidatesChange?: ((on: boolean) => void) | undefined;
    /** Called once each time the board becomes solved. */
    onSolved?: ((result: SolveResult) => void) | undefined;
    /**
     * Whether the hands of a solved board hop, one after the other. With
     * `false` the board keeps still, for a host that has a celebration of its
     * own, which it can start from `onSolved`. Default: `true`.
     */
    celebrate?: boolean | undefined;
    /**
     * How much the player does under the controls to say that the board is
     * solved: with `scroll` (default) the completion banner appears there, and
     * the page scrolls just far enough to show it, `show` has the banner
     * without the scroll, and `none` has neither. This is for a host that shows
     * the result of a game itself, from `onSolved`. The board is marked as
     * solved, assistive technology hears of it and `onSolved` is called in
     * every case, and `celebrate` is a choice of its own.
     *
     * It may change at any time. On a solved board the banner comes and goes
     * with it, but the page does not scroll: it does so only when the board
     * becomes solved.
     */
    completionBanner?: "scroll" | "show" | "none" | undefined;
    /**
     * Called with every action that is sent to the game, in their order: the
     * input of the person, and what the player sends on its own, which is the
     * check in place of a hint when entries are wrong and the count of a hint
     * that was shown. Actions that change nothing are among them.
     *
     * A host can record a game and replay it: from `createGame` with the same
     * puzzle, the same solution and, as its option, the value that
     * `autoCandidates` had when the game started, `gameReducer` comes through
     * the same actions to the same states.
     *
     * Nothing is reported once the player is unmounted or hidden by an
     * `<Activity>`: a hint that the engine still works on is given up. An error
     * that the function throws is reported like an uncaught one, and the game
     * goes on.
     */
    onAction?: ((action: GameAction) => void) | undefined;
    /**
     * Called each time the person asks for a hint, before the engine answers
     * and whether or not a hint comes of it. An error that it throws is
     * treated like one of `onAction`.
     */
    onHintRequest?: (() => void) | undefined;
    /** How the hands are drawn and named. Default: `handSymbols`. */
    symbols?: SymbolSet | undefined;
    /** The strings of the user interface. Default: `defaultMessages`. */
    messages?: Messages | undefined;
    /** Default: `live`. */
    ruleFeedback?: RuleFeedback | undefined;
    /** Default: `auto`. */
    theme?: Theme | undefined;
    /** An additional class for the outer element of the player. */
    className?: string | undefined;
}
/**
 * A playable puzzle: the board with pointer and keyboard input, undo and
 * redo, reset, a check against the solution, hints from an engine and a
 * banner on completion.
 *
 * With two hands, a tap or click on a cell selects it and advances it to its
 * next hand: empty, rock, paper and empty again. With three hands it only
 * selects the cell. A palette under the board then has a button for every
 * hand and one to erase, and two switches: one makes the buttons write the
 * note of an empty cell, the other one shows automatic candidates.
 *
 * The keyboard works while the focus is anywhere inside the player, so
 * several players can share a page: the arrow keys move the selection; `1`
 * or `R` places rock, `2` or `P` paper and, with three hands, `3` or `S`
 * scissors; `0`, Backspace and Delete empty the cell; Space and Enter cycle
 * it; Ctrl+Z or Cmd+Z undoes and, with Shift or as Ctrl+Y, redoes; `H` asks
 * for a hint; Escape closes an open hint and otherwise removes the selection.
 * With three hands, `N` turns the notes on and off, and the keys of the hands
 * and of erasing do what the buttons of the palette do.
 *
 * The button with the question mark opens the rules of the game.
 *
 * A hint opens in a panel under the board and explains the next step in
 * stages: first where to look, then why, and at the end it offers to apply
 * the step. Every hint that is shown counts in the `assists`, once per board.
 * When entries are wrong, the player marks them instead, as a check does;
 * when the engine finds no step, the player offers to reveal one cell. Any
 * change of the board closes the hint.
 *
 * Throws while rendering when the puzzle and the solution do not belong
 * together, as `createGame` does.
 */
export declare function Player(props: PlayerProps): import("react").JSX.Element;
