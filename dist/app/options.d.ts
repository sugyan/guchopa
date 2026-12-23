import type { Difficulty, EngineInfo, GenerateRequest, Rules, Style } from "../engine/types.js";
/** What the form of `PuzzleApp` asks for, apart from the seed. */
export interface Settings {
    hands: Rules["hands"];
    size: number;
    style: Style;
    /** `null` asks for a puzzle of any difficulty. */
    difficulty: Difficulty | null;
}
/** What the form offers next to its settings: each list holds the choices for one setting. */
export interface Options {
    /** The games, each by the number of its hands. */
    games: Rules["hands"][];
    /** The sizes of the chosen game. */
    sizes: number[];
    /** The styles of the chosen size. */
    styles: Style[];
    /**
     * The difficulties that can be asked for with the chosen size and style,
     * easiest first. A puzzle that is asked for without one can still be
     * rated with a difficulty that is not in this list.
     */
    difficulties: Difficulty[];
}
/**
 * The settings that an engine offers and that come closest to the wanted
 * ones, with the choices next to them. A wanted game or style that is not
 * offered gives way to the first one, a size to the nearest one, and a
 * difficulty to the hardest one below it, or to the easiest one where the
 * size and the style offer none below it.
 *
 * Where no difficulty is named, which is how the form starts, the easiest
 * one is taken. Any difficulty is a wish of its own, `null`, and never takes
 * the place of another one: a generator can choose a puzzle with more care
 * when it knows that it is to be an easy one, and a puzzle of any difficulty
 * that turns out to be easy has had no such care.
 *
 * Returns `null` when the engine offers nothing.
 */
export declare function settle(info: EngineInfo, wanted: Partial<Settings>): {
    settings: Settings;
    options: Options;
} | null;
/** The settings that a request stands for: one without a difficulty asks for any. */
export declare function settingsOf(request: GenerateRequest): Settings;
/** The request for a puzzle with the given settings and seed. */
export declare function requestFor(settings: Settings, seed: string): GenerateRequest;
/**
 * The request that an engine offers and that comes closest to the given
 * one. That is the request itself, the very object, when the engine offers
 * its game, its size, its style and its difficulty. Otherwise it is the
 * request for the settings that `settle` finds, with the same seed, so a
 * request that names the seed of one puzzle leads to one puzzle again.
 * Returns `null` when the engine offers nothing.
 */
export declare function nearestRequest(info: EngineInfo, request: GenerateRequest): GenerateRequest | null;
