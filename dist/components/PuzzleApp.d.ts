import type { Engine, GenerateRequest, GenerateResult } from "../engine/types.js";
import { type Messages } from "../messages.js";
import type { SymbolSet } from "../symbols/types.js";
import { type PlayerProps } from "./Player.js";
import { type Theme } from "./root.js";
/** The properties of `PuzzleApp`. */
export interface PuzzleAppProps {
    /**
     * Where the puzzles and the hints come from. Keep it stable: the app asks
     * it once what it offers. To change the engine, give the app a new `key`.
     */
    engine: Engine;
    /**
     * A request to start with instead of the form, for example from a link.
     * It is read when the app is mounted and generated as soon as the engine
     * has said what it offers; later changes are ignored. Where the engine
     * does not offer the request, the nearest one that it offers is generated
     * in its place, with the same seed. To show another request, give the app
     * a new `key`.
     */
    initialRequest?: GenerateRequest | null | undefined;
    /**
     * A puzzle was generated and is on show: for the initial request as well
     * as for the form. The request holds the seed that was used, also when it
     * was drawn at random, so the same request gives the same puzzle again.
     * It is the request that the engine answered, which differs from the
     * initial request where the engine did not offer that one.
     */
    onGenerated?: ((request: GenerateRequest, result: GenerateResult) => void) | undefined;
    /**
     * The app went back to its form: "New puzzle" was pressed, or the initial
     * request was cancelled.
     */
    onCleared?: (() => void) | undefined;
    /**
     * "Try again" was pressed: the engine could not say what it offers, or
     * has not said it for a long time. The app asks the engine again right
     * after this call and drops a late answer to what it asked before. A
     * host whose engine does not recover by itself starts it anew here.
     */
    onRetry?: (() => void) | undefined;
    /** Called once each time the puzzle on show becomes solved; see `Player`. */
    onSolved?: PlayerProps["onSolved"];
    /** Whether the hands of a solved board hop; see `Player`. Default: `true`. */
    celebrate?: PlayerProps["celebrate"];
    /** What the player does under the controls of a solved board; see `Player`. Default: `scroll`. */
    completionBanner?: PlayerProps["completionBanner"];
    /** Where the hint panel of the player goes; see `Player`. Default: `below`. */
    hintPlacement?: PlayerProps["hintPlacement"];
    /** How the hands are drawn and named. Default: `handSymbols`. */
    symbols?: SymbolSet | undefined;
    /** The strings of the user interface. Default: `defaultMessages`. */
    messages?: Messages | undefined;
    /** Default: `auto`. */
    theme?: Theme | undefined;
    /** An additional class for the outer element of the app. */
    className?: string | undefined;
}
/**
 * A whole puzzle app around an engine: a form that asks for a puzzle, the
 * player for the puzzle that the engine generates, and under it the settings
 * and the seed that give this puzzle again.
 *
 * The form is built from `engine.info()`: it offers the sizes, clue styles
 * and difficulties that the engine lists, and the choice between games when
 * there is more than one. An empty seed field asks `engine.randomSeed()` for
 * a seed. A request that fails leaves the form in place and says why. The
 * form stays usable while the engine works: a change to it withdraws the
 * request, whose answer is dropped when it arrives. An
 * initial request is held to the same list: what the engine does not offer
 * gives way to the nearest thing that it offers.
 *
 * The player of a three-hand puzzle starts with automatic candidates when they
 * were on at the end of the one before.
 *
 * The app never touches the address bar or any storage. A host that wants
 * links to puzzles passes `initialRequest` and listens to `onGenerated` and
 * `onCleared`.
 */
export declare function PuzzleApp({ engine, initialRequest, onGenerated, onCleared, onRetry, onSolved, celebrate, completionBanner, hintPlacement, symbols, messages, theme, className, }: PuzzleAppProps): import("react").JSX.Element;
