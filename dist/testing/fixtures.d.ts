import type { Difficulty, Hand, Puzzle } from "../engine/types.js";
/** A canned puzzle with its unique solution. */
export interface Fixture {
    /** A short name for test titles and demo menus. */
    name: string;
    puzzle: Puzzle;
    solution: Hand[][];
    /**
     * The difficulty the puzzle is presented with, which is the rating of the
     * engine; `guchopa rate` of the command-line tool prints it. `easy` means
     * that the four easy techniques (pair, sandwich, sign, full quota) solve
     * the puzzle, which the tests of this module verify. The ratings above
     * that need the engine: the tests of the web app hold them to the module.
     * A fixture without a difficulty exists to exercise rendering, and
     * `generate` of the fixture engine never serves it.
     */
    difficulty?: Difficulty;
}
/** The canned puzzles by name. Every one of them has exactly one solution. */
export declare const fixtures: {
    easy4: Fixture;
    easy6: Fixture;
    medium6: Fixture;
    master6: Fixture;
    lastPair6: Fixture;
    easy8: Fixture;
    groupCount8: Fixture;
    easy10: Fixture;
    threeHands6: Fixture;
};
/** The canned puzzles as a list, smallest board first. */
export declare const allFixtures: readonly Fixture[];
